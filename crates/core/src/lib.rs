//! 말랑 배터리의 순수 Rust 코어.
//!
//! 화면이나 iOS에 의존하지 않는 규칙만 둔다: 배터리 상태, 그 상태에서
//! 나오는 캐릭터의 기분, 테마, 그리고 사용자가 꾸민 결과.

pub mod battery;
pub mod mood;
pub mod style;
pub mod theme;

pub use battery::{Battery, ChargeState, Level};
pub use mood::Mood;
pub use style::{Sticker, Style};
pub use theme::{Character, Palette, THEMES, Theme};
