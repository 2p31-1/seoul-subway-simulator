//! The panels of the system in which files are chosen and kept.
use crate::audio::apple::{Id, NsString, class, msg, pool, string};
use seoul_ui::names::RIGHTS;
use std::path::PathBuf;

/// NSModalResponseOK
const OK: isize = 1;

/// Let the user choose a PNG picture or a preset of names.
pub fn choose(picture: bool) -> Option<PathBuf> {
    // SAFETY: called on the main thread. The panel offers one file, not folders.
    pool(|| unsafe {
        let panel = msg!(class("NSOpenPanel\0"), "openPanel"; Id);
        ask(panel, if picture { "png" } else { "railmarks" })
    })
}
/// Where to keep a preset of this name.
pub fn save(name: &str) -> Option<PathBuf> {
    // SAFETY: called on the main thread.
    pool(|| unsafe {
        let panel = msg!(class("NSSavePanel\0"), "savePanel"; Id);
        let name = NsString::new(name)?;
        msg!(panel, "setNameFieldStringValue:", name.0 => Id; ());
        ask(panel, "railmarks")
    })
}
/// # Safety
/// `panel` is null or a live NSSavePanel, on the main thread.
unsafe fn ask(panel: Id, kind: &str) -> Option<PathBuf> {
    let (kind, note) = (NsString::new(kind)?, NsString::new(RIGHTS)?);
    // SAFETY: as above. The array and the address live in the pool around.
    let path = unsafe {
        if panel.is_null() {
            return None;
        }
        let kinds = msg!(class("NSArray\0"), "arrayWithObject:", kind.0 => Id; Id);
        msg!(panel, "setAllowedFileTypes:", kinds => Id; ());
        msg!(panel, "setMessage:", note.0 => Id; ());
        if msg!(panel, "runModal"; isize) != OK {
            return None;
        }
        string(msg!(msg!(panel, "URL"; Id), "path"; Id))
    };
    Some(path.into()).filter(|p: &PathBuf| p.is_absolute())
}

#[cfg(test)]
mod tests {
    use crate::audio::apple::{Id, class, sel};

    /// The panels know what they are asked for. None is opened.
    #[test]
    fn the_panels_have_these_methods() {
        unsafe extern "C" {
            fn class_getInstanceMethod(class: Id, name: Id) -> *const std::ffi::c_void;
        }
        for panel in ["NSOpenPanel\0", "NSSavePanel\0"] {
            for name in ["setAllowedFileTypes:\0", "setMessage:\0", "setNameFieldStringValue:\0", "runModal\0", "URL\0"] {
                // SAFETY: a lookup in a class of AppKit, which is null if absent.
                assert!(!unsafe { class_getInstanceMethod(class(panel), sel(name)) }.is_null(), "{panel} {name}");
            }
        }
    }
}
