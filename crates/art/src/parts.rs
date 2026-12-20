//! 캐릭터를 이루는 조각들. 모두 120×120 좌표계에 그린다.

use std::fmt::Write;

use battery_core::{Battery, Character, Mood, Palette, Sticker};

use crate::{Fill, Look, hidden_offset};

/// 물결 한 장. 가로로 40만큼 흘러도 몸통(20~100)을 덮도록 양옆이 넉넉하다.
const WAVE: &str = "M-20 28 q10 -4 20 0 t20 0 t20 0 t20 0 t20 0 t20 0 V112 H-20 Z";

/// 충전 중에 캐릭터 옆에서 떠오르는 반짝이 모양.
const SPARKLE: &str = "M0 -5 Q0.8 -0.8 5 0 Q0.8 0.8 0 5 Q-0.8 0.8 -5 0 Q-0.8 -0.8 0 -5 Z";

fn body_radius(character: Character) -> u32 {
    match character {
        Character::Chick | Character::Sprout => 40,
        Character::Bear | Character::Cat | Character::Bunny | Character::Puppy => 26,
    }
}

/// 몸통 모양은 캐릭터마다 정해져 있어서, 같은 캐릭터가 한 화면에 여러 번
/// 나와도 같은 id를 써도 된다.
fn clip_id(character: Character) -> &'static str {
    match character {
        Character::Bear => "clip-bear",
        Character::Cat => "clip-cat",
        Character::Chick => "clip-chick",
        Character::Bunny => "clip-bunny",
        Character::Puppy => "clip-puppy",
        Character::Sprout => "clip-sprout",
    }
}

/// 캐릭터 한 마리. 다른 그림 안에 넣을 때는 바깥에서 `transform`으로 옮기고 줄인다.
pub fn body(out: &mut String, look: Look, battery: Battery, fill: Fill) {
    body_on(out, look, battery, fill, "#FFFFFF");
}

/// `body`와 같되, 몸통에서 아직 차지 않은 부분의 색(`empty`)을 고른다.
pub fn body_on(out: &mut String, look: Look, battery: Battery, fill: Fill, empty: &str) {
    let p = look.palette;
    let radius = body_radius(look.character);
    let clip = clip_id(look.character);
    let outline = p.outline;

    let _ = write!(
        out,
        r##"<defs><clipPath id="{clip}"><rect x="20" y="28" width="80" height="80" rx="{radius}"/></clipPath></defs>"##
    );

    behind(out, look.character, p);

    let _ = write!(
        out,
        r##"<rect x="20" y="28" width="80" height="80" rx="{radius}" fill="{empty}"/><g clip-path="url(#{clip})">"##
    );
    match fill {
        Fill::Baked => {
            let hidden = hidden_offset(battery.level);
            let _ = write!(out, r##"<g transform="translate(0 {hidden:.2})">"##);
        }
        Fill::Live => out.push_str(r##"<g class="level">"##),
    }
    let _ = write!(out, r##"<path class="wave" d="{WAVE}" fill="{}"/></g>"##, p.fill);
    // 왼쪽 위의 반짝이는 광택.
    out.push_str(
        r##"<path d="M30 52 Q31 39 43 35" fill="none" stroke="#FFFFFF" stroke-width="3.5" stroke-linecap="round" opacity="0.7"/></g>"##,
    );
    let _ = write!(
        out,
        r##"<rect x="20" y="28" width="80" height="80" rx="{radius}" fill="none" stroke="{outline}" stroke-width="2"/>"##
    );

    front(out, look.character, p);
    face(out, Mood::of(battery), p.ink);

    if let Some(kind) = look.sticker {
        out.push_str(r##"<g transform="rotate(12 86 40)">"##);
        sticker(out, kind);
        out.push_str("</g>");
    }
}

/// 충전 중에 붙는 번개와 반짝이.
pub fn charging_effects(out: &mut String) {
    out.push_str(
        r##"<path class="bolt" d="M106 8 L97 22 H103 L100 33 L110 18 H104 Z" fill="#EF9F27" stroke="#854F0B" stroke-width="1.5" stroke-linejoin="round"/>"##,
    );
    for (x, y, delay) in [(10, 70, "0"), (112, 84, "0.5"), (14, 34, "1")] {
        let _ = write!(
            out,
            r##"<g transform="translate({x} {y})"><path class="sparkle" style="animation-delay:{delay}s" d="{SPARKLE}" fill="#FAC775" stroke="#BA7517" stroke-width="1" stroke-linejoin="round"/></g>"##
        );
    }
}

/// 몸통 뒤로 들어가는 귀·볏·잎.
fn behind(out: &mut String, character: Character, p: Palette) {
    let (soft, outline, blush) = (p.soft, p.outline, p.blush);
    let _ = match character {
        Character::Bear => write!(
            out,
            r##"<circle cx="34" cy="32" r="12" fill="{soft}" stroke="{outline}" stroke-width="2"/><circle cx="86" cy="32" r="12" fill="{soft}" stroke="{outline}" stroke-width="2"/>"##
        ),
        Character::Cat => write!(
            out,
            r##"<path d="M26 44 L30 14 L52 32 Z" fill="{soft}" stroke="{outline}" stroke-width="2" stroke-linejoin="round"/><path d="M94 44 L90 14 L68 32 Z" fill="{soft}" stroke="{outline}" stroke-width="2" stroke-linejoin="round"/>"##
        ),
        Character::Chick => write!(
            out,
            r##"<path d="M54 28 Q52 14 60 16 Q58 8 68 12 Q66 20 66 28" fill="{soft}" stroke="{outline}" stroke-width="2" stroke-linejoin="round"/>"##
        ),
        Character::Bunny => write!(
            out,
            r##"<ellipse cx="44" cy="21" rx="8" ry="18" transform="rotate(-8 44 21)" fill="{soft}" stroke="{outline}" stroke-width="2"/><ellipse cx="76" cy="21" rx="8" ry="18" transform="rotate(8 76 21)" fill="{soft}" stroke="{outline}" stroke-width="2"/><ellipse cx="44" cy="22" rx="3.5" ry="11" transform="rotate(-8 44 22)" fill="{blush}"/><ellipse cx="76" cy="22" rx="3.5" ry="11" transform="rotate(8 76 22)" fill="{blush}"/>"##
        ),
        Character::Puppy => Ok(()),
        Character::Sprout => write!(
            out,
            r##"<path d="M60 30 V16" fill="none" stroke="{outline}" stroke-width="2" stroke-linecap="round"/><path d="M60 17 Q50 3 38 10 Q46 22 60 17 Z" fill="{soft}" stroke="{outline}" stroke-width="2" stroke-linejoin="round"/><path d="M60 17 Q70 3 82 10 Q74 22 60 17 Z" fill="{soft}" stroke="{outline}" stroke-width="2" stroke-linejoin="round"/>"##
        ),
    };
}

/// 몸통 위에 얹히는 부분: 볼터치, 수염, 늘어진 귀.
fn front(out: &mut String, character: Character, p: Palette) {
    let (soft, outline, blush) = (p.soft, p.outline, p.blush);
    if character != Character::Cat {
        let _ = write!(
            out,
            r##"<circle cx="38" cy="78" r="5" fill="{blush}"/><circle cx="82" cy="78" r="5" fill="{blush}"/>"##
        );
    }
    let _ = match character {
        Character::Cat => write!(
            out,
            r##"<path d="M30 76 L40 77 M30 82 L40 81 M90 76 L80 77 M90 82 L80 81" stroke="{outline}" stroke-width="1.5" stroke-linecap="round"/>"##
        ),
        Character::Puppy => write!(
            out,
            r##"<ellipse cx="21" cy="52" rx="9" ry="19" transform="rotate(10 21 52)" fill="{soft}" stroke="{outline}" stroke-width="2"/><ellipse cx="99" cy="52" rx="9" ry="19" transform="rotate(-10 99 52)" fill="{soft}" stroke="{outline}" stroke-width="2"/>"##
        ),
        Character::Bear | Character::Chick | Character::Bunny | Character::Sprout => Ok(()),
    };
}

fn face(out: &mut String, mood: Mood, ink: &str) {
    out.push_str(r##"<g class="eyes">"##);
    // 기분 좋은 충전·완충 상태에서는 눈을 감고 웃는다.
    let _ = if matches!(mood, Mood::Charging | Mood::Full) {
        write!(
            out,
            r##"<path d="M42 70 Q47 63 52 70 M68 70 Q73 63 78 70" fill="none" stroke="{ink}" stroke-width="2.5" stroke-linecap="round"/>"##
        )
    } else {
        // 검은 눈동자 위에 반짝임을 얹는다.
        write!(
            out,
            r##"<circle cx="47" cy="68" r="4" fill="{ink}"/><circle cx="73" cy="68" r="4" fill="{ink}"/><circle cx="48.4" cy="66.6" r="1.4" fill="#FFFFFF"/><circle cx="74.4" cy="66.6" r="1.4" fill="#FFFFFF"/>"##
        )
    };
    out.push_str("</g>");

    if mood == Mood::Hungry {
        out.push_str(r##"<path d="M79 73 Q83 80 79 82 Q75 80 79 73 Z" fill="#85B7EB"/>"##);
    }

    let mouth = match mood {
        Mood::Hungry => "M52 83 Q60 75 68 83",
        Mood::Okay => "M54 80 L66 80",
        Mood::Happy => "M52 77 Q60 85 68 77",
        Mood::Charging => "M53 77 Q60 90 67 77 Z",
        Mood::Full => "M50 76 Q60 88 70 76",
    };
    let mouth_fill = if mood == Mood::Charging { ink } else { "none" };
    let _ = write!(
        out,
        r##"<path d="{mouth}" fill="{mouth_fill}" stroke="{ink}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>"##
    );
}

/// (86, 40)을 중심으로 한 스티커 그림. 색은 테마와 무관하게 고정이다.
pub fn sticker(out: &mut String, sticker: Sticker) {
    out.push_str(match sticker {
        Sticker::Ribbon => {
            r##"<path d="M86 40 L75 33 Q73 40 75 47 Z M86 40 L97 33 Q99 40 97 47 Z" fill="#F09595" stroke="#A32D2D" stroke-width="1.5" stroke-linejoin="round"/><circle cx="86" cy="40" r="3.2" fill="#E24B4A" stroke="#A32D2D" stroke-width="1.5"/>"##
        }
        Sticker::Star => {
            r##"<path d="M86 30 L88.65 36.36 L95.51 36.91 L90.28 41.39 L91.88 48.09 L86 44.5 L80.12 48.09 L81.72 41.39 L76.49 36.91 L83.35 36.36 Z" fill="#FAC775" stroke="#854F0B" stroke-width="1.5" stroke-linejoin="round"/>"##
        }
        Sticker::Heart => {
            r##"<path d="M86 48 C75 41 78 31 86 36.5 C94 31 97 41 86 48 Z" fill="#E24B4A" stroke="#A32D2D" stroke-width="1.5" stroke-linejoin="round"/>"##
        }
    });
}
