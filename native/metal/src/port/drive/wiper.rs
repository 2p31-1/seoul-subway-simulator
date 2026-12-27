//! The windscreen wipers as the driver works them: the switch, and where the
//! arms are. The strokes a minute are estimates in the range of road and rail
//! vehicles; no source gives them for the trains of Seoul.
use std::f64::consts::PI;

/// The positions of the switch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Speed {
    #[default]
    Off,
    /// One stroke, then a pause.
    Pauses,
    Low,
    High,
}
impl Speed {
    /// The next position. After the fastest the switch is off again.
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Pauses,
            Self::Pauses => Self::Low,
            Self::Low => Self::High,
            Self::High => Self::Off,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "정지",
            Self::Pauses => "간헐",
            Self::Low => "저속",
            Self::High => "고속",
        }
    }
    /// Strokes out and back in a minute.
    fn strokes(self) -> f64 {
        if self == Self::High { 64. } else { 42. }
    }
    /// What suits a strength of rain or snow, 1 being the usual one. It takes
    /// a clear change to leave the present position.
    fn suited(self, strength: f64) -> Self {
        let up = |limit: f64, at: Self| strength > if (self as u8) < at as u8 { limit * 1.1 } else { limit * 0.9 };
        if up(1.5, Self::High) {
            Self::High
        } else if up(0.7, Self::Low) {
            Self::Low
        } else if up(0.03, Self::Pauses) {
            Self::Pauses
        } else {
            Self::Off
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wiper {
    pub speed: Speed,
    /// The driver has touched the switch, which nothing else does any more.
    by_hand: bool,
    /// 0 to 1 on the way out, 1 to 2 on the way back.
    stroke: f64,
    /// Seconds parked since the last stroke.
    parked: f64,
}
impl Wiper {
    /// Turn the switch one position on.
    pub fn turn(&mut self) -> Speed {
        self.set(self.speed.next());
        self.speed
    }
    pub fn set(&mut self, speed: Speed) {
        (self.speed, self.by_hand) = (speed, true);
        self.parked = f64::INFINITY;
    }
    pub fn moving(&self) -> bool {
        self.stroke > 0.
    }
    /// 0 where the blades are parked, 1 at the far end.
    pub fn at(&self) -> f64 {
        (1. - (PI * self.stroke).cos()) / 2.
    }
    /// `strength` is that of the rain or snow on the glass now, and `auto`
    /// whether the wipers follow it.
    pub fn step(&mut self, dt: f64, strength: f64, auto: bool) {
        if !self.by_hand {
            let speed = if auto { self.speed.suited(strength) } else { Speed::Off };
            if speed != self.speed && self.speed == Speed::Off {
                self.parked = f64::INFINITY;
            }
            self.speed = speed;
        }
        let mut left = dt;
        if !self.moving() {
            let pause = match self.speed {
                Speed::Off => f64::INFINITY,
                Speed::Pauses => 4.2,
                _ => 0.,
            };
            self.parked += left;
            if self.speed == Speed::Off || self.parked < pause {
                return;
            }
            left = left.min(self.parked - pause);
        }
        // A switch turned off lets the stroke end at its slow speed.
        self.stroke += left * self.speed.strokes() / 30.;
        if self.stroke >= 2. {
            self.parked = 0.;
            self.stroke = if matches!(self.speed, Speed::Low | Speed::High) { self.stroke % 2. } else { 0. };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How often the far end is reached in a minute.
    fn strokes(w: &mut Wiper, strength: f64) -> usize {
        let (mut count, mut out) = (0, false);
        for _ in 0..3600 {
            w.step(1. / 60., strength, true);
            assert!((0. ..=1.).contains(&w.at()));
            let far = w.at() > 0.98;
            count += usize::from(far && !out);
            out = far || out && w.at() > 0.5;
        }
        count
    }

    #[test]
    fn every_position_has_its_own_pace() {
        let mut w = Wiper::default();
        assert_eq!((w.turn(), strokes(&mut w, 0.)), (Speed::Pauses, 11));
        assert_eq!((w.turn(), strokes(&mut w, 0.)), (Speed::Low, 42));
        assert_eq!((w.turn(), strokes(&mut w, 0.)), (Speed::High, 64));
        assert_eq!(w.turn(), Speed::Off);
    }

    #[test]
    fn switched_off_they_go_home_first() {
        let mut w = Wiper::default();
        w.set(Speed::High);
        w.step(0.3, 0., true);
        w.set(Speed::Off);
        let mut last = w.at();
        assert!(last > 0.2);
        let mut back = false;
        for _ in 0..200 {
            w.step(1. / 60., 5., true);
            back |= w.at() < last;
            assert!(!back || w.at() <= last, "turned round on the way home");
            last = w.at();
        }
        assert_eq!((w.at(), w.moving()), (0., false));
    }

    /// Whatever the switch was at and wherever the blades were, by hand or when
    /// the rain stops: they end where they are parked, and stay there.
    #[test]
    fn they_never_stop_on_the_glass() {
        for speed in [Speed::Pauses, Speed::Low, Speed::High] {
            for frames in 1..240 {
                for by_hand in [true, false] {
                    let mut w = Wiper::default();
                    if by_hand {
                        w.set(speed);
                    }
                    let rain = if speed == Speed::High { 2. } else { 1. };
                    (0..frames).for_each(|_| w.step(1. / 60., rain, true));
                    if by_hand {
                        w.set(Speed::Off);
                    }
                    let mut seconds = 0.;
                    while w.moving() {
                        w.step(1. / 60., 0., true);
                        seconds += 1. / 60.;
                        assert!(seconds < 1.6, "{speed:?} after {frames} frames");
                    }
                    (0..600).for_each(|_| w.step(1. / 60., 0., true));
                    assert_eq!(w.at(), 0., "{speed:?} after {frames} frames");
                }
            }
        }
    }

    #[test]
    fn they_follow_the_rain_until_touched() {
        let mut w = Wiper::default();
        let mut after = |strength: f64, auto| {
            w.step(0.1, strength, auto);
            w.speed
        };
        assert_eq!(after(0., true), Speed::Off);
        assert_eq!(after(0.4, true), Speed::Pauses);
        assert_eq!(after(1., true), Speed::Low);
        assert_eq!(after(2., true), Speed::High);
        assert_eq!(after(1.4, true), Speed::High, "a small change does not switch");
        assert_eq!(after(1.2, true), Speed::Low);
        assert_eq!(after(1.2, false), Speed::Off);
        w.set(Speed::Pauses);
        w.step(0.1, 2., true);
        assert_eq!(w.speed, Speed::Pauses);
        w.set(Speed::Off);
        w.step(0.1, 2., true);
        assert_eq!(w.speed, Speed::Off);
    }
}
