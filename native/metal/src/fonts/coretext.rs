//! iOS system faces through CoreText. The app sandbox gives no stable path
//! to system font files, so each face is rebuilt as a standalone OpenType
//! file from the tables CoreText exposes, then parsed by ab_glyph.
use std::ffi::{c_char, c_void};

type Ref = *const c_void;
const UTF8: u32 = 0x0800_0100; // kCFStringEncodingUTF8

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringCreateWithBytes(
        alloc: Ref,
        bytes: *const u8,
        len: isize,
        encoding: u32,
        external: u8,
    ) -> Ref;
    fn CFArrayGetCount(array: Ref) -> isize;
    fn CFArrayGetValueAtIndex(array: Ref, i: isize) -> Ref;
    fn CFDataGetLength(data: Ref) -> isize;
    fn CFDataGetBytePtr(data: Ref) -> *const u8;
    fn CFStringGetCString(s: Ref, buf: *mut c_char, size: isize, encoding: u32) -> u8;
    fn CFRelease(cf: Ref);
}

#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    fn CTFontCreateWithName(name: Ref, size: f64, matrix: *const c_void) -> Ref;
    fn CTFontCopyPostScriptName(font: Ref) -> Ref;
    fn CTFontCopyAvailableTables(font: Ref, options: u32) -> Ref;
    fn CTFontCopyTable(font: Ref, tag: u32, options: u32) -> Ref;
}

struct Owned(Ref);
impl Owned {
    fn new(r: Ref) -> Option<Self> {
        (!r.is_null()).then_some(Self(r))
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: a +1 reference from a Create/Copy function.
        unsafe { CFRelease(self.0) }
    }
}

fn postscript(font: Ref) -> Option<String> {
    let name = Owned::new(unsafe { CTFontCopyPostScriptName(font) })?;
    let mut buf = [0 as c_char; 128];
    // SAFETY: buf is writable for its full length.
    (unsafe { CFStringGetCString(name.0, buf.as_mut_ptr(), buf.len() as isize, UTF8) } != 0).then(
        || {
            unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()) }
                .to_string_lossy()
                .into_owned()
        },
    )
}

/// The face with exactly this PostScript name, as OpenType bytes. CoreText
/// substitutes a fallback for an unknown name, which is rejected here.
pub(super) fn face(name: &str) -> Option<Vec<u8>> {
    // SAFETY: every Create/Copy result is owned and released by Owned, and
    // borrowed bytes are copied before their CFData is released.
    unsafe {
        let cf = Owned::new(CFStringCreateWithBytes(
            std::ptr::null(),
            name.as_ptr(),
            name.len() as isize,
            UTF8,
            0,
        ))?;
        let font = Owned::new(CTFontCreateWithName(cf.0, 12., std::ptr::null()))?;
        if postscript(font.0)? != name {
            return None;
        }
        let tags = Owned::new(CTFontCopyAvailableTables(font.0, 0))?;
        let mut tables = Vec::new();
        for i in 0..CFArrayGetCount(tags.0) {
            // CTFontTableTag values are stored directly as pointer bits.
            let tag = CFArrayGetValueAtIndex(tags.0, i) as usize as u32;
            let Some(data) = Owned::new(CTFontCopyTable(font.0, tag, 0)) else {
                continue;
            };
            let len = CFDataGetLength(data.0) as usize;
            let ptr = CFDataGetBytePtr(data.0);
            if len == 0 || ptr.is_null() {
                continue;
            }
            tables.push((tag, std::slice::from_raw_parts(ptr, len).to_vec()));
        }
        Some(sfnt(tables))
    }
}

/// Assemble an OpenType file: table directory sorted by tag, 4-byte aligned
/// tables with checksums. head.checkSumAdjustment is left as CoreText gave
/// it; parsers do not verify it.
fn sfnt(mut tables: Vec<(u32, Vec<u8>)>) -> Vec<u8> {
    tables.sort_by_key(|(tag, _)| *tag);
    let n = tables.len() as u16;
    let glyf = tables
        .iter()
        .any(|(t, _)| t == &u32::from_be_bytes(*b"glyf"));
    let mut search = 1u16;
    let mut selector = 0u16;
    while search * 2 <= n {
        search *= 2;
        selector += 1;
    }
    let mut out = Vec::new();
    out.extend_from_slice(if glyf { &[0, 1, 0, 0] } else { b"OTTO" });
    for v in [n, search * 16, selector, n * 16 - search * 16] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    let mut offset = 12 + 16 * tables.len();
    for (tag, data) in &tables {
        let sum = data
            .chunks(4)
            .map(|c| {
                let mut w = [0u8; 4];
                w[..c.len()].copy_from_slice(c);
                u32::from_be_bytes(w)
            })
            .fold(0u32, u32::wrapping_add);
        for v in [*tag, sum, offset as u32, data.len() as u32] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        offset += data.len().next_multiple_of(4);
    }
    for (_, data) in &tables {
        out.extend_from_slice(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    out
}
