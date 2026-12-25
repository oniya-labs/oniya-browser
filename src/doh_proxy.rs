use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpstreamProxy {
    Socks5 {
        host: String,
        port: u16,
        user: Option<String>,
        pass: Option<String>,
    },
    Http {
        host: String,
        port: u16,
        auth_b64: Option<String>,
    },
}

fn base64_encode(data: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((n >> 18) & 0x3F) as usize] as char);
        out.push(TBL[((n >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 { TBL[((n >> 6) & 0x3F) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TBL[(n & 0x3F) as usize] as char } else { '=' });
    }
    out
}

/// Validates and parses `socks5://[user:pass@]host:port`, `socks5h://...`, or `http://[user:pass@]host:port`.
pub fn parse_upstream_proxy(raw: &str) -> Result<UpstreamProxy, &'static str> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("Proxy URL is required.");
    }
    if s.len() > 256 || s.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Proxy URL must not contain whitespace or control characters.");
    }
    let (is_socks, rest) = if let Some(r) = s.strip_prefix("socks5h://").or_else(|| s.strip_prefix("socks5://")) {
        (true, r)
    } else if let Some(r) = s.strip_prefix("http://") {
        (false, r)
    } else {
        return Err("Proxy URL must start with socks5://, socks5h://, or http://");
    };
    let rest = rest.split(['/', '?', '#']).next().unwrap_or("");
    let (creds, host_port) = match rest.rsplit_once('@') {
        Some((c, hp)) => (Some(c), hp),
        None => (None, rest),
    };
    let Some((host, port)) = parse_host_port(host_port, 0) else {
        return Err("Proxy URL must include host:port.");
    };
    if host.is_empty() || port == 0 {
        return Err("Proxy URL must include a valid host and port (1-65535).");
    }
    let (user, pass) = match creds {
        Some(c) => match c.split_once(':') {
            Some((u, p)) => (Some(u.to_string()), Some(p.to_string())),
            None => (Some(c.to_string()), Some(String::new())),
        },
        None => (None, None),
    };
    if is_socks {
        Ok(UpstreamProxy::Socks5 { host, port, user, pass })
    } else {
        let auth_b64 = user.map(|u| {
            let p = pass.unwrap_or_default();
            base64_encode(format!("{u}:{p}").as_bytes())
        });
        Ok(UpstreamProxy::Http { host, port, auth_b64 })
    }
}

#[derive(Clone)]
pub struct DohProxy {
    pub port: u16,
    enabled: Arc<AtomicBool>,
    doh_url: Arc<Mutex<String>>,
    upstream: Arc<Mutex<Option<UpstreamProxy>>>,
    cache: Arc<Mutex<HashMap<String, (Vec<IpAddr>, Instant)>>>,
    pub queries: Arc<AtomicU64>,
    pub cache_hits: Arc<AtomicU64>,
    pub vpn_connections: Arc<AtomicU64>,
}

impl DohProxy {
    pub fn start(initial_url: String) -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let proxy = Self {
            port,
            enabled: Arc::new(AtomicBool::new(false)),
            doh_url: Arc::new(Mutex::new(initial_url)),
            upstream: Arc::new(Mutex::new(None)),
            cache: Arc::new(Mutex::new(HashMap::new())),
            queries: Arc::new(AtomicU64::new(0)),
            cache_hits: Arc::new(AtomicU64::new(0)),
            vpn_connections: Arc::new(AtomicU64::new(0)),
        };
        let p = proxy.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let p2 = p.clone();
                std::thread::spawn(move || {
                    let _ = handle_client(stream, &p2);
                });
            }
        });
        Ok(proxy)
    }

    pub fn set_enabled(&self, on: bool) {
        let prev = self.enabled.swap(on, Ordering::Relaxed);
        if prev != on {
            if let Ok(mut c) = self.cache.lock() {
                c.clear();
            }
        }
    }

    pub fn reset_stats(&self) {
        self.queries.store(0, Ordering::Relaxed);
        self.cache_hits.store(0, Ordering::Relaxed);
    }

    pub fn set_upstream(&self, up: Option<UpstreamProxy>) {
        if let Ok(mut g) = self.upstream.lock() {
            *g = up;
        }
    }

    pub fn reset_vpn_stats(&self) {
        self.vpn_connections.store(0, Ordering::Relaxed);
    }

    pub fn set_url(&self, url: String) {
        if let Ok(mut g) = self.doh_url.lock() {
            if *g != url {
                *g = url;
                if let Ok(mut c) = self.cache.lock() {
                    c.clear();
                }
            }
        }
    }

    pub fn current_url(&self) -> String {
        self.doh_url
            .lock()
            .map(|g| g.clone())
            .unwrap_or_else(|_| "https://cloudflare-dns.com/dns-query".into())
    }

    pub fn resolve(&self, host: &str) -> Result<Vec<IpAddr>, String> {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        if let Ok(ip) = host.parse::<IpAddr>() {
            return Ok(vec![ip]);
        }
        if host == "localhost" {
            return Ok(vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]);
        }
        if !self.enabled.load(Ordering::Relaxed) {
            let addrs: Vec<IpAddr> = (host.as_str(), 0)
                .to_socket_addrs()
                .map_err(|e| e.to_string())?
                .map(|sa| sa.ip())
                .filter(|ip| ip.is_ipv4())
                .collect();
            if addrs.is_empty() {
                return (host.as_str(), 0)
                    .to_socket_addrs()
                    .map_err(|e| e.to_string())
                    .map(|it| it.map(|sa| sa.ip()).collect());
            }
            return Ok(addrs);
        }
        let now = Instant::now();
        if let Ok(c) = self.cache.lock() {
            if let Some((ips, exp)) = c.get(&host) {
                if *exp > now && !ips.is_empty() {
                    self.cache_hits.fetch_add(1, Ordering::Relaxed);
                    return Ok(ips.clone());
                }
            }
        }
        self.queries.fetch_add(1, Ordering::Relaxed);
        let url = self.current_url();
        let ips = query_doh_a_records(&url, &host)?;
        if let Ok(mut c) = self.cache.lock() {
            if c.len() > 1024 {
                c.retain(|_, (_, exp)| *exp > now);
            }
            c.insert(host, (ips.clone(), now + Duration::from_secs(120)));
        }
        Ok(ips)
    }
}

pub fn build_dns_query(host: &str) -> Result<Vec<u8>, String> {
    let host = host.trim().trim_end_matches('.');
    if host.is_empty() || host.len() > 253 {
        return Err("Invalid hostname".into());
    }
    let mut pkt = Vec::with_capacity(32 + host.len());
    // Header: ID=0x1234, RD=1 (0x0100), QDCOUNT=1, AN=0, NS=0, AR=0
    pkt.extend_from_slice(&[0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    for label in host.split('.') {
        let bytes = label.as_bytes();
        if bytes.is_empty() || bytes.len() > 63 {
            return Err("Invalid DNS label".into());
        }
        pkt.push(bytes.len() as u8);
        pkt.extend_from_slice(bytes);
    }
    pkt.push(0); // root
    pkt.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]); // QTYPE=A, QCLASS=IN
    Ok(pkt)
}

pub fn base64url_encode(data: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((data.len() * 4).div_ceil(3));
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((n >> 18) & 0x3F) as usize] as char);
        out.push(TBL[((n >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TBL[((n >> 6) & 0x3F) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(TBL[(n & 0x3F) as usize] as char);
        }
    }
    out
}

pub fn parse_dns_a_records(bytes: &[u8]) -> Result<Vec<IpAddr>, String> {
    if bytes.len() < 12 {
        return Err("Truncated DNS response".into());
    }
    let rcode = u16::from_be_bytes([bytes[2], bytes[3]]) & 0x0F;
    if rcode != 0 {
        return Err(format!("DNS RCODE {rcode}"));
    }
    let qdcount = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
    let ancount = u16::from_be_bytes([bytes[6], bytes[7]]) as usize;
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
    let mut off = 12usize;
    for _ in 0..qdcount {
        off = skip_name(bytes, off).ok_or_else(|| "Malformed DNS question".to_string())?;
        off = off.checked_add(4).ok_or_else(|| "Truncated DNS question".to_string())?;
        if off > bytes.len() {
            return Err("Truncated DNS question".into());
        }
    }
    let mut ips = Vec::new();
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
            ips.push(IpAddr::V4(Ipv4Addr::new(
                bytes[off],
                bytes[off + 1],
                bytes[off + 2],
                bytes[off + 3],
            )));
        }
        off += rdlen;
    }
    if ips.is_empty() {
        return Err("No A records returned".into());
    }
    Ok(ips)
}

fn bootstrap_resolve_arg(doh_url: &str) -> Option<String> {
    let rest = doh_url.strip_prefix("https://")?;
    let host_port = rest.split(['/', '?', '#', '{']).next()?;
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (h, p),
        None => (host_port, "443"),
    };
    let ip = match host.to_ascii_lowercase().as_str() {
        "cloudflare-dns.com" | "mozilla.cloudflare-dns.com" => "1.1.1.1",
        "family.cloudflare-dns.com" => "1.1.1.3",
        "security.cloudflare-dns.com" => "1.1.1.2",
        "dns.adguard-dns.com" => "94.140.14.14",
        "family.adguard-dns.com" => "94.140.14.15",
        "dns.google" => "8.8.8.8",
        "dns.quad9.net" => "9.9.9.9",
        "doh.opendns.com" => "146.112.41.2",
        "freedns.controld.com" => "76.76.2.0",
        "doh.cleanbrowsing.org" => "185.228.168.9",
        _ => return None,
    };
    Some(format!("{host}:{port}:{ip}"))
}

fn query_doh_a_records(doh_url: &str, host: &str) -> Result<Vec<IpAddr>, String> {
    let pkt = build_dns_query(host)?;
    let b64 = base64url_encode(&pkt);
    let base = doh_url.replace("{?dns}", "");
    let sep = if base.contains('?') { '&' } else { '?' };
    let query_url = format!("{base}{sep}dns={b64}");
    let bin = if cfg!(target_os = "windows") { "curl.exe" } else { "curl" };
    let mut cmd = std::process::Command::new(bin);
    cmd.args(["-fsS", "--max-time", "5", "-H", "Accept: application/dns-message"]);
    if let Some(res) = bootstrap_resolve_arg(doh_url) {
        cmd.args(["--resolve", &res]);
    }
    cmd.arg(&query_url);
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if msg.is_empty() { "DoH lookup failed".into() } else { msg });
    }
    parse_dns_a_records(&out.stdout)
}

fn read_http_head(stream: &mut TcpStream) -> Option<(String, Vec<u8>)> {
    let mut buf = Vec::with_capacity(2048);
    let mut tmp = [0u8; 1024];
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..pos + 4]).into_owned();
            let rest = buf[pos + 4..].to_vec();
            return Some((head, rest));
        }
        if buf.len() > 32768 {
            return None;
        }
    }
}

fn parse_host_port(raw: &str, default_port: u16) -> Option<(String, u16)> {
    let raw = raw.trim();
    if raw.starts_with('[') {
        let end = raw.find(']')?;
        let host = raw[1..end].to_string();
        let port = raw[end + 1..]
            .strip_prefix(':')
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(default_port);
        return Some((host, port));
    }
    if let Some((h, p)) = raw.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return Some((h.to_string(), port));
        }
    }
    Some((raw.to_string(), default_port))
}

fn connect_proxy_tcp(host: &str, port: u16) -> Result<TcpStream, String> {
    let addrs: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .collect();
    let mut last_err = "Unable to resolve proxy host".to_string();
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, Duration::from_secs(6)) {
            Ok(s) => return Ok(s),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

fn socks5_handshake(
    s: &mut TcpStream,
    user: Option<&str>,
    pass: Option<&str>,
) -> Result<(), String> {
    let _ = s.set_read_timeout(Some(Duration::from_secs(6)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(6)));
    if user.is_some() {
        s.write_all(&[0x05, 0x02, 0x00, 0x02]).map_err(|e| e.to_string())?;
    } else {
        s.write_all(&[0x05, 0x01, 0x00]).map_err(|e| e.to_string())?;
    }
    let mut rep = [0u8; 2];
    s.read_exact(&mut rep).map_err(|e| e.to_string())?;
    if rep[0] != 0x05 || rep[1] == 0xFF {
        return Err("SOCKS5 handshake rejected".into());
    }
    if rep[1] == 0x02 {
        let u = user.unwrap_or("").as_bytes();
        let p = pass.unwrap_or("").as_bytes();
        if u.len() > 255 || p.len() > 255 {
            return Err("SOCKS5 credentials too long".into());
        }
        let mut auth = Vec::with_capacity(3 + u.len() + p.len());
        auth.push(0x01);
        auth.push(u.len() as u8);
        auth.extend_from_slice(u);
        auth.push(p.len() as u8);
        auth.extend_from_slice(p);
        s.write_all(&auth).map_err(|e| e.to_string())?;
        let mut a_rep = [0u8; 2];
        s.read_exact(&mut a_rep).map_err(|e| e.to_string())?;
        if a_rep[1] != 0x00 {
            return Err("SOCKS5 authentication failed".into());
        }
    }
    Ok(())
}

fn connect_via_socks5(
    proxy_host: &str,
    proxy_port: u16,
    user: Option<&str>,
    pass: Option<&str>,
    target_host: &str,
    target_port: u16,
) -> Result<TcpStream, String> {
    let mut s = connect_proxy_tcp(proxy_host, proxy_port)?;
    socks5_handshake(&mut s, user, pass)?;
    let hb = target_host.as_bytes();
    if hb.len() > 255 {
        return Err("Target hostname too long".into());
    }
    let mut req = Vec::with_capacity(7 + hb.len());
    req.extend_from_slice(&[0x05, 0x01, 0x00, 0x03, hb.len() as u8]);
    req.extend_from_slice(hb);
    req.extend_from_slice(&target_port.to_be_bytes());
    s.write_all(&req).map_err(|e| e.to_string())?;
    let mut hdr = [0u8; 4];
    s.read_exact(&mut hdr).map_err(|e| e.to_string())?;
    if hdr[0] != 0x05 || hdr[1] != 0x00 {
        return Err(format!("SOCKS5 connect error {}", hdr[1]));
    }
    let skip = match hdr[3] {
        0x01 => 6,
        0x04 => 18,
        0x03 => {
            let mut l = [0u8; 1];
            s.read_exact(&mut l).map_err(|e| e.to_string())?;
            l[0] as usize + 2
        }
        _ => return Err("Unsupported SOCKS5 ATYP".into()),
    };
    let mut sink = vec![0u8; skip];
    s.read_exact(&mut sink).map_err(|e| e.to_string())?;
    Ok(s)
}

fn connect_via_http_proxy(
    proxy_host: &str,
    proxy_port: u16,
    auth_b64: Option<&str>,
    target_host: &str,
    target_port: u16,
) -> Result<TcpStream, String> {
    let mut s = connect_proxy_tcp(proxy_host, proxy_port)?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(6)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(6)));
    let mut req = format!("CONNECT {target_host}:{target_port} HTTP/1.1\r\nHost: {target_host}:{target_port}\r\n");
    if let Some(b64) = auth_b64 {
        req.push_str(&format!("Proxy-Authorization: Basic {b64}\r\n"));
    }
    req.push_str("\r\n");
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let Some((head, _)) = read_http_head(&mut s) else {
        return Err("HTTP proxy closed connection".into());
    };
    let status = head.lines().next().unwrap_or("");
    if !status.contains(" 200 ") && !status.contains(" 200\r") {
        return Err(format!("HTTP proxy rejected: {status}"));
    }
    Ok(s)
}

pub fn test_upstream_proxy(raw: &str) -> serde_json::Value {
    let up = match parse_upstream_proxy(raw) {
        Ok(u) => u,
        Err(e) => return serde_json::json!({ "ok": false, "error": e }),
    };
    let started = Instant::now();
    match up {
        UpstreamProxy::Socks5 { host, port, user, pass } => {
            let res = connect_proxy_tcp(&host, port).and_then(|mut s| socks5_handshake(&mut s, user.as_deref(), pass.as_deref()));
            let ms = started.elapsed().as_millis() as u64;
            match res {
                Ok(()) => serde_json::json!({ "ok": true, "scheme": "SOCKS5", "ms": ms }),
                Err(e) => serde_json::json!({ "ok": false, "scheme": "SOCKS5", "ms": ms, "error": e }),
            }
        }
        UpstreamProxy::Http { host, port, .. } => {
            let res = connect_proxy_tcp(&host, port);
            let ms = started.elapsed().as_millis() as u64;
            match res {
                Ok(_) => serde_json::json!({ "ok": true, "scheme": "HTTP", "ms": ms }),
                Err(e) => serde_json::json!({ "ok": false, "scheme": "HTTP", "ms": ms, "error": e }),
            }
        }
    }
}

fn connect_resolved(proxy: &DohProxy, host: &str, port: u16) -> Result<TcpStream, String> {
    if let Some(up) = proxy.upstream.lock().ok().and_then(|g| g.clone()) {
        proxy.vpn_connections.fetch_add(1, Ordering::Relaxed);
        return match up {
            UpstreamProxy::Socks5 { host: ph, port: pp, user, pass } => {
                connect_via_socks5(&ph, pp, user.as_deref(), pass.as_deref(), host, port)
            }
            UpstreamProxy::Http { host: ph, port: pp, auth_b64 } => {
                connect_via_http_proxy(&ph, pp, auth_b64.as_deref(), host, port)
            }
        };
    }
    let ips = proxy.resolve(host)?;
    let mut last_err = "Connection failed".to_string();
    for ip in ips {
        let addr = SocketAddr::new(ip, port);
        match TcpStream::connect_timeout(&addr, Duration::from_secs(8)) {
            Ok(s) => return Ok(s),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

fn relay(mut a: TcpStream, mut b: TcpStream) {
    let _ = a.set_read_timeout(None);
    let _ = b.set_read_timeout(None);
    let (Ok(mut a_r), Ok(mut b_w)) = (a.try_clone(), b.try_clone()) else {
        return;
    };
    let t1 = std::thread::spawn(move || {
        let _ = std::io::copy(&mut a_r, &mut b_w);
        let _ = b_w.shutdown(std::net::Shutdown::Write);
    });
    let _ = std::io::copy(&mut b, &mut a);
    let _ = a.shutdown(std::net::Shutdown::Write);
    let _ = t1.join();
}

fn handle_client(mut client: TcpStream, proxy: &DohProxy) -> std::io::Result<()> {
    let _ = client.set_read_timeout(Some(Duration::from_secs(15)));
    let Some((head, leftover)) = read_http_head(&mut client) else {
        return Ok(());
    };
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    let version = parts.next().unwrap_or("HTTP/1.1");

    if method.eq_ignore_ascii_case("CONNECT") {
        let Some((host, port)) = parse_host_port(target, 443) else {
            let _ = client.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
            return Ok(());
        };
        match connect_resolved(proxy, &host, port) {
            Ok(mut upstream) => {
                client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
                if !leftover.is_empty() {
                    upstream.write_all(&leftover)?;
                }
                relay(client, upstream);
            }
            Err(_) => {
                let _ = client.write_all(b"HTTP/1.1 502 Bad Gateway\r\nConnection: close\r\n\r\n");
            }
        }
        return Ok(());
    }

    // Plain HTTP proxy request (e.g. GET http://example.com/path HTTP/1.1)
    let (host_str, path) = if let Some(rest) = target.strip_prefix("http://") {
        match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        }
    } else {
        ("", target)
    };
    let header_host = head
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("host:"))
        .map(|l| l[5..].trim())
        .unwrap_or("");
    let authority = if !host_str.is_empty() { host_str } else { header_host };
    let Some((host, port)) = parse_host_port(authority, 80) else {
        let _ = client.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
        return Ok(());
    };
    match connect_resolved(proxy, &host, port) {
        Ok(mut upstream) => {
            let mut out = format!("{method} {path} {version}\r\n");
            for line in lines {
                if line.is_empty() {
                    continue;
                }
                if line.to_ascii_lowercase().starts_with("proxy-connection:") {
                    continue;
                }
                out.push_str(line);
                out.push_str("\r\n");
            }
            out.push_str("\r\n");
            upstream.write_all(out.as_bytes())?;
            if !leftover.is_empty() {
                upstream.write_all(&leftover)?;
            }
            relay(client, upstream);
        }
        Err(_) => {
            let _ = client.write_all(b"HTTP/1.1 502 Bad Gateway\r\nConnection: close\r\n\r\n");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_encodes_dns_query() {
        let pkt = build_dns_query("example.com").expect("query");
        assert_eq!(base64url_encode(&pkt), "EjQBAAABAAAAAAAAB2V4YW1wbGUDY29tAAABAAE");
    }

    #[test]
    fn parses_multiple_a_records() {
        let wire = [
            0x12, 0x34, 0x81, 0x80, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x3c, 0x00, 0x04, 1, 1, 1, 1,
            0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x3c, 0x00, 0x04, 1, 0, 0, 1,
        ];
        let ips = parse_dns_a_records(&wire).expect("ips");
        assert_eq!(
            ips,
            vec![
                IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)),
                IpAddr::V4(Ipv4Addr::new(1, 0, 0, 1)),
            ]
        );
    }

    #[test]
    fn parses_upstream_proxy_variants() {
        assert_eq!(
            parse_upstream_proxy("socks5://127.0.0.1:1080"),
            Ok(UpstreamProxy::Socks5 {
                host: "127.0.0.1".into(),
                port: 1080,
                user: None,
                pass: None,
            })
        );
        assert_eq!(
            parse_upstream_proxy("http://alice:secret@127.0.0.1:8080"),
            Ok(UpstreamProxy::Http {
                host: "127.0.0.1".into(),
                port: 8080,
                auth_b64: Some("YWxpY2U6c2VjcmV0".into()),
            })
        );
        assert!(parse_upstream_proxy("https://127.0.0.1:443").is_err());
        assert!(parse_upstream_proxy("socks5://127.0.0.1").is_err());
    }
}
