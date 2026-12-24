//! How much rain or snow falls, from one slider of 0 to 100.
use crate::seoul::environment::Weather;

/// The strength at which the scene was drawn before there was a slider.
pub const USUAL: f64 = 40.;

/// mm of rain an hour. 3, 15 and 30 are where the Korea Meteorological
/// Administration begins to speak of rain, strong rain and very strong rain.
const RAIN: [f64; 5] = [0., 3., 15., 30., 60.];
/// cm of snow an hour. Its limits other than 1 are estimates.
const SNOW: [f64; 5] = [0., 1., 3., 5., 8.];

/// The weather and how hard it comes down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub weather: Weather,
    /// 0 to 100.
    pub amount: f64,
}
impl Default for Fall {
    fn default() -> Self {
        Self { weather: Weather::Clear, amount: USUAL }
    }
}
fn along(steps: &[f64; 5], amount: f64) -> f64 {
    let at = amount.clamp(0., 100.) / 25.;
    let i = (at as usize).min(3);
    steps[i] + (steps[i + 1] - steps[i]) * (at - i as f64)
}
impl Fall {
    /// mm of rain or cm of snow an hour. 0 in other weather.
    pub fn rate(&self) -> f64 {
        match self.weather {
            Weather::Rain => along(&RAIN, self.amount),
            Weather::Snow => along(&SNOW, self.amount),
            _ => 0.,
        }
    }
    /// "강한 비 22 mm/h". Empty when nothing can fall.
    pub fn label(&self) -> String {
        let (steps, name, unit) = match self.weather {
            Weather::Rain => (&RAIN, "비", "mm/h"),
            Weather::Snow => (&SNOW, "눈", "cm/h"),
            _ => return String::new(),
        };
        let rate = self.rate();
        if rate == 0. {
            return format!("{name} 그침");
        }
        let how = ["약한", "보통", "강한", "매우 강한"][steps[1..4].iter().filter(|s| rate >= **s).count()];
        let digits = usize::from(rate < 10.);
        format!("{how} {name} {rate:.digits$} {unit}")
    }
    /// 1 at the usual strength, for what is drawn and heard. Three times the
    /// rain does not look three times as thick.
    pub fn strength(&self) -> f64 {
        let usual = Self { amount: USUAL, ..*self }.rate();
        if usual == 0. { 0. } else { (self.rate() / usual).sqrt() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slider_follows_the_words_of_the_forecast() {
        let rain = |amount| Fall { weather: Weather::Rain, amount };
        let words = [(0., "비 그침"), (10., "약한 비 1.2 mm/h"), (25., "보통 비 3.0 mm/h"), (50., "강한 비 15 mm/h"), (100., "매우 강한 비 60 mm/h")];
        for (amount, label) in words {
            assert_eq!(rain(amount).label(), label);
        }
        assert_eq!(Fall { weather: Weather::Snow, amount: 25. }.label(), "보통 눈 1.0 cm/h");
        for weather in [Weather::Rain, Weather::Snow] {
            let at = |amount| Fall { weather, amount }.strength();
            assert_eq!((at(0.), at(USUAL)), (0., 1.));
            assert!((1..=100).all(|i| at(f64::from(i)) > at(f64::from(i - 1))));
        }
        for weather in [Weather::Clear, Weather::Cloudy, Weather::Fog] {
            let fall = Fall { weather, amount: 100. };
            assert_eq!((fall.rate(), fall.strength(), fall.label()), (0., 0., String::new()));
        }
    }
}
