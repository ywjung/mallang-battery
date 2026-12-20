//! 캐릭터 그림을 화면에 올리는 컴포넌트.
//!
//! 그림 자체는 `battery-art`가 SVG 문자열로 만들고(위젯과 배경화면도 같은
//! 그림을 쓴다), 여기서는 그것을 화면에 넣고 움직임을 붙인다.

use battery_art::{Fill, Look, buddy, hidden_offset, status_pill, sticker_icon};
use battery_core::{Battery, Mood, Sticker};
use dioxus::prelude::*;

/// `mini`는 테마 목록에 쓰는 작은 그림으로, 움직이지 않는다.
#[component]
pub fn Buddy(look: Look, battery: Battery, mini: bool) -> Element {
    let class = if mini {
        "buddy mini"
    } else {
        match Mood::of(battery) {
            Mood::Charging => "buddy bounce",
            Mood::Hungry => "buddy sway",
            Mood::Okay | Mood::Happy | Mood::Full => "buddy idle",
        }
    };
    // 큰 그림은 잔량을 CSS 변수로 넘긴다. 잔량만 바뀔 때는 그림 문자열이
    // 그대로라서 화면의 SVG가 유지되고, 물 높이만 출렁이며 따라온다.
    let (svg, hidden) = if mini {
        (buddy(look, battery, Fill::Baked, false), None)
    } else {
        (buddy(look, battery, Fill::Live, true), Some(hidden_offset(battery.level)))
    };
    let style = hidden.map(|px| format!("--hidden:{px:.2}px")).unwrap_or_default();

    rsx! {
        div { class: "{class}", style: "{style}", "aria-hidden": "true", dangerous_inner_html: "{svg}" }
    }
}

/// 아이폰 상단바 오른쪽(신호·와이파이·배터리)을 본뜬 알약.
#[component]
pub fn StatusPill(look: Look, battery: Battery) -> Element {
    let svg = status_pill(look, battery);
    rsx! {
        div { class: "status-pill", "aria-hidden": "true", dangerous_inner_html: "{svg}" }
    }
}

/// 꾸미기 화면의 스티커 선택 버튼에 넣는 작은 그림.
#[component]
pub fn StickerIcon(sticker: Sticker) -> Element {
    let svg = sticker_icon(sticker);
    rsx! {
        span { class: "sticker-icon", "aria-hidden": "true", dangerous_inner_html: "{svg}" }
    }
}
