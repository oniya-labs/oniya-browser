use cef::rc::Rc;
use cef::*;
use std::rc::Rc as StdRc;
use std::sync::{mpsc, Arc};

use crate::browser::{
    apply_zoom, cef_opt_to_string, cef_str, close_tab, create_tab, decode_b64, dock_float_bounds,
    handle_cmd, rebuild_layout, resource_type_label, switch_tab, toggle_cmd, SharedCtrl,
    ONIYA_ICON_PNG,
};
use crate::inject::{
    dock_pad_js, force_font_js, webpage_corners_js, webpage_theme_js, SWIPE_NAV_JS,
};
use crate::server::{
    self, extract_host, lock_or_recover, now_millis, now_nanos, AppState, BrowserCmd,
    OutgoingRequest,
};

wrap_dev_tools_message_observer! {
    pub struct CaptureObserver {
        state: Arc<AppState>,
    }
    impl DevToolsMessageObserver {
        fn on_dev_tools_method_result(
            &self,
            _browser: Option<&mut Browser>,
            _message_id: ::std::os::raw::c_int,
            success: ::std::os::raw::c_int,
            result: Option<&[u8]>,
        ) {
            if success == 0 {
                let msg = result
                    .map(|b| String::from_utf8_lossy(b).to_string())
                    .unwrap_or_else(|| "DevTools capture failed".into());
                eprintln!("[oniya] Page.captureScreenshot failed: {msg}");
                *lock_or_recover(&self.state.last_screenshot_error) = Some(msg);
                self.state.notify_screenshot();
                return;
            }
            let Some(bytes) = result else { return; };
            let Ok(v) = serde_json::from_slice::<serde_json::Value>(bytes) else { return; };
            let Some(b64) = v.get("data").and_then(|d| d.as_str()) else { return; };
            let png = decode_b64(b64);
            if png.is_empty() {
                return;
            }
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            *lock_or_recover(&self.state.last_screenshot_bytes) = Some(png.clone());
            if lock_or_recover(&self.state.last_screenshot_crop).is_some() {
                self.state.notify_screenshot();
                return;
            }
            let (auto_save, save_dir) = {
                let list = lock_or_recover(&self.state.plugins);
                let raw = list
                    .iter()
                    .find(|p| p.id == "screenshot")
                    .map(|p| p.value.as_str())
                    .unwrap_or("");
                if let Ok(cfg) = serde_json::from_str::<serde_json::Value>(raw) {
                    (
                        cfg.get("autoSave").and_then(|x| x.as_bool()).unwrap_or(true),
                        cfg.get("saveDir").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    )
                } else {
                    (true, String::new())
                }
            };
            if auto_save {
                let dir = server::resolve_shot_dir(&save_dir);
                let _ = std::fs::create_dir_all(&dir);
                let fp = dir.join(format!("oniya-screenshot-{ts}.png"));
                if std::fs::write(&fp, &png).is_ok() {
                    *lock_or_recover(&self.state.last_screenshot) =
                        Some(fp.to_string_lossy().to_string());
                }
            }
            self.state.notify_screenshot();
        }
    }
}

wrap_cookie_visitor! {
    pub struct CookieCollector {
        state: Arc<AppState>,
        items: Arc<std::sync::Mutex<Vec<server::CookieEntry>>>,
    }
    impl CookieVisitor {
        fn visit(
            &self,
            cookie: Option<&Cookie>,
            count: ::std::os::raw::c_int,
            total: ::std::os::raw::c_int,
            _delete_cookie: Option<&mut ::std::os::raw::c_int>,
        ) -> ::std::os::raw::c_int {
            if let Some(ck) = cookie {
                let mut items = lock_or_recover(&self.items);
                if items.len() < 500 {
                    let same_site = match *ck.same_site.as_ref() as i32 {
                        1 => "None",
                        2 => "Lax",
                        3 => "Strict",
                        _ => "Default",
                    };
                    let expires = if ck.has_expires != 0 {
                        Some((ck.expires.val / 1_000_000) - 11_644_473_600)
                    } else {
                        None
                    };
                    items.push(server::CookieEntry {
                        name: ck.name.to_string(),
                        value: ck.value.to_string(),
                        domain: ck.domain.to_string(),
                        path: ck.path.to_string(),
                        secure: ck.secure != 0,
                        httponly: ck.httponly != 0,
                        same_site: same_site.into(),
                        expires,
                    });
                }
            }
            if count + 1 >= total {
                let collected = std::mem::take(&mut *lock_or_recover(&self.items));
                *lock_or_recover(&self.state.cookies) = collected;
            }
            1
        }
    }
}

wrap_task! {
    pub struct PumpTask {
        ctrl: SharedCtrl,
        rx: StdRc<mpsc::Receiver<BrowserCmd>>,
    }
    impl Task {
        fn execute(&self) {
            while let Ok(cmd) = self.rx.try_recv() {
                handle_cmd(&self.ctrl, cmd);
            }
            let mut next = PumpTask::new(self.ctrl.clone(), self.rx.clone());
            post_delayed_task(ThreadId::UI, Some(&mut next), 16);
        }
    }
}

#[cfg(target_os = "windows")]
type OsKeyEvent<'a> = Option<&'a mut cef::sys::MSG>;
#[cfg(target_os = "linux")]
type OsKeyEvent<'a> = Option<&'a mut cef::sys::XEvent>;
#[cfg(target_os = "macos")]
type OsKeyEvent<'a> = *mut u8;

wrap_keyboard_handler! {
    pub struct CmdKHandler {
        ctrl: SharedCtrl,
    }
    impl KeyboardHandler {
        fn on_pre_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: OsKeyEvent<'_>,
            is_keyboard_shortcut: Option<&mut ::std::os::raw::c_int>,
        ) -> ::std::os::raw::c_int {
            if let Some(ev) = event {
                let mod_down = (ev.modifiers & (4 | 128)) != 0; // CONTROL_DOWN | COMMAND_DOWN
                let shift_down = (ev.modifiers & 2) != 0; // SHIFT_DOWN
                let alt_down = (ev.modifiers & 8) != 0; // ALT_DOWN
                if ev.type_ == KeyEventType::RAWKEYDOWN {
                    let vk = ev.windows_key_code;
                    let mark = |sc: Option<&mut ::std::os::raw::c_int>| {
                        if let Some(s) = sc {
                            *s = 1;
                        }
                    };
                    if mod_down && !alt_down {
                        match vk {
                            x if x == b'K' as i32 || x == b'k' as i32 => {
                                mark(is_keyboard_shortcut);
                                toggle_cmd(&self.ctrl);
                                return 1;
                            }
                            x if x == b'L' as i32 || x == b'l' as i32 => {
                                mark(is_keyboard_shortcut);
                                handle_cmd(&self.ctrl, BrowserCmd::Action("open_cmd_url".into()));
                                return 1;
                            }
                            x if x == b'R' as i32 || x == b'r' as i32 => {
                                mark(is_keyboard_shortcut);
                                if shift_down {
                                    if let Some(b) = self.ctrl.borrow().active_browser() {
                                        b.reload_ignore_cache();
                                    }
                                } else {
                                    handle_cmd(&self.ctrl, BrowserCmd::Action("reload".into()));
                                }
                                return 1;
                            }
                            x if x == b'T' as i32 || x == b't' as i32 => {
                                mark(is_keyboard_shortcut);
                                let url = self.ctrl.borrow().prefs.new_tab_url.clone();
                                create_tab(&self.ctrl, url);
                                return 1;
                            }
                            x if x == b'W' as i32 || x == b'w' as i32 => {
                                mark(is_keyboard_shortcut);
                                let aid = self.ctrl.borrow().active_id.clone();
                                if !aid.is_empty() {
                                    close_tab(&self.ctrl, &aid);
                                }
                                return 1;
                            }
                            0x09 => {
                                // Ctrl+Tab / Ctrl+Shift+Tab
                                mark(is_keyboard_shortcut);
                                let next_id = {
                                    let c = self.ctrl.borrow();
                                    if c.tabs.len() > 1 {
                                        let idx = c.tabs.iter().position(|t| t.id == c.active_id).unwrap_or(0);
                                        let n = c.tabs.len();
                                        let target = if shift_down { (idx + n - 1) % n } else { (idx + 1) % n };
                                        Some(c.tabs[target].id.clone())
                                    } else {
                                        None
                                    }
                                };
                                if let Some(id) = next_id {
                                    switch_tab(&self.ctrl, &id);
                                }
                                return 1;
                            }
                            0xBC => {
                                // Ctrl+,
                                mark(is_keyboard_shortcut);
                                handle_cmd(&self.ctrl, BrowserCmd::Action("open_settings".into()));
                                return 1;
                            }
                            0x74 => {
                                // Ctrl+F5 hard reload
                                mark(is_keyboard_shortcut);
                                if let Some(b) = self.ctrl.borrow().active_browser() {
                                    b.reload_ignore_cache();
                                }
                                return 1;
                            }
                            _ => {}
                        }
                    } else if !mod_down && !alt_down && vk == 0x74 {
                        // F5 reload
                        mark(is_keyboard_shortcut);
                        handle_cmd(&self.ctrl, BrowserCmd::Action("reload".into()));
                        return 1;
                    } else if alt_down && !mod_down && (vk == 0x25 || vk == 0x27) {
                        // Alt+Left / Alt+Right back/forward
                        mark(is_keyboard_shortcut);
                        let cmd = if vk == 0x25 { "back" } else { "forward" };
                        handle_cmd(&self.ctrl, BrowserCmd::Action(cmd.into()));
                        return 1;
                    }
                }
            }
            0
        }
    }
}

wrap_display_handler! {
    pub struct TabDisplayHandler {
        ctrl: SharedCtrl,
        tab_id: String,
    }
    impl DisplayHandler {
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            let t = cef_opt_to_string(title);
            if t.is_empty() {
                return;
            }
            let Ok(mut c) = self.ctrl.try_borrow_mut() else { return; };
            if let Some(entry) = c.tabs.iter_mut().find(|x| x.id == self.tab_id) {
                if entry.title != t {
                    entry.title = t;
                    c.sync_tabs();
                }
            }
        }

        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if frame.map(|f| f.is_main()).unwrap_or(0) == 0 {
                return;
            }
            let u = cef_opt_to_string(url);
            if u.is_empty() {
                return;
            }
            let Ok(mut c) = self.ctrl.try_borrow_mut() else { return; };
            if let Some(entry) = c.tabs.iter_mut().find(|x| x.id == self.tab_id) {
                if entry.url != u {
                    entry.url = u;
                    c.sync_tabs();
                }
            }
        }

        fn on_console_message(
            &self,
            _browser: Option<&mut Browser>,
            _level: LogSeverity,
            message: Option<&CefString>,
            _source: Option<&CefString>,
            _line: ::std::os::raw::c_int,
        ) -> ::std::os::raw::c_int {
            let msg = cef_opt_to_string(message);
            if msg == "__ONIYA_CROP_CANCEL__" {
                if let Ok(c) = self.ctrl.try_borrow() {
                    c.state.send_cmd(BrowserCmd::PluginRun { id: "screenshot".into() });
                }
                return 1;
            }
            if let Some(rest) = msg.strip_prefix("__ONIYA_FULL__:") {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(rest) {
                    let w = v.get("w").and_then(|n| n.as_f64()).unwrap_or(1280.0);
                    let h = v.get("h").and_then(|n| n.as_f64()).unwrap_or(800.0);
                    if let Ok(c) = self.ctrl.try_borrow() {
                        c.state.send_cmd(BrowserCmd::ScreenshotCapture {
                            mode: "full_clip".into(),
                            x: 0.0,
                            y: 0.0,
                            w,
                            h,
                        });
                    }
                }
                return 1;
            }
            if let Some(rest) = msg.strip_prefix("__ONIYA_CROP__:") {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(rest) {
                    let x = v.get("x").and_then(|n| n.as_f64()).unwrap_or(0.0);
                    let y = v.get("y").and_then(|n| n.as_f64()).unwrap_or(0.0);
                    let w = v.get("w").and_then(|n| n.as_f64()).unwrap_or(0.0);
                    let h = v.get("h").and_then(|n| n.as_f64()).unwrap_or(0.0);
                    if let Ok(c) = self.ctrl.try_borrow() {
                        c.state.send_cmd(BrowserCmd::ScreenshotCapture {
                            mode: "region".into(),
                            x,
                            y,
                            w,
                            h,
                        });
                    }
                }
                return 1;
            }
            0
        }
    }
}

wrap_cookie_access_filter! {
    pub struct AppCookieFilter {
        allow: bool,
    }
    impl CookieAccessFilter {
        fn can_send_cookie(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
            _cookie: Option<&Cookie>,
        ) -> ::std::os::raw::c_int {
            if self.allow { 1 } else { 0 }
        }

        fn can_save_cookie(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
            _response: Option<&mut Response>,
            _cookie: Option<&Cookie>,
        ) -> ::std::os::raw::c_int {
            if self.allow { 1 } else { 0 }
        }
    }
}

wrap_resource_request_handler! {
    pub struct TabResourceRequestHandler {
        state: Arc<AppState>,
        tab_id: String,
        base_url: String,
    }
    impl ResourceRequestHandler {
        fn cookie_access_filter(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
        ) -> Option<CookieAccessFilter> {
            let list = lock_or_recover(&self.state.plugins);
            let (allow, _) = server::cookies_policy(&list);
            if allow {
                None
            } else {
                Some(AppCookieFilter::new(false))
            }
        }

        fn on_before_resource_load(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _callback: Option<&mut Callback>,
        ) -> ReturnValue {
            let Some(req) = request else {
                return ReturnValue::CONTINUE;
            };
            let raw_url = CefString::from(&req.url()).to_string();
            if raw_url.is_empty()
                || raw_url.starts_with(&self.base_url)
                || raw_url.starts_with("devtools://")
                || raw_url.starts_with("data:")
            {
                return ReturnValue::CONTINUE;
            }
            let domain = extract_host(&raw_url);
            let is_crx = raw_url.contains("clients2.google.com/service/update2/crx")
                || raw_url.split('?').next().unwrap_or("").ends_with(".crx");
            let blocked = is_crx || self.state.is_blocked(&raw_url);
            self.state.record_request(OutgoingRequest {
                id: format!("{}", now_nanos()),
                tab_id: self.tab_id.clone(),
                page_host: String::new(),
                method: CefString::from(&req.method()).to_string(),
                res_type: resource_type_label(req.resource_type()).into(),
                url: raw_url,
                domain,
                status: 0,
                blocked,
                ts: now_millis(),
            });
            if blocked {
                ReturnValue::CANCEL
            } else {
                ReturnValue::CONTINUE
            }
        }

        fn on_resource_load_complete(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            response: Option<&mut Response>,
            _status: UrlrequestStatus,
            _received_content_length: i64,
        ) {
            if let (Some(req), Some(resp)) = (request, response) {
                let raw_url = CefString::from(&req.url()).to_string();
                let status = resp.status();
                if status > 0 {
                    self.state.update_status(&raw_url, status);
                }
            }
        }
    }
}

wrap_request_handler! {
    pub struct TabRequestHandler {
        state: Arc<AppState>,
        tab_id: String,
        base_url: String,
    }
    impl RequestHandler {
        fn resource_request_handler(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
            _is_navigation: ::std::os::raw::c_int,
            _is_download: ::std::os::raw::c_int,
            _request_initiator: Option<&CefString>,
            _disable_default_handling: Option<&mut ::std::os::raw::c_int>,
        ) -> Option<ResourceRequestHandler> {
            Some(TabResourceRequestHandler::new(
                self.state.clone(),
                self.tab_id.clone(),
                self.base_url.clone(),
            ))
        }
    }
}

wrap_load_handler! {
    pub struct TabLoadHandler {
        ctrl: SharedCtrl,
    }
    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            browser: Option<&mut Browser>,
            is_loading: ::std::os::raw::c_int,
            _can_go_back: ::std::os::raw::c_int,
            _can_go_forward: ::std::os::raw::c_int,
        ) {
            let Some(b) = browser else { return; };
            let bid = b.identifier();
            let loading = is_loading != 0;
            if let Ok(mut c) = self.ctrl.try_borrow_mut() {
                if let Some(entry) = c
                    .tabs
                    .iter_mut()
                    .find(|t| t.view.browser().map(|tb| tb.identifier()) == Some(bid))
                {
                    if entry.loading != loading {
                        entry.loading = loading;
                        c.sync_tabs();
                    }
                }
            } else if let Ok(c) = self.ctrl.try_borrow() {
                c.state.send_cmd(BrowserCmd::SetTabLoading { bid, loading });
            }
        }

        fn on_load_error(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            error_code: Errorcode,
            _error_text: Option<&CefString>,
            failed_url: Option<&CefString>,
        ) {
            if error_code == Errorcode::ABORTED {
                return;
            }
            let Some(f) = frame else { return; };
            if f.is_main() == 0 {
                return;
            }
            let url = cef_opt_to_string(failed_url);
            if url.is_empty() {
                return;
            }
            if let Some(b) = browser.as_ref() {
                let bid = b.identifier();
                if let Ok(mut c) = self.ctrl.try_borrow_mut() {
                    if let Some(entry) = c
                        .tabs
                        .iter_mut()
                        .find(|t| t.view.browser().map(|tb| tb.identifier()) == Some(bid))
                    {
                        if entry.url != url || entry.loading {
                            entry.url = url;
                            entry.loading = false;
                            c.sync_tabs();
                        }
                    }
                }
            }
        }

        fn on_load_end(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _http_status_code: ::std::os::raw::c_int,
        ) {
            let Some(f) = frame else { return; };
            if f.is_main() == 0 {
                return;
            }
            if let Some(b) = browser.as_ref() {
                let bid = b.identifier();
                if let Ok(mut c) = self.ctrl.try_borrow_mut() {
                    if let Some(entry) = c
                        .tabs
                        .iter_mut()
                        .find(|t| t.view.browser().map(|tb| tb.identifier()) == Some(bid))
                    {
                        if entry.loading {
                            entry.loading = false;
                            c.sync_tabs();
                        }
                    }
                } else if let Ok(c) = self.ctrl.try_borrow() {
                    c.state.send_cmd(BrowserCmd::SetTabLoading { bid, loading: false });
                }
            }
            let (dark, web_theme, scale, dock_pad, force_font, corners_js, rec_history, state) = {
                let Ok(c) = self.ctrl.try_borrow() else { return; };
                let rec = lock_or_recover(&c.state.plugins)
                    .iter()
                    .any(|p| p.id == "history" && p.installed && p.enabled);
                (
                    c.prefs.dark,
                    c.prefs.web_theme,
                    c.prefs.scale,
                    c.prefs.layout == "dock" && c.prefs.dock_float && !c.dock_collapsed,
                    c.prefs.force_font.clone(),
                    webpage_corners_js(&c.prefs),
                    rec,
                    c.state.clone(),
                )
            };
            if rec_history {
                let url_str = CefString::from(&f.url()).to_string();
                if !url_str.is_empty() && !url_str.starts_with("http://127.0.0.1:") {
                    let title = browser
                        .as_ref()
                        .and_then(|b| {
                            let c = self.ctrl.try_borrow().ok()?;
                            c.tabs
                                .iter()
                                .find(|t| t.view.browser().map(|tb| tb.identifier()) == Some(b.identifier()))
                                .map(|t| t.title.clone())
                        })
                        .unwrap_or_else(|| url_str.clone());
                    let ts = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let mut h = lock_or_recover(&state.history);
                    if h.first().map(|e| e.url.as_str()) != Some(url_str.as_str()) {
                        h.insert(0, server::HistoryEntry { url: url_str, title, ts });
                        if h.len() > 500 {
                            h.truncate(500);
                        }
                    }
                }
            }
            if (scale - 1.0).abs() > 0.01 {
                if let Some(b) = browser {
                    let zoom = scale.clamp(0.75, 2.5).ln() / 1.2_f64.ln();
                    apply_zoom(Some(b.clone()), zoom);
                }
            }
            let empty = cef_str("");
            let wt = cef_str(&webpage_theme_js(dark, web_theme));
            f.execute_java_script(Some(&wt), Some(&empty), 0);
            let dp = cef_str(&dock_pad_js(dock_pad, dark));
            f.execute_java_script(Some(&dp), Some(&empty), 0);
            if force_font != "none" && !force_font.is_empty() {
                let ff = cef_str(&force_font_js(&force_font));
                f.execute_java_script(Some(&ff), Some(&empty), 0);
            }
            let cr = cef_str(&corners_js);
            f.execute_java_script(Some(&cr), Some(&empty), 0);
            let js = cef_str(SWIPE_NAV_JS);
            f.execute_java_script(Some(&js), Some(&empty), 0);
        }
    }
}

wrap_life_span_handler! {
    pub struct TabLifeSpanHandler {
        ctrl: SharedCtrl,
        state: Arc<AppState>,
    }
    impl LifeSpanHandler {
        fn on_before_close(&self, browser: Option<&mut Browser>) {
            let Some(b) = browser else { return; };
            let bid = b.identifier();
            if let Ok(mut c) = self.ctrl.try_borrow_mut() {
                if let Some(pos) = c.closing_views.iter().position(|(id, _)| *id == bid) {
                    c.closing_views.remove(pos);
                }
            }
        }
        fn on_before_popup(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _popup_id: ::std::os::raw::c_int,
            target_url: Option<&CefString>,
            _target_frame_name: Option<&CefString>,
            _target_disposition: WindowOpenDisposition,
            _user_gesture: ::std::os::raw::c_int,
            _popup_features: Option<&PopupFeatures>,
            _window_info: Option<&mut WindowInfo>,
            _client: Option<&mut Option<Client>>,
            _settings: Option<&mut BrowserSettings>,
            _extra_info: Option<&mut Option<DictionaryValue>>,
            _no_javascript_access: Option<&mut ::std::os::raw::c_int>,
        ) -> ::std::os::raw::c_int {
            if let Some(u) = target_url {
                let s = u.to_string();
                if !s.is_empty() {
                    self.state.send_cmd(BrowserCmd::NewTab(s));
                }
            }
            1
        }
    }
}

wrap_client! {
    pub struct TabClient {
        ctrl: SharedCtrl,
        tab_id: String,
        state: Arc<AppState>,
        base_url: String,
    }
    impl Client {
        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(TabDisplayHandler::new(self.ctrl.clone(), self.tab_id.clone()))
        }
        fn keyboard_handler(&self) -> Option<KeyboardHandler> {
            Some(CmdKHandler::new(self.ctrl.clone()))
        }
        fn load_handler(&self) -> Option<LoadHandler> {
            Some(TabLoadHandler::new(self.ctrl.clone()))
        }
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(TabLifeSpanHandler::new(self.ctrl.clone(), self.state.clone()))
        }
        fn request_handler(&self) -> Option<RequestHandler> {
            Some(TabRequestHandler::new(
                self.state.clone(),
                self.tab_id.clone(),
                self.base_url.clone(),
            ))
        }
    }
}

wrap_client! {
    pub struct ChromeClient {
        ctrl: SharedCtrl,
    }
    impl Client {
        fn keyboard_handler(&self) -> Option<KeyboardHandler> {
            Some(CmdKHandler::new(self.ctrl.clone()))
        }
    }
}

wrap_browser_view_delegate! {
    pub struct AlloyViewDelegate {}
    impl ViewDelegate {}
    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}

wrap_browser_view_delegate! {
    pub struct ToolbarViewDelegate {
        ctrl: SharedCtrl,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            self.ctrl
                .try_borrow()
                .map(|c| c.toolbar_size())
                .unwrap_or(Size { width: 230, height: 78 })
        }
        fn minimum_size(&self, _view: Option<&mut View>) -> Size {
            self.ctrl
                .try_borrow()
                .map(|c| c.toolbar_size())
                .unwrap_or(Size { width: 230, height: 78 })
        }
        fn maximum_size(&self, _view: Option<&mut View>) -> Size {
            let Ok(c) = self.ctrl.try_borrow() else {
                return Size { width: 10000, height: 10000 };
            };
            let s = c.toolbar_size();
            if c.prefs.layout == "vertical" {
                Size { width: s.width, height: 10000 }
            } else {
                Size { width: 10000, height: s.height }
            }
        }
    }
    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}

wrap_browser_view_delegate! {
    pub struct AppDockViewDelegate {
        ctrl: SharedCtrl,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            self.ctrl
                .try_borrow()
                .map(|c| c.app_dock_size())
                .unwrap_or(Size { width: 46, height: 100 })
        }
        fn minimum_size(&self, _view: Option<&mut View>) -> Size {
            self.ctrl
                .try_borrow()
                .map(|c| c.app_dock_size())
                .unwrap_or(Size { width: 46, height: 100 })
        }
        fn maximum_size(&self, _view: Option<&mut View>) -> Size {
            let s = self
                .ctrl
                .try_borrow()
                .map(|c| c.app_dock_size())
                .unwrap_or(Size { width: 46, height: 100 });
            Size { width: s.width, height: 10000 }
        }
    }
    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}

wrap_browser_view_delegate! {
    pub struct BookmarkBarViewDelegate {
        ctrl: SharedCtrl,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            self.ctrl
                .try_borrow()
                .map(|c| c.bookmark_bar_size())
                .unwrap_or(Size { width: 100, height: 26 })
        }
        fn minimum_size(&self, _view: Option<&mut View>) -> Size {
            self.ctrl
                .try_borrow()
                .map(|c| c.bookmark_bar_size())
                .unwrap_or(Size { width: 100, height: 26 })
        }
        fn maximum_size(&self, _view: Option<&mut View>) -> Size {
            let s = self
                .ctrl
                .try_borrow()
                .map(|c| c.bookmark_bar_size())
                .unwrap_or(Size { width: 100, height: 26 });
            Size { width: 10000, height: s.height }
        }
    }
    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}

wrap_window_delegate! {
    pub struct MainWindowDelegate {
        ctrl: SharedCtrl,
    }
    impl ViewDelegate {}
    impl PanelDelegate {}
    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            let Some(win) = window else { return; };
            let win = win.clone();
            let base_url = self.ctrl.borrow().base_url.clone();
            let new_tab_url = self.ctrl.borrow().prefs.new_tab_url.clone();

            let mut chrome_client = ChromeClient::new(self.ctrl.clone());
            let mut tv_delegate = ToolbarViewDelegate::new(self.ctrl.clone());
            let toolbar_url = cef_str(&format!("{base_url}/index.html"));
            let settings = BrowserSettings::default();
            let Some(toolbar) = browser_view_create(
                Some(&mut chrome_client),
                Some(&toolbar_url),
                Some(&settings),
                None,
                None,
                Some(&mut tv_delegate),
            ) else {
                return;
            };
            let Some(content) = panel_create(None) else {
                return;
            };
            content.set_to_fill_layout();

            let title = cef_str("Oniya Browser");
            win.set_title(Some(&title));
            if let Some(mut img) = image_create() {
                if img.add_png(1.0, Some(ONIYA_ICON_PNG)) != 0 {
                    win.set_window_icon(Some(&mut img));
                    win.set_window_app_icon(Some(&mut img));
                }
            }

            {
                let mut c = self.ctrl.borrow_mut();
                c.main_window = Some(win.clone());
                c.toolbar_view = Some(toolbar);
                c.content_panel = Some(content);
                c.content_layout = None;
            }
            rebuild_layout(&self.ctrl);
            win.show();
            #[cfg(target_os = "linux")]
            if let Some(disp) = win.display() {
                self.ctrl.borrow_mut().saved_bounds = Some(Rect {
                    x: 80,
                    y: 50,
                    width: 1360,
                    height: 880,
                });
                let wa = disp.work_area();
                win.set_bounds(Some(&wa));
                win.layout();
            }
            #[cfg(not(target_os = "linux"))]
            win.maximize();
            self.ctrl.borrow().apply_chrome_prefs();
            create_tab(&self.ctrl, new_tab_url);
            let ov_info = {
                let c = self.ctrl.borrow();
                c.dock_overlay
                    .clone()
                    .map(|ov| (ov, c.prefs.scale, c.dock_collapsed, c.dock_pos))
            };
            if let Some((ov, scale, col, pos)) = ov_info {
                let r = dock_float_bounds(win.bounds(), scale, col, pos);
                ov.set_bounds(Some(&r));
                ov.set_visible(1);
            }
        }

        fn on_window_bounds_changed(&self, _window: Option<&mut Window>, _new_bounds: Option<&Rect>) {
            let Ok((win, content, ov_info)) = self.ctrl.try_borrow().map(|c| {
                (
                    c.main_window.clone(),
                    c.content_panel.clone(),
                    c.dock_overlay
                        .clone()
                        .map(|ov| (ov, c.prefs.scale, c.dock_collapsed, c.dock_pos)),
                )
            }) else {
                return;
            };
            if let Some(p) = content {
                p.layout();
            }
            if let Some(w) = win {
                w.layout();
                if let Some((ov, scale, col, pos)) = ov_info {
                    let r = dock_float_bounds(w.bounds(), scale, col, pos);
                    ov.set_bounds(Some(&r));
                    ov.set_visible(1);
                }
            }
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            let pops: Vec<Window> = self
                .ctrl
                .try_borrow()
                .map(|c| {
                    [&c.menu_popup, &c.modal_popup]
                        .into_iter()
                        .flatten()
                        .map(|p| p.window.clone())
                        .collect()
                })
                .unwrap_or_default();
            for w in pops {
                w.close();
            }
            quit_message_loop();
        }

        fn is_frameless(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }
        fn can_resize(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }
        fn can_maximize(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }
        fn can_minimize(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }
        fn can_close(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }
        fn initial_bounds(&self, _window: Option<&mut Window>) -> Rect {
            Rect {
                x: 80,
                y: 50,
                width: 1360,
                height: 880,
            }
        }
    }
}

wrap_window_delegate! {
    pub struct PopupWindowDelegate {
        ctrl: SharedCtrl,
        kind: &'static str,
        view: BrowserView,
        w: i32,
        h: i32,
    }
    impl ViewDelegate {}
    impl PanelDelegate {}
    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            if let Some(win) = window {
                let mut v: View = (&self.view).into();
                win.add_child_view(Some(&mut v));
            }
        }
        fn on_window_bounds_changed(&self, window: Option<&mut Window>, _new_bounds: Option<&Rect>) {
            if let Some(win) = window {
                win.layout();
            }
        }
        fn on_window_activation_changed(
            &self,
            _window: Option<&mut Window>,
            active: ::std::os::raw::c_int,
        ) {
            if active == 0 {
                let Ok(c) = self.ctrl.try_borrow() else { return; };
                let cmd = match self.kind {
                    "menu" => Some("close_menu"),
                    "modal" | "cmd" | "settings" | "inspector" | "cert" => {
                        let my_id = self.view.browser().map(|b| b.identifier());
                        let cur_id = c
                            .modal_popup
                            .as_ref()
                            .filter(|p| p.visible)
                            .and_then(|p| p.view.browser())
                            .map(|b| b.identifier());
                        if my_id.is_some() && my_id == cur_id {
                            Some("close_modal")
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if cmd.is_some() {
                    if let Some(act) = cmd {
                        c.state.send_cmd(BrowserCmd::Action(act.into()));
                    }
                }
            }
        }
        fn is_frameless(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }
        fn can_close(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }
        fn can_resize(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }
        fn initial_bounds(&self, _window: Option<&mut Window>) -> Rect {
            Rect {
                x: 200,
                y: 120,
                width: self.w,
                height: self.h,
            }
        }
    }
}

wrap_browser_process_handler! {
    pub struct OniyaBrowserProcessHandler {
        ctrl: SharedCtrl,
        rx: StdRc<mpsc::Receiver<BrowserCmd>>,
    }
    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            crate::browser::apply_dns_doh_prefs(&self.ctrl.borrow().state);
            let mut delegate = MainWindowDelegate::new(self.ctrl.clone());
            let _ = window_create_top_level(Some(&mut delegate));
            let mut pump = PumpTask::new(self.ctrl.clone(), self.rx.clone());
            post_delayed_task(ThreadId::UI, Some(&mut pump), 16);
        }
    }
}

wrap_app! {
    pub struct OniyaApp {
        webgpu: bool,
        doh_port: u16,
        ctrl: Option<SharedCtrl>,
        rx: Option<StdRc<mpsc::Receiver<BrowserCmd>>>,
    }
    impl App {
        fn on_before_command_line_processing(
            &self,
            _process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            let Some(cl) = command_line else { return; };
            #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
            let mut use_hw_gpu = self.webgpu;
            #[cfg(target_os = "linux")]
            {
                let in_wsl = std::env::var_os("WSL_DISTRO_NAME").is_some()
                    || std::path::Path::new("/mnt/wslg").exists();
                if in_wsl {
                    let oz_k = cef_str("ozone-platform");
                    let oz_v = cef_str("x11");
                    let shm = cef_str("disable-dev-shm-usage");
                    cl.append_switch_with_value(Some(&oz_k), Some(&oz_v));
                    cl.append_switch(Some(&shm));
                    if let Ok(scale) = std::env::var("ONIYA_SCALE") {
                        let dsf_k = cef_str("force-device-scale-factor");
                        let dsf_v = cef_str(&scale);
                        cl.append_switch_with_value(Some(&dsf_k), Some(&dsf_v));
                    }
                    if !std::path::Path::new("/dev/dri").exists() {
                        use_hw_gpu = false;
                    }
                }
            }
            if use_hw_gpu {
                let s1 = cef_str("enable-unsafe-webgpu");
                let s2 = cef_str("ignore-gpu-blocklist");
                let s3 = cef_str("enable-gpu-rasterization");
                let s4 = cef_str("disable-gpu-sandbox");
                cl.append_switch(Some(&s1));
                cl.append_switch(Some(&s2));
                cl.append_switch(Some(&s3));
                cl.append_switch(Some(&s4));
            } else {
                let s1 = cef_str("disable-gpu");
                let s2 = cef_str("disable-gpu-compositing");
                cl.append_switch(Some(&s1));
                cl.append_switch(Some(&s2));
            }
            let ov_k = cef_str("overscroll-history-navigation");
            let ov_v = cef_str("1");
            cl.append_switch_with_value(Some(&ov_k), Some(&ov_v));
            if self.doh_port > 0 {
                let pk = cef_str("proxy-server");
                let pv = cef_str(&format!("http://127.0.0.1:{}", self.doh_port));
                let bk = cef_str("proxy-bypass-list");
                let bv = cef_str("127.0.0.1;localhost;<local>");
                cl.append_switch_with_value(Some(&pk), Some(&pv));
                cl.append_switch_with_value(Some(&bk), Some(&bv));
            }
            for sw in [
                "disable-background-networking",
                "disable-background-mode",
                "disable-sync",
                "disable-extensions",
                "disable-component-update",
                "disable-default-apps",
                "disable-print-preview",
                "disable-speech-api",
                "disable-speech-synthesis-api",
                "disable-domain-reliability",
                "disable-client-side-phishing-detection",
                "disable-breakpad",
                "disable-crash-reporter",
                "disable-field-trial-config",
                "metrics-recording-only",
                "no-report-upload",
                "no-pings",
                "process-per-site",
                "enable-quic",
            ] {
                let s = cef_str(sw);
                cl.append_switch(Some(&s));
            }
            for (k, v) in [
                ("renderer-process-limit", "4"),
                ("disk-cache-size", "1"),
                ("media-cache-size", "1"),
                ("disable-features", "OptimizationGuideModelDownloading,OptimizationHints,OptimizationGuideOnDeviceModel,OnDeviceModelService,MediaRouter,DialMediaRouteProvider,Translate,BackForwardCache,AutofillServerCommunication,Btm,PrivacySandboxSettings4,BrowsingTopics,Fledge,InterestFeedContentSuggestions,SafeBrowsingAsyncRealTimeCheck,PasswordLeakDetection,NetworkTimeServiceQuerying,MetricsReporting"),
            ] {
                let ck = cef_str(k);
                let cv = cef_str(v);
                cl.append_switch_with_value(Some(&ck), Some(&cv));
            }
            for pl in server::load_plugins() {
                if !pl.installed || !pl.enabled {
                    continue;
                }
                let Some(manifest) = server::read_app_manifest(&pl.id) else {
                    continue;
                };
                let Some(switches) = manifest.get("switches").and_then(|s| s.as_object()) else {
                    continue;
                };
                let val = pl.value.trim();
                for (k, v) in switches {
                    let raw = v.as_str().unwrap_or("");
                    let resolved = raw.replace("{{value}}", val);
                    if resolved.trim().is_empty() {
                        continue;
                    }
                    let ck = cef_str(k);
                    let cv = cef_str(&resolved);
                    cl.append_switch_with_value(Some(&ck), Some(&cv));
                }
            }
        }

        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            match (&self.ctrl, &self.rx) {
                (Some(c), Some(r)) => Some(OniyaBrowserProcessHandler::new(c.clone(), r.clone())),
                _ => None,
            }
        }
    }
}
