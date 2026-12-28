//! Minimal Objective-C runtime bridge. Only the speech synthesizer uses it,
//! on the main thread and inside a local autorelease pool. The iOS audio session belongs to the Swift host and is never
//! touched from Rust.
use std::ffi::{CStr, c_char, c_void};

pub(crate) type Id = *mut c_void;

#[link(name = "objc")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn sel_registerName(name: *const c_char) -> Id;
    pub(crate) fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

// Referencing a symbol keeps the framework linked so that its classes are
// registered before objc_getClass looks them up.
#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {
    static AVSpeechUtteranceDefaultSpeechRate: f32;
}

pub(crate) fn default_speech_rate() -> f32 {
    // SAFETY: an immutable framework constant.
    unsafe { AVSpeechUtteranceDefaultSpeechRate }
}
#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopDefaultMode: *const c_void;
    fn CFRunLoopRunInMode(mode: *const c_void, seconds: f64, once: u8) -> i32;
}

pub(crate) fn main_thread() -> bool {
    unsafe extern "C" {
        fn pthread_main_np() -> i32;
    }
    // SAFETY: no preconditions.
    unsafe { pthread_main_np() != 0 }
}

/// For what the system calls: a panic must not leave a C function, where it
/// would end the whole app. The hook of `ios_fault` has noted it by then.
pub(crate) fn contain(work: impl FnOnce()) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).is_ok()
}

/// Do this on the main thread: at once if this is it, otherwise soon and in
/// the order of the calls.
pub(crate) fn on_main(work: impl FnOnce() + Send + 'static) {
    type Work = Box<dyn FnOnce() + Send>;
    #[repr(C)]
    struct Queue([u8; 0]);
    unsafe extern "C" {
        static _dispatch_main_q: Queue;
        fn dispatch_async_f(queue: *const Queue, context: *mut c_void, work: extern "C" fn(*mut c_void));
    }
    extern "C" fn run(context: *mut c_void) {
        // SAFETY: the box made below, which comes here once.
        let work = unsafe { Box::from_raw(context.cast::<Work>()) };
        contain(|| pool(*work));
    }
    if main_thread() {
        return work();
    }
    let work: Box<Work> = Box::new(Box::new(work));
    // SAFETY: the main queue lives as long as the process.
    unsafe { dispatch_async_f(&raw const _dispatch_main_q, Box::into_raw(work).cast(), run) }
}

/// Handle what is queued for this thread's run loop. A windowless process
/// has no event loop that would.
pub(crate) fn run_loop(seconds: f64) {
    // SAFETY: runs the current thread's own loop.
    pool(|| unsafe {
        CFRunLoopRunInMode(kCFRunLoopDefaultMode, seconds, 1);
    });
}

/// `msg!(receiver, "selector:with:", arg => Type, ...; Return)`
macro_rules! msg {
    ($obj:expr, $sel:literal $(, $arg:expr => $ty:ty)* ; $ret:ty) => {{
        let f: unsafe extern "C" fn($crate::audio::apple::Id, $crate::audio::apple::Id $(, $ty)*) -> $ret =
            std::mem::transmute($crate::audio::apple::objc_msgSend as unsafe extern "C" fn());
        f($obj, $crate::audio::apple::sel(concat!($sel, "\0")) $(, $arg)*)
    }};
}
pub(crate) use msg;

pub(crate) fn sel(name: &'static str) -> Id {
    // SAFETY: callers pass a NUL-terminated literal.
    unsafe { sel_registerName(name.as_ptr().cast()) }
}

pub(crate) fn class(name: &'static str) -> Id {
    // SAFETY: NUL-terminated literal. Returns null for an unknown class.
    unsafe { objc_getClass(name.as_ptr().cast()) }
}

pub(crate) fn pool<R>(f: impl FnOnce() -> R) -> R {
    struct Pool(*mut c_void);
    impl Drop for Pool {
        fn drop(&mut self) {
            // SAFETY: pops exactly the pool pushed below, also on unwind.
            unsafe { objc_autoreleasePoolPop(self.0) }
        }
    }
    // SAFETY: balanced by Pool::drop on the same thread.
    let _pool = Pool(unsafe { objc_autoreleasePoolPush() });
    f()
}

/// A +1 NSString, released when dropped.
pub(crate) struct NsString(pub(crate) Id);
impl NsString {
    pub(crate) fn new(text: &str) -> Option<Self> {
        const UTF8: usize = 4;
        // SAFETY: alloc/init pair with a valid byte buffer and length.
        let raw = unsafe {
            let alloc = msg!(class("NSString\0"), "alloc"; Id);
            msg!(alloc, "initWithBytes:length:encoding:",
                text.as_ptr() => *const u8, text.len() => usize, UTF8 => usize; Id)
        };
        (!raw.is_null()).then_some(Self(raw))
    }
}
impl Drop for NsString {
    fn drop(&mut self) {
        // SAFETY: owned +1 reference.
        unsafe { msg!(self.0, "release"; ()) }
    }
}

/// Copy an NSString into Rust. The receiver may be null.
pub(crate) fn string(ns: Id) -> String {
    if ns.is_null() {
        return String::new();
    }
    // SAFETY: UTF8String is valid for the current autorelease pool.
    unsafe {
        let ptr = msg!(ns, "UTF8String"; *const c_char);
        if ptr.is_null() {
            String::new()
        } else {
            CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    }
}
