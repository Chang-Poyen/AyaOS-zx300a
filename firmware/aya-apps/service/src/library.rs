// Packages have no external commands, launch flags, library paths or URLs.
use base64::{engine::general_purpose::STANDARD, Engine};
use ring::digest::{Context, SHA256};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};
pub type Result<T> = std::result::Result<T, &'static str>;
const QLIMIT: u64 = 196608;
const LIMIT: u64 = 32 * 1024 * 1024;
pub const MAX_APPS: usize = 128;

pub fn id_ok(id: &str) -> bool {
    (1..=48).contains(&id.len())
        && id.as_bytes()[0].is_ascii_lowercase()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}
fn simple(s: &str, n: usize) -> bool {
    !s.trim().is_empty()
        && s.encode_utf16().count() <= n
        && !s.chars().any(|c| {
            c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'<'|'>')
        })
}
fn dir(p: &Path) -> bool {
    p.symlink_metadata().is_ok_and(|m| m.is_dir())
}
pub fn regular(p: &Path, max: u64) -> Result<File> {
    if !p
        .symlink_metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= max)
    {
        return Err("FILE");
    }
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(p)
        .map_err(|_| "FILE")?;
    if !f.metadata().is_ok_and(|m| m.is_file() && m.len() <= max) {
        return Err("FILE");
    }
    Ok(f)
}
fn bytes(f: &mut File, max: u64) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    f.take(max + 1).read_to_end(&mut buf).map_err(|_| "READ")?;
    if buf.len() as u64 > max {
        return Err("SIZE");
    }
    Ok(buf)
}
pub fn read(p: &Path, max: u64) -> Result<Vec<u8>> {
    bytes(&mut regular(p, max)?, max)
}
pub fn atomic(p: &Path, body: &[u8]) -> io::Result<()> {
    let part = p.with_extension(format!("new-{}", std::process::id()));
    let mut f = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&part)?;
    let result = (|| {
        f.write_all(body)?;
        drop(f);
        fs::rename(&part, p)
    })();
    if result.is_err() {
        let _ = fs::remove_file(part);
    }
    result
}
#[derive(Clone, Deserialize)]
struct Manifest {
    name: String,
    #[serde(default)]
    names: BTreeMap<String, String>,
    version: String,
    #[serde(default)]
    runtime: String,
    #[serde(default)]
    engine: String,
}
#[derive(Serialize, Clone)]
pub struct Item {
    pub id: String,
    pub name: String,
    // Preserve the serialized bytes (and trust fingerprints) of legacy apps.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
    pub version: String,
    pub runtime: String,
    pub engine: String,
    icon: String,
    pressed: String,
    #[serde(skip)]
    pub path: PathBuf,
}
fn image(data: &[u8]) -> String {
    format!("data:image/png;base64,{}", STANDARD.encode(data))
}
fn custom(p: &Path) -> Option<String> {
    let d = read(p, 8192).ok()?;
    if d.get(..24)? != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\xdc\0\0\0X" {
        return None;
    }
    Some(image(&d))
}
fn icons(id: &str, name: &str, native: bool, p: &Path, slot: bool) -> (String, String) {
    if !slot {
        if let Some(i) = custom(&p.join("icon.png")) {
            let pushed = custom(&p.join("icon_pressed.png")).unwrap_or_else(|| i.clone());
            return (i, pushed);
        }
    }
    macro_rules! icon {
        ($n:literal) => {
            (
                image(include_bytes!(concat!("../icons/", $n, ".png"))),
                image(include_bytes!(concat!("../icons/", $n, "_pressed.png"))),
            )
        };
    }
    if slot && name.contains("網易雲") {
        icon!("netease")
    } else if slot && name.starts_with("Orbit") {
        icon!("orbit")
    } else if native || id == "native" {
        icon!("native")
    } else {
        icon!("qml")
    }
}
pub fn lookup(root: &Path, id: &str) -> Result<Item> {
    if !id_ok(id) || !dir(root) {
        return Err("MISSING");
    }
    let slot = id.starts_with("slot-");
    let dirpath = if slot { root.to_owned() } else { root.join(id) };
    if !dir(&dirpath) {
        return Err("MISSING");
    }
    let (mut m, path): (Manifest, PathBuf) = if let Some(slot) = id.strip_prefix("slot-") {
        if slot.len() != 2 || !slot.bytes().all(|c| c.is_ascii_digit()) || slot == "00" {
            return Err("ID");
        }
        let path = root.join(format!("{slot}.qml"));
        let mut h = [0; 257];
        let n = regular(&path, QLIMIT)?.read(&mut h).map_err(|_| "FILE")?;
        let end = h[..n].iter().position(|&x| x == b'\n').ok_or("MANIFEST")?;
        let header = h[..end].strip_prefix(b"// NextmanApp ").ok_or("MANIFEST")?;
        let mut m: Manifest = serde_json::from_slice(header).map_err(|_| "MANIFEST")?;
        m.runtime = "qml".into();
        (m, path)
    } else {
        let m: Manifest = serde_json::from_slice(&read(&dirpath.join("app.json"), 4096)?)
            .map_err(|_| "MANIFEST")?;
        let entry = match m.runtime.as_str() {
            "native" => "app",
            "qml" => "main.qml",
            _ => return Err("RUNTIME"),
        };
        (m, dirpath.join(entry))
    };
    if !simple(&m.name, 24) || !simple(&m.version, 16) {
        return Err("MANIFEST");
    }
    if !m.names.is_empty()
        && (!m.names.contains_key("en")
            || m.names.iter().any(|(key, value)| {
                !matches!(key.as_str(), "en" | "zh-CN" | "zh-TW" | "ja") || !simple(value, 24)
            }))
    {
        return Err("MANIFEST");
    }
    let native = m.runtime == "native";
    if m.engine.is_empty() {
        m.engine = if native { "ARMv7" } else { "QML" }.into()
    }
    if !simple(&m.engine, 18) {
        return Err("MANIFEST");
    }
    regular(&path, if native { LIMIT } else { QLIMIT })?;
    let (icon, pressed) = icons(id, &m.name, native, &dirpath, slot);
    Ok(Item {
        id: id.to_string(),
        name: m.name,
        names: m.names,
        version: m.version,
        runtime: m.runtime,
        engine: m.engine,
        icon,
        pressed,
        path,
    })
}
pub fn scan(root: &Path) -> Result<(Vec<Item>, usize)> {
    if !dir(root) {
        return Err("CARD");
    }
    let mut ids = Vec::new();
    for e in fs::read_dir(root).map_err(|_| "CARD")?.flatten() {
        let Some(n) = e.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if n.starts_with('.') {
            continue;
        }
        if n.len() == 6 && n.ends_with(".qml") && n.as_bytes()[..2].iter().all(u8::is_ascii_digit) {
            ids.push((0, format!("slot-{}", &n[..2])));
        } else if id_ok(&n)
            && !n.starts_with("slot-")
            && dir(&e.path())
            && e.path().join("app.json").exists()
        {
            ids.push((1, n));
        }
        if ids.len() > MAX_APPS * 4 {
            break;
        }
    }
    ids.sort();
    let total = ids.len();
    let mut entries = Vec::new();
    for (_, id) in ids {
        if entries.len() == MAX_APPS {
            break;
        }
        if let Ok(item) = lookup(root, &id) {
            entries.push(item);
        }
    }
    let skipped = total - entries.len();
    Ok((entries, skipped))
}
pub struct Verified {
    pub item: Item,
    pub fingerprint: String,
    pub code: Option<String>,
    pub file: File,
}
#[cfg(target_os = "linux")]
fn elf(f: &mut File) -> Result<()> {
    let mut hdr = [0u8; 52];
    f.read_exact(&mut hdr).map_err(|_| "ABI")?;
    let h16 = |i| u16::from_le_bytes([hdr[i], hdr[i + 1]]);
    let h32 = |i| u32::from_le_bytes([hdr[i], hdr[i + 1], hdr[i + 2], hdr[i + 3]]);
    if &hdr[..7] != b"\x7fELF\x01\x01\x01"
        || !matches!(h16(16), 2 | 3)
        || h16(18) != 40
        || h32(36) >> 24 != 5
        || h16(42) != 32
        || !(1..=64).contains(&h16(44))
    {
        return Err("ABI");
    }
    f.seek(std::io::SeekFrom::Start(h32(28) as u64))
        .map_err(|_| "ABI")?;
    for _ in 0..h16(44) {
        let mut ph = [0u8; 32];
        f.read_exact(&mut ph).map_err(|_| "ABI")?;
        if ph[..4] == 3u32.to_le_bytes() {
            return Err("DYNAMIC");
        }
    }
    f.rewind().map_err(|_| "READ")?;
    Ok(())
}
pub fn verify(root: &Path, id: &str) -> Result<Verified> {
    let item = lookup(root, id)?;
    let mut file = regular(&item.path, LIMIT)?;
    let mut hash = Context::new(&SHA256);
    hash.update(&serde_json::to_vec(&item).map_err(|_| "MANIFEST")?);
    hash.update(&[0]);
    let code = if item.runtime == "qml" {
        let b = bytes(&mut file, QLIMIT)?;
        let s = String::from_utf8(b).map_err(|_| "QML")?;
        if s.encode_utf16().count() > 65536 || s.trim().is_empty() {
            return Err("SIZE");
        }
        hash.update(s.as_bytes());
        Some(s)
    } else {
        #[cfg(target_os = "linux")]
        elf(&mut file)?;
        let mut buf = [0u8; 32768];
        let mut sum = 0;
        loop {
            let n = file.read(&mut buf).map_err(|_| "READ")?;
            if n == 0 {
                break;
            }
            sum += n as u64;
            if sum > LIMIT {
                return Err("SIZE");
            }
            hash.update(&buf[..n]);
        }
        file.rewind().map_err(|_| "READ")?;
        None
    };
    let fingerprint = hash
        .finish()
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(Verified {
        item,
        fingerprint,
        code,
        file,
    })
}
