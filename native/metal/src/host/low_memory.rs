//! iOS ends an app that takes too much memory without a word: no panic, no
//! alert, and often no report. So the app writes down where it was and how
//! much it had when little was left. The next run adds that line to the
//! report of a problem. It stays on the device otherwise.
use std::path::{Path, PathBuf};

/// Bytes until the system ends the app at which it lets go of what it can.
/// A piece of the scene arrives with some 100 MB at once.
const LITTLE: u64 = 400 << 20;
/// Milliseconds between two looks, and between two lines.
const LOOK: f64 = 1000.;
const AGAIN: f64 = 10_000.;

pub(crate) struct LowMemory {
    /// None keeps nothing.
    path: Option<PathBuf>,
    /// The line of an earlier run, or nothing.
    pub before: String,
    looked: f64,
    told: f64,
}
impl LowMemory {
    /// `settings` is the file of the settings.
    pub fn beside(settings: &Path) -> Self {
        let path = Some(settings).filter(|p| !p.as_os_str().is_empty()).map(|p| p.with_file_name("low-memory.txt"));
        let text = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        let before = text.lines().next().unwrap_or_default().chars().take(120).collect();
        Self { path, before, looked: f64::NEG_INFINITY, told: f64::NEG_INFINITY }
    }
    /// Whether to let go of memory now. `left` is what the system still gives,
    /// `warned` that it has asked for some back.
    pub fn due(&mut self, now: f64, warned: bool, left: impl FnOnce() -> Option<u64>) -> bool {
        if !warned && now - self.looked < LOOK {
            return false;
        }
        self.looked = now;
        let little = warned || left().is_some_and(|b| b < LITTLE);
        let due = little && (warned || now - self.told >= AGAIN);
        if due {
            self.told = now;
        }
        due
    }
    /// Keep a line for the next run in place of the last one.
    pub fn tell(&self, line: &str) {
        let Some(path) = &self.path else { return };
        let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
        if let Err(e) = folder.and_then(|()| std::fs::write(path, line)) {
            eprintln!("메모리 기록: {e}");
        }
    }
}

/// `wall` in ms since 1970, as month, day, hour and minute in Seoul.
pub(crate) fn line(wall: f64, app: &str, place: &str, used: u64, left: Option<u64>) -> String {
    let minutes = (wall / 60_000.) as i64 + 9 * 60;
    let (month, day) = month_day(minutes.div_euclid(1440));
    let of_day = minutes.rem_euclid(1440);
    let left = left.map_or(String::new(), |b| format!(" · 남음 {} MB", b >> 20));
    let parts = [&format!("{month:02}-{day:02} {:02}:{:02}", of_day / 60, of_day % 60), app, place, &format!("{} MB{left}", used >> 20)];
    parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" · ")
}
/// Of a day counted from 1970-01-01.
fn month_day(days: i64) -> (i64, i64) {
    // Years begin in March here, so that a leap day is the last of its year.
    let of_era = (days + 719_468).rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    (if month < 10 { month + 3 } else { month - 9 }, of_year - (153 * month + 2) / 5 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_run_knows_where_memory_ran_out() {
        let folder = std::env::temp_dir().join(format!("low-memory-{}", std::process::id()));
        let settings = folder.join("settings.json");
        let mut low = LowMemory::beside(&settings);
        assert_eq!(low.before, "");
        let gb = |n: f64| Some((n * f64::from(1 << 30)) as u64);
        // Nothing to do while there is room, and one line in ten seconds.
        assert!(!low.due(0., false, || gb(2.)));
        assert!(!low.due(500., false, || panic!("asked too soon")));
        assert!(!low.due(1000., false, || None));
        assert!(low.due(2000., false, || gb(0.3)));
        assert!(!low.due(4000., false, || gb(0.2)));
        assert!(low.due(4100., true, || gb(0.2)));
        assert!(low.due(14_200., false, || gb(0.1)));
        let text = line(1_798_369_500_000., "0.1.0 (51)", "1호선 용산", 3300 << 20, Some(120 << 20));
        assert_eq!(text, "12-27 20:05 · 0.1.0 (51) · 1호선 용산 · 3300 MB · 남음 120 MB");
        low.tell(&text);
        assert_eq!(LowMemory::beside(&settings).before, text);
        std::fs::remove_dir_all(folder).unwrap();

        let nowhere = LowMemory::beside(Path::new(""));
        nowhere.tell("1");
        assert_eq!(LowMemory::beside(Path::new("")).before, "");
    }
    #[test]
    fn days_have_their_dates() {
        for (days, date) in [(0, (1, 1)), (58, (2, 28)), (59, (3, 1)), (789, (2, 29)), (20_088, (12, 31)), (20_089, (1, 1))] {
            assert_eq!(month_day(days), date, "{days}");
        }
    }
}
