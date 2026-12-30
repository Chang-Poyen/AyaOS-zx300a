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
            } else if !aya::labels_supported() || y >= 528 {
                let v = (x.saturating_sub(5).min(347) * 255 / 347) as u32;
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
        // Only the picker has captions. A full-screen color must stay uniform.
        let caption = screen.label(
            (5, 480, 348, 48),
            19,
            0xf1f4f5,
            aya::tr(
                "Tap a color. Tap again to return.",
                "点按颜色，再点一次返回",
                "點選顏色，再點一次返回",
                "色をタップ、もう一度で戻る",
            ),
        );
        let top = if caption { 528 } else { 489 };
        for x in 0..348 {
            screen.fill(
                x + 5,
                top,
                1,
                590 - top,
                ((x * 255 / 347) as u32) * 0x010101,
            );
        }
        if screen.label(
            (362, 548, 116, 40),
            21,
            0xffffff,
            aya::tr("Exit", "退出", "離開", "終了"),
        ) {
            for n in 0..28 {
                for x in [404 + n, 431 - n] {
                    screen.fill(x, 507 + n, 5, 5, 0xffffff);
                }
            }
        } else {
            for n in 0..44 {
                for x in [396 + n, 439 - n] {
                    screen.fill(x, 515 + n, 6, 6, 0xffffff);
                }
            }
        }
        true
    })
}
