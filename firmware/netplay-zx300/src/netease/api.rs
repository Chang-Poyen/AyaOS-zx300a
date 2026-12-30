//! NetEase request/response port of zx300-remix's cloud-music worker.
//! This module only calls the first-party API. Audio goes to Nextman's existing
//! player. Never forward the account session to a CDN or a redirect.
use super::quality::{self, Level, Preference, Source};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

type Credentials = BTreeMap<String, String>;
pub type Result<T> = std::result::Result<T, String>;
const URL: &str = "https://music.163.com";
const LIMIT: u64 = 2 * 1024 * 1024;
const WINDOW: usize = 20;
const RADAR: &str = "3136952023";
const NEED_LOGIN: &str = "請先掃碼登入網易雲音樂";
const DENIED: &str = "此帳號或地區目前無法播放完整歌曲";
const INVALID: &str = "網易雲回應格式不符";

pub fn private_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SERIAL: AtomicUsize = AtomicUsize::new(0);
    let tmp = path.with_extension(format!(
        "tmp.{}.{}",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&tmp)?;
    if let Err(e) = f.write_all(bytes).and_then(|_| std::fs::rename(&tmp, path)) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

fn session_path() -> PathBuf {
    std::env::var_os("NETPLAY_NCM_SESSION")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/data/sony-peq/runtime/netease.session"))
}
fn valid_cookie(k: &str, v: &str) -> bool {
    matches!(
        k,
        "MUSIC_U" | "MUSIC_A" | "__csrf" | "NMTID" | "MUSIC_R_T" | "__remember_me"
    ) && v.len() <= 4096
        && v.bytes().all(|b| b.is_ascii_graphic() && b != b';')
}
pub(super) fn private_read(path: &Path, max: u64) -> Option<Vec<u8>> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let f = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .ok()?;
    let m = f.metadata().ok()?;
    if !m.is_file()
        || m.len() > max
        || m.mode() & 0o077 != 0
        || m.uid() != unsafe { libc::geteuid() }
    {
        return None;
    }
    let mut data = Vec::with_capacity(m.len() as usize);
    f.take(max + 1).read_to_end(&mut data).ok()?;
    (data.len() as u64 <= max).then_some(data)
}
fn read_session(path: &Path) -> Credentials {
    private_read(path, 16384)
        .and_then(|data| serde_json::from_slice::<Credentials>(&data).ok())
        .filter(|c| c.iter().all(|(k, v)| valid_cookie(k, v)))
        .unwrap_or_default()
}
fn receive_cookie(c: &mut Credentials, line: &str) {
    if let Some((k, v)) = line
        .split(';')
        .next()
        .and_then(|s| s.trim().split_once('='))
    {
        if !valid_cookie(k, v) {
            return;
        }
        if v.is_empty()
            || line
                .split(';')
                .any(|p| p.trim().eq_ignore_ascii_case("max-age=0"))
        {
            c.remove(k);
        } else {
            c.insert(k.to_owned(), v.to_owned());
        }
    }
}

pub trait Transport {
    fn query(&mut self, path: &str, post: Option<&str>, session: &mut Credentials)
        -> Result<Value>;
}

pub struct Https(ureq::Agent);
impl Https {
    pub fn new() -> Self {
        Self(
            ureq::AgentBuilder::new()
                .redirects(0)
                .timeout_connect(Duration::from_secs(5))
                .timeout(Duration::from_secs(15))
                .max_idle_connections(1)
                .build(),
        )
    }
}

impl Transport for Https {
    fn query(
        &mut self,
        path: &str,
        post: Option<&str>,
        session: &mut Credentials,
    ) -> Result<Value> {
        if !path.starts_with("/api/") && !(path == quality::V1 && post.is_some()) {
            return Err(INVALID.into());
        }
        let headers = session
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ");
        let mut req = self
            .0
            .request(
                if post.is_some() { "POST" } else { "GET" },
                &format!("{URL}{path}"),
            )
            .set("Referer", "https://music.163.com/")
            .set("Accept", "application/json")
            .set("User-Agent", "Nextman/ZX300 NetEase");
        if !headers.is_empty() {
            req = req.set("Cookie", &headers);
        }
        let resp = if let Some(body) = post {
            req.set("Content-Type", "application/x-www-form-urlencoded")
                .send_bytes(body.as_bytes())
        } else {
            req.call()
        };
        let resp = resp.map_err(|e| match e {
            ureq::Error::Status(401, _) => NEED_LOGIN.to_string(),
            ureq::Error::Status(429, _) => "請求太頻繁，稍後再試".into(),
            ureq::Error::Status(n, _) => format!("網易雲回應 HTTP {n}"),
            _ => "無法連線至網易雲，請檢查 Wi-Fi 和系統時間".into(),
        })?;
        if resp.status() != 200 {
            return Err("網易雲要求重新導向，已停止連線".into());
        }
        let updates: Vec<String> = resp
            .all("Set-Cookie")
            .into_iter()
            .map(String::from)
            .collect();
        let mut buf = Vec::new();
        resp.into_reader()
            .take(LIMIT + 1)
            .read_to_end(&mut buf)
            .map_err(|_| INVALID.to_owned())?;
        if buf.len() as u64 > LIMIT {
            return Err("清單過大，請選其他歌單".into());
        }
        let data: Value = serde_json::from_slice(&buf).map_err(|_| INVALID.to_owned())?;
        for cookie in updates {
            receive_cookie(session, &cookie)
        }
        Ok(data)
    }
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 18
        && !id.starts_with('0')
        && id.bytes().all(|b| b.is_ascii_digit())
}
fn id(n: &Value) -> Result<String> {
    let s = match n.as_u64() {
        Some(x) => x.to_string(),
        None => n.as_str().unwrap_or("").to_owned(),
    };
    if valid_id(&s) {
        Ok(s)
    } else {
        Err(INVALID.into())
    }
}
fn encode(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}
fn field(v: &Value) -> String {
    v.as_str()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control())
        .take(128)
        .collect()
}
fn check(v: Value) -> Result<Value> {
    match v["code"].as_i64() {
        Some(200) => Ok(v),
        Some(301 | 302 | 401) => Err(NEED_LOGIN.into()),
        Some(8821 | 8830) => Err("網易雲要求額外驗證，請先在官方 App 完成驗證".into()),
        Some(n) => Err(format!("網易雲服務回應 {n}")),
        None => Err(INVALID.into()),
    }
}
fn offset(s: &str) -> Result<usize> {
    let n = s.parse::<usize>().map_err(|_| "頁碼錯誤")?;
    if n > 100000 || n % WINDOW != 0 {
        return Err("頁碼錯誤".into());
    }
    Ok(n)
}
fn page(rows: Vec<Value>, start: usize, total: usize) -> Value {
    json!({"rows":rows,"offset":start,"total":total})
}
// The catalog separates the original name from tns/transNames and aliases.
// Preserve the provider's title, script and version suffixes in all languages.
fn row(song: &Value) -> Option<Value> {
    let artists = song["ar"].as_array().or_else(|| song["artists"].as_array());
    let a: String = artists
        .map(|ar| {
            ar.iter()
                .take(4)
                .map(|v| field(&v["name"]))
                .collect::<Vec<_>>()
                .join(" / ")
        })
        .unwrap_or_default()
        .chars()
        .take(128)
        .collect();
    let title = field(&song["name"]);
    if title.is_empty() {
        return None;
    }
    let ms = song["dt"]
        .as_u64()
        .or_else(|| song["duration"].as_u64())
        .unwrap_or(0);
    let state = song["st"]
        .as_i64()
        .or_else(|| song["status"].as_i64())
        .unwrap_or(0);
    let tag = if state < 0 || song["resourceState"] == false {
        "無資源"
    } else {
        match song["fee"].as_i64() {
            Some(0 | 8) => "免費聽",
            Some(1) => "VIP",
            Some(4) => "付費",
            _ => "",
        }
    };
    let album = field(&song["al"]["name"]);
    let album = if album.is_empty() {
        field(&song["album"]["name"])
    } else {
        album
    };
    // Leave room in the bounded 20-song command for long Unicode titles.
    let album: String = album.chars().take(96).collect();
    let cover = song["al"]["picUrl"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| song["album"]["picUrl"].as_str())
        .unwrap_or_default();
    Some(
        json!({"id":id(&song["id"]).ok()?,"name":title,"artist":a,"duration":ms,
        "tag":tag,"album":album,"cover":cover}),
    )
}
fn rows(songs: &Value) -> Result<Vec<Value>> {
    Ok(songs
        .as_array()
        .ok_or(INVALID)?
        .iter()
        .take(WINDOW)
        .filter_map(row)
        .collect())
}

// Keep QR login separate from the active session until the user confirms it.
const LOGIN_LIMIT: Duration = Duration::from_secs(180);
struct Pending {
    requires_verification: bool,
    portal: Option<super::verification::Portal>,
    key: String,
    since: Instant,
    cookies: Credentials,
}
pub struct Client<T: Transport> {
    pub(super) language: &'static str,
    http: T,
    session: Credentials,
    path: PathBuf,
    login: Option<Pending>,
}
impl<T: Transport> Client<T> {
    pub fn new(http: T, path: PathBuf) -> Self {
        Self {
            http,
            language: "en",
            session: read_session(&path),
            path,
            login: None,
        }
    }
    fn get(&mut self, path: &str) -> Result<Value> {
        check(self.http.query(path, None, &mut self.session)?)
    }
    fn resolve(&mut self, song_id: &str) -> Result<(String, String, Source)> {
        if !valid_id(song_id) {
            return Err("無效的歌曲編號".into());
        }
        let preference = Preference::load(&self.path);
        let data = if preference.level == Level::Default {
            self.get(&format!(
                "/api/song/enhance/player/url?ids=%5B{song_id}%5D&br=128000"
            ))?
        } else {
            let form = quality::request(song_id, preference.level)?;
            check(
                self.http
                    .query(quality::V1, Some(&form), &mut self.session)?,
            )?
        };
        let (url, mime) = playable(song_id, &data)?;
        Ok((url, mime, Source::new(preference, &data["data"][0])))
    }
    fn profile(&mut self) -> Result<(String, String)> {
        if !self.signed_in() {
            return Err(NEED_LOGIN.into());
        }
        let data = self.get("/api/w/nuser/account/get")?;
        let p = &data["profile"];
        Ok((
            id(&p["userId"]).map_err(|_| NEED_LOGIN)?,
            field(&p["nickname"]),
        ))
    }
    fn login(&mut self) -> Result<Value> {
        self.login = None;
        let mut cookies = Credentials::new();
        let obj = check(
            self.http
                .query("/api/login/qrcode/unikey?type=3", None, &mut cookies)?,
        )?;
        let key = obj["unikey"]
            .as_str()
            .or_else(|| obj["data"]["unikey"].as_str())
            .ok_or(INVALID)?;
        if !(9..160).contains(&key.len())
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(INVALID.into());
        }
        let qr = Self::qr_body(&format!("{URL}/login?codekey={key}"), 801)?;
        self.login = Some(Pending {
            key: key.to_owned(),
            since: Instant::now(),
            cookies,
            requires_verification: false,
            portal: None,
        });
        Ok(qr)
    }
    fn qr_body(url: &str, state: i64) -> Result<Value> {
        let qr = qrcodegen::QrCode::encode_text(url, qrcodegen::QrCodeEcc::Medium)
            .map_err(|_| INVALID)?;
        let mut pixels = String::new();
        for y in 0..qr.size() {
            for x in 0..qr.size() {
                pixels.push(if qr.get_module(x, y) { '1' } else { '0' })
            }
        }
        Ok(json!({"qr":pixels,"qrSize":qr.size(),"loginState":state}))
    }
    fn start_verification(&mut self) -> Result<Value> {
        let pending = self.login.as_mut().ok_or("請重新取得登入碼")?;
        if !pending.requires_verification {
            return Err("尚未收到安全驗證要求".into());
        }
        if pending.since.elapsed() >= LOGIN_LIMIT {
            self.login = None;
            return Ok(json!({"loginState":800}));
        }
        pending.portal = None;
        let (portal, url) = super::verification::Portal::start(pending.since + LOGIN_LIMIT, self.language)?;
        let mut qr = Self::qr_body(&url, 8821)?;
        qr["remaining"] = json!(LOGIN_LIMIT
            .saturating_sub(pending.since.elapsed())
            .as_secs());
        pending.portal = Some(portal);
        Ok(qr)
    }
    fn poll_login(&mut self) -> Result<Value> {
        let mut pending = self.login.take().ok_or("請重新取得登入碼")?;
        if pending.since.elapsed() >= LOGIN_LIMIT {
            return Ok(json!({"loginState":800}));
        }
        let mut path = format!("/api/login/qrcode/client/login?type=3&key={}", pending.key);
        if pending.requires_verification {
            let answer = match pending.portal.as_ref().map(|p| p.take()) {
                Some(Ok(Some(answer))) => answer,
                Some(Ok(None)) => {
                    let remaining = LOGIN_LIMIT
                        .saturating_sub(pending.since.elapsed())
                        .as_secs();
                    self.login = Some(pending);
                    return Ok(json!({"loginState":8821,"waiting":true,"remaining":remaining}));
                }
                _ => {
                    pending.portal = None;
                    self.login = Some(pending);
                    return Ok(json!({"loginState":8821,"retry":true}));
                }
            };
            pending.portal = None;
            pending.requires_verification = false;
            path.push_str("&secureCaptcha=");
            path.push_str(&encode(&answer));
        }
        let submitted = path.contains("&secureCaptcha=");
        let data = match self.http.query(&path, None, &mut pending.cookies) {
            Ok(v) => v,
            Err(e) => {
                // Do not resend a completed challenge, including after transport errors.
                if submitted {
                    return Err("驗證回覆未確認，請重新掃碼登入".into());
                }
                self.login = Some(pending);
                return Err(e);
            }
        };
        let code = data["code"].as_i64().ok_or(INVALID)?;
        match code {
            801 | 802 => self.login = Some(pending),
            803 => {
                if !pending
                    .cookies
                    .get("MUSIC_U")
                    .is_some_and(|s| !s.is_empty())
                {
                    return Err("登入未完成，請重新掃碼".into());
                }
                let data = serde_json::to_vec(&pending.cookies).map_err(|_| INVALID)?;
                private_write(&self.path, &data).map_err(|_| "無法儲存登入狀態")?;
                self.session = pending.cookies;
            }
            8821 => {
                pending.requires_verification = true;
                self.login = Some(pending);
                return Ok(json!({"loginState":8821,"retry":submitted}));
            }
            800 | 8830 => {}
            _ => return Err(format!("登入失敗 {code}")),
        }
        Ok(json!({"loginState":code}))
    }
    fn details(&mut self, ids: &Value, start: usize) -> Result<Value> {
        let ids = ids.as_array().ok_or(INVALID)?;
        let selected: Vec<Value> = ids
            .iter()
            .skip(start)
            .take(WINDOW)
            .filter_map(|x| id(x.get("id").unwrap_or(x)).ok())
            .map(|x| json!({"id":x.parse::<u64>().unwrap()}))
            .collect();
        if selected.is_empty() {
            return Ok(page(vec![], start, ids.len()));
        }
        let url = format!(
            "/api/v3/song/detail?c={}",
            encode(&json!(selected).to_string())
        );
        let songs = self.get(&url)?;
        Ok(page(rows(&songs["songs"])?, start, ids.len()))
    }
    fn playlist(&mut self, playlist: &str, start: usize) -> Result<Value> {
        if !valid_id(playlist) {
            return Err("歌單編號錯誤".into());
        }
        let data = self.get(&format!("/api/v6/playlist/detail?id={playlist}&n=0&s=0"))?;
        self.details(&data["playlist"]["trackIds"], start)
    }
    fn daily(&mut self, start: usize) -> Result<Value> {
        let obj = check(self.http.query(
            "/api/v3/discovery/recommend/songs",
            Some(""),
            &mut self.session,
        )?)?;
        let list = &obj["data"]["dailySongs"];
        if start == 0 && (obj["data"].is_null() || list.as_array().is_some_and(Vec::is_empty)) {
            let mut p = self.playlist(RADAR, 0)?;
            p["fallback"] = json!(RADAR);
            return Ok(p);
        }
        let all = list.as_array().ok_or(INVALID)?;
        Ok(page(
            all.iter()
                .skip(start)
                .take(WINDOW)
                .filter_map(row)
                .collect(),
            start,
            all.len(),
        ))
    }
    pub fn signed_in(&self) -> bool {
        self.session.get("MUSIC_U").is_some_and(|v| !v.is_empty())
    }
    pub fn action(&mut self, cmd: &str, arg: &str) -> Result<Value> {
        if arg.len() > 256 || arg.chars().any(char::is_control) {
            return Err("參數錯誤".into());
        }
        match cmd {
            "open" | "quality" => Preference::edit(&self.path, cmd, arg),
            "login" => self.login(),
            "login-poll" => self.poll_login(),
            "login-verify" => self.start_verification(),
            "cancel-login" => {
                self.login = None;
                Ok(json!({}))
            }
            "logout" => {
                self.login = None;
                match std::fs::remove_file(&self.path) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                        Err("無法刪除登入狀態".into())
                    }
                    _ => {
                        self.session.clear();
                        Ok(json!({}))
                    }
                }
            }
            "account" => {
                let (_, nick) = self.profile()?;
                Ok(json!({"nickname":nick}))
            }
            "search" if !arg.trim().is_empty() => {
                let v = self.get(&format!(
                    "/api/search/get/web?s={}&type=1&limit=20&offset=0",
                    encode(arg.trim())
                ))?;
                let list = if v["result"]["songCount"] == 0 {
                    vec![]
                } else {
                    rows(&v["result"]["songs"])?
                };
                let count = list.len();
                Ok(page(list, 0, count))
            }
            "playlist" => {
                let (pl, o) = arg.split_once(':').ok_or("歌單參數錯誤")?;
                self.playlist(pl, offset(o)?)
            }
            "daily" => {
                let o = offset(arg)?;
                self.profile()?;
                self.daily(o)
            }
            "liked" if valid_id(arg) => {
                let (uid, _) = self.profile()?;
                let v = self.get(&format!("/api/song/like/get?uid={uid}"))?;
                let number = arg.parse::<u64>().map_err(|_| INVALID)?;
                let liked = v["ids"]
                    .as_array()
                    .ok_or(INVALID)?
                    .iter()
                    .any(|n| n.as_u64() == Some(number) || n.as_str() == Some(arg));
                Ok(json!({"liked":liked}))
            }
            "like" | "unlike" if valid_id(arg) => {
                self.profile()?;
                let liked = cmd == "like";
                self.get(&format!(
                    "/api/radio/like?alg=itembased&trackId={arg}&like={liked}&time=3"
                ))?;
                Ok(json!({"liked":liked}))
            }
            "favorites" => {
                let start = offset(arg)?;
                let (uid, _) = self.profile()?;
                let v = self.get(&format!("/api/song/like/get?uid={uid}"))?;
                self.details(&v["ids"], start)
            }
            "playlists" => {
                let start = offset(arg)?;
                let (uid, _) = self.profile()?;
                let v = self.get(&format!(
                    "/api/user/playlist?uid={uid}&limit=20&offset={start}"
                ))?;
                let list = v["playlist"].as_array().ok_or(INVALID)?;
                let items=list.iter().take(WINDOW).filter_map(|p|{
                    Some(json!({"id":id(&p["id"]).ok()?,"name":field(&p["name"]),
                         "artist":super::strings::song_count(self.language, p["trackCount"].as_u64().unwrap_or(0)), "playlist":true,"cover":p["coverImgUrl"]}))
                }).collect();
                Ok(page(
                    items,
                    start,
                    start + list.len() + usize::from(v["more"] == true),
                ))
            }
            "lyrics" if valid_id(arg) => {
                let v = self.get(&format!("/api/song/lyric?id={arg}&lv=-1&kv=-1&tv=-1"))?;
                let text = v["lrc"]["lyric"]
                    .as_str()
                    .filter(|s| !s.is_empty() && s.len() < 64000)
                    .ok_or("沒有歌詞")?;
                Ok(json!({"text":text}))
            }
            _ => Err("不支援的網易雲指令".into()),
        }
    }
}

pub(super) fn album_details(ids: &[String]) -> Result<Value> {
    let mut anonymous = Client {
        language: "en",
        http: Https::new(),
        session: Credentials::new(),
        path: PathBuf::new(),
        login: None,
    };
    anonymous.details(&json!(ids), 0)
}

pub fn client() -> Client<Https> {
    Client::new(Https::new(), session_path())
}

// Resolve only at playback time. Signed addresses are never persisted or exposed in UI state.
pub fn resolve(song_id: &str) -> Result<(String, String, Source)> {
    client().resolve(song_id)
}
fn playable(song_id: &str, data: &Value) -> Result<(String, String)> {
    let track = &data["data"][0];
    if track["code"] != 200
        || id(&track["id"])? != song_id
        || !track["freeTrialInfo"].is_null()
        || track["trialMode"] == true
        || track["trialMode"].as_u64().is_some_and(|n| n != 0)
        || track["freeTimeTrialInfo"].is_object()
    {
        return Err(DENIED.into());
    }
    let mime = match track["type"]
        .as_str()
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("mp3") => "audio/mpeg",
        Some("flac") => "audio/flac",
        _ => return Err(DENIED.into()),
    };
    let mut url = url::Url::parse(track["url"].as_str().ok_or(DENIED)?).map_err(|_| DENIED)?;
    let host = url.host_str().ok_or(DENIED)?;
    if !(host.ends_with(".music.126.net") || host.ends_with(".music.163.com"))
        || !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return Err(DENIED.into());
    }
    url.set_scheme("https").map_err(|_| DENIED)?;
    Ok((url.to_string(), mime.to_string()))
}

#[cfg(test)]
mod tests {
    mod manual {
        include!("verification_tests.rs");
    }

    use super::*;
    use std::collections::VecDeque;
    struct Fixture {
        replies: VecDeque<Value>,
        paths: Vec<String>,
    }
    impl Transport for Fixture {
        fn query(&mut self, p: &str, post: Option<&str>, c: &mut Credentials) -> Result<Value> {
            if p == quality::V1 {
                let body = post.expect("v1 requires a form");
                assert!(body.starts_with("params=") && !body.contains("MUSIC_U"));
                assert!(body.len() > 39 && (body.len() - 7) % 32 == 0);
            }
            self.paths.push(format!(
                "{} {p}",
                if post.is_some() { "POST" } else { "GET" }
            ));
            let v = self.replies.pop_front().expect("unexpected API call");
            if v["code"] == 803 {
                receive_cookie(c, "MUSIC_U=mock-session; Path=/; Secure")
            }
            Ok(v)
        }
    }
    fn fixture(replies: Vec<Value>) -> Client<Fixture> {
        let p = std::env::temp_dir().join(format!(
            "nx-ncm-missing-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        Client::new(
            Fixture {
                replies: replies.into(),
                paths: vec![],
            },
            p,
        )
    }
    fn account() -> Value {
        json!({"code":200,"profile":{"userId":123,"nickname":"Test"}})
    }
    fn details() -> Value {
        json!({"code":200,"songs":[{"name":"First","id":100,"dt":9000,"fee":0,"ar":[{"name":"Test"}]},
                                                    {"name":"Second","id":101,"duration":20000,"fee":1}]})
    }
    #[test]
    fn catalog_uses_original_names_in_both_song_schemas() {
        let url = "http://p1.music.126.net/example/front.jpg";
        for input in [
            json!({"id":7, "name":"Skyline (Live)", "alias":["別名"],"transNames":["譯名"],
                   "artists":[{"name":"Aiko","trans":"譯名"}],
                   "album":{"name":"North (Remastered)","transName":"譯名","picUrl":url}}),
            json!({"id":7, "name":"Skyline (Live)", "alia":["別名"],"tns":["譯名"],
                   "ar":[{"name":"Aiko","tns":["譯名"]}],
                   "al":{"name":"North (Remastered)","tns":["譯名"],"picUrl":url}}),
        ] {
            let v = row(&input).unwrap();
            assert_eq!(v["name"], "Skyline (Live)");
            assert_eq!(v["artist"], "Aiko");
            assert_eq!(v["album"], "North (Remastered)");
            assert_eq!(v["cover"], url);
            assert!(!v.to_string().contains("譯名") && !v.to_string().contains("別名"));
        }
        for title in ["春の風", "夜裡的星星", "東京 (Live 2025)"] {
            let v = row(&json!({"id":8,"name":title,"tns":["譯名"]})).unwrap();
            assert_eq!(v["name"], title);
            assert_eq!(v["cover"], "");
        }
    }
    #[test]
    fn search_unicode_and_prices() {
        let mut c = fixture(vec![
            json!({"code":200,"result":{"songs":details()["songs"]}}),
        ]);
        let r = c.action("search", "測試 A & B").unwrap();
        assert!(c.http.paths[0].contains("s=%E6%B8%AC%E8%A9%A6%20A%20%26%20B&type=1"));
        assert_eq!(r["rows"][0]["duration"], 9000);
        assert_eq!(r["rows"][0]["tag"], "免費聽");
        assert_eq!(r["rows"][1]["tag"], "VIP");
        assert_eq!(r["rows"][1]["id"], "101");
    }
    #[test]
    fn empty_daily_and_real_radar_path() {
        let mut c = fixture(vec![
            account(),
            json!({"code":200,"data":null}),
            json!({"code":200,"playlist":{"trackIds":[{"id":100},{"id":101}]}}),
            details(),
        ]);
        receive_cookie(&mut c.session, "MUSIC_U=mock");
        let r = c.action("daily", "0").unwrap();
        assert_eq!(c.http.paths[1], "POST /api/v3/discovery/recommend/songs");
        assert!(c.http.paths[2].contains("id=3136952023&"));
        assert_eq!(r["fallback"], RADAR);
        assert_eq!(r["rows"][0]["id"], "100");
        assert_eq!(r["total"], 2);
    }
    #[test]
    fn daily_paged_and_does_not_hide_auth_errors() {
        let songs: Vec<Value> = (1..22).map(|n| json!({"id":n,"name":"Mock"})).collect();
        let mut c = fixture(vec![
            account(),
            json!({"code":200,"data":{"dailySongs":songs}}),
            account(),
            json!({"code":301}),
        ]);
        receive_cookie(&mut c.session, "MUSIC_U=mock");
        let r = c.action("daily", "20").unwrap();
        assert_eq!(r["rows"].as_array().unwrap().len(), 1);
        assert_eq!(r["rows"][0]["id"], "21");
        assert_eq!(c.action("daily", "0").unwrap_err(), NEED_LOGIN);
        assert_eq!(c.http.paths.len(), 4)
    }
    #[test]
    fn favorites_and_playlists() {
        let mut c = fixture(vec![
            account(),
            json!({"code":200,"ids":[100,101]}),
            details(),
            account(),
            json!({"code":200,"playlist":[{"id":52,"name":"Mock","trackCount":4}],"more":false}),
        ]);
        receive_cookie(&mut c.session, "MUSIC_U=mock");
        assert_eq!(c.action("favorites", "0").unwrap()["rows"][1]["artist"], "");
        assert_eq!(
            c.action("playlists", "0").unwrap()["rows"][0]["playlist"],
            true
        );
        assert!(c.http.paths[1].ends_with("?uid=123"));
    }
    #[test]
    fn likes_require_a_profile_and_a_separate_action() {
        let mut c = fixture(vec![
            account(),
            json!({"code":200, "ids":[42]}),
            account(),
            json!({"code":200}),
            account(),
            json!({"code":403}),
        ]);
        assert_eq!(c.action("like", "42").unwrap_err(), NEED_LOGIN);
        assert!(c.http.paths.is_empty());
        receive_cookie(&mut c.session, "MUSIC_U=mock");
        assert_eq!(c.action("liked", "42").unwrap()["liked"], true);
        assert_eq!(c.http.paths.len(), 2);
        assert_eq!(c.action("unlike", "42").unwrap()["liked"], false);
        assert!(c.http.paths[3].ends_with("trackId=42&like=false&time=3"));
        assert!(c.action("like", "42").is_err());
        assert!(c.http.paths[5].ends_with("trackId=42&like=true&time=3"));
    }
    #[test]
    fn validation_precedes_transport() {
        let mut c = fixture(vec![]);
        for (op, arg) in [
            ("playlist", "41:17"),
            ("lyrics", "../art"),
            ("like", "42&like=true"),
            ("search", " "),
            ("download", "1"),
            ("login-poll", ""),
            ("daily", "0"),
            ("playlist", "0:0"),
            ("search", "X\nY"),
        ] {
            assert!(c.action(op, arg).is_err(), "{op}");
        }
        assert!(c.http.paths.is_empty());
    }
    #[test]
    fn qr_lifecycle_cookie_is_private_and_logout_works_offline() {
        use std::os::unix::fs::PermissionsExt;
        let mut c = fixture(vec![
            json!({"code":200,"unikey":"AB_12345678"}),
            json!({"code":802}),
            json!({"code":803}),
            account(),
        ]);
        let qr = c.action("login", "").unwrap();
        let n = qr["qrSize"].as_u64().unwrap() as usize;
        assert!(n > 0 && qr["qr"].as_str().unwrap().len() == n * n);
        assert!(!qr.to_string().contains("AB_"));
        assert_eq!(c.action("login-poll", "").unwrap()["loginState"], 802);
        assert!(!c.signed_in());
        let r = c.action("login-poll", "").unwrap();
        assert!(c.signed_in() && !r.to_string().contains("mock-session"));
        assert_eq!(
            std::fs::metadata(&c.path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(read_session(&c.path)["MUSIC_U"], "mock-session");
        assert_eq!(c.action("account", "").unwrap()["nickname"], "Test");
        c.action("logout", "").unwrap();
        assert!(!c.path.exists() && !c.signed_in());
    }
    #[test]
    fn expired_or_cancelled_login_can_never_be_polled_again() {
        let mut c = fixture(vec![
            json!({"code":200,"unikey":"AB_12345678"}),
            json!({"code":200,"unikey":"BX_12345678"}),
            json!({"code":800}),
        ]);
        c.action("login", "").unwrap();
        c.action("cancel-login", "").unwrap();
        assert!(c.action("login-poll", "").is_err());
        c.action("login", "").unwrap();
        assert_eq!(c.action("login-poll", "").unwrap()["loginState"], 800);
        assert!(c.action("login-poll", "").is_err());
        assert!(!c.signed_in() && !c.path.exists());
    }
    #[test]
    fn rejected_login_does_not_authorize() {
        let mut c = fixture(vec![
            json!({"code":200,"unikey":"AB_12345678"}),
            json!({"code":8821}),
        ]);
        c.action("login", "").unwrap();
        assert_eq!(c.action("login-poll", "").unwrap()["loginState"], 8821);
        assert!(!c.signed_in() && !c.path.exists());
    }
    #[test]
    fn address_is_bound_to_grant_and_song() {
        // Synthetic data only. No HTTP call or audio access.
        let mut v = json!({"data":[{"id":12,"code":200,"freeTrialInfo":null,"type":"mp3",
                    "url":"http://mock.music.126.net/fixture"}]});
        assert_eq!(
            playable("12", &v).unwrap().0,
            "https://mock.music.126.net/fixture"
        );
        assert!(playable("13", &v).is_err());
        v["data"][0]["freeTrialInfo"] = json!({"start":0});
        assert!(playable("12", &v).is_err());
        v["data"][0]["freeTrialInfo"] = Value::Null;
        for url in [
            "https://untrusted.invalid/a",
            "file:///tmp/x",
            "https://mock.music.126.net.invalid/a",
            "http://127.0.0.1/",
        ] {
            v["data"][0]["url"] = json!(url);
            assert!(playable("12", &v).is_err())
        }
        v["data"][0]["code"] = json!(403);
        assert_eq!(playable("12", &v).unwrap_err(), DENIED);
    }
    #[test]
    fn quality_round_trip_and_granted_source_only() {
        let granted = json!({"code":200,"data":[{"id":11,"code":200,"type":"FLAC","level":"lossless",
            "br":890000,"url":"https://mock.music.126.net/synthetic"}]});
        let mut c = fixture(vec![
            granted.clone(),
            granted.clone(),
            granted.clone(),
            granted.clone(),
        ]);
        assert_eq!(c.action("open", "").unwrap()["quality"], "hires");
        assert!(c.action("quality", "bad").is_err());
        assert!(c.action("native-output", "on").is_err());
        assert!(c.http.paths.is_empty());
        for (i, level) in ["hires", "lossless", "exhigh", "default"]
            .into_iter()
            .enumerate()
        {
            assert_eq!(c.action("quality", level).unwrap()["quality"], level);
            let mut reopened = Client::new(
                Fixture {
                    replies: VecDeque::new(),
                    paths: vec![],
                },
                c.path.clone(),
            );
            assert_eq!(reopened.action("open", "").unwrap()["quality"], level);
            let (_, mime, source) = c.resolve("11").unwrap();
            assert_eq!(mime, "audio/flac");
            assert_eq!(source.level, "lossless");
            assert_eq!(json!(source.preference.level), level);
            if i == 3 {
                assert!(c.http.paths[i].ends_with("&br=128000"))
            } else {
                assert_eq!(c.http.paths[i], format!("POST {}", quality::V1))
            }
        }
        c.action("quality", "lossless").unwrap();
        c.action("logout", "").unwrap();
        assert_eq!(c.action("open", "").unwrap()["quality"], "lossless");
        let config = c.path.with_extension("quality");
        private_write(&config, b"bad config").unwrap();
        assert_eq!(c.action("open", "").unwrap()["quality"], "hires");
        std::fs::remove_file(config).unwrap();
    }
    #[test]
    fn quality_denial_never_retries_a_restricted_track() {
        let mut c = fixture(vec![
            json!({"code":401}),
            json!({"code":200,"data":[{
            "id":123,"code":200,"type":"flac","url":"https://mock.music.126.net/fixture",
            "freeTrialInfo":{"start":0}}]}),
        ]);
        assert_eq!(c.resolve("123").unwrap_err(), NEED_LOGIN);
        assert_eq!(c.resolve("123").unwrap_err(), DENIED);
        assert_eq!(c.http.paths.len(), 2);
    }
    #[test]
    #[ignore = "explicit online smoke test, public metadata only"]
    fn live_anonymous_catalog() {
        let mut c = Client {
            language: "en",
            http: Https::new(),
            session: Credentials::new(),
            path: PathBuf::new(),
            login: None,
        };
        let r = c.action("search", "Beethoven").unwrap();
        let n = r["rows"].as_array().unwrap().len();
        assert!(n > 0 && n <= 20);
        println!("anonymous metadata: {n} entries");
    }
}
