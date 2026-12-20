// 홈 화면·잠금 화면 위젯의 껍데기.
//
// iOS는 위젯을 Swift(WidgetKit)로만 만들게 한다. 여기서는 값을 모아 Rust에
// 넘기고, Rust가 그려 준 캐릭터 그림과 문구를 화면에 놓기만 한다.

import SwiftUI
import UIKit
import WidgetKit

/// 앱과 함께 쓰는 앱 그룹. 앱 쪽(crates/app/src/store.rs)과 같아야 한다.
private let appGroup = "group.dev.mallang.battery"

/// 위젯 한 장에 필요한 것 전부.
struct MallangEntry: TimelineEntry {
  let date: Date
  let image: UIImage?
  let info: [String: String]
  /// 기기에서 직접 읽은 값인지. iOS 17부터 앱에게는 잔량을 5% 단위로
  /// 반올림해서만 알려 주므로, 그때는 어림값임을 밝힌다.
  var approximate = false

  var percent: String { (info["percent"] ?? "--") + "%" }
  var charging: Bool { info["charging"] == "true" }
  /// 어림값이면 "약"을 붙인 잔량.
  var percentText: String { (approximate ? "약 " : "") + percent }
  var message: String { info["message"] ?? "" }
  var caption: String { info["caption"] ?? "" }

  func color(_ name: String, or fallback: UInt32) -> Color {
    let hex = info[name].flatMap { UInt32($0.dropFirst(), radix: 16) } ?? fallback
    return Color(
      red: Double((hex >> 16) & 0xFF) / 255,
      green: Double((hex >> 8) & 0xFF) / 255,
      blue: Double(hex & 0xFF) / 255
    )
  }

  /// 지금 상태로 한 장을 만든다. 잠금 화면에 놓일 것이면 색 없는 그림을 받는다.
  static func now(lockScreen: Bool = false) -> MallangEntry {
    let shared = UserDefaults(suiteName: appGroup)
    let style = shared?.string(forKey: "style") ?? ""

    // 기기에서 직접 읽는다. 읽을 수 없으면(시뮬레이터) 앱이 마지막으로 남긴 값을 쓴다.
    let device = UIDevice.current
    device.isBatteryMonitoringEnabled = true
    var level = device.batteryLevel
    var state = Int64(device.batteryState.rawValue)
    let fromDevice = level >= 0 && state != 0
    if !fromDevice, let shared, shared.object(forKey: "percent") != nil {
      level = Float(shared.integer(forKey: "percent")) / 100
      state = shared.bool(forKey: "plugged") ? 2 : 1
    }

    return style.withCString { style in
      var image: UIImage?
      let bytes =
        lockScreen
        ? mallang_widget_lock_png(style, level, state, 240)
        : mallang_widget_png(style, level, state, 360)
      if let pointer = bytes.ptr {
        image = UIImage(data: Data(bytes: pointer, count: bytes.len), scale: 3)
      }
      mallang_bytes_free(bytes)

      var info: [String: String] = [:]
      if let text = mallang_widget_info(style, level, state) {
        for line in String(cString: text).split(separator: "\n") {
          let pair = line.split(separator: "=", maxSplits: 1, omittingEmptySubsequences: false)
          if pair.count == 2 { info[String(pair[0])] = String(pair[1]) }
        }
        mallang_string_free(text)
      }
      return MallangEntry(date: Date(), image: image, info: info, approximate: fromDevice)
    }
  }
}

extension WidgetFamily {
  /// 잠금 화면에 놓이는 작은 위젯인지.
  var isAccessory: Bool {
    self == .accessoryCircular || self == .accessoryRectangular || self == .accessoryInline
  }
}

struct MallangProvider: TimelineProvider {
  func placeholder(in context: Context) -> MallangEntry {
    MallangEntry(date: Date(), image: nil, info: [:])
  }

  func getSnapshot(in context: Context, completion: @escaping (MallangEntry) -> Void) {
    DispatchQueue.main.async { completion(MallangEntry.now(lockScreen: context.family.isAccessory)) }
  }

  func getTimeline(in context: Context, completion: @escaping (Timeline<MallangEntry>) -> Void) {
    // UIDevice는 메인 스레드에서 읽는다.
    DispatchQueue.main.async {
      // iOS는 위젯을 실시간으로 돌려 주지 않는다. 15분 뒤에 다시 그려 달라고
      // 부탁해 두면, 형편에 맞춰 그 무렵에 불러 준다.
      let next = Date().addingTimeInterval(15 * 60)
      let entry = MallangEntry.now(lockScreen: context.family.isAccessory)
      completion(Timeline(entries: [entry], policy: .after(next)))
    }
  }
}

struct MallangWidgetView: View {
  @Environment(\.widgetFamily) private var family
  let entry: MallangEntry

  private var ink: Color { entry.color("ink", or: 0x4B1528) }
  private var outline: Color { entry.color("outline", or: 0x993556) }

  var body: some View {
    Group {
      switch family {
      case .accessoryInline: inline
      case .accessoryCircular: circular
      case .accessoryRectangular: rectangular
      case .systemMedium: medium
      default: small
      }
    }
    .containerBackground(for: .widget) {
      // 잠금 화면 위젯은 배경을 직접 칠하지 않는다.
      if !family.isAccessory {
        LinearGradient(
          colors: [entry.color("bg", or: 0xFBEAF0), entry.color("soft", or: 0xF4C0D1)],
          startPoint: .top, endPoint: .bottom
        )
      }
    }
  }

  private var small: some View {
    VStack(spacing: 0) {
      buddy.frame(width: 96, height: 96)
      percent(size: 26)
    }
  }

  private var medium: some View {
    HStack(spacing: 14) {
      buddy.frame(width: 118, height: 118)
      VStack(alignment: .leading, spacing: 3) {
        percent(size: 40)
        Text(entry.message).font(.system(size: 13, weight: .semibold, design: .rounded))
          .foregroundStyle(outline)
        if !entry.caption.isEmpty {
          Text(entry.caption).font(.system(size: 12, weight: .medium, design: .rounded))
            .foregroundStyle(ink.opacity(0.7))
        }
      }
      Spacer(minLength: 0)
    }
  }

  // 잠금 화면 위젯은 색을 쓰지 못하고 밝기만 남는다. 그래서 테마 색 대신
  // 기본 글자색을 쓰고, 그림도 Rust가 밝기만으로 그려 준 것을 놓는다.

  /// 시계 위 한 줄. 글자와 기호 하나만 놓을 수 있다.
  private var inline: some View {
    Label(
      "\(entry.percentText) · \(entry.message)",
      systemImage: entry.charging ? "bolt.fill" : "pawprint.fill"
    )
  }

  /// 동그란 칸. 좁아서 "약"은 뺀다.
  private var circular: some View {
    ZStack {
      AccessoryWidgetBackground()
      VStack(spacing: -3) {
        buddy.frame(width: 38, height: 38)
        Text(entry.percent)
          .font(.system(size: 13, weight: .heavy, design: .rounded))
          .minimumScaleFactor(0.7)
          .lineLimit(1)
      }
      .padding(.bottom, 3)
    }
  }

  /// 네모난 칸. 캐릭터 옆에 잔량과 한마디.
  /// 밝은 배경 사진 위에서도 읽히도록 동그란 칸처럼 반투명 바탕을 깐다.
  private var rectangular: some View {
    HStack(spacing: 8) {
      buddy.frame(width: 52, height: 52)
      VStack(alignment: .leading, spacing: 0) {
        Text(entry.percentText)
          .font(.system(size: 24, weight: .heavy, design: .rounded))
          .minimumScaleFactor(0.6)
        Text(entry.caption.isEmpty ? entry.message : entry.caption)
          .font(.system(size: 13, weight: .semibold, design: .rounded))
          .foregroundStyle(.secondary)
          .minimumScaleFactor(0.7)
      }
      .lineLimit(1)
      Spacer(minLength: 0)
    }
    .padding(.horizontal, 8)
    .frame(maxWidth: .infinity, maxHeight: .infinity)
    .background {
      AccessoryWidgetBackground()
        .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
    }
  }

  @ViewBuilder private var buddy: some View {
    if let image = entry.image {
      Image(uiImage: image).resizable().scaledToFit()
    } else {
      RoundedRectangle(cornerRadius: 22).fill(.white.opacity(0.6)).padding(14)
    }
  }

  private func percent(size: CGFloat) -> some View {
    (Text(entry.approximate ? "약 " : "")
      .font(.system(size: size * 0.42, weight: .bold, design: .rounded))
      .foregroundColor(outline)
      + Text(entry.percent)
      .font(.system(size: size, weight: .heavy, design: .rounded))
      .foregroundColor(ink))
      .minimumScaleFactor(0.6)
      .lineLimit(1)
  }
}

@main
struct MallangWidget: Widget {
  var body: some WidgetConfiguration {
    StaticConfiguration(kind: "MallangBattery", provider: MallangProvider()) { entry in
      MallangWidgetView(entry: entry)
    }
    .configurationDisplayName("말랑 배터리")
    .description("꾸민 캐릭터가 배터리 잔량을 알려 줘요.")
    .supportedFamilies([
      .systemSmall, .systemMedium,
      .accessoryCircular, .accessoryRectangular, .accessoryInline,
    ])
  }
}
