// User-operated NetEase verification. Inspired by ZX300 Remix's cloud_verify.inc.
// A single temporary Wi-Fi listener per pending login. The browser never sees the
// login key or account cookies. The verification result is held only in memory.
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc,
};
use std::time::{Duration, Instant};

const PAGE: &str = include_str!("verify.html");

fn page(lang: &str) -> String {
    PAGE.replacen("__LANG__", crate::ui_language(lang), 1)
}

#[test]
fn page_uses_only_supported_languages() {
    for lang in ["zh-CN", "zh-TW", "ja", "en"] {
        assert!(page(lang).contains(&format!(r#"<html lang="{lang}">"#)));
    }
    assert!(page("fr").contains(r#"<html lang="en">"#));
}
const WAIT: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, PartialEq, Eq)]
struct Network {
    ip: Ipv4Addr,
    mask: u32,
}
impl Network {
    fn permits(self, peer: SocketAddr) -> bool {
        matches!(peer, SocketAddr::V4(p) if (u32::from(*p.ip()) ^ u32::from(self.ip)) & self.mask == 0)
    }
}

// Ask the kernel for the exact address and netmask, never listen on INADDR_ANY.
#[cfg(target_os = "linux")]
fn wifi() -> Option<Network> {
    use std::ffi::CStr;
    use std::ptr;
    let mut head = ptr::null_mut();
    let mut result = None;
    // SAFETY: iterate the OS-owned list while live. Only read sockaddr_in for IPv4.
    unsafe {
        if libc::getifaddrs(&mut head) != 0 {
            return None;
        }
        let mut cursor = head;
        while !cursor.is_null() {
            let item = &*cursor;
            cursor = item.ifa_next;
            if item.ifa_addr.is_null()
                || item.ifa_netmask.is_null()
                || item.ifa_name.is_null()
                || (*item.ifa_addr).sa_family as i32 != libc::AF_INET
                || (*item.ifa_netmask).sa_family as i32 != libc::AF_INET
                || item.ifa_flags & libc::IFF_UP as u32 == 0
                || CStr::from_ptr(item.ifa_name).to_bytes() != b"wlan0"
            {
                continue;
            }
            let get = |a: *const libc::sockaddr| {
                u32::from_be((*(a as *const libc::sockaddr_in)).sin_addr.s_addr)
            };
            let ip = Ipv4Addr::from(get(item.ifa_addr));
            let mask = get(item.ifa_netmask);
            if ip.is_private()
                && mask.leading_ones() >= 8
                && (!mask).trailing_ones() + mask.leading_ones() == 32
            {
                result = Some(Network { ip, mask });
                break;
            }
        }
        libc::freeifaddrs(head);
    }
    result
}
#[cfg(not(target_os = "linux"))]
fn wifi() -> Option<Network> {
    None
}

pub(super) struct Portal {
    stop: Arc<AtomicBool>,
    answer: mpsc::Receiver<String>,
}
impl Drop for Portal {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

impl Portal {
    pub(super) fn start(until: Instant, lang: &'static str) -> Result<(Self, String), String> {
        let network = wifi().ok_or("請連接私人 Wi-Fi，再點重試驗證")?;
        Self::listen(network, until, true, lang).map_err(|_| "無法開啟驗證頁，請重試".to_owned())
    }
    pub(super) fn take(&self) -> Result<Option<String>, ()> {
        match self.answer.try_recv() {
            Ok(answer) => Ok(Some(answer)),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err(()),
        }
    }
    #[cfg(test)]
    pub(super) fn local(until: Instant) -> io::Result<(Self, String)> {
        Self::listen(
            Network {
                ip: Ipv4Addr::LOCALHOST,
                mask: u32::MAX,
            },
            until,
            false,
            "en",
        )
    }
    fn listen(network: Network, until: Instant, check_wifi: bool, lang: &'static str) -> io::Result<(Self, String)> {
        let mut bytes = [0u8; 24];
        std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
        let path = format!(
            "/v/{}/",
            bytes.iter().map(|n| format!("{n:02x}")).collect::<String>()
        );
        let server = TcpListener::bind(SocketAddrV4::new(network.ip, 0))?;
        server.set_nonblocking(true)?;
        let host = server.local_addr()?.to_string();
        let url = format!("http://{host}{path}");
        let (send, answer) = mpsc::sync_channel(1);
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        std::thread::Builder::new()
            .name("ncm-check".into())
            .stack_size(256 * 1024)
            .spawn(move || {
                let mut check_at = Instant::now();
                let active = || Instant::now() < until && !stopped.load(Ordering::Acquire);
                while active() {
                    if check_wifi && Instant::now() >= check_at {
                        if wifi() != Some(network) {
                            break;
                        }
                        check_at = Instant::now() + Duration::from_secs(1);
                    }
                    match server.accept() {
                        Ok((mut socket, peer)) => {
                            if !network.permits(peer) {
                                continue;
                            }
                            if socket.set_nonblocking(false).is_err()
                                || socket
                                    .set_read_timeout(Some(Duration::from_millis(450)))
                                    .is_err()
                                || socket
                                    .set_write_timeout(Some(Duration::from_millis(700)))
                                    .is_err()
                            {
                                continue;
                            }
                            let req = request(&mut socket, &host, &path, until);
                            if !active() {
                                break;
                            }
                            match req {
                                Some(Request::Page) => {
                                    reply(&mut socket, "200 OK", "text/html", &page(lang))
                                }
                                Some(Request::Answer(value)) => {
                                    if send.try_send(value).is_ok() {
                                        reply(&mut socket, "200 OK", "text/plain", "accepted");
                                    }
                                    break;
                                }
                                None => {
                                    reply(&mut socket, "404 Not Found", "text/plain", "Unavailable")
                                }
                            }
                        }
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => std::thread::sleep(WAIT),
                        Err(_) => break,
                    }
                }
            })?;
        Ok((Self { stop, answer }, url))
    }
}

enum Request {
    Page,
    Answer(String),
}
fn reply(s: &mut TcpStream, status: &str, kind: &str, body: &str) {
    let _=write!(s,"HTTP/1.1 {status}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Frame-Options: DENY\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: frame-ancestors 'none'; base-uri 'none'; form-action 'none'; object-src 'none'\r\nConnection: close\r\n\r\n{body}",body.len());
}

// Only support one bounded request per connection. Never serve files, redirects,
// user-supplied content, account information or playback commands.
fn request(s: &mut TcpStream, host: &str, path: &str, until: Instant) -> Option<Request> {
    let deadline = until.min(Instant::now() + Duration::from_secs(2));
    let mut bytes = [0u8; 12288];
    let mut n = 0;
    let end = loop {
        if Instant::now() >= deadline || n >= 8192 {
            return None;
        }
        let got = s.read(&mut bytes[n..]).ok()?;
        if got == 0 {
            return None;
        }
        n += got;
        if let Some(i) = bytes[..n].windows(4).position(|v| v == b"\r\n\r\n") {
            if i >= 8192 {
                return None;
            }
            break i + 4;
        }
    };
    let mut lines = std::str::from_utf8(&bytes[..end - 4]).ok()?.split("\r\n");
    let first = lines.next()?;
    let page = first == format!("GET {path} HTTP/1.1");
    if !page && first != format!("POST {path}complete HTTP/1.1") {
        return None;
    }
    let mut headers = std::collections::HashMap::new();
    for line in lines {
        let (key, val) = line.split_once(':')?;
        if key.is_empty()
            || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || headers
                .insert(key.to_ascii_lowercase(), val.trim())
                .is_some()
        {
            return None;
        }
    }
    if headers.get("host").copied() != Some(host) || headers.contains_key("transfer-encoding") {
        return None;
    }
    if page {
        return Some(Request::Page);
    }
    if *headers.get("origin")? != format!("http://{host}")
        || !headers
            .get("content-type")?
            .eq_ignore_ascii_case("application/json")
    {
        return None;
    }
    let len = headers.get("content-length")?.parse::<usize>().ok()?;
    if !(1..=4096).contains(&len) || end + len > bytes.len() || n > end + len {
        return None;
    }
    while n < end + len {
        if Instant::now() >= deadline {
            return None;
        }
        let got = s.read(&mut bytes[n..end + len]).ok()?;
        if got == 0 {
            return None;
        }
        n += got;
    }
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Answer {
        validate: String,
    }
    let data: Answer = serde_json::from_slice(&bytes[end..n]).ok()?;
    if !(16..=2048).contains(&data.validate.len())
        || !data.validate.bytes().all(|b| b.is_ascii_graphic())
    {
        return None;
    }
    Some(Request::Answer(data.validate))
}
