//! 그림을 PNG 파일로 구워서 눈으로 확인한다.
//!
//!   cargo run -p battery-art --features png --example bake -- <폴더>

use std::{env, fs, path::PathBuf};

use battery_art::{Fill, Look, Screen, buddy, png, silhouette, status_pill, wallpaper};
use battery_core::{Battery, Level, Sticker, THEMES};

fn main() {
    let dir = PathBuf::from(env::args().nth(1).expect("PNG를 둘 폴더를 알려 주세요"));
    fs::create_dir_all(&dir).expect("폴더를 만들 수 없습니다");

    let screen = Screen { width: 402.0, height: 874.0, safe_top: 62.0, scale: 3.0 };
    for theme in THEMES.iter() {
        let look = Look { sticker: Some(Sticker::Star), ..Look::of_theme(theme) };
        let charging = Battery::new(Level::new(35), true);
        let files = [
            (format!("{}-buddy.png", theme.id), buddy(look, charging, Fill::Baked, true), 360),
            (format!("{}-pill.png", theme.id), status_pill(look, charging), 450),
            (format!("{}-lock.png", theme.id), silhouette(look, charging), 360),
            (format!("{}-lock-low.png", theme.id), silhouette(look, Battery::new(Level::new(15), false)), 360),
            (format!("{}-lock-high.png", theme.id), silhouette(look, Battery::new(Level::new(80), false)), 360),
            (format!("{}-wallpaper.png", theme.id), wallpaper(look, screen, (0.0, 0.0)), screen.pixel_width()),
        ];
        for (name, svg, width) in files {
            let image = png(&svg, width).expect("그림을 구울 수 없습니다");
            fs::write(dir.join(&name), image).expect("파일을 쓸 수 없습니다");
            println!("{name}");
        }
    }
}
