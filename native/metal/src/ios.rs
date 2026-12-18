//! C ABI for the iOS UIKit host (`include/seoul_metal.h`). The Swift app
//! owns the UIView, its CAMetalLayer and the CADisplayLink; the engine
//! renders into the layer through wgpu Metal and reuses the desktop
//! simulation, routes and input handling (`app::Host`).
//!
//! Every function must be called on the main thread. Panics never cross
//! the boundary: they are caught and reported as a failed call.
//!
//! `seoul_metal_state_json` fields (absent = unknown):
//! screen (selector|driving|paused|help|map), startup, view (cab|front|
//! chase|drone|platform|cabin|free|fly), view_title, speed_kmh, notch
//! ("EB", "B8".."B1", "N", "P1".."P5"), notch_index (-9..5), split_handle,
//! reverser (F|N|R), doors_open, door_mode (auto|manual), traction_ready,
//! ato, route (catalog key), line, code, direction, position_m, time
//! (HH:MM), paused, muted, hud, help, follow_mouse, headlight, fog_lights,
//! fov, fps, sampled_traction, touch, selector {route, stop, line, code,
//! direction, station, time, digits, follow}, pause_menu {index, count},
//! insets [top, left, bottom, right], route_key, stop_index, notch_min,
//! notch_max, fog_light, map_zoom (relative to the fitted route, null when
//! the map is closed), buzzer_s, buzzer_active, reverser_ready,
//! flight_speed (m/s or null), fps_visible, night, darkness, yaw, pitch
//! (degrees), eye ([x, y, z] m), door_phase (0 closed..1 open),
//! doors_moving.
//! `{"cmd":"test_speed","kmh":N}` is honoured only in debug builds.
//! The compiled engine is the same on iOS and macOS, so the ABI can be
//! exercised by `cargo test` with a NULL layer (offscreen rendering).
use crate::{
    app::{Frame, Host},
    render::SurfaceSource,
};
use serde_json::Value;
use std::{
    cell::RefCell,
    ffi::{CStr, c_char, c_void},
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
};
use winit::keyboard::KeyCode;

pub const ABI_VERSION: u32 = 1;

pub const FRAME_PRESENTED: u32 = 0;
pub const FRAME_SKIPPED: u32 = 1;
pub const FRAME_ERROR: u32 = 2;

pub const CAP_AUDIO: u32 = 1 << 0;
pub const CAP_HUD: u32 = 1 << 1;
pub const CAP_RENDER_OPTIONS: u32 = 1 << 2;
pub const CAP_SESSION: u32 = 1 << 3;
pub const CAP_AUDIO_VOLUME: u32 = 1 << 4;

/// Opaque engine handle (`SeoulMetal *` in C).
pub struct SeoulMetal {
    host: Host,
}

thread_local! {
    static LAST_ERROR: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Record an error for `seoul_metal_last_error`. Runs outside any
/// `catch_unwind`, right under an `extern "C"` boundary, so it must never
/// panic: `eprintln!` panics when stderr fails (a closed pipe), and the
/// thread-local may be borrowed or already torn down.
fn fail(message: String) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "SeoulMetal: {message}");
    let _ = LAST_ERROR.try_with(|e| {
        if let Ok(mut last) = e.try_borrow_mut() {
            *last = message;
        }
    });
}

fn clear_error() {
    let _ = LAST_ERROR.try_with(|e| {
        if let Ok(mut last) = e.try_borrow_mut() {
            last.clear();
        }
    });
}

/// The panic message; the payload is dropped where a panic in its own
/// `Drop` cannot escape.
fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    let text = payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic".into());
    if let Err(again) = catch_unwind(AssertUnwindSafe(move || drop(payload))) {
        std::mem::forget(again);
    }
    text
}

/// Copy `text` and a NUL into `buf` when it fits; always return its length.
unsafe fn write_buf(text: &[u8], buf: *mut u8, cap: usize) -> usize {
    if !buf.is_null() && text.len() < cap {
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), buf, text.len());
            *buf.add(text.len()) = 0;
        }
    }
    text.len()
}

unsafe fn text<'a>(s: *const c_char) -> Option<&'a str> {
    if s.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(s) }.to_str().ok()
}

/// Run `f` on a live engine, catching panics. NULL handles do nothing.
fn with<T>(engine: *mut SeoulMetal, default: T, f: impl FnOnce(&mut Host) -> T) -> T {
    // SAFETY: the host passes a handle from seoul_metal_create that it has
    // not destroyed, on the main thread only.
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return default;
    };
    guard(default, || f(&mut engine.host))
}

/// Run `f`, turning a panic into `default` and a last error.
fn guard<T>(default: T, f: impl FnOnce() -> T) -> T {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => v,
        Err(e) => {
            fail(panic_text(e));
            default
        }
    }
}

/// Options that only make sense for the macOS command line.
const DESKTOP_ONLY: &[&str] = &[
    "--headless",
    "--capture",
    "--frames",
    "--list",
    "--help",
    "-h",
];

fn launch_args(args_json: Option<&str>) -> Result<Vec<String>, String> {
    let args: Vec<String> = match args_json.map(str::trim) {
        None | Some("") => Vec::new(),
        Some(json) => serde_json::from_str(json).map_err(|e| format!("args_json: {e}"))?,
    };
    if let Some(arg) = args.iter().find(|a| DESKTOP_ONLY.contains(&a.as_str())) {
        return Err(format!("{arg} 옵션은 iOS에서 지원하지 않습니다."));
    }
    Ok(args)
}

fn create(
    layer: *mut c_void,
    width: u32,
    height: u32,
    scale: f32,
    resource_dir: Option<&str>,
    args_json: Option<&str>,
) -> Result<Box<SeoulMetal>, String> {
    if let Some(dir) = resource_dir.filter(|d| !d.is_empty()) {
        let dir = PathBuf::from(dir);
        if !dir.join("data").is_dir() {
            return Err(format!("{}/data 폴더가 없습니다.", dir.display()));
        }
        crate::set_resource_dir(dir);
    }
    let args = launch_args(args_json)?;
    let launch = crate::cli::configure(args.into_iter())?;
    // SAFETY: the header requires a live CAMetalLayer that outlives the
    // engine. NULL renders offscreen (tests and previews).
    let source = unsafe { SurfaceSource::metal_layer(layer) }.unwrap_or(SurfaceSource::Offscreen);
    let scale = if scale.is_finite() && scale > 0. {
        scale as f64
    } else {
        1.
    };
    let host = Host::new(launch, source, width, height, scale)?;
    Ok(Box::new(SeoulMetal { host }))
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_abi_version() -> u32 {
    ABI_VERSION
}

/// # Safety
/// `layer` is NULL or a live `CAMetalLayer *`; strings are NULL or
/// NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_create(
    layer: *mut c_void,
    width_px: u32,
    height_px: u32,
    scale: f32,
    resource_dir: *const c_char,
    args_json: *const c_char,
) -> *mut SeoulMetal {
    clear_error();
    let (dir, args) = unsafe { (text(resource_dir), text(args_json)) };
    if !resource_dir.is_null() && dir.is_none() || !args_json.is_null() && args.is_none() {
        fail("resource_dir/args_json은 UTF-8이어야 합니다.".into());
        return std::ptr::null_mut();
    }
    match catch_unwind(AssertUnwindSafe(|| {
        create(layer, width_px, height_px, scale, dir, args)
    })) {
        Ok(Ok(engine)) => Box::into_raw(engine),
        Ok(Err(message)) => {
            fail(message);
            std::ptr::null_mut()
        }
        Err(e) => {
            fail(panic_text(e));
            std::ptr::null_mut()
        }
    }
}

/// # Safety
/// `engine` is NULL or a handle from `seoul_metal_create`, destroyed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_destroy(engine: *mut SeoulMetal) {
    if !engine.is_null() {
        let engine = unsafe { Box::from_raw(engine) };
        if let Err(e) = catch_unwind(AssertUnwindSafe(move || drop(engine))) {
            fail(panic_text(e));
        }
    }
}

/// # Safety
/// `buf` is NULL or writable for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_last_error(buf: *mut c_char, cap: usize) -> usize {
    LAST_ERROR
        .try_with(|e| match e.try_borrow() {
            Ok(last) => unsafe { write_buf(last.as_bytes(), buf.cast(), cap) },
            Err(_) => unsafe { write_buf(b"", buf.cast(), cap) },
        })
        .unwrap_or_else(|_| unsafe { write_buf(b"", buf.cast(), cap) })
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_resize(
    engine: *mut SeoulMetal,
    width_px: u32,
    height_px: u32,
    scale: f32,
    inset_top: f32,
    inset_left: f32,
    inset_bottom: f32,
    inset_right: f32,
) {
    with(engine, (), |h| {
        h.resize(
            width_px,
            height_px,
            scale as f64,
            [inset_top, inset_left, inset_bottom, inset_right],
        )
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_frame(engine: *mut SeoulMetal, timestamp_s: f64) -> u32 {
    with(engine, FRAME_ERROR, |h| match h.frame(timestamp_s) {
        Frame::Presented => FRAME_PRESENTED,
        Frame::Skipped => FRAME_SKIPPED,
        Frame::Error => FRAME_ERROR,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_set_active(engine: *mut SeoulMetal, active: bool) {
    with(engine, (), |h| h.set_active(active))
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_memory_warning(engine: *mut SeoulMetal, level: u32) {
    with(engine, (), |h| h.memory_warning(level))
}

/// USB HID keyboard usage page 0x07 (UIKeyboardHIDUsage) to the physical
/// keys the desktop keyboard map uses.
pub fn hid_key(usage: u16) -> Option<KeyCode> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO,
        KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
    ];
    const DIGITS: [KeyCode; 10] = [
        Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Digit0,
    ];
    const FKEYS: [KeyCode; 12] = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    const PAD: [KeyCode; 10] = [
        Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9, Numpad0,
    ];
    let u = usage as usize;
    Some(match usage {
        0x04..=0x1D => LETTERS[u - 0x04],
        0x1E..=0x27 => DIGITS[u - 0x1E],
        0x28 => Enter,
        0x29 => Escape,
        0x2A => Backspace,
        0x2B => Tab,
        0x2C => Space,
        0x2D => Minus,
        0x2E => Equal,
        0x2F => BracketLeft,
        0x30 => BracketRight,
        0x31 => Backslash,
        0x33 => Semicolon,
        0x34 => Quote,
        0x35 => Backquote,
        0x36 => Comma,
        0x37 => Period,
        0x38 => Slash,
        0x39 => CapsLock,
        0x3A..=0x45 => FKEYS[u - 0x3A],
        0x49 => Insert,
        0x4A => Home,
        0x4B => PageUp,
        0x4C => Delete,
        0x4D => End,
        0x4E => PageDown,
        0x4F => ArrowRight,
        0x50 => ArrowLeft,
        0x51 => ArrowDown,
        0x52 => ArrowUp,
        0x54 => NumpadDivide,
        0x55 => NumpadMultiply,
        0x56 => NumpadSubtract,
        0x57 => NumpadAdd,
        0x58 => NumpadEnter,
        0x59..=0x62 => PAD[u - 0x59],
        0x63 => NumpadDecimal,
        0xE0 => ControlLeft,
        0xE1 => ShiftLeft,
        0xE2 => AltLeft,
        0xE3 => SuperLeft,
        0xE4 => ControlRight,
        0xE5 => ShiftRight,
        0xE6 => AltRight,
        0xE7 => SuperRight,
        _ => return None,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_key(
    engine: *mut SeoulMetal,
    hid_usage: u16,
    pressed: bool,
    modifiers: u32,
) {
    if let Some(code) = hid_key(hid_usage) {
        with(engine, (), |h| h.key(code, pressed, modifiers))
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_pointer(engine: *mut SeoulMetal, phase: u32, x_pt: f32, y_pt: f32) {
    if phase <= 3 {
        with(engine, (), |h| h.pointer(phase, x_pt, y_pt))
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_set_overlay_insets(
    engine: *mut SeoulMetal,
    top: f32,
    left: f32,
    bottom: f32,
    right: f32,
) {
    with(engine, (), |h| h.set_overlay([top, left, bottom, right]))
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_look(engine: *mut SeoulMetal, dx_pt: f32, dy_pt: f32) {
    with(engine, (), |h| h.look(dx_pt, dy_pt))
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_zoom(engine: *mut SeoulMetal, wheel_lines: f32) {
    with(engine, (), |h| h.zoom(wheel_lines))
}

fn json_out(
    engine: *mut SeoulMetal,
    buf: *mut u8,
    cap: usize,
    f: impl FnOnce(&Host) -> Value,
) -> usize {
    let text = with(engine, Vec::new(), |h| f(h).to_string().into_bytes());
    unsafe { write_buf(&text, buf, cap) }
}

/// # Safety
/// `buf` is NULL or writable for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_state_json(
    engine: *mut SeoulMetal,
    buf: *mut c_char,
    cap: usize,
) -> usize {
    json_out(engine, buf.cast(), cap, Host::state)
}

/// # Safety
/// `buf` is NULL or writable for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_catalog_json(
    engine: *mut SeoulMetal,
    buf: *mut c_char,
    cap: usize,
) -> usize {
    json_out(engine, buf.cast(), cap, Host::catalog)
}

/// # Safety
/// `json` is NULL or NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_command(engine: *mut SeoulMetal, json: *const c_char) -> bool {
    let Some(cmd) = unsafe { text(json) }.and_then(|t| serde_json::from_str::<Value>(t).ok())
    else {
        return false;
    };
    with(engine, false, |h| h.command(&cmd))
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_capabilities(engine: *mut SeoulMetal) -> u32 {
    if engine.is_null() {
        return 0;
    }
    CAP_AUDIO | CAP_HUD | CAP_RENDER_OPTIONS | CAP_SESSION | CAP_AUDIO_VOLUME
}

/// # Safety
/// `buf` is NULL or writable for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_render_options_json(
    engine: *mut SeoulMetal,
    buf: *mut c_char,
    cap: usize,
) -> usize {
    json_out(engine, buf.cast(), cap, Host::render_options)
}

/// # Safety
/// `id` is NULL or NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_set_render_option(
    engine: *mut SeoulMetal,
    id: *const c_char,
    value: i32,
) -> i32 {
    let Some(id) = (unsafe { text(id) }) else {
        return -1;
    };
    with(engine, -1, |h| h.set_render_option(id, value))
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_recommended_render_scale(engine: *mut SeoulMetal) -> f32 {
    with(engine, 1., |h| h.recommended_render_scale())
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_set_audio(engine: *mut SeoulMetal, master_volume: f32, muted: bool) {
    with(engine, (), |h| h.set_audio(master_volume, muted))
}

#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_set_hud_visible(engine: *mut SeoulMetal, visible: bool) {
    with(engine, (), |h| h.set_hud_visible(visible))
}

/// # Safety
/// `buf` is NULL or writable for `cap` bytes. Returns 0 without a session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_session_snapshot(
    engine: *mut SeoulMetal,
    buf: *mut u8,
    cap: usize,
) -> usize {
    let text = with(engine, Vec::new(), |h| {
        h.snapshot()
            .map_or(Vec::new(), |v| v.to_string().into_bytes())
    });
    unsafe { write_buf(&text, buf, cap) }
}

/// # Safety
/// `bytes` is NULL or readable for `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_session_restore(
    engine: *mut SeoulMetal,
    bytes: *const u8,
    len: usize,
) -> bool {
    if bytes.is_null() {
        return false;
    }
    let data = unsafe { std::slice::from_raw_parts(bytes, len) };
    let Ok(value) = serde_json::from_slice::<Value>(data) else {
        return false;
    };
    with(engine, false, |h| h.restore(&value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn read(f: impl Fn(*mut c_char, usize) -> usize) -> String {
        let len = f(std::ptr::null_mut(), 0);
        let mut buf = vec![0u8; len + 1];
        assert_eq!(f(buf.as_mut_ptr().cast(), buf.len()), len);
        String::from_utf8(buf[..len].to_vec()).unwrap()
    }

    /// A C entry point whose body panics while stderr is a closed pipe
    /// (SIGPIPE ignored, as when a test runner's console goes away). The
    /// panic is caught; reporting it must not panic again past the
    /// `extern "C"` boundary, which aborts (panic_cannot_unwind).
    extern "C" fn broken_stderr_entry() -> u32 {
        guard(FRAME_ERROR, || {
            eprintln!("drawing");
            FRAME_PRESENTED
        })
    }

    #[test]
    fn errors_are_reported_without_a_working_stderr() {
        const CHILD: &str = "SEOUL_IOS_BROKEN_STDERR";
        if std::env::var_os(CHILD).is_none() {
            // Run in a child: fd 2 is process-wide and an abort kills it.
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "ios::tests::errors_are_reported_without_a_working_stderr",
                    "--exact",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "child {:?}: {}",
                out.status,
                String::from_utf8_lossy(&out.stdout)
            );
            assert!(String::from_utf8_lossy(&out.stdout).contains("1 passed"));
            return;
        }
        unsafe extern "C" {
            fn pipe(fds: *mut i32) -> i32;
            fn dup2(from: i32, to: i32) -> i32;
            fn close(fd: i32) -> i32;
            fn signal(sig: i32, handler: usize) -> usize;
        }
        let mut fds = [0i32; 2];
        unsafe {
            signal(13, 1); // SIGPIPE → SIG_IGN
            assert_eq!(pipe(fds.as_mut_ptr()), 0);
            close(fds[0]);
            assert_eq!(dup2(fds[1], 2), 2);
        }
        assert_eq!(broken_stderr_entry(), FRAME_ERROR);
        let error = read(|b, c| unsafe { seoul_metal_last_error(b, c) });
        assert!(error.contains("stderr"), "{error}");
        println!("reported: {error}");
    }

    #[test]
    fn hid_covers_the_desktop_keyboard_map() {
        assert_eq!(hid_key(0x1A), Some(KeyCode::KeyW));
        assert_eq!(hid_key(0x1D), Some(KeyCode::KeyZ));
        assert_eq!(hid_key(0x27), Some(KeyCode::Digit0));
        assert_eq!(hid_key(0x1E), Some(KeyCode::Digit1));
        assert_eq!(hid_key(0x2C), Some(KeyCode::Space));
        assert_eq!(hid_key(0x3A), Some(KeyCode::F1));
        assert_eq!(hid_key(0x3C), Some(KeyCode::F3));
        assert_eq!(hid_key(0x52), Some(KeyCode::ArrowUp));
        assert_eq!(hid_key(0x62), Some(KeyCode::Numpad0));
        assert_eq!(hid_key(0xE1), Some(KeyCode::ShiftLeft));
        assert_eq!(hid_key(0x00), None);
    }

    #[test]
    fn desktop_only_options_are_rejected() {
        assert!(launch_args(None).unwrap().is_empty());
        assert!(launch_args(Some("[]")).unwrap().is_empty());
        assert_eq!(launch_args(Some(r#"["--route","K2"]"#)).unwrap().len(), 2);
        assert!(launch_args(Some(r#"["--capture","x.png"]"#)).is_err());
        assert!(launch_args(Some("{")).is_err());
    }

    #[test]
    fn buffer_convention_reports_length_without_overflow() {
        let mut buf = [7u8; 4];
        assert_eq!(unsafe { write_buf(b"abcd", buf.as_mut_ptr(), 4) }, 4);
        assert_eq!(buf, [7; 4]);
        assert_eq!(unsafe { write_buf(b"abc", buf.as_mut_ptr(), 4) }, 3);
        assert_eq!(&buf, b"abc\0");
    }

    #[test]
    fn null_handles_are_ignored() {
        let null = std::ptr::null_mut();
        assert_eq!(seoul_metal_frame(null, 0.), FRAME_ERROR);
        seoul_metal_key(null, 0x1A, true, 0);
        assert_eq!(seoul_metal_capabilities(null), 0);
        assert_eq!(
            unsafe { seoul_metal_state_json(null, std::ptr::null_mut(), 0) },
            0
        );
    }

    /// Drives a whole session through the C ABI with offscreen rendering.
    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_abi_offscreen_session() {
        let args = CString::new(r#"["--route","K3","--station","옥수","--mute"]"#).unwrap();
        let engine = unsafe {
            seoul_metal_create(
                std::ptr::null_mut(),
                640,
                360,
                2.,
                std::ptr::null(),
                args.as_ptr(),
            )
        };
        assert!(
            !engine.is_null(),
            "{}",
            read(|b, c| unsafe { seoul_metal_last_error(b, c) })
        );
        assert_eq!(seoul_metal_frame(engine, 1.0), FRAME_PRESENTED);
        let state: Value = serde_json::from_str(&read(|b, c| unsafe {
            seoul_metal_state_json(engine, b, c)
        }))
        .unwrap();
        assert_eq!(state["screen"], "driving");
        assert_eq!(state["code"], "K3");
        assert_eq!(state["view"], "cab");
        assert!((0.0..=1.0).contains(&state["door_phase"].as_f64().unwrap()));
        assert!(state["doors_moving"].is_boolean());

        let catalog: Value = serde_json::from_str(&read(|b, c| unsafe {
            seoul_metal_catalog_json(engine, b, c)
        }))
        .unwrap();
        assert!(catalog["routes"].as_array().unwrap().len() >= 2);

        // Driver's view switch through the keyboard map (HID '4' = chase).
        seoul_metal_key(engine, 0x21, true, 0);
        seoul_metal_key(engine, 0x21, false, 0);
        let state: Value = serde_json::from_str(&read(|b, c| unsafe {
            seoul_metal_state_json(engine, b, c)
        }))
        .unwrap();
        assert_eq!(state["view"], "chase");

        let cmd = CString::new(r#"{"cmd":"view","view":"cab"}"#).unwrap();
        assert!(unsafe { seoul_metal_command(engine, cmd.as_ptr()) });
        let cmd = CString::new(r#"{"cmd":"map","open":true}"#).unwrap();
        assert!(unsafe { seoul_metal_command(engine, cmd.as_ptr()) });
        assert_eq!(seoul_metal_frame(engine, 1.1), FRAME_PRESENTED);
        let cmd = CString::new(r#"{"cmd":"map","open":false}"#).unwrap();
        assert!(unsafe { seoul_metal_command(engine, cmd.as_ptr()) });

        let options: Value = serde_json::from_str(&read(|b, c| unsafe {
            seoul_metal_render_options_json(engine, b, c)
        }))
        .unwrap();
        assert!(!options.as_array().unwrap().is_empty());
        let id = CString::new("nope").unwrap();
        assert_eq!(
            unsafe { seoul_metal_set_render_option(engine, id.as_ptr(), 0) },
            -1
        );

        let len = unsafe { seoul_metal_session_snapshot(engine, std::ptr::null_mut(), 0) };
        assert!(len > 0);
        let mut snap = vec![0u8; len + 1];
        unsafe { seoul_metal_session_snapshot(engine, snap.as_mut_ptr(), snap.len()) };
        assert!(unsafe { seoul_metal_session_restore(engine, snap.as_ptr(), len) });

        seoul_metal_set_active(engine, false);
        assert_eq!(seoul_metal_frame(engine, 2.0), FRAME_SKIPPED);
        seoul_metal_set_active(engine, true);
        seoul_metal_resize(engine, 480, 270, 1.5, 0., 0., 0., 0.);
        assert_ne!(seoul_metal_frame(engine, 2.1), FRAME_ERROR);
        unsafe { seoul_metal_destroy(engine) };
    }

    fn state(engine: *mut SeoulMetal) -> Value {
        serde_json::from_str(&read(|b, c| unsafe {
            seoul_metal_state_json(engine, b, c)
        }))
        .unwrap()
    }

    fn command(engine: *mut SeoulMetal, json: &str) -> bool {
        let cmd = CString::new(json).unwrap();
        unsafe { seoul_metal_command(engine, cmd.as_ptr()) }
    }

    /// The UI tests read these fields as live engine state.
    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_abi_state_tracks_camera_map_and_traction() {
        let args = CString::new(r#"["--route","K2","--mute"]"#).unwrap();
        let engine = unsafe {
            seoul_metal_create(
                std::ptr::null_mut(),
                320,
                180,
                1.,
                std::ptr::null(),
                args.as_ptr(),
            )
        };
        assert!(!engine.is_null());
        let s = state(engine);
        assert_eq!(s["yaw"], 0.0);
        assert!(s["buzzer_active"].as_bool().unwrap() || s["doors_open"].as_bool().unwrap());
        assert_eq!(s["traction_ready"], false);
        assert_eq!(s["reverser_ready"], true);
        assert!(s["map_zoom"].is_null());

        seoul_metal_look(engine, 40., -10.);
        let s = state(engine);
        assert!(s["yaw"].as_f64().unwrap() > 0.);
        assert!(
            s["pitch"].as_f64().unwrap() > 0.,
            "drag up looks up, as on macOS"
        );
        let fov = s["fov"].as_f64().unwrap();
        seoul_metal_zoom(engine, 2.);
        assert!(state(engine)["fov"].as_f64().unwrap() < fov);
        let eye = state(engine)["eye"].clone();
        assert!(command(engine, r#"{"cmd":"view","view":"chase"}"#));
        assert_ne!(state(engine)["eye"], eye);

        assert!(command(engine, r#"{"cmd":"map","open":true}"#));
        // The map opens framed on the train, so only compare to itself.
        let zoom = state(engine)["map_zoom"].as_f64().unwrap();
        seoul_metal_zoom(engine, 1.);
        assert!(state(engine)["map_zoom"].as_f64().unwrap() > zoom);
        assert!(command(engine, r#"{"cmd":"map","open":false}"#));

        // Traction and ATO are refused before clearance (doors, buzzer).
        let s = state(engine);
        if !s["traction_ready"].as_bool().unwrap() {
            assert!(!command(engine, r#"{"cmd":"notch","value":3}"#));
            assert_eq!(state(engine)["notch_index"], s["notch_index"]);
            assert!(!command(engine, r#"{"cmd":"dispatch"}"#));
            assert_eq!(state(engine)["ato"], false);
        }
        assert!(command(engine, r#"{"cmd":"notch","value":-4}"#));
        assert_eq!(state(engine)["notch_index"], -4);

        // test_speed: debug builds only, never with the doors open.
        let doors = state(engine)["doors_open"].as_bool().unwrap();
        let applied = command(engine, r#"{"cmd":"test_speed","kmh":36}"#);
        assert_eq!(applied, cfg!(debug_assertions) && !doors);
        if applied {
            assert!((state(engine)["speed_kmh"].as_f64().unwrap() - 36.).abs() < 1e-6);
        }
        unsafe { seoul_metal_destroy(engine) };
    }

    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_abi_selector_starts_a_trip_by_command() {
        let engine = unsafe {
            seoul_metal_create(
                std::ptr::null_mut(),
                320,
                180,
                1.,
                std::ptr::null(),
                std::ptr::null(),
            )
        };
        assert!(!engine.is_null());
        let state: Value = serde_json::from_str(&read(|b, c| unsafe {
            seoul_metal_state_json(engine, b, c)
        }))
        .unwrap();
        assert_eq!(state["screen"], "selector");
        assert_eq!(
            unsafe { seoul_metal_session_snapshot(engine, std::ptr::null_mut(), 0) },
            0
        );
        let cmd = CString::new(r#"{"cmd":"start","route":0,"time":"08:30"}"#).unwrap();
        assert!(unsafe { seoul_metal_command(engine, cmd.as_ptr()) });
        let state: Value = serde_json::from_str(&read(|b, c| unsafe {
            seoul_metal_state_json(engine, b, c)
        }))
        .unwrap();
        assert_eq!(state["screen"], "driving");
        assert_eq!(state["route"], 0);
        unsafe { seoul_metal_destroy(engine) };
    }
}
