use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct DohProxy {
    pub port: u16,
    enabled: Arc<AtomicBool>,
    doh_url: Arc<Mutex<String>>,
    cache: Arc<Mutex<HashMap<String, (Vec<IpAddr>, Instant)>>>,
    pub queries: Arc<AtomicU64>,
    pub cache_hits: Arc<AtomicU64>,
}

impl DohProxy {
    pub fn start(initial_url: String) -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let proxy = Self {
            port,
            enabled: Arc::new(AtomicBool::new(false)),
            doh_url: Arc::new(Mutex::new(initial_url)),
            cache: Arc::new(Mutex::new(HashMap::new())),
            queries: Arc::new(AtomicU64::new(0)),
            cache_hits: Arc::new(AtomicU64::new(0)),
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
        "dns.google" => "8.8.8.8",
        "dns.quad9.net" => "9.9.9.9",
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

fn connect_resolved(proxy: &DohProxy, host: &str, port: u16) -> Result<TcpStream, String> {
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
}
