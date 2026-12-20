//! UIScene 생명주기 연결.
//!
//! iOS 27 SDK로 빌드한 앱은 UIScene 생명주기를 쓰지 않으면 실행 직후
//! UIKit이 종료시킨다. 창을 만들어 주는 tao는 아직 예전 방식(앱 델리게이트가
//! 창을 직접 띄움)만 알기 때문에, 여기서 그 사이를 이어 준다.
//!
//! - `Info.plist`의 `UIApplicationSceneManifest`가 `MallangSceneDelegate`를 가리킨다.
//! - tao가 만든 창과 UIKit이 연결해 준 scene을 각각 기억해 뒀다가,
//!   둘 다 준비되면 창을 scene에 붙여 화면에 올린다.
//! - scene 방식에서는 앱 델리게이트의 활성/비활성 알림이 오지 않으므로
//!   tao가 기다리는 그 알림을 대신 전달한다.

use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};

use dioxus::mobile::Config;
use dioxus::mobile::tao::platform::ios::WindowExtIOS;
use objc2::runtime::{AnyObject, NSObjectProtocol};
use objc2::{ClassType, MainThreadOnly, define_class, msg_send};
use objc2_ui_kit::{
    UIResponder, UISceneDelegate, UIViewAutoresizing, UIWindow, UIWindowSceneDelegate,
};

/// tao가 만든 UIWindow. 앱이 끝날 때까지 살아 있다.
static WINDOW: AtomicPtr<AnyObject> = AtomicPtr::new(ptr::null_mut());
/// UIKit이 연결해 준 UIWindowScene. UIKit이 붙들고 있다.
static SCENE: AtomicPtr<AnyObject> = AtomicPtr::new(ptr::null_mut());

define_class!(
    // SAFETY: UIResponder는 하위 클래스를 만들어도 되고, 따로 지켜야 할
    // 초기화 규칙이 없다. 인스턴스 변수도 두지 않는다.
    #[unsafe(super(UIResponder))]
    #[thread_kind = MainThreadOnly]
    #[name = "MallangSceneDelegate"]
    struct SceneDelegate;

    unsafe impl NSObjectProtocol for SceneDelegate {}

    // UIKit은 델리게이트 클래스가 이 프로토콜을 따른다고 선언돼 있는지까지 확인한다.
    unsafe impl UIWindowSceneDelegate for SceneDelegate {}

    unsafe impl UISceneDelegate for SceneDelegate {
        #[unsafe(method(scene:willConnectToSession:options:))]
        fn will_connect(&self, scene: &AnyObject, _session: &AnyObject, _options: &AnyObject) {
            SCENE.store(ptr::from_ref(scene).cast_mut(), Ordering::Release);
            attach();
        }

        #[unsafe(method(sceneDidDisconnect:))]
        fn did_disconnect(&self, _scene: &AnyObject) {
            SCENE.store(ptr::null_mut(), Ordering::Release);
        }

        #[unsafe(method(sceneDidBecomeActive:))]
        fn did_become_active(&self, _scene: &AnyObject) {
            forward(|app, delegate| unsafe { msg_send![delegate, applicationDidBecomeActive: app] });
        }

        #[unsafe(method(sceneWillResignActive:))]
        fn will_resign_active(&self, _scene: &AnyObject) {
            forward(|app, delegate| unsafe { msg_send![delegate, applicationWillResignActive: app] });
        }
    }
);

/// `dioxus::launch` 전에 불러야 한다. scene 델리게이트 클래스를 등록하고,
/// 창이 만들어지면 기억해 두도록 설정에 끼워 넣는다.
pub fn install(config: Config) -> Config {
    // UIKit이 Info.plist에 적힌 이름으로 찾을 수 있게 미리 등록해 둔다.
    let _ = SceneDelegate::class();

    config.with_on_window(|window, _dom| {
        WINDOW.store(window.ui_window().cast(), Ordering::Release);
        attach();
    })
}

/// 창과 scene이 둘 다 준비됐으면 창을 scene에 붙이고 화면에 올린다.
/// 어느 쪽이 먼저 준비되든 나중 쪽에서 한 번 더 불리므로 순서는 상관없다.
fn attach() {
    let window = WINDOW.load(Ordering::Acquire);
    let scene = SCENE.load(Ordering::Acquire);
    if window.is_null() || scene.is_null() {
        return;
    }
    // SAFETY: 둘 다 메인 스레드에서만 저장되고 여기서도 메인 스레드에서만 쓴다.
    // 창은 tao가, scene은 UIKit이 계속 붙들고 있어서 포인터가 유효하다.
    let window = unsafe { &*window.cast::<UIWindow>() };
    fill_root(window);
    unsafe {
        let _: () = msg_send![window, setWindowScene: scene];
    }
    window.makeKeyAndVisible();
    fill_root(window);
}

/// 웹뷰가 창을 꽉 채우고, 창 크기가 바뀌면 그대로 따라가게 한다.
///
/// scene이 붙기 전에는 화면 크기를 알 수 없어서 tao가 창을 0×0으로 만든다.
/// 웹뷰는 여백까지 함께 늘어나도록 설정돼 있어, 그대로 두면 창이 제 크기가
/// 될 때 늘어난 만큼을 여백과 나눠 가져 화면 한쪽에 작게 그려진다.
fn fill_root(window: &UIWindow) {
    let Some(root) = window.rootViewController().and_then(|controller| controller.view()) else {
        return;
    };
    for child in root.subviews().to_vec() {
        child.setAutoresizingMask(
            UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight,
        );
        child.setFrame(root.bounds());
        show_under_status_bar(&child);
    }
}

/// 상단바 밑에 깔린 내용을 iOS가 흐리게 만들지 않도록 한다.
///
/// iOS 26부터 스크롤 뷰는 상단바와 겹치는 내용을 뿌옇게 처리한다. 이 앱은
/// 배경화면 미리보기에서 바로 그 자리에 알약을 그려 보여 줘야 하므로 끈다.
/// 웹뷰가 아니거나 그 기능이 없는 iOS에서는 아무 일도 하지 않는다.
fn show_under_status_bar(view: &objc2_ui_kit::UIView) {
    // SAFETY: 각 메서드는 있는지 확인한 뒤에만 부르고, 반환 형식은 UIKit 선언과 같다.
    unsafe {
        if !msg_send![view, respondsToSelector: objc2::sel!(scrollView)] {
            return;
        }
        let scroll: *mut AnyObject = msg_send![view, scrollView];
        if scroll.is_null() || !msg_send![scroll, respondsToSelector: objc2::sel!(topEdgeEffect)] {
            return;
        }
        let effect: *mut AnyObject = msg_send![scroll, topEdgeEffect];
        if !effect.is_null() {
            let _: () = msg_send![effect, setHidden: true];
        }
    }
}

/// tao의 앱 델리게이트에 생명주기 알림을 대신 전달한다.
fn forward(send: impl FnOnce(*mut AnyObject, *mut AnyObject)) {
    // SAFETY: 메인 스레드에서 UIKit이 부른 델리게이트 메서드 안이다.
    unsafe {
        let app: *mut AnyObject = msg_send![objc2::class!(UIApplication), sharedApplication];
        let delegate: *mut AnyObject = msg_send![app, delegate];
        if !delegate.is_null() {
            send(app, delegate);
        }
    }
}

/// 지금 앱이 떠 있는 화면의 크기와 위쪽 안전 영역. 창이 아직 없으면 `None`.
pub fn screen() -> Option<battery_art::Screen> {
    let window = WINDOW.load(Ordering::Acquire).cast::<UIWindow>();
    // SAFETY: tao가 만든 창은 앱이 끝날 때까지 살아 있고, 화면 코드는 메인 스레드에서만 돈다.
    let window = unsafe { window.as_ref() }?;
    let bounds = window.bounds();
    Some(battery_art::Screen {
        width: bounds.size.width as f32,
        height: bounds.size.height as f32,
        safe_top: window.safeAreaInsets().top as f32,
        scale: window.screen().scale() as f32,
    })
}
