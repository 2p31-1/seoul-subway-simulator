//! Minimal binding to the system JavaScriptCore.
//!
//! An [`Engine`] lives on the thread which created it. Values on the Rust
//! stack are found by the collector's conservative scan; anything kept
//! longer has to be protected.
use std::ffi::{CString, c_char, c_void};
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::ptr::null;
use std::ptr::null_mut;
use std::time::Instant;

pub type Ref = *mut c_void;
pub type Callback = unsafe extern "C" fn(Ref, Ref, Ref, usize, *const Ref, *mut Ref) -> Ref;
type Release = unsafe extern "C" fn(*mut c_void, *mut c_void);

#[link(name = "JavaScriptCore", kind = "framework")]
unsafe extern "C" {
    fn JSGlobalContextCreate(class: Ref) -> Ref;
    fn JSGlobalContextRelease(context: Ref);
    fn JSContextGetGlobalObject(context: Ref) -> Ref;
    fn JSGarbageCollect(context: Ref);
    fn JSEvaluateScript(c: Ref, script: Ref, this: Ref, url: Ref, line: i32, e: *mut Ref) -> Ref;
    fn JSStringCreateWithUTF8CString(text: *const c_char) -> Ref;
    fn JSStringGetMaximumUTF8CStringSize(text: Ref) -> usize;
    fn JSStringGetUTF8CString(text: Ref, out: *mut c_char, size: usize) -> usize;
    fn JSStringRelease(text: Ref);
    fn JSValueToStringCopy(c: Ref, value: Ref, e: *mut Ref) -> Ref;
    fn JSValueToNumber(c: Ref, value: Ref, e: *mut Ref) -> f64;
    fn JSValueIsObject(c: Ref, value: Ref) -> bool;
    fn JSValueMakeNumber(c: Ref, value: f64) -> Ref;
    fn JSValueMakeNull(c: Ref) -> Ref;
    fn JSValueMakeUndefined(c: Ref) -> Ref;
    fn JSValueMakeBoolean(c: Ref, value: bool) -> Ref;
    fn JSObjectGetTypedArrayBytesPtr(c: Ref, array: Ref, e: *mut Ref) -> *mut c_void;
    fn JSObjectGetTypedArrayByteLength(c: Ref, array: Ref, e: *mut Ref) -> usize;
    fn JSValueMakeString(c: Ref, text: Ref) -> Ref;
    fn JSObjectMake(c: Ref, class: Ref, data: *mut c_void) -> Ref;
    fn JSObjectMakeArray(c: Ref, n: usize, values: *const Ref, e: *mut Ref) -> Ref;
    fn JSObjectMakeFunctionWithCallback(c: Ref, name: Ref, call: Callback) -> Ref;
    fn JSObjectMakeArrayBufferWithBytesNoCopy(
        c: Ref,
        bytes: *mut c_void,
        n: usize,
        release: Release,
        context: *mut c_void,
        e: *mut Ref,
    ) -> Ref;
    fn JSObjectGetArrayBufferBytesPtr(c: Ref, buffer: Ref, e: *mut Ref) -> *mut c_void;
    fn JSObjectGetArrayBufferByteLength(c: Ref, buffer: Ref, e: *mut Ref) -> usize;
    fn JSObjectGetProperty(c: Ref, object: Ref, name: Ref, e: *mut Ref) -> Ref;
    fn JSObjectSetProperty(c: Ref, o: Ref, name: Ref, value: Ref, attributes: u32, e: *mut Ref);
}

#[cfg(target_os = "macos")]
#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    fn SecTaskCreateFromSelf(allocator: *const c_void) -> *const c_void;
    fn SecTaskCopyValueForEntitlement(
        task: *const c_void,
        name: *const c_void,
        e: *mut *const c_void,
    ) -> *const c_void;
}

#[cfg(target_os = "macos")]
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFBooleanTrue: *const c_void;
    fn CFStringCreateWithCString(
        allocator: *const c_void,
        text: *const c_char,
        encoding: u32,
    ) -> *const c_void;
    fn CFEqual(a: *const c_void, b: *const c_void) -> u8;
    fn CFRelease(object: *const c_void);
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopDefaultMode: *const c_void;
    fn CFRunLoopGetCurrent() -> *const c_void;
    fn CFRunLoopGetMain() -> *const c_void;
    fn CFRunLoopRunInMode(mode: *const c_void, seconds: f64, one: u8) -> i32;
}

unsafe fn string(text: &str) -> Ref {
    // A C string ends at the first NUL. No script or file name holds one.
    let text = CString::new(text.replace('\0', "\u{fffd}")).unwrap();
    unsafe { JSStringCreateWithUTF8CString(text.as_ptr()) }
}

unsafe fn rust_string(text: Ref) -> String {
    unsafe {
        let mut bytes = vec![0u8; JSStringGetMaximumUTF8CStringSize(text)];
        let n = JSStringGetUTF8CString(text, bytes.as_mut_ptr().cast(), bytes.len());
        bytes.truncate(n.saturating_sub(1));
        String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into())
    }
}

/// Text of any value. Empty when its conversion throws.
pub unsafe fn text(c: Ref, value: Ref) -> String {
    unsafe {
        let copy = JSValueToStringCopy(c, value, null_mut());
        if copy.is_null() {
            return String::new();
        }
        let out = rust_string(copy);
        JSStringRelease(copy);
        out
    }
}

pub unsafe fn number(c: Ref, value: Ref) -> f64 {
    unsafe { JSValueToNumber(c, value, null_mut()) }
}

pub unsafe fn property(c: Ref, object: Ref, name: &str) -> Ref {
    unsafe {
        let key = string(name);
        let value = JSObjectGetProperty(c, object, key, null_mut());
        JSStringRelease(key);
        value
    }
}

unsafe fn set(c: Ref, object: Ref, name: &str, value: Ref) {
    unsafe {
        let key = string(name);
        JSObjectSetProperty(c, object, key, value, 0, null_mut());
        JSStringRelease(key);
    }
}

pub unsafe fn js_text(c: Ref, value: &str) -> Ref {
    unsafe {
        let copy = string(value);
        let out = JSValueMakeString(c, copy);
        JSStringRelease(copy);
        out
    }
}

pub unsafe fn js_number(c: Ref, value: f64) -> Ref {
    unsafe { JSValueMakeNumber(c, value) }
}

pub unsafe fn js_null(c: Ref) -> Ref {
    unsafe { JSValueMakeNull(c) }
}

pub unsafe fn js_bool(c: Ref, value: bool) -> Ref {
    unsafe { JSValueMakeBoolean(c, value) }
}

pub unsafe fn js_array(c: Ref, values: &[Ref]) -> Ref {
    unsafe { JSObjectMakeArray(c, values.len(), values.as_ptr(), null_mut()) }
}

/// Copy the first numbers of a Float64Array.
pub unsafe fn floats(c: Ref, value: Ref, n: usize) -> Vec<f64> {
    unsafe {
        let size = JSObjectGetTypedArrayByteLength(c, value, null_mut()) / 8;
        let p = JSObjectGetTypedArrayBytesPtr(c, value, null_mut());
        if p.is_null() {
            return Vec::new();
        }
        std::slice::from_raw_parts(p.cast::<f64>(), n.min(size)).to_vec()
    }
}

unsafe extern "C" fn release(bytes: *mut c_void, n: *mut c_void) {
    let slice = std::ptr::slice_from_raw_parts_mut(bytes as *mut u8, n as usize);
    drop(unsafe { Box::from_raw(slice) });
}

/// Move bytes into an ArrayBuffer without a copy.
pub unsafe fn buffer(c: Ref, bytes: Vec<u8>, e: *mut Ref) -> Ref {
    unsafe {
        let n = bytes.len();
        let bytes = Box::into_raw(bytes.into_boxed_slice());
        JSObjectMakeArrayBufferWithBytesNoCopy(c, bytes.cast(), n, release, n as _, e)
    }
}

/// Borrow an ArrayBuffer. The pointer is valid until the next call into the engine.
pub unsafe fn bytes<'a>(c: Ref, value: Ref) -> &'a [u8] {
    unsafe {
        if value.is_null() || !JSValueIsObject(c, value) {
            return &[];
        }
        let n = JSObjectGetArrayBufferByteLength(c, value, null_mut());
        let p = JSObjectGetArrayBufferBytesPtr(c, value, null_mut());
        if p.is_null() || n == 0 {
            return &[];
        }
        std::slice::from_raw_parts(p.cast(), n)
    }
}

pub unsafe fn throw(c: Ref, message: &str, e: *mut Ref) -> Ref {
    unsafe {
        if !e.is_null() {
            *e = js_text(c, message);
        }
        JSValueMakeUndefined(c)
    }
}

pub unsafe fn argument(c: Ref, n: usize, list: *const Ref, i: usize) -> Ref {
    unsafe { if i < n { *list.add(i) } else { JSValueMakeUndefined(c) } }
}

thread_local! {
    static ROOT: std::cell::RefCell<PathBuf> = const { std::cell::RefCell::new(PathBuf::new()) };
    static CLOCK: Instant = Instant::now();
    static GARBAGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Files are named relative to public/. Nothing outside it can be read.
fn resource(name: &str) -> Option<PathBuf> {
    let plain = Path::new(name)
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)));
    plain.then(|| ROOT.with(|r| r.borrow().join(name)))
}

/// Image headers, including the metadata in front of a JPEG frame.
fn head(path: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut out = Vec::new();
    std::fs::File::open(path)?.take(256 << 10).read_to_end(&mut out)?;
    Ok(out)
}

unsafe extern "C" fn read(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, e: *mut Ref) -> Ref {
    unsafe {
        let name = text(c, argument(c, n, a, 0));
        match resource(&name).and_then(|p| std::fs::read(p).ok()) {
            Some(data) => buffer(c, data, e),
            None => JSValueMakeNull(c),
        }
    }
}

unsafe extern "C" fn gunzip(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, e: *mut Ref) -> Ref {
    unsafe {
        let mut out = Vec::new();
        let source = bytes(c, argument(c, n, a, 0));
        match std::io::Read::read_to_end(&mut flate2::read::MultiGzDecoder::new(source), &mut out) {
            Ok(_) => buffer(c, out, e),
            Err(x) => throw(c, &format!("gzip 해제 실패: {x}"), e),
        }
    }
}

unsafe extern "C" fn decode(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, _: *mut Ref) -> Ref {
    unsafe { js_text(c, &String::from_utf8_lossy(bytes(c, argument(c, n, a, 0)))) }
}

unsafe extern "C" fn utf8(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, e: *mut Ref) -> Ref {
    unsafe { buffer(c, text(c, argument(c, n, a, 0)).into_bytes(), e) }
}

unsafe extern "C" fn size(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, e: *mut Ref) -> Ref {
    unsafe {
        let name = text(c, argument(c, n, a, 0));
        let found = resource(&name)
            .and_then(|p| head(&p).ok())
            .and_then(|b| super::image_size(&b));
        match found {
            Some((w, h)) => {
                let list = [JSValueMakeNumber(c, w as f64), JSValueMakeNumber(c, h as f64)];
                JSObjectMakeArray(c, 2, list.as_ptr(), e)
            }
            None => JSValueMakeNull(c),
        }
    }
}

unsafe extern "C" fn now(c: Ref, _: Ref, _: Ref, _: usize, _: *const Ref, _: *mut Ref) -> Ref {
    unsafe { JSValueMakeNumber(c, CLOCK.with(|t| t.elapsed().as_secs_f64() * 1000.)) }
}

unsafe extern "C" fn log(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, _: *mut Ref) -> Ref {
    unsafe {
        let level = text(c, argument(c, n, a, 0));
        if level != "log" && level != "debug" {
            eprintln!("장면 {level}: {}", text(c, argument(c, n, a, 1)));
        }
        JSValueMakeUndefined(c)
    }
}

/// The scene asks for a collection once a new world is complete.
unsafe extern "C" fn garbage(c: Ref, _: Ref, _: Ref, _: usize, _: *const Ref, _: *mut Ref) -> Ref {
    GARBAGE.set(true);
    unsafe { JSValueMakeUndefined(c) }
}

pub struct Engine {
    context: Ref,
    native: Ref,
}

impl Engine {
    /// `root` is the public/ directory which the scene code fetches from.
    pub fn new(root: &Path) -> Self {
        ROOT.with(|r| *r.borrow_mut() = root.to_path_buf());
        CLOCK.with(|_| ());
        unsafe {
            let context = JSGlobalContextCreate(null_mut());
            let native = JSObjectMake(context, null_mut(), null_mut());
            set(context, JSContextGetGlobalObject(context), "native", native);
            let engine = Self { context, native };
            let table: [(&str, Callback); 10] = [
                ("read", read),
                ("gunzip", gunzip),
                ("text", decode),
                ("utf8", utf8),
                ("size", size),
                ("now", now),
                ("log", log),
                ("garbage", garbage),
                ("paint", super::canvas::paint),
                ("measure", super::canvas::measure),
            ];
            for (name, call) in table {
                engine.function(name, call);
            }
            engine
        }
    }

    /// Add `native.<name>` before the scene bundle is loaded.
    pub fn function(&self, name: &str, call: Callback) {
        unsafe {
            let key = string(name);
            let f = JSObjectMakeFunctionWithCallback(self.context, key, call);
            JSStringRelease(key);
            set(self.context, self.native, name, f);
        }
    }

    fn evaluate(&self, source: &str, url: &str) -> Result<Ref, String> {
        unsafe {
            let (script, name) = (string(source), string(url));
            let mut e = null_mut();
            let value = JSEvaluateScript(self.context, script, null_mut(), name, 1, &mut e);
            JSStringRelease(script);
            JSStringRelease(name);
            if e.is_null() { Ok(value) } else { Err(self.describe(e)) }
        }
    }

    fn describe(&self, e: Ref) -> String {
        unsafe {
            let mut out = text(self.context, e);
            if JSValueIsObject(self.context, e) {
                let stack = text(self.context, property(self.context, e, "stack"));
                let line = text(self.context, property(self.context, e, "line"));
                out += &format!(" (줄 {line})\n{stack}");
            }
            out
        }
    }

    pub fn run(&self, source: &str, url: &str) -> Result<(), String> {
        let result = self.evaluate(source, url).map(|_| ());
        self.tidy();
        result
    }

    /// Only after a script have its variables gone out of scope.
    fn tidy(&self) {
        if GARBAGE.take() {
            self.collect();
        }
    }

    pub fn eval_text(&self, source: &str) -> Result<String, String> {
        self.evaluate(source, "host").map(|v| unsafe { text(self.context, v) })
    }

    pub fn eval_number(&self, source: &str) -> Result<f64, String> {
        self.evaluate(source, "host").map(|v| unsafe { number(self.context, v) })
    }

    /// Copy the ArrayBuffer which the expression returns.
    pub fn eval_bytes(&self, source: &str) -> Result<Vec<u8>, String> {
        let out = self.evaluate(source, "host").map(|v| unsafe { bytes(self.context, v).to_vec() });
        self.tidy();
        out
    }

    /// Free unreachable objects. Alone, the call works late or in part on a
    /// thread whose run loop never turns, as on the scene thread, so it
    /// turns here for 0.3 s. Small heaps are left as they are. Shorter times have not been tried.
    pub fn collect(&self) {
        unsafe {
            JSGarbageCollect(self.context);
            if CFRunLoopGetCurrent() != CFRunLoopGetMain() {
                CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.3, 0);
            }
        }
    }

    /// Without com.apple.security.cs.allow-jit the engine silently falls
    /// back to its interpreter. Timing a loop is unreliable on a busy
    /// machine, so ask for the entitlement itself.
    #[cfg(target_os = "macos")]
    pub fn has_jit() -> bool {
        unsafe {
            let task = SecTaskCreateFromSelf(null());
            if task.is_null() {
                return false;
            }
            let name = c"com.apple.security.cs.allow-jit";
            let key = CFStringCreateWithCString(null(), name.as_ptr(), 0x0800_0100);
            let value = SecTaskCopyValueForEntitlement(task, key, null_mut());
            let on = !value.is_null() && CFEqual(value, kCFBooleanTrue) != 0;
            for object in [value, key, task] {
                if !object.is_null() {
                    CFRelease(object);
                }
            }
            on
        }
    }
    /// Apps never get the entitlement on iOS.
    #[cfg(not(target_os = "macos"))]
    pub fn has_jit() -> bool {
        false
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        unsafe { JSGlobalContextRelease(self.context) }
    }
}
