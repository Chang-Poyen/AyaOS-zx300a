#[path = "../../sdk/aya.rs"]
mod aya;
use aya::{H, W};
fn main() -> std::io::Result<()> {
    let mut solid = None;
    aya::run(|screen, tap| {
        let colors = [
            0xff0000, 0x00ff00, 0x0000ff, 0x00ffff, 0xff00ff, 0xffff00, 0xffffff, 0x808080,
            0x000000,
        ];
        if let Some((x, y)) = tap {
            if solid.is_some() {
                solid = None
            } else if y < 480 {
                solid = Some(colors[(y / 160) * 3 + x / 160])
            } else if x >= 360 {
                return false;
            } else {
                let v = (x * 255 / 359) as u32;
                solid = Some(v * 0x010101)
            }
        }
        if let Some(c) = solid {
            screen.fill(0, 0, W, H, c);
            return true;
        }
        screen.fill(0, 0, W, H, 0x222629);
        for (i, c) in colors.iter().enumerate() {
            screen.fill(160 * (i % 3) + 5, 160 * (i / 3) + 5, 150, 150, *c);
        }
        for x in 0..348 {
            screen.fill(x + 5, 489, 1, 101, ((x * 255 / 347) as u32) * 0x010101);
        }
        for n in 0..44 {
            for x in [396 + n, 439 - n] {
                screen.fill(x, 515 + n, 6, 6, 0xffffff);
            }
        }
        true
    })
}
