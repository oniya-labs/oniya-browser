mod browser;
mod cef_handlers;
mod doh_proxy;
mod inject;
mod server;

use browser::{cef_str, Controller};
use cef::args::Args;
use cef::*;
use cef_handlers::OniyaApp;
use server::{load_prefs, start_server, AppState, BrowserCmd};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc as StdRc;
use std::sync::mpsc;

struct EphemeralGuard(PathBuf);
impl Drop for EphemeralGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn main() {
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    let args = Args::new();
    let prefs = load_prefs();

    // Early subprocess dispatch for renderer/GPU/utility helper processes
    let mut sub_app = OniyaApp::new(prefs.webgpu, 0, None, None);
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
    let base_url = match start_server(state.clone()) {
        Ok(u) => u,
        Err(e) => {
            eprintln!("failed to start embedded UI/API server: {e}");
            std::process::exit(1);
        }
    };

    let (_, doh_url) = server::dns_doh_config(&server::load_plugins());
    let doh_init_url = if doh_url.is_empty() {
        "https://cloudflare-dns.com/dns-query".to_string()
    } else {
        doh_url
    };
    let doh_port = state.ensure_doh_proxy(&doh_init_url).unwrap_or(0);

    let state_cleanup = state.clone();
    let ctrl = StdRc::new(RefCell::new(Controller::new(state.clone(), base_url, prefs.clone())));
    let mut app = OniyaApp::new(prefs.webgpu, doh_port, Some(ctrl), Some(StdRc::new(cmd_rx)));

    let (_allow_cookies, persist_cookies) = server::cookies_policy(&server::load_plugins());
    state
        .active_persistent
        .store(persist_cookies, std::sync::atomic::Ordering::Relaxed);
    let (profile_root, persist_flag) = if persist_cookies {
        let pd = server::profile_dir();
        let _ = std::fs::create_dir_all(pd.join("cache"));
        (pd, 1)
    } else {
        (ephemeral_dir.clone(), 0)
    };

    let settings = Settings {
        no_sandbox: 1,
        locale: cef_str("en-US"),
        accept_language_list: cef_str("en-US,en"),
        root_cache_path: cef_str(&profile_root.to_string_lossy()),
        cache_path: cef_str(&profile_root.join("cache").to_string_lossy()),
        persist_session_cookies: persist_flag,
        ..Default::default()
    };

    if initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut app),
        std::ptr::null_mut(),
    ) == 0
    {
        eprintln!("CEF initialize failed");
        std::process::exit(1);
    }

    run_message_loop();
    state_cleanup.stop_managed_vpn();
    shutdown();
    drop(_ephemeral_guard);
    if server::RESTART_REQUESTED.load(std::sync::atomic::Ordering::Relaxed) {
        if let Ok(exe) = std::env::current_exe() {
            let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
            let _ = std::process::Command::new(exe).args(args).spawn();
        }
    }
}
