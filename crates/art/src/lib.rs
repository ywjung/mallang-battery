//! 말랑 배터리의 그림. 모든 그림을 SVG 문자열로 만든다.
//!
//! 앱 화면, 홈 화면 위젯, 배경화면이 같은 그림을 쓰도록 한곳에 모았다.
//! 앱은 문자열을 그대로 화면에 넣고, 위젯과 배경화면은 `png` 기능으로
//! 구워서 쓴다.
//!
//! 캐릭터는 120×120 좌표계에 그린다. 몸통은 (20, 28)에서 시작하는 80×80
//! 둥근 사각형이고, 잔량은 그 안에서 아래부터 차오른다. 스티커는 몸통
//! 오른쪽 위 (86, 40)에 붙는다.

mod parts;
#[cfg(feature = "png")]
mod png;
mod wallpaper;

use std::fmt::Write;

use battery_core::{Battery, Character, Level, Mood, Palette, Sticker, Style, Theme};

#[cfg(feature = "png")]
pub use png::png;
pub use wallpaper::{Screen, wallpaper};

/// 캐릭터 한 마리의 겉모습.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub character: Character,
    pub palette: Palette,
    pub sticker: Option<Sticker>,
}

impl Look {
    /// 꾸미지 않은, 테마 그대로의 모습.
    pub fn of_theme(theme: &Theme) -> Look {
        Look {
            character: theme.character,
            palette: theme.palette,
            sticker: None,
        }
    }
}

impl From<&Style> for Look {
    fn from(style: &Style) -> Look {
        Look {
            character: style.theme().character,
            palette: style.palette(),
            sticker: style.sticker,
        }
    }
}

/// 잔량을 그림에 어떻게 담을지.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fill {
    /// 지금 잔량을 그림에 그대로 그려 넣는다. 한 번 그리면 끝인 곳에 쓴다.
    Baked,
    /// 잔량을 그림에 넣지 않고 CSS 변수 `--hidden`으로 바깥에서 정한다.
    /// 잔량만 바뀔 때는 문자열이 그대로라서, 화면의 그림을 갈아 끼우지 않고
    /// 물 높이만 부드럽게 움직일 수 있다.
    Live,
}

/// 잔량에 따라 물결을 아래로 얼마나 내려 숨길지(120 좌표계 기준).
/// 물결 높이(±2)만큼 여유를 둬서 0%에서는 완전히 숨고 100%에서는 빈틈이 없다.
pub fn hidden_offset(level: Level) -> f32 {
    88.0 * (1.0 - level.fraction()) - 4.0
}

/// 캐릭터 그림 한 장. `effects`를 켜면 충전 중에 번개와 반짝이가 붙는다.
pub fn buddy(look: Look, battery: Battery, fill: Fill, effects: bool) -> String {
    let mut out = String::with_capacity(2048);
    out.push_str(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">"#);
    parts::body(&mut out, look, battery, fill);
    if effects && Mood::of(battery) == Mood::Charging {
        parts::charging_effects(&mut out);
    }
    out.push_str("</svg>");
    out
}

/// 색 없이 밝기만으로 그리는 곳(잠금 화면 위젯)을 위한 색 구성.
///
/// 잠금 화면은 그림의 색을 버리고 밝기만 남긴다. 밝을수록 또렷하고 어두울수록
/// 흐릿해져서, 찬 부분은 흰색, 빈 부분은 회색, 눈·입은 검정으로 나눈다.
const MONO: Palette = Palette {
    bg: "#000000",
    fill: "#FFFFFF",
    soft: "#C4C4C4",
    blush: "#B4B4B4",
    outline: "#FFFFFF",
    ink: "#000000",
};

/// 몸통에서 아직 차지 않은 부분. 흰색(찬 부분)과도, 검정(눈·입)과도 구분돼야 한다.
const MONO_EMPTY: &str = "#7C7C7C";

/// 잠금 화면 위젯용 캐릭터. 모양과 스티커는 그대로 두고 색만 밝기로 바꾼다.
/// 충전 중에는 번개가 붙는다.
pub fn silhouette(look: Look, battery: Battery) -> String {
    let look = Look { palette: MONO, ..look };
    let mut out = String::with_capacity(2048);
    out.push_str(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">"#);
    parts::body_on(&mut out, look, battery, Fill::Baked, MONO_EMPTY);
    if Mood::of(battery) == Mood::Charging {
        out.push_str(r##"<path d="M106 8 L97 22 H103 L100 33 L110 18 H104 Z" fill="#FFFFFF"/>"##);
    }
    out.push_str("</svg>");
    out
}

/// 아이폰 상단바 오른쪽(신호·와이파이·배터리)을 본뜬 알약.
/// 캐릭터가 알약 뒤에서 고개를 내밀고, 배터리 칸은 잔량만큼 찬다.
pub fn status_pill(look: Look, battery: Battery) -> String {
    let p = look.palette;
    let mood = Mood::of(battery);
    // 배터리 칸 안쪽 너비 21 중 잔량만큼. 0%가 아니면 최소한의 점은 보이게 한다.
    let cell = match battery.level.percent() {
        0 => 0.0,
        _ => (21.0 * battery.level.fraction()).max(2.5),
    };
    let cell_color = if mood == Mood::Hungry { "#E24B4A" } else { p.outline };
    let (fill, outline, ink) = (p.fill, p.outline, p.ink);

    let mut out = String::with_capacity(4096);
    out.push_str(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 150 72">"#);

    // 캐릭터를 먼저 그리고 알약으로 아래쪽을 덮어서 뒤에서 내다보는 모습을 만든다.
    out.push_str(r#"<g transform="translate(6 2) scale(0.42)">"#);
    parts::body(&mut out, look, battery, Fill::Baked);
    out.push_str("</g>");

    let _ = write!(
        out,
        r##"<rect x="2" y="40" width="146" height="28" rx="14" fill="{fill}" stroke="{outline}" stroke-width="1.5"/>"##
    );
    // 알약 위에 걸친 앞발.
    for cx in ["22", "41"] {
        let _ = write!(
            out,
            r##"<ellipse cx="{cx}" cy="40.5" rx="4.5" ry="3.5" fill="#FFFFFF" stroke="{outline}" stroke-width="1.2"/>"##
        );
    }
    // 신호 막대.
    for (x, y, height) in [("60", "57", "4"), ("65.5", "54", "7"), ("71", "51", "10"), ("76.5", "48", "13")] {
        let _ = write!(
            out,
            r##"<rect x="{x}" y="{y}" width="3.5" height="{height}" rx="1" fill="{ink}"/>"##
        );
    }
    // 와이파이.
    let _ = write!(
        out,
        r##"<circle cx="94" cy="59.5" r="1.7" fill="{ink}"/><path d="M89.5 55.5 Q94 51.5 98.5 55.5 M86 52 Q94 45 102 52" fill="none" stroke="{ink}" stroke-width="2.2" stroke-linecap="round"/>"##
    );
    // 배터리.
    let _ = write!(
        out,
        r##"<rect x="110" y="47" width="26" height="14" rx="4.5" fill="#FFFFFF" stroke="{ink}" stroke-width="1.8"/><rect x="137.6" y="51.5" width="2.6" height="5" rx="1.3" fill="{ink}"/><rect x="112.5" y="49.5" width="{cell}" height="9" rx="2.2" fill="{cell_color}"/>"##
    );
    if matches!(mood, Mood::Charging | Mood::Full) {
        let _ = write!(
            out,
            r##"<path d="M124.5 48.5 L120 54.5 H123 L121.5 59.5 L126.5 53 H123.5 Z" fill="#FAC775" stroke="{ink}" stroke-width="0.9" stroke-linejoin="round"/>"##
        );
    }

    out.push_str("</svg>");
    out
}

/// 꾸미기 화면의 스티커 선택 버튼에 넣는 작은 그림.
pub fn sticker_icon(sticker: Sticker) -> String {
    let mut out = String::with_capacity(512);
    out.push_str(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="73 27 26 26">"#);
    parts::sticker(&mut out, sticker);
    out.push_str("</svg>");
    out
}

#[cfg(test)]
mod tests {
    use battery_core::THEMES;

    use super::*;

    fn battery(percent: u8, plugged: bool) -> Battery {
        Battery::new(Level::new(percent), plugged)
    }

    /// 여는 태그와 닫는 태그의 짝이 맞는지 센다.
    fn is_balanced(svg: &str) -> bool {
        let mut depth = 0i32;
        let mut rest = svg;
        while let Some(start) = rest.find('<') {
            let end = start + rest[start..].find('>').expect("닫히지 않은 태그");
            let tag = &rest[start..=end];
            if tag.starts_with("</") {
                depth -= 1;
            } else if !tag.ends_with("/>") {
                depth += 1;
            }
            if depth < 0 {
                return false;
            }
            rest = &rest[end + 1..];
        }
        depth == 0
    }

    #[test]
    fn hidden_offset_covers_the_whole_body() {
        assert_eq!(hidden_offset(Level::FULL), -4.0);
        assert_eq!(hidden_offset(Level::EMPTY), 84.0);
    }

    #[test]
    fn every_drawing_is_well_formed() {
        for theme in THEMES.iter() {
            for sticker in [None, Some(Sticker::Ribbon), Some(Sticker::Star), Some(Sticker::Heart)] {
                let look = Look { sticker, ..Look::of_theme(theme) };
                for (percent, plugged) in [(0, false), (5, false), (40, false), (80, false), (30, true), (100, true)] {
                    let b = battery(percent, plugged);
                    for svg in [
                        buddy(look, b, Fill::Baked, true),
                        buddy(look, b, Fill::Live, true),
                        status_pill(look, b),
                    ] {
                        assert!(is_balanced(&svg), "{}: {svg}", theme.id);
                    }
                }
            }
        }
        for sticker in Sticker::ALL {
            assert!(is_balanced(&sticker_icon(sticker)));
        }
    }

    #[test]
    fn live_drawing_does_not_change_with_level_alone() {
        let look = Look::of_theme(&THEMES[0]);
        // 둘 다 "기분 좋아요" 구간이라 표정이 같다.
        assert_eq!(
            buddy(look, battery(70, false), Fill::Live, true),
            buddy(look, battery(90, false), Fill::Live, true),
        );
        assert_ne!(
            buddy(look, battery(70, false), Fill::Baked, true),
            buddy(look, battery(90, false), Fill::Baked, true),
        );
    }

    #[test]
    fn charging_effects_only_while_charging() {
        let look = Look::of_theme(&THEMES[0]);
        assert!(buddy(look, battery(30, true), Fill::Baked, true).contains("class=\"bolt\""));
        assert!(!buddy(look, battery(30, true), Fill::Baked, false).contains("class=\"bolt\""));
        assert!(!buddy(look, battery(30, false), Fill::Baked, true).contains("class=\"bolt\""));
    }

    #[test]
    fn pill_battery_turns_red_when_hungry() {
        let look = Look::of_theme(&THEMES[0]);
        assert!(status_pill(look, battery(5, false)).contains("#E24B4A"));
        assert!(!status_pill(look, battery(50, false)).contains("#E24B4A"));
    }

    #[test]
    fn silhouette_keeps_the_shape_but_drops_the_colors() {
        for theme in THEMES.iter() {
            let look = Look::of_theme(theme);
            let svg = silhouette(look, battery(40, false));
            assert!(is_balanced(&svg));
            // 테마 색은 하나도 남지 않는다.
            assert!(!svg.contains(theme.palette.fill), "{}", theme.id);
            assert!(!svg.contains(theme.palette.outline), "{}", theme.id);
            // 빈 부분과 찬 부분이 서로 다른 밝기다.
            assert!(svg.contains(MONO_EMPTY) && svg.contains(MONO.fill));
        }
    }

    #[test]
    fn silhouette_shows_a_bolt_only_while_charging() {
        let look = Look::of_theme(&THEMES[0]);
        assert!(silhouette(look, battery(40, true)).contains("M106 8"));
        assert!(!silhouette(look, battery(40, false)).contains("M106 8"));
    }
}
