#!/bin/sh
# 아이폰 시뮬레이터용 앱 번들을 만든다.
#
#   scripts/ios-sim.sh          빌드해서 .app 번들만 만든다
#   scripts/ios-sim.sh --run    켜져 있는 시뮬레이터에 설치하고 실행까지 한다
#
# Xcode가 필요하다. `xcode-select`가 Command Line Tools를 가리키고 있으면
# 앞에 DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer 를 붙여 실행한다.
set -eu

cd "$(dirname "$0")/.."

BUNDLE_ID=dev.mallang.battery
APP=target/aarch64-apple-ios-sim/debug/MallangBattery.app
ENTITLEMENTS=crates/app/ios/app.entitlements

scripts/ios-bundle.sh sim

# 서명은 안쪽부터. 시뮬레이터에서는 개발자 인증서 없이 임시 서명("-")이면 된다.
codesign --force --sign - "$APP/Frameworks/MallangBridge.framework"
codesign --force --sign - --entitlements "$ENTITLEMENTS" "$APP/PlugIns/MallangWidget.appex"
codesign --force --sign - --entitlements "$ENTITLEMENTS" "$APP"

echo "번들: $APP"

if [ "${1:-}" = "--run" ]; then
  xcrun simctl install booted "$APP"
  xcrun simctl launch booted "$BUNDLE_ID"
fi
