//! 만든 그림을 아이폰의 사진 앱에 저장한다.
//!
//! 처음 저장할 때 iOS가 사용자에게 사진 추가를 허용할지 묻는다. 결과는
//! 나중에 UIKit이 알려 주므로, 화면 쪽은 `status()`를 다시 물어서 알아낸다.

use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicPtr, AtomicU8, Ordering};

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{ClassType, define_class, msg_send, sel};
use objc2_foundation::NSData;
use objc2_ui_kit::UIImage;

/// 마지막 저장이 어떻게 됐는지.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Idle,
    Saving,
    Saved,
    /// 사용자가 허용하지 않았거나 저장 공간이 없을 때.
    Failed,
}

static STATUS: AtomicU8 = AtomicU8::new(Status::Idle as u8);
/// 저장 결과를 받는 객체. 한 번 만들어 앱이 끝날 때까지 둔다.
static RECEIVER: AtomicPtr<AnyObject> = AtomicPtr::new(ptr::null_mut());

pub fn status() -> Status {
    match STATUS.load(Ordering::Relaxed) {
        1 => Status::Saving,
        2 => Status::Saved,
        3 => Status::Failed,
        _ => Status::Idle,
    }
}

fn set(status: Status) {
    STATUS.store(status as u8, Ordering::Relaxed);
}

define_class!(
    // SAFETY: NSObject는 하위 클래스를 만들어도 되고, 인스턴스 변수도 두지 않는다.
    #[unsafe(super(NSObject))]
    #[name = "MallangPhotoReceiver"]
    struct Receiver;

    impl Receiver {
        /// 저장이 끝나면 UIKit이 부른다. 실패했으면 `error`가 있다.
        #[unsafe(method(image:didFinishSavingWithError:contextInfo:))]
        fn finished(&self, _image: &AnyObject, error: Option<&AnyObject>, _context: *mut c_void) {
            set(if error.is_none() { Status::Saved } else { Status::Failed });
        }
    }
);

fn receiver() -> &'static AnyObject {
    let mut found = RECEIVER.load(Ordering::Acquire);
    if found.is_null() {
        // SAFETY: 인스턴스 변수가 없는 NSObject 하위 클래스라 `new`로 만들면 된다.
        let made: Retained<Receiver> = unsafe { msg_send![Receiver::class(), new] };
        found = Retained::into_raw(made).cast();
        RECEIVER.store(found, Ordering::Release);
    }
    // SAFETY: 위에서 만든 객체를 놓아주지 않으므로 계속 살아 있다.
    unsafe { &*found }
}

/// PNG 한 장을 사진 앱에 넣어 달라고 부탁한다. 결과는 `status()`로 나온다.
pub fn save(png: &[u8]) {
    let Some(image) = UIImage::imageWithData(&NSData::with_bytes(png)) else {
        set(Status::Failed);
        return;
    };
    set(Status::Saving);
    // SAFETY: 받는 객체는 이 셀렉터의 메서드를 갖고 있고, contextInfo는 쓰지 않는다.
    unsafe {
        image.write_to_saved_photos_album(
            Some(receiver()),
            Some(sel!(image:didFinishSavingWithError:contextInfo:)),
            ptr::null_mut(),
        );
    }
}
