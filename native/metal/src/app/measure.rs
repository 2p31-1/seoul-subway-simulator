//! Pace of the replays and the numbers they print.
use std::{path::PathBuf, time::Instant};

/// How a replay goes on and what it keeps, for measurements.
#[derive(Default)]
pub(super) struct Pace {
    /// `--hasty`: things wait for their shaders and not the picture, as in
    /// the window.
    pub hasty: bool,
    /// `--adapt`: the quality follows the speed, as in the window.
    pub adapt: bool,
    /// `--pace`: no faster than the clock on the wall, so that what is made
    /// in the background has the time it has in the window.
    pub real: bool,
    /// `--trace file.tsv`: a line for every frame.
    pub trace: Option<PathBuf>,
    /// `--collect warm.json`: add the shaders used to that list.
    pub collect: Option<PathBuf>,
}
impl Pace {
    pub(super) fn flag(&mut self, arg: &str) -> bool {
        match arg {
            "--hasty" => self.hasty = true,
            "--adapt" => self.adapt = true,
            "--pace" => self.real = true,
            _ => return false,
        }
        true
    }
    pub(super) fn keep(&self, rows: &[String]) -> Result<(), String> {
        let Some(path) = &self.trace else { return Ok(()) };
        let head = "seconds\twork\tapply\trecord\tgpu\ttotal\tnew\twaiting\tminstructions\tmcycles";
        std::fs::write(path, format!("{head}\n{}\n", rows.join("\n"))).map_err(|e| format!("{}: {e}", path.display()))
    }
}
/// The rest of a frame which took less than its share.
pub(super) fn rest(start: Instant, hz: f64) {
    if let Some(left) = std::time::Duration::from_secs_f64(1. / hz).checked_sub(start.elapsed()) {
        std::thread::sleep(left);
    }
}

/// Frames per second of a replay: 60, or REPLAY_RATE. With 64 the clocks of
/// two applications add up to the same digits wherever they begin.
pub(super) fn replay_rate() -> f64 {
    let given = std::env::var("REPLAY_RATE").ok();
    given.and_then(|v| v.parse().ok()).filter(|r| (10. ..=240.).contains(r)).unwrap_or(60.)
}

pub(super) fn report(name: &str, times: &mut [f64]) {
    if times.is_empty() {
        return;
    }
    let slow = times.iter().filter(|t| **t > 50.).count();
    times.sort_by(f64::total_cmp);
    let at = |q: f64| times[((times.len() - 1) as f64 * q) as usize];
    println!(
        "{name} {}프레임 ms: 중앙 {:.2}  95% {:.2}  99% {:.2}  최대 {:.2}  50 ms 초과 {slow}",
        times.len(),
        at(0.5),
        at(0.95),
        at(0.99),
        at(1.)
    );
}

/// Memory of this process in MB, as the activity monitor counts it. The
/// resident size would shrink whenever other programs need the room.
pub(super) fn footprint() -> f64 {
    let id = std::process::id().to_string();
    let out = std::process::Command::new("/usr/bin/footprint").args(["-p", &id]).output();
    let text = out.map_or(String::new(), |o| String::from_utf8_lossy(&o.stdout).into_owned());
    let line = text.lines().find_map(|l| l.trim().strip_prefix("phys_footprint: "));
    let Some((size, unit)) = line.and_then(|l| l.split_once(' ')) else { return f64::NAN };
    let unit = match unit.trim() {
        "KB" => 1. / 1024.,
        "GB" => 1024.,
        _ => 1.,
    };
    size.parse::<f64>().map_or(f64::NAN, |v| v * unit)
}

/// Bytes of the heap in use, in MB. What was freed does not count, even if
/// the system has not got it back, so a leak shows here.
pub(super) fn heap() -> f64 {
    #[repr(C)]
    #[derive(Default)]
    struct Statistics {
        blocks: u32,
        size: usize,
        most: usize,
        reserved: usize,
    }
    unsafe extern "C" {
        fn malloc_zone_statistics(zone: *mut std::ffi::c_void, out: *mut Statistics);
    }
    let mut out = Statistics::default();
    // SAFETY: the structure is malloc_statistics_t, and null means all zones.
    unsafe { malloc_zone_statistics(std::ptr::null_mut(), &mut out) };
    (out.size + crate::pages::used()) as f64 / 1048576.
}
