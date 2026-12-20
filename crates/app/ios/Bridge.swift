// 앱(Rust)이 위젯을 다시 그리게 할 때 부르는 다리.
//
// WidgetCenter는 Swift에서만 부를 수 있어서 이 한 줄만 Swift로 둔다.
// Rust 쪽 상대는 crates/app/src/widget.rs.

import WidgetKit

@_cdecl("mallang_reload_widgets")
public func mallangReloadWidgets() {
  WidgetCenter.shared.reloadAllTimelines()
}
