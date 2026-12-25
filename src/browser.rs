use cef::*;
use std::cell::RefCell;
use std::rc::Rc as StdRc;
use std::sync::Arc;

use crate::cef_handlers::{AlloyViewDelegate, AppDockViewDelegate, BookmarkBarViewDelegate, CaptureObserver, ChromeClient, CookieCollector, PopupWindowDelegate, TabClient};
use crate::inject::{
    dock_pad_js, force_font_js, webpage_corners_js, webpage_theme_js,
};
use crate::server::{
    self, lock_or_recover, to_json_string, AppState, BrowserCmd, TabInfo, UiPrefs,
};

pub const ONIYA_ICON_PNG: &[u8] = include_bytes!("../ui/assets/oniya-logo.png");

/// Applies the active `dns_doh` and `vpn_proxy` state directly to the embedded local tunnel.
pub fn apply_dns_doh_prefs(state: &server::AppState) {
    let list = lock_or_recover(&state.plugins);
    let (enabled, template) = server::dns_doh_config(&list);
    let connected = enabled && state.doh_connected.load(std::sync::atomic::Ordering::Relaxed);
    let (vpn_en, vpn_url) = server::vpn_proxy_config(&list);
    let vpn_conn = vpn_en && state.vpn_connected.load(std::sync::atomic::Ordering::Relaxed);
    drop(list);
    if let Some(dp) = state.doh_proxy.get() {
        if !template.is_empty() {
            dp.set_url(template);
        }
        dp.set_enabled(connected);
        let upstream = if vpn_conn {
            crate::doh_proxy::parse_upstream_proxy(&vpn_url).ok()
        } else {
            None
        };
        dp.set_upstream(upstream);
    }
}

pub fn cef_str(s: &str) -> CefString {
    CefString::from(s)
}

pub fn cef_opt_to_string(s: Option<&CefString>) -> String {
    s.map(|v| v.to_string()).unwrap_or_default()
}

pub fn resource_type_label(rt: ResourceType) -> &'static str {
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

pub struct TabEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub loading: bool,
    pub view: BrowserView,
}

pub struct PopupWin {
    pub window: Window,
    pub view: BrowserView,
    pub visible: bool,
}

pub struct Controller {
    pub state: Arc<AppState>,
    pub base_url: String,
    pub prefs: UiPrefs,
    pub sidebar_collapsed: bool,
    pub dock_collapsed: bool,
    pub dock_pos: Option<(i32, i32)>,
    pub saved_bounds: Option<Rect>,
    pub main_window: Option<Window>,
    pub toolbar_view: Option<BrowserView>,
    pub app_dock_view: Option<BrowserView>,
    pub bookmark_bar_view: Option<BrowserView>,
    pub center_panel: Option<Panel>,
    pub body_panel: Option<Panel>,
    pub content_panel: Option<Panel>,
    pub content_layout: Option<BoxLayout>,
    pub tabs: Vec<TabEntry>,
    pub closing_views: Vec<(i32, BrowserView)>,
    pub active_id: String,
    pub tab_seq: usize,
    pub menu_popup: Option<PopupWin>,
    pub modal_popup: Option<PopupWin>,
    pub modal_kind: &'static str,
    pub modal_size: (i32, i32),
    pub dock_overlay: Option<OverlayController>,
    pub dev_tools_reg: Option<Registration>,
}

pub type SharedCtrl = StdRc<RefCell<Controller>>;

impl Controller {
    pub fn new(state: Arc<AppState>, base_url: String, prefs: UiPrefs) -> Self {
        Self {
            state,
            base_url,
            prefs,
            sidebar_collapsed: false,
            dock_collapsed: false,
            dock_pos: None,
            saved_bounds: None,
            main_window: None,
            toolbar_view: None,
            app_dock_view: None,
            bookmark_bar_view: None,
            center_panel: None,
            body_panel: None,
            content_panel: None,
            content_layout: None,
            tabs: Vec::new(),
            closing_views: Vec::new(),
            active_id: String::new(),
            tab_seq: 0,
            menu_popup: None,
            modal_popup: None,
            modal_kind: "",
            modal_size: (0, 0),
            dock_overlay: None,
            dev_tools_reg: None,
        }
    }

    pub fn sync_tabs(&self) {
        let infos = self
            .tabs
            .iter()
            .map(|t| TabInfo {
                id: t.id.clone(),
                title: t.title.clone(),
                url: t.url.clone(),
                active: t.id == self.active_id,
                loading: t.loading,
            })
            .collect();
        self.state.set_tabs(infos);
    }

    pub fn active_browser(&self) -> Option<Browser> {
        self.tabs
            .iter()
            .find(|t| t.id == self.active_id)
            .and_then(|t| t.view.browser())
    }

    pub fn active_url(&self) -> String {
        self.tabs
            .iter()
            .find(|t| t.id == self.active_id)
            .map(|t| t.url.clone())
            .unwrap_or_default()
    }

    pub fn toolbar_browser(&self) -> Option<Browser> {
        self.toolbar_view.as_ref().and_then(|v| v.browser())
    }

    pub fn exec_js(browser: Option<Browser>, js: &str) {
        if let Some(b) = browser {
            if let Some(frame) = b.main_frame() {
                let code = cef_str(js);
                let empty = cef_str("");
                frame.execute_java_script(Some(&code), Some(&empty), 0);
            }
        }
    }

    pub fn app_dock_size(&self) -> Size {
        let s = self.prefs.scale.clamp(0.75, 2.5);
        Size {
            width: (46.0 * s).round() as i32,
            height: 100,
        }
    }

    pub fn bookmark_bar_size(&self) -> Size {
        let s = self.prefs.scale.clamp(0.75, 2.5);
        Size {
            width: 100,
            height: (30.0 * s).round() as i32,
        }
    }

    pub fn show_bookmark_bar(&self) -> bool {
        self.prefs.bookmark_bar
            && server::bookmarks_enabled(&lock_or_recover(&self.state.plugins))
    }

    pub fn uses_top_bookmark_view(&self) -> bool {
        let is_vert = self.prefs.layout == "vertical"
            || self.prefs.position == "left"
            || self.prefs.position == "right";
        self.show_bookmark_bar()
            && (is_vert || (self.prefs.layout == "single" && self.prefs.position == "bottom"))
    }

    pub fn toolbar_size(&self) -> Size {
        let s = self.prefs.scale.clamp(0.75, 2.5);
        if self.prefs.layout == "vertical" {
            let w = if self.sidebar_collapsed { 54.0 } else { 230.0 };
            Size {
                width: (w * s).round() as i32,
                height: 100,
            }
        } else {
            let bm = if self.show_bookmark_bar() && !self.uses_top_bookmark_view() {
                30.0
            } else {
                0.0
            };
            let h = match self.prefs.layout.as_str() {
                "single" => 38.0 + bm,
                "dock" => 54.0 + bm,
                _ => 78.0 + bm,
            };
            Size {
                width: 100,
                height: (h * s).round() as i32,
            }
        }
    }

    pub fn apply_chrome_prefs(&self) {
        let theme = if self.prefs.dark { "dark" } else { "light" };
        let is_vert = self.prefs.layout == "vertical"
            || self.prefs.position == "left"
            || self.prefs.position == "right";
        let is_dock = self.prefs.layout == "dock" && !is_vert;
        let is_dock_float = is_dock && self.prefs.dock_float;
        let is_single = self.prefs.layout == "single" && !is_vert;
        let prefs_json = to_json_string(&self.prefs, "{}");

        let palette = match self.prefs.accent.as_str() {
            "blue" | "emerald" | "violet" | "rose" | "amber" => Some(self.prefs.accent.as_str()),
            _ => None,
        };
        let palette_js = match palette {
            Some(p) => format!(
                "document.documentElement.setAttribute('data-on-palette',{p});",
                p = to_json_string(&p, "\"\"")
            ),
            None => "document.documentElement.removeAttribute('data-on-palette');".to_string(),
        };
        let preset_js = if self.prefs.preset != "none" && !self.prefs.preset.is_empty() {
            format!(
                "document.documentElement.setAttribute('data-on-preset',{p});",
                p = to_json_string(&self.prefs.preset, "\"\"")
            )
        } else {
            "document.documentElement.removeAttribute('data-on-preset');".to_string()
        };
        let js = format!(
            "document.documentElement.setAttribute('data-on-theme',{t});\
             document.documentElement.setAttribute('data-accent',{a});\
             document.documentElement.setAttribute('data-layout',{lay});\
             document.documentElement.setAttribute('data-position',{pos});\
             {pal}\
             {pre}\
             if(document.body){{\
             document.body.classList.toggle('raycast',{single});\
             document.body.classList.toggle('dock',{dock});\
             document.body.classList.toggle('dock-float',{dfloat});\
             document.body.classList.toggle('dock-collapsed',{dcol});\
             document.body.classList.toggle('vertical',{vert});\
             document.body.classList.toggle('v-collapsed',{vcol});\
             document.body.classList.toggle('hide-pill',{hp});\
             }}\
             window.__applyPrefs && window.__applyPrefs({pj});",
            t = to_json_string(&theme, "\"dark\""),
            a = to_json_string(&self.prefs.accent, "\"none\""),
            lay = to_json_string(&self.prefs.layout, "\"vertical\""),
            pos = to_json_string(&self.prefs.position, "\"left\""),
            pal = palette_js,
            pre = preset_js,
            single = is_single,
            dock = is_dock,
            dfloat = is_dock_float,
            dcol = is_dock_float && self.dock_collapsed,
            vert = is_vert,
            vcol = is_vert && self.sidebar_collapsed,
            hp = !self.prefs.show_pill,
            pj = prefs_json,
        );
        Self::exec_js(self.toolbar_browser(), &js);

        let popup_js = format!(
            "document.documentElement.setAttribute('data-on-theme',{t});\
             document.documentElement.setAttribute('data-accent',{a});\
             {pal}{pre}",
            t = to_json_string(&theme, "\"dark\""),
            a = to_json_string(&self.prefs.accent, "\"none\""),
            pal = palette_js,
            pre = preset_js
        );
        let zoom = (self.prefs.scale.clamp(0.75, 2.5)).ln() / 1.2_f64.ln();
        apply_zoom(self.toolbar_browser(), zoom);
        for p in [&self.menu_popup, &self.modal_popup].into_iter().flatten() {
            Self::exec_js(p.view.browser(), &popup_js);
            apply_zoom(p.view.browser(), zoom);
        }
        if let Some(dock) = &self.app_dock_view {
            let dock_js = format!(
                "window.__syncAppDockPrefs && window.__syncAppDockPrefs({});",
                prefs_json
            );
            Self::exec_js(dock.browser(), &dock_js);
            apply_zoom(dock.browser(), zoom);
        }
        if let Some(bm) = &self.bookmark_bar_view {
            let bm_js = format!(
                "window.__syncBookmarkBarPrefs && window.__syncBookmarkBarPrefs({});",
                prefs_json
            );
            Self::exec_js(bm.browser(), &bm_js);
            apply_zoom(bm.browser(), zoom);
        }

        let wt_js = webpage_theme_js(self.prefs.dark, self.prefs.web_theme);
        let dp_js = dock_pad_js(
            self.prefs.layout == "dock" && self.prefs.dock_float && !self.dock_collapsed,
            self.prefs.dark,
        );
        let ff_js = force_font_js(&self.prefs.force_font);
        let cr_js = webpage_corners_js(&self.prefs);
        for t in &self.tabs {
            Self::exec_js(t.view.browser(), &wt_js);
            Self::exec_js(t.view.browser(), &dp_js);
            Self::exec_js(t.view.browser(), &ff_js);
            Self::exec_js(t.view.browser(), &cr_js);
            apply_zoom(t.view.browser(), zoom);
        }
    }
}

pub fn apply_zoom(browser: Option<Browser>, zoom: f64) {
    if let Some(b) = browser {
        if let Some(h) = b.host() {
            h.set_zoom_level(zoom);
        }
    }
}

fn format_basetime(bt: Basetime) -> String {
    if bt.val <= 0 {
        return "—".into();
    }
    let unix_secs = bt.val / 1_000_000 - 11_644_473_600;
    if unix_secs <= 0 {
        return "—".into();
    }
    let z = unix_secs.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let yr = if m <= 2 { y + 1 } else { y };
    format!("{yr:04}-{m:02}-{d:02}")
}

fn update_cert_info(ctrl: &SharedCtrl) {
    let (browser, url, state) = {
        let c = ctrl.borrow();
        (c.active_browser(), c.active_url(), c.state.clone())
    };
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or(&url)
        .split('/')
        .next()
        .unwrap_or("")
        .to_string();
    let mut info = server::CertInfo {
        url: url.clone(),
        host,
        secure: url.starts_with("https://"),
        protocol: if url.starts_with("https://") { "TLS".into() } else { "HTTP".into() },
        status: if url.starts_with("https://") { "Valid Certificate".into() } else { "Not Encrypted".into() },
        subject: "—".into(),
        issuer: "—".into(),
        valid_from: "—".into(),
        valid_until: "—".into(),
    };
    if let Some(b) = browser {
        if let Some(h) = b.host() {
            if let Some(nav) = h.visible_navigation_entry() {
                if let Some(ssl) = nav.sslstatus() {
                    info.secure = ssl.is_secure_connection() != 0;
                    let ver = ssl.sslversion();
                    info.protocol = if ver == SslVersion::TLS1_3 {
                        "TLS 1.3".into()
                    } else if ver == SslVersion::TLS1_2 {
                        "TLS 1.2".into()
                    } else if ver == SslVersion::TLS1_1 {
                        "TLS 1.1".into()
                    } else if ver == SslVersion::TLS1 {
                        "TLS 1.0".into()
                    } else if ver == SslVersion::QUIC {
                        "QUIC / TLS 1.3".into()
                    } else if info.secure {
                        "TLS".into()
                    } else {
                        "Plain HTTP".into()
                    };
                    info.status = if info.secure && ssl.cert_status().get_raw() == 0 {
                        "Valid Certificate".into()
                    } else if info.secure {
                        "Certificate Warning".into()
                    } else {
                        "Not Encrypted".into()
                    };
                    if let Some(cert) = ssl.x509_certificate() {
                        if let Some(sub) = cert.subject() {
                            let s = CefString::from(&sub.display_name()).to_string();
                            if !s.is_empty() {
                                info.subject = s;
                            }
                        }
                        if let Some(iss) = cert.issuer() {
                            let s = CefString::from(&iss.display_name()).to_string();
                            if !s.is_empty() {
                                info.issuer = s;
                            }
                        }
                        info.valid_from = format_basetime(cert.valid_start());
                        info.valid_until = format_basetime(cert.valid_expiry());
                    }
                }
            }
        }
    }
    *lock_or_recover(&state.cert) = info;
}

pub fn dock_float_bounds(wb: Rect, scale: f64, collapsed: bool, pos: Option<(i32, i32)>) -> Rect {
    let s = scale.clamp(0.75, 2.5);
    let w = if collapsed {
        (300.0 * s).round() as i32
    } else {
        ((1140.0 * s).round() as i32).min((wb.width - 32).max(560))
    };
    let h = if collapsed {
        (44.0 * s).round() as i32
    } else {
        (50.0 * s).round() as i32
    };
    let max_x = (wb.width - w - 8).max(8);
    let max_y = (wb.height - h - 8).max(8);
    let (x, y) = if collapsed {
        if let Some((px, py)) = pos {
            (px.clamp(8, max_x), py.clamp(8, max_y))
        } else {
            (((wb.width - w) / 2).max(8), 16)
        }
    } else {
        (((wb.width - w) / 2).max(16), 16)
    };
    Rect { x, y, width: w, height: h }
}

pub fn rebuild_layout(ctrl: &SharedCtrl) {
    let (
        win,
        toolbar,
        content,
        center_panel,
        body_panel,
        app_dock,
        app_dock_view,
        bookmark_bar_view,
        tabs,
        active_id,
        is_vert,
        pos,
        is_dock_float,
        scale,
        old_overlay,
        dock_col,
        dock_pos,
    ) = {
        let mut c = ctrl.borrow_mut();
        let (Some(win), Some(toolbar), Some(content)) = (
            c.main_window.clone(),
            c.toolbar_view.clone(),
            c.content_panel.clone(),
        ) else {
            return;
        };
        if c.center_panel.is_none() {
            c.center_panel = panel_create(None);
        }
        if c.body_panel.is_none() {
            c.body_panel = panel_create(None);
        }
        let (Some(center_panel), Some(body_panel)) = (c.center_panel.clone(), c.body_panel.clone()) else {
            return;
        };
        let ad = c.prefs.app_dock.clone();
        if ad == "left" || ad == "right" {
            if c.app_dock_view.is_none() {
                let mut client = ChromeClient::new(ctrl.clone());
                let mut del = AppDockViewDelegate::new(ctrl.clone());
                let url = cef_str(&format!("{}/app_dock.html", c.base_url));
                let settings = BrowserSettings::default();
                c.app_dock_view = browser_view_create(
                    Some(&mut client),
                    Some(&url),
                    Some(&settings),
                    None,
                    None,
                    Some(&mut del),
                );
            }
        } else {
            c.app_dock_view = None;
        }
        if c.uses_top_bookmark_view() {
            if c.bookmark_bar_view.is_none() {
                let mut client = ChromeClient::new(ctrl.clone());
                let mut del = BookmarkBarViewDelegate::new(ctrl.clone());
                let url = cef_str(&format!("{}/bookmark_bar.html", c.base_url));
                let settings = BrowserSettings::default();
                c.bookmark_bar_view = browser_view_create(
                    Some(&mut client),
                    Some(&url),
                    Some(&settings),
                    None,
                    None,
                    Some(&mut del),
                );
            }
        } else {
            c.bookmark_bar_view = None;
        }
        let tabs: Vec<(String, BrowserView)> =
            c.tabs.iter().map(|t| (t.id.clone(), t.view.clone())).collect();
        let df = c.prefs.layout == "dock" && c.prefs.dock_float;
        if !df {
            c.dock_collapsed = false;
            c.dock_pos = None;
        }
        (
            win,
            toolbar,
            content,
            center_panel,
            body_panel,
            ad,
            c.app_dock_view.clone(),
            c.bookmark_bar_view.clone(),
            tabs,
            c.active_id.clone(),
            c.prefs.layout == "vertical",
            c.prefs.position.clone(),
            df,
            c.prefs.scale,
            c.dock_overlay.take(),
            c.dock_collapsed,
            c.dock_pos,
        )
    };

    if let Some(ov) = old_overlay {
        ov.destroy();
    }

    for (id, view) in tabs {
        view.set_visible(if id == active_id { 1 } else { 0 });
    }

    let body_settings = BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::STRETCH,
        ..Default::default()
    };
    body_panel.remove_all_child_views();
    let body_layout = body_panel.set_to_box_layout(Some(&body_settings));
    let mut content_v: View = (&content).into();
    if let Some(ref dv) = app_dock_view {
        let mut dock_v: View = dv.into();
        if app_dock == "right" {
            body_panel.add_child_view(Some(&mut content_v));
            body_panel.add_child_view(Some(&mut dock_v));
        } else {
            body_panel.add_child_view(Some(&mut dock_v));
            body_panel.add_child_view(Some(&mut content_v));
        }
        if let Some(bl) = body_layout {
            bl.set_flex_for_view(Some(&mut dock_v), 0);
            bl.set_flex_for_view(Some(&mut content_v), 1);
        }
    } else {
        body_panel.add_child_view(Some(&mut content_v));
        if let Some(bl) = body_layout {
            bl.set_flex_for_view(Some(&mut content_v), 1);
        }
    }

    let center_settings = BoxLayoutSettings {
        horizontal: 0,
        cross_axis_alignment: AxisAlignment::STRETCH,
        ..Default::default()
    };
    center_panel.remove_all_child_views();
    let center_layout = center_panel.set_to_box_layout(Some(&center_settings));
    let mut body_v: View = (&body_panel).into();
    if let Some(ref bv) = bookmark_bar_view {
        let mut bm_v: View = bv.into();
        center_panel.add_child_view(Some(&mut bm_v));
        center_panel.add_child_view(Some(&mut body_v));
        if let Some(cl) = center_layout {
            cl.set_flex_for_view(Some(&mut bm_v), 0);
            cl.set_flex_for_view(Some(&mut body_v), 1);
        }
    } else {
        center_panel.add_child_view(Some(&mut body_v));
        if let Some(cl) = center_layout {
            cl.set_flex_for_view(Some(&mut body_v), 1);
        }
    }

    let settings = BoxLayoutSettings {
        horizontal: if is_vert { 1 } else { 0 },
        cross_axis_alignment: AxisAlignment::STRETCH,
        ..Default::default()
    };

    win.remove_all_child_views();
    let layout = win.set_to_box_layout(Some(&settings));

    let mut toolbar_v: View = (&toolbar).into();
    let mut center_v: View = (&center_panel).into();
    let first_content = (is_vert && pos == "right") || (!is_vert && pos == "bottom");

    if is_dock_float {
        win.add_child_view(Some(&mut center_v));
        if let Some(layout) = layout {
            layout.set_flex_for_view(Some(&mut center_v), 1);
        }
    } else if first_content {
        win.add_child_view(Some(&mut center_v));
        win.add_child_view(Some(&mut toolbar_v));
        if let Some(layout) = layout {
            layout.set_flex_for_view(Some(&mut toolbar_v), 0);
            layout.set_flex_for_view(Some(&mut center_v), 1);
        }
    } else {
        win.add_child_view(Some(&mut toolbar_v));
        win.add_child_view(Some(&mut center_v));
        if let Some(layout) = layout {
            layout.set_flex_for_view(Some(&mut toolbar_v), 0);
            layout.set_flex_for_view(Some(&mut center_v), 1);
        }
    }

    content.set_to_fill_layout();
    content.layout();
    body_panel.layout();
    center_panel.layout();
    win.layout();

    if is_dock_float {
        let mut tv: View = (&toolbar).into();
        toolbar.set_visible(1);
        if let Some(ov) = win.add_overlay_view(Some(&mut tv), DockingMode::CUSTOM, 1) {
            let r = dock_float_bounds(win.bounds(), scale, dock_col, dock_pos);
            ov.set_bounds(Some(&r));
            ov.set_visible(1);
            ctrl.borrow_mut().dock_overlay = Some(ov);
        }
    }
}

pub fn create_tab(ctrl: &SharedCtrl, target_url: String) {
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
            loading: true,
            view: bview,
        });
        c.active_id = id;
        for t in &c.tabs {
            t.view.set_visible(if t.id == c.active_id { 1 } else { 0 });
        }
        c.sync_tabs();
    }
    panel.layout();
}

pub fn switch_tab(ctrl: &SharedCtrl, id: &str) {
    let content_panel = {
        let mut c = ctrl.borrow_mut();
        if !c.tabs.iter().any(|t| t.id == id) {
            return;
        }
        c.active_id = id.to_string();
        for t in &c.tabs {
            t.view.set_visible(if t.id == c.active_id { 1 } else { 0 });
        }
        c.sync_tabs();
        c.content_panel.clone()
    };
    if let Some(p) = content_panel {
        p.layout();
    }
}

pub fn close_tab(ctrl: &SharedCtrl, id: &str) {
    let (victim, content_panel) = {
        let mut c = ctrl.borrow_mut();
        if c.tabs.len() <= 1 {
            return;
        }
        let Some(idx) = c.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let victim = c.tabs.remove(idx);
        if c.active_id == id {
            let next = idx.min(c.tabs.len() - 1);
            c.active_id = c.tabs[next].id.clone();
        }
        for t in &c.tabs {
            t.view.set_visible(if t.id == c.active_id { 1 } else { 0 });
        }
        victim.view.set_visible(0);
        if let Some(b) = victim.view.browser() {
            c.closing_views.push((b.identifier(), victim.view.clone()));
        }
        c.sync_tabs();
        (victim, c.content_panel.clone())
    };
    if let Some(p) = content_panel {
        let mut v: View = (&victim.view).into();
        p.remove_child_view(Some(&mut v));
        p.layout();
    }
    if let Some(b) = victim.view.browser() {
        if let Some(host) = b.host() {
            host.close_browser(1);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn open_modal(
    ctrl: &SharedCtrl,
    kind: &'static str,
    path: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    js: Option<&str>,
) {
    let old_popup = {
        let mut c = ctrl.borrow_mut();
        if c.modal_popup.is_some() && c.modal_size != (w, h) {
            c.modal_kind = "";
            c.modal_size = (0, 0);
            c.modal_popup.take()
        } else {
            None
        }
    };
    if let Some(old) = old_popup {
        old.window.close();
    }
    let (same_kind, target) = {
        let mut c = ctrl.borrow_mut();
        if c.modal_popup.is_none() {
            let url_str = format!("{}/{}", c.base_url, path);
            let url = cef_str(&url_str);
            let settings = BrowserSettings::default();
            let mut client = ChromeClient::new(ctrl.clone());
            let mut pop_del = AlloyViewDelegate::new();
            let bview = browser_view_create(
                Some(&mut client),
                Some(&url),
                Some(&settings),
                None,
                None,
                Some(&mut pop_del),
            );
            if let Some(bv) = bview {
                let mut delegate = PopupWindowDelegate::new(ctrl.clone(), "modal", bv.clone(), w, h);
                if let Some(win) = window_create_top_level(Some(&mut delegate)) {
                    win.set_always_on_top(1);
                    c.modal_popup = Some(PopupWin {
                        window: win,
                        view: bv,
                        visible: false,
                    });
                    c.modal_kind = kind;
                    c.modal_size = (w, h);
                }
            }
            (
                false,
                c.modal_popup.as_mut().map(|p| {
                    p.visible = true;
                    (p.window.clone(), p.view.clone())
                }),
            )
        } else {
            let same = c.modal_kind == kind;
            let nav_url = if !same {
                c.modal_kind = kind;
                Some(format!("{}/{}", c.base_url, path))
            } else {
                None
            };
            let t = c.modal_popup.as_mut().map(|p| {
                p.visible = true;
                (p.window.clone(), p.view.clone(), nav_url)
            });
            (
                same,
                t.map(|(win, view, nu)| {
                    if let Some(u) = nu {
                        if let Some(b) = view.browser() {
                            if let Some(f) = b.main_frame() {
                                let cs = cef_str(&u);
                                f.load_url(Some(&cs));
                            }
                        }
                    }
                    (win, view)
                }),
            )
        }
    };
    hide_popup(ctrl, "menu", None);
    if let Some((win, view)) = target {
        win.set_bounds(Some(&Rect { x, y, width: w, height: h }));
        win.set_always_on_top(1);
        win.show();
        win.set_bounds(Some(&Rect { x, y, width: w, height: h }));
        win.layout();
        ctrl.borrow().apply_chrome_prefs();
        if same_kind {
            if let Some(code) = js {
                Controller::exec_js(view.browser(), code);
            }
        }
    }
}

pub fn hide_popup(ctrl: &SharedCtrl, kind: &'static str, js: Option<&str>) {
    let target = {
        let mut c = ctrl.borrow_mut();
        let pop = match kind {
            "menu" => c.menu_popup.as_mut(),
            "modal" | "inspector" | "settings" | "cmd" | "cert" => c.modal_popup.as_mut(),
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

pub fn open_cmd(ctrl: &SharedCtrl) {
    open_cmd_with_url(ctrl, None);
}

pub fn open_cmd_with_url(ctrl: &SharedCtrl, initial_url: Option<&str>) {
    {
        let c = ctrl.borrow();
        *lock_or_recover(&c.state.cmd_prefill) = initial_url.map(|s| s.to_string());
    }
    let s = ctrl.borrow().prefs.scale.clamp(0.75, 1.25);
    let bounds = ctrl.borrow().main_window.as_ref().map(|w| w.bounds()).unwrap_or(Rect {
        x: 80,
        y: 50,
        width: 1360,
        height: 880,
    });
    let w = ((540.0 * s).round() as i32).min((bounds.width - 40).max(400));
    let h = ((380.0 * s).round() as i32).min((bounds.height - 40).max(280));
    let x = bounds.x + (bounds.width - w) / 2;
    let y = bounds.y + ((bounds.height - h) / 3).max(56);
    let js = match initial_url {
        Some(u) => format!(
            "window.__openCmd && window.__openCmd({});",
            to_json_string(&u, "\"\"")
        ),
        None => "window.__openCmd && window.__openCmd();".to_string(),
    };
    open_modal(ctrl, "cmd", "cmd.html", x, y, w, h, Some(&js));
}

pub fn toggle_cmd(ctrl: &SharedCtrl) {
    let vis = {
        let c = ctrl.borrow();
        c.modal_kind == "cmd" && c.modal_popup.as_ref().map(|p| p.visible).unwrap_or(false)
    };
    if vis {
        hide_popup(ctrl, "modal", None);
    } else {
        open_cmd(ctrl);
    }
}

pub fn decode_b64(input: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in input.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => continue,
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    out
}

pub fn handle_cmd(ctrl: &SharedCtrl, cmd: BrowserCmd) {
    match cmd {
        BrowserCmd::Navigate(url) => {
            let b = {
                let mut c = ctrl.borrow_mut();
                let aid = c.active_id.clone();
                if let Some(entry) = c.tabs.iter_mut().find(|t| t.id == aid) {
                    entry.loading = true;
                    c.sync_tabs();
                }
                c.active_browser()
            };
            if let Some(b) = b {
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
            let c = ctrl.borrow();
            if let Some(pop) = &c.modal_popup {
                if pop.visible {
                    let b = pop.window.bounds();
                    pop.window.set_bounds(Some(&Rect {
                        x: b.x + dx as i32,
                        y: b.y + dy as i32,
                        width: b.width,
                        height: b.height,
                    }));
                }
            }
        }
        BrowserCmd::WindowMove { dx, dy } => {
            let win = {
                let mut c = ctrl.borrow_mut();
                c.saved_bounds = None;
                c.main_window.clone()
            };
            if let Some(w) = win {
                let b = w.bounds();
                w.set_bounds(Some(&Rect {
                    x: b.x + dx as i32,
                    y: b.y + dy as i32,
                    width: b.width,
                    height: b.height,
                }));
            }
        }
        BrowserCmd::DockMove { dx, dy } => {
            let (win, ov, scale, col, cur_pos) = {
                let c = ctrl.borrow();
                (
                    c.main_window.clone(),
                    c.dock_overlay.clone(),
                    c.prefs.scale,
                    c.dock_collapsed,
                    c.dock_pos,
                )
            };
            if let (Some(w), Some(o)) = (win, ov) {
                let wb = w.bounds();
                let base = cur_pos.unwrap_or_else(|| {
                    let r = dock_float_bounds(wb.clone(), scale, col, None);
                    (r.x, r.y)
                });
                let next = (base.0 + dx as i32, base.1 + dy as i32);
                let r = dock_float_bounds(wb, scale, col, Some(next));
                ctrl.borrow_mut().dock_pos = Some((r.x, r.y));
                o.set_bounds(Some(&r));
            }
        }
        BrowserCmd::PrefsUpdated(mut p) => {
            if p.layout == "dock" && p.dock_float {
                p.position = "top".into();
            }
            let (layout_changed, scale_changed) = {
                let mut c = ctrl.borrow_mut();
                let sc = (c.prefs.scale - p.scale).abs() > 0.01;
                let lc = c.prefs.layout != p.layout
                    || c.prefs.position != p.position
                    || c.prefs.dock_float != p.dock_float
                    || c.prefs.app_dock != p.app_dock
                    || c.prefs.bookmark_bar != p.bookmark_bar
                    || sc;
                c.prefs = p;
                (lc, sc)
            };
            if layout_changed {
                rebuild_layout(ctrl);
            }
            if scale_changed {
                let (wb, s, vis) = {
                    let c = ctrl.borrow();
                    (
                        c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                        c.prefs.scale.clamp(0.75, 2.5),
                        c.modal_kind == "settings" && c.modal_popup.as_ref().map(|sp| sp.visible).unwrap_or(false),
                    )
                };
                if vis {
                    let w = ((760.0 * s).round() as i32).min((wb.width - 40).max(520));
                    let h = ((480.0 * s).round() as i32).min((wb.height - 40).max(360));
                    open_modal(
                        ctrl,
                        "settings",
                        "settings.html",
                        wb.x + (wb.width - w) / 2,
                        wb.y + (wb.height - h) / 2,
                        w,
                        h,
                        None,
                    );
                }
            }
            ctrl.borrow().apply_chrome_prefs();
        }
        BrowserCmd::MenuAt => {
            let (wb, s, vis) = {
                let c = ctrl.borrow();
                (
                    c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                    c.prefs.scale.clamp(0.75, 2.5),
                    c.modal_kind == "settings" && c.modal_popup.as_ref().map(|sp| sp.visible).unwrap_or(false),
                )
            };
            if vis {
                hide_popup(ctrl, "modal", None);
                return;
            }
            let w = ((760.0 * s).round() as i32).min((wb.width - 40).max(520));
            let h = ((480.0 * s).round() as i32).min((wb.height - 40).max(360));
            open_modal(
                ctrl,
                "settings",
                "settings.html",
                wb.x + (wb.width - w) / 2,
                wb.y + (wb.height - h) / 2,
                w,
                h,
                Some("window.__refreshSettings && window.__refreshSettings();"),
            );
        }
        BrowserCmd::Action(act) => match act.as_str() {
            "win_min" => {
                if let Some(w) = &ctrl.borrow().main_window {
                    w.minimize();
                }
            }
            "win_max" => {
                let (win, prev) = {
                    let mut c = ctrl.borrow_mut();
                    (c.main_window.clone(), c.saved_bounds.take())
                };
                if let Some(w) = win {
                    #[cfg(target_os = "linux")]
                    {
                        if let Some(b) = prev {
                            w.set_bounds(Some(&b));
                            w.layout();
                        } else if let Some(disp) = w.display() {
                            ctrl.borrow_mut().saved_bounds = Some(w.bounds());
                            let wa = disp.work_area();
                            w.set_bounds(Some(&wa));
                            w.layout();
                        } else if w.is_maximized() != 0 {
                            w.restore();
                        } else {
                            w.maximize();
                        }
                    }
                    #[cfg(not(target_os = "linux"))]
                    {
                        let _ = prev;
                        if w.is_maximized() != 0 {
                            w.restore();
                        } else {
                            w.maximize();
                        }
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
                let b = {
                    let mut c = ctrl.borrow_mut();
                    let aid = c.active_id.clone();
                    if let Some(entry) = c.tabs.iter_mut().find(|t| t.id == aid) {
                        entry.loading = true;
                        c.sync_tabs();
                    }
                    c.active_browser()
                };
                if let Some(b) = b {
                    b.reload();
                }
            }
            "open_cmd" => open_cmd_with_url(ctrl, None),
            "open_cmd_tabs" => open_cmd_with_url(ctrl, Some("__TABS__")),
            "open_cert" => {
                update_cert_info(ctrl);
                let (wb, s) = {
                    let c = ctrl.borrow();
                    (
                        c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                        c.prefs.scale.clamp(0.75, 2.5),
                    )
                };
                let w = ((420.0 * s).round() as i32).min((wb.width - 40).max(340));
                let h = ((360.0 * s).round() as i32).min((wb.height - 40).max(300));
                open_modal(
                    ctrl,
                    "cert",
                    "cert.html",
                    wb.x + (wb.width - w) / 2,
                    wb.y + (wb.height - h) / 2,
                    w,
                    h,
                    Some("window.__refreshCert && window.__refreshCert();"),
                );
            }
            "close_cert" | "close_cmd" | "close_settings" | "close_modal" => hide_popup(ctrl, "modal", None),
            "open_cmd_url" => {
                let u = ctrl.borrow().active_url();
                open_cmd_with_url(ctrl, Some(&u));
            }
            "close_menu" => hide_popup(ctrl, "menu", None),
            "restart_browser" => {
                server::RESTART_REQUESTED.store(true, std::sync::atomic::Ordering::Relaxed);
                quit_message_loop();
            }
            "open_settings" | "open_marketplace" => {
                let (wb, s) = {
                    let c = ctrl.borrow();
                    (
                        c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                        c.prefs.scale.clamp(0.75, 2.5),
                    )
                };
                let w = ((760.0 * s).round() as i32).min((wb.width - 40).max(520));
                let h = ((480.0 * s).round() as i32).min((wb.height - 40).max(360));
                let path = if act == "open_marketplace" {
                    "settings.html?tab=plugins"
                } else {
                    "settings.html"
                };
                let js = if act == "open_marketplace" {
                    "window.__refreshSettings && window.__refreshSettings('plugins');"
                } else {
                    "window.__refreshSettings && window.__refreshSettings();"
                };
                open_modal(
                    ctrl,
                    "settings",
                    path,
                    wb.x + (wb.width - w) / 2,
                    wb.y + (wb.height - h) / 2,
                    w,
                    h,
                    Some(js),
                );
            }
            "open_plugins" => {
                let (wb, s) = {
                    let c = ctrl.borrow();
                    (
                        c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                        c.prefs.scale.clamp(0.75, 2.5),
                    )
                };
                let w = ((540.0 * s).round() as i32).min((wb.width - 40).max(380));
                let h = ((300.0 * s).round() as i32).min((wb.height - 40).max(240));
                open_modal(
                    ctrl,
                    "plugins",
                    "plugins.html",
                    wb.x + (wb.width - w) / 2,
                    wb.y + (wb.height - h) / 2,
                    w,
                    h,
                    Some("window.__refreshPlugins && window.__refreshPlugins();"),
                );
            }
            "open_inspector" => {
                let (wb, s) = {
                    let c = ctrl.borrow();
                    (
                        c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                        c.prefs.scale.clamp(0.75, 2.5),
                    )
                };
                let w = ((1140.0 * s).round() as i32).min((wb.width - 40).max(520));
                let h = ((620.0 * s).round() as i32).min((wb.height - 40).max(380));
                open_modal(
                    ctrl,
                    "inspector",
                    "inspector.html",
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
                    "modal",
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
            "toggle_dock_collapse" => {
                let (win, ov, scale, col, pos) = {
                    let mut c = ctrl.borrow_mut();
                    c.dock_collapsed = !c.dock_collapsed;
                    (
                        c.main_window.clone(),
                        c.dock_overlay.clone(),
                        c.prefs.scale,
                        c.dock_collapsed,
                        c.dock_pos,
                    )
                };
                if let (Some(w), Some(o)) = (win, ov) {
                    let r = dock_float_bounds(w.bounds(), scale, col, pos);
                    o.set_bounds(Some(&r));
                    o.set_visible(1);
                }
                ctrl.borrow().apply_chrome_prefs();
            }
            "toggle_theme" => {
                let mut c = ctrl.borrow_mut();
                c.prefs.dark = !c.prefs.dark;
                server::save_prefs(&c.prefs);
                *lock_or_recover(&c.state.prefs) = c.prefs.clone();
                c.apply_chrome_prefs();
            }
            _ => {}
        },
        BrowserCmd::PluginsUpdated => {
            {
                let c = ctrl.borrow();
                apply_dns_doh_prefs(&c.state);
                if let Some(v) = c.app_dock_view.as_ref() {
                    Controller::exec_js(
                        v.browser(),
                        "window.__refreshAppDock && window.__refreshAppDock();",
                    );
                }
                Controller::exec_js(
                    c.toolbar_browser(),
                    "window.__refreshBookmarkBtn && window.__refreshBookmarkBtn(); window.__refreshDnsBadge && window.__refreshDnsBadge(); window.__refreshVpnBadge && window.__refreshVpnBadge();",
                );
            }
            rebuild_layout(ctrl);
        }
        BrowserCmd::BookmarksUpdated => {
            let c = ctrl.borrow();
            if let Some(v) = c.bookmark_bar_view.as_ref() {
                Controller::exec_js(
                    v.browser(),
                    "window.__refreshBookmarkBar && window.__refreshBookmarkBar();",
                );
            }
            Controller::exec_js(
                c.toolbar_browser(),
                "window.__refreshBookmarkBtn && window.__refreshBookmarkBtn();",
            );
        }
        BrowserCmd::SetTabLoading { bid, loading } => {
            let mut c = ctrl.borrow_mut();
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
        }
        BrowserCmd::BookmarkMenu { id, url, title, x, y } => {
            let (wb, s, state) = {
                let c = ctrl.borrow();
                (
                    c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                    c.prefs.scale.clamp(0.75, 2.5),
                    c.state.clone(),
                )
            };
            *lock_or_recover(&state.bm_menu_target) = Some(server::BookmarkEntry {
                id,
                title,
                url,
                folder: "Bar".into(),
                created_at: 0,
            });
            let w = (196.0 * s).round() as i32;
            let h = (176.0 * s).round() as i32;
            let px = x.clamp(wb.x + 8, (wb.x + wb.width - w - 8).max(wb.x + 8));
            let py = y.clamp(wb.y + 8, (wb.y + wb.height - h - 8).max(wb.y + 8));
            open_modal(
                ctrl,
                "bm_menu",
                "bookmark_menu.html",
                px,
                py,
                w,
                h,
                Some("window.__refreshBmMenu && window.__refreshBmMenu();"),
            );
        }
        BrowserCmd::PluginRun { id } => match id.as_str() {
            "cookies_refresh" => {
                let state = ctrl.borrow().state.clone();
                lock_or_recover(&state.cookies).clear();
                if let Some(mgr) = cookie_manager_get_global_manager(None) {
                    let mut visitor = CookieCollector::new(state, Arc::new(std::sync::Mutex::new(Vec::new())));
                    mgr.visit_all_cookies(Some(&mut visitor));
                }
            }
            "cookies_clear" => {
                if let Some(mgr) = cookie_manager_get_global_manager(None) {
                    mgr.delete_cookies(None, None, None);
                }
                lock_or_recover(&ctrl.borrow().state.cookies).clear();
            }
            _ => {
                let Some(manifest) = server::read_app_manifest(&id) else {
                    return;
                };
                if manifest.get("preRun").and_then(|x| x.as_str()) == Some("cookies_refresh") {
                    let state = ctrl.borrow().state.clone();
                    lock_or_recover(&state.cookies).clear();
                    if let Some(mgr) = cookie_manager_get_global_manager(None) {
                        let mut visitor = CookieCollector::new(state, Arc::new(std::sync::Mutex::new(Vec::new())));
                        mgr.visit_all_cookies(Some(&mut visitor));
                    }
                }
                if let Some(modal) = manifest.get("modal").and_then(|m| m.as_object()) {
                    let entry = manifest.get("entry").and_then(|e| e.as_str()).unwrap_or("index.html");
                    let (wb, s) = {
                        let c = ctrl.borrow();
                        (
                            c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                            c.prefs.scale.clamp(0.75, 2.5),
                        )
                    };
                    let mw = modal.get("width").and_then(|v| v.as_f64()).unwrap_or(520.0);
                    let mh = modal.get("height").and_then(|v| v.as_f64()).unwrap_or(380.0);
                    let w = ((mw * s).round() as i32).min((wb.width - 40).max(320));
                    let h = ((mh * s).round() as i32).min((wb.height - 40).max(160));
                    let y = modal
                        .get("y")
                        .and_then(|v| v.as_i64())
                        .map(|dy| wb.y + dy as i32)
                        .unwrap_or_else(|| wb.y + (wb.height - h) / 2);
                    let refresh = modal.get("refresh").and_then(|v| v.as_str());
                    open_modal(
                        ctrl,
                        "app",
                        &format!("apps/{id}/{entry}"),
                        wb.x + (wb.width - w) / 2,
                        y,
                        w,
                        h,
                        refresh,
                    );
                } else if let Some(script_name) = manifest.get("script").and_then(|s| s.as_str()) {
                    if let Some(code) = server::read_app_file(&id, script_name) {
                        if let Some(b) = ctrl.borrow().active_browser() {
                            if let Some(f) = b.main_frame() {
                                let js = cef_str(&code);
                                let u = cef_str("");
                                f.execute_java_script(Some(&js), Some(&u), 0);
                            }
                        }
                    }
                }
            }
        },
        BrowserCmd::DeleteCookie { domain, name } => {
            if let Some(mgr) = cookie_manager_get_global_manager(None) {
                let host = domain.trim_start_matches('.');
                let u = cef_str(&format!("https://{host}/"));
                let n = cef_str(&name);
                mgr.delete_cookies(Some(&u), Some(&n), None);
                let u_http = cef_str(&format!("http://{host}/"));
                mgr.delete_cookies(Some(&u_http), Some(&n), None);
            }
            let state = ctrl.borrow().state.clone();
            lock_or_recover(&state.cookies).retain(|c| !(c.domain == domain && c.name == name));
        }
        BrowserCmd::ClearDomainCookies { domain } => {
            if let Some(mgr) = cookie_manager_get_global_manager(None) {
                let host = domain.trim_start_matches('.');
                let u = cef_str(&format!("https://{host}/"));
                mgr.delete_cookies(Some(&u), None, None);
                let u_http = cef_str(&format!("http://{host}/"));
                mgr.delete_cookies(Some(&u_http), None, None);
            }
            let state = ctrl.borrow().state.clone();
            lock_or_recover(&state.cookies).retain(|c| c.domain != domain);
        }
        BrowserCmd::ScreenshotCapture { mode, x, y, w, h } => {
            if mode == "select" {
                hide_popup(ctrl, "modal", None);
                if let Some(code) = server::read_app_file("screenshot", "overlay.js") {
                    if let Some(b) = ctrl.borrow().active_browser() {
                        if let Some(f) = b.main_frame() {
                            let js = cef_str(&code);
                            let u = cef_str("");
                            f.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                return;
            }
            if mode == "full" {
                if let Some(code) = server::read_app_file("screenshot", "full.js") {
                    if let Some(b) = ctrl.borrow().active_browser() {
                        if let Some(f) = b.main_frame() {
                            let js = cef_str(&code);
                            let u = cef_str("");
                            f.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                return;
            }
            let (browser, state, zoom) = {
                let c = ctrl.borrow();
                (c.active_browser(), c.state.clone(), c.prefs.scale.clamp(0.75, 2.5))
            };
            *lock_or_recover(&state.last_screenshot) = None;
            *lock_or_recover(&state.last_screenshot_bytes) = None;
            *lock_or_recover(&state.last_screenshot_error) = None;
            *lock_or_recover(&state.last_screenshot_crop) = if mode == "region" && w > 0.0 && h > 0.0 {
                Some([x, y, w, h])
            } else {
                None
            };
            if let Some(b) = browser {
                if let Some(host) = b.host() {
                    let mut obs = CaptureObserver::new(state);
                    let reg = host.add_dev_tools_message_observer(Some(&mut obs));
                    ctrl.borrow_mut().dev_tools_reg = reg;
                    let mut params = dictionary_value_create();
                    if let Some(ref p) = params {
                        let kf = cef_str("fromSurface");
                        p.set_bool(Some(&kf), 1);
                        if mode == "full_clip" {
                            let k = cef_str("captureBeyondViewport");
                            p.set_bool(Some(&k), 1);
                            if let Some(mut clip) = dictionary_value_create() {
                                let (kx, ky, kw, kh, ks) = (
                                    cef_str("x"),
                                    cef_str("y"),
                                    cef_str("width"),
                                    cef_str("height"),
                                    cef_str("scale"),
                                );
                                clip.set_double(Some(&kx), 0.0);
                                clip.set_double(Some(&ky), 0.0);
                                clip.set_double(Some(&kw), (w * zoom).max(1.0));
                                clip.set_double(Some(&kh), (h * zoom).clamp(1.0, 16384.0));
                                clip.set_double(Some(&ks), 1.0);
                                let kc = cef_str("clip");
                                p.set_dictionary(Some(&kc), Some(&mut clip));
                            }
                        }
                    }
                    let method = cef_str("Page.captureScreenshot");
                    let sent = host.execute_dev_tools_method(1, Some(&method), params.as_mut());
                    if sent == 0 {
                        eprintln!("[oniya] execute_dev_tools_method returned 0");
                        let c = ctrl.borrow();
                        *lock_or_recover(&c.state.last_screenshot_error) =
                            Some("DevTools rejected capture request".into());
                    }
                }
            }
            if mode == "region" {
                let (wb, s) = {
                    let c = ctrl.borrow();
                    (
                        c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                        c.prefs.scale.clamp(0.75, 2.5),
                    )
                };
                let mw = ((480.0 * s).round() as i32).min((wb.width - 40).max(380));
                let mh = ((188.0 * s).round() as i32).min((wb.height - 40).max(168));
                open_modal(
                    ctrl,
                    "app",
                    "apps/screenshot/index.html",
                    wb.x + (wb.width - mw) / 2,
                    wb.y + 72,
                    mw,
                    mh,
                    Some("window.__refreshShot && window.__refreshShot(true);"),
                );
            }
        }
    }
}
