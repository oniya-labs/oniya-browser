use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn lock_or_recover<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn to_json_string<T: Serialize>(val: &T, fallback: &str) -> String {
    serde_json::to_string(val).unwrap_or_else(|_| fallback.to_string())
}

#[derive(RustEmbed)]
#[folder = "ui/"]
struct UiAssets;

#[derive(Clone, Debug, Default, Serialize)]
pub struct CertInfo {
    pub url: String,
    pub host: String,
    pub secure: bool,
    pub protocol: String,
    pub status: String,
    pub subject: String,
    pub issuer: String,
    pub valid_from: String,
    pub valid_until: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingRequest {
    pub id: String,
    pub tab_id: String,
    pub page_host: String,
    pub method: String,
    #[serde(rename = "type")]
    pub res_type: String,
    pub url: String,
    pub domain: String,
    pub status: i32,
    pub blocked: bool,
    pub ts: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlockEntry {
    pub id: String,
    pub domain: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TabInfo {
    pub id: String,
    pub title: String,
    pub url: String,
    pub active: bool,
    #[serde(default)]
    pub loading: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    #[serde(default = "default_bm_folder")]
    pub folder: String,
    pub created_at: i64,
}

fn default_bm_folder() -> String {
    "Bar".into()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiPrefs {
    #[serde(default = "default_layout")]
    pub layout: String,
    #[serde(default = "default_position")]
    pub position: String,
    #[serde(default = "default_true")]
    pub dark: bool,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default = "default_search")]
    pub search_engine: String,
    #[serde(default = "default_newtab")]
    pub new_tab_url: String,
    #[serde(default)]
    pub show_pill: bool,
    #[serde(default = "default_true")]
    pub webgpu: bool,
    #[serde(default)]
    pub web_theme: bool,
    #[serde(default = "default_scale")]
    pub scale: f64,
    #[serde(default)]
    pub dock_float: bool,
    #[serde(default = "default_force_font")]
    pub force_font: String,
    #[serde(default = "default_preset")]
    pub preset: String,
    #[serde(default = "default_scrollbar")]
    pub scrollbar: String,
    #[serde(default = "default_corner_radius")]
    pub corner_radius: i32,
    #[serde(default = "default_app_dock")]
    pub app_dock: String,
    #[serde(default = "default_true")]
    pub bookmark_bar: bool,
}

fn default_layout() -> String {
    "vertical".into()
}
fn default_position() -> String {
    "left".into()
}
fn default_accent() -> String {
    "blue".into()
}
fn default_search() -> String {
    "duckduckgo_lite".into()
}
fn default_newtab() -> String {
    "https://lite.duckduckgo.com/lite/".into()
}
fn default_scale() -> f64 {
    1.0
}
fn default_true() -> bool {
    true
}
fn default_force_font() -> String {
    "none".into()
}
fn default_preset() -> String {
    "none".into()
}
fn default_scrollbar() -> String {
    "auto".into()
}
fn default_corner_radius() -> i32 {
    18
}
fn default_app_dock() -> String {
    "none".into()
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            layout: default_layout(),
            position: default_position(),
            dark: false,
            accent: default_accent(),
            search_engine: default_search(),
            new_tab_url: default_newtab(),
            show_pill: false,
            webgpu: true,
            web_theme: false,
            scale: 1.0,
            dock_float: false,
            force_font: default_force_font(),
            preset: default_preset(),
            scrollbar: default_scrollbar(),
            corner_radius: default_corner_radius(),
            app_dock: default_app_dock(),
            bookmark_bar: true,
        }
    }
}

pub fn prefs_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata)
            .join("oniya-browser")
            .join("prefs.json");
    }
    PathBuf::from("prefs.json")
}

pub fn load_prefs() -> UiPrefs {
    let mut p = UiPrefs::default();
    if let Ok(data) = std::fs::read_to_string(prefs_path()) {
        if let Ok(parsed) = serde_json::from_str::<UiPrefs>(&data) {
            p = parsed;
        }
    }
    if p.layout.is_empty() || p.layout == "dock" {
        p.layout = "single".into();
        p.dock_float = false;
    }
    if p.position.is_empty() {
        p.position = "top".into();
    }
    if p.accent.is_empty() {
        p.accent = "blue".into();
    }
    if p.search_engine.is_empty() {
        p.search_engine = "duckduckgo_lite".into();
    }
    if p.new_tab_url.is_empty() || p.new_tab_url == "about:blank" {
        p.new_tab_url = "https://lite.duckduckgo.com/lite/".into();
    }
    if p.scale < 0.75 || p.scale > 2.5 {
        p.scale = 1.0;
    }
    p.corner_radius = p.corner_radius.clamp(0, 32);
    p
}

pub fn save_prefs(p: &UiPrefs) {
    let fp = prefs_path();
    if let Some(parent) = fp.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(p) {
        let _ = std::fs::write(fp, json);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub icon: String,
    pub version: String,
    pub installed: bool,
    pub enabled: bool,
    #[serde(default)]
    pub value: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub ts: i64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CookieEntry {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub secure: bool,
    pub httponly: bool,
    pub same_site: String,
    pub expires: Option<i64>,
}

pub const APPS_REGISTRY_URL: &str =
    "https://raw.githubusercontent.com/oniya-labs/oniya-apps/main/registry.json";

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoteAppEntry {
    id: String,
    name: String,
    description: String,
    category: String,
    icon: String,
    version: String,
    #[serde(default)]
    default_value: String,
}

#[derive(Clone, Debug, Deserialize)]
struct RemoteRegistry {
    #[serde(default)]
    apps: Vec<RemoteAppEntry>,
}

pub fn default_plugins() -> Vec<PluginInfo> {
    let ver = env!("CARGO_PKG_VERSION");
    vec![
        PluginInfo {
            id: "screenshot".into(),
            name: "Screenshot".into(),
            description: "Capture region, visible, or full page to PNG.".into(),
            category: "Tools".into(),
            icon: "on-icon-camera".into(),
            version: ver.into(),
            installed: false,
            enabled: false,
            value: r#"{"autoSave":true,"saveDir":""}"#.into(),
        },
        PluginInfo {
            id: "cookies".into(),
            name: "Cookies".into(),
            description: "Enable cookie storage & persistence (0 cookies stored by default).".into(),
            category: "Privacy".into(),
            icon: "on-icon-shield-check".into(),
            version: ver.into(),
            installed: false,
            enabled: false,
            value: String::new(),
        },
        PluginInfo {
            id: "history".into(),
            name: "Session History".into(),
            description: "Opt-in visited pages log (off by default).".into(),
            category: "Privacy".into(),
            icon: "on-icon-clock".into(),
            version: ver.into(),
            installed: false,
            enabled: false,
            value: String::new(),
        },
        PluginInfo {
            id: "player_mini".into(),
            name: "PlayerMini".into(),
            description: "Pop active video into an always-on-top mini player.".into(),
            category: "Media".into(),
            icon: "on-icon-play".into(),
            version: ver.into(),
            installed: false,
            enabled: false,
            value: String::new(),
        },
        PluginInfo {
            id: "dns_doh".into(),
            name: "DNS over HTTPS".into(),
            description: "Encrypt DNS queries (Cloudflare, Quad9, AdGuard, Custom).".into(),
            category: "Network".into(),
            icon: "on-icon-globe".into(),
            version: ver.into(),
            installed: false,
            enabled: false,
            value: "https://cloudflare-dns.com/dns-query".into(),
        },
        PluginInfo {
            id: "vpn_proxy".into(),
            name: "VPN Proxy".into(),
            description: "Route browser traffic via local SOCKS5 / HTTP / WARP tunnel.".into(),
            category: "Network".into(),
            icon: "on-icon-lock".into(),
            version: ver.into(),
            installed: false,
            enabled: false,
            value: "socks5://127.0.0.1:1080".into(),
        },
        PluginInfo {
            id: "bookmarks".into(),
            name: "Bookmarks".into(),
            description: "Save & organize bookmarks with a URL bar icon and bookmark toolbar.".into(),
            category: "Productivity".into(),
            icon: "on-icon-bookmark".into(),
            version: ver.into(),
            installed: false,
            enabled: false,
            value: String::new(),
        },
        PluginInfo {
            id: "storage".into(),
            name: "Persistent Storage".into(),
            description: "Persist localStorage, IndexedDB, cache, and site data across restarts.".into(),
            category: "Privacy".into(),
            icon: "on-icon-database".into(),
            version: ver.into(),
            installed: false,
            enabled: false,
            value: String::new(),
        },
    ]
}

pub fn bookmarks_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata)
            .join("oniya-browser")
            .join("bookmarks.json");
    }
    PathBuf::from("bookmarks.json")
}

pub fn load_bookmarks() -> Vec<BookmarkEntry> {
    if let Ok(data) = std::fs::read_to_string(bookmarks_path()) {
        if let Ok(parsed) = serde_json::from_str::<Vec<BookmarkEntry>>(&data) {
            return parsed;
        }
    }
    Vec::new()
}

pub fn save_bookmarks(list: &[BookmarkEntry]) {
    let path = bookmarks_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string_pretty(list) {
        let _ = std::fs::write(path, json);
    }
}

pub fn bookmarks_enabled(list: &[PluginInfo]) -> bool {
    list.iter().any(|p| p.id == "bookmarks" && p.installed && p.enabled)
}

fn apps_dir() -> PathBuf {
    plugins_path()
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.join("apps"))
        .unwrap_or_else(|| PathBuf::from("apps"))
}

fn parse_semver(s: &str) -> (u32, u32, u32) {
    let trimmed = s.trim().trim_start_matches(['v', 'V']);
    let mut parts = trimmed.split(['.', '-', '+']);
    let maj = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let min = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let pat = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    (maj, min, pat)
}

fn check_browser_update() -> serde_json::Value {
    let current = env!("CARGO_PKG_VERSION");
    let releases_url = "https://github.com/oniya-labs/oniya-browser/releases";
    if let Some(bytes) = fetch_remote_bytes("https://api.github.com/repos/oniya-labs/oniya-browser/releases/latest") {
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            if let Some(tag) = v.get("tag_name").and_then(|t| t.as_str()) {
                let latest = tag.trim_start_matches(['v', 'V']);
                let url = v.get("html_url").and_then(|u| u.as_str()).unwrap_or(releases_url);
                return serde_json::json!({
                    "checked": true,
                    "current": current,
                    "latest": latest,
                    "updateAvailable": parse_semver(latest) > parse_semver(current),
                    "url": url,
                });
            }
        }
    }
    if let Some(bytes) = fetch_remote_bytes("https://raw.githubusercontent.com/oniya-labs/oniya-browser/main/Cargo.toml") {
        let text = String::from_utf8_lossy(&bytes);
        if let Some(line) = text.lines().find(|l| l.trim_start().starts_with("version =")) {
            if let Some(latest) = line.split('"').nth(1) {
                return serde_json::json!({
                    "checked": true,
                    "current": current,
                    "latest": latest,
                    "updateAvailable": parse_semver(latest) > parse_semver(current),
                    "url": releases_url,
                });
            }
        }
    }
    serde_json::json!({
        "checked": false,
        "current": current,
        "latest": current,
        "updateAvailable": false,
        "url": releases_url,
    })
}

fn fetch_remote_bytes(url: &str) -> Option<Vec<u8>> {
    let bin = if cfg!(target_os = "windows") { "curl.exe" } else { "curl" };
    let out = std::process::Command::new(bin)
        .args(["-fsSL", "--max-time", "6", url])
        .output()
        .ok()?;
    if out.status.success() && !out.stdout.is_empty() {
        Some(out.stdout)
    } else {
        None
    }
}

pub fn sync_plugins_from_registry(list: &mut Vec<PluginInfo>) -> bool {
    let Some(bytes) = fetch_remote_bytes(APPS_REGISTRY_URL) else {
        return false;
    };
    let Ok(reg) = serde_json::from_slice::<RemoteRegistry>(&bytes) else {
        return false;
    };
    if reg.apps.is_empty() {
        return false;
    }
    let prev = list.clone();
    let mut merged = Vec::with_capacity(reg.apps.len());
    for r in reg.apps {
        let old = prev.iter().find(|x| x.id == r.id);
        merged.push(PluginInfo {
            id: r.id,
            name: r.name,
            description: r.description,
            category: r.category,
            icon: r.icon,
            version: r.version,
            installed: old.map(|x| x.installed).unwrap_or(false),
            enabled: old.map(|x| x.enabled).unwrap_or(false),
            value: old
                .map(|x| x.value.clone())
                .filter(|v| !v.is_empty())
                .unwrap_or(r.default_value),
        });
    }
    *list = merged;
    save_plugins(list);
    for p in list.iter() {
        if p.installed {
            let _ = install_app_bundle(&p.id);
        }
    }
    true
}

fn install_app_bundle(id: &str) -> bool {
    invalidate_manifest_cache(id);
    let base = format!("https://raw.githubusercontent.com/oniya-labs/oniya-apps/main/apps/{id}");
    let dir = apps_dir().join(id);
    if std::fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let Some(manifest_bytes) = fetch_remote_bytes(&format!("{base}/manifest.json")) else {
        return false;
    };
    if std::fs::write(dir.join("manifest.json"), &manifest_bytes).is_err() {
        return false;
    }
    if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&manifest_bytes) {
        for key in ["entry", "script", "selectScript", "fullScript"] {
            if let Some(fname) = v.get(key).and_then(|e| e.as_str()) {
                if !fname.is_empty() && !fname.contains("..") {
                    if let Some(bytes) = fetch_remote_bytes(&format!("{base}/{fname}")) {
                        let _ = std::fs::write(dir.join(fname), bytes);
                    }
                }
            }
        }
    }
    true
}

pub fn cookies_policy(plugins: &[PluginInfo]) -> (bool, bool) {
    let mut allow = false;
    let mut persist = false;
    for p in plugins.iter().filter(|x| x.installed && x.enabled) {
        if let Some(m) = read_app_manifest(&p.id) {
            if m.get("allowCookies").and_then(|v| v.as_bool()).unwrap_or(false) {
                allow = true;
            }
            if m.get("persistStorage").and_then(|v| v.as_bool()).unwrap_or(false)
                || m.get("persistCookies").and_then(|v| v.as_bool()).unwrap_or(false)
            {
                persist = true;
            }
        }
    }
    (allow, persist)
}

fn dir_size(path: &std::path::Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in rd.flatten() {
        let p = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_dir() {
                total = total.saturating_add(dir_size(&p));
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

pub fn profile_dir() -> PathBuf {
    plugins_path()
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.join("profile"))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default().join("profile"))
}

static MANIFEST_CACHE: std::sync::OnceLock<Mutex<std::collections::HashMap<String, Option<serde_json::Value>>>> =
    std::sync::OnceLock::new();

fn manifest_cache() -> &'static Mutex<std::collections::HashMap<String, Option<serde_json::Value>>> {
    MANIFEST_CACHE.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

fn invalidate_manifest_cache(id: &str) {
    lock_or_recover(manifest_cache()).remove(id);
}

/// Cached: this is called on every network request (cookie policy), so it must never hit the
/// disk or network more than once per app per process. Both hits and misses are remembered.
pub fn read_app_manifest(id: &str) -> Option<serde_json::Value> {
    if let Some(hit) = lock_or_recover(manifest_cache()).get(id) {
        return hit.clone();
    }
    let fp = apps_dir().join(id).join("manifest.json");
    let mut found: Option<serde_json::Value> = None;
    if let Ok(bytes) = std::fs::read(&fp) {
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            if v.get("runtime").and_then(|r| r.as_str()) == Some("oniya-host") {
                found = Some(v);
            }
        }
    }
    if found.is_none() && install_app_bundle(id) {
        if let Ok(bytes) = std::fs::read(&fp) {
            found = serde_json::from_slice::<serde_json::Value>(&bytes).ok();
        }
    }
    lock_or_recover(manifest_cache()).insert(id.to_string(), found.clone());
    found
}

pub fn read_app_file(id: &str, file: &str) -> Option<String> {
    if id.contains("..") || file.contains("..") {
        return None;
    }
    let fp = apps_dir().join(id).join(file);
    if let Ok(s) = std::fs::read_to_string(&fp) {
        return Some(s);
    }
    if install_app_bundle(id) {
        return std::fs::read_to_string(&fp).ok();
    }
    None
}

fn read_installed_app_asset(state: &Arc<AppState>, asset_path: &str) -> Option<Vec<u8>> {
    let (id, file): (&str, &str) = match asset_path {
        "screenshot.html" => ("screenshot", "index.html"),
        "cookies.html" => ("cookies", "index.html"),
        "history.html" => ("history", "index.html"),
        p if p.starts_with("apps/") => {
            let rest = &p["apps/".len()..];
            let mut parts = rest.splitn(2, '/');
            let id = parts.next()?;
            let file = parts.next()?;
            if id.is_empty() || file.is_empty() || id.contains("..") || file.contains("..") {
                return None;
            }
            (id, file)
        }
        _ => return None,
    };
    let target = apps_dir().join(id).join(file);
    if let Ok(bytes) = std::fs::read(&target) {
        return Some(bytes);
    }
    if file.starts_with("assets/") {
        if let Some(asset) = UiAssets::get(file) {
            return Some(asset.data.into_owned());
        }
        return None;
    }
    let manifest_exists = apps_dir().join(id).join("manifest.json").exists();
    let is_installed = lock_or_recover(&state.plugins)
        .iter()
        .any(|p| p.id == id && p.installed);
    if is_installed && !manifest_exists && install_app_bundle(id) {
        return std::fs::read(&target).ok();
    }
    None
}

fn uninstall_app_bundle(id: &str) {
    invalidate_manifest_cache(id);
    let dir = apps_dir().join(id);
    let _ = std::fs::remove_dir_all(dir);
    if id == "storage" {
        let pd = profile_dir();
        if pd.exists() {
            let _ = std::fs::remove_dir_all(pd);
        }
    }
}

fn plugins_path() -> std::path::PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("plugins.json").exists() {
                return dir.join("plugins.json");
            }
        }
    }
    std::path::PathBuf::from("plugins.json")
}

pub fn load_plugins() -> Vec<PluginInfo> {
    let mut catalog = default_plugins();
    let fp = plugins_path();
    if let Ok(data) = std::fs::read_to_string(&fp) {
        if let Ok(saved) = serde_json::from_str::<Vec<PluginInfo>>(&data) {
            for item in &mut catalog {
                if let Some(s) = saved.iter().find(|x| x.id == item.id) {
                    item.installed = s.installed;
                    item.enabled = s.enabled;
                    if !s.value.is_empty() {
                        item.value = s.value.clone();
                    }
                }
            }
        }
    }
    catalog
}

pub fn save_plugins(list: &[PluginInfo]) {
    let fp = plugins_path();
    if let Ok(json) = serde_json::to_string_pretty(list) {
        let _ = std::fs::write(fp, json);
    }
}

/// Validates and normalizes a DNS-over-HTTPS URI template (must be `https://` with a valid host).
pub fn validate_doh_template(raw: &str) -> Result<String, &'static str> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("DoH URL is required.");
    }
    if s.len() > 512 {
        return Err("DoH URL is too long (max 512 characters).");
    }
    if s.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("DoH URL must not contain whitespace or control characters.");
    }
    let Some(rest) = s.strip_prefix("https://") else {
        return Err("DoH URL must start with https://");
    };
    let host_port = rest.split(['/', '?', '#', '{']).next().unwrap_or("");
    let host = host_port
        .rsplit_once(':')
        .map(|(h, _)| h)
        .unwrap_or(host_port);
    if host.is_empty() || host.contains('@') || host == "." {
        return Err("DoH URL must include a valid hostname.");
    }
    Ok(s.to_string())
}

/// Returns `(enabled, validated_template)` for the `dns_doh` plugin.
pub fn dns_doh_config(list: &[PluginInfo]) -> (bool, String) {
    if let Some(p) = list.iter().find(|p| p.id == "dns_doh") {
        if p.installed && p.enabled {
            let candidate = if p.value.trim().is_empty() {
                "https://cloudflare-dns.com/dns-query"
            } else {
                p.value.as_str()
            };
            if let Ok(valid) = validate_doh_template(candidate) {
                return (true, valid);
            }
        }
    }
    (false, String::new())
}

/// Returns `(enabled, validated_proxy_url)` for the `vpn_proxy` plugin.
pub fn vpn_proxy_config(list: &[PluginInfo]) -> (bool, String) {
    if let Some(p) = list.iter().find(|p| p.id == "vpn_proxy") {
        if p.installed && p.enabled {
            let candidate = if p.value.trim().is_empty() {
                "socks5://127.0.0.1:1080"
            } else {
                p.value.as_str()
            };
            if crate::doh_proxy::parse_upstream_proxy(candidate).is_ok() {
                return (true, candidate.trim().to_string());
            }
        }
    }
    (false, String::new())
}

fn find_in_path(names: &[&str]) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for n in names {
            let cand = dir.join(n);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn find_warp_cli() -> Option<PathBuf> {
    if let Some(p) = find_in_path(&["warp-cli.exe", "warp-cli"]) {
        return Some(p);
    }
    let pf = PathBuf::from(r"C:\Program Files\Cloudflare\Cloudflare WARP\warp-cli.exe");
    if pf.is_file() {
        return Some(pf);
    }
    None
}

fn find_tor_bin() -> Option<PathBuf> {
    if let Some(p) = find_in_path(&["tor.exe", "tor"]) {
        return Some(p);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for rel in ["tools\\tor\\tor.exe", "tor\\tor.exe", "tools/tor/tor", "tor/tor"] {
                let cand = dir.join(rel);
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    None
}

fn port_listening(port: u16) -> bool {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(200)).is_ok()
}

fn wait_local_port(port: u16, timeout_ms: u64) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);
    while std::time::Instant::now() < deadline {
        if port_listening(port) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    false
}

/// Parses an RFC 8484 DNS wire-format response for RCODE=0 and extracts the first IPv4 A record if present.
fn parse_dns_a_response(bytes: &[u8]) -> Result<Option<String>, String> {
    if bytes.len() < 12 {
        return Err("Truncated DNS response".into());
    }
    let flags = u16::from_be_bytes([bytes[2], bytes[3]]);
    let rcode = flags & 0x0F;
    if rcode != 0 {
        return Err(format!("DNS error RCODE {rcode}"));
    }
    let qdcount = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
    let ancount = u16::from_be_bytes([bytes[6], bytes[7]]) as usize;
    let mut off = 12usize;
    let skip_name = |buf: &[u8], mut p: usize| -> Option<usize> {
        let mut jumps = 0usize;
        while p < buf.len() {
            let len = buf[p];
            if len & 0xC0 == 0xC0 {
                return if p + 1 < buf.len() { Some(p + 2) } else { None };
            }
            if len == 0 {
                return Some(p + 1);
            }
            p = p.checked_add(1 + len as usize)?;
            jumps += 1;
            if jumps > 64 {
                return None;
            }
        }
        None
    };
    for _ in 0..qdcount {
        off = skip_name(bytes, off).ok_or_else(|| "Malformed DNS question".to_string())?;
        off = off.checked_add(4).ok_or_else(|| "Truncated DNS question".to_string())?;
        if off > bytes.len() {
            return Err("Truncated DNS question".into());
        }
    }
    for _ in 0..ancount {
        off = skip_name(bytes, off).ok_or_else(|| "Malformed DNS answer".to_string())?;
        if off + 10 > bytes.len() {
            break;
        }
        let rtype = u16::from_be_bytes([bytes[off], bytes[off + 1]]);
        let rdlen = u16::from_be_bytes([bytes[off + 8], bytes[off + 9]]) as usize;
        off += 10;
        if off + rdlen > bytes.len() {
            break;
        }
        if rtype == 1 && rdlen == 4 {
            let ip = format!("{}.{}.{}.{}", bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]);
            return Ok(Some(ip));
        }
        off += rdlen;
    }
    if ancount == 0 {
        return Err("No DNS answers returned".into());
    }
    Ok(None)
}

/// Probes a DoH endpoint with a live RFC 8484 DNS query (`example.com` A record) and measures latency.
fn test_doh_endpoint(template: &str) -> serde_json::Value {
    let valid = match validate_doh_template(template) {
        Ok(u) => u,
        Err(e) => return serde_json::json!({ "ok": false, "error": e }),
    };
    let base = valid.replace("{?dns}", "");
    let sep = if base.contains('?') { '&' } else { '?' };
    // RFC 8484 DNS wire query for `example.com` IN A (id=0x1234, RD=1)
    let query_url = format!("{base}{sep}dns=EjQBAAABAAAAAAAAB2V4YW1wbGUDY29tAAABAAE");
    let bin = if cfg!(target_os = "windows") { "curl.exe" } else { "curl" };
    let started = std::time::Instant::now();
    let out = std::process::Command::new(bin)
        .args(["-fsS", "--max-time", "5", "-H", "Accept: application/dns-message", &query_url])
        .output();
    let ms = started.elapsed().as_millis() as u64;
    match out {
        Ok(o) if o.status.success() => match parse_dns_a_response(&o.stdout) {
            Ok(ip) => serde_json::json!({ "ok": true, "url": valid, "ms": ms, "ip": ip }),
            Err(e) => serde_json::json!({ "ok": false, "url": valid, "ms": ms, "error": e }),
        },
        Ok(o) => {
            let msg = String::from_utf8_lossy(&o.stderr).trim().to_string();
            if msg.contains("505") {
                return serde_json::json!({
                    "ok": true,
                    "url": valid,
                    "ms": ms,
                    "note": "HTTP/2 required (supported by browser)"
                });
            }
            serde_json::json!({
                "ok": false,
                "url": valid,
                "ms": ms,
                "error": if msg.is_empty() { "DoH server request failed".to_string() } else { msg }
            })
        }
        Err(e) => serde_json::json!({ "ok": false, "url": valid, "ms": ms, "error": e.to_string() }),
    }
}

pub fn resolve_shot_dir(raw: &str) -> PathBuf {
    let t = raw.trim();
    if !t.is_empty() {
        if let Some(rest) = t.strip_prefix("~/") {
            if let Ok(h) = std::env::var("HOME") {
                return PathBuf::from(h).join(rest);
            }
        }
        return PathBuf::from(t);
    }
    if let Ok(h) = std::env::var("HOME") {
        return PathBuf::from(h).join("Pictures").join("Oniya");
    }
    PathBuf::from("screenshots")
}

#[derive(Debug)]
pub enum BrowserCmd {
    Navigate(String),
    Action(String),
    MenuAt,
    NewTab(String),
    SwitchTab(String),
    CloseTab(String),
    Dpi(f64),
    ModalMove { dx: f64, dy: f64 },
    WindowMove { dx: f64, dy: f64 },
    DockMove { dx: f64, dy: f64 },
    PrefsUpdated(UiPrefs),
    PluginsUpdated,
    BookmarksUpdated,
    SetTabLoading { bid: i32, loading: bool },
    BookmarkMenu { id: String, url: String, title: String, x: i32, y: i32 },
    PluginRun { id: String },
    DeleteCookie { domain: String, name: String },
    ClearDomainCookies { domain: String },
    ScreenshotCapture { mode: String, x: f64, y: f64, w: f64, h: f64 },
}

pub struct AppState {
    pub api_token: String,
    pub port: Mutex<u16>,
    pub requests: Mutex<Vec<OutgoingRequest>>,
    pub blocklist: Mutex<Vec<BlockEntry>>,
    pub tabs: Mutex<Vec<TabInfo>>,
    pub prefs: Mutex<UiPrefs>,
    pub plugins: Mutex<Vec<PluginInfo>>,
    pub bookmarks: Mutex<Vec<BookmarkEntry>>,
    pub history: Mutex<Vec<HistoryEntry>>,
    pub cookies: Mutex<Vec<CookieEntry>>,
    pub last_screenshot: Mutex<Option<String>>,
    pub last_screenshot_bytes: Mutex<Option<Vec<u8>>>,
    pub last_screenshot_crop: Mutex<Option<[f64; 4]>>,
    pub last_screenshot_error: Mutex<Option<String>>,
    pub cert: Mutex<CertInfo>,
    pub cmd_prefill: Mutex<Option<String>>,
    pub bm_menu_target: Mutex<Option<BookmarkEntry>>,
    pub active_persistent: std::sync::atomic::AtomicBool,
    pub doh_connected: std::sync::atomic::AtomicBool,
    pub vpn_connected: std::sync::atomic::AtomicBool,
    pub managed_warp: std::sync::atomic::AtomicBool,
    pub managed_tor: Mutex<Option<std::process::Child>>,
    pub doh_proxy: std::sync::OnceLock<crate::doh_proxy::DohProxy>,
    clients: Mutex<Vec<(mpsc::Sender<String>, bool)>>,
    cmd_tx: mpsc::Sender<BrowserCmd>,
}

pub static RESTART_REQUESTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn generate_token() -> String {
    let mut a = now_nanos() as u64 ^ (std::process::id() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut b = (&a as *const u64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ now_millis() as u64;
    let mix = |x: u64| -> u64 {
        let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    a = mix(a);
    b = mix(b ^ a);
    format!("{a:016x}{b:016x}")
}

fn const_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.as_bytes().iter().zip(b.as_bytes().iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

impl AppState {
    pub fn new(prefs: UiPrefs, cmd_tx: mpsc::Sender<BrowserCmd>) -> Arc<Self> {
        Arc::new(Self {
            api_token: generate_token(),
            port: Mutex::new(0),
            requests: Mutex::new(Vec::new()),
            blocklist: Mutex::new(Vec::new()),
            tabs: Mutex::new(Vec::new()),
            prefs: Mutex::new(prefs),
            plugins: Mutex::new(load_plugins()),
            bookmarks: Mutex::new(load_bookmarks()),
            history: Mutex::new(Vec::new()),
            cookies: Mutex::new(Vec::new()),
            last_screenshot: Mutex::new(None),
            last_screenshot_bytes: Mutex::new(None),
            last_screenshot_crop: Mutex::new(None),
            last_screenshot_error: Mutex::new(None),
            cert: Mutex::new(CertInfo::default()),
            cmd_prefill: Mutex::new(None),
            bm_menu_target: Mutex::new(None),
            active_persistent: std::sync::atomic::AtomicBool::new(false),
            doh_connected: std::sync::atomic::AtomicBool::new(false),
            vpn_connected: std::sync::atomic::AtomicBool::new(false),
            managed_warp: std::sync::atomic::AtomicBool::new(false),
            managed_tor: Mutex::new(None),
            doh_proxy: std::sync::OnceLock::new(),
            clients: Mutex::new(Vec::new()),
            cmd_tx,
        })
    }

    pub fn ensure_doh_proxy(&self, url: &str) -> Option<u16> {
        if let Some(p) = self.doh_proxy.get() {
            p.set_url(url.to_string());
            return Some(p.port);
        }
        if let Ok(p) = crate::doh_proxy::DohProxy::start(url.to_string()) {
            let port = p.port;
            let _ = self.doh_proxy.set(p);
            return self.doh_proxy.get().map(|x| x.port).or(Some(port));
        }
        None
    }

    pub fn stop_managed_vpn(&self) {
        if let Ok(mut g) = self.managed_tor.lock() {
            if let Some(mut ch) = g.take() {
                let _ = ch.kill();
                let _ = ch.wait();
            }
        }
        if self.managed_warp.swap(false, std::sync::atomic::Ordering::Relaxed) {
            if let Some(w) = find_warp_cli() {
                let _ = std::process::Command::new(w).arg("disconnect").output();
            }
        }
    }

    pub fn send_cmd(&self, cmd: BrowserCmd) {
        let _ = self.cmd_tx.send(cmd);
    }

    fn broadcast(&self, event: &str, data: &str) {
        let msg = format!("event: {event}\ndata: {data}\n\n");
        let is_req = event == "request";
        let mut clients = lock_or_recover(&self.clients);
        clients.retain(|(tx, wants_req)| {
            if is_req && !*wants_req {
                true
            } else {
                tx.send(msg.clone()).is_ok()
            }
        });
    }

    pub fn set_tabs(&self, tabs: Vec<TabInfo>) {
        let json = to_json_string(&tabs, "[]");
        *lock_or_recover(&self.tabs) = tabs;
        self.broadcast("tabs", &json);
    }

    pub fn notify_screenshot(&self) {
        self.broadcast("screenshot", r#"{"ready":true}"#);
    }

    pub fn is_blocked(&self, raw_url: &str) -> bool {
        let host = extract_host(raw_url).to_ascii_lowercase();
        if host.is_empty() {
            return false;
        }
        let bl = lock_or_recover(&self.blocklist);
        bl.iter().any(|b| {
            let d = b.domain.to_ascii_lowercase();
            host == d || host.ends_with(&format!(".{d}"))
        })
    }

    pub fn record_request(&self, req: OutgoingRequest) {
        let has_clients = lock_or_recover(&self.clients).iter().any(|(_, w)| *w);
        let json = if has_clients {
            serde_json::to_string(&req).unwrap_or_default()
        } else {
            String::new()
        };
        {
            let mut list = lock_or_recover(&self.requests);
            list.insert(0, req);
            if list.len() > 500 {
                list.truncate(500);
            }
        }
        if !json.is_empty() {
            self.broadcast("request", &json);
        }
    }

    pub fn update_status(&self, raw_url: &str, status: i32) {
        if status <= 0 {
            return;
        }
        let has_clients = lock_or_recover(&self.clients).iter().any(|(_, w)| *w);
        let updated = {
            let mut list = lock_or_recover(&self.requests);
            let mut found = None;
            for item in list.iter_mut() {
                if item.url == raw_url && item.status == 0 {
                    item.status = status;
                    if has_clients {
                        found = serde_json::to_string(item).ok();
                    }
                    break;
                }
            }
            found
        };
        if let Some(json) = updated {
            self.broadcast("request", &json);
        }
    }
}

pub fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn now_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

pub fn extract_host(raw_url: &str) -> String {
    let rest = raw_url
        .split_once("://")
        .map(|(_, r)| r)
        .unwrap_or(raw_url);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    if host_port.starts_with('[') {
        host_port
            .split(']')
            .next()
            .unwrap_or(host_port)
            .trim_start_matches('[')
            .to_string()
    } else {
        host_port.split(':').next().unwrap_or("").to_string()
    }
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(url_decode(v));
            }
        }
    }
    None
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn start_server(state: Arc<AppState>) -> Result<String, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    *lock_or_recover(&state.port) = port;
    let base_url = format!("http://127.0.0.1:{port}");

    thread::spawn(move || {
        for incoming in listener.incoming().flatten() {
            let st = state.clone();
            thread::spawn(move || {
                let _ = handle_conn(incoming, st);
            });
        }
    });

    Ok(base_url)
}

fn handle_conn(mut stream: TcpStream, state: Arc<AppState>) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = request_line.trim().split_whitespace().collect();
    if parts.len() < 2 {
        return Ok(());
    }
    let method = parts[0].to_string();
    let raw_target = parts[1].to_string();
    let (path, query) = raw_target
        .split_once('?')
        .map(|(p, q)| (p.to_string(), q.to_string()))
        .unwrap_or_else(|| (raw_target, String::new()));

    let mut content_len = 0usize;
    let mut host_hdr = String::new();
    let mut origin_hdr = String::new();
    let mut token_hdr = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            let val = v.trim();
            if key.eq_ignore_ascii_case("content-length") {
                content_len = val.parse().unwrap_or(0);
            } else if key.eq_ignore_ascii_case("host") {
                host_hdr = val.to_string();
            } else if key.eq_ignore_ascii_case("origin") {
                origin_hdr = val.to_string();
            } else if key.eq_ignore_ascii_case("x-oniya-token") {
                token_hdr = val.to_string();
            }
        }
    }
    let mut body = vec![0u8; content_len.min(1024 * 1024)];
    if !body.is_empty() {
        let _ = reader.read_exact(&mut body);
    }

    let expected_port = *lock_or_recover(&state.port);
    if expected_port != 0 {
        let expected_host = format!("127.0.0.1:{expected_port}");
        if host_hdr != expected_host {
            return write_json(&mut stream, 403, r#"{"error":"forbidden host"}"#);
        }
        if !origin_hdr.is_empty() && origin_hdr != format!("http://{expected_host}") {
            return write_json(&mut stream, 403, r#"{"error":"forbidden origin"}"#);
        }
    }

    if path.starts_with("/api/") {
        let q_tok = query_param(&query, "token").unwrap_or_default();
        if !const_eq(&token_hdr, &state.api_token) && !const_eq(&q_tok, &state.api_token) {
            return write_json(&mut stream, 403, r#"{"error":"unauthorized"}"#);
        }
    }

    if path == "/api/stream" {
        let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n";
        stream.write_all(header.as_bytes())?;
        stream.flush()?;
        let wants_req = query_param(&query, "tabs").is_none();
        let (tx, rx) = mpsc::channel::<String>();
        lock_or_recover(&state.clients).push((tx, wants_req));
        for msg in rx {
            if stream.write_all(msg.as_bytes()).is_err() || stream.flush().is_err() {
                break;
            }
        }
        return Ok(());
    }

    match (method.as_str(), path.as_str()) {
        ("GET", "/api/health") => {
            let webgpu = lock_or_recover(&state.prefs).webgpu;
            let body = serde_json::json!({
                "ok": true,
                "ephemeral": true,
                "webgpu": webgpu,
                "runtime": "rust-cef-arm64",
                "version": env!("CARGO_PKG_VERSION")
            })
            .to_string();
            write_json(&mut stream, 200, &body)
        }
        ("GET", "/api/update/check") => {
            let body = check_browser_update().to_string();
            write_json(&mut stream, 200, &body)
        }
        ("GET", "/api/storage") => {
            let active = state.active_persistent.load(std::sync::atomic::Ordering::Relaxed);
            let (_, desired) = cookies_policy(&lock_or_recover(&state.plugins));
            let pd = profile_dir();
            let total = dir_size(&pd);
            let ls = dir_size(&pd.join("Local Storage")) + dir_size(&pd.join("IndexedDB"));
            let cache = dir_size(&pd.join("cache")) + dir_size(&pd.join("Code Cache"));
            let other = total.saturating_sub(ls + cache);
            let body = serde_json::json!({
                "activePersistent": active,
                "desiredPersistent": desired,
                "pendingRestart": active != desired,
                "path": pd.to_string_lossy(),
                "totalBytes": total,
                "breakdown": {
                    "localStorage": ls,
                    "cache": cache,
                    "other": other,
                }
            })
            .to_string();
            write_json(&mut stream, 200, &body)
        }
        ("POST", "/api/storage/wipe") => {
            let pd = profile_dir();
            if pd.exists() {
                let _ = std::fs::remove_dir_all(&pd);
            }
            state.send_cmd(BrowserCmd::PluginRun { id: "cookies_clear".into() });
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("GET", "/api/bookmarks") => {
            let enabled = bookmarks_enabled(&lock_or_recover(&state.plugins));
            let show_bar = lock_or_recover(&state.prefs).bookmark_bar;
            let items = lock_or_recover(&state.bookmarks).clone();
            let body = serde_json::json!({
                "enabled": enabled,
                "showBar": show_bar,
                "items": items,
            })
            .to_string();
            write_json(&mut stream, 200, &body)
        }
        ("POST", "/api/bookmarks/toggle") => {
            #[derive(Deserialize)]
            struct Req {
                url: String,
                title: Option<String>,
                folder: Option<String>,
            }
            let mut bookmarked = false;
            let items = if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                let u = req.url.trim().to_string();
                let mut list = lock_or_recover(&state.bookmarks);
                if let Some(idx) = list.iter().position(|b| b.url == u) {
                    list.remove(idx);
                    bookmarked = false;
                } else if !u.is_empty() {
                    let title = req
                        .title
                        .filter(|t| !t.trim().is_empty())
                        .unwrap_or_else(|| u.clone());
                    let folder = req
                        .folder
                        .filter(|f| !f.trim().is_empty())
                        .unwrap_or_else(|| "Bar".into());
                    list.push(BookmarkEntry {
                        id: format!("bm-{}", now_nanos()),
                        title,
                        url: u,
                        folder,
                        created_at: now_millis(),
                    });
                    bookmarked = true;
                }
                save_bookmarks(&list);
                list.clone()
            } else {
                lock_or_recover(&state.bookmarks).clone()
            };
            state.send_cmd(BrowserCmd::BookmarksUpdated);
            let body = serde_json::json!({ "bookmarked": bookmarked, "items": items }).to_string();
            write_json(&mut stream, 200, &body)
        }
        ("POST", "/api/bookmarks/add") => {
            #[derive(Deserialize)]
            struct Req {
                url: String,
                title: Option<String>,
                folder: Option<String>,
            }
            let items = if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                let u = req.url.trim().to_string();
                let mut list = lock_or_recover(&state.bookmarks);
                if !u.is_empty() {
                    let title = req
                        .title
                        .filter(|t| !t.trim().is_empty())
                        .unwrap_or_else(|| u.clone());
                    let folder = req
                        .folder
                        .filter(|f| !f.trim().is_empty())
                        .unwrap_or_else(|| "Bar".into());
                    if let Some(existing) = list.iter_mut().find(|b| b.url == u) {
                        existing.title = title;
                        existing.folder = folder;
                    } else {
                        list.push(BookmarkEntry {
                            id: format!("bm-{}", now_nanos()),
                            title,
                            url: u,
                            folder,
                            created_at: now_millis(),
                        });
                    }
                    save_bookmarks(&list);
                }
                list.clone()
            } else {
                lock_or_recover(&state.bookmarks).clone()
            };
            state.send_cmd(BrowserCmd::BookmarksUpdated);
            let body = serde_json::json!({ "items": items }).to_string();
            write_json(&mut stream, 200, &body)
        }
        ("POST", "/api/bookmarks/remove") => {
            #[derive(Deserialize)]
            struct Req {
                id: Option<String>,
                url: Option<String>,
            }
            let items = if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                let mut list = lock_or_recover(&state.bookmarks);
                list.retain(|b| {
                    let match_id = req.id.as_deref().is_some_and(|id| b.id == id);
                    let match_url = req.url.as_deref().is_some_and(|u| b.url == u);
                    !match_id && !match_url
                });
                save_bookmarks(&list);
                list.clone()
            } else {
                lock_or_recover(&state.bookmarks).clone()
            };
            state.send_cmd(BrowserCmd::BookmarksUpdated);
            let body = serde_json::json!({ "items": items }).to_string();
            write_json(&mut stream, 200, &body)
        }
        ("POST", "/api/bookmarks/clear") => {
            let mut list = lock_or_recover(&state.bookmarks);
            list.clear();
            save_bookmarks(&list);
            state.send_cmd(BrowserCmd::BookmarksUpdated);
            write_json(&mut stream, 200, r#"{"items":[]}"#)
        }
        ("GET", "/api/bookmarks/menu") => {
            let t = lock_or_recover(&state.bm_menu_target).clone();
            let body = to_json_string(&t, "null");
            write_json(&mut stream, 200, &body)
        }
        ("POST", "/api/bookmarks/menu") => {
            #[derive(Deserialize)]
            struct Req {
                id: String,
                url: String,
                title: String,
                x: i32,
                y: i32,
            }
            if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                state.send_cmd(BrowserCmd::BookmarkMenu {
                    id: req.id,
                    url: req.url,
                    title: req.title,
                    x: req.x,
                    y: req.y,
                });
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("GET", "/api/requests") => {
            let tab_filter = query_param(&query, "tabId").unwrap_or_default();
            let list = lock_or_recover(&state.requests);
            let out: Vec<&OutgoingRequest> = list
                .iter()
                .filter(|r| tab_filter.is_empty() || r.tab_id == tab_filter)
                .collect();
            let body = to_json_string(&out, "[]");
            write_json(&mut stream, 200, &body)
        }
        ("POST", "/api/requests/clear") => {
            lock_or_recover(&state.requests).clear();
            write_json(&mut stream, 200, r#"{"cleared":true}"#)
        }
        ("GET", "/api/blocklist") => {
            let bl = lock_or_recover(&state.blocklist);
            let body = to_json_string(&*bl, "[]");
            write_json(&mut stream, 200, &body)
        }
        ("POST", "/api/blocklist") => {
            #[derive(Deserialize)]
            struct Req {
                domain: String,
            }
            let req: Req = serde_json::from_slice(&body).unwrap_or(Req {
                domain: String::new(),
            });
            let dom = req.domain.trim().to_ascii_lowercase();
            if dom.is_empty() {
                return write_json(&mut stream, 400, r#"{"error":"domain required"}"#);
            }
            let entry = BlockEntry {
                id: format!("{}", now_nanos()),
                domain: dom,
            };
            lock_or_recover(&state.blocklist).push(entry.clone());
            let json = to_json_string(&entry, "{}");
            write_json(&mut stream, 201, &json)
        }
        ("DELETE", p) if p.starts_with("/api/blocklist/") => {
            let id = &p["/api/blocklist/".len()..];
            lock_or_recover(&state.blocklist).retain(|b| b.id != id);
            let json = serde_json::json!({ "deleted": id }).to_string();
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/navigate") => {
            #[derive(Deserialize)]
            struct Req {
                url: String,
            }
            if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                if !req.url.is_empty() {
                    state.send_cmd(BrowserCmd::Navigate(req.url.clone()));
                }
                let json = serde_json::json!({ "navigated": req.url }).to_string();
                return write_json(&mut stream, 200, &json);
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/action") | ("GET", "/api/action") => {
            if let Some(cmd) = query_param(&query, "cmd") {
                if !cmd.is_empty() {
                    state.send_cmd(BrowserCmd::Action(cmd));
                }
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/menu/toggle") => {
            state.send_cmd(BrowserCmd::MenuAt);
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("GET", "/api/prefs") => {
            let p = lock_or_recover(&state.prefs).clone();
            let json = to_json_string(&p, "{}");
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/prefs") => {
            let p = {
                let mut cur = lock_or_recover(&state.prefs);
                if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&body) {
                    if let Ok(mut cur_val) = serde_json::to_value(&*cur) {
                        if let (Some(dst), Some(src)) = (cur_val.as_object_mut(), val.as_object()) {
                            for (k, v) in src {
                                dst.insert(k.clone(), v.clone());
                            }
                        }
                        if let Ok(merged) = serde_json::from_value::<UiPrefs>(cur_val) {
                            *cur = merged;
                        }
                    }
                }
                cur.clone()
            };
            save_prefs(&p);
            state.send_cmd(BrowserCmd::PrefsUpdated(p.clone()));
            let json = to_json_string(&p, "{}");
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/prefs/reset") => {
            let p = {
                let mut cur = lock_or_recover(&state.prefs);
                *cur = UiPrefs::default();
                cur.clone()
            };
            save_prefs(&p);
            state.send_cmd(BrowserCmd::PrefsUpdated(p.clone()));
            let json = to_json_string(&p, "{}");
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/modal/move") => {
            let dx = query_param(&query, "dx")
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0);
            let dy = query_param(&query, "dy")
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0);
            if dx != 0.0 || dy != 0.0 {
                state.send_cmd(BrowserCmd::ModalMove { dx, dy });
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/window/move") => {
            let dx = query_param(&query, "dx")
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0);
            let dy = query_param(&query, "dy")
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0);
            if dx != 0.0 || dy != 0.0 {
                state.send_cmd(BrowserCmd::WindowMove { dx, dy });
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/dpi") => {
            if let Some(s) = query_param(&query, "scale").and_then(|v| v.parse::<f64>().ok()) {
                if (1.0..=4.0).contains(&s) {
                    state.send_cmd(BrowserCmd::Dpi(s));
                }
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("GET", "/api/tabs") => {
            let tabs = lock_or_recover(&state.tabs);
            let json = to_json_string(&*tabs, "[]");
            write_json(&mut stream, 200, &json)
        }
        ("GET", "/api/cert") => {
            let cert = lock_or_recover(&state.cert);
            let json = to_json_string(&*cert, "{}");
            write_json(&mut stream, 200, &json)
        }
        ("GET", "/api/cmd-prefill") => {
            let url = lock_or_recover(&state.cmd_prefill).take();
            let json = to_json_string(&serde_json::json!({ "url": url }), r#"{"url":null}"#);
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/tabs/new") => {
            #[derive(Deserialize, Default)]
            struct Req {
                url: Option<String>,
            }
            let req: Req = serde_json::from_slice(&body).unwrap_or_default();
            let fallback = lock_or_recover(&state.prefs).new_tab_url.clone();
            let target = req.url.filter(|u| !u.is_empty()).unwrap_or(fallback);
            state.send_cmd(BrowserCmd::NewTab(target));
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/tabs/switch") => {
            #[derive(Deserialize)]
            struct Req {
                id: String,
            }
            if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                if !req.id.is_empty() {
                    state.send_cmd(BrowserCmd::SwitchTab(req.id));
                }
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/tabs/close") => {
            #[derive(Deserialize)]
            struct Req {
                id: String,
            }
            if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                if !req.id.is_empty() {
                    state.send_cmd(BrowserCmd::CloseTab(req.id));
                }
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/dock/move") => {
            let dx = query_param(&query, "dx")
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0);
            let dy = query_param(&query, "dy")
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0);
            state.send_cmd(BrowserCmd::DockMove { dx, dy });
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("GET", "/api/plugins") => {
            if query_param(&query, "refresh").as_deref() == Some("1") {
                let mut list = lock_or_recover(&state.plugins);
                sync_plugins_from_registry(&mut list);
            }
            let list = lock_or_recover(&state.plugins);
            let json = to_json_string(&*list, "[]");
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/plugins/refresh") => {
            let mut list = lock_or_recover(&state.plugins);
            let synced = sync_plugins_from_registry(&mut list);
            let json = serde_json::json!({ "synced": synced, "apps": *list }).to_string();
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/plugins/toggle") => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Req {
                id: String,
                installed: Option<bool>,
                enabled: Option<bool>,
                value: Option<String>,
            }
            if let Ok(mut req) = serde_json::from_slice::<Req>(&body) {
                if req.id == "dns_doh" {
                    if let Some(ref raw) = req.value {
                        match validate_doh_template(raw) {
                            Ok(norm) => req.value = Some(norm),
                            Err(msg) => {
                                let err_json = serde_json::json!({ "error": msg }).to_string();
                                return write_json(&mut stream, 400, &err_json);
                            }
                        }
                    }
                } else if req.id == "vpn_proxy" {
                    if let Some(ref raw) = req.value {
                        if let Err(msg) = crate::doh_proxy::parse_upstream_proxy(raw) {
                            let err_json = serde_json::json!({ "error": msg }).to_string();
                            return write_json(&mut stream, 400, &err_json);
                        }
                        req.value = Some(raw.trim().to_string());
                    }
                }
                if req.installed == Some(true) {
                    let _ = install_app_bundle(&req.id);
                } else if req.installed == Some(false) {
                    uninstall_app_bundle(&req.id);
                }
                let mut list = lock_or_recover(&state.plugins);
                if let Some(p) = list.iter_mut().find(|x| x.id == req.id) {
                    if let Some(i) = req.installed {
                        p.installed = i;
                        if !i {
                            p.enabled = false;
                        }
                    }
                    if let Some(e) = req.enabled {
                        p.enabled = e;
                        if e {
                            p.installed = true;
                        }
                    }
                    if let Some(v) = req.value {
                        let changed = p.value != v;
                        p.value = v.clone();
                        if req.id == "dns_doh" && changed {
                            if let Some(dp) = state.doh_proxy.get() {
                                let was_conn = state.doh_connected.load(std::sync::atomic::Ordering::Relaxed);
                                if was_conn {
                                    dp.set_enabled(false);
                                    dp.reset_stats();
                                    dp.set_url(v);
                                    dp.set_enabled(true);
                                } else {
                                    dp.set_url(v);
                                }
                            }
                        }
                    }
                    if req.id == "dns_doh" && (!p.installed || !p.enabled) {
                        state.doh_connected.store(false, std::sync::atomic::Ordering::Relaxed);
                    }
                    if req.id == "vpn_proxy" && (!p.installed || !p.enabled) {
                        state.vpn_connected.store(false, std::sync::atomic::Ordering::Relaxed);
                        state.stop_managed_vpn();
                    }
                    save_plugins(&list);
                    let (allow_cookies, _) = cookies_policy(&list);
                    if !allow_cookies {
                        state.send_cmd(BrowserCmd::PluginRun { id: "cookies_clear".into() });
                    }
                    state.send_cmd(BrowserCmd::PluginsUpdated);
                }
            }
            let list = lock_or_recover(&state.plugins);
            let json = to_json_string(&*list, "[]");
            write_json(&mut stream, 200, &json)
        }
        ("GET", "/api/dns/status") => {
            let list = lock_or_recover(&state.plugins);
            let p = list.iter().find(|x| x.id == "dns_doh");
            let installed = p.map(|x| x.installed).unwrap_or(false);
            let enabled = p.map(|x| x.installed && x.enabled).unwrap_or(false);
            let url = p
                .map(|x| x.value.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "https://cloudflare-dns.com/dns-query".into());
            let connected = enabled && state.doh_connected.load(std::sync::atomic::Ordering::Relaxed);
            let (queries, cache_hits) = state
                .doh_proxy
                .get()
                .map(|dp| (
                    dp.queries.load(std::sync::atomic::Ordering::Relaxed),
                    dp.cache_hits.load(std::sync::atomic::Ordering::Relaxed),
                ))
                .unwrap_or((0, 0));
            let json = serde_json::json!({
                "installed": installed,
                "enabled": enabled,
                "connected": connected,
                "url": url,
                "queries": queries,
                "cacheHits": cache_hits,
            })
            .to_string();
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/dns/connect") => {
            #[derive(Deserialize)]
            struct Req {
                connected: bool,
                url: Option<String>,
            }
            if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                let mut list = lock_or_recover(&state.plugins);
                if let Some(ref raw) = req.url {
                    match validate_doh_template(raw) {
                        Ok(norm) => {
                            if let Some(p) = list.iter_mut().find(|x| x.id == "dns_doh") {
                                p.value = norm.clone();
                                save_plugins(&list);
                            }
                            if let Some(dp) = state.doh_proxy.get() {
                                dp.set_url(norm);
                            }
                        }
                        Err(msg) => {
                            let err_json = serde_json::json!({ "error": msg }).to_string();
                            return write_json(&mut stream, 400, &err_json);
                        }
                    }
                }
                let can_connect = list.iter().any(|x| x.id == "dns_doh" && x.installed && x.enabled);
                let final_conn = req.connected && can_connect;
                state.doh_connected.store(final_conn, std::sync::atomic::Ordering::Relaxed);
                drop(list);
                state.send_cmd(BrowserCmd::PluginsUpdated);
            }
            let connected = state.doh_connected.load(std::sync::atomic::Ordering::Relaxed);
            write_json(&mut stream, 200, &serde_json::json!({ "ok": true, "connected": connected }).to_string())
        }
        ("POST", "/api/dns/test") => {
            #[derive(Deserialize)]
            struct Req {
                url: Option<String>,
            }
            let raw_url = serde_json::from_slice::<Req>(&body)
                .ok()
                .and_then(|r| r.url)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| {
                    let list = lock_or_recover(&state.plugins);
                    list.iter()
                        .find(|p| p.id == "dns_doh")
                        .map(|p| p.value.clone())
                        .unwrap_or_else(|| "https://cloudflare-dns.com/dns-query".into())
                });
            let res = test_doh_endpoint(&raw_url);
            write_json(&mut stream, 200, &res.to_string())
        }
        ("GET", "/api/vpn/status") => {
            let list = lock_or_recover(&state.plugins);
            let p = list.iter().find(|x| x.id == "vpn_proxy");
            let installed = p.map(|x| x.installed).unwrap_or(false);
            let enabled = p.map(|x| x.installed && x.enabled).unwrap_or(false);
            let url = p
                .map(|x| x.value.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "socks5://127.0.0.1:1080".into());
            let connected = enabled && state.vpn_connected.load(std::sync::atomic::Ordering::Relaxed);
            let connections = state
                .doh_proxy
                .get()
                .map(|dp| dp.vpn_connections.load(std::sync::atomic::Ordering::Relaxed))
                .unwrap_or(0);
            let json = serde_json::json!({
                "installed": installed,
                "enabled": enabled,
                "connected": connected,
                "url": url,
                "connections": connections,
            })
            .to_string();
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/vpn/connect") => {
            #[derive(Deserialize)]
            struct Req {
                connected: bool,
                url: Option<String>,
            }
            if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                let mut list = lock_or_recover(&state.plugins);
                if let Some(ref raw) = req.url {
                    if let Err(msg) = crate::doh_proxy::parse_upstream_proxy(raw) {
                        let err_json = serde_json::json!({ "error": msg }).to_string();
                        return write_json(&mut stream, 400, &err_json);
                    }
                    let norm = raw.trim().to_string();
                    if let Some(p) = list.iter_mut().find(|x| x.id == "vpn_proxy") {
                        p.value = norm;
                        save_plugins(&list);
                    }
                }
                let can_connect = list.iter().any(|x| x.id == "vpn_proxy" && x.installed && x.enabled);
                let final_conn = req.connected && can_connect;
                if !final_conn {
                    state.stop_managed_vpn();
                    if let Some(dp) = state.doh_proxy.get() {
                        dp.reset_vpn_stats();
                    }
                }
                state.vpn_connected.store(final_conn, std::sync::atomic::Ordering::Relaxed);
                drop(list);
                state.send_cmd(BrowserCmd::PluginsUpdated);
            }
            let connected = state.vpn_connected.load(std::sync::atomic::Ordering::Relaxed);
            write_json(&mut stream, 200, &serde_json::json!({ "ok": true, "connected": connected }).to_string())
        }
        ("POST", "/api/vpn/test") => {
            #[derive(Deserialize)]
            struct Req {
                url: Option<String>,
            }
            let raw_url = serde_json::from_slice::<Req>(&body)
                .ok()
                .and_then(|r| r.url)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| {
                    let list = lock_or_recover(&state.plugins);
                    list.iter()
                        .find(|p| p.id == "vpn_proxy")
                        .map(|p| p.value.clone())
                        .unwrap_or_else(|| "socks5://127.0.0.1:1080".into())
                });
            let res = crate::doh_proxy::test_upstream_proxy(&raw_url);
            write_json(&mut stream, 200, &res.to_string())
        }
        ("GET", "/api/vpn/backends") => {
            let warp_inst = find_warp_cli().is_some();
            let tor_inst = find_tor_bin().is_some();
            let warp_up = port_listening(40000);
            let tor_up = port_listening(9050);
            let json = serde_json::json!({
                "warp": { "installed": warp_inst, "running": warp_up, "installCmd": "winget install Cloudflare.Warp" },
                "tor": { "installed": tor_inst, "running": tor_up, "installCmd": "winget install TorProject.TorBrowser" },
            })
            .to_string();
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/vpn/start") => {
            #[derive(Deserialize)]
            struct Req {
                backend: String,
            }
            let Ok(req) = serde_json::from_slice::<Req>(&body) else {
                return write_json(&mut stream, 400, r#"{"error":"Invalid request"}"#);
            };
            let target_url: String;
            match req.backend.as_str() {
                "warp" => {
                    let Some(cli) = find_warp_cli() else {
                        return write_json(
                            &mut stream,
                            400,
                            r#"{"ok":false,"missing":"warp","error":"Cloudflare WARP is not installed.","installCmd":"winget install Cloudflare.Warp"}"#,
                        );
                    };
                    let _ = std::process::Command::new(&cli).args(["mode", "proxy"]).output();
                    let _ = std::process::Command::new(&cli).args(["proxy", "port", "40000"]).output();
                    let _ = std::process::Command::new(&cli).arg("connect").output();
                    if !wait_local_port(40000, 6000) {
                        return write_json(
                            &mut stream,
                            502,
                            r#"{"ok":false,"error":"WARP proxy did not start listening on 127.0.0.1:40000."}"#,
                        );
                    }
                    state.managed_warp.store(true, std::sync::atomic::Ordering::Relaxed);
                    target_url = "socks5://127.0.0.1:40000".into();
                }
                "tor" => {
                    let Some(tor_bin) = find_tor_bin() else {
                        return write_json(
                            &mut stream,
                            400,
                            r#"{"ok":false,"missing":"tor","error":"Tor is not installed.","installCmd":"winget install TorProject.TorBrowser"}"#,
                        );
                    };
                    if !port_listening(9050) {
                        let data_dir = std::env::temp_dir().join("oniya-tor-data");
                        let _ = std::fs::create_dir_all(&data_dir);
                        match std::process::Command::new(&tor_bin)
                            .args(["--SocksPort", "9050", "--DataDirectory"])
                            .arg(&data_dir)
                            .spawn()
                        {
                            Ok(ch) => {
                                if let Ok(mut g) = state.managed_tor.lock() {
                                    *g = Some(ch);
                                }
                            }
                            Err(e) => {
                                return write_json(
                                    &mut stream,
                                    500,
                                    &serde_json::json!({ "ok": false, "error": format!("Failed to start Tor: {e}") }).to_string(),
                                );
                            }
                        }
                        if !wait_local_port(9050, 10000) {
                            state.stop_managed_vpn();
                            return write_json(
                                &mut stream,
                                502,
                                r#"{"ok":false,"error":"Tor SOCKS5 did not become ready on 127.0.0.1:9050."}"#,
                            );
                        }
                    }
                    target_url = "socks5://127.0.0.1:9050".into();
                }
                _ => return write_json(&mut stream, 400, r#"{"ok":false,"error":"Unknown backend"}"#),
            }
            {
                let mut list = lock_or_recover(&state.plugins);
                if let Some(p) = list.iter_mut().find(|x| x.id == "vpn_proxy") {
                    p.installed = true;
                    p.enabled = true;
                    p.value = target_url.clone();
                    save_plugins(&list);
                }
            }
            state.vpn_connected.store(true, std::sync::atomic::Ordering::Relaxed);
            state.send_cmd(BrowserCmd::PluginsUpdated);
            write_json(
                &mut stream,
                200,
                &serde_json::json!({ "ok": true, "connected": true, "url": target_url }).to_string(),
            )
        }
        ("POST", "/api/plugins/run") => {
            #[derive(Deserialize)]
            struct Req {
                id: String,
            }
            if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                state.send_cmd(BrowserCmd::PluginRun { id: req.id });
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("GET", "/api/history") => {
            let hist = lock_or_recover(&state.history);
            let json = to_json_string(&*hist, "[]");
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/history/clear") => {
            lock_or_recover(&state.history).clear();
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("GET", "/api/cookies") => {
            state.send_cmd(BrowserCmd::PluginRun { id: "cookies_refresh".into() });
            let list = lock_or_recover(&state.cookies);
            let json = to_json_string(&*list, "[]");
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/cookies/clear") => {
            state.send_cmd(BrowserCmd::PluginRun { id: "cookies_clear".into() });
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/cookies/delete") => {
            #[derive(Deserialize)]
            struct Req {
                domain: String,
                name: String,
            }
            if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                state.send_cmd(BrowserCmd::DeleteCookie {
                    domain: req.domain,
                    name: req.name,
                });
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/cookies/clear-domain") => {
            #[derive(Deserialize)]
            struct Req {
                domain: String,
            }
            if let Ok(req) = serde_json::from_slice::<Req>(&body) {
                state.send_cmd(BrowserCmd::ClearDomainCookies { domain: req.domain });
            }
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/screenshot/capture") => {
            #[derive(Deserialize, Default)]
            struct Req {
                mode: Option<String>,
                x: Option<f64>,
                y: Option<f64>,
                w: Option<f64>,
                h: Option<f64>,
            }
            let req: Req = serde_json::from_slice(&body).unwrap_or_default();
            state.send_cmd(BrowserCmd::ScreenshotCapture {
                mode: req.mode.unwrap_or_else(|| "viewport".into()),
                x: req.x.unwrap_or(0.0),
                y: req.y.unwrap_or(0.0),
                w: req.w.unwrap_or(0.0),
                h: req.h.unwrap_or(0.0),
            });
            write_json(&mut stream, 200, r#"{"ok":true}"#)
        }
        ("POST", "/api/screenshot/save") => {
            #[derive(Deserialize, Default)]
            #[serde(rename_all = "camelCase")]
            struct Req {
                save_dir: Option<String>,
            }
            let req: Req = serde_json::from_slice(&body).unwrap_or_default();
            let bytes = lock_or_recover(&state.last_screenshot_bytes).clone();
            let Some(png) = bytes else {
                return write_json(&mut stream, 404, r#"{"error":"no capture"}"#);
            };
            let dir = resolve_shot_dir(req.save_dir.as_deref().unwrap_or(""));
            let _ = std::fs::create_dir_all(&dir);
            let ts = now_nanos() / 1_000_000;
            let fp = dir.join(format!("oniya-screenshot-{ts}.png"));
            if std::fs::write(&fp, &png).is_ok() {
                let s = fp.to_string_lossy().to_string();
                *lock_or_recover(&state.last_screenshot) = Some(s.clone());
                let json = serde_json::json!({ "path": s }).to_string();
                return write_json(&mut stream, 200, &json);
            }
            write_json(&mut stream, 500, r#"{"error":"write failed"}"#)
        }
        ("GET", "/api/screenshot/preview.png") => {
            let bytes = lock_or_recover(&state.last_screenshot_bytes).clone();
            if let Some(png) = bytes {
                return write_bytes(&mut stream, "200 OK", "image/png", &png);
            }
            write_bytes(&mut stream, "404 Not Found", "text/plain", b"no preview")
        }
        ("POST", "/api/screenshot/cropped") => {
            if body.is_empty() {
                return write_json(&mut stream, 400, r#"{"error":"empty"}"#);
            }
            *lock_or_recover(&state.last_screenshot_bytes) = Some(body.clone());
            *lock_or_recover(&state.last_screenshot_crop) = None;
            let (auto_save, save_dir) = {
                let list = lock_or_recover(&state.plugins);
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
            let mut saved_path: Option<String> = None;
            if auto_save {
                let dir = resolve_shot_dir(&save_dir);
                let _ = std::fs::create_dir_all(&dir);
                let ts = now_nanos() / 1_000_000;
                let fp = dir.join(format!("oniya-screenshot-{ts}.png"));
                if std::fs::write(&fp, &body).is_ok() {
                    let s = fp.to_string_lossy().to_string();
                    *lock_or_recover(&state.last_screenshot) = Some(s.clone());
                    saved_path = Some(s);
                }
            }
            let json = serde_json::json!({ "path": saved_path, "hasPreview": true }).to_string();
            write_json(&mut stream, 200, &json)
        }
        ("GET", "/api/screenshot/last") => {
            let path = lock_or_recover(&state.last_screenshot).clone();
            let has_bytes = lock_or_recover(&state.last_screenshot_bytes).is_some();
            let crop = *lock_or_recover(&state.last_screenshot_crop);
            let error = lock_or_recover(&state.last_screenshot_error).clone();
            let json = to_json_string(
                &serde_json::json!({
                    "path": path,
                    "hasPreview": has_bytes,
                    "crop": crop,
                    "error": error
                }),
                r#"{"path":null,"hasPreview":false,"crop":null,"error":null}"#,
            );
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/screenshot/open") => {
            let mode = query_param(&query, "mode").unwrap_or_else(|| "file".into());
            let saved = lock_or_recover(&state.last_screenshot).clone();
            let ok = if mode == "folder" {
                let target = saved
                    .as_deref()
                    .map(PathBuf::from)
                    .filter(|p| p.exists());
                let folder = target
                    .as_ref()
                    .and_then(|p| p.parent())
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| resolve_shot_dir(""));
                open_in_shell(target.as_deref(), &folder, true)
            } else if let Some(ref p) = saved {
                let fp = PathBuf::from(p);
                fp.exists() && open_in_shell(Some(&fp), fp.parent().unwrap_or(&fp), false)
            } else {
                false
            };
            let json = serde_json::json!({ "ok": ok }).to_string();
            write_json(&mut stream, if ok { 200 } else { 404 }, &json)
        }
        ("POST", "/api/screenshot/copy") => {
            let bytes = lock_or_recover(&state.last_screenshot_bytes).clone().or_else(|| {
                lock_or_recover(&state.last_screenshot)
                    .as_ref()
                    .and_then(|p| std::fs::read(p).ok())
            });
            let Some(png) = bytes else {
                return write_json(&mut stream, 404, r#"{"error":"no capture"}"#);
            };
            let ok = copy_png_to_clipboard(&png);
            let json = serde_json::json!({ "ok": ok }).to_string();
            write_json(&mut stream, if ok { 200 } else { 500 }, &json)
        }
        _ => {
            let asset_path = path.trim_start_matches('/');
            let asset_path = if asset_path.is_empty() {
                "index.html"
            } else {
                asset_path
            };
            let embedded_path = asset_path
                .find("assets/")
                .map(|idx| &asset_path[idx..])
                .unwrap_or(asset_path);
            let app_bytes = read_installed_app_asset(&state, asset_path);
            let is_installed_app = app_bytes.is_some();
            let raw_bytes: Option<Vec<u8>> = app_bytes
                .or_else(|| UiAssets::get(embedded_path).map(|c| c.data.into_owned()));
            if let Some(mut bytes) = raw_bytes {
                let mime = mime_guess::from_path(asset_path).first_or_octet_stream();
                if asset_path.ends_with(".html") {
                    if let Ok(html) = std::str::from_utf8(&bytes) {
                        let tok_json = to_json_string(&state.api_token, "\"\"");
                        let shim = format!(
                            "<script>(function(){{var T={tok_json};window.__ONIYA_TOKEN=T;var f=window.fetch;window.fetch=function(u,o){{var s=typeof u===\"string\"?u:(u&&u.url)||\"\";if(s.indexOf(\"/api/\")===0||s.indexOf(location.origin+\"/api/\")===0){{o=o?Object.assign({{}},o):{{}};var h=new Headers(o.headers||{{}});h.set(\"X-Oniya-Token\",T);o.headers=h;}}return f.call(this,u,o);}};var E=window.EventSource;if(E){{window.EventSource=function(u,c){{if(typeof u===\"string\"&&u.indexOf(\"/api/\")===0&&u.indexOf(\"token=\")===-1){{u+=(u.indexOf(\"?\")===-1?\"?\":\"&\")+\"token=\"+encodeURIComponent(T);}}return new E(u,c);}};}}}})();</script>"
                        );
                        const APP_CARD_CSS: &str = "<style>:root{--br-card:#14171d}html[data-on-theme=\"light\"]{--br-card:#f8fafc}html[data-accent]:not([data-accent=\"none\"]) body{--br-card:color-mix(in srgb,var(--br-bar) 72%,var(--br-strip) 28%)}html[data-on-preset]{--br-card:color-mix(in srgb,var(--on-surface) 74%,var(--on-bg) 26%)}</style>";
                        let mut patched = if let Some(pos) = html.find("<head>") {
                            let idx = pos + "<head>".len();
                            let mut out = String::with_capacity(html.len() + shim.len() + APP_CARD_CSS.len());
                            out.push_str(&html[..idx]);
                            out.push_str(&shim);
                            out.push_str(&html[idx..]);
                            out
                        } else {
                            html.to_string()
                        };
                        if is_installed_app {
                            if let Some(end_head) = patched.find("</head>") {
                                patched.insert_str(end_head, APP_CARD_CSS);
                            }
                        }
                        bytes = patched.into_bytes();
                    }
                }
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
                    mime.as_ref(),
                    bytes.len()
                );
                stream.write_all(header.as_bytes())?;
                stream.write_all(&bytes)?;
                stream.flush()
            } else {
                let msg = b"Not Found";
                let header = format!(
                    "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    msg.len()
                );
                stream.write_all(header.as_bytes())?;
                stream.write_all(msg)?;
                stream.flush()
            }
        }
    }
}

fn write_bytes(stream: &mut TcpStream, status: &str, mime: &str, body: &[u8]) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn write_json(stream: &mut TcpStream, status: u16, body: &str) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "OK",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

fn open_in_shell(file: Option<&std::path::Path>, folder: &std::path::Path, reveal: bool) -> bool {
    #[cfg(target_os = "windows")]
    {
        if reveal {
            if let Some(f) = file {
                return std::process::Command::new("explorer.exe")
                    .arg(format!("/select,{}", f.to_string_lossy()))
                    .spawn()
                    .is_ok();
            }
            return std::process::Command::new("explorer.exe")
                .arg(folder)
                .spawn()
                .is_ok();
        }
        if let Some(f) = file {
            return std::process::Command::new("explorer.exe")
                .arg(f)
                .spawn()
                .is_ok();
        }
        false
    }
    #[cfg(target_os = "macos")]
    {
        if reveal {
            if let Some(f) = file {
                return std::process::Command::new("open").arg("-R").arg(f).spawn().is_ok();
            }
            return std::process::Command::new("open").arg(folder).spawn().is_ok();
        }
        file.map(|f| std::process::Command::new("open").arg(f).spawn().is_ok())
            .unwrap_or(false)
    }
    #[cfg(target_os = "linux")]
    {
        let target = if reveal { folder } else { file.unwrap_or(folder) };
        std::process::Command::new("xdg-open").arg(target).spawn().is_ok()
    }
}

fn copy_png_to_clipboard(png: &[u8]) -> bool {
    let tmp = std::env::temp_dir().join(format!("oniya-clip-{}.png", now_nanos()));
    if std::fs::write(&tmp, png).is_err() {
        return false;
    }
    let ok = {
        #[cfg(target_os = "windows")]
        {
            let p = tmp.to_string_lossy().replace('\'', "''");
            let script = format!(
                "Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \
                 $img = [System.Drawing.Image]::FromFile('{p}'); \
                 [System.Windows.Forms.Clipboard]::SetImage($img); \
                 $img.Dispose()"
            );
            std::process::Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", &script])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
        #[cfg(target_os = "macos")]
        {
            let p = tmp.to_string_lossy().replace('"', "\\\"");
            std::process::Command::new("osascript")
                .args(["-e", &format!("set the clipboard to (read (POSIX file \"{p}\") as «class PNGf»)")])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
        #[cfg(target_os = "linux")]
        {
            std::process::Command::new("sh")
                .args(["-c", "command -v wl-copy >/dev/null && wl-copy --type image/png < \"$1\" || xclip -selection clipboard -t image/png -i \"$1\"", "_", &tmp.to_string_lossy()])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
    };
    let _ = std::fs::remove_file(&tmp);
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn http_raw(addr: &str, req: &str) -> String {
        let mut s = TcpStream::connect(addr).expect("connect test server");
        s.write_all(req.as_bytes()).expect("write request");
        let mut out = Vec::new();
        let _ = s.read_to_end(&mut out);
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn extract_host_parses_variants() {
        assert_eq!(extract_host("https://duckduckgo.com/lite/?q=hi"), "duckduckgo.com");
        assert_eq!(extract_host("http://127.0.0.1:8080/api/health"), "127.0.0.1");
        assert_eq!(extract_host("https://user:pass@sub.example.org:443/p"), "sub.example.org");
        assert_eq!(extract_host("http://[::1]:9000/test"), "::1");
    }

    #[test]
    fn blocklist_matches_exact_and_subdomains_only() {
        let (tx, _rx) = mpsc::channel();
        let state = AppState::new(UiPrefs::default(), tx);
        lock_or_recover(&state.blocklist).push(BlockEntry {
            id: "1".into(),
            domain: "tracker.test".into(),
        });
        assert!(state.is_blocked("https://tracker.test/pixel.png"));
        assert!(state.is_blocked("https://cdn.tracker.test/a.js"));
        assert!(!state.is_blocked("https://nottracker.test/a.js"));
        assert!(!state.is_blocked("https://duckduckgo.com/"));
    }

    #[test]
    fn record_and_update_status_caps_at_500() {
        let (tx, _rx) = mpsc::channel();
        let state = AppState::new(UiPrefs::default(), tx);
        for i in 0..505 {
            state.record_request(OutgoingRequest {
                id: format!("{i}"),
                tab_id: "tab-1".into(),
                page_host: String::new(),
                method: "GET".into(),
                res_type: "xhr".into(),
                url: format!("https://example.com/{i}"),
                domain: "example.com".into(),
                status: 0,
                blocked: false,
                ts: i as i64,
            });
        }
        assert_eq!(lock_or_recover(&state.requests).len(), 500);
        state.update_status("https://example.com/504", 200);
        assert_eq!(lock_or_recover(&state.requests)[0].status, 200);
    }

    #[test]
    fn server_enforces_host_origin_and_token() {
        let (tx, _rx) = mpsc::channel();
        let state = AppState::new(UiPrefs::default(), tx);
        let base_url = start_server(state.clone()).expect("start_server");
        let addr = base_url.trim_start_matches("http://");

        // Rejects DNS-rebinding Host
        let bad_host = http_raw(
            addr,
            "GET /api/health HTTP/1.1\r\nHost: evil.com:1234\r\nConnection: close\r\n\r\n",
        );
        assert!(bad_host.starts_with("HTTP/1.1 403 Forbidden"));

        // Rejects cross-origin Origin header
        let bad_origin = http_raw(
            addr,
            &format!(
                "GET /api/health HTTP/1.1\r\nHost: {addr}\r\nOrigin: https://evil.com\r\nX-Oniya-Token: {}\r\nConnection: close\r\n\r\n",
                state.api_token
            ),
        );
        assert!(bad_origin.starts_with("HTTP/1.1 403 Forbidden"));

        // Rejects /api/* without token
        let no_tok = http_raw(
            addr,
            &format!("GET /api/health HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
        );
        assert!(no_tok.starts_with("HTTP/1.1 403 Forbidden"));

        // Accepts /api/health with valid Host + X-Oniya-Token
        let ok = http_raw(
            addr,
            &format!(
                "GET /api/health HTTP/1.1\r\nHost: {addr}\r\nX-Oniya-Token: {}\r\nConnection: close\r\n\r\n",
                state.api_token
            ),
        );
        assert!(ok.starts_with("HTTP/1.1 200 OK"));
        assert!(ok.contains("\"ok\":true"));

        // Serves index.html with injected __ONIYA_TOKEN
        let html = http_raw(
            addr,
            &format!("GET /index.html HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
        );
        assert!(html.starts_with("HTTP/1.1 200 OK"));
        assert!(html.contains("__ONIYA_TOKEN"));
        assert!(html.contains(&state.api_token));
    }

    #[test]
    fn doh_template_validation_and_dns_wire_parser() {
        assert_eq!(
            validate_doh_template("  https://cloudflare-dns.com/dns-query  ").as_deref(),
            Ok("https://cloudflare-dns.com/dns-query")
        );
        assert!(validate_doh_template("https://dns.google/dns-query{?dns}").is_ok());
        assert!(validate_doh_template("http://cloudflare-dns.com/dns-query").is_err());
        assert!(validate_doh_template("").is_err());
        assert!(validate_doh_template("https://evil.com/dns query").is_err());
        assert!(validate_doh_template("https:///dns-query").is_err());

        let mut list = default_plugins();
        assert_eq!(dns_doh_config(&list), (false, String::new()));
        if let Some(p) = list.iter_mut().find(|x| x.id == "dns_doh") {
            p.installed = true;
            p.enabled = true;
            p.value = "https://dns.quad9.net/dns-query".into();
        }
        assert_eq!(
            dns_doh_config(&list),
            (true, "https://dns.quad9.net/dns-query".to_string())
        );

        // Minimal DNS wire response: id=0x1234, QR=1, RCODE=0, QD=0, AN=1, Name=0x00, Type=A(1), Class=IN(1), TTL=60, RDLEN=4, 93.184.215.14
        let wire = [
            0x12, 0x34, 0x81, 0x80, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x3c, 0x00, 0x04,
            93, 184, 215, 14,
        ];
        assert_eq!(parse_dns_a_response(&wire), Ok(Some("93.184.215.14".to_string())));
    }
}
