//! 홈 화면 위젯에게 "다시 그려 달라"고 알린다.
//!
//! 위젯을 다시 그리게 하는 `WidgetCenter`는 Swift에서만 부를 수 있다. 그래서
//! 앱 번들에 그 한 줄짜리 Swift 다리(`MallangBridge.framework`)를 넣어 두고
//! 여기서 불러 쓴다. 다리가 없으면(맥 미리보기 등) 아무 일도 하지 않는다.

/// 저장소에 새로 적은 내용으로 위젯을 다시 그리게 한다.
pub fn reload() {
    #[cfg(target_os = "ios")]
    if let Some(reload) = bridge::reload_fn() {
        // SAFETY: 인자도 반환값도 없는 C 함수다.
        unsafe { reload() };
    }
}

#[cfg(target_os = "ios")]
mod bridge {
    use std::{
        ffi::{CString, c_char, c_int, c_void},
        os::unix::ffi::OsStrExt,
        sync::OnceLock,
    };

    unsafe extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }

    const RTLD_NOW: c_int = 2;

    pub type Reload = unsafe extern "C" fn();

    /// 다리를 한 번만 찾아 두고 계속 쓴다. 못 찾으면 `None`.
    pub fn reload_fn() -> Option<Reload> {
        static FOUND: OnceLock<Option<Reload>> = OnceLock::new();
        *FOUND.get_or_init(find)
    }

    fn find() -> Option<Reload> {
        let exe = std::env::current_exe().ok()?;
        let library = exe.parent()?.join("Frameworks/MallangBridge.framework/MallangBridge");
        let path = CString::new(library.as_os_str().as_bytes()).ok()?;
        // SAFETY: 둘 다 NUL로 끝나는 문자열을 받고, 실패하면 null을 돌려준다.
        let symbol = unsafe {
            let handle = dlopen(path.as_ptr(), RTLD_NOW);
            if handle.is_null() {
                return None;
            }
            dlsym(handle, c"mallang_reload_widgets".as_ptr())
        };
        if symbol.is_null() {
            return None;
        }
        // SAFETY: 이 이름의 함수는 다리 쪽에서 `() -> Void`로 내보낸다.
        Some(unsafe { std::mem::transmute::<*mut c_void, Reload>(symbol) })
    }
}
