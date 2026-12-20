mod character;
mod device;
#[cfg(target_os = "ios")]
mod ios_scene;
#[cfg(target_os = "ios")]
mod photos;
mod store;
mod wallpaper;
mod widget;

use battery_art::Look;
use battery_core::{Battery, Level, Mood, Sticker, Style, THEMES, style::MAX_CAPTION_CHARS};
use character::{Buddy, StatusPill, StickerIcon};
use dioxus::prelude::*;
use wallpaper::WallpaperPanel;

const CSS: &str = include_str!("../assets/main.css");

#[cfg(feature = "desktop")]
fn main() {
    use dioxus::desktop::{Config, LogicalSize, WindowBuilder};

    // 맥 미리보기는 아이폰과 비슷한 세로 창으로 띄운다.
    let window = WindowBuilder::new()
        .with_title("말랑 배터리")
        .with_inner_size(LogicalSize::new(390.0, 800.0));
    dioxus::LaunchBuilder::desktop()
        .with_cfg(Config::new().with_window(window))
        .launch(App);
}

#[cfg(not(feature = "desktop"))]
fn main() {
    let config = dioxus::mobile::Config::new();
    #[cfg(target_os = "ios")]
    let config = ios_scene::install(config);
    dioxus::LaunchBuilder::mobile().with_cfg(config).launch(App);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Themes,
    Decorate,
    Wallpaper,
    Test,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Themes, Tab::Decorate, Tab::Wallpaper, Tab::Test];

    fn label(self) -> &'static str {
        match self {
            Tab::Themes => "테마",
            Tab::Decorate => "꾸미기",
            Tab::Wallpaper => "배경화면",
            Tab::Test => "테스트",
        }
    }
}

#[component]
fn App() -> Element {
    // 기기가 실제 값을 알려 주면 그것을 쓰고, 모르면(시뮬레이터, 맥 미리보기)
    // "테스트" 탭에서 손으로 정한 값을 쓴다.
    let real = device::use_battery();
    let percent = use_signal(|| 72u8);
    let plugged = use_signal(|| false);
    let look = use_signal(store::load);
    let mut tab = use_signal(|| Tab::Themes);

    let battery = use_memo(move || real().unwrap_or_else(|| Battery::new(Level::new(percent()), plugged())));
    use_saving(look, battery);
    let battery = battery();
    let mood = Mood::of(battery);
    let current = look();
    let p = current.palette();
    // 실제 값이 있으면 테스트 탭은 쓸모가 없으니 숨기고, 거기 머물러 있었다면
    // 테마 탭으로 돌려보낸다.
    let has_real = real().is_some();
    let tabs = Tab::ALL
        .into_iter()
        .filter(move |item| *item != Tab::Test || !has_real);
    let shown = if tab() == Tab::Test && has_real { Tab::Themes } else { tab() };

    rsx! {
        // 노치와 홈 막대 영역까지 화면을 쓰고, 여백은 CSS의 safe-area 값으로 직접 잡는다.
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover",
        }
        style { "{CSS}" }
        main {
            class: "app",
            style: "--bg:{p.bg}; --fill:{p.fill}; --outline:{p.outline}; --ink:{p.ink};",

            header { class: "header",
                h1 { class: "title", "말랑 배터리" }
                StatusPill { look: Look::from(&current), battery }
            }

            section { class: "stage",
                Twinkles {}
                Buddy { look: Look::from(&current), battery, mini: false }
                p { class: "percent",
                    // iOS 17부터 앱에게는 잔량을 5% 단위로 반올림해서만 알려 준다.
                    // 상단바의 숫자와 2%쯤 다를 수 있으니 어림값임을 밝힌다.
                    if has_real {
                        span { class: "about", "약" }
                    }
                    "{battery.level.percent()}%"
                }
                p { class: "mood", "{mood.message()}" }
                if let Some(caption) = current.caption_shown() {
                    p { class: "caption", "{caption}" }
                }
            }

            nav { class: "tabs",
                for item in tabs {
                    button {
                        key: "{item:?}",
                        class: if shown == item { "tab selected" } else { "tab" },
                        onclick: move |_| tab.set(item),
                        "{item.label()}"
                    }
                }
            }

            {
                match shown {
                    Tab::Themes => rsx! { ThemePanel { look } },
                    Tab::Decorate => rsx! { DecoratePanel { look } },
                    Tab::Wallpaper => rsx! { WallpaperPanel { look } },
                    Tab::Test => rsx! { TestPanel { percent, plugged } },
                }
            }
        }
    }
}

/// 꾸민 모습이나 배터리 상태가 바뀔 때마다 저장하고, 위젯도 따라 바뀌게 한다.
fn use_saving(look: Signal<Style>, battery: Memo<Battery>) {
    // 위젯에게는 변화가 잠잠해진 뒤에 한 번만 알린다. 슬라이더를 끌거나 글자를
    // 치는 동안 매번 다시 그리게 하면 낭비다.
    let mut latest = use_signal(|| 0u32);
    use_effect(move || {
        store::save(&look.read(), battery());

        let ticket = latest.peek().wrapping_add(1);
        latest.set(ticket);
        #[cfg(target_os = "ios")]
        spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            if *latest.peek() == ticket {
                widget::reload();
            }
        });
        #[cfg(not(target_os = "ios"))]
        widget::reload();
    });
}

/// 무대 배경에 흩어져 반짝이는 장식.
#[component]
fn Twinkles() -> Element {
    const STAR: &str = "M0 -6 Q1 -1 6 0 Q1 1 0 6 Q-1 1 -6 0 Q-1 -1 0 -6 Z";
    const HEART: &str = "M0 5 C-8 0 -6 -7 0 -3 C6 -7 8 0 0 5 Z";
    let spots = [
        ("t1", STAR),
        ("t2", HEART),
        ("t3", STAR),
        ("t4", STAR),
        ("t5", HEART),
    ];

    rsx! {
        div { class: "twinkles", "aria-hidden": "true",
            for (name, shape) in spots {
                svg { key: "{name}", class: "twinkle {name}", view_box: "-8 -8 16 16",
                    path { d: shape, fill: "#FFFFFF" }
                }
            }
        }
    }
}

/// 테마 목록. 고르면 캐릭터와 색이 함께 바뀐다.
#[component]
fn ThemePanel(mut look: Signal<Style>) -> Element {
    let selected = look.read().theme().id;
    let sample = Battery::new(Level::new(70), false);

    rsx! {
        section { class: "panel",
            div { class: "theme-grid",
                for item in THEMES.iter() {
                    button {
                        key: "{item.id}",
                        class: if item.id == selected { "chip selected" } else { "chip" },
                        style: "--chip-bg:{item.palette.bg}; --chip-outline:{item.palette.outline}; --chip-ink:{item.palette.ink};",
                        onclick: move |_| look.write().apply_theme(item),
                        Buddy { look: Look::of_theme(item), battery: sample, mini: true }
                        "{item.name}"
                    }
                }
            }
        }
    }
}

/// 꾸미기: 색상, 스티커, 한 줄 문구.
#[component]
fn DecoratePanel(mut look: Signal<Style>) -> Element {
    let current = look();
    let stickers = std::iter::once(None).chain(Sticker::ALL.into_iter().map(Some));

    rsx! {
        section { class: "panel",
            h2 { "색상" }
            div { class: "swatches",
                for item in THEMES.iter() {
                    button {
                        key: "{item.id}",
                        class: if item.id == current.color().id { "swatch selected" } else { "swatch" },
                        style: "--sw-fill:{item.palette.fill}; --sw-outline:{item.palette.outline};",
                        aria_label: "{item.name} 색",
                        onclick: move |_| look.write().set_color(item),
                    }
                }
            }

            h2 { "스티커" }
            div { class: "picks",
                for option in stickers {
                    button {
                        key: "{option:?}",
                        class: if option == current.sticker { "pick selected" } else { "pick" },
                        onclick: move |_| look.write().sticker = option,
                        if let Some(sticker) = option {
                            StickerIcon { sticker }
                            "{sticker.name()}"
                        } else {
                            span { class: "no-sticker" }
                            "없음"
                        }
                    }
                }
            }

            h2 { "한 줄 문구" }
            // 값을 되써넣지 않는다: 한글 조합 중에 값을 건드리면 입력이 끊긴다.
            input {
                class: "caption-input",
                r#type: "text",
                maxlength: "{MAX_CAPTION_CHARS}",
                placeholder: "오늘도 힘내자",
                aria_label: "한 줄 문구",
                initial_value: "{current.caption()}",
                oninput: move |event| look.write().set_caption(&event.value()),
            }
        }
    }
}

/// 실제 배터리 대신 잔량과 충전 상태를 손으로 바꿔 보는 곳.
#[component]
fn TestPanel(mut percent: Signal<u8>, mut plugged: Signal<bool>) -> Element {
    rsx! {
        section { class: "panel",
            h2 { "배터리 잔량" }
            input {
                r#type: "range",
                min: "0",
                max: "100",
                step: "1",
                value: "{percent}",
                aria_label: "배터리 잔량",
                oninput: move |event| {
                    if let Ok(value) = event.value().parse::<u8>() {
                        percent.set(value);
                    }
                },
            }
            button {
                class: if plugged() { "plug on" } else { "plug" },
                onclick: move |_| plugged.toggle(),
                if plugged() { "충전기 뽑기" } else { "충전기 꽂기" }
            }
        }
    }
}
