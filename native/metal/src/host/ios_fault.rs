//! What the player can send us when a scene does not open. On a phone
//! nobody sees stderr, and a panic reaches the game only as "stopped".
use super::lock;
use std::{
    panic::{PanicHookInfo, set_hook, take_hook},
    sync::{Mutex, Once},
};

static PANICS: Mutex<Vec<String>> = Mutex::new(vec![]);
/// Why the GPU was lost. Nothing works after that until there is a new
/// engine, so every alert until then tells it too.
static LOST: Mutex<Option<String>> = Mutex::new(None);
/// The first ones often tell the cause of the others. But work in the background
/// survives its panics, and those of earlier trips are here too: the last
/// ones must stay as well, for they ended the scene.
const FIRST: usize = 2;
const LAST: usize = 4;
/// Validation errors can quote a whole shader.
const LENGTH: usize = 1200;

/// From now on remember what panics say, on any thread.
pub fn watch() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let before = take_hook();
        set_hook(Box::new(move |info| {
            note(info);
            before(info);
        }));
    });
}

/// Memory of the app now and at most, and what the system still leaves it,
/// in MB. Read where a panic happens: the scene is gone by the time the
/// player sees the alert.
fn memory() -> String {
    unsafe extern "C" {
        static mach_task_self_: u32;
        fn task_info(task: u32, flavor: u32, out: *mut u32, count: *mut u32) -> i32;
        #[cfg(target_os = "ios")]
        fn os_proc_available_memory() -> usize;
    }
    const VM_INFO: u32 = 22;
    /// Words of `task_vm_info` up to `ledger_phys_footprint_peak`, and where
    /// that and `phys_footprint` begin.
    const ROOM: usize = 93;
    const NOW: usize = 144 / 4;
    const MOST: usize = 168 / 4;
    let mut words = [0u32; ROOM];
    let mut count = ROOM as u32;
    if unsafe { task_info(mach_task_self_, VM_INFO, words.as_mut_ptr(), &mut count) } != 0 {
        return "메모리 ?".into();
    }
    let at = |i: usize| (u64::from(words[i]) | u64::from(words[i + 1]) << 32) >> 20;
    let text = format!("메모리 {} MB · 최대 {} MB", at(NOW), at(MOST));
    #[cfg(target_os = "ios")]
    let text = format!("{text} · 남음 {} MB", unsafe { os_proc_available_memory() } >> 20);
    text
}

fn note(info: &PanicHookInfo) {
    let what = info.payload();
    let what = what.downcast_ref::<String>().map(String::as_str).or(what.downcast_ref::<&str>().copied()).unwrap_or("?");
    let place = info.location().map(|l| format!("{}:{}", l.file().rsplit("/src/").next().unwrap_or("?"), l.line())).unwrap_or_default();
    let thread = std::thread::current();
    let text: String = what.chars().take(LENGTH).collect();
    let text = format!("[{}] {place} · {}\n{text}", thread.name().unwrap_or("?"), memory());
    let mut list = lock(&PANICS);
    if list.len() == FIRST + LAST {
        list.remove(FIRST);
    }
    list.push(text);
}

/// wgpu tells only this callback why a device is gone. What fails after it
/// says no more than that the device is lost.
pub fn watch_device(device: &wgpu::Device) {
    *lock(&LOST) = None;
    device.set_device_lost_callback(|reason, text| {
        if reason != wgpu::DeviceLostReason::Destroyed {
            lost(&text);
        }
    });
}

fn lost(why: &str) {
    lock(&LOST).get_or_insert_with(|| format!("GPU 장치를 잃음 · {}\n{why}", memory()));
}

/// The error with all panics since the last call, then what else is known:
/// a picture of the alert shows only the beginning.
pub fn explain(error: &str, about: &str) -> String {
    let mut parts = vec![error.to_string()];
    parts.extend(lock(&LOST).clone());
    parts.append(&mut lock(&PANICS));
    parts.push(format!("지금 {}\n{about}", memory()));
    parts.join("\n\n")
}

#[cfg(test)]
mod tests {
    /// `explain` empties the list that all tests share.
    static ALONE: super::Mutex<()> = super::Mutex::new(());

    #[test]
    fn memory_is_that_of_the_process() {
        let read = || {
            let text = super::memory();
            let mut list = text.split(" · ").map(|p| p.split(' ').nth(1).and_then(|v| v.parse::<u64>().ok()));
            (list.next().flatten().unwrap(), list.next().flatten().unwrap())
        };
        let (before, _) = read();
        let block = std::hint::black_box(vec![1u8; 300 << 20]);
        let (after, most) = read();
        drop(block);
        // Other tests run at the same time.
        assert!(after >= before + 100 && after < 100_000 && most >= after, "{before} {after} {most}");
    }

    #[test]
    fn a_panic_on_another_thread_is_explained() {
        let _alone = super::lock(&ALONE);
        super::watch();
        let work = || panic!("only here {}", 7);
        let thread = std::thread::Builder::new().name("scene-test".into());
        assert!(thread.spawn(work).unwrap().join().is_err());
        let text = super::explain("stopped", "K1");
        assert!(text.starts_with("stopped") && text.ends_with("K1"), "{text}");
        assert!(text.contains("[scene-test]") && text.contains("ios_fault.rs:") && text.contains("only here 7"), "{text}");
    }

    #[test]
    fn panics_of_the_background_do_not_hide_the_last() {
        let _alone = super::lock(&ALONE);
        super::watch();
        super::explain("", "");
        for k in 0..20 {
            let _ = std::panic::catch_unwind(|| panic!("background {k}."));
        }
        let scene = std::thread::Builder::new().name("scene-test".into());
        assert!(scene.spawn(|| panic!("the scene")).unwrap().join().is_err());
        let text = super::explain("stopped", "K1");
        for told in ["background 0.", "background 1.", "background 19.", "[scene-test]", "the scene"] {
            assert!(text.contains(told), "{told}: {text}");
        }
        assert!(!text.contains("background 10."), "{text}");
    }

    #[test]
    fn a_lost_device_is_told_every_time() {
        let _alone = super::lock(&ALONE);
        super::lost("first");
        super::lost("second");
        for _ in 0..2 {
            let text = super::explain("stopped", "K1");
            assert!(text.contains("GPU 장치를 잃음") && text.contains("first") && !text.contains("second"), "{text}");
        }
    }
}
