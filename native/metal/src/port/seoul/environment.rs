//! src/seoul/environment.ts, with the preferences of src/ui.ts it reads.
use crate::drive::fall::Fall;
use crate::scene::materials::LightMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Weather {
    #[default]
    Clear,
    Cloudy,
    Rain,
    Snow,
    Fog,
}
impl Weather {
    pub const ALL: [Self; 5] = [Self::Clear, Self::Cloudy, Self::Rain, Self::Snow, Self::Fog];
    /// The key used by the web: `clear`, `cloudy`, ….
    pub fn key(self) -> &'static str {
        ["clear", "cloudy", "rain", "snow", "fog"][self as usize]
    }
    /// `weatherNames`.
    pub fn name(self) -> &'static str {
        ["맑음", "흐림", "비", "눈", "안개"][self as usize]
    }
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.key() == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Quality {
    #[default]
    Auto,
    High,
    Medium,
    Low,
}
impl Quality {
    pub fn key(self) -> &'static str {
        ["auto", "high", "medium", "low"][self as usize]
    }
    /// Starting point for scenes without a player profile.
    pub fn near_detail(self) -> bool {
        self != Self::Low
    }
}

/// `Preferences` of src/ui.ts.
#[derive(Clone, Debug, PartialEq)]
pub struct Preferences {
    pub muted: bool,
    pub volume: f64,
    pub quality: Quality,
    /// Shade in the corners and gaps, and shadows of the sun which blur with
    /// distance. None goes by the quality.
    pub shade: Option<bool>,
    pub soft_shadows: Option<bool>,
    /// The scene is drawn once more, upside down, for its image in the floor
    /// of a station.
    pub floor_mirror: bool,
    /// Draw individual stones on top of the ballast bed.
    pub ballast_3d: bool,
    /// Use detailed nearby train models without changing traffic or signals.
    pub detailed_trains: bool,
    /// `None` follows the clock.
    pub light: Option<LightMode>,
    pub assist: bool,
    pub shake: bool,
    /// `HH:MM`, or empty.
    pub time: String,
    pub weather: Weather,
    /// How hard it rains or snows, 0 to 100.
    pub fall: f64,
    /// Trains ahead and behind with their signals.
    pub trains: bool,
    /// Orders by radio.
    pub radio: bool,
    pub radio_volume: f64,
    /// Failures and other events out of the ordinary.
    pub incidents: bool,
    pub terrain: bool,
    pub roads: bool,
    pub cars: bool,
    pub passengers: bool,
    pub fps: bool,
    pub mouse_look: bool,
    pub lefty: bool,
    /// W brakes and S gives power.
    pub pull_power: bool,
    /// Earlier classical transfer cues instead of the original ones.
    pub old_chime: bool,
    /// Leave out the voices, and soften the blows, of a derailment.
    pub quiet_derail: bool,
    /// Readings for developers, apart from the frame counter.
    pub debug: bool,
    /// Announcements in writing. None is where a voice is missing.
    pub captions: Option<bool>,
    /// The wipers follow the rain until somebody turns the switch.
    pub wipers: bool,
    /// How many times as fast as usual a person flies, `SLOWEST` to `FASTEST`
    /// of `scene::person`.
    pub flight: f64,
}
impl Preferences {
    /// Whether gaps are shaded and shadows blur with distance. The low quality
    /// stays as fast as it was and draws neither.
    pub fn effects(&self) -> [bool; 2] {
        let (shade, soft) = match self.quality {
            Quality::Low => return [false; 2],
            Quality::Medium => (true, false),
            Quality::High | Quality::Auto => (true, true),
        };
        [self.shade.unwrap_or(shade), self.soft_shadows.unwrap_or(soft)]
    }
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            muted: false,
            volume: 0.74,
            quality: Quality::Auto,
            shade: None,
            soft_shadows: None,
            floor_mirror: false,
            ballast_3d: Quality::Auto.near_detail(),
            detailed_trains: Quality::Auto.near_detail(),
            light: None,
            assist: false,
            shake: true,
            time: String::new(),
            weather: Weather::Clear,
            fall: crate::drive::fall::USUAL,
            trains: true,
            radio: true,
            radio_volume: 0.7,
            incidents: true,
            terrain: true,
            roads: true,
            cars: true,
            passengers: true,
            fps: false,
            mouse_look: false,
            lefty: false,
            pull_power: false,
            old_chime: false,
            quiet_derail: false,
            debug: false,
            captions: None,
            wipers: true,
            flight: 1.,
        }
    }
}

const KST: f64 = 9. * 3600000.;

/// `/^([01]\d|2[0-3]):[0-5]\d$/`
pub fn valid_time(s: &str) -> bool {
    let [a, b, b':', m, n] = s.as_bytes() else { return false };
    let hour = matches!(a, b'0' | b'1') && b.is_ascii_digit() || *a == b'2' && matches!(b, b'0'..=b'3');
    hour && matches!(m, b'0'..=b'5') && n.is_ascii_digit()
}
impl Preferences {
    pub fn falling(&self) -> Fall {
        Fall { weather: self.weather, amount: self.fall }
    }
}
/// Month and day in Seoul.
pub fn month_day(now: f64) -> (u32, u32) {
    // Days since 1 March of the year 0. https://howardhinnant.github.io/date_algorithms.html
    let days = ((now + KST) / 86400000.).floor() as i64 + 719468;
    let era = days.rem_euclid(146097);
    let year = (era - era / 1460 + era / 36524 - era / 146096) / 365;
    let day = era - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    ((if month < 10 { month + 3 } else { month - 9 }) as u32, (day - (153 * month + 2) / 5 + 1) as u32)
}
/// `HH:MM` in Seoul.
pub fn kst_minutes(now: f64) -> String {
    let minutes = (now + KST).trunc().rem_euclid(86400000.) as u32 / 60000;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

// Clock offset is local to a ride. Replacing it while paused never changes
// physics, scheduled calls, or traffic conflicts. Simulation time includes
// acceleration of the clock and excludes time spent in menus.
pub fn environmental_start(p: &Preferences, elapsed: f64, now: f64, service: Option<f64>) -> f64 {
    let at = if valid_time(&p.time) {
        p.time.as_str()
    } else {
        match p.light {
            Some(LightMode::Day) => "12:00",
            Some(LightMode::Dusk) => "18:00",
            Some(LightMode::Night) => "22:00",
            None => {
                return match service {
                    None => now - elapsed * 1000.,
                    Some(service) => (service - 32400.) * 1000.,
                };
            }
        }
    };
    let (hour, minute): (f64, f64) = (at[..2].parse().unwrap(), at[3..].parse().unwrap());
    ((now + KST) / 86400000.).floor() * 86400000. - KST + ((hour * 60. + minute) * 60. - elapsed) * 1000.
}
pub fn environment_key(p: &Preferences) -> String {
    let fall = if matches!(p.weather, Weather::Rain | Weather::Snow) { format!("/{}", p.fall) } else { String::new() };
    format!(
        "{}/{}/{}/{}/{}/{}/{}/{}/{}/{}{fall}",
        match p.light {
            None => "real",
            Some(LightMode::Day) => "day",
            Some(LightMode::Dusk) => "dusk",
            Some(LightMode::Night) => "night",
        },
        p.time,
        p.weather.key(),
        p.terrain,
        p.roads,
        p.cars,
        p.passengers,
        p.ballast_3d,
        p.detailed_trains,
        p.quality.key()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_strings() {
        for s in ["00:00", "19:59", "23:07"] {
            assert!(valid_time(s), "{s}");
        }
        for s in ["", "24:00", "9:00", "12:60", "12:000", "12:00\n", "한:00"] {
            assert!(!valid_time(s), "{s}");
        }
        assert_eq!(kst_minutes(0.), "09:00");
        let days = [(1742439600000., (3, 20)), (1709132400000., (2, 29)), (1735657199000., (12, 31)), (1735657200000., (1, 1))];
        for (now, day) in days {
            assert_eq!(month_day(now), day);
        }
        assert_eq!(kst_minutes(-1.), "08:59");
        assert_eq!(kst_minutes(1742439600000.), "12:00");
    }
}
