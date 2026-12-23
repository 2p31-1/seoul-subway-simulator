//! What the report of a problem says of the app and the device: versions and
//! the kind of device. Nothing which tells whose it is.
use crate::audio::apple::{Id, NsString, class, msg, pool, string};
use std::ffi::{CStr, c_void};

/// "1.0 (30)", or nothing outside of a bundle.
pub fn app() -> String {
    let read = |key: &str| {
        let key = NsString::new(key)?;
        // SAFETY: the main bundle lives as long as the process. Both values
        // are strings where they exist.
        let value = unsafe {
            let bundle = msg!(class("NSBundle\0"), "mainBundle"; Id);
            msg!(bundle, "objectForInfoDictionaryKey:", key.0 => Id; Id)
        };
        Some(string(value)).filter(|s| !s.is_empty())
    };
    pool(|| match (read("CFBundleShortVersionString"), read("CFBundleVersion")) {
        (Some(version), Some(build)) => format!("{version} ({build})"),
        (version, _) => version.unwrap_or_default(),
    })
}
/// "iPhone17,1", "Mac14,9"
pub fn device() -> String {
    if cfg!(target_os = "macos") { system_value(c"hw.model") } else { std::env::var("SIMULATOR_MODEL_IDENTIFIER").unwrap_or_else(|_| system_value(c"hw.machine")) }
}
/// "iOS 27.0"
pub fn system() -> String {
    let name = if cfg!(target_os = "macos") {
        "macOS"
    } else if device().starts_with("iPad") {
        "iPadOS"
    } else {
        "iOS"
    };
    format!("{name} {}", system_value(c"kern.osproductversion")).trim_end().into()
}
fn system_value(name: &CStr) -> String {
    unsafe extern "C" {
        fn sysctlbyname(name: *const std::ffi::c_char, old: *mut c_void, length: *mut usize, new: *mut c_void, size: usize) -> i32;
    }
    let mut buffer = [0u8; 64];
    let mut length = buffer.len();
    // SAFETY: the system writes at most `length` bytes.
    let failed = unsafe { sysctlbyname(name.as_ptr(), buffer.as_mut_ptr().cast(), &mut length, std::ptr::null_mut(), 0) };
    let text = CStr::from_bytes_until_nul(&buffer).ok().filter(|_| failed == 0);
    text.map(|t| t.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_device_is_known() {
        assert!(super::device().starts_with("Mac"), "{}", super::device());
        assert!(super::system().starts_with("macOS 1") || super::system().starts_with("macOS 2"), "{}", super::system());
    }
}
