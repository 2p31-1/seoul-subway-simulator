//! Tell the scheduler that the thread of the window has a picture due every
//! refresh.
//!
//! A frame takes only a few ms, so on an idle machine the system lets the
//! fast cores sleep and runs about a third of the frames on the efficiency
//! cores, where the same instructions take three times as many cycles. A
//! higher quality of service does not change that, a deadline does.
//! Measurements: docs/metal-parity/perf-native.md.
use std::ffi::c_void;

/// `THREAD_TIME_CONSTRAINT_POLICY` and its parameters: period, computation
/// and constraint in ticks of the Mach clock, and whether others may
/// interrupt.
const TIME_CONSTRAINT: u32 = 2;
type Constraint = [u32; 4];

unsafe extern "C" {
    fn pthread_self() -> *mut c_void;
    fn pthread_mach_thread_np(thread: *mut c_void) -> u32;
    fn thread_policy_set(thread: u32, flavor: u32, info: *const u32, count: u32) -> i32;
    fn mach_timebase_info(out: *mut [u32; 2]) -> i32;
}

/// Of each refresh the thread needs up to 30% and has to be done after 60%.
/// `None` if the display does not say how often it refreshes.
fn constraint(hz: Option<f64>) -> Constraint {
    let period = 1e9 / hz.filter(|hz| (24. ..=240.).contains(hz)).unwrap_or(60.);
    let mut base = [1; 2];
    // SAFETY: fills in two u32.
    unsafe { mach_timebase_info(&mut base) };
    let ticks = |ns: f64| (ns * f64::from(base[1]) / f64::from(base[0])) as u32;
    [ticks(period), ticks(period * 0.3), ticks(period * 0.6), 1]
}

/// The calling thread draws for a display with this refresh rate. Threads
/// started later do not take this over. Without it frames are only slower,
/// so a refusal is not an error.
pub fn keep(hz: Option<f64>) -> bool {
    let info = constraint(hz);
    // SAFETY: changes nothing but the scheduling of the calling thread, and
    // `info` has the four fields the count announces.
    unsafe { thread_policy_set(pthread_mach_thread_np(pthread_self()), TIME_CONSTRAINT, info.as_ptr(), 4) == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The constraint of the calling thread, or `None` if it has none.
    fn held() -> Option<Constraint> {
        unsafe extern "C" {
            fn thread_policy_get(thread: u32, flavor: u32, info: *mut u32, count: *mut u32, default: *mut i32) -> i32;
        }
        let (mut info, mut count, mut default) = ([0; 4], 4, 0);
        // SAFETY: room for the four fields that `count` announces.
        let done = unsafe { thread_policy_get(pthread_mach_thread_np(pthread_self()), TIME_CONSTRAINT, info.as_mut_ptr(), &mut count, &mut default) };
        assert_eq!(done, 0);
        (default == 0).then_some(info)
    }

    #[test]
    fn only_the_drawing_thread_gets_a_deadline() {
        std::thread::spawn(|| {
            assert_eq!(held(), None);
            assert!(keep(Some(60.)));
            assert_eq!(held(), Some(constraint(Some(60.))));
            // The workers that build the scene must not outrank the system.
            assert_eq!(std::thread::spawn(held).join().unwrap(), None);
        })
        .join()
        .unwrap();
    }
    #[test]
    fn the_deadline_follows_the_display() {
        let [period, work, limit, _] = constraint(Some(120.));
        assert!(work < limit && limit < period);
        assert!((f64::from(constraint(Some(60.))[0]) / f64::from(period) - 2.).abs() < 1e-3);
        assert_eq!(constraint(None), constraint(Some(60.)));
        assert_eq!(constraint(Some(0.)), constraint(Some(60.)));
    }
}
