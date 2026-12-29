//! What the last seconds of a trip have cost, apart from the time spent
//! waiting, for measurements on a device. Only there if asked for.
use crate::sim::pace::Heat;
use serde_json::{Value, json};

/// Milliseconds looked at. A line every five seconds then has its own numbers.
const WINDOW: f64 = 5000.;

/// The median, the 95th percentile and the longest.
pub fn spread(list: &[f64]) -> [f64; 3] {
    let mut list = list.to_vec();
    list.sort_by(f64::total_cmp);
    [0.5, 0.95, 1.].map(|q| {
        let at = ((list.len().max(1) - 1) as f64 * q) as usize;
        (list.get(at).copied().unwrap_or(0.) * 10.).round() / 10.
    })
}

#[derive(Default)]
pub struct Meter {
    /// When the GPU began and ended to draw each scene, and to put one on the
    /// screen with the interface, in milliseconds of its own clock.
    scenes: Vec<[f64; 2]>,
    shown: Vec<[f64; 2]>,
    /// When the screen was asked for its next picture, and how long that took.
    waits: Vec<[f64; 2]>,
    /// Of the scene, before it is enlarged. Quality "auto" changes it.
    pub size: [u32; 2],
    /// Milliseconds between two refreshes of the screen.
    pub refresh: f64,
    /// The GPU's milliseconds for the last picture between two others.
    pub between: f64,
}

impl Meter {
    pub fn add(&mut self, scenes: Vec<[f64; 2]>, shown: Vec<[f64; 2]>, waits: impl IntoIterator<Item = [f64; 2]>) {
        self.scenes.extend(scenes);
        self.shown.extend(shown);
        self.waits.extend(waits);
        let last = self.scenes.iter().chain(&self.shown).fold(0., |last: f64, s| last.max(s[0]));
        self.scenes.retain(|s| last - s[0] <= WINDOW);
        self.shown.retain(|s| last - s[0] <= WINDOW);
        let last = self.waits.iter().fold(0., |last: f64, w| last.max(w[0]));
        self.waits.retain(|w| last - w[0] <= WINDOW);
    }

    /// Of every scene and what was shown until the next one: how long the GPU
    /// was at work on it, and how long it took from the first pass to the
    /// last. Neither has the time in which the one before was still under way.
    fn costs(&self) -> [Vec<f64>; 2] {
        let mut all: Vec<([f64; 2], bool)> = self.scenes.iter().map(|s| (*s, true)).chain(self.shown.iter().map(|s| (*s, false))).collect();
        all.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        let [mut busy, mut whole] = [vec![], vec![]];
        let (mut end, mut from) = (f64::NEG_INFINITY, 0.);
        for ([start, stop], scene) in all {
            let start = start.max(end);
            if scene {
                busy.push(0.);
                whole.push(0.);
                from = start;
            }
            end = end.max(stop);
            if let (Some(busy), Some(whole)) = (busy.last_mut(), whole.last_mut()) {
                *busy += end - start.min(end);
                *whole = end - from.min(end);
            }
        }
        // What the last one shows may still be on its way.
        busy.pop();
        whole.pop();
        [busy, whole]
    }

    pub fn describe(&self) -> Value {
        let [busy, whole] = self.costs();
        let waits: Vec<f64> = self.waits.iter().map(|w| w[1]).collect();
        json!({
            "gpu_busy_ms": spread(&busy),
            "gpu_whole_ms": spread(&whole),
            "between_ms": (self.between * 10.).round() / 10.,
            "drawable_ms": spread(&waits),
            "scenes": self.scenes.len(),
            "shown": self.waits.len(),
            "size": self.size,
            "refresh_ms": (self.refresh * 10.).round() / 10.,
            // NSProcessInfoThermalState: 0 nominal, 1 fair, 2 serious, 3 critical.
            "heat": Heat::read() as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_costs_what_the_gpu_does_for_it() {
        let mut meter = Meter::default();
        // The second scene begins while the first one is put on the screen, and
        // waits 6 ms for the screen itself.
        meter.add(vec![[100., 110.], [112., 130.], [150., 160.]], vec![[111., 114.], [136., 138.]], [[5., 0.5], [30., 6.]]);
        assert_eq!(meter.costs(), [vec![13., 18.], vec![14., 24.]]);
        let told = meter.describe();
        assert_eq!((&told["scenes"], &told["shown"]), (&json!(3), &json!(2)));
        assert_eq!(told["drawable_ms"], json!([0.5, 0.5, 6.]));
        assert!(told["heat"].as_u64().unwrap() < 4);
    }
    #[test]
    fn both_pictures_of_a_made_pair_count_for_their_scene() {
        let mut meter = Meter::default();
        meter.add(vec![[0., 10.], [40., 50.]], vec![[25., 27.], [27., 29.]], []);
        assert_eq!(meter.costs(), [vec![14.], vec![29.]]);
    }
    #[test]
    fn only_the_last_seconds_count() {
        let mut meter = Meter::default();
        for k in 0..100 {
            let at = f64::from(k) * 100.;
            // They may come in another order than they were drawn.
            meter.add(vec![[at + 50., at + 60.], [at, at + 10.]], vec![[at + 60., at + 61.]], [[at, 1.]]);
        }
        assert_eq!((meter.scenes.len(), meter.waits.len()), (100, 51));
        assert!(Meter::default().costs().iter().all(Vec::is_empty));
        assert_eq!(spread(&[]), [0.; 3]);
    }
}
