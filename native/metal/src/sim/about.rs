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

/// Only physical iOS devices. A simulator can report the model it emulates.
pub fn default_near_detail_off() -> bool {
    physical_ios(std::env::consts::OS, cfg!(target_env = ""), cfg!(target_abi = "")) && through_a17(&system_value(c"hw.machine"))
}

// Simulator and Catalyst select "sim" or "macabi" via target_env,
// or via target_abi on older Rust toolchains.
fn physical_ios(os: &str, default_env: bool, default_abi: bool) -> bool {
    os == "ios" && default_env && default_abi
}

/// Released A-series devices through A17 Pro that support iOS/iPadOS 17.
/// https://appledb.dev/device-selection/iPhone and https://appledb.dev/device-selection/iPads.html
/// The same iPad family number can include both A and M chips.
fn through_a17(model: &str) -> bool {
    matches!(model,
        "iPhone11,2" | "iPhone11,4" | "iPhone11,6" | "iPhone11,8"
        | "iPhone12,1" | "iPhone12,3" | "iPhone12,5" | "iPhone12,8"
        | "iPhone13,1" | "iPhone13,2" | "iPhone13,3" | "iPhone13,4"
        | "iPhone14,2" | "iPhone14,3" | "iPhone14,4" | "iPhone14,5" | "iPhone14,6" | "iPhone14,7" | "iPhone14,8"
        | "iPhone15,2" | "iPhone15,3" | "iPhone15,4" | "iPhone15,5"
        | "iPhone16,1" | "iPhone16,2"
        | "iPad7,1" | "iPad7,2" | "iPad7,3" | "iPad7,4" | "iPad7,5" | "iPad7,6" | "iPad7,11" | "iPad7,12"
        | "iPad8,1" | "iPad8,2" | "iPad8,3" | "iPad8,4" | "iPad8,5" | "iPad8,6"
        | "iPad8,7" | "iPad8,8" | "iPad8,9" | "iPad8,10" | "iPad8,11" | "iPad8,12"
        | "iPad11,1" | "iPad11,2" | "iPad11,3" | "iPad11,4" | "iPad11,6" | "iPad11,7"
        | "iPad12,1" | "iPad12,2" | "iPad13,1" | "iPad13,2" | "iPad13,18" | "iPad13,19"
        | "iPad14,1" | "iPad14,2" | "iPad15,7" | "iPad15,8" | "iPad16,1" | "iPad16,2"
    )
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
    fn simulator_catalyst_and_mac_keep_the_quality_default() {
        for (os, env, abi, allowed) in [
            ("ios", "", "", true),
            ("ios", "sim", "", false),
            ("ios", "", "sim", false),
            ("ios", "macabi", "", false),
            ("ios", "", "macabi", false),
            ("ios", "macabi", "macabi", false),
            ("ios", "other", "", false),
            ("macos", "", "", false),
        ] {
            assert_eq!(super::physical_ios(os, env.is_empty(), abi.is_empty()), allowed);
        }
        #[cfg(any(target_os = "macos", target_env = "sim", target_abi = "sim", target_env = "macabi", target_abi = "macabi"))]
        assert!(!super::default_near_detail_off());
    }

    #[test]
    fn only_known_a_series_models_through_a17_default_to_less_detail() {
        for model in ["iPhone11,8", "iPhone12,8", "iPhone14,6", "iPhone15,5", "iPhone16,1", "iPhone16,2",
            "iPad7,1", "iPad8,12", "iPad13,18", "iPad14,2", "iPad15,7", "iPad15,8", "iPad16,1", "iPad16,2"] {
            assert!(super::through_a17(model), "{model}");
        }
        for model in ["iPhone17,1", "iPhone17,3", "iPhone18,1", "iPad13,4", "iPad14,3", "iPad15,6", "iPad16,3",
            "Mac14,9", "arm64", "iPhone16,3", "iPhone16,20", "iPhone16,2 ", "iPad11,5", ""] {
            assert!(!super::through_a17(model), "{model}");
        }
    }

    #[test]
    fn the_device_is_known() {
        assert!(super::device().starts_with("Mac"), "{}", super::device());
        assert!(super::system().starts_with("macOS 1") || super::system().starts_with("macOS 2"), "{}", super::system());
    }
}
