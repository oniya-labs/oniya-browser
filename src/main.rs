mod server;

use cef::args::Args;
use cef::rc::Rc;
use cef::*;
use server::{
    extract_host, load_prefs, now_millis, now_nanos, start_server, AppState, BrowserCmd,
    OutgoingRequest, TabInfo, UiPrefs,
};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc as StdRc;
use std::sync::{mpsc, Arc};

struct EphemeralGuard(PathBuf);
impl Drop for EphemeralGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn resource_type_label(rt: ResourceType) -> &'static str {
    if rt == ResourceType::MAIN_FRAME {
        "main_frame"
    } else if rt == ResourceType::SUB_FRAME {
        "sub_frame"
    } else if rt == ResourceType::STYLESHEET {
        "stylesheet"
    } else if rt == ResourceType::SCRIPT {
        "script"
    } else if rt == ResourceType::IMAGE {
        "image"
    } else if rt == ResourceType::FONT_RESOURCE {
        "font"
    } else if rt == ResourceType::XHR {
        "xhr"
    } else if rt == ResourceType::PING {
        "ping"
    } else if rt == ResourceType::MEDIA {
        "media"
    } else {
        "other"
    }
}

const ONIYA_ICON_PNG: &[u8] = include_bytes!("../ui/assets/oniya-logo.png");

fn cef_str(s: &str) -> CefString {
    CefString::from(s)
}

fn cef_opt_to_string(s: Option<&CefString>) -> String {
    s.map(|v| v.to_string()).unwrap_or_default()
}

struct TabEntry {
    id: String,
    title: String,
    url: String,
    view: BrowserView,
}

struct PopupWin {
    window: Window,
    view: BrowserView,
    visible: bool,
}

struct Controller {
    state: Arc<AppState>,
    base_url: String,
    prefs: UiPrefs,
    sidebar_collapsed: bool,
    main_window: Option<Window>,
    toolbar_view: Option<BrowserView>,
    content_panel: Option<Panel>,
    content_layout: Option<BoxLayout>,
    tabs: Vec<TabEntry>,
    active_id: String,
    tab_seq: usize,
    menu_popup: Option<PopupWin>,
    inspector_popup: Option<PopupWin>,
    settings_popup: Option<PopupWin>,
    cmd_popup: Option<PopupWin>,
}

type SharedCtrl = StdRc<RefCell<Controller>>;

impl Controller {
    fn new(state: Arc<AppState>, base_url: String, prefs: UiPrefs) -> Self {
        Self {
            state,
            base_url,
            prefs,
            sidebar_collapsed: false,
            main_window: None,
            toolbar_view: None,
            content_panel: None,
            content_layout: None,
            tabs: Vec::new(),
            active_id: String::new(),
            tab_seq: 0,
            menu_popup: None,
            inspector_popup: None,
            settings_popup: None,
            cmd_popup: None,
        }
    }

    fn sync_tabs(&self) {
        let infos = self
            .tabs
            .iter()
            .map(|t| TabInfo {
                id: t.id.clone(),
                title: t.title.clone(),
                url: t.url.clone(),
                active: t.id == self.active_id,
            })
            .collect();
        self.state.set_tabs(infos);
    }

    fn active_browser(&self) -> Option<Browser> {
        self.tabs
            .iter()
            .find(|t| t.id == self.active_id)
            .and_then(|t| t.view.browser())
    }

    fn toolbar_browser(&self) -> Option<Browser> {
        self.toolbar_view.as_ref().and_then(|v| v.browser())
    }

    fn exec_js(browser: Option<Browser>, js: &str) {
        if let Some(b) = browser {
            if let Some(frame) = b.main_frame() {
                let code = cef_str(js);
                let empty = cef_str("");
                frame.execute_java_script(Some(&code), Some(&empty), 0);
            }
        }
    }

    fn toolbar_size(&self) -> Size {
        if self.prefs.layout == "vertical" {
            let w = if self.sidebar_collapsed { 54 } else { 230 };
            Size {
                width: w,
                height: 100,
            }
        } else {
            let h = if self.prefs.layout == "single" { 38 } else { 78 };
            Size {
                width: 100,
                height: h,
            }
        }
    }

    fn apply_chrome_prefs(&self) {
        let theme = if self.prefs.dark { "dark" } else { "light" };
        let is_vert = self.prefs.layout == "vertical"
            || self.prefs.position == "left"
            || self.prefs.position == "right";
        let is_single = self.prefs.layout == "single" && !is_vert;
        let prefs_json = serde_json::to_string(&self.prefs).unwrap_or_else(|_| "{}".into());

        let palette = match self.prefs.accent.as_str() {
            "blue" | "emerald" | "violet" | "rose" | "amber" => Some(self.prefs.accent.as_str()),
            _ => None,
        };
        let palette_js = match palette {
            Some(p) => format!(
                "document.documentElement.setAttribute('data-on-palette',{p});",
                p = serde_json::to_string(p).unwrap()
            ),
            None => "document.documentElement.removeAttribute('data-on-palette');".to_string(),
        };
        let js = format!(
            "document.documentElement.setAttribute('data-on-theme',{t});\
             document.documentElement.setAttribute('data-accent',{a});\
             {pal}\
             document.body.classList.toggle('raycast',{single});\
             document.body.classList.toggle('vertical',{vert});\
             document.body.classList.toggle('v-collapsed',{vcol});\
             document.body.classList.toggle('hide-pill',{hp});\
             window.__applyPrefs && window.__applyPrefs({pj});",
            t = serde_json::to_string(theme).unwrap(),
            a = serde_json::to_string(&self.prefs.accent).unwrap(),
            pal = palette_js,
            single = is_single,
            vert = is_vert,
            vcol = is_vert && self.sidebar_collapsed,
            hp = !self.prefs.show_pill,
            pj = prefs_json,
        );
        Self::exec_js(self.toolbar_browser(), &js);

        let popup_js = format!(
            "document.documentElement.setAttribute('data-on-theme',{t});\
             document.documentElement.setAttribute('data-accent',{a});\
             {pal}",
            t = serde_json::to_string(theme).unwrap(),
            a = serde_json::to_string(&self.prefs.accent).unwrap(),
            pal = palette_js,
        );
        for p in [
            &self.menu_popup,
            &self.inspector_popup,
            &self.settings_popup,
            &self.cmd_popup,
        ]
        .into_iter()
        .flatten()
        {
            Self::exec_js(p.view.browser(), &popup_js);
        }
    }
}

fn rebuild_layout(ctrl: &SharedCtrl) {
    let (win, toolbar, content, tabs, active_id, is_vert, pos) = {
        let c = ctrl.borrow();
        let (Some(win), Some(toolbar), Some(content)) = (
            c.main_window.clone(),
            c.toolbar_view.clone(),
            c.content_panel.clone(),
        ) else {
            return;
        };
        let tabs: Vec<(String, BrowserView)> =
            c.tabs.iter().map(|t| (t.id.clone(), t.view.clone())).collect();
        (
            win,
            toolbar,
            content,
            tabs,
            c.active_id.clone(),
            c.prefs.layout == "vertical",
            c.prefs.position.clone(),
        )
    };

    // Update active tab visibility inside content FillLayout
    for (id, view) in tabs {
        view.set_visible(if id == active_id { 1 } else { 0 });
    }

    let settings = BoxLayoutSettings {
        horizontal: if is_vert { 1 } else { 0 },
        cross_axis_alignment: AxisAlignment::STRETCH,
        ..Default::default()
    };

    win.remove_all_child_views();
    let layout = win.set_to_box_layout(Some(&settings));

    let mut toolbar_v: View = (&toolbar).into();
    let mut content_v: View = (&content).into();
    let first_content = (is_vert && pos == "right") || (!is_vert && pos == "bottom");

    if first_content {
        win.add_child_view(Some(&mut content_v));
        win.add_child_view(Some(&mut toolbar_v));
    } else {
        win.add_child_view(Some(&mut toolbar_v));
        win.add_child_view(Some(&mut content_v));
    }

    if let Some(layout) = layout {
        layout.set_flex_for_view(Some(&mut toolbar_v), 0);
        layout.set_flex_for_view(Some(&mut content_v), 1);
    }

    // Ensure content panel uses FillLayout so the active tab fills it exactly
    content.set_to_fill_layout();
    content.layout();
    win.layout();
}

fn create_tab(ctrl: &SharedCtrl, target_url: String) {
    let (id, state, base_url, content_panel) = {
        let mut c = ctrl.borrow_mut();
        c.tab_seq += 1;
        let id = format!("tab-{}", c.tab_seq);
        (id, c.state.clone(), c.base_url.clone(), c.content_panel.clone())
    };
    let Some(panel) = content_panel else {
        return;
    };

    let mut client = TabClient::new(ctrl.clone(), id.clone(), state, base_url);
    let mut tab_view_del = AlloyViewDelegate::new();
    let url = cef_str(&target_url);
    let settings = BrowserSettings::default();
    let Some(bview) = browser_view_create(
        Some(&mut client),
        Some(&url),
        Some(&settings),
        None,
        None,
        Some(&mut tab_view_del),
    ) else {
        return;
    };

    {
        let mut c = ctrl.borrow_mut();
        let mut view_as_view: View = (&bview).into();
        panel.add_child_view(Some(&mut view_as_view));
        c.tabs.push(TabEntry {
            id: id.clone(),
            title: "Loading...".into(),
            url: target_url,
            view: bview,
        });
        c.active_id = id;
        c.sync_tabs();
    }
    rebuild_layout(ctrl);
}

fn switch_tab(ctrl: &SharedCtrl, id: &str) {
    {
        let mut c = ctrl.borrow_mut();
        if !c.tabs.iter().any(|t| t.id == id) {
            return;
        }
        c.active_id = id.to_string();
        c.sync_tabs();
    }
    rebuild_layout(ctrl);
}

fn close_tab(ctrl: &SharedCtrl, id: &str) {
    {
        let mut c = ctrl.borrow_mut();
        if c.tabs.len() <= 1 {
            return;
        }
        let Some(idx) = c.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let victim = c.tabs.remove(idx);
        if let Some(p) = &c.content_panel {
            let mut v: View = (&victim.view).into();
            p.remove_child_view(Some(&mut v));
        }
        if let Some(b) = victim.view.browser() {
            if let Some(host) = b.host() {
                host.close_browser(1);
            }
        }
        if c.active_id == id {
            let next = idx.min(c.tabs.len() - 1);
            c.active_id = c.tabs[next].id.clone();
        }
        c.sync_tabs();
    }
    rebuild_layout(ctrl);
}

fn ensure_popup(ctrl: &SharedCtrl, kind: &'static str, path: &str, w: i32, h: i32) {
    let already = {
        let c = ctrl.borrow();
        match kind {
            "menu" => c.menu_popup.is_some(),
            "inspector" => c.inspector_popup.is_some(),
            "settings" => c.settings_popup.is_some(),
            "cmd" => c.cmd_popup.is_some(),
            _ => true,
        }
    };
    if already {
        return;
    }
    let url_str = format!("{}/{}", ctrl.borrow().base_url, path);
    let url = cef_str(&url_str);
    let settings = BrowserSettings::default();
    let mut client = ChromeClient::new(ctrl.clone());
    let mut pop_del = AlloyViewDelegate::new();
    let Some(bview) = browser_view_create(
        Some(&mut client),
        Some(&url),
        Some(&settings),
        None,
        None,
        Some(&mut pop_del),
    ) else {
        return;
    };
    let mut delegate = PopupWindowDelegate::new(ctrl.clone(), kind, bview.clone(), w, h);
    let Some(win) = window_create_top_level(Some(&mut delegate)) else {
        return;
    };
    win.set_always_on_top(1);
    let pop = PopupWin {
        window: win,
        view: bview,
        visible: false,
    };
    let mut c = ctrl.borrow_mut();
    match kind {
        "menu" => c.menu_popup = Some(pop),
        "inspector" => c.inspector_popup = Some(pop),
        "settings" => c.settings_popup = Some(pop),
        "cmd" => c.cmd_popup = Some(pop),
        _ => {}
    }
}

fn show_popup_at(ctrl: &SharedCtrl, kind: &'static str, x: i32, y: i32, w: i32, h: i32, js: Option<&str>) {
    let target = {
        let mut c = ctrl.borrow_mut();
        let pop = match kind {
            "menu" => c.menu_popup.as_mut(),
            "inspector" => c.inspector_popup.as_mut(),
            "settings" => c.settings_popup.as_mut(),
            "cmd" => c.cmd_popup.as_mut(),
            _ => None,
        };
        pop.map(|p| {
            p.visible = true;
            (p.window.clone(), p.view.clone())
        })
    };
    if let Some((win, view)) = target {
        win.set_bounds(Some(&Rect { x, y, width: w, height: h }));
        win.show();
        if let Some(code) = js {
            Controller::exec_js(view.browser(), code);
        }
    }
}

fn hide_popup(ctrl: &SharedCtrl, kind: &'static str, js: Option<&str>) {
    let target = {
        let mut c = ctrl.borrow_mut();
        let pop = match kind {
            "menu" => c.menu_popup.as_mut(),
            "inspector" => c.inspector_popup.as_mut(),
            "settings" => c.settings_popup.as_mut(),
            "cmd" => c.cmd_popup.as_mut(),
            _ => None,
        };
        pop.and_then(|p| {
            if !p.visible {
                return None;
            }
            p.visible = false;
            Some((p.window.clone(), p.view.clone()))
        })
    };
    if let Some((win, view)) = target {
        if let Some(code) = js {
            Controller::exec_js(view.browser(), code);
        }
        win.hide();
    }
}

fn open_cmd(ctrl: &SharedCtrl) {
    ensure_popup(ctrl, "cmd", "cmd.html", 560, 410);
    hide_popup(ctrl, "menu", None);
    let bounds = ctrl.borrow().main_window.as_ref().map(|w| w.bounds()).unwrap_or(Rect {
        x: 80,
        y: 50,
        width: 1360,
        height: 880,
    });
    let w = 560;
    let h = 410;
    let x = bounds.x + (bounds.width - w) / 2;
    let y = bounds.y + ((bounds.height - h) / 3).max(56);
    show_popup_at(
        ctrl,
        "cmd",
        x,
        y,
        w,
        h,
        Some("window.__openCmd && window.__openCmd();"),
    );
}

fn toggle_cmd(ctrl: &SharedCtrl) {
    let vis = ctrl
        .borrow()
        .cmd_popup
        .as_ref()
        .map(|p| p.visible)
        .unwrap_or(false);
    if vis {
        hide_popup(ctrl, "cmd", None);
    } else {
        open_cmd(ctrl);
    }
}

fn handle_cmd(ctrl: &SharedCtrl, cmd: BrowserCmd) {
    match cmd {
        BrowserCmd::Navigate(url) => {
            if let Some(b) = ctrl.borrow().active_browser() {
                if let Some(f) = b.main_frame() {
                    let u = cef_str(&url);
                    f.load_url(Some(&u));
                }
            }
        }
        BrowserCmd::NewTab(url) => create_tab(ctrl, url),
        BrowserCmd::SwitchTab(id) => switch_tab(ctrl, &id),
        BrowserCmd::CloseTab(id) => close_tab(ctrl, &id),
        BrowserCmd::Dpi(_scale) => {
            ctrl.borrow().apply_chrome_prefs();
        }
        BrowserCmd::ModalMove { dx, dy } => {
            if let Some(p) = &ctrl.borrow().inspector_popup {
                let b = p.window.bounds();
                p.window.set_bounds(Some(&Rect {
                    x: b.x + dx as i32,
                    y: b.y + dy as i32,
                    width: b.width,
                    height: b.height,
                }));
            }
        }
        BrowserCmd::PrefsUpdated(p) => {
            let layout_changed = {
                let mut c = ctrl.borrow_mut();
                let lc = c.prefs.layout != p.layout || c.prefs.position != p.position;
                c.prefs = p;
                lc
            };
            if layout_changed {
                rebuild_layout(ctrl);
            }
            ctrl.borrow().apply_chrome_prefs();
        }
        BrowserCmd::MenuAt { x, y, w, h } => {
            ensure_popup(ctrl, "menu", "menu.html", 236, 222);
            let vis = ctrl
                .borrow()
                .menu_popup
                .as_ref()
                .map(|p| p.visible)
                .unwrap_or(false);
            if vis {
                hide_popup(ctrl, "menu", None);
                return;
            }
            let (wb, is_vert, pos, tw) = {
                let c = ctrl.borrow();
                let wb = c.main_window.as_ref().map(|win| win.bounds()).unwrap_or_default();
                let tw = c
                    .toolbar_view
                    .as_ref()
                    .map(|tv| tv.bounds().width)
                    .unwrap_or(230);
                let is_vert = c.prefs.layout == "vertical"
                    || c.prefs.position == "left"
                    || c.prefs.position == "right";
                (wb, is_vert, c.prefs.position.clone(), tw)
            };
            let mw = 236;
            let mh = 222;
            let (px, py) = if is_vert {
                let px = if pos == "right" {
                    wb.x + wb.width - tw - mw - 6
                } else {
                    wb.x + tw + 6
                };
                let py = (wb.y + y as i32).min(wb.y + wb.height - mh - 8);
                (px, py)
            } else if pos == "bottom" {
                let px = (wb.x + (x + w) as i32 - mw).max(wb.x + 8);
                let th = ctrl
                    .borrow()
                    .toolbar_view
                    .as_ref()
                    .map(|tv| tv.bounds().height)
                    .unwrap_or(38);
                (px, wb.y + wb.height - th - mh - 4)
            } else {
                let px = (wb.x + (x + w) as i32 - mw).max(wb.x + 8);
                (px, wb.y + (y + h) as i32 + 4)
            };
            show_popup_at(
                ctrl,
                "menu",
                px,
                py,
                mw,
                mh,
                Some("window.__refreshMenu && window.__refreshMenu();"),
            );
        }
        BrowserCmd::Action(act) => match act.as_str() {
            "win_min" => {
                if let Some(w) = &ctrl.borrow().main_window {
                    w.minimize();
                }
            }
            "win_max" => {
                if let Some(w) = &ctrl.borrow().main_window {
                    if w.is_maximized() != 0 {
                        w.restore();
                    } else {
                        w.maximize();
                    }
                }
            }
            "win_close" => {
                if let Some(w) = &ctrl.borrow().main_window {
                    w.close();
                }
            }
            "back" => {
                if let Some(b) = ctrl.borrow().active_browser() {
                    if b.can_go_back() != 0 {
                        b.go_back();
                    }
                }
            }
            "forward" => {
                if let Some(b) = ctrl.borrow().active_browser() {
                    if b.can_go_forward() != 0 {
                        b.go_forward();
                    }
                }
            }
            "reload" => {
                if let Some(b) = ctrl.borrow().active_browser() {
                    b.reload();
                }
            }
            "open_cmd" => open_cmd(ctrl),
            "close_cmd" => hide_popup(ctrl, "cmd", None),
            "close_menu" => hide_popup(ctrl, "menu", None),
            "open_settings" => {
                ensure_popup(ctrl, "settings", "settings.html", 560, 500);
                hide_popup(ctrl, "menu", None);
                let wb = ctrl.borrow().main_window.as_ref().map(|w| w.bounds()).unwrap_or_default();
                let w = 560;
                let h = 500;
                show_popup_at(
                    ctrl,
                    "settings",
                    wb.x + (wb.width - w) / 2,
                    wb.y + (wb.height - h) / 2,
                    w,
                    h,
                    None,
                );
            }
            "close_settings" => hide_popup(ctrl, "settings", None),
            "open_inspector" => {
                ensure_popup(ctrl, "inspector", "inspector.html", 960, 590);
                hide_popup(ctrl, "menu", None);
                let wb = ctrl.borrow().main_window.as_ref().map(|w| w.bounds()).unwrap_or_default();
                let w = 960.min((wb.width - 80).max(520));
                let h = 590.min((wb.height - 80).max(380));
                show_popup_at(
                    ctrl,
                    "inspector",
                    wb.x + (wb.width - w) / 2,
                    wb.y + (wb.height - h) / 2,
                    w,
                    h,
                    Some("window.__setInspectorVisible && window.__setInspectorVisible(true);"),
                );
            }
            "close_inspector" => {
                hide_popup(
                    ctrl,
                    "inspector",
                    Some("window.__setInspectorVisible && window.__setInspectorVisible(false);"),
                );
            }
            "toggle_collapse" => {
                {
                    let mut c = ctrl.borrow_mut();
                    c.sidebar_collapsed = !c.sidebar_collapsed;
                }
                rebuild_layout(ctrl);
                ctrl.borrow().apply_chrome_prefs();
            }
            "toggle_theme" => {
                let mut c = ctrl.borrow_mut();
                c.prefs.dark = !c.prefs.dark;
                server::save_prefs(&c.prefs);
                *c.state.prefs.lock().unwrap() = c.prefs.clone();
                c.apply_chrome_prefs();
            }
            _ => {}
        },
    }
}

wrap_task! {
    struct PumpTask {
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
    struct CmdKHandler {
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
                if ev.type_ == KeyEventType::RAWKEYDOWN
                    && mod_down
                    && (ev.windows_key_code == b'K' as i32 || ev.windows_key_code == b'k' as i32)
                {
                    if let Some(sc) = is_keyboard_shortcut {
                        *sc = 1;
                    }
                    toggle_cmd(&self.ctrl);
                    return 1;
                }
            }
            0
        }
    }
}

wrap_display_handler! {
    struct TabDisplayHandler {
        ctrl: SharedCtrl,
        tab_id: String,
    }
    impl DisplayHandler {
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            let t = cef_opt_to_string(title);
            if t.is_empty() {
                return;
            }
            let mut c = self.ctrl.borrow_mut();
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
            let mut c = self.ctrl.borrow_mut();
            if let Some(entry) = c.tabs.iter_mut().find(|x| x.id == self.tab_id) {
                if entry.url != u {
                    entry.url = u;
                    c.sync_tabs();
                }
            }
        }
    }
}

wrap_resource_request_handler! {
    struct TabResourceRequestHandler {
        state: Arc<AppState>,
        tab_id: String,
        base_url: String,
    }
    impl ResourceRequestHandler {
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
            let blocked = self.state.is_blocked(&raw_url);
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
    struct TabRequestHandler {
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
    struct TabLoadHandler {}
    impl LoadHandler {
        fn on_load_end(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _http_status_code: ::std::os::raw::c_int,
        ) {
            let Some(f) = frame else { return; };
            if f.is_main() == 0 {
                return;
            }
            let js = cef_str(
                r#"(()=>{if(window.__oniyaSwipeInit)return;window.__oniyaSwipeInit=true;
const host=document.createElement("div");host.style.cssText="all:initial;position:fixed;inset:0;pointer-events:none;z-index:2147483647";
const sh=host.attachShadow({mode:"open"});
const st=document.createElement("style");
st.textContent=`.p{position:fixed;top:50%;width:46px;height:46px;border-radius:999px;display:flex;align-items:center;justify-content:center;background:rgba(20,23,29,.88);color:#e2e8f0;box-shadow:0 10px 28px rgba(0,0,0,.38);backdrop-filter:blur(12px);opacity:0;transition:transform 280ms cubic-bezier(.34,1.56,.64,1),opacity 180ms ease,background 160ms ease,color 160ms ease}.p.l{left:-56px;transform:translate3d(0,-50%,0) scale(.75)}.p.r{right:-56px;transform:translate3d(0,-50%,0) scale(.75)}.p.ready{background:#2563eb;color:#fff}.p svg.ring{position:absolute;inset:0;width:46px;height:46px;transform:rotate(-90deg)}.p svg.ring circle{fill:none;stroke:rgba(255,255,255,.16);stroke-width:2.5}.p svg.ring circle.fg{stroke:#60a5fa;stroke-dasharray:126;stroke-dashoffset:126;stroke-linecap:round;transition:stroke 140ms ease}.p.ready svg.ring circle.fg{stroke:#fff}.p svg.arr{width:19px;height:19px;stroke:currentColor;fill:none;stroke-width:2.2;stroke-linecap:round;stroke-linejoin:round;position:relative;z-index:1}`;
sh.appendChild(st);
const mk=(cls,d)=>{const el=document.createElement("div");el.className="p "+cls;el.innerHTML=`<svg class="ring" viewBox="0 0 46 46"><circle cx="23" cy="23" r="20"/><circle class="fg" cx="23" cy="23" r="20"/></svg><svg class="arr" viewBox="0 0 24 24">${d}</svg>`;return el;};
const pl=mk("l",'<path d="M19 12H5"/><path d="m12 19-7-7 7-7"/>');
const pr=mk("r",'<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>');
const fgl=pl.querySelector(".fg"),fgr=pr.querySelector(".fg");
sh.appendChild(pl);sh.appendChild(pr);
(document.documentElement||document.body).appendChild(host);
const TH=155,C=126;let acc=0,dir=0,tmr=0,lock=0,wasReady=false;
const hide=(el,fg,side)=>{el.style.transition="";el.style.opacity="0";el.classList.remove("ready");el.style.transform="translate3d(0,-50%,0) scale(.75)";fg.style.strokeDashoffset=String(C);};
const upd=(el,fg,side,amt)=>{const raw=Math.min(1,amt/TH);const p=Math.pow(raw,0.78);const ready=amt>=TH;const dx=p*80+(ready?6:0);const sc=0.78+p*0.26+(ready&&!wasReady?0.08:0);el.style.transition=ready&&!wasReady?"transform 220ms cubic-bezier(.34,1.56,.64,1)":"none";el.style.opacity=String(Math.min(1,raw*1.35));el.style.transform=`translate3d(${side==="l"?dx:-dx}px,-50%,0) scale(${sc})`;el.classList.toggle("ready",ready);fg.style.strokeDashoffset=String(C*(1-raw));wasReady=ready;};
const reset=()=>{clearTimeout(tmr);const d=dir,a=Math.abs(acc);acc=0;dir=0;wasReady=false;if(a>=TH){lock=Date.now();if(d<0)history.back();else if(d>0)history.forward();}hide(pl,fgl,"l");hide(pr,fgr,"r");};
window.addEventListener("wheel",(e)=>{if(e.ctrlKey||Math.abs(e.deltaX)<=Math.abs(e.deltaY)*1.25)return;const now=Date.now();if(now-lock<650)return;const el=document.scrollingElement||document.documentElement;const maxX=Math.max(0,(el.scrollWidth||0)-(window.innerWidth||0));const atL=(el.scrollLeft||0)<=1;const atR=(el.scrollLeft||0)>=maxX-1;if((e.deltaX<0&&atL)||(e.deltaX>0&&atR)){dir=e.deltaX<0?-1:1;acc=dir<0?Math.min(0,acc+e.deltaX):Math.max(0,acc+e.deltaX);if(dir<0){hide(pr,fgr,"r");upd(pl,fgl,"l",Math.abs(acc));}else{hide(pl,fgl,"l");upd(pr,fgr,"r",Math.abs(acc));}clearTimeout(tmr);tmr=setTimeout(reset,160);}else if(dir!==0){reset();}},{passive:true});})();"#,
            );
            let empty = cef_str("");
            f.execute_java_script(Some(&js), Some(&empty), 0);
        }
    }
}

wrap_client! {
    struct TabClient {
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
            Some(TabLoadHandler::new())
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
    struct ChromeClient {
        ctrl: SharedCtrl,
    }
    impl Client {
        fn keyboard_handler(&self) -> Option<KeyboardHandler> {
            Some(CmdKHandler::new(self.ctrl.clone()))
        }
    }
}

wrap_browser_view_delegate! {
    struct AlloyViewDelegate {}
    impl ViewDelegate {}
    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}

wrap_browser_view_delegate! {
    struct ToolbarViewDelegate {
        ctrl: SharedCtrl,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            self.ctrl.borrow().toolbar_size()
        }
        fn minimum_size(&self, _view: Option<&mut View>) -> Size {
            self.ctrl.borrow().toolbar_size()
        }
        fn maximum_size(&self, _view: Option<&mut View>) -> Size {
            let s = self.ctrl.borrow().toolbar_size();
            if self.ctrl.borrow().prefs.layout == "vertical" {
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

wrap_window_delegate! {
    struct MainWindowDelegate {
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

            // Set proper window title and Oniya logo icon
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
            self.ctrl.borrow().apply_chrome_prefs();
            create_tab(&self.ctrl, new_tab_url);
        }

        fn on_window_bounds_changed(&self, _window: Option<&mut Window>, _new_bounds: Option<&Rect>) {
            let (win, content) = {
                let c = self.ctrl.borrow();
                (c.main_window.clone(), c.content_panel.clone())
            };
            if let Some(p) = content {
                p.layout();
            }
            if let Some(w) = win {
                w.layout();
            }
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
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
    struct PopupWindowDelegate {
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
        fn on_window_activation_changed(
            &self,
            _window: Option<&mut Window>,
            active: ::std::os::raw::c_int,
        ) {
            if active == 0 && (self.kind == "menu" || self.kind == "cmd") {
                hide_popup(&self.ctrl, self.kind, None);
            }
        }
        fn is_frameless(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }
        fn can_close(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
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
    struct OniyaBrowserProcessHandler {
        ctrl: SharedCtrl,
        rx: StdRc<mpsc::Receiver<BrowserCmd>>,
    }
    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            let mut delegate = MainWindowDelegate::new(self.ctrl.clone());
            let _ = window_create_top_level(Some(&mut delegate));
            let mut pump = PumpTask::new(self.ctrl.clone(), self.rx.clone());
            post_delayed_task(ThreadId::UI, Some(&mut pump), 16);
        }
    }
}

wrap_app! {
    struct OniyaApp {
        webgpu: bool,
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
            if self.webgpu {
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
            let bg = cef_str("disable-background-networking");
            let sy = cef_str("disable-sync");
            let ov_k = cef_str("overscroll-history-navigation");
            let ov_v = cef_str("1");
            cl.append_switch(Some(&bg));
            cl.append_switch(Some(&sy));
            cl.append_switch_with_value(Some(&ov_k), Some(&ov_v));
        }

        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            match (&self.ctrl, &self.rx) {
                (Some(c), Some(r)) => Some(OniyaBrowserProcessHandler::new(c.clone(), r.clone())),
                _ => None,
            }
        }
    }
}

fn main() {
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    let args = Args::new();
    let prefs = load_prefs();

    // Early subprocess dispatch for renderer/GPU/utility helper processes
    let mut sub_app = OniyaApp::new(prefs.webgpu, None, None);
    let code = execute_process(Some(args.as_main_args()), Some(&mut sub_app), std::ptr::null_mut());
    if code >= 0 {
        std::process::exit(code);
    }

    // True ephemeral temp profile wiped automatically on exit
    let ephemeral_dir = std::env::temp_dir().join(format!("oniya-ephemeral-{}", std::process::id()));
    let _ = std::fs::create_dir_all(ephemeral_dir.join("cache"));
    let _ephemeral_guard = EphemeralGuard(ephemeral_dir.clone());

    let (cmd_tx, cmd_rx) = mpsc::channel::<BrowserCmd>();
    let state = AppState::new(prefs.clone(), cmd_tx);
    let base_url = start_server(state.clone()).expect("failed to start embedded UI/API server");

    let ctrl = StdRc::new(RefCell::new(Controller::new(state, base_url, prefs.clone())));
    let mut app = OniyaApp::new(prefs.webgpu, Some(ctrl), Some(StdRc::new(cmd_rx)));

    let settings = Settings {
        no_sandbox: 1,
        locale: cef_str("en-US"),
        accept_language_list: cef_str("en-US,en"),
        root_cache_path: cef_str(&ephemeral_dir.to_string_lossy()),
        cache_path: cef_str(&ephemeral_dir.join("cache").to_string_lossy()),
        persist_session_cookies: 0,
        ..Default::default()
    };

    if initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut app),
        std::ptr::null_mut(),
    ) == 0
    {
        panic!("CEF initialize failed");
    }

    run_message_loop();
    shutdown();
}
