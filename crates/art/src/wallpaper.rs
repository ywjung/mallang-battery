//! 상단바 꾸미기용 배경화면.
//!
//! iOS는 앱이 상단바의 배터리 아이콘을 바꾸게 두지 않는다. 대신 배경화면의
//! 그 자리에 알약과 캐릭터를 그려 두면, 진짜 신호·와이파이·배터리 아이콘이
//! 그 위에 얹혀서 꾸민 것처럼 보인다.

use std::fmt::Write;

use battery_core::{Battery, Level};

use crate::{Fill, Look, parts};

/// 배경화면을 그릴 화면. 길이는 모두 포인트(pt) 단위다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    pub width: f32,
    pub height: f32,
    /// 화면 위쪽 안전 영역 높이. 노치나 다이내믹 아일랜드가 있으면 크다.
    pub safe_top: f32,
    /// 포인트당 픽셀 수.
    pub scale: f32,
}

impl Screen {
    pub fn pixel_width(self) -> u32 {
        (self.width * self.scale).round() as u32
    }

    pub fn pixel_height(self) -> u32 {
        (self.height * self.scale).round() as u32
    }

    /// 상단바 아래에 캐릭터를 매달 빈자리가 있는지. 노치나 다이내믹 아일랜드가
    /// 있는 기기는 상단바와 첫 줄 아이콘 사이가 넉넉하다.
    fn has_room_below(self) -> bool {
        self.safe_top >= 40.0
    }

    /// 상단바 오른쪽 아이콘 묶음을 감싸는 알약 자리: (x, y, 너비, 높이).
    ///
    /// iOS가 이 위치를 알려 주지 않아서 기기 종류별로 잰 값을 쓴다.
    /// 종류는 위쪽 안전 영역 높이로 구분한다.
    fn pill(self) -> (f32, f32, f32, f32) {
        // (아이콘 묶음의 오른쪽 여백, 묶음 너비, 묶음의 세로 중심)
        let (margin, icons, center) = if self.safe_top >= 51.0 {
            // 다이내믹 아일랜드: 아이콘이 아일랜드와 같은 높이에 있다.
            // 화면이 넓은 기기(Pro Max 등)는 아이콘도 그만큼 크고 안쪽에 있다.
            // 402pt 기기에서 잰 값(40, 85)을 너비에 비례해 늘린다.
            let wider = (self.width / 402.0).max(1.0);
            (40.0 * wider, 85.0 * wider, self.safe_top * 0.5 + 1.0)
        } else if self.safe_top >= 40.0 {
            // 노치.
            (27.0, 70.0, self.safe_top * 0.5)
        } else {
            // 홈 버튼이 있는 기기.
            (14.0, 70.0, self.safe_top.max(20.0) * 0.5)
        };
        // 상단바가 낮은 기기에서는 알약도 그 안에 들어가게 낮춘다.
        let (pad, height) = (11.0, (center * 2.0 - 2.0).min(28.0));
        let width = icons + pad * 2.0;
        (self.width - margin - icons - pad, center - height / 2.0, width, height)
    }
}

/// 배경에 흩어 놓는 장식: (가로 비율, 세로 비율, 크기 pt, 하트인지).
const TWINKLES: [(f32, f32, f32, bool); 9] = [
    (0.14, 0.17, 9.0, false),
    (0.82, 0.24, 6.0, true),
    (0.30, 0.36, 5.0, false),
    (0.68, 0.47, 8.0, false),
    (0.12, 0.58, 6.0, true),
    (0.88, 0.66, 5.0, false),
    (0.36, 0.76, 7.0, false),
    (0.74, 0.86, 7.0, true),
    (0.18, 0.92, 5.0, false),
];

const STAR: &str = "M0 -1 Q0.16 -0.16 1 0 Q0.16 0.16 0 1 Q-0.16 0.16 -1 0 Q-0.16 -0.16 0 -1 Z";
const HEART: &str = "M0 0.85 C-1.4 0 -1 -1.2 0 -0.5 C1 -1.2 1.4 0 0 0.85 Z";

/// 화면 크기에 꼭 맞는 배경화면 한 장.
///
/// `shift`는 알약을 기본 자리에서 (오른쪽, 아래)로 옮길 거리(pt)다. 기기마다
/// 아이콘 자리가 조금씩 달라서, 사용자가 눈으로 보며 맞춘 값을 받는다.
pub fn wallpaper(look: Look, screen: Screen, shift: (f32, f32)) -> String {
    let p = look.palette;
    let (w, h) = (screen.width, screen.height);
    let (x, y, pill_width, pill_height) = screen.pill();
    let (x, y) = (x + shift.0, y + shift.1);

    let mut out = String::with_capacity(8192);
    let _ = write!(
        out,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {w} {h}">"##,
        screen.pixel_width(),
        screen.pixel_height(),
    );
    let _ = write!(
        out,
        r##"<defs><linearGradient id="wall-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient></defs><rect width="{w}" height="{h}" fill="url(#wall-sky)"/>"##,
        p.bg, p.soft,
    );

    out.push_str(r##"<g fill="#FFFFFF" opacity="0.85">"##);
    for (fx, fy, size, heart) in TWINKLES {
        let shape = if heart { HEART } else { STAR };
        let _ = write!(
            out,
            r##"<path transform="translate({:.1} {:.1}) scale({size})" d="{shape}"/>"##,
            fx * w,
            fy * h,
        );
    }
    out.push_str("</g>");

    let _ = write!(
        out,
        r##"<rect x="{x:.2}" y="{y:.2}" width="{pill_width}" height="{pill_height}" rx="{}" fill="{}" stroke="{}" stroke-width="1"/>"##,
        pill_height / 2.0,
        p.fill,
        p.outline,
    );

    // 캐릭터는 알약 아래에 키링처럼 매달려 있다. 알약 위쪽은 화면 끝까지
    // 자리가 얼마 없어서 귀가 잘린다. 홈 버튼이 있는 기기는 상단바 바로 밑에
    // 앱 아이콘이 붙어 있어 매달 자리가 없으므로 알약만 그린다.
    if screen.has_room_below() {
        let bottom = y + pill_height;
        let (cx, scale) = (x + 26.0, 0.34);
        let outline = p.outline;
        // 고리(120 좌표계의 (60, 0))를 축으로 살짝 기울여 매달린 느낌을 낸다.
        // 끈은 알약 밑에서 몸통 위까지 내려와, 귀가 없는 캐릭터도 이어져 보인다.
        let _ = write!(
            out,
            r##"<g transform="translate({cx:.2} {:.2}) rotate(-7) scale({scale}) translate(-60 0)"><path d="M60 -6 V30" fill="none" stroke="{outline}" stroke-width="4" stroke-linecap="round"/>"##,
            bottom + 2.0,
        );
        parts::body(&mut out, look, Battery::new(Level::new(80), false), Fill::Baked);
        out.push_str("</g>");
        // 끈을 알약에 거는 고리.
        let _ = write!(
            out,
            r##"<circle cx="{cx:.2}" cy="{:.2}" r="2.2" fill="#FFFFFF" stroke="{outline}" stroke-width="1"/>"##,
            bottom + 0.5,
        );
    }

    out.push_str("</svg>");
    out
}

#[cfg(test)]
mod tests {
    use battery_core::THEMES;

    use super::*;

    const ISLAND: Screen = Screen { width: 402.0, height: 874.0, safe_top: 62.0, scale: 3.0 };
    const HOME_BUTTON: Screen = Screen { width: 375.0, height: 667.0, safe_top: 20.0, scale: 2.0 };

    #[test]
    fn image_is_sized_in_device_pixels() {
        let svg = wallpaper(Look::of_theme(&THEMES[0]), ISLAND, (0.0, 0.0));
        assert!(svg.contains(r#"width="1206" height="2622" viewBox="0 0 402 874""#));
    }

    #[test]
    fn pill_stays_inside_the_screen_on_the_right() {
        for screen in [ISLAND, HOME_BUTTON] {
            let (x, _, width, _) = screen.pill();
            assert!(x > screen.width / 2.0);
            assert!(x + width < screen.width);
        }
    }

    #[test]
    fn pill_covers_the_icons_on_a_wide_screen() {
        // iPhone 18 Pro Max에서 잰 아이콘 묶음: 왼쪽 302pt ~ 오른쪽 395pt.
        let max = Screen { width: 440.0, height: 956.0, safe_top: 62.0, scale: 3.0 };
        let (x, _, width, _) = max.pill();
        assert!(x < 302.0 - 4.0 && x + width > 395.0 + 4.0);
    }

    #[test]
    fn shift_moves_the_pill() {
        let look = Look::of_theme(&THEMES[0]);
        let (x, y, ..) = ISLAND.pill();
        let moved = wallpaper(look, ISLAND, (3.0, -2.0));
        assert!(moved.contains(&format!(r#"<rect x="{:.2}" y="{:.2}""#, x + 3.0, y - 2.0)));
        assert_ne!(moved, wallpaper(look, ISLAND, (0.0, 0.0)));
    }

    #[test]
    fn pill_fits_inside_a_low_status_bar() {
        let (_, y, _, height) = HOME_BUTTON.pill();
        assert!(y >= 0.0 && y + height <= HOME_BUTTON.safe_top);
    }

    #[test]
    fn character_hangs_only_when_there_is_room_below() {
        let look = Look::of_theme(&THEMES[0]);
        assert!(wallpaper(look, ISLAND, (0.0, 0.0)).contains("clip-bear"));
        assert!(!wallpaper(look, HOME_BUTTON, (0.0, 0.0)).contains("clip-bear"));
    }
}
