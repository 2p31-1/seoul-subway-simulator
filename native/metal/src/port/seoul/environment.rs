//! src/seoul/environment.ts, with the preferences of src/ui.ts it reads.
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
    Low,
}
impl Quality {
    pub fn key(self) -> &'static str {
        ["auto", "high", "low"][self as usize]
    }
}

/// `Preferences` of src/ui.ts.
#[derive(Clone, Debug, PartialEq)]
pub struct Preferences {
    pub muted: bool,
    pub volume: f64,
    pub quality: Quality,
    /// `None` follows the clock.
    pub light: Option<LightMode>,
    pub assist: bool,
    pub shake: bool,
    /// `HH:MM`, or empty.
    pub time: String,
    pub weather: Weather,
    pub terrain: bool,
    pub roads: bool,
    pub cars: bool,
    pub passengers: bool,
    pub fps: bool,
    pub mouse_look: bool,
    pub lefty: bool,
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
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            muted: false,
            volume: 0.74,
            quality: Quality::Auto,
            light: None,
            assist: false,
            shake: true,
            time: String::new(),
            weather: Weather::Clear,
            terrain: true,
            roads: true,
            cars: true,
            passengers: true,
            fps: false,
            mouse_look: false,
            lefty: false,
            old_chime: false,
            quiet_derail: false,
            debug: false,
            captions: None,
            wipers: true,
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
    format!(
        "{}/{}/{}/{}/{}/{}/{}/{}",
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
        assert_eq!(kst_minutes(-1.), "08:59");
        assert_eq!(kst_minutes(1742439600000.), "12:00");
    }
}
