//! 꾸민 내용을 기기에 남겨 두고 다시 읽는다.
//!
//! iOS에서는 앱 그룹 공용 저장소에 둔다. 홈 화면 위젯은 앱과 다른 프로세스라서
//! 여기 적힌 것을 읽어 같은 모습으로 그린다. 그 밖의 곳(맥 미리보기)에서는
//! 사용자 폴더의 파일 하나에 둔다.

use battery_core::{Battery, ChargeState, Style};

/// 지난번에 꾸민 모습. 저장된 것이 없으면 기본 모습.
pub fn load() -> Style {
    platform::read().map(|text| Style::decode(&text)).unwrap_or_default()
}

/// 꾸민 모습과 방금 본 배터리 상태를 남긴다.
///
/// 배터리 상태는 위젯을 위한 것이다. 위젯이 기기에서 직접 값을 읽지 못할 때
/// (시뮬레이터) 앱이 마지막으로 본 값을 대신 쓴다.
pub fn save(style: &Style, battery: Battery) {
    platform::write(&style.encode(), battery.level.percent(), battery.state != ChargeState::Unplugged);
}

#[cfg(target_os = "ios")]
mod platform {
    use objc2::AnyThread;
    use objc2_foundation::{NSString, NSUserDefaults, ns_string};

    /// 앱과 위젯이 함께 쓰는 앱 그룹. 두 번들의 entitlements와 같아야 한다.
    const GROUP: &str = "group.dev.mallang.battery";

    fn defaults() -> Option<objc2::rc::Retained<NSUserDefaults>> {
        NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&NSString::from_str(GROUP)))
    }

    pub fn read() -> Option<String> {
        Some(defaults()?.stringForKey(ns_string!("style"))?.to_string())
    }

    pub fn write(style: &str, percent: u8, plugged: bool) {
        let Some(defaults) = defaults() else { return };
        // SAFETY: NSString은 설정 파일에 넣을 수 있는 값이다.
        unsafe { defaults.setObject_forKey(Some(&NSString::from_str(style)), ns_string!("style")) };
        defaults.setInteger_forKey(percent.into(), ns_string!("percent"));
        defaults.setBool_forKey(plugged, ns_string!("plugged"));
    }
}

#[cfg(not(target_os = "ios"))]
mod platform {
    use std::{env, fs, path::PathBuf};

    fn file() -> Option<PathBuf> {
        let home = PathBuf::from(env::var_os("HOME")?);
        Some(home.join("Library/Application Support/MallangBattery/style.txt"))
    }

    pub fn read() -> Option<String> {
        fs::read_to_string(file()?).ok()
    }

    /// 저장에 실패해도 앱은 계속 쓸 수 있어야 하므로 오류는 넘긴다.
    /// 다음에 켰을 때 꾸민 것이 기본으로 돌아가 있을 뿐이다.
    pub fn write(style: &str, _percent: u8, _plugged: bool) {
        let Some(file) = file() else { return };
        if let Some(dir) = file.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(file, style);
    }
}
