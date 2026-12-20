//! 상단바 꾸미기용 배경화면 탭.
//!
//! iOS는 앱이 상단바의 배터리 아이콘을 바꾸게 두지 않는다. 그래서 그 자리에
//! 알약과 캐릭터를 그린 배경화면을 만들어 주고, 진짜 아이콘이 그 위에 얹히게 한다.
//! "화면에 맞춰 보기"는 그림을 화면 가득 깔아서, 진짜 상단바와 어긋나지 않는지
//! 저장하기 전에 눈으로 맞춰 볼 수 있게 한다.

use battery_art::{Look, Screen, wallpaper};
use battery_core::Style;
use dioxus::prelude::*;

/// 화면 크기를 알 수 없는 곳(맥 미리보기)에서 대신 쓰는 아이폰 한 대.
const SAMPLE_SCREEN: Screen = Screen { width: 402.0, height: 874.0, safe_top: 62.0, scale: 3.0 };

fn screen() -> Screen {
    #[cfg(target_os = "ios")]
    if let Some(screen) = crate::ios_scene::screen() {
        return screen;
    }
    SAMPLE_SCREEN
}

fn drawing(style: &Style, screen: Screen) -> String {
    let (dx, dy) = style.nudge();
    wallpaper(Look::from(style), screen, (dx.into(), dy.into()))
}

#[component]
pub fn WallpaperPanel(look: Signal<Style>) -> Element {
    let mut fitting = use_signal(|| false);

    rsx! {
        section { class: "panel",
            h2 { "상단바 꾸미기" }
            p { class: "hint",
                "아이폰은 앱이 상단바의 배터리 아이콘을 바꾸지 못하게 해요. "
                "대신 그 자리에 딱 맞춘 배경화면을 만들어서, 진짜 아이콘이 알약 위에 얹히게 해요."
            }
            ol { class: "steps",
                li { "화면에 맞춰 보고, 어긋나면 화살표로 알약을 옮겨요." }
                li { "사진에 저장해요." }
                li { "설정 › 배경화면에서 저장한 사진을 골라요. 확대하지 말고 그대로 두세요." }
            }
            button { class: "plug", onclick: move |_| fitting.set(true), "화면에 맞춰 보기" }
        }
        if fitting() {
            Fitting { look, on_close: move |_| fitting.set(false) }
        }
    }
}

/// 배경화면을 화면 가득 깔고, 진짜 상단바에 맞춰 보는 화면.
#[component]
fn Fitting(mut look: Signal<Style>, on_close: EventHandler<()>) -> Element {
    let screen = screen();
    let svg = drawing(&look.read(), screen);
    let notice = use_signal(|| None::<&'static str>);
    let arrows = [("←", "왼쪽으로", -1, 0), ("↑", "위로", 0, -1), ("↓", "아래로", 0, 1), ("→", "오른쪽으로", 1, 0)];

    rsx! {
        div { class: "fitting",
            div { class: "fitting-wall", "aria-hidden": "true", dangerous_inner_html: "{svg}" }
            div { class: "fitting-tools",
                p { class: "fitting-help", "상단바 아이콘이 알약 안에 오도록 맞춰 주세요" }
                div { class: "nudges",
                    for (arrow, label, dx, dy) in arrows {
                        button {
                            key: "{label}",
                            class: "nudge",
                            aria_label: "{label}",
                            onclick: move |_| look.write().nudge_by(dx, dy),
                            "{arrow}"
                        }
                    }
                    button { class: "nudge reset", onclick: move |_| look.write().reset_nudge(), "처음 자리" }
                }
                if let Some(text) = notice() {
                    p { class: "fitting-notice", role: "status", "{text}" }
                }
                div { class: "fitting-actions",
                    button { class: "plug", onclick: move |_| on_close.call(()), "닫기" }
                    if cfg!(target_os = "ios") {
                        button {
                            class: "plug on",
                            onclick: move |_| save(&look.read(), screen, notice),
                            "사진에 저장"
                        }
                    }
                }
            }
        }
    }
}

/// 기기 화면 픽셀 크기 그대로 구워서 사진 앱에 넣는다.
#[cfg(target_os = "ios")]
fn save(style: &Style, screen: Screen, mut notice: Signal<Option<&'static str>>) {
    use crate::photos::{self, Status};

    let Some(image) = battery_art::png(&drawing(style, screen), screen.pixel_width()) else {
        notice.set(Some("그림을 만들지 못했어요"));
        return;
    };
    photos::save(&image);
    notice.set(Some("저장하는 중…"));

    // 결과는 UIKit이 나중에 알려 준다. 처음에는 사용자가 허용 여부를 고르는 동안 기다린다.
    spawn(async move {
        while photos::status() == Status::Saving {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        }
        notice.set(Some(match photos::status() {
            Status::Saved => "사진에 저장했어요. 설정 › 배경화면에서 골라 주세요",
            _ => "저장하지 못했어요. 설정에서 사진 추가를 허용해 주세요",
        }));
    });
}

#[cfg(not(target_os = "ios"))]
fn save(_style: &Style, _screen: Screen, _notice: Signal<Option<&'static str>>) {}
