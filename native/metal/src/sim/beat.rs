//! Which picture each refresh of the screen gets while every other one is
//! made from its neighbours: the one between is shown as soon as it is there,
//! and the drawn one a refresh later. The trip moves on every second refresh.
//!
//! A screen of 120 Hz gets 60 drawn pictures that way, one of 60 Hz gets 30.

/// Milliseconds between two steps of the trip where nothing is put between.
const STEP: f64 = 1000. / 60.;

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
    last: Option<f64>,
    stepped: Option<f64>,
}
impl Default for Beat {
    fn default() -> Self {
        Self { held: false, refresh: STEP, last: None, stepped: None }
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
        (self.stepped, self.held) = (Some(time), between);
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
}
