use std::{env, fs, io, thread, time::Duration};
pub const W: usize = 480;
pub const H: usize = 598;

/// Language at startup. Unrecognized or missing tags select English.
pub fn language() -> &'static str {
    match env::var("AYA_LANG").as_deref() {
        Ok("zh-CN") => "zh-CN",
        Ok("zh-TW") => "zh-TW",
        Ok("ja") => "ja",
        _ => "en",
    }
}

pub fn tr<'a>(en: &'a str, zh_cn: &'a str, zh_tw: &'a str, ja: &'a str) -> &'a str {
    match language() {
        "zh-CN" if !zh_cn.is_empty() => zh_cn,
        "zh-TW" if !zh_tw.is_empty() => zh_tw,
        "ja" if !ja.is_empty() => ja,
        _ => en,
    }
}

pub fn labels_supported() -> bool {
    env::var("AYA_LABELS").as_deref() == Ok("1")
}

pub struct Surface {
    pixels: Vec<u8>,
    labels: String,
    count: u8,
}
impl Surface {
    fn new() -> Self {
        let n = 54 + W * H * 3;
        let mut data = vec![0; n];
        data[..2].copy_from_slice(b"BM");
        for (i, v) in [
            (2, n),
            (10, 54),
            (14, 40),
            (18, W),
            (22, H),
            (26, 1 + (24 << 16)),
        ] {
            data[i..i + 4].copy_from_slice(&(v as u32).to_le_bytes());
        }
        Self {
            pixels: data,
            labels: String::new(),
            count: 0,
        }
    }
    pub fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, rgb: u32) {
        for j in y..(y + h).min(H) {
            for i in x..(x + w).min(W) {
                let a = 54 + 3 * ((H - 1 - j) * W + i);
                self.pixels[a..a + 3].copy_from_slice(&rgb.to_le_bytes()[..3])
            }
        }
    }
    /// Center a UTF-8 line in (x, y, width, height) using the player's font.
    /// Returns false for older panels or out-of-bounds labels.
    pub fn label(
        &mut self,
        rect: (usize, usize, usize, usize),
        px: u8,
        rgb: u32,
        text: &str,
    ) -> bool {
        use std::fmt::Write;
        let (x, y, w, h) = rect;
        if !labels_supported()
            || self.count >= 16
            || text.is_empty()
            || text.len() > 192
            || text.bytes().any(|b| b < 32 || b == 127)
            || !(10..=64).contains(&px)
            || x >= W
            || y >= H
            || w == 0
            || h == 0
            || w > W - x
            || h > H - y
            || rgb > 0xffffff
        {
            return false;
        }
        writeln!(self.labels, "L {x} {y} {w} {h} {px} {rgb:06x} {text}").unwrap();
        self.count += 1;
        true
    }
}
fn publish(path: &str, data: &[u8]) -> io::Result<()> {
    let part = format!("{path}.part");
    fs::write(&part, data)?;
    fs::rename(part, path)
}
pub fn run(
    mut on_frame: impl FnMut(&mut Surface, Option<(usize, usize)>) -> bool,
) -> io::Result<()> {
    let mut args = env::args().skip(1);
    let token = match (
        args.next().as_deref(),
        args.next().and_then(|v| v.parse::<u32>().ok()),
    ) {
        (Some("--session"), Some(id)) if id > 0 => id.to_string(),
        _ => return Err(io::Error::other("Use AyaOS launcher")),
    };
    let mut screen = Surface::new();
    let mut tap = None;
    let mut seq = 0u32;
    loop {
        screen.labels.clear();
        screen.count = 0;
        if !on_frame(&mut screen, tap) {
            return Ok(());
        }
        publish("frame.bmp", &screen.pixels)?;
        publish(
            "info",
            format!("FRAME {token} {seq} {seq}\n{}", screen.labels).as_bytes(),
        )?;
        loop {
            thread::sleep(Duration::from_millis(40));
            let Ok(s) = fs::read_to_string("command") else {
                continue;
            };
            if !s.ends_with('\n') {
                continue;
            }
            match s.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["STOP", id] if *id == token => return Ok(()),
                ["TAP", id, n, x, y] if *id == token && n.parse::<u32>() == Ok(seq + 1) => {
                    let (Ok(x), Ok(y)) = (x.parse::<usize>(), y.parse::<usize>()) else {
                        continue;
                    };
                    if x < W && y < H {
                        seq += 1;
                        tap = Some((x, y));
                        break;
                    }
                }
                _ => (),
            }
        }
    }
}
