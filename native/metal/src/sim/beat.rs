//! Which picture each refresh of the screen gets while every other one is
//! made from its neighbours: the one between is shown as soon as it is there,
//! and the drawn one a refresh later. The trip moves on every second refresh.
//!
//! A screen of 120 Hz gets 60 drawn pictures that way, one of 60 Hz gets 30.
//!
//! A slower GPU ends both pictures of a pair at once. Shown right after each
//! other the made one would be gone after one refresh, and the drawn one would
//! stand still until the next pair. [`Beat::least`] tells how long the made one
//! has to stay then.

/// Milliseconds between two steps of the trip where nothing is put between.
const STEP: f64 = 1000. / 60.;
/// Refreshes looked at for the shortest gap: about four seconds of slow pairs.
const GAPS: u32 = 200;
/// Refreshes a pair has to last before its made picture gets two of them: with
/// three, one and two are as even as two and one.
const EVEN: f64 = 3.1;
/// Refreshes that pass before the CPU can begin the next pair, if it is not to
/// be late: two for the made picture, and one for the drawn one.
const TAKEN: f64 = 3.;
/// Refreshes of room on top of both to begin and to go on. A pair that is held
/// back by this takes exactly as long as it must, and so lets go again.
const ROOM: [f64; 2] = [0.35, 0.1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// Move the trip on and draw.
    Step,
    /// Show the picture that was drawn in the last step.
    Show,
    /// Nothing yet.
    Rest,
}

#[derive(Debug)]
pub struct Beat {
    /// The drawn picture waits for its refresh.
    held: bool,
    /// Milliseconds from one refresh to the next, as they come.
    pub refresh: f64,
    /// The shortest of the last [`GAPS`] or more. A step that waits for the
    /// window misses refreshes, so that few of them come one by one.
    short: f64,
    /// The shortest of the current gaps, and their number.
    gaps: (f64, u32),
    /// Milliseconds the CPU took for the last step, without waiting.
    pub cpu: f64,
    last: Option<f64>,
    stepped: Option<f64>,
    /// Milliseconds from one pair to the next and of the CPU, over the last ones.
    pair: Option<[f64; 2]>,
    /// The made picture stays for two refreshes.
    long: bool,
}
impl Default for Beat {
    fn default() -> Self {
        Self { held: false, refresh: STEP, short: STEP, gaps: (STEP, 0), cpu: 0., last: None, stepped: None, pair: None, long: false }
    }
}
impl Beat {
    pub fn held(&self) -> bool {
        self.held
    }
    /// The picture that waited is out of date.
    pub fn drop_held(&mut self) {
        self.held = false;
    }
    /// The screen refreshes at `time` ms.
    pub fn tick(&mut self, time: f64) -> Turn {
        // A refresh that was missed makes a gap of two, so the short ones count.
        if let Some(gap) = self.last.replace(time).map(|before| time - before).filter(|gap| (4. ..=34.).contains(gap)) {
            self.refresh = if gap < self.refresh { gap } else { self.refresh + (gap - self.refresh) * 0.05 };
            self.gaps = (gap.min(self.gaps.0), self.gaps.1 + 1);
            self.short = gap.min(self.short);
            if self.gaps.1 >= GAPS {
                (self.short, self.gaps) = (self.gaps.0, (f64::MAX, 0));
            }
        }
        if std::mem::take(&mut self.held) {
            return Turn::Show;
        }
        let early = STEP - self.refresh.min(STEP) / 2.;
        if self.stepped.is_some_and(|at| (0. ..early).contains(&(time - at))) { Turn::Rest } else { Turn::Step }
    }
    /// The step at `time` is done. `between` tells whether it has made a
    /// picture to show before the drawn one.
    pub fn done(&mut self, time: f64, between: bool) {
        let gap = self.stepped.replace(time).map(|before| time - before).filter(|gap| between && (0. ..=250.).contains(gap));
        self.held = between;
        self.pair = gap.map(|gap| {
            let [long, cpu] = self.pair.unwrap_or([gap, self.cpu]);
            [long + (gap - long) * 0.2, cpu + (self.cpu - cpu) * 0.2]
        });
        self.long = self.pair.is_some_and(|[long, cpu]| {
            let room = ROOM[usize::from(self.long)];
            long > (EVEN + room) * self.short && long - cpu > (TAKEN + room) * self.short
        });
    }
    /// Seconds the made picture has to be seen before the drawn one takes its
    /// place. None where the next refresh is right. Never more than one refresh
    /// later than that, as everything the player does is seen that much later.
    pub fn least(&self) -> Option<f64> {
        // The system waits for the first refresh after it.
        self.long.then_some(1.5 * self.short / 1e3)
    }
}

/// How many times longer than usual a drawn picture may take when every other
/// one is made, on a screen with `refresh` ms between its pictures.
pub fn part(refresh: f64) -> f64 {
    if refresh * 2. > STEP * 1.5 { 2. } else { 1. }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The turns of `count` refreshes. Every step but those of `cuts` makes a
    /// picture between.
    fn run(hz: f64, count: usize, cuts: &[usize]) -> (Beat, String) {
        let (mut beat, mut steps, mut out) = (Beat::default(), 0, String::new());
        for k in 0..count {
            let time = 5000. + k as f64 * 1000. / hz;
            let turn = beat.tick(time);
            if turn == Turn::Step {
                beat.done(time, !cuts.contains(&steps));
                steps += 1;
            }
            out.push(match turn {
                Turn::Step => 'S',
                Turn::Show => 'd',
                Turn::Rest => '.',
            });
        }
        (beat, out)
    }

    #[test]
    fn made_and_drawn_pictures_take_turns() {
        for hz in [60., 120.] {
            let (beat, turns) = run(hz, 12, &[]);
            assert_eq!(turns, "SdSdSdSdSdSd", "{hz}");
            assert!((beat.refresh - 1000. / hz).abs() < 0.1, "{hz}: {}", beat.refresh);
        }
    }
    #[test]
    fn without_a_picture_between_the_trip_keeps_its_speed() {
        // After a cut the drawn picture is shown at once. The next step is due
        // 16.7 ms later, which is the second refresh at 120 Hz.
        let turns = |hz, cuts: &[usize]| run(hz, 9, cuts).1;
        assert_eq!(turns(60., &[0, 1, 2, 3, 4, 5, 6, 7, 8]), "SSSSSSSSS");
        assert_eq!(turns(120., &[2]), "SdSdS.SdS");
        assert_eq!(turns(60., &[1]), "SdSSdSdSd");
    }
    #[test]
    fn a_missed_refresh_does_not_look_like_a_slow_screen() {
        let mut beat = Beat::default();
        let mut time = 0.;
        for k in 0..200 {
            time += if k % 10 == 0 { 2. } else { 1. } * 1000. / 120.;
            beat.tick(time);
        }
        assert_eq!(part(beat.refresh), 1.);
        // The system saves power: the screen now refreshes 60 times a second.
        for _ in 0..100 {
            time += STEP;
            beat.tick(time);
        }
        assert_eq!(part(beat.refresh), 2.);
    }
    #[test]
    fn a_resized_window_lets_go_of_the_waiting_picture() {
        let mut beat = Beat::default();
        assert_eq!(beat.tick(0.), Turn::Step);
        beat.done(0., true);
        assert!(beat.held());
        beat.drop_held();
        assert_eq!(beat.tick(STEP), Turn::Step);
    }

    /// What each picture of a pair gets on the screen: refreshes for the made
    /// and the drawn one, drawn pictures a second and milliseconds from a step
    /// until its drawn picture. The CPU takes `cpu` ms and the GPU `gpu` ms for
    /// a pair, the window has three pictures, and one at a time is drawn.
    /// Without `even` the drawn one always follows at the next refresh.
    fn pairs(hz: f64, cpu: f64, gpu: f64, even: bool) -> [f64; 4] {
        const PAIRS: usize = 400;
        let refresh = 1000. / hz;
        let mut beat = Beat { cpu, ..Beat::default() };
        let (mut k, mut free) = (0., 0.);
        let (mut flips, mut ends, mut steps, mut lag): (Vec<f64>, Vec<f64>, Vec<f64>, f64) = (vec![], vec![], vec![], 0.);
        // Waits for a picture of the window, and shows it when it is done and
        // the one before has had its time.
        let show = |flips: &mut Vec<f64>, free: &mut f64, at: f64, least: Option<f64>| {
            let got = if flips.len() > 1 { at.max(flips[flips.len() - 2]) } else { at };
            *free = free.max(got) + 1.;
            let soon = flips.last().map_or(*free, |f| free.max(f + refresh).max(f + least.unwrap_or(0.) * 1e3));
            flips.push((soon / refresh - 1e-6).ceil() * refresh);
            got
        };
        let mut now = 0.;
        while steps.len() < PAIRS {
            k = f64::max(k + 1., (now / refresh - 1e-9).ceil());
            now = k * refresh;
            match beat.tick(now) {
                Turn::Rest => continue,
                Turn::Show => {
                    let least = beat.least().filter(|_| even);
                    now = show(&mut flips, &mut free, now, least);
                    if steps.len() > PAIRS / 2 {
                        lag += flips[flips.len() - 1] - steps[steps.len() - 1];
                    }
                    continue;
                }
                Turn::Step => (),
            }
            if ends.iter().rev().take(4).filter(|e| **e > now).count() >= 2 {
                continue;
            }
            let time = now;
            steps.push(time);
            now += cpu;
            free = free.max(now) + gpu;
            now = show(&mut flips, &mut free, now, None);
            ends.push(free);
            beat.done(time, true);
        }
        let half = PAIRS / 2;
        let span = (steps[PAIRS - 1] - steps[half]) / (PAIRS - 1 - half) as f64;
        let made: f64 = (half..PAIRS - 1).map(|p| flips[2 * p + 1] - flips[2 * p]).sum::<f64>() / (PAIRS - 1 - half) as f64;
        [made / refresh, (span - made) / refresh, 1000. / span, lag / (PAIRS - half - 1) as f64]
    }

    /// 24 drawn and 24 made pictures a second: the made one was gone after a
    /// fifth of the time.
    #[test]
    fn both_pictures_of_a_pair_stay_about_as_long() {
        let ([a, b, ..], [c, d, ..]) = (pairs(120., 8., 40.6, false), pairs(120., 8., 40.6, true));
        assert!(a < 1.05 && b > 4., "{a} {b}");
        assert!((c - 2.).abs() < 0.05 && (3. ..3.3).contains(&d), "{c} {d}");
        // Nothing to win where they already are as even as the screen can.
        for (hz, cpu, gpu) in [(120., 6., 14.), (120., 6., 24.), (60., 6., 14.), (60., 7., 32.3), (60., 8., 40.6)] {
            assert_eq!(pairs(hz, cpu, gpu, true), pairs(hz, cpu, gpu, false), "{hz} {gpu}");
        }
    }
    #[test]
    fn an_even_pair_costs_no_picture_and_at_most_a_refresh() {
        for hz in [60., 90., 120.] {
            for cpu in (2..=20).step_by(3).map(f64::from) {
                for gpu in (6..=70).step_by(4).map(f64::from) {
                    let ([.., rate, lag], [.., even, late]) = (pairs(hz, cpu, gpu, false), pairs(hz, cpu, gpu, true));
                    assert!(even > rate * 0.98, "{hz} {cpu} {gpu}: {rate} {even}");
                    assert!(late < lag + 1.05 * 1000. / hz, "{hz} {cpu} {gpu}: {lag} {late}");
                }
            }
        }
    }
    #[test]
    fn a_gpu_that_has_become_fast_gets_every_refresh_again() {
        let mut beat = Beat { cpu: 6., ..Beat::default() };
        let mut time = 0.;
        let mut run = |every: usize, count: usize, between: bool| {
            for k in 0..count {
                time += 1000. / 120.;
                beat.tick(time);
                if k % every == 0 {
                    beat.done(time, between);
                }
            }
            beat.least()
        };
        let long = run(5, 200, true).unwrap();
        // Half a refresh less than two of them, as the system rounds up.
        assert!((long - 1.5 / 120.).abs() < 1e-4, "{long}");
        // Held back by itself a pair takes three refreshes. It must let go then.
        assert_eq!(run(3, 200, true), None);
        assert!(run(5, 200, true).is_some());
        assert_eq!(run(2, 200, true), None);
        assert!(run(5, 200, true).is_some());
        // Without a made picture there is none that has to stay.
        assert_eq!(run(5, 1, false), None);
    }
}
