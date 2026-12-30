use std::{env, fs, io, thread, time::Duration};
pub const W: usize = 480;
pub const H: usize = 598;
pub struct Surface(Vec<u8>);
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
        Self(data)
    }
    pub fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, rgb: u32) {
        for j in y..(y + h).min(H) {
            for i in x..(x + w).min(W) {
                let a = 54 + 3 * ((H - 1 - j) * W + i);
                self.0[a..a + 3].copy_from_slice(&rgb.to_le_bytes()[..3])
            }
        }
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
    while on_frame(&mut screen, tap) {
        publish("frame.bmp", &screen.0)?;
        publish("info", format!("FRAME {token} {seq} {seq}\n").as_bytes())?;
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
    Ok(())
}
