/// 캐릭터의 생김새. 화면 쪽에서 이 값에 맞는 그림을 그린다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Character {
    Bear,
    Cat,
    Chick,
    Bunny,
    Puppy,
    Sprout,
}

/// 테마 하나가 쓰는 색. 모두 `#RRGGBB` 형식이다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// 캐릭터 뒤 카드 배경.
    pub bg: &'static str,
    /// 잔량만큼 차오르는 색.
    pub fill: &'static str,
    /// 귀·볏처럼 몸 바깥에 붙는 부분.
    pub soft: &'static str,
    /// 볼터치.
    pub blush: &'static str,
    /// 외곽선과 보조 글자.
    pub outline: &'static str,
    /// 눈·입과 큰 글자.
    pub ink: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// 저장과 위젯 연동에 쓰는 고정 식별자. 한번 내보낸 뒤에는 바꾸지 않는다.
    pub id: &'static str,
    pub name: &'static str,
    pub character: Character,
    pub palette: Palette,
}

pub const THEMES: [Theme; 6] = [
    Theme {
        id: "strawberry-bear",
        name: "딸기 곰돌이",
        character: Character::Bear,
        palette: Palette {
            bg: "#FBEAF0",
            fill: "#ED93B1",
            soft: "#F4C0D1",
            blush: "#F4C0D1",
            outline: "#993556",
            ink: "#4B1528",
        },
    },
    Theme {
        id: "mint-cat",
        name: "민트 냥이",
        character: Character::Cat,
        palette: Palette {
            bg: "#E1F5EE",
            fill: "#5DCAA5",
            soft: "#9FE1CB",
            blush: "#9FE1CB",
            outline: "#0F6E56",
            ink: "#04342C",
        },
    },
    Theme {
        id: "honey-chick",
        name: "꿀 병아리",
        character: Character::Chick,
        palette: Palette {
            bg: "#FAEEDA",
            fill: "#FAC775",
            soft: "#FAC775",
            blush: "#F5C4B3",
            outline: "#854F0B",
            ink: "#412402",
        },
    },
    Theme {
        id: "lavender-bunny",
        name: "라벤더 토끼",
        character: Character::Bunny,
        palette: Palette {
            bg: "#EEEDFE",
            fill: "#AFA9EC",
            soft: "#CECBF6",
            blush: "#F4C0D1",
            outline: "#534AB7",
            ink: "#26215C",
        },
    },
    Theme {
        id: "peach-puppy",
        name: "복숭아 강아지",
        character: Character::Puppy,
        palette: Palette {
            bg: "#FAECE7",
            fill: "#F0997B",
            soft: "#D85A30",
            blush: "#F5C4B3",
            outline: "#993C1D",
            ink: "#4A1B0C",
        },
    },
    Theme {
        id: "matcha-sprout",
        name: "말차 새싹",
        character: Character::Sprout,
        palette: Palette {
            bg: "#EAF3DE",
            fill: "#97C459",
            soft: "#C0DD97",
            blush: "#F4C0D1",
            outline: "#3B6D11",
            ink: "#173404",
        },
    },
];

pub fn find(id: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|theme| theme.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_ids_are_unique() {
        for (i, a) in THEMES.iter().enumerate() {
            for b in &THEMES[i + 1..] {
                assert_ne!(a.id, b.id);
            }
        }
    }

    #[test]
    fn each_theme_has_its_own_character_and_name() {
        for (i, a) in THEMES.iter().enumerate() {
            for b in &THEMES[i + 1..] {
                assert_ne!(a.character, b.character);
                assert_ne!(a.name, b.name);
            }
        }
    }

    #[test]
    fn find_returns_matching_theme() {
        for theme in &THEMES {
            assert_eq!(find(theme.id), Some(theme));
        }
        assert_eq!(find("no-such-theme"), None);
    }

    #[test]
    fn palette_colors_are_hex() {
        for theme in &THEMES {
            let p = theme.palette;
            for color in [p.bg, p.fill, p.soft, p.blush, p.outline, p.ink] {
                assert_eq!(color.len(), 7, "{} / {color}", theme.id);
                assert!(color.starts_with('#'), "{} / {color}", theme.id);
                assert!(
                    color[1..].chars().all(|c| c.is_ascii_hexdigit()),
                    "{} / {color}",
                    theme.id
                );
            }
        }
    }
}
