//! 홈 화면·잠금 화면 위젯의 Rust 쪽.
//!
//! 위젯의 껍데기는 iOS가 Swift(WidgetKit)로만 만들게 한다. 그 껍데기가 여기
//! 있는 C 함수를 불러서, 앱과 똑같은 캐릭터 그림과 문구를 받아 간다.
//! 함수 선언은 `ios/bridge.h`와 맞춰 둔다.

use std::ffi::{CStr, CString, c_char};

use battery_art::{Fill, Look, buddy, png, silhouette};
use battery_core::{Battery, Level, Mood, Style};

/// 기기가 잔량을 알려 주지 않고 앱이 남긴 값도 없을 때 보여 줄 견본.
const SAMPLE: Battery = Battery {
    level: Level::FULL,
    state: battery_core::ChargeState::Unplugged,
};

/// 위젯에 그릴 내용 한 벌.
struct Scene {
    style: Style,
    battery: Battery,
}

impl Scene {
    /// `style`은 앱이 저장한 글, `level`과 `state`는 iOS `UIDevice`의 원시 값.
    fn new(style: &str, level: f32, state: i64) -> Scene {
        Scene {
            style: Style::decode(style),
            battery: Battery::from_device(level, state).unwrap_or(SAMPLE),
        }
    }

    /// 캐릭터 그림을 가로 `width` 픽셀 PNG로.
    fn image(&self, width: u32) -> Option<Vec<u8>> {
        png(&buddy(Look::from(&self.style), self.battery, Fill::Baked, true), width)
    }

    /// 잠금 화면용 캐릭터 그림. 색 없이 밝기만 쓴다.
    fn lock_image(&self, width: u32) -> Option<Vec<u8>> {
        png(&silhouette(Look::from(&self.style), self.battery), width)
    }

    /// 그림 말고 위젯이 알아야 할 것들. 한 줄에 `이름=값` 하나씩.
    fn info(&self) -> String {
        let p = self.style.palette();
        format!(
            "bg={}\nsoft={}\nink={}\noutline={}\npercent={}\ncharging={}\nmessage={}\ncaption={}\n",
            p.bg,
            p.soft,
            p.ink,
            p.outline,
            self.battery.level.percent(),
            Mood::of(self.battery) == Mood::Charging,
            Mood::of(self.battery).message(),
            self.style.caption_shown().unwrap_or(""),
        )
    }
}

/// C 문자열을 읽는다. null이거나 UTF-8이 아니면 빈 글로 본다.
///
/// # Safety
/// `text`는 null이거나, NUL로 끝나는 유효한 문자열이어야 한다.
unsafe fn read(text: *const c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    // SAFETY: 호출하는 쪽이 유효한 C 문자열임을 보장한다.
    unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned()
}

/// Rust가 만든 바이트 묶음. 다 쓰면 `mallang_bytes_free`로 돌려줘야 한다.
/// 만들지 못했으면 `ptr`이 null이다.
#[repr(C)]
pub struct MallangBytes {
    pub ptr: *mut u8,
    pub len: usize,
}

impl MallangBytes {
    fn of(image: Option<Vec<u8>>) -> MallangBytes {
        match image {
            Some(image) => {
                let boxed = Box::into_raw(image.into_boxed_slice());
                MallangBytes { ptr: boxed.cast(), len: boxed.len() }
            }
            None => MallangBytes { ptr: std::ptr::null_mut(), len: 0 },
        }
    }
}

/// 캐릭터 그림 PNG.
///
/// # Safety
/// `style`은 null이거나, NUL로 끝나는 유효한 문자열이어야 한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mallang_widget_png(style: *const c_char, level: f32, state: i64, width: u32) -> MallangBytes {
    // SAFETY: 이 함수의 조건 그대로다.
    let style = unsafe { read(style) };
    MallangBytes::of(Scene::new(&style, level, state).image(width.clamp(1, 2048)))
}

/// 잠금 화면용 캐릭터 그림 PNG.
///
/// # Safety
/// `style`은 null이거나, NUL로 끝나는 유효한 문자열이어야 한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mallang_widget_lock_png(
    style: *const c_char,
    level: f32,
    state: i64,
    width: u32,
) -> MallangBytes {
    // SAFETY: 이 함수의 조건 그대로다.
    let style = unsafe { read(style) };
    MallangBytes::of(Scene::new(&style, level, state).lock_image(width.clamp(1, 2048)))
}

/// # Safety
/// `bytes`는 `mallang_widget_png`나 `mallang_widget_lock_png`가 돌려준 값이어야 하고,
/// 한 번만 넘겨야 한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mallang_bytes_free(bytes: MallangBytes) {
    if !bytes.ptr.is_null() {
        // SAFETY: `MallangBytes::of`에서 같은 길이의 상자로 만든 것이다.
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(bytes.ptr, bytes.len)) });
    }
}

/// 색, 잔량, 문구. 다 쓰면 `mallang_string_free`로 돌려줘야 한다.
///
/// # Safety
/// `style`은 null이거나, NUL로 끝나는 유효한 문자열이어야 한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mallang_widget_info(style: *const c_char, level: f32, state: i64) -> *mut c_char {
    // SAFETY: 이 함수의 조건 그대로다.
    let style = unsafe { read(style) };
    // 문구에는 제어 문자가 들어갈 수 없어서(`Style::set_caption`) NUL이 섞이지 않는다.
    CString::new(Scene::new(&style, level, state).info()).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// `text`는 `mallang_widget_info`가 돌려준 값이어야 하고, 한 번만 넘겨야 한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mallang_string_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: `mallang_widget_info`에서 `CString::into_raw`로 내준 것이다.
        drop(unsafe { CString::from_raw(text) });
    }
}

#[cfg(test)]
mod tests {
    use battery_core::{Sticker, THEMES};

    use super::*;

    fn saved() -> String {
        let mut style = Style::default();
        style.apply_theme(&THEMES[1]);
        style.sticker = Some(Sticker::Star);
        style.set_caption("오늘도 힘내자");
        style.encode()
    }

    #[test]
    fn info_follows_the_saved_style_and_device_battery() {
        // UIDevice: 잔량 0.35, 상태 2(충전 중).
        let info = Scene::new(&saved(), 0.35, 2).info();
        assert!(info.contains(&format!("bg={}\n", THEMES[1].palette.bg)));
        assert!(info.contains("percent=35\n"));
        assert!(info.contains("charging=true\n"));
        assert!(info.contains("message=냠냠, 충전 중이에요\n"));
        assert!(info.contains("caption=오늘도 힘내자\n"));
    }

    #[test]
    fn unknown_battery_shows_the_sample() {
        // 시뮬레이터의 UIDevice는 잔량 -1, 상태 0(모름)을 준다.
        assert!(Scene::new("", -1.0, 0).info().contains("percent=100\n"));
    }

    #[test]
    fn c_functions_round_trip() {
        let style = CString::new(saved()).unwrap();
        unsafe {
            let image = mallang_widget_png(style.as_ptr(), 0.8, 1, 64);
            assert!(!image.ptr.is_null());
            assert_eq!(std::slice::from_raw_parts(image.ptr, 8), b"\x89PNG\r\n\x1a\n");
            mallang_bytes_free(image);

            let image = mallang_widget_lock_png(style.as_ptr(), 0.8, 1, 64);
            assert!(!image.ptr.is_null());
            assert_eq!(std::slice::from_raw_parts(image.ptr, 8), b"\x89PNG\r\n\x1a\n");
            mallang_bytes_free(image);

            let info = mallang_widget_info(style.as_ptr(), 0.8, 1);
            assert!(CStr::from_ptr(info).to_str().unwrap().contains("percent=80\n"));
            mallang_string_free(info);

            // null도 받아 준다.
            let image = mallang_widget_png(std::ptr::null(), 0.8, 1, 64);
            assert!(!image.ptr.is_null());
            mallang_bytes_free(image);
            mallang_bytes_free(MallangBytes { ptr: std::ptr::null_mut(), len: 0 });
            mallang_string_free(std::ptr::null_mut());
        }
    }
}
