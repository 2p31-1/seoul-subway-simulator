//! Pictures of a trip which came late, for measurements on a device.
use std::time::Instant;

/// Two frames of a 60 Hz screen.
const LATE: f64 = 33.4;
const KEPT: usize = 300;

#[derive(Default)]
pub struct Gaps {
    start: Option<Instant>,
    last: Option<Instant>,
    /// Seconds since the first picture and milliseconds without a new one.
    pub list: Vec<[f64; 2]>,
}

impl Gaps {
    /// A picture went to the screen.
    pub fn picture(&mut self) {
        let now = Instant::now();
        let start = *self.start.get_or_insert(now);
        if let Some(last) = self.last.replace(now) {
            let ms = (now - last).as_secs_f64() * 1e3;
            if ms > LATE {
                // The longest ones matter.
                if self.list.len() >= KEPT {
                    let least = (0..KEPT).min_by(|a, b| self.list[*a][1].total_cmp(&self.list[*b][1]));
                    self.list.remove(least.unwrap());
                }
                self.list.push([(now - start).as_secs_f64(), ms].map(|v| (v * 10.).round() / 10.));
            }
        }
    }
    /// Nothing moves from here on, so the next picture is not late.
    pub fn rest(&mut self) {
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn only_late_pictures_of_a_moving_scene_count() {
        let mut gaps = Gaps::default();
        let wait = || std::thread::sleep(Duration::from_millis(50));
        gaps.picture();
        wait();
        gaps.picture();
        assert!(gaps.list.len() == 1 && gaps.list[0][1] >= 50.);
        gaps.rest();
        wait();
        gaps.picture();
        assert_eq!(gaps.list.len(), 1);
        gaps.list = vec![[0., 1e4]; KEPT];
        gaps.list[7] = [0., 40.];
        wait();
        gaps.picture();
        assert!(gaps.list.len() == KEPT && gaps.list.iter().all(|g| g[1] >= 50.));
    }
}
