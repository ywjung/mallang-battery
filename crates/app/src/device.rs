//! 기기의 실제 배터리 읽기.
//!
//! 값을 알 수 없는 곳(시뮬레이터, 맥 미리보기)에서는 `None`이 나오고,
//! 그때는 화면 쪽에서 테스트 값을 대신 쓴다.
//!
//! iOS 17부터 `UIDevice.batteryLevel`은 5% 단위로 반올림된 어림값이다
//! (83~87%는 모두 0.85). 앱이 더 정밀한 값을 얻는 공개된 방법은 없다.

use battery_core::Battery;
use dioxus::prelude::*;

/// 실제 배터리 상태를 담은 신호. iOS에서는 주기적으로 다시 읽어 갱신한다.
pub fn use_battery() -> Signal<Option<Battery>> {
    let battery = use_signal(read);

    #[cfg(target_os = "ios")]
    use_future(move || async move {
        let mut battery = battery;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            let now = read();
            if now != *battery.peek() {
                battery.set(now);
            }
        }
    });

    battery
}

/// 스토어 스크린샷을 시뮬레이터에서 찍을 때만 쓰는 값. 디버그 빌드에서 환경 변수
/// `MALLANG_DEMO_BATTERY=잔량,충전`(예: `85,0`)을 주면 기기가 알려 준 값처럼 쓴다.
/// 출시 빌드에는 들어가지 않는다.
#[cfg(all(target_os = "ios", debug_assertions))]
fn demo() -> Option<Battery> {
    let text = std::env::var("MALLANG_DEMO_BATTERY").ok()?;
    let (percent, plugged) = text.split_once(',')?;
    Some(Battery::new(battery_core::Level::new(percent.trim().parse().ok()?), plugged.trim() == "1"))
}

#[cfg(target_os = "ios")]
fn read() -> Option<Battery> {
    use objc2::MainThreadMarker;
    use objc2_ui_kit::UIDevice;

    #[cfg(debug_assertions)]
    if let Some(battery) = demo() {
        return Some(battery);
    }

    // UIDevice는 메인 스레드에서만 만질 수 있다.
    let mtm = MainThreadMarker::new()?;
    let device = UIDevice::currentDevice(mtm);
    // 이 설정을 켜 두지 않으면 iOS는 잔량을 항상 "모름"(-1)으로 돌려준다.
    device.setBatteryMonitoringEnabled(true);
    Battery::from_device(device.batteryLevel(), device.batteryState().0 as i64)
}

#[cfg(not(target_os = "ios"))]
fn read() -> Option<Battery> {
    None
}
