//! SVG 그림을 PNG로 굽는다.

use resvg::{tiny_skia, usvg};

/// SVG 문자열을 가로 `width` 픽셀의 PNG로 굽는다. 세로는 그림 비율을 따른다.
/// CSS로 주는 움직임은 반영되지 않으므로 멈춘 그림 한 장이 나온다.
pub fn png(svg: &str, width: u32) -> Option<Vec<u8>> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).ok()?;
    let size = tree.size();
    let scale = width as f32 / size.width();
    let height = (size.height() * scale).round() as u32;

    let mut pixmap = tiny_skia::Pixmap::new(width, height)?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap.encode_png().ok()
}

#[cfg(test)]
mod tests {
    use battery_core::{Battery, Level, THEMES};

    use super::*;
    use crate::{Fill, Look, Screen, buddy, wallpaper};

    const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";

    /// PNG 머리말(IHDR)에 적힌 가로·세로 픽셀 수.
    fn dimensions(png: &[u8]) -> (u32, u32) {
        let read = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        (read(16), read(20))
    }

    #[test]
    fn buddy_bakes_to_a_square_png() {
        let svg = buddy(Look::of_theme(&THEMES[0]), Battery::new(Level::new(70), false), Fill::Baked, true);
        let image = png(&svg, 96).expect("그림을 구울 수 있어야 한다");
        assert!(image.starts_with(PNG_MAGIC));
        assert_eq!(dimensions(&image), (96, 96));
    }

    #[test]
    fn wallpaper_bakes_at_device_pixel_size() {
        let screen = Screen { width: 402.0, height: 874.0, safe_top: 62.0, scale: 3.0 };
        let image = png(&wallpaper(Look::of_theme(&THEMES[2]), screen, (0.0, 0.0)), screen.pixel_width()).unwrap();
        assert_eq!(dimensions(&image), (1206, 2622));
    }

    #[test]
    fn broken_svg_gives_nothing() {
        assert!(png("<svg", 10).is_none());
    }
}
