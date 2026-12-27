//! Memory for large blocks straight from the system. malloc keeps large blocks
//! which were freed, 500 MB after some trips, and has no call that gives them
//! back (macOS 27). They count as memory of the app, and a phone ends apps by
//! that count.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    ffi::c_void,
    ptr::{copy_nonoverlapping, null_mut},
    sync::atomic::{AtomicUsize, Ordering},
};

/// Smaller blocks are reused soon enough.
const LARGE: usize = 512 << 10;
/// The alignment of every page on the machines this runs on.
const PAGE: usize = 16 << 10;

unsafe extern "C" {
    fn mmap(at: *mut c_void, size: usize, protection: i32, flags: i32, file: i32, offset: i64) -> *mut c_void;
    fn munmap(at: *mut c_void, size: usize) -> i32;
    fn malloc_zone_pressure_relief(zone: *mut c_void, goal: usize) -> usize;
}

/// Have malloc give back the pages it keeps for blocks to come.
pub fn relieve() -> usize {
    // SAFETY: null means all zones, and 0 as much as there is.
    unsafe { malloc_zone_pressure_relief(null_mut(), 0) }
}

static USED: AtomicUsize = AtomicUsize::new(0);
/// Bytes of the large blocks, which the statistics of malloc leave out.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn used() -> usize {
    USED.load(Ordering::Relaxed)
}

pub struct Pages;

fn whole(size: usize) -> Option<usize> {
    size.checked_next_multiple_of(PAGE)
}
fn large(layout: &Layout) -> bool {
    layout.size() >= LARGE && layout.align() <= PAGE
}
fn map(size: usize) -> *mut u8 {
    const READ_WRITE: i32 = 3;
    const PRIVATE_ANONYMOUS: i32 = 0x1002;
    /// Shows these blocks under a name of their own in `footprint`.
    const TAG: i32 = 240 << 24;
    let Some(size) = whole(size) else { return null_mut() };
    // SAFETY: new pages at an address of the system's choice.
    let at = unsafe { mmap(null_mut(), size, READ_WRITE, PRIVATE_ANONYMOUS, TAG, 0) };
    if at as isize == -1 {
        return null_mut();
    }
    USED.fetch_add(size, Ordering::Relaxed);
    at.cast()
}

// SAFETY: the size and alignment of a block alone decide who made it, and they
// are the same when it is freed. Pages are zero and aligned to `PAGE`.
unsafe impl GlobalAlloc for Pages {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if large(&layout) { map(layout.size()) } else { unsafe { System.alloc(layout) } }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if large(&layout) { map(layout.size()) } else { unsafe { System.alloc_zeroed(layout) } }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        if !large(&layout) {
            return unsafe { System.dealloc(at, layout) };
        }
        let size = whole(layout.size()).unwrap_or(0);
        USED.fetch_sub(size, Ordering::Relaxed);
        unsafe { munmap(at.cast(), size) };
    }
    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: the caller keeps `size` within the bounds of a layout.
        let new = unsafe { Layout::from_size_align_unchecked(size, layout.align()) };
        match (large(&layout), large(&new)) {
            (false, false) => unsafe { System.realloc(at, layout, size) },
            (true, true) if whole(layout.size()) == whole(size) => at,
            _ => unsafe {
                let to = self.alloc(new);
                if !to.is_null() {
                    copy_nonoverlapping(at, to, layout.size().min(size));
                    self.dealloc(at, layout);
                }
                to
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_keep_their_bytes_across_the_limit() {
        let mut v: Vec<u32> = Vec::with_capacity(10);
        (0..1_000_000).for_each(|i| v.push(i));
        assert!(v.iter().enumerate().all(|(i, n)| i as u32 == *n));
        v.truncate(1000);
        v.shrink_to_fit();
        assert!(v.len() == 1000 && v.iter().enumerate().all(|(i, n)| i as u32 == *n));
        assert!(vec![0u8; 3 << 20].iter().all(|b| *b == 0));
    }
    #[test]
    fn freed_blocks_go_back() {
        // Other tests use memory at the same time, but never as much as this.
        // Zeroed pages which are not touched take none.
        const SIZE: usize = 64 << 30;
        let mut block = vec![0u8; SIZE];
        block[SIZE - 1] = 1;
        assert!(used() >= SIZE);
        let at = block.as_ptr() as usize;
        assert_eq!(at % PAGE, 0);
        drop(block);
        assert!(used() < SIZE);
    }
}
