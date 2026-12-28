//! The lever of the touch controls: how large it is and where, and how a
//! finger moves it from notch to notch.
use super::{draw::Area, frame::Screen};

pub(super) const TOP: i32 = 5;
pub(super) const BOTTOM: i32 = -8;
pub const EMERGENCY: i32 = -9;

/// What the player chose for the lever.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// 1 for notches 13 points apart on a phone.
    pub size: f32,
    /// From its usual place, 0, to as high as there is room, 1.
    pub place: f32,
    /// Pulling gives power and pushing brakes, as at the desk of a train,
    /// instead of the other way round.
    pub pull_power: bool,
}
impl Fit {
    pub const SMALLEST: f32 = 0.8;
    pub const LARGEST: f32 = 2.2;
}
impl Default for Fit {
    fn default() -> Self {
        Self { size: 1.4, place: 0., pull_power: false }
    }
}

/// Where the parts of the lever are. From above: the side of the power, N,
/// the side of the brake and the emergency brake. With `pull_power` from
/// below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lever {
    pub area: Area,
    /// Distance of two notches.
    pub step: f32,
    /// Growth of the widths and of the knob with its letters.
    pub wide: f32,
    pub knob: f32,
    /// Height of N and of the emergency brake.
    pub button: f32,
    /// The screen has no room for the size which was chosen.
    pub cut: bool,
    pub pull_power: bool,
}
impl Lever {
    /// Between N or the emergency brake and the notches.
    const GAP: f32 = 4.;
    /// Its height without the notches. Those next to N lie over its edges.
    fn rest(button: f32) -> f32 {
        2. * button + Self::GAP - 10.
    }
    pub fn new(s: &Screen, lefty: bool) -> Self {
        let Fit { size, place, pull_power } = s.lever;
        let size = size.clamp(Fit::SMALLEST, Fit::LARGEST);
        let [left, right] = s.sides();
        let upright = s.height >= s.width;
        let base = s.step();
        // Beside it there is room for the sheets, or for the words and the
        // buttons in the middle.
        let beside = s.width - left - right - 4. - if upright { 256f32.min(s.width - 84.) } else { 460. };
        let wide = (60. * size).min(beside).max(60. * size.min(1.)) / 60.;
        let rise = match () {
            () if s.tablet() => 90.,
            () if s.width > s.height => 0.,
            () => 56.,
        };
        // Below the next stop, or below the menu where that lies beside it.
        let top = s.insets[0].max(6.) + if upright { if s.tablet() { 144. } else { 128. } } else { 50. };
        let low = s.height - s.insets[2].max(8.) - rise;
        let room = low - top;
        // The notches are what is hard to meet, so the buttons give way first.
        let (mut step, mut button) = (base * size, 44. * size.max(1.));
        if 13. * step + Self::rest(button) > room {
            button = ((room - 13. * step - Self::GAP + 10.) / 2.).clamp(44., button);
            step = step.min(((room - Self::rest(button)) / 13.).max(base * Fit::SMALLEST));
        }
        let tall = 13. * step + Self::rest(button);
        let x = if lefty { left - 4. } else { s.width - right + 4. - 60. * wide };
        let y = low - tall - place.clamp(0., 1.) * (room - tall).max(0.);
        let knob = wide.min(step / base);
        Self { area: Area::new(x, y, 60. * wide, tall), step, wide, knob, button, cut: step < base * size - 0.01 || wide < size - 0.01, pull_power }
    }
    /// Heights of the four parts.
    pub fn parts(&self) -> [f32; 4] {
        [self.step * 5. - 5., self.button, self.step * 8. - 5., self.button]
    }
    /// Top of something `tall` which is at `y` when pushing gives power.
    pub fn turned(&self, y: f32, tall: f32) -> f32 {
        if self.pull_power { self.area.y + self.area.bottom() - y - tall } else { y }
    }
    /// Middle of a notch. Those below [`BOTTOM`] lead to the emergency brake.
    pub fn at(&self, notch: f32) -> f32 {
        let y = |notch: f32| self.area.y + self.button / 2. - 5. + self.step * (TOP as f32 - notch);
        let last = BOTTOM as f32;
        if notch >= last {
            return self.turned(y(notch), 0.);
        }
        let end = self.area.bottom() - self.button * 0.7;
        self.turned(y(last) + (end - y(last)) * ((last - notch) / 2.).min(1.), 0.)
    }
}

/// How far, in notches, a finger goes until the next one has it.
const CATCH: f32 = 0.62;
/// How much further it has to go to pass through N.
const NEUTRAL: f32 = 1.;
/// The second pull at the last notch which means the emergency brake.
const DETENT: f32 = 1.6;
const DETENT_MOST: f32 = 28.;
/// A finger which has rested this long at the last notch can pull again.
const REST: f64 = 250.;
/// Movement of a finger at rest.
const STILL: f32 = 3.;

/// A finger which pulls the lever, from wherever it is on it. Its heights
/// grow toward the brake.
pub(super) struct Pull {
    pub notch: i32,
    /// Where the finger would hold the middle of this notch.
    y: f32,
    /// N was reached from the power, 1, or from the brake, -1.
    from: i32,
    /// Since when, and with it at which place, it rests at the last notch.
    rest: Option<(f64, f32)>,
    /// The next pull there means the emergency brake.
    again: bool,
    /// It is beyond the detent.
    pub past: bool,
}
impl Pull {
    pub fn new(notch: i32, y: f32) -> Self {
        Self { notch, y, from: 0, rest: None, again: notch == BOTTOM, past: false }
    }
    pub fn to(&mut self, y: f32, time: f64, step: f32) {
        // Positive is the way to the brake.
        loop {
            let by = (y - self.y) / step;
            let way = if by > 0. { -1 } else { 1 };
            let end = if way > 0 { TOP } else { BOTTOM };
            if self.notch == end || self.notch == EMERGENCY && way < 0 {
                break;
            }
            let more = if self.notch == 0 && self.from == -way { NEUTRAL } else { 0. };
            if by.abs() < CATCH + more {
                break;
            }
            self.y -= way as f32 * (1. + more) * step;
            self.notch += way;
            self.from = if self.notch == 0 { -way } else { 0 };
            (self.again, self.past, self.rest) = (false, false, None);
        }
        if self.notch == BOTTOM {
            return self.last(y, time, step);
        }
        // Beyond the ends the finger does not lose the lever.
        if self.notch == TOP {
            self.y = self.y.min(y);
        } else if self.notch == EMERGENCY {
            self.y = self.y.max(y);
        }
    }
    /// At the last notch: one pull, however hard, ends here.
    fn last(&mut self, y: f32, time: f64, step: f32) {
        if !self.again {
            let (since, low) = *self.rest.get_or_insert((time, y));
            if time - since >= REST {
                // It waited where it was last seen, and pulls from there.
                (self.again, self.y) = (true, self.y.max(low));
            } else {
                if (y - low).abs() > STILL {
                    self.rest = Some((time, y));
                }
                self.y = self.y.max(y);
                return;
            }
        }
        let far = (DETENT * step).min(DETENT_MOST);
        let by = y - self.y;
        // Not to and fro at the edge.
        self.past = by > if self.past { far * 0.75 } else { far };
    }
    /// The emergency brake is on, with the finger here.
    pub fn stop(&mut self, y: f32) {
        (self.notch, self.y, self.again, self.past, self.rest) = (EMERGENCY, y, false, false, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const STEP: f32 = 18.;

    /// Move in steps of 3 points, 8 ms each.
    fn pull(p: &mut Pull, y: &mut f32, time: &mut f64, notches: f32) {
        let to = *y + notches * STEP;
        while (to - *y).abs() > 0.01 {
            *y += (to - *y).clamp(-3., 3.);
            *time += 8.;
            p.to(*y, *time, STEP);
        }
    }

    #[test]
    fn a_finger_takes_one_notch_after_the_other() {
        let (mut p, mut y, mut t) = (Pull::new(0, 300.), 300., 0.);
        for n in 1..=5 {
            pull(&mut p, &mut y, &mut t, -1.);
            assert_eq!(p.notch, n);
        }
        // To and fro at an edge changes nothing.
        pull(&mut p, &mut y, &mut t, 0.7);
        assert_eq!(p.notch, 4);
        for _ in 0..5 {
            pull(&mut p, &mut y, &mut t, -0.2);
            pull(&mut p, &mut y, &mut t, 0.2);
            assert_eq!(p.notch, 4);
        }
        // What was pulled beyond the end does not have to come back.
        pull(&mut p, &mut y, &mut t, -6.);
        assert_eq!(p.notch, 5);
        pull(&mut p, &mut y, &mut t, 0.7);
        assert_eq!(p.notch, 4);
    }

    #[test]
    fn the_lever_catches_at_neutral_on_its_way_through() {
        for way in [1., -1.] {
            let sign = way as i32;
            let (mut p, mut y, mut t) = (Pull::new(2 * sign, 300.), 300., 0.);
            pull(&mut p, &mut y, &mut t, 2. * way);
            assert_eq!(p.notch, 0);
            pull(&mut p, &mut y, &mut t, way);
            assert_eq!(p.notch, 0, "그냥 지나쳤다");
            pull(&mut p, &mut y, &mut t, way);
            assert_eq!(p.notch, -sign);
            pull(&mut p, &mut y, &mut t, way);
            assert_eq!(p.notch, -2 * sign);
            // From N itself, and back where it came from, there is no catch.
            let (mut p, mut y) = (Pull::new(0, 300.), 300.);
            pull(&mut p, &mut y, &mut t, way);
            assert_eq!(p.notch, -sign);
            pull(&mut p, &mut y, &mut t, -way);
            assert_eq!(p.notch, 0);
            pull(&mut p, &mut y, &mut t, way);
            assert_eq!(p.notch, -sign);
        }
    }

    #[test]
    fn only_a_second_pull_reaches_the_emergency_brake() {
        // However far and fast the first one goes.
        for jump in [0., 400.] {
            let (mut p, mut y, mut t) = (Pull::new(3, 300.), 300., 0.);
            p.to(y + jump, 8., STEP);
            y += jump;
            pull(&mut p, &mut y, &mut t, 40.);
            assert_eq!((p.notch, p.past), (BOTTOM, false));
            // It rests, trembling, and pulls again.
            for i in 0..40 {
                t += 8.;
                p.to(y + (i % 2) as f32, t, STEP);
            }
            assert!(!p.past);
            pull(&mut p, &mut y, &mut t, 1.);
            assert!(!p.past);
            pull(&mut p, &mut y, &mut t, 1.);
            assert!(p.past);
            // Back before it takes hold.
            pull(&mut p, &mut y, &mut t, -1.);
            assert!(!p.past && p.notch == BOTTOM);
        }
        // A finger which finds the lever there has the first pull behind it.
        let (mut p, mut y, mut t) = (Pull::new(BOTTOM, 300.), 300., 0.);
        pull(&mut p, &mut y, &mut t, 1.7);
        assert!(p.past);
        p.stop(y);
        pull(&mut p, &mut y, &mut t, 3.);
        assert_eq!(p.notch, EMERGENCY);
        pull(&mut p, &mut y, &mut t, -0.7);
        assert_eq!((p.notch, p.past), (BOTTOM, false));
        pull(&mut p, &mut y, &mut t, 3.);
        assert_eq!((p.notch, p.past), (BOTTOM, false));
    }

    #[test]
    fn a_notch_is_as_wide_as_the_screen_allows() {
        let insets = [59., 0., 34., 0.];
        for (w, h, insets, least) in [
            (393., 852., insets, 18.),
            (320., 568., [20., 0., 0., 0.], 18.),
            (375., 667., [20., 0., 0., 0.], 18.),
            (852., 393., [0., 59., 21., 59.], 17.5),
            (667., 375., [0.; 4], 14.5),
            (568., 320., [0.; 4], 13.),
            (820., 1180., [24., 0., 20., 0.], 23.),
        ] {
            let mut screen = Screen::new(w, h, 2., insets);
            let usual = Lever::new(&screen, false);
            println!("{w}x{h}: {usual:?}");
            assert!(usual.step >= least, "{w}x{h}: {}", usual.step);
            let mut before = 0.;
            for size in [0.8, 1., 1.4, 1.8, 2.2] {
                for place in [0., 0.5, 1.] {
                    screen.lever = Fit { size, place, pull_power: false };
                    let l = Lever::new(&screen, false);
                    let sum = l.parts().iter().sum::<f32>() + Lever::GAP;
                    assert!((sum - l.area.h).abs() < 0.01 && l.step >= before);
                    assert!(l.area.y >= insets[0] && l.area.bottom() <= h - insets[2].max(7.9), "{w}x{h} {size}: {l:?}");
                    assert!(l.at(5.) > l.area.y && l.at(-10.) < l.area.bottom());
                    before = l.step;
                    // The other way round it takes the same room.
                    screen.lever.pull_power = true;
                    let turned = Lever::new(&screen, false);
                    assert_eq!((turned.area, turned.step), (l.area, l.step));
                    assert!(turned.at(5.) > turned.at(0.) && turned.at(0.) > turned.at(-8.) && turned.at(-8.) > turned.at(-10.));
                    assert!(turned.at(-10.) > l.area.y && turned.at(5.) < l.area.bottom());
                    for notch in -10..=5 {
                        let (a, b) = (l.at(notch as f32), turned.at(notch as f32));
                        assert!((a - l.area.y - (l.area.bottom() - b)).abs() < 0.01, "{notch}: {a} {b}");
                    }
                }
            }
        }
    }
}
