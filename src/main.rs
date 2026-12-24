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
    dock_collapsed: bool,
    dock_pos: Option<(i32, i32)>,
    saved_bounds: Option<Rect>,
    main_window: Option<Window>,
    toolbar_view: Option<BrowserView>,
    content_panel: Option<Panel>,
    content_layout: Option<BoxLayout>,
    tabs: Vec<TabEntry>,
    closing_views: Vec<(i32, BrowserView)>,
    active_id: String,
    tab_seq: usize,
    menu_popup: Option<PopupWin>,
    modal_popup: Option<PopupWin>,
    modal_kind: &'static str,
    modal_size: (i32, i32),
    dock_overlay: Option<OverlayController>,
    dev_tools_reg: Option<Registration>,
}

type SharedCtrl = StdRc<RefCell<Controller>>;

impl Controller {
    fn new(state: Arc<AppState>, base_url: String, prefs: UiPrefs) -> Self {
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

    fn active_url(&self) -> String {
        self.tabs
            .iter()
            .find(|t| t.id == self.active_id)
            .map(|t| t.url.clone())
            .unwrap_or_default()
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
        let s = self.prefs.scale.clamp(0.75, 2.5);
        if self.prefs.layout == "vertical" {
            let w = if self.sidebar_collapsed { 54.0 } else { 230.0 };
            Size {
                width: (w * s).round() as i32,
                height: 100,
            }
        } else {
            let h = match self.prefs.layout.as_str() {
                "single" => 38.0,
                "dock" => 54.0,
                _ => 78.0,
            };
            Size {
                width: 100,
                height: (h * s).round() as i32,
            }
        }
    }

    fn apply_chrome_prefs(&self) {
        let theme = if self.prefs.dark { "dark" } else { "light" };
        let is_vert = self.prefs.layout == "vertical"
            || self.prefs.position == "left"
            || self.prefs.position == "right";
        let is_dock = self.prefs.layout == "dock" && !is_vert;
        let is_dock_float = is_dock && self.prefs.dock_float;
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
        let preset_js = if self.prefs.preset != "none" && !self.prefs.preset.is_empty() {
            format!(
                "document.documentElement.setAttribute('data-on-preset',{p});",
                p = serde_json::to_string(&self.prefs.preset).unwrap()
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
            t = serde_json::to_string(theme).unwrap(),
            a = serde_json::to_string(&self.prefs.accent).unwrap(),
            lay = serde_json::to_string(&self.prefs.layout).unwrap(),
            pos = serde_json::to_string(&self.prefs.position).unwrap(),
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
            t = serde_json::to_string(theme).unwrap(),
            a = serde_json::to_string(&self.prefs.accent).unwrap(),
            pal = palette_js,
            pre = preset_js
        );
        let zoom = (self.prefs.scale.clamp(0.75, 2.5)).ln() / 1.2_f64.ln();
        apply_zoom(self.toolbar_browser(), zoom);
        for p in [&self.menu_popup, &self.modal_popup].into_iter().flatten() {
            Self::exec_js(p.view.browser(), &popup_js);
            apply_zoom(p.view.browser(), zoom);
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

fn apply_zoom(browser: Option<Browser>, zoom: f64) {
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
    *state.cert.lock().unwrap() = info;
}

fn webpage_theme_js(dark: bool, enabled: bool) -> String {
    format!(
        r#"(()=>{{
const id="__oniya_web_theme";
const old=document.getElementById(id);
if(!{enabled}){{if(old)old.remove();document.documentElement.style.colorScheme="";return;}}
document.documentElement.style.colorScheme={dark}?"dark":"light";
if(!{dark}){{if(old)old.remove();return;}}
const bg=getComputedStyle(document.body||document.documentElement).backgroundColor||"";
const m=bg.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?/);
let isDark=false;
if(m){{const a=m[4]===undefined?1:parseFloat(m[4]);if(a>0.1){{const lum=(0.299*+m[1]+0.587*+m[2]+0.114*+m[3])/255;isDark=lum<0.45;}}}}
if(isDark){{if(old)old.remove();return;}}
if(!old){{
  const s=document.createElement("style");s.id=id;
  s.textContent="html{{background:#111318!important;filter:invert(1) hue-rotate(180deg)}}img,video,picture,canvas,svg,[style*='background-image']{{filter:invert(1) hue-rotate(180deg)}}#__oniya_corners{{filter:invert(1) hue-rotate(180deg)!important}}";
  (document.head||document.documentElement).appendChild(s);
}}
}})();"#,
        enabled = enabled,
        dark = dark
    )
}

fn force_font_js(font: &str) -> String {
    if font == "none" || font.is_empty() {
        return r#"(()=>{for(const id of["__oniya_force_font","__oniya_force_font_link"]){const e=document.getElementById(id);if(e)e.remove();}})();"#.into();
    }
    let (gf_name, stack, is_mono) = match font {
        "dm-sans" => (Some("DM Sans"), r#""DM Sans", system-ui, -apple-system, sans-serif"#.to_string(), false),
        "inter" => (Some("Inter"), r#""Inter", system-ui, -apple-system, sans-serif"#.to_string(), false),
        "jakarta" => (Some("Plus Jakarta Sans"), r#""Plus Jakarta Sans", system-ui, -apple-system, sans-serif"#.to_string(), false),
        "space-grotesk" => (Some("Space Grotesk"), r#""Space Grotesk", system-ui, -apple-system, sans-serif"#.to_string(), false),
        "jetbrains-mono" => (Some("JetBrains Mono"), r#""JetBrains Mono", ui-monospace, monospace"#.to_string(), true),
        "playfair" => (Some("Playfair Display"), r#""Playfair Display", Georgia, serif"#.to_string(), false),
        "system" => (None, r#"system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif"#.to_string(), false),
        "serif" => (None, r#"Georgia, "Times New Roman", serif"#.to_string(), false),
        "mono" => (None, r#"ui-monospace, "Cascadia Mono", Consolas, monospace"#.to_string(), true),
        other => {
            let name = other.strip_prefix("custom:").unwrap_or(other).trim();
            let clean: String = name
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
                .collect();
            if clean.is_empty() {
                return r#"(()=>{for(const id of["__oniya_force_font","__oniya_force_font_link"]){const e=document.getElementById(id);if(e)e.remove();}})();"#.into();
            }
            let stack = format!(r#""{clean}", system-ui, -apple-system, sans-serif"#);
            return build_force_font_script(Some(&clean), &stack, false);
        }
    };
    build_force_font_script(gf_name, &stack, is_mono)
}

fn build_force_font_script(gf_name: Option<&str>, stack: &str, is_mono: bool) -> String {
    let sel = if is_mono {
        r#"html, body, body *:not(i):not([class*="icon"]):not([class*="fa-"]):not(.material-icons)"#
    } else {
        r#"html, body, body *:not(i):not([class*="icon"]):not([class*="fa-"]):not(.material-icons):not(code):not(pre):not(kbd)"#
    };
    let link_js = match gf_name {
        Some(name) => {
            let q = name.replace(' ', "+");
            let href = format!("https://fonts.googleapis.com/css2?family={q}:wght@400;500;600;700&display=swap");
            format!(
                r#"let l=document.getElementById("__oniya_force_font_link");if(!l){{l=document.createElement("link");l.id="__oniya_force_font_link";l.rel="stylesheet";(document.head||document.documentElement).appendChild(l);}}l.href={href};"#,
                href = serde_json::to_string(&href).unwrap()
            )
        }
        None => r#"const l=document.getElementById("__oniya_force_font_link");if(l)l.remove();"#.into(),
    };
    format!(
        r#"(()=>{{
{link_js}
const id="__oniya_force_font";
let s=document.getElementById(id);
if(!s){{s=document.createElement("style");s.id=id;(document.head||document.documentElement).appendChild(s);}}
s.textContent={css};
}})();"#,
        link_js = link_js,
        css = serde_json::to_string(&format!("{sel}{{font-family:{stack}!important}}")).unwrap()
    )
}

fn webpage_corners_js(prefs: &UiPrefs) -> String {
    let is_vert = prefs.layout == "vertical" || prefs.position == "left" || prefs.position == "right";
    let swap_scroll = prefs.scrollbar == "left"
        || ((prefs.scrollbar == "auto" || prefs.scrollbar.is_empty()) && is_vert && prefs.position == "right");
    let hide_scroll = prefs.scrollbar == "none";
    let rtl_js = if hide_scroll {
        r#"let st=document.getElementById("__oniya_rtl_scroll");if(!st){st=document.createElement("style");st.id="__oniya_rtl_scroll";(document.head||document.documentElement).appendChild(st);}st.textContent="html,body{scrollbar-width:none!important}html::-webkit-scrollbar,body::-webkit-scrollbar{display:none!important;width:0!important;height:0!important}";"#
    } else if swap_scroll {
        r#"let st=document.getElementById("__oniya_rtl_scroll");if(!st){st=document.createElement("style");st.id="__oniya_rtl_scroll";(document.head||document.documentElement).appendChild(st);}st.textContent="html{overflow:hidden!important;height:100%!important}body{height:100%!important;overflow-y:auto!important;overflow-x:hidden!important;direction:rtl!important}body>*{direction:ltr!important}";"#
    } else {
        r#"const st=document.getElementById("__oniya_rtl_scroll");if(st)st.remove();"#
    };
    let r = prefs.corner_radius.clamp(0, 32);
    if r == 0 || (prefs.layout == "dock" && prefs.dock_float) {
        return format!(
            r#"(()=>{{{rtl_js}const e=document.getElementById("__oniya_corners");if(e)e.remove();}})();"#,
            rtl_js = rtl_js
        );
    }
    let strip = if prefs.dark {
        match prefs.accent.as_str() {
            "blue" => "#1c1f24",
            "emerald" => "#1b2021",
            "violet" => "#1e1d26",
            "rose" => "#231c20",
            "amber" => "#211e1a",
            _ => "#191b20",
        }
    } else {
        match prefs.accent.as_str() {
            "blue" => "#dfe8f6",
            "emerald" => "#ddefea",
            "violet" => "#e8e6f6",
            "rose" => "#f5e4ea",
            "amber" => "#f5ece0",
            _ => "#eef0f3",
        }
    };
    let (c1, c2) = if is_vert {
        if prefs.position == "right" {
            (format!("top:0;right:0;background:radial-gradient(circle at 0 {r}px,transparent {r}px,C {r}.5px)"),
             format!("bottom:0;right:0;background:radial-gradient(circle at 0 0,transparent {r}px,C {r}.5px)"))
        } else {
            (format!("top:0;left:0;background:radial-gradient(circle at {r}px {r}px,transparent {r}px,C {r}.5px)"),
             format!("bottom:0;left:0;background:radial-gradient(circle at {r}px 0,transparent {r}px,C {r}.5px)"))
        }
    } else if prefs.position == "bottom" {
        (format!("bottom:0;left:0;background:radial-gradient(circle at {r}px 0,transparent {r}px,C {r}.5px)"),
         format!("bottom:0;right:0;background:radial-gradient(circle at 0 0,transparent {r}px,C {r}.5px)"))
    } else {
        (format!("top:0;left:0;background:radial-gradient(circle at {r}px {r}px,transparent {r}px,C {r}.5px)"),
         format!("top:0;right:0;background:radial-gradient(circle at 0 {r}px,transparent {r}px,C {r}.5px)"))
    };
    let s1 = c1.replace('C', strip);
    let s2 = c2.replace('C', strip);
    format!(
        r#"(()=>{{
{rtl_js}
const id="__oniya_corners";
let h=document.getElementById(id);
if(!h){{h=document.createElement("div");h.id=id;h.style.cssText="all:initial;position:fixed;inset:0;pointer-events:none;z-index:2147483646";const a=document.createElement("div"),b=document.createElement("div");h.appendChild(a);h.appendChild(b);(document.documentElement||document.body).appendChild(h);}}
const base="position:fixed;width:{r}px;height:{r}px;pointer-events:none;";
h.children[0].style.cssText=base+{s1};
h.children[1].style.cssText=base+{s2};
}})();"#,
        rtl_js = rtl_js,
        r = r,
        s1 = serde_json::to_string(&s1).unwrap(),
        s2 = serde_json::to_string(&s2).unwrap()
    )
}

fn dock_pad_js(enabled: bool, dark: bool) -> String {
    if !enabled {
        return r#"(()=>{const e=document.getElementById("__oniya_dock_pad");if(e)e.remove();})();"#.into();
    }
    let bg = if dark { "#111318" } else { "#eef0f3" };
    format!(
        r#"(()=>{{
const id="__oniya_dock_pad";
let s=document.getElementById(id);
if(!s){{s=document.createElement("style");s.id=id;(document.head||document.documentElement).appendChild(s);}}
s.textContent="html{{position:relative!important;padding-top:76px!important;scroll-padding-top:80px!important;box-sizing:border-box!important}}html::before{{content:''!important;position:absolute!important;top:0!important;left:0!important;right:0!important;height:76px!important;background:{bg}!important;pointer-events:none!important;z-index:0!important}}";
}})();"#,
        bg = bg
    )
}

fn dock_float_bounds(wb: Rect, scale: f64, collapsed: bool, pos: Option<(i32, i32)>) -> Rect {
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

fn rebuild_layout(ctrl: &SharedCtrl) {
    let (win, toolbar, content, tabs, active_id, is_vert, pos, is_dock_float, scale, old_overlay, dock_col, dock_pos) = {
        let mut c = ctrl.borrow_mut();
        let (Some(win), Some(toolbar), Some(content)) = (
            c.main_window.clone(),
            c.toolbar_view.clone(),
            c.content_panel.clone(),
        ) else {
            return;
        };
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

    if is_dock_float {
        win.add_child_view(Some(&mut content_v));
        if let Some(layout) = layout {
            layout.set_flex_for_view(Some(&mut content_v), 1);
        }
    } else if first_content {
        win.add_child_view(Some(&mut content_v));
        win.add_child_view(Some(&mut toolbar_v));
        if let Some(layout) = layout {
            layout.set_flex_for_view(Some(&mut toolbar_v), 0);
            layout.set_flex_for_view(Some(&mut content_v), 1);
        }
    } else {
        win.add_child_view(Some(&mut toolbar_v));
        win.add_child_view(Some(&mut content_v));
        if let Some(layout) = layout {
            layout.set_flex_for_view(Some(&mut toolbar_v), 0);
            layout.set_flex_for_view(Some(&mut content_v), 1);
        }
    }

    // Ensure content panel uses FillLayout so the active tab fills it exactly
    content.set_to_fill_layout();
    content.layout();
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

fn close_tab(ctrl: &SharedCtrl, id: &str) {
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

fn open_modal(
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
    let (created_now, same_kind, target) = {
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
            (true, false, c.modal_popup.as_mut().map(|p| { p.visible = true; (p.window.clone(), p.view.clone()) }))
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
            (false, same, t.map(|(win, view, nu)| {
                if let Some(u) = nu {
                    if let Some(b) = view.browser() {
                        if let Some(f) = b.main_frame() {
                            let cs = cef_str(&u);
                            f.load_url(Some(&cs));
                        }
                    }
                }
                (win, view)
            }))
        }
    };
    let _ = created_now;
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

fn hide_popup(ctrl: &SharedCtrl, kind: &'static str, js: Option<&str>) {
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

fn open_cmd(ctrl: &SharedCtrl) {
    open_cmd_with_url(ctrl, None);
}

fn open_cmd_with_url(ctrl: &SharedCtrl, initial_url: Option<&str>) {
    {
        let c = ctrl.borrow();
        *c.state.cmd_prefill.lock().unwrap() = initial_url.map(|s| s.to_string());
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
            serde_json::to_string(u).unwrap_or_else(|_| "\"\"".into())
        ),
        None => "window.__openCmd && window.__openCmd();".to_string(),
    };
    open_modal(ctrl, "cmd", "cmd.html", x, y, w, h, Some(&js));
}

fn toggle_cmd(ctrl: &SharedCtrl) {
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
        BrowserCmd::MenuAt { .. } => {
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
                if let Some(b) = ctrl.borrow().active_browser() {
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
                *c.state.prefs.lock().unwrap() = c.prefs.clone();
                c.apply_chrome_prefs();
            }
            _ => {}
        },
        BrowserCmd::PluginsUpdated => {}
        BrowserCmd::PluginRun { id } => match id.as_str() {
            "screenshot" => {
                let (wb, s) = {
                    let c = ctrl.borrow();
                    (
                        c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                        c.prefs.scale.clamp(0.75, 2.5),
                    )
                };
                let w = ((480.0 * s).round() as i32).min((wb.width - 40).max(380));
                let h = ((148.0 * s).round() as i32).min((wb.height - 40).max(130));
                open_modal(
                    ctrl,
                    "screenshot",
                    "screenshot.html",
                    wb.x + (wb.width - w) / 2,
                    wb.y + 72,
                    w,
                    h,
                    Some("window.__refreshShot && window.__refreshShot();"),
                );
            }
            "cookies" | "cookies_refresh" => {
                let state = ctrl.borrow().state.clone();
                state.cookies.lock().unwrap().clear();
                if let Some(mgr) = cookie_manager_get_global_manager(None) {
                    let mut visitor = CookieCollector::new(state, Arc::new(std::sync::Mutex::new(Vec::new())));
                    mgr.visit_all_cookies(Some(&mut visitor));
                }
                if id == "cookies" {
                    let (wb, s) = {
                        let c = ctrl.borrow();
                        (
                            c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                            c.prefs.scale.clamp(0.75, 2.5),
                        )
                    };
                    let w = ((640.0 * s).round() as i32).min((wb.width - 40).max(420));
                    let h = ((460.0 * s).round() as i32).min((wb.height - 40).max(320));
                    open_modal(
                        ctrl,
                        "cookies",
                        "cookies.html",
                        wb.x + (wb.width - w) / 2,
                        wb.y + (wb.height - h) / 2,
                        w,
                        h,
                        Some("window.__refreshCookies && window.__refreshCookies();"),
                    );
                }
            }
            "cookies_clear" => {
                if let Some(mgr) = cookie_manager_get_global_manager(None) {
                    mgr.delete_cookies(None, None, None);
                }
                ctrl.borrow().state.cookies.lock().unwrap().clear();
            }
            "history" => {
                let (wb, s) = {
                    let c = ctrl.borrow();
                    (
                        c.main_window.as_ref().map(|w| w.bounds()).unwrap_or_default(),
                        c.prefs.scale.clamp(0.75, 2.5),
                    )
                };
                let w = ((680.0 * s).round() as i32).min((wb.width - 40).max(420));
                let h = ((480.0 * s).round() as i32).min((wb.height - 40).max(320));
                open_modal(
                    ctrl,
                    "history",
                    "history.html",
                    wb.x + (wb.width - w) / 2,
                    wb.y + (wb.height - h) / 2,
                    w,
                    h,
                    Some("window.__refreshHistory && window.__refreshHistory();"),
                );
            }
            "player_mini" => {
                if let Some(b) = ctrl.borrow().active_browser() {
                    if let Some(f) = b.main_frame() {
                        let js = cef_str(
                            "(()=>{const v=document.querySelector('video');if(!v)return;if(document.pictureInPictureElement){document.exitPictureInPicture().catch(()=>{});}else if(v.requestPictureInPicture){v.requestPictureInPicture().catch(()=>{});}})()",
                        );
                        let u = cef_str("");
                        f.execute_java_script(Some(&js), Some(&u), 0);
                    }
                }
            }
            _ => {}
        },
        BrowserCmd::ScreenshotCapture { mode, x, y, w, h } => {
            if mode == "select" {
                hide_popup(ctrl, "modal", None);
                if let Some(b) = ctrl.borrow().active_browser() {
                    if let Some(f) = b.main_frame() {
                        let js = cef_str(
                            r#"(()=>{if(document.getElementById("__oniya_crop_ov"))return;
const ov=document.createElement("div");ov.id="__oniya_crop_ov";
ov.style.cssText="all:initial;position:fixed;inset:0;z-index:2147483647;cursor:crosshair;background:rgba(0,0,0,0.28);user-select:none;";
const box=document.createElement("div");
box.style.cssText="position:fixed;border:2px solid #3b82f6;background:rgba(59,130,246,0.14);box-shadow:0 0 0 9999px rgba(0,0,0,0.28);display:none;pointer-events:none;border-radius:4px;";
const tag=document.createElement("div");
tag.style.cssText="position:fixed;top:14px;left:50%;transform:translateX(-50%);padding:6px 12px;border-radius:999px;background:#111318;color:#fff;font:500 12px/1.2 sans-serif;box-shadow:0 6px 20px rgba(0,0,0,.35);pointer-events:none;";
tag.textContent="Drag to capture area · Esc to cancel";
ov.appendChild(box);ov.appendChild(tag);(document.documentElement||document.body).appendChild(ov);
let sx=0,sy=0,drag=false;
const cleanup=(ok)=>{window.removeEventListener("keydown",onKey,true);ov.remove();if(!ok)console.log("__ONIYA_CROP_CANCEL__");};
const onKey=(e)=>{if(e.key==="Escape"){e.preventDefault();cleanup(false);}};
window.addEventListener("keydown",onKey,true);
ov.addEventListener("mousedown",(e)=>{if(e.button!==0)return;drag=true;sx=e.clientX;sy=e.clientY;box.style.display="block";box.style.left=sx+"px";box.style.top=sy+"px";box.style.width="0";box.style.height="0";});
ov.addEventListener("mousemove",(e)=>{if(!drag)return;const lx=Math.min(sx,e.clientX),ty=Math.min(sy,e.clientY),rw=Math.abs(e.clientX-sx),rh=Math.abs(e.clientY-sy);box.style.left=lx+"px";box.style.top=ty+"px";box.style.width=rw+"px";box.style.height=rh+"px";tag.textContent=Math.round(rw)+" × "+Math.round(rh)+" px";});
ov.addEventListener("mouseup",(e)=>{if(!drag)return;drag=false;const lx=Math.min(sx,e.clientX),ty=Math.min(sy,e.clientY),rw=Math.abs(e.clientX-sx),rh=Math.abs(e.clientY-sy);const ok=rw>6&&rh>6;const vw=window.innerWidth||1,vh=window.innerHeight||1;const rect={x:Math.max(0,lx/vw),y:Math.max(0,ty/vh),w:Math.min(1,rw/vw),h:Math.min(1,rh/vh)};cleanup(ok);if(ok){requestAnimationFrame(()=>requestAnimationFrame(()=>{console.log("__ONIYA_CROP__:"+JSON.stringify(rect));}));}});
})();"#,
                        );
                        let u = cef_str("");
                        f.execute_java_script(Some(&js), Some(&u), 0);
                    }
                }
                return;
            }
            if mode == "full" {
                if let Some(b) = ctrl.borrow().active_browser() {
                    if let Some(f) = b.main_frame() {
                        let js = cef_str(
                            r#"(()=>{const el=document.documentElement;console.log("__ONIYA_FULL__:"+JSON.stringify({w:Math.max(el.scrollWidth||0,window.innerWidth||800),h:Math.max(el.scrollHeight||0,window.innerHeight||600)}));})();"#,
                        );
                        let u = cef_str("");
                        f.execute_java_script(Some(&js), Some(&u), 0);
                    }
                }
                return;
            }
            let (browser, state, zoom) = {
                let c = ctrl.borrow();
                (c.active_browser(), c.state.clone(), c.prefs.scale.clamp(0.75, 2.5))
            };
            *state.last_screenshot.lock().unwrap() = None;
            *state.last_screenshot_bytes.lock().unwrap() = None;
            *state.last_screenshot_error.lock().unwrap() = None;
            *state.last_screenshot_crop.lock().unwrap() = if mode == "region" && w > 0.0 && h > 0.0 {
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
                        *ctrl.borrow().state.last_screenshot_error.lock().unwrap() =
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
                let mh = ((148.0 * s).round() as i32).min((wb.height - 40).max(130));
                open_modal(
                    ctrl,
                    "screenshot",
                    "screenshot.html",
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

fn decode_b64(input: &str) -> Vec<u8> {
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

wrap_dev_tools_message_observer! {
    struct CaptureObserver {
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
                *self.state.last_screenshot_error.lock().unwrap() = Some(msg);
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
            *self.state.last_screenshot_bytes.lock().unwrap() = Some(png.clone());
            if self.state.last_screenshot_crop.lock().unwrap().is_some() {
                return;
            }
            let (auto_save, save_dir) = {
                let list = self.state.plugins.lock().unwrap();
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
                    *self.state.last_screenshot.lock().unwrap() =
                        Some(fp.to_string_lossy().to_string());
                }
            }
        }
    }
}

wrap_cookie_visitor! {
    struct CookieCollector {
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
                let mut items = self.items.lock().unwrap();
                if items.len() < 500 {
                    items.push(server::CookieEntry {
                        name: ck.name.to_string(),
                        domain: ck.domain.to_string(),
                        path: ck.path.to_string(),
                        secure: ck.secure != 0,
                        httponly: ck.httponly != 0,
                    });
                }
            }
            if count + 1 >= total {
                let collected = std::mem::take(&mut *self.items.lock().unwrap());
                *self.state.cookies.lock().unwrap() = collected;
            }
            1
        }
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
                self.ctrl
                    .borrow()
                    .state
                    .send_cmd(BrowserCmd::PluginRun { id: "screenshot".into() });
                return 1;
            }
            if let Some(rest) = msg.strip_prefix("__ONIYA_FULL__:") {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(rest) {
                    let w = v.get("w").and_then(|n| n.as_f64()).unwrap_or(1280.0);
                    let h = v.get("h").and_then(|n| n.as_f64()).unwrap_or(800.0);
                    self.ctrl.borrow().state.send_cmd(BrowserCmd::ScreenshotCapture {
                        mode: "full_clip".into(),
                        x: 0.0,
                        y: 0.0,
                        w,
                        h,
                    });
                }
                return 1;
            }
            if let Some(rest) = msg.strip_prefix("__ONIYA_CROP__:") {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(rest) {
                    let x = v.get("x").and_then(|n| n.as_f64()).unwrap_or(0.0);
                    let y = v.get("y").and_then(|n| n.as_f64()).unwrap_or(0.0);
                    let w = v.get("w").and_then(|n| n.as_f64()).unwrap_or(0.0);
                    let h = v.get("h").and_then(|n| n.as_f64()).unwrap_or(0.0);
                    self.ctrl.borrow().state.send_cmd(BrowserCmd::ScreenshotCapture {
                        mode: "region".into(),
                        x,
                        y,
                        w,
                        h,
                    });
                }
                return 1;
            }
            0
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
    struct TabLoadHandler {
        ctrl: SharedCtrl,
    }
    impl LoadHandler {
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
            let (dark, web_theme, scale, dock_pad, force_font, corners_js, rec_history, state) = {
                let c = self.ctrl.borrow();
                let rec = c
                    .state
                    .plugins
                    .lock()
                    .unwrap()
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
                            let c = self.ctrl.borrow();
                            c.tabs.iter().find(|t| t.view.browser().map(|tb| tb.identifier()) == Some(b.identifier())).map(|t| t.title.clone())
                        })
                        .unwrap_or_else(|| url_str.clone());
                    let ts = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let mut h = state.history.lock().unwrap();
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
                    if let Some(h) = b.host() {
                        h.set_zoom_level(scale.clamp(0.75, 2.5).ln() / 1.2_f64.ln());
                    }
                }
            }
            if web_theme {
                let wt = cef_str(&webpage_theme_js(dark, true));
                let url = cef_str("");
                f.execute_java_script(Some(&wt), Some(&url), 0);
            }
            if dock_pad {
                let dp = cef_str(&dock_pad_js(true, dark));
                let url = cef_str("");
                f.execute_java_script(Some(&dp), Some(&url), 0);
            }
            if force_font != "none" && !force_font.is_empty() {
                let ff = cef_str(&force_font_js(&force_font));
                let url = cef_str("");
                f.execute_java_script(Some(&ff), Some(&url), 0);
            }
            {
                let cr = cef_str(&corners_js);
                let url = cef_str("");
                f.execute_java_script(Some(&cr), Some(&url), 0);
            }
            let js = cef_str(
                r#"(()=>{if(window.__oniyaSwipeInit)return;window.__oniyaSwipeInit=true;
const host=document.createElement("div");host.style.cssText="all:initial;position:fixed;inset:0;pointer-events:none;z-index:2147483647";
const sh=host.attachShadow({mode:"open"});
const st=document.createElement("style");
st.textContent=`.p{position:fixed;top:50%;width:46px;height:46px;border-radius:999px;display:flex;align-items:center;justify-content:center;background:rgba(20,23,29,.88);color:#e2e8f0;box-shadow:0 10px 28px rgba(0,0,0,.38);backdrop-filter:blur(12px);opacity:0;transition:transform 280ms cubic-bezier(.34,1.56,.64,1),opacity 180ms ease,background 160ms ease,color 160ms ease}.p.l{left:-56px;transform:translate3d(0,-50%,0) scale(.75)}.p.r{right:-56px;transform:translate3d(0,-50%,0) scale(.75)}.p.ready{background:#2563eb;color:#fff}.p svg.ring{position:absolute;inset:0;width:46px;height:46px;transform:rotate(-90deg)}.p svg.ring circle{fill:none;stroke:rgba(255,255,255,.16);stroke-width:2.5}.p svg.ring circle.fg{stroke:#60a5fa;stroke-dasharray:126;stroke-dashoffset:126;stroke-linecap:round;transition:stroke 140ms ease}.p.ready svg.ring circle.fg{stroke:#fff}.p svg.arr{width:19px;height:19px;stroke:currentColor;fill:none;stroke-width:2.2;stroke-linecap:round;stroke-linejoin:round;position:relative;z-index:1}`;
sh.appendChild(st);
const mk=(cls,d)=>{const el=document.createElement("div");el.className="p "+cls;el.style.cssText=`position:fixed;top:50%;width:46px;height:46px;border-radius:999px;display:flex;align-items:center;justify-content:center;background:rgba(20,23,29,.88);color:rgb(226,232,240);box-shadow:0 10px 28px rgba(0,0,0,.38);opacity:0;pointer-events:none;${cls==="l"?"left:-56px":"right:-56px"}`;el.innerHTML=`<svg class="ring" width="46" height="46" fill="none" viewBox="0 0 46 46" style="position:absolute;inset:0;width:46px;height:46px;transform:rotate(-90deg)"><circle cx="23" cy="23" r="20" fill="none" stroke="rgba(255,255,255,.16)" stroke-width="2.5"/><circle class="fg" cx="23" cy="23" r="20" fill="none" stroke="rgb(96,165,250)" stroke-width="2.5" stroke-dasharray="126" stroke-dashoffset="126" stroke-linecap="round"/></svg><svg class="arr" width="19" height="19" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" viewBox="0 0 24 24" style="position:relative;z-index:1">${d}</svg>`;return el;};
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

wrap_life_span_handler! {
    struct TabLifeSpanHandler {
        ctrl: SharedCtrl,
        state: Arc<AppState>,
    }
    impl LifeSpanHandler {
        fn on_before_close(&self, browser: Option<&mut Browser>) {
            let Some(b) = browser else { return; };
            let bid = b.identifier();
            let mut c = self.ctrl.borrow_mut();
            if let Some(pos) = c.closing_views.iter().position(|(id, _)| *id == bid) {
                c.closing_views.remove(pos);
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
            let (win, content, ov_info) = {
                let c = self.ctrl.borrow();
                (
                    c.main_window.clone(),
                    c.content_panel.clone(),
                    c.dock_overlay
                        .clone()
                        .map(|ov| (ov, c.prefs.scale, c.dock_collapsed, c.dock_pos)),
                )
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
            let pops: Vec<Window> = {
                let c = self.ctrl.borrow();
                [&c.menu_popup, &c.modal_popup]
                    .into_iter()
                    .flatten()
                    .map(|p| p.window.clone())
                    .collect()
            };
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
                let cmd = match self.kind {
                    "menu" => Some("close_menu"),
                    "modal" | "cmd" | "settings" | "inspector" | "cert" => {
                        let my_id = self.view.browser().map(|b| b.identifier());
                        let c = self.ctrl.borrow();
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
                if let Some(c) = cmd {
                    self.ctrl.borrow().state.send_cmd(BrowserCmd::Action(c.into()));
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
                let val = pl.value.trim();
                if pl.id == "dns_doh" && !val.is_empty() {
                    let k1 = cef_str("dns-over-https-mode");
                    let v1 = cef_str("secure");
                    let k2 = cef_str("dns-over-https-templates");
                    let v2 = cef_str(val);
                    cl.append_switch_with_value(Some(&k1), Some(&v1));
                    cl.append_switch_with_value(Some(&k2), Some(&v2));
                } else if pl.id == "vpn_proxy" && !val.is_empty() {
                    let k = cef_str("proxy-server");
                    let v = cef_str(val);
                    cl.append_switch_with_value(Some(&k), Some(&v));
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
