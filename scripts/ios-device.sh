#!/bin/sh
# 실제 아이폰용으로 빌드하고 서명한다.
#
#   scripts/ios-device.sh           빌드해서 서명까지 한다
#   scripts/ios-device.sh --run     연결된 아이폰에 설치하고 실행까지 한다
#
# 필요한 것:
#   - 키체인의 "Apple Development" 인증서 (Xcode › 설정 › 계정에서 만든다)
#   - USB로 연결하고 잠금을 푼 아이폰 (개발자 모드 켜짐)
#
# 처음 실행할 때 Xcode의 자동 서명이 Apple 개발자 계정에 다음을 등록한다:
# 앱 ID 두 개(앱, 위젯), 앱 그룹 하나, 연결된 아이폰. 무료 계정의 프로필은
# 7일 뒤 만료되므로, 그 뒤에는 이 스크립트를 다시 실행해 새로 받는다.
#
# 환경 변수(선택):
#   MALLANG_TEAM     개발 팀 ID. 없으면 인증서에서 읽는다.
#   MALLANG_DEVICE   설치할 아이폰의 UDID. 없으면 연결된 실제 기기를 찾는다.
#
# `xcode-select`가 Command Line Tools를 가리키고 있으면
# 앞에 DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer 를 붙여 실행한다.
set -eu

cd "$(dirname "$0")/.."

APP_ID=dev.mallang.battery
WIDGET_ID=dev.mallang.battery.widget
GROUP=group.dev.mallang.battery
# ios-release.sh가 출시용으로 부를 때는 release.
PROFILE=${MALLANG_PROFILE:-debug}
APP=target/aarch64-apple-ios/$PROFILE/MallangBattery.app
WORK="$PWD/target/ios-provisioning"

# 이 맥에서 쓸 수 있는 개발 인증서들(SHA-1). 폐기된 것은 뺀다.
IDENTITIES=$(security find-identity -v -p codesigning | awk '/Apple Development/ && !/REVOKED/ { print $2 }')
if [ -z "$IDENTITIES" ]; then
  echo "키체인에 쓸 수 있는 Apple Development 인증서가 없습니다. Xcode › 설정 › 계정에서 만들어 주세요." >&2
  exit 1
fi
TEAM=${MALLANG_TEAM:-$(security find-certificate -c "Apple Development" -p |
  openssl x509 -noout -subject | sed -n 's/.*OU *= *\([A-Z0-9]*\).*/\1/p')}
if [ -z "$TEAM" ]; then
  echo "개발 팀 ID를 알 수 없습니다. MALLANG_TEAM=<팀 ID>를 붙여 실행해 주세요." >&2
  exit 1
fi

scripts/ios-bundle.sh device "$PROFILE"

mkdir -p "$WORK"

# 번들 ID 하나의 프로비저닝 프로필을 "$WORK/<번들 ID>.mobileprovision"에 둔다.
# 아직 쓸 수 있는 것이 있으면 그대로 쓰고, 없거나 만료됐으면 Xcode의 자동
# 서명으로 새로 받는다(빈 앱을 그 번들 ID로 한 번 빌드한다).
profile() {
  file="$WORK/$1.mobileprovision"
  if [ -f "$file" ]; then
    security cms -D -i "$file" -o "$WORK/profile.plist" 2>/dev/null
    expires=$(plutil -extract ExpirationDate raw -o - "$WORK/profile.plist")
    # 둘 다 UTC의 같은 형식이라 글자 순서로 비교해도 된다.
    if [ "$expires" \> "$(date -u +%Y-%m-%dT%H:%M:%SZ)" ]; then
      return
    fi
  fi

  echo "프로비저닝 프로필을 받는 중: $1"
  if ! xcodebuild -project crates/app/ios/provisioning/Provisioning.xcodeproj \
    -target Stub -configuration Debug -sdk iphoneos \
    -allowProvisioningUpdates -allowProvisioningDeviceRegistration \
    DEVELOPMENT_TEAM="$TEAM" PRODUCT_BUNDLE_IDENTIFIER="$1" \
    SYMROOT="$WORK/$1" OBJROOT="$WORK/$1/obj" \
    build >"$WORK/$1.log" 2>&1; then
    grep -E "error:" "$WORK/$1.log" >&2 || tail -20 "$WORK/$1.log" >&2
    echo "프로필을 받지 못했습니다. 전체 기록: $WORK/$1.log" >&2
    exit 1
  fi
  cp "$WORK/$1/Debug-iphoneos/Stub.app/embedded.mobileprovision" "$file"
}

# 프로필이 허락하는 인증서 가운데 이 맥의 키체인에 있는 것을 고른다.
# 키체인에 예전 인증서가 남아 있을 수 있어서 이름만으로 고르면 안 된다.
identity() {
  security cms -D -i "$WORK/$1.mobileprovision" -o "$WORK/profile.plist"
  i=0
  while cert=$(plutil -extract "DeveloperCertificates.$i" raw -o - "$WORK/profile.plist" 2>/dev/null); do
    sha=$(printf %s "$cert" | base64 -d | openssl x509 -inform der -noout -fingerprint -sha1 | sed 's/.*=//; s/://g')
    case "$IDENTITIES" in
      *"$sha"*)
        echo "$sha"
        return
        ;;
    esac
    i=$((i + 1))
  done
}

# 번들 하나를 프로필과 함께 서명한다. 권한(entitlements)은 프로필에 적힌
# 것을 그대로 쓴다. 프로필이 허락하지 않은 권한으로 서명하면 설치가 거부된다.
sign() {
  bundle=$1
  file="$WORK/$2.mobileprovision"
  security cms -D -i "$file" -o "$WORK/profile.plist"
  /usr/libexec/PlistBuddy -x -c "Print :Entitlements" "$WORK/profile.plist" >"$WORK/$2.entitlements"
  if ! grep -q "$GROUP" "$WORK/$2.entitlements"; then
    echo "프로필에 앱 그룹($GROUP)이 없습니다: $2" >&2
    echo "앱과 위젯이 꾸민 내용을 함께 쓰지 못합니다. 개발자 계정에서 앱 그룹을 확인해 주세요." >&2
    exit 1
  fi
  cp "$file" "$bundle/embedded.mobileprovision"
  codesign --force --sign "$IDENTITY" --entitlements "$WORK/$2.entitlements" "$bundle"
}

profile "$APP_ID"
profile "$WIDGET_ID"

IDENTITY=$(identity "$APP_ID")
if [ -z "$IDENTITY" ]; then
  echo "프로필에 맞는 인증서가 키체인에 없습니다. Xcode › 설정 › 계정에서 인증서를 확인해 주세요." >&2
  exit 1
fi

# 서명은 안쪽부터.
codesign --force --sign "$IDENTITY" "$APP/Frameworks/MallangBridge.framework"
sign "$APP/PlugIns/MallangWidget.appex" "$WIDGET_ID"
sign "$APP" "$APP_ID"

echo "번들: $APP"

if [ "${1:-}" = "--run" ]; then
  # UDID는 "8자리-16자리" 꼴이다. 실제 기기 가운데 연결된 것을 고른다.
  DEVICE=${MALLANG_DEVICE:-$(xcrun devicectl list devices 2>/dev/null |
    awk '/physical/ && !/unavailable/ { for (i = 1; i <= NF; i++) if ($i ~ /^[0-9A-F]+-[0-9A-F]+$/) { print $i; exit } }')}
  if [ -z "$DEVICE" ]; then
    echo "연결된 아이폰을 찾지 못했습니다. USB로 연결하고 잠금을 풀어 주세요." >&2
    exit 1
  fi
  xcrun devicectl device install app --device "$DEVICE" "$APP"
  xcrun devicectl device process launch --device "$DEVICE" "$APP_ID"
fi
