//! NetEase artwork. Only local cache names reach QML. Full-size artwork is
//! fetched by the existing Now Playing thread. Thumbnails never hold up a page.
use super::api::{self, private_write, valid_id};
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

type Pictures = BTreeMap<String, String>;

fn sized(raw: &str, px: u32) -> Option<String> {
    if raw.len() > 512 {
        return None;
    }
    let mut u = url::Url::parse(raw).ok()?;
    let shard = u
        .host_str()?
        .strip_suffix(".music.126.net")?
        .strip_prefix('p')?;
    let path = u.path().to_ascii_lowercase();
    if shard.is_empty()
        || !shard.bytes().all(|b| b.is_ascii_digit())
        || !matches!(u.scheme(), "http" | "https")
        || u.port().is_some()
        || !u.username().is_empty()
        || u.password().is_some()
        || ![".jpg", ".jpeg", ".png"].iter().any(|s| path.ends_with(s))
    {
        return None;
    }
    u.set_scheme("https").ok()?;
    u.set_query(Some(&format!("param={px}y{px}")));
    u.set_fragment(None);
    Some(u.to_string())
}

// Bound the catalog cache independently of the 8 MiB shared image budget.
static KNOWN: Mutex<VecDeque<(String, String)>> = Mutex::new(VecDeque::new());
fn remember(id: &str, raw: &str) {
    let Some(url) = sized(raw, 480) else { return };
    let mut items = KNOWN.lock().unwrap();
    items.retain(|(key, _)| key != id);
    items.push_front((id.to_owned(), url));
    items.truncate(100);
}
fn lookup(id: &str) -> Option<String> {
    KNOWN
        .lock()
        .unwrap()
        .iter()
        .find(|(k, _)| k == id)
        .map(|(_, v)| v.clone())
}

fn source_urls(rows: &mut [Value], is_playlist: bool) -> Pictures {
    let mut urls = Pictures::new();
    for row in rows {
        let cover = row.as_object_mut().and_then(|o| o.remove("cover"));
        let Some(id) = row["id"].as_str().filter(|s| valid_id(s)) else {
            continue;
        };
        if let Some(src) = cover
            .as_ref()
            .and_then(Value::as_str)
            .and_then(|u| sized(u, 480))
        {
            if !is_playlist {
                remember(id, &src);
            }
            urls.insert(id.to_owned(), src);
        } else if !is_playlist {
            urls.insert(id.to_owned(), lookup(id).unwrap_or_default());
        }
    }
    urls
}

fn fill_missing(urls: &mut Pictures) {
    let missing: Vec<_> = urls
        .iter()
        .filter(|(_, v)| v.is_empty())
        .map(|(k, _)| k.clone())
        .collect();
    if missing.is_empty() {
        return;
    }
    // One anonymous metadata request per page, independent of the account worker.
    if let Ok(mut detail) = api::album_details(&missing) {
        if let Some(rows) = detail["rows"].as_array_mut() {
            for (id, url) in source_urls(rows, false) {
                if let Some(slot) = urls.get_mut(&id) {
                    if slot.is_empty() {
                        *slot = url;
                    }
                }
            }
        }
    }
}

fn picture(ui: &Path, raw: &str, px: u32) -> Option<PathBuf> {
    static CDN: OnceLock<ureq::Agent> = OnceLock::new();
    let url = sized(raw, px)?;
    let local = ui
        .join("art")
        .join(format!("ncm-{}.jpg", crate::serve::hash(&url)));
    if local.is_file() {
        return Some(local);
    }
    let agent = CDN.get_or_init(|| {
        ureq::AgentBuilder::new()
            .redirects(0)
            .timeout_connect(Duration::from_secs(3))
            .timeout(Duration::from_secs(6))
            .max_idle_connections(2)
            .build()
    });
    let r = agent
        .get(&url)
        .set("Referer", "https://music.163.com/")
        .set("Accept", "image/jpeg,image/png")
        .call()
        .ok()?;
    if r.status() != 200 {
        return None;
    }
    let max = if px <= 120 { 128 * 1024 } else { 768 * 1024 };
    let size = r
        .header("Content-Length")
        .and_then(|s| s.parse::<u64>().ok());
    if size.is_some_and(|n| n > max) {
        return None;
    }
    let mut data = Vec::new();
    r.into_reader().take(max + 1).read_to_end(&mut data).ok()?;
    let jpeg = data.starts_with(&[0xff, 0xd8, 0xff]) && data.ends_with(&[0xff, 0xd9]);
    let png = data.starts_with(b"\x89PNG\r\n\x1a\n") && data.ends_with(b"IEND\xaeB\x60\x82");
    if !(jpeg || png)
        || data.len() < 64
        || data.len() as u64 > max
        || size.is_some_and(|n| n != data.len() as u64)
    {
        return None;
    }
    private_write(&local, &data).ok()?;
    Some(local)
}

pub(crate) fn current(ui: &Path, id: &str) -> Option<PathBuf> {
    if !valid_id(id) {
        return None;
    }
    let src = lookup(id).or_else(|| {
        let mut urls = Pictures::from([(id.to_owned(), String::new())]);
        fill_missing(&mut urls);
        urls.remove(id)
    })?;
    picture(ui, &src, 480).or_else(|| {
        let small = ui.join("art").join(format!(
            "ncm-{}.jpg",
            crate::serve::hash(&sized(&src, 120)?)
        ));
        small.is_file().then_some(small)
    })
}

struct Job {
    request: String,
    path: PathBuf,
    ids: Vec<String>,
    urls: Pictures,
}
#[derive(Default)]
struct Work {
    active: String,
    pending: Option<Job>,
}
pub(super) struct Loader {
    work: Arc<Mutex<Work>>,
    wake: mpsc::SyncSender<()>,
    ui: PathBuf,
}
impl Loader {
    pub fn new(ui: &Path) -> Self {
        let work = Arc::new(Mutex::new(Work::default()));
        let (wake, wait) = mpsc::sync_channel(1);
        let shared = work.clone();
        let dir = ui.to_owned();
        let _ = std::thread::Builder::new()
            .name("ncm-art".into())
            .stack_size(1024 * 1024)
            .spawn(move || {
                while wait.recv().is_ok() {
                    let job = shared.lock().unwrap().pending.take();
                    if let Some(mut job) = job {
                        let time = Instant::now();
                        fill_missing(&mut job.urls);
                        let mut files = Pictures::new();
                        for (i, id) in job.ids.iter().enumerate() {
                            if shared.lock().unwrap().active != job.request {
                                break;
                            }
                            if let Some(file) =
                                job.urls.get(id).and_then(|url| picture(&dir, url, 120))
                            {
                                if let Some(name) = file.file_name().and_then(|n| n.to_str()) {
                                    files.insert(id.to_owned(), name.to_owned());
                                }
                            }
                            let last =
                                i + 1 == job.ids.len() || time.elapsed() > Duration::from_secs(22);
                            if i == 0 || i % 3 == 2 || last {
                                let msg = json!({"request":job.request,"images":files,"done":last});
                                let state = shared.lock().unwrap();
                                if state.active != job.request {
                                    break;
                                }
                                let _ = private_write(&job.path, msg.to_string().as_bytes());
                            }
                            if last {
                                break;
                            }
                        }
                        crate::serve::prune_art(&dir);
                    }
                }
            });
        Self {
            work,
            wake,
            ui: ui.to_owned(),
        }
    }
    fn path(&self, slot: u64) -> PathBuf {
        self.ui.join(format!("netease-art-{slot}.json"))
    }
    pub fn page(&self, reply: &mut Value, slot: u64) {
        let playlists = reply["kind"] == "playlists";
        let Some(rows) = reply["rows"].as_array_mut() else {
            return;
        };
        let urls = source_urls(rows, playlists);
        if urls.is_empty() {
            return;
        }
        let ids = rows
            .iter()
            .filter_map(|v| v["id"].as_str().map(str::to_owned))
            .collect();
        let request = reply["request"].as_str().unwrap_or("").to_owned();
        let mut state = self.work.lock().unwrap();
        state.active = request.clone();
        state.pending = Some(Job {
            request,
            path: self.path(slot),
            ids,
            urls,
        });
        if !matches!(
            self.wake.try_send(()),
            Err(mpsc::TrySendError::Disconnected(_))
        ) {
            reply["covers"] = json!(true);
        }
    }
    pub fn clear(&self) {
        *self.work.lock().unwrap() = Work::default();
        KNOWN.lock().unwrap().clear();
        for i in 0..8 {
            let _ = std::fs::remove_file(self.path(i));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_use_only_fixed_size_anonymous_cdn_urls() {
        assert_eq!(
            sized("http://p1.music.126.net/alb/a.jpg?foo=1#x", 120).as_deref(),
            Some("https://p1.music.126.net/alb/a.jpg?param=120y120")
        );
        for url in [
            "https://p1.music.126.net.invalid/a.jpg",
            "https://x.music.126.net/a.png",
            "https://p2.music.126.net:9090/a.jpg",
            "https://other@p1.music.126.net/a.jpg",
            "https://p1.music.126.net/a.html",
            "file:///tmp/test.jpg",
        ] {
            assert!(sized(url, 480).is_none());
        }
    }

    #[test]
    fn playlist_art_stays_separate_from_album_art_and_off_the_queue() {
        let id = "4500432";
        let mut songs = [json!({"id":id,"cover":"https://p2.music.126.net/record.jpg"})];
        let covers = source_urls(&mut songs, false);
        assert_eq!(
            covers[id],
            "https://p2.music.126.net/record.jpg?param=480y480"
        );
        assert!(songs[0].get("cover").is_none());
        let mut lists = [
            json!({"id":id,"cover":"https://p2.music.126.net/list.png"}),
            json!({"id":"71","cover":"https://invalid.example/cover.jpg"}),
        ];
        let playlists = source_urls(&mut lists, true);
        assert_eq!(playlists.len(), 1);
        assert_ne!(playlists[id], covers[id]);
        assert!(lists.iter().all(|v| v.get("cover").is_none()));
        assert_eq!(source_urls(&mut songs, false), covers);
        assert!(source_urls(&mut lists, true).is_empty());
    }
}
