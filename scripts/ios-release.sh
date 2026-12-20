#!/bin/sh
# App Store에 올릴 빌드를 만든다.
#
#   scripts/ios-release.sh            ipa를 만들어 target/ios-release/에 둔다
#   scripts/ios-release.sh --upload   만들어서 App Store Connect에 올린다
#
# 필요한 것:
#   - Xcode › 설정 › 계정에 로그인된 Apple 개발자 프로그램 계정
#   - App Store Connect에 번들 ID dev.mallang.battery 로 등록된 앱(--upload일 때)
#
# 버전은 MALLANG_VERSION(기본 1.0), 빌드 번호는 MALLANG_BUILD(기본 지금 시각)로
# 정한다. 같은 버전으로 다시 올릴 때마다 빌드 번호는 더 커야 한다.
#
# 순서: 출시용으로 빌드해 개발 인증서로 서명 → Xcode 아카이브 모양으로 포장 →
# xcodebuild가 배포 인증서와 App Store용 프로필로 다시 서명해 ipa로 내보낸다.
# 배포 인증서와 프로필은 Xcode의 자동 서명이 계정에 만든다.
set -eu

cd "$(dirname "$0")/.."

APP_ID=dev.mallang.battery
OUT="$PWD/target/ios-release"
ARCHIVE="$OUT/MallangBattery.xcarchive"

MALLANG_PROFILE=release scripts/ios-device.sh
APP=target/aarch64-apple-ios/release/MallangBattery.app

TEAM=$(codesign -dv "$APP" 2>&1 | sed -n 's/^TeamIdentifier=//p')
VERSION=$(plutil -extract CFBundleShortVersionString raw -o - "$APP/Info.plist")
BUILD=$(plutil -extract CFBundleVersion raw -o - "$APP/Info.plist")

rm -rf "$OUT"
mkdir -p "$ARCHIVE/Products/Applications"
cp -R "$APP" "$ARCHIVE/Products/Applications/"
cat > "$ARCHIVE/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>ApplicationProperties</key>
  <dict>
    <key>ApplicationPath</key>
    <string>Applications/MallangBattery.app</string>
    <key>Architectures</key>
    <array>
      <string>arm64</string>
    </array>
    <key>CFBundleIdentifier</key>
    <string>$APP_ID</string>
    <key>CFBundleShortVersionString</key>
    <string>$VERSION</string>
    <key>CFBundleVersion</key>
    <string>$BUILD</string>
    <key>SigningIdentity</key>
    <string>Apple Development</string>
    <key>Team</key>
    <string>$TEAM</string>
  </dict>
  <key>ArchiveVersion</key>
  <integer>2</integer>
  <key>CreationDate</key>
  <date>$(date -u +%Y-%m-%dT%H:%M:%SZ)</date>
  <key>Name</key>
  <string>MallangBattery</string>
  <key>SchemeName</key>
  <string>MallangBattery</string>
</dict>
</plist>
PLIST

if [ "${1:-}" = "--upload" ]; then
  DESTINATION=upload
else
  DESTINATION=export
fi
cat > "$OUT/ExportOptions.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>method</key>
  <string>app-store-connect</string>
  <key>destination</key>
  <string>$DESTINATION</string>
  <key>teamID</key>
  <string>$TEAM</string>
  <key>signingStyle</key>
  <string>automatic</string>
  <key>manageAppVersionAndBuildNumber</key>
  <false/>
  <key>uploadSymbols</key>
  <false/>
</dict>
</plist>
PLIST

if ! xcodebuild -exportArchive -archivePath "$ARCHIVE" \
  -exportOptionsPlist "$OUT/ExportOptions.plist" -exportPath "$OUT" \
  -allowProvisioningUpdates >"$OUT/export.log" 2>&1; then
  grep -E "error:|Error" "$OUT/export.log" >&2 || tail -20 "$OUT/export.log" >&2
  echo "내보내지 못했습니다. 전체 기록: $OUT/export.log" >&2
  exit 1
fi

if [ "$DESTINATION" = upload ]; then
  echo "App Store Connect에 올렸습니다: 버전 $VERSION ($BUILD)"
else
  echo "ipa: $(ls "$OUT"/*.ipa)"
fi
