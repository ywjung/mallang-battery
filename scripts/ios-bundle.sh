#!/bin/sh
# 앱 번들을 조립한다(서명 전까지). 직접 부르지 않고 ios-sim.sh / ios-device.sh가 쓴다.
#
#   scripts/ios-bundle.sh sim               시뮬레이터용
#   scripts/ios-bundle.sh device            실제 아이폰용
#   scripts/ios-bundle.sh device release    App Store에 올릴 것 (최적화, 버전 기입)
#
# 번들은 target/<대상>/<debug|release>/MallangBattery.app 에 생긴다. 안에는 앱(Rust),
# 위젯(Swift 껍데기 + Rust 그림), 위젯을 다시 그리게 하는 Swift 다리가 들어간다.
set -eu

cd "$(dirname "$0")/.."

case "${1:-}" in
  sim)
    TARGET=aarch64-apple-ios-sim
    PLATFORM=iphonesimulator
    TRIPLE_SUFFIX=-simulator
    ;;
  device)
    TARGET=aarch64-apple-ios
    PLATFORM=iphoneos
    TRIPLE_SUFFIX=
    ;;
  *)
    echo "사용법: $0 sim|device [release]" >&2
    exit 2
    ;;
esac
case "${2:-debug}" in
  debug)
    PROFILE=debug
    CARGO_FLAGS=
    SWIFT_FLAGS=-Onone
    ;;
  release)
    PROFILE=release
    CARGO_FLAGS=--release
    SWIFT_FLAGS=-O
    ;;
  *)
    echo "사용법: $0 sim|device [release]" >&2
    exit 2
    ;;
esac
OUT="target/$TARGET/$PROFILE"
APP="$OUT/MallangBattery.app"

# 링커가 Info.plist의 MinimumOSVersion과 같은 버전을 대상으로 삼게 한다.
export IPHONEOS_DEPLOYMENT_TARGET=16.0

# shellcheck disable=SC2086  # CARGO_FLAGS는 비어 있거나 낱말 하나다.
cargo build $CARGO_FLAGS -p battery-app --no-default-features --features mobile --target "$TARGET"
# 위젯이 쓰는 Rust 그림 라이브러리(libbattery_widget.a).
# shellcheck disable=SC2086
cargo build $CARGO_FLAGS -p battery-widget --target "$TARGET"

rm -rf "$APP"
mkdir -p "$APP"
cp "$OUT/battery-app" "$APP/MallangBattery"
cp crates/app/ios/Info.plist "$APP/Info.plist"
cp crates/app/ios/PrivacyInfo.xcprivacy "$APP/PrivacyInfo.xcprivacy"

SDK=$(xcrun --sdk "$PLATFORM" --show-sdk-path)
ENTITLEMENTS=crates/app/ios/app.entitlements

# 위젯을 다시 그리게 하는 Swift 다리. 앱(Rust)이 실행 중에 불러 쓴다.
BRIDGE="$APP/Frameworks/MallangBridge.framework"
mkdir -p "$BRIDGE"
xcrun --sdk "$PLATFORM" swiftc -sdk "$SDK" -target "arm64-apple-ios$IPHONEOS_DEPLOYMENT_TARGET$TRIPLE_SUFFIX" -swift-version 5 \
  "$SWIFT_FLAGS" -emit-library -module-name MallangBridge \
  -Xlinker -install_name -Xlinker @rpath/MallangBridge.framework/MallangBridge \
  -o "$BRIDGE/MallangBridge" crates/app/ios/Bridge.swift
cat > "$BRIDGE/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key>
  <string>MallangBridge</string>
  <key>CFBundleIdentifier</key>
  <string>dev.mallang.battery.bridge</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>MallangBridge</string>
  <key>CFBundlePackageType</key>
  <string>FMWK</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>CFBundleVersion</key>
  <string>1</string>
  <key>MinimumOSVersion</key>
  <string>16.0</string>
</dict>
</plist>
PLIST

# 홈 화면 위젯: Swift 껍데기에 Rust 라이브러리를 붙여 앱 번들 안에 넣는다.
# 시뮬레이터는 실행 파일의 __entitlements 구역에서 앱 그룹 권한을 읽는다.
# (실제 기기는 서명에 붙은 권한을 읽으므로 이 구역이 필요 없다.)
if [ "$PLATFORM" = iphonesimulator ]; then
  set -- -Xlinker -sectcreate -Xlinker __TEXT -Xlinker __entitlements -Xlinker "$ENTITLEMENTS"
else
  set --
fi
WIDGET="$APP/PlugIns/MallangWidget.appex"
mkdir -p "$WIDGET"
xcrun --sdk "$PLATFORM" swiftc -sdk "$SDK" -target "arm64-apple-ios17.0$TRIPLE_SUFFIX" -swift-version 5 \
  "$SWIFT_FLAGS" -parse-as-library -application-extension -module-name MallangWidget \
  -import-objc-header crates/widget/ios/bridge.h \
  -L "$OUT" -lbattery_widget \
  -Xlinker -e -Xlinker _NSExtensionMain -Xlinker -dead_strip \
  "$@" \
  -o "$WIDGET/MallangWidget" crates/widget/ios/Widget.swift
cp crates/widget/ios/Info.plist "$WIDGET/Info.plist"
cp crates/app/ios/PrivacyInfo.xcprivacy "$WIDGET/PrivacyInfo.xcprivacy"

# 앱 아이콘: icon.svg 한 장에서 1024px PNG를 만들고, actool이 기기별 크기로 나눠 번들에 넣는다.
# JPEG를 한 번 거치는 것은 투명 채널을 없애기 위해서다(아이콘은 불투명해야 한다).
ASSETS="target/ios-assets-$PLATFORM"
ICONSET="$ASSETS/Assets.xcassets/AppIcon.appiconset"
mkdir -p "$ICONSET"
sips -s format jpeg -s formatOptions 100 crates/app/ios/icon.svg --out "$ASSETS/icon.jpg" >/dev/null
sips -s format png "$ASSETS/icon.jpg" --out "$ICONSET/AppIcon.png" >/dev/null
cat > "$ICONSET/Contents.json" <<'JSON'
{
  "images": [
    { "filename": "AppIcon.png", "idiom": "universal", "platform": "ios", "size": "1024x1024" }
  ],
  "info": { "author": "xcode", "version": 1 }
}
JSON
xcrun actool "$ASSETS/Assets.xcassets" \
  --compile "$APP" \
  --platform "$PLATFORM" \
  --target-device iphone \
  --minimum-deployment-target "$IPHONEOS_DEPLOYMENT_TARGET" \
  --app-icon AppIcon \
  --output-partial-info-plist "$ASSETS/icon-info.plist" >/dev/null

# App Store에 올릴 번들에는 버전과, Xcode가 평소 대신 적어 주는 빌드 정보를 적는다.
# (이 프로젝트는 Xcode로 빌드하지 않아서 직접 적어야 심사 접수에서 걸리지 않는다.)
if [ "$PROFILE" = release ]; then
  VERSION=${MALLANG_VERSION:-1.0}
  BUILD=${MALLANG_BUILD:-$(date +%Y%m%d%H%M)}
  SDK_VERSION=$(xcrun --sdk "$PLATFORM" --show-sdk-version)
  SDK_BUILD=$(xcrun --sdk "$PLATFORM" --show-sdk-build-version)
  XCODE_BUILD=$(xcodebuild -version | awk '/Build version/ { print $3 }')
  # "27.3" → "2730", "27.3.1" → "2731".
  XCODE=$(xcodebuild -version | awk '/^Xcode/ { split($2, v, "."); printf "%d%d%d", v[1], v[2], v[3] }')
  for plist in "$APP/Info.plist" "$WIDGET/Info.plist" "$BRIDGE/Info.plist"; do
    plutil -replace CFBundleShortVersionString -string "$VERSION" "$plist"
    plutil -replace CFBundleVersion -string "$BUILD" "$plist"
    plutil -replace CFBundleSupportedPlatforms -json '["iPhoneOS"]' "$plist"
    plutil -replace DTPlatformName -string "$PLATFORM" "$plist"
    plutil -replace DTPlatformVersion -string "$SDK_VERSION" "$plist"
    plutil -replace DTPlatformBuild -string "$SDK_BUILD" "$plist"
    plutil -replace DTSDKName -string "$PLATFORM$SDK_VERSION" "$plist"
    plutil -replace DTSDKBuild -string "$SDK_BUILD" "$plist"
    plutil -replace DTXcode -string "$XCODE" "$plist"
    plutil -replace DTXcodeBuild -string "$XCODE_BUILD" "$plist"
    plutil -replace DTCompiler -string com.apple.compilers.llvm.clang.1_0 "$plist"
    plutil -replace BuildMachineOSBuild -string "$(sw_vers -buildVersion)" "$plist"
  done
  plutil -replace UIRequiredDeviceCapabilities -json '["arm64"]' "$APP/Info.plist"
  plutil -replace UIRequiredDeviceCapabilities -json '["arm64"]' "$WIDGET/Info.plist"
  # 암호화는 iOS가 제공하는 것 말고는 쓰지 않는다(수출 규정 신고 생략).
  plutil -replace ITSAppUsesNonExemptEncryption -bool false "$APP/Info.plist"
  xcrun strip -x "$APP/MallangBattery" "$WIDGET/MallangWidget" "$BRIDGE/MallangBridge" 2>/dev/null
  echo "버전 $VERSION ($BUILD)"
fi
