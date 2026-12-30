#[cfg(target_os = "linux")]
use std::io::Read; // Local, foreground-only broker. Does not execute at scan/boot or accept shell commands.
mod library;
use library::{atomic, read, Result as Outcome, Verified};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    env,
    fs::{self, File},
    io,
    os::unix::{
        fs::{DirBuilderExt, MetadataExt},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
struct Message {
    ticket: u32,
    op: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    hash: String,
    #[serde(default)]
    remember: bool,
    #[serde(default)]
    language: String,
    #[serde(default)]
    labels: bool,
}
impl Message {
    fn language(&self) -> &str {
        match self.language.as_str() {
            "zh-CN" | "zh-TW" | "ja" => &self.language,
            _ => "en",
        }
    }
}

type Approvals = BTreeMap<String, String>;
struct Broker {
    root: PathBuf,
    work: PathBuf,
    trust: PathBuf,
    checked: Option<(String, String, Instant)>,
    child: Option<Child>,
}
fn directory(p: &Path, uid: u32) -> io::Result<()> {
    match fs::DirBuilder::new().mode(0o700).create(p) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    let m = fs::symlink_metadata(p)?;
    if !m.is_dir() || m.uid() != uid || m.mode() & 0o077 != 0 {
        return Err(io::Error::other("unsafe runtime directory"));
    }
    Ok(())
}
fn paths() -> (PathBuf, PathBuf, PathBuf) {
    #[cfg(target_os = "linux")]
    {
        (
            "/contents_ext/NextmanApps".into(),
            "/tmp/aya-apps".into(),
            "/data/sony-peq/runtime/aya-approvals.json".into(),
        )
    }
    #[cfg(not(target_os = "linux"))]
    {
        let base = PathBuf::from(env::var_os("AYA_HOST_TEST").expect("Mac fixture directory"));
        (
            base.join("card"),
            base.join("room"),
            base.join("approval.json"),
        )
    }
}
fn text(path: &Path) -> String {
    read(path, 180)
        .ok()
        .and_then(|s| String::from_utf8(s).ok())
        .filter(|s| s.ends_with('\n'))
        .unwrap_or_default()
}
impl Broker {
    fn approvals(&self) -> Approvals {
        read(&self.trust, 65536)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    fn approve(&self, id: &str, hash: Option<&str>) -> Outcome<()> {
        let mut a = self.approvals();
        if let Some(h) = hash {
            a.insert(id.into(), h.into());
        } else {
            a.remove(id);
        }
        let bytes = serde_json::to_vec(&a).map_err(|_| "SAVE")?;
        if bytes.len() > 65536 {
            return Err("SAVE");
        }
        atomic(&self.trust, &bytes).map_err(|_| "SAVE")
    }
    fn spawn(&self, v: &Verified, m: &Message) -> Outcome<Child> {
        #[cfg(target_os = "linux")]
        let exe = {
            use std::os::fd::AsRawFd;
            PathBuf::from(format!("/proc/self/fd/{}", v.file.as_raw_fd()))
        };
        #[cfg(not(target_os = "linux"))]
        let exe = {
            let _ = &v.file;
            v.item.path.clone()
        };
        for name in ["command", "pulse", "frame.bmp", "info"] {
            let f = self.work.join(name);
            if f.exists() {
                fs::remove_file(f).map_err(|_| "ROOM")?;
            }
        }
        let mut cmd = Command::new(exe);
        cmd.current_dir(&self.work)
            .arg("--session")
            .arg(m.ticket.to_string())
            .env_clear()
            .env("AYA_APP_DIR", v.item.path.parent().ok_or("FILE")?)
            .env("AYA_APP_ID", &v.item.id)
            .env("AYA_LANG", m.language())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0);
        // Older panels only understand the one-line FRAME message.
        if m.labels {
            cmd.env("AYA_LABELS", "1");
        }
        #[cfg(target_os = "linux")]
        unsafe {
            cmd.pre_exec(|| {
                if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
                    || libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0) != 0
                    || libc::getppid() == 1
                {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        cmd.spawn().map_err(|e| {
            if e.kind() == io::ErrorKind::PermissionDenied {
                "DENIED"
            } else {
                "EXEC"
            }
        })
    }
    fn dispatch(&mut self, m: &Message) -> Outcome<Value> {
        match m.op.as_str() {
            "scan" => {
                self.checked = None;
                let (apps, skipped) = library::scan(&self.root)?;
                Ok(json!({"apps":apps,"skipped":skipped}))
            }
            "inspect" => {
                self.checked = None;
                let v = library::verify(&self.root, &m.id)?;
                let trusted = self.approvals().get(&m.id) == Some(&v.fingerprint);
                self.checked = Some((m.id.clone(), v.fingerprint.clone(), Instant::now()));
                Ok(json!({"app":v.item,"hash":v.fingerprint,"trusted":trusted}))
            }
            "forget" if library::id_ok(&m.id) => {
                self.approve(&m.id, None)?;
                Ok(json!({"forgot":true}))
            }
            "open" => {
                let (id, hash, at) = self.checked.take().ok_or("RECHECK")?;
                if id != m.id || hash != m.hash || at.elapsed() > Duration::from_secs(180) {
                    return Err("RECHECK");
                }
                let v = library::verify(&self.root, &id)?;
                if v.fingerprint != hash {
                    return Err("CHANGED");
                }
                if m.remember {
                    self.approve(&id, Some(&hash))?;
                }
                if let Some(code) = v.code {
                    return Ok(json!({"code":code}));
                }
                let child = self.spawn(&v, m)?;
                self.child = Some(child);
                Ok(json!({"native":true}))
            }
            _ => Err("INVALID"),
        }
    }
    fn watch_child(&mut self, token: u32) -> io::Result<()> {
        let Some(mut child) = self.child.take() else {
            return Ok(());
        };
        let pulse = self.work.join("pulse");
        let command = self.work.join("command");
        let info = self.work.join("info");
        let mut last = String::new();
        let mut seen = Instant::now();
        let tag = format!("{token} ");
        let stop = format!("STOP {token}\n");
        let mut stopping = None;
        let end = loop {
            if let Some(rc) = child.try_wait()? {
                break if rc.success() || stopping.is_some() {
                    format!("EXIT {token} 0\n")
                } else {
                    format!("ERROR {token} CHILD\n")
                };
            }
            let p = text(&pulse);
            if p.starts_with(&tag) && p != last {
                seen = Instant::now();
                last = p;
            }
            if text(&command) == stop && stopping.is_none() {
                stopping = Some(Instant::now());
            }
            let expired = seen.elapsed() > Duration::from_secs(15);
            if expired || stopping.is_some_and(|t| t.elapsed() > Duration::from_millis(420)) {
                unsafe {
                    libc::kill(-(child.id() as i32), libc::SIGKILL);
                }
                let _ = child.kill();
                let _ = child.wait();
                break if expired {
                    format!("ERROR {token} TIMEOUT\n")
                } else {
                    format!("EXIT {token} 0\n")
                };
            }
            sleep(Duration::from_millis(70));
        };
        let _ = fs::remove_file(self.work.join("frame.bmp"));
        atomic(&info, end.as_bytes())
    }
}
#[cfg(target_os = "linux")]
fn watch() -> io::Result<File> {
    use std::os::fd::FromRawFd;
    let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let f = unsafe { File::from_raw_fd(fd) };
    let rc = unsafe {
        libc::inotify_add_watch(
            fd,
            b".\0".as_ptr().cast(),
            libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO,
        )
    };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(f)
}
fn main() -> io::Result<()> {
    let uid = unsafe { libc::geteuid() };
    if uid == 0 || (cfg!(target_os = "linux") && uid != 100) || env::args().len() != 1 {
        return Err(io::Error::other(
            "requires the non-root player user and no arguments",
        ));
    }
    let (root, room, trust) = paths();
    let work = room.join("run");
    directory(&room, uid)?;
    directory(&work, uid)?;
    env::set_current_dir(&room)?;
    let lock = File::open(".")?;
    lock.try_lock()
        .map_err(|_| io::Error::other("already running"))?;
    #[cfg(target_os = "linux")]
    let mut events = watch()?;
    let mut broker = Broker {
        root,
        work,
        trust,
        checked: None,
        child: None,
    };
    let get = || read(Path::new("request"), 1024).unwrap_or_default();
    // Never replay a request left by a previous session.
    let mut last = get();
    atomic(Path::new("reply"), b"{\"ready\":true}\n")?;
    loop {
        let bytes = get();
        if bytes != last && bytes.last() == Some(&b'\n') {
            last = bytes;
            if let Ok(m) = serde_json::from_slice::<Message>(&last) {
                if m.ticket > 0 {
                    let mut v = broker.dispatch(&m).unwrap_or_else(|e| json!({"error":e}));
                    v["ticket"] = json!(m.ticket);
                    atomic(Path::new("reply"), &serde_json::to_vec(&v)?)?;
                    broker.watch_child(m.ticket)?;
                    continue;
                }
            }
        }
        #[cfg(target_os = "linux")]
        {
            let mut b = [0u8; 4096];
            match events.read(&mut b) {
                Ok(0) => return Err(io::Error::other("watch closed")),
                Err(e) if e.kind() != io::ErrorKind::Interrupted => return Err(e),
                _ => (),
            }
        }
        #[cfg(not(target_os = "linux"))]
        sleep(Duration::from_millis(18))
    }
}
