//! 시뮬레이터용 빌드에 앱 그룹 권한을 심는다.
//!
//! 실제 기기에서는 서명할 때 권한(entitlements)이 붙지만, 시뮬레이터는 실행
//! 파일 안의 `__entitlements` 구역을 읽는다. Xcode도 시뮬레이터 빌드에서 같은
//! 일을 한다. 이것이 없으면 앱과 위젯이 공용 저장소를 함께 쓰지 못한다.

use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=ios/app.entitlements");

    let target = env::var("TARGET").unwrap_or_default();
    if target.ends_with("-apple-ios-sim") {
        let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo가 정해 주는 값"));
        let entitlements = dir.join("ios/app.entitlements");
        println!(
            "cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__entitlements,{}",
            entitlements.display()
        );
    }
}
