use crate::theme::{self, Palette, THEMES, Theme};

/// 한 줄 문구의 최대 글자 수.
pub const MAX_CAPTION_CHARS: usize = 20;

/// 배경화면의 알약을 한쪽으로 옮길 수 있는 최대 거리(pt).
pub const MAX_NUDGE: i8 = 40;

/// 캐릭터 머리에 붙이는 장식.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sticker {
    Ribbon,
    Star,
    Heart,
}

impl Sticker {
    pub const ALL: [Sticker; 3] = [Sticker::Ribbon, Sticker::Star, Sticker::Heart];

    /// 저장할 때 쓰는 이름. 화면에 보이는 이름과 달리 바뀌지 않는다.
    pub fn id(self) -> &'static str {
        match self {
            Sticker::Ribbon => "ribbon",
            Sticker::Star => "star",
            Sticker::Heart => "heart",
        }
    }

    pub fn find(id: &str) -> Option<Sticker> {
        Sticker::ALL.into_iter().find(|sticker| sticker.id() == id)
    }

    pub fn name(self) -> &'static str {
        match self {
            Sticker::Ribbon => "리본",
            Sticker::Star => "별",
            Sticker::Heart => "하트",
        }
    }
}

/// 사용자가 꾸민 결과. 캐릭터와 색은 서로 다른 테마에서 빌려 올 수 있다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Style {
    theme: &'static Theme,
    color: &'static Theme,
    pub sticker: Option<Sticker>,
    caption: String,
    /// 배경화면의 알약을 기본 자리에서 (오른쪽, 아래)로 옮긴 거리(pt).
    nudge: (i8, i8),
}

impl Default for Style {
    fn default() -> Style {
        Style {
            theme: &THEMES[0],
            color: &THEMES[0],
            sticker: None,
            caption: String::new(),
            nudge: (0, 0),
        }
    }
}

impl Style {
    /// 캐릭터를 정하는 테마.
    pub fn theme(&self) -> &'static Theme {
        self.theme
    }

    /// 색을 빌려 온 테마.
    pub fn color(&self) -> &'static Theme {
        self.color
    }

    pub fn palette(&self) -> Palette {
        self.color.palette
    }

    /// 테마를 고르면 캐릭터와 색이 함께 바뀐다. 스티커와 문구는 그대로 둔다.
    pub fn apply_theme(&mut self, theme: &'static Theme) {
        self.theme = theme;
        self.color = theme;
    }

    /// 캐릭터는 그대로 두고 색만 다른 테마의 것으로 바꾼다.
    pub fn set_color(&mut self, theme: &'static Theme) {
        self.color = theme;
    }

    /// 입력창에 그대로 돌려줄 문구. 앞뒤 공백이 남아 있을 수 있다.
    pub fn caption(&self) -> &str {
        &self.caption
    }

    /// 화면에 보여 줄 문구. 공백뿐이면 `None`.
    pub fn caption_shown(&self) -> Option<&str> {
        let trimmed = self.caption.trim();
        (!trimmed.is_empty()).then_some(trimmed)
    }

    /// 줄바꿈 같은 제어 문자는 버리고 `MAX_CAPTION_CHARS` 글자까지만 받는다.
    /// 입력 도중에 불리므로 끝 공백은 여기서 자르지 않는다.
    pub fn set_caption(&mut self, text: &str) {
        self.caption = text
            .chars()
            .filter(|c| !c.is_control())
            .take(MAX_CAPTION_CHARS)
            .collect();
    }

    pub fn nudge(&self) -> (i8, i8) {
        self.nudge
    }

    /// 알약을 (오른쪽, 아래)로 더 옮긴다. `MAX_NUDGE`를 넘지 않는다.
    pub fn nudge_by(&mut self, dx: i8, dy: i8) {
        let step = |now: i8, by: i8| now.saturating_add(by).clamp(-MAX_NUDGE, MAX_NUDGE);
        self.nudge = (step(self.nudge.0, dx), step(self.nudge.1, dy));
    }

    pub fn reset_nudge(&mut self) {
        self.nudge = (0, 0);
    }

    /// 저장용 글로 바꾼다. 한 줄에 `이름=값` 하나씩이다.
    /// 문구에는 줄바꿈이 들어갈 수 없으므로(`set_caption`) 줄이 깨지지 않는다.
    pub fn encode(&self) -> String {
        format!(
            "theme={}\ncolor={}\nsticker={}\ncaption={}\nnudge={},{}\n",
            self.theme.id,
            self.color.id,
            self.sticker.map_or("", Sticker::id),
            self.caption,
            self.nudge.0,
            self.nudge.1,
        )
    }

    /// `encode`가 만든 글을 되읽는다. 모르는 줄이나 없어진 테마는 건너뛰고
    /// 그 항목만 기본값으로 둔다. 저장된 것이 낡았다고 꾸민 것 전체를 버리지 않는다.
    pub fn decode(text: &str) -> Style {
        let mut style = Style::default();
        let mut color = None;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match key {
                "theme" => {
                    if let Some(found) = theme::find(value) {
                        style.theme = found;
                    }
                }
                "color" => color = theme::find(value),
                "sticker" => style.sticker = Sticker::find(value),
                "caption" => style.set_caption(value),
                "nudge" => {
                    let parsed = value.split_once(',').and_then(|(dx, dy)| Some((dx.parse().ok()?, dy.parse().ok()?)));
                    if let Some((dx, dy)) = parsed {
                        style.nudge_by(dx, dy);
                    }
                }
                _ => {}
            }
        }
        // 색을 따로 고른 적이 없으면 캐릭터의 테마 색을 따른다.
        style.color = color.unwrap_or(style.theme);
        style
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_restores_what_encode_wrote() {
        let mut style = Style::default();
        style.apply_theme(&THEMES[3]);
        style.set_color(&THEMES[1]);
        style.sticker = Some(Sticker::Heart);
        style.set_caption("a=b 오늘도 힘내자 ");
        style.nudge_by(-3, 5);

        assert_eq!(Style::decode(&style.encode()), style);
        assert_eq!(Style::decode(&Style::default().encode()), Style::default());
    }

    #[test]
    fn decode_keeps_what_it_understands() {
        let style = Style::decode("theme=no-such-theme\nwhat\nfuture=1\nsticker=star\ncaption=안녕\n");
        assert_eq!(style.theme(), &THEMES[0]);
        assert_eq!(style.sticker, Some(Sticker::Star));
        assert_eq!(style.caption_shown(), Some("안녕"));
        assert_eq!(Style::decode(""), Style::default());
    }

    #[test]
    fn nudge_stays_within_the_limit() {
        let mut style = Style::default();
        style.nudge_by(100, -100);
        style.nudge_by(100, -100);
        assert_eq!(style.nudge(), (MAX_NUDGE, -MAX_NUDGE));
        assert_eq!(Style::decode("nudge=120,-128\n").nudge(), (MAX_NUDGE, -MAX_NUDGE));
        assert_eq!(Style::decode("nudge=x,1\n").nudge(), (0, 0));
        style.reset_nudge();
        assert_eq!(style.nudge(), (0, 0));
    }

    #[test]
    fn decode_without_color_follows_the_theme() {
        let style = Style::decode("theme=mint-cat\n");
        assert_eq!(style.color().id, "mint-cat");
    }

    #[test]
    fn default_style_is_first_theme_undecorated() {
        let style = Style::default();
        assert_eq!(style.theme(), &THEMES[0]);
        assert_eq!(style.palette(), THEMES[0].palette);
        assert_eq!(style.sticker, None);
        assert_eq!(style.caption_shown(), None);
    }

    #[test]
    fn set_color_keeps_character() {
        let mut style = Style::default();
        style.set_color(&THEMES[1]);
        assert_eq!(style.theme(), &THEMES[0]);
        assert_eq!(style.color(), &THEMES[1]);
        assert_eq!(style.palette(), THEMES[1].palette);
    }

    #[test]
    fn apply_theme_resets_color_but_keeps_decorations() {
        let mut style = Style::default();
        style.set_color(&THEMES[1]);
        style.sticker = Some(Sticker::Star);
        style.set_caption("오늘도 힘내자");

        style.apply_theme(&THEMES[2]);

        assert_eq!(style.theme(), &THEMES[2]);
        assert_eq!(style.palette(), THEMES[2].palette);
        assert_eq!(style.sticker, Some(Sticker::Star));
        assert_eq!(style.caption_shown(), Some("오늘도 힘내자"));
    }

    #[test]
    fn caption_is_limited_by_characters_not_bytes() {
        let mut style = Style::default();
        style.set_caption(&"가".repeat(MAX_CAPTION_CHARS + 5));
        assert_eq!(style.caption().chars().count(), MAX_CAPTION_CHARS);
        assert_eq!(style.caption(), "가".repeat(MAX_CAPTION_CHARS));
    }

    #[test]
    fn caption_drops_control_characters() {
        let mut style = Style::default();
        style.set_caption("안녕\n하세요\t!");
        assert_eq!(style.caption(), "안녕하세요!");
    }

    #[test]
    fn caption_keeps_trailing_space_while_typing_but_shows_trimmed() {
        let mut style = Style::default();
        style.set_caption("  오늘도 ");
        assert_eq!(style.caption(), "  오늘도 ");
        assert_eq!(style.caption_shown(), Some("오늘도"));
    }

    #[test]
    fn blank_caption_is_not_shown() {
        let mut style = Style::default();
        style.set_caption("   ");
        assert_eq!(style.caption_shown(), None);
    }

    #[test]
    fn sticker_names_are_unique() {
        for (i, a) in Sticker::ALL.iter().enumerate() {
            for b in &Sticker::ALL[i + 1..] {
                assert_ne!(a.name(), b.name());
            }
        }
    }
}
