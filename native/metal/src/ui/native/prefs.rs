//! Settings of the player, stored in the form of the web edition.
use crate::{act::{Bar, Toggle}, touch::{Fit, pad}};
use serde::{Deserialize, Serialize};

/// How the view of the cab was left, and in what kind of train.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cab {
    pub vehicle: String,
    pub at: Option<[f64; 2]>,
    pub shift: f64,
    pub turn: [f64; 2],
    pub zoom: f64,
}
impl Cab {
    /// It is not as at first.
    pub fn used(&self) -> bool {
        *self != Self { vehicle: self.vehicle.clone(), ..Self::default() }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Prefs {
    pub muted: bool,
    pub volume: f32,
    /// How hard it rains or snows, 0 to 100.
    pub fall: f32,
    /// Trains ahead and behind with their signals.
    pub trains: bool,
    /// Orders by radio, and how loud.
    pub radio: bool,
    pub radio_volume: f32,
    /// The orders as a voice and in writing.
    pub radio_voice: bool,
    pub radio_captions: bool,
    /// Failures and other events out of the ordinary.
    pub incidents: bool,
    /// How far subtitles move up, 0 to 1 for as high as there is room.
    pub caption_lift: f32,
    /// Size of the lever for a finger in percent, and how far it moves up,
    /// 0 to 1.
    pub lever_size: f32,
    pub lever_place: f32,
    /// Pulling the lever gives power and pushing it brakes. So do the keys S
    /// and W.
    pub pull_power: bool,
    /// Size of the buttons to walk and fly in percent.
    pub pad_size: f32,
    /// How fast a person flies, in km/h. Running doubles it.
    pub flight_speed: f32,
    /// It was told once that wet rails are slippery.
    pub wet_told: bool,
    /// auto, high or low
    pub quality: String,
    /// Shade in the gaps and shadows which blur with distance. Until they are
    /// chosen they go by the quality.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shade: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_shadows: Option<bool>,
    /// Light spreads under the skin of people, red the farthest.
    pub skin: bool,
    /// The scene is drawn once more for its image in the floor of a station.
    pub floor_mirror: bool,
    /// Supplied by the host at launch. A saved game can move to a different device.
    #[serde(skip)]
    pub near_detail_off_by_default: bool,
    /// Unset switches follow the device and quality, even after a save and restart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ballast_3d: Option<bool>,
    /// Model detail only. Traffic and signals still follow `trains`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detailed_trains: Option<bool>,
    /// Lights are brighter than white on displays which can show it.
    pub hdr: bool,
    /// The beam of the headlight shows in the air of tunnels, in fog and in rain.
    pub shafts: bool,
    /// What moves fast is smeared along its way.
    pub motion_blur: bool,
    /// A picture is made between every two drawn ones.
    pub interpolate: bool,
    /// off, quality or speed: how much smaller than the screen the scene is
    /// drawn before it is enlarged. temporal: as small as quality, and put
    /// together from several pictures.
    pub upscale: String,
    /// Shade in the gaps also by rays, on GPUs which are made for them.
    pub rays: bool,
    /// auto, landscape or portrait: how a phone or a tablet turns the screen.
    pub turn: String,
    /// real, day, dusk or night
    pub light: String,
    pub assist: bool,
    pub shake: bool,
    /// "14:05", or empty for what `light` says.
    pub time: String,
    /// clear, cloudy, rain, snow or fog
    pub weather: String,
    pub terrain: bool,
    pub roads: bool,
    pub cars: bool,
    pub passengers: bool,
    pub fps: bool,
    /// When the train has to be where.
    pub times: bool,
    /// The mouse turns the view. The name is not that of the older setting,
    /// which was off for everybody who had not touched it.
    #[serde(rename = "mouseTurns")]
    pub mouse_look: bool,
    /// How far a finger or the mouse turns the view, in percent.
    pub look_speed: f32,
    /// The mouse up looks down.
    pub look_flip: bool,
    /// The picture follows the finger, instead of the eye.
    pub look_along: bool,
    pub lefty: bool,
    /// Earlier classical transfer cues instead of the original ones.
    pub old_chime: bool,
    /// No voices and softer blows in a derailment.
    pub quiet_derail: bool,
    pub debug: bool,
    /// Announcements in writing. Until it is chosen: where a voice is missing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captions: Option<bool>,
    /// The wipers follow the rain until the switch is touched.
    pub wipers: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cab: Option<Cab>,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            muted: false,
            volume: 0.74,
            fall: 40.,
            trains: true,
            radio: true,
            radio_volume: 0.7,
            radio_voice: true,
            radio_captions: true,
            incidents: true,
            caption_lift: 0.,
            lever_size: 100. * Fit::default().size,
            lever_place: 0.,
            pull_power: false,
            pad_size: 100.,
            flight_speed: 40.,
            wet_told: false,
            quality: "auto".into(),
            shade: None,
            soft_shadows: None,
            skin: false,
            floor_mirror: false,
            near_detail_off_by_default: false,
            ballast_3d: None,
            detailed_trains: None,
            hdr: false,
            shafts: false,
            motion_blur: false,
            interpolate: false,
            upscale: "off".into(),
            rays: false,
            turn: TURNS[0].0.into(),
            light: "real".into(),
            assist: false,
            shake: true,
            time: String::new(),
            weather: "clear".into(),
            terrain: true,
            roads: true,
            cars: true,
            passengers: true,
            fps: false,
            times: true,
            mouse_look: true,
            look_speed: 100.,
            look_flip: false,
            look_along: false,
            lefty: false,
            old_chime: false,
            quiet_derail: false,
            debug: false,
            captions: None,
            wipers: true,
            cab: None,
        }
    }
}
/// The smallest and the largest lever in percent.
const LEVER: [f32; 2] = [100. * Fit::SMALLEST, 100. * Fit::LARGEST];
/// The same for the buttons to walk and fly.
const PAD: [f32; 2] = [100. * pad::SMALLEST, 100. * pad::LARGEST];
const LOOK: [f32; 2] = [50., 200.];
/// Steps of the speed to fly at in km/h, from a walk to the next station
/// within seconds.
pub const PACES: [f32; 10] = [15., 25., 40., 60., 80., 120., 160., 240., 320., 470.];
pub const WEATHERS: [&str; 5] = ["clear", "cloudy", "rain", "snow", "fog"];
/// Values and names of the choices.
pub const LIGHTS: [(&str, &str); 5] =
    [("real", "현재 시각 · 시간표"), ("day", "낮"), ("dusk", "해질녘"), ("night", "밤"), ("manual", "직접 지정")];
/// "직접 지정" in [`LIGHTS`].
pub const MANUAL: usize = LIGHTS.len() - 1;
/// Ways of the lever: off and on for [`Prefs::pull_power`].
pub const NOTCH_WAYS: [&str; 2] = ["기본", "반대"];
pub const TURNS: [(&str, &str); 3] = [("auto", "자동"), ("landscape", "가로"), ("portrait", "세로")];
pub const UPSCALES: [(&str, &str); 4] = [("off", "끔"), ("quality", "품질"), ("speed", "속도"), (TEMPORAL, "시간 방식")];
/// The one of [`UPSCALES`] which not every GPU with the others can do.
pub const TEMPORAL: &str = "temporal";
/// Until the host has asked the GPU.
pub const NO_UPSCALE: &str = "이 기기는 MetalFX를 지원하지 않습니다.";
pub const NO_TEMPORAL: &str = "이 기기는 MetalFX의 시간 방식을 지원하지 않습니다.";
/// The same for pictures between the drawn ones: the GPU cannot, or the system is too old.
pub const NO_INTERPOLATION: &str = "이 기기는 MetalFX의 프레임 보간을 지원하지 않습니다.";
pub const OLD_INTERPOLATION: &str = if cfg!(target_os = "ios") { "iOS 26 이상에서 쓸 수 있습니다." } else { "macOS 26 이상에서 쓸 수 있습니다." };
/// The same for rays, and where only the system is too old.
pub const NO_RAYS: &str = "이 기기는 하드웨어 레이트레이싱을 지원하지 않습니다.";
pub const NO_RAYS_YET: &str = "iOS 18, macOS 15 이상에서 쓸 수 있습니다.";
/// Why lights cannot be brighter than white, until the host has asked the display.
pub const NO_HDR: &str = "이 화면은 HDR을 지원하지 않습니다.";
pub const QUALITIES: [(&str, &str); 4] = [("auto", "자동"), ("high", "높음"), ("medium", "보통"), ("low", "낮음")];

pub fn valid_time(s: &str) -> bool {
    let b = s.as_bytes();
    let digit = |i: usize| b[i].is_ascii_digit();
    b.len() == 5 && b[2] == b':' && [0, 1, 3, 4].into_iter().all(digit) && &s[..2] < "24" && &s[3..] < "60"
}
impl Prefs {
    /// Unknown values fall back to the defaults.
    pub fn read(json: &str) -> Self {
        let mut p: Self = serde_json::from_str(json).unwrap_or_default();
        if !valid_time(&p.time) {
            p.time.clear();
        }
        p.fall = if p.fall.is_finite() { p.fall.clamp(0., 100.) } else { 40. };
        p.caption_lift = if p.caption_lift.is_finite() { p.caption_lift.clamp(0., 1.) } else { 0. };
        let plain = Self::default();
        p.lever_size = if p.lever_size.is_finite() { p.lever_size.clamp(LEVER[0], LEVER[1]).round() } else { plain.lever_size };
        p.lever_place = if p.lever_place.is_finite() { p.lever_place.clamp(0., 1.) } else { 0. };
        p.pad_size = if p.pad_size.is_finite() { p.pad_size.clamp(PAD[0], PAD[1]).round() } else { plain.pad_size };
        p.look_speed = if p.look_speed.is_finite() { p.look_speed.clamp(LOOK[0], LOOK[1]).round() } else { plain.look_speed };
        let [slowest, .., fastest] = PACES;
        p.flight_speed = if p.flight_speed.is_finite() { p.flight_speed.clamp(slowest, fastest) } else { plain.flight_speed };
        if TURNS.iter().all(|t| t.0 != p.turn) {
            p.turn = plain.turn;
        }
        if !WEATHERS.contains(&&*p.weather) {
            p.weather = "clear".into();
        }
        p
    }
    pub fn write(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    /// The time which is chosen, unless the clock of the day counts.
    pub fn fixed_time(&self) -> Option<&str> {
        match &*self.light {
            _ if !self.time.is_empty() => Some(&self.time),
            "day" => Some("12:00"),
            "dusk" => Some("18:00"),
            "night" => Some("22:00"),
            _ => None,
        }
    }
    /// Where the knob of a slider is, 0 to 1.
    pub fn bar(&self, bar: Bar) -> f32 {
        match bar {
            Bar::Volume => self.volume,
            Bar::Fall => self.fall / 100.,
            Bar::Radio => self.radio_volume,
            Bar::Captions => self.caption_lift,
            Bar::Lever => (self.lever_size - LEVER[0]) / (LEVER[1] - LEVER[0]),
            Bar::LeverPlace => self.lever_place,
            Bar::Pad => (self.pad_size - PAD[0]) / (PAD[1] - PAD[0]),
            Bar::Look => (self.look_speed - LOOK[0]) / (LOOK[1] - LOOK[0]),
        }
    }
    /// In whole percent. Tells whether that is new.
    pub fn slide(&mut self, bar: Bar, percent: f32) -> bool {
        let percent = percent.round().clamp(0., 100.);
        let (v, to) = match bar {
            Bar::Volume => (&mut self.volume, percent / 100.),
            Bar::Fall => (&mut self.fall, percent),
            Bar::Radio => (&mut self.radio_volume, percent / 100.),
            Bar::Captions => (&mut self.caption_lift, percent / 100.),
            // A step of the bar is more than one percent of the size, so that
            // none is lost.
            Bar::Lever => (&mut self.lever_size, (LEVER[0] + (LEVER[1] - LEVER[0]) * percent / 100.).round()),
            Bar::LeverPlace => (&mut self.lever_place, percent / 100.),
            Bar::Pad => (&mut self.pad_size, (PAD[0] + (PAD[1] - PAD[0]) * percent / 100.).round()),
            Bar::Look => (&mut self.look_speed, (LOOK[0] + (LOOK[1] - LOOK[0]) * percent / 100.).round()),
        };
        std::mem::replace(v, to) != to
    }
    /// One step faster or slower in the air. Tells whether there was one.
    pub fn pace(&mut self, faster: bool) -> bool {
        let now = self.flight_speed;
        let next = if faster { PACES.into_iter().find(|p| *p > now) } else { PACES.into_iter().rev().find(|p| *p < now) };
        self.flight_speed = next.unwrap_or(now);
        next.is_some()
    }
    /// Hold the screen upright or lying from now on.
    pub fn hold(&mut self, upright: bool) {
        self.turn = TURNS[if upright { 2 } else { 1 }].0.into();
    }
    pub fn lever(&self) -> Fit {
        Fit { size: self.lever_size / 100., place: self.lever_place, pull_power: self.pull_power }
    }
    /// The sizes of the controls as they come with the app. Tells whether
    /// that is new.
    pub fn plain_sizes(&mut self) -> bool {
        let Self { lever_size, lever_place, pad_size, .. } = Self::default();
        let before = (self.lever_size, self.lever_place, self.pad_size);
        (self.lever_size, self.lever_place, self.pad_size) = (lever_size, lever_place, pad_size);
        before != (lever_size, lever_place, pad_size)
    }
    /// It rains or snows, so that [`Self::fall`] matters.
    pub fn falls(&self) -> bool {
        matches!(&*self.weather, "rain" | "snow")
    }
    /// Orders come. Nobody has to answer what can neither be heard nor read.
    pub fn ordered(&self) -> bool {
        self.radio && (self.radio_voice || self.radio_captions)
    }
    /// How loud the radio is. None while it says nothing.
    pub fn loud(&self) -> Option<f32> {
        (self.radio && self.radio_voice).then_some(self.radio_volume)
    }
    /// Individual stones and nearby train detail. Auto adjusts the render
    /// scale at runtime. It does not change the selected quality to Low.
    pub fn near_detail(&self) -> [bool; 2] {
        let default = !self.near_detail_off_by_default && self.quality != "low";
        [self.ballast_3d.unwrap_or(default), self.detailed_trains.unwrap_or(default)]
    }
    /// `voiced` tells whether announcements can be heard.
    pub fn toggle(&mut self, t: Toggle, voiced: bool) {
        let [stones, trains] = self.near_detail();
        let v = match t {
            Toggle::Captions => self.captions.get_or_insert(!voiced),
            Toggle::Shade => self.shade.get_or_insert(true),
            Toggle::SoftShadows => self.soft_shadows.get_or_insert(self.quality != "medium"),
            Toggle::Skin => &mut self.skin,
            Toggle::FloorMirror => &mut self.floor_mirror,
            Toggle::Ballast3d => self.ballast_3d.get_or_insert(stones),
            Toggle::DetailedTrains => self.detailed_trains.get_or_insert(trains),
            Toggle::Hdr => &mut self.hdr,
            Toggle::Rays => &mut self.rays,
            Toggle::Shafts => &mut self.shafts,
            Toggle::MotionBlur => &mut self.motion_blur,
            Toggle::Interpolate => &mut self.interpolate,
            Toggle::Terrain => &mut self.terrain,
            Toggle::Roads => &mut self.roads,
            Toggle::Cars => &mut self.cars,
            Toggle::Passengers => &mut self.passengers,
            Toggle::Fps => &mut self.fps,
            Toggle::Times => &mut self.times,
            Toggle::MouseLook => &mut self.mouse_look,
            Toggle::LookFlip => &mut self.look_flip,
            Toggle::LookAlong => &mut self.look_along,
            Toggle::Assist => &mut self.assist,
            Toggle::Lefty => &mut self.lefty,
            Toggle::OldChime => &mut self.old_chime,
            Toggle::Wipers => &mut self.wipers,
            Toggle::QuietDerail => &mut self.quiet_derail,
            Toggle::Trains => &mut self.trains,
            Toggle::Radio => &mut self.radio,
            Toggle::RadioVoice => &mut self.radio_voice,
            Toggle::RadioCaptions => &mut self.radio_captions,
            Toggle::Incidents => &mut self.incidents,
            Toggle::Debug => &mut self.debug,
        };
        *v = !*v;
    }
    pub fn on(&self, voiced: bool) -> Vec<Toggle> {
        let [stones, trains] = self.near_detail();
        let all = [
            (Toggle::Shade, self.shade.unwrap_or(true)),
            (Toggle::SoftShadows, self.soft_shadows.unwrap_or(self.quality != "medium")),
            (Toggle::Skin, self.skin),
            (Toggle::FloorMirror, self.floor_mirror),
            (Toggle::Ballast3d, stones),
            (Toggle::DetailedTrains, trains),
            (Toggle::Hdr, self.hdr),
            (Toggle::Rays, self.rays),
            (Toggle::Shafts, self.shafts),
            (Toggle::MotionBlur, self.motion_blur),
            (Toggle::Interpolate, self.interpolate),
            (Toggle::Terrain, self.terrain),
            (Toggle::Roads, self.roads),
            (Toggle::Cars, self.cars),
            (Toggle::Passengers, self.passengers),
            (Toggle::Fps, self.fps),
            (Toggle::Times, self.times),
            (Toggle::MouseLook, self.mouse_look),
            (Toggle::LookFlip, self.look_flip),
            (Toggle::LookAlong, self.look_along),
            (Toggle::Assist, self.assist),
            (Toggle::Lefty, self.lefty),
            (Toggle::OldChime, self.old_chime),
            (Toggle::Wipers, self.wipers),
            (Toggle::Captions, self.captions.unwrap_or(!voiced)),
            (Toggle::QuietDerail, self.quiet_derail),
            (Toggle::Trains, self.trains),
            (Toggle::Radio, self.radio),
            (Toggle::RadioVoice, self.radio_voice),
            (Toggle::RadioCaptions, self.radio_captions),
            (Toggle::Incidents, self.incidents),
            (Toggle::Debug, self.debug),
        ];
        all.into_iter().filter(|t| t.1).map(|t| t.0).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearby_detail_survives_settings_from_before_the_two_switches() {
        let old = Prefs::read(r#"{"quality":"low","trains":false,"terrain":false,"hdr":true}"#);
        assert_eq!((old.ballast_3d, old.detailed_trains), (None, None));
        assert_eq!(old.near_detail(), [false; 2]);
        assert_eq!(old.quality, "low");
        assert!(!old.trains && !old.terrain && old.hdr);
        for stones in [false, true] {
            for trains in [false, true] {
                let p = Prefs { ballast_3d: Some(stones), detailed_trains: Some(trains), ..old.clone() };
                let saved = p.write();
                let json: serde_json::Value = serde_json::from_str(&saved).unwrap();
                assert_eq!(json["ballast3d"], stones);
                assert_eq!(json["detailedTrains"], trains);
                let mut read = Prefs::read(&saved);
                assert_eq!(read, p);
                for (key, on) in [(Toggle::Ballast3d, stones), (Toggle::DetailedTrains, trains)] {
                    assert_eq!(read.on(true).contains(&key), on);
                    read.toggle(key, true);
                    assert_eq!(read.on(false).contains(&key), !on);
                    read.toggle(key, false);
                    assert_eq!(read, p);
                }
            }
        }
    }

    #[test]
    fn device_defaults_do_not_turn_into_saved_choices() {
        for first in [Toggle::Ballast3d, Toggle::DetailedTrains] {
            let mut p = Prefs::read(r#"{"quality":"auto","nearDetailOffByDefault":true}"#);
            assert!(!p.near_detail_off_by_default);
            p.near_detail_off_by_default = true;
            assert_eq!(p.near_detail(), [false, false]);
            let untouched = p.write();
            assert!(!untouched.contains("nearDetailOffByDefault") && !untouched.contains("ballast3d") && !untouched.contains("detailedTrains"));
            assert_eq!(Prefs::read(&untouched).near_detail(), [true, true]);

            p.toggle(first, true);
            let picked = [first == Toggle::Ballast3d, first == Toggle::DetailedTrains];
            for quality in ["low", "medium", "high", "auto"] {
                p.quality = quality.into();
                p = Prefs::read(&p.write());
                p.near_detail_off_by_default = true;
                assert_eq!(p.near_detail(), picked);
                assert_eq!([p.ballast_3d, p.detailed_trains], picked.map(|v| v.then_some(true)));
                assert_eq!([Toggle::Ballast3d, Toggle::DetailedTrains].map(|t| p.on(true).contains(&t)), picked);
            }
            p.toggle(first, true);
            // The explicit off follows the player to a different device. Only
            // the untouched switch follows the new device's default.
            assert_eq!(Prefs::read(&p.write()).near_detail(), picked.map(|v| !v));
        }
    }

    #[test]
    fn nearby_detail_only_follows_quality_until_that_switch_is_touched() {
        let active = |p: &Prefs| [Toggle::Ballast3d, Toggle::DetailedTrains].map(|t| p.on(false).contains(&t));
        let mut p = Prefs::read("{}");
        assert_eq!(active(&p), [true; 2]);
        for q in ["medium", "low", "high", "auto"] {
            p.quality = q.into();
            p.volume = 0.25;
            let saved = p.write();
            assert!(!saved.contains("ballast3d") && !saved.contains("detailedTrains"));
            p = Prefs::read(&saved);
            assert_eq!(active(&p), [q != "low"; 2]);
        }
        // Explicit off and missing must stay different, even after switching to Low.
        p.toggle(Toggle::Ballast3d, true);
        assert_eq!(active(&p), [false, true]);
        p.quality = "low".into();
        p = Prefs::read(&p.write());
        assert_eq!(active(&p), [false, false]);
        assert_eq!((p.ballast_3d, p.detailed_trains), (Some(false), None));
        p.toggle(Toggle::DetailedTrains, false);
        for q in ["medium", "high", "low", "auto"] {
            p.quality = q.into();
            p = Prefs::read(&p.write());
            assert_eq!(active(&p), [false, true]);
            assert_eq!(p.volume, 0.25);
        }
        let mut other = Prefs::read(r#"{"quality":"high","detailedTrains":false}"#);
        assert_eq!(active(&other), [true, false]);
        other.quality = "low".into();
        other.toggle(Toggle::Ballast3d, false);
        assert_eq!(active(&Prefs::read(&other.write())), [true, false]);
    }

    #[test]
    fn nothing_is_smeared_until_it_is_chosen() {
        let has = |p: &Prefs| p.on(true).contains(&Toggle::MotionBlur);
        let mut p = Prefs::read(r#"{"quality":"high"}"#);
        assert!(!has(&p) && !has(&Prefs::default()));
        p.toggle(Toggle::MotionBlur, true);
        assert!(has(&Prefs::read(&p.write())));
    }
    #[test]
    fn no_picture_is_put_between_until_it_is_chosen() {
        let has = |p: &Prefs| p.on(true).contains(&Toggle::Interpolate);
        let mut p = Prefs::read(r#"{"quality":"high","motionBlur":true}"#);
        assert!(!has(&p) && !has(&Prefs::default()));
        p.toggle(Toggle::Interpolate, true);
        assert!(has(&Prefs::read(&p.write())));
    }
    #[test]
    fn effects_go_by_the_quality_until_they_are_chosen() {
        let has = |p: &Prefs| [Toggle::Shade, Toggle::SoftShadows].map(|t| p.on(true).contains(&t));
        let mut p = Prefs { quality: "medium".into(), ..Prefs::default() };
        assert_eq!(has(&p), [true, false]);
        p.toggle(Toggle::SoftShadows, true);
        assert_eq!(has(&Prefs::read(&p.write())), [true, true]);
        p.toggle(Toggle::Shade, true);
        assert_eq!(has(&p), [false, true]);
        assert_eq!(has(&Prefs::default()), [true, true]);
    }
    #[test]
    fn light_under_the_skin_is_off_until_it_is_chosen() {
        let has = |p: &Prefs| p.on(true).contains(&Toggle::Skin);
        let mut p = Prefs::read(r#"{"quality":"high"}"#);
        assert!(!has(&p) && !has(&Prefs::default()));
        p.toggle(Toggle::Skin, true);
        assert!(has(&Prefs::read(&p.write())));
    }
    #[test]
    fn floors_are_mirrored_only_once_it_is_chosen() {
        let on = |p: &Prefs| p.on(true).contains(&Toggle::FloorMirror);
        let mut p = Prefs::read(r#"{"quality":"high"}"#);
        assert!(!on(&p) && !on(&Prefs::default()));
        p.toggle(Toggle::FloorMirror, true);
        assert!(on(&Prefs::read(&p.write())));
    }
    #[test]
    fn beams_in_the_air_are_off_until_they_are_chosen() {
        let has = |p: &Prefs| p.on(true).contains(&Toggle::Shafts);
        let mut p = Prefs::read(r#"{"quality":"high","hdr":true}"#);
        assert!(!has(&p) && !has(&Prefs::default()));
        p.toggle(Toggle::Shafts, true);
        assert!(has(&Prefs::read(&p.write())));
        p.toggle(Toggle::Shafts, true);
        assert!(!has(&p));
    }
    #[test]
    fn pictures_are_not_enlarged_until_it_is_chosen() {
        assert_eq!(Prefs::default().upscale, UPSCALES[0].0);
        assert_eq!(Prefs::read(r#"{"quality":"high"}"#).upscale, "off");
        for (value, _) in UPSCALES {
            let p = Prefs { upscale: value.into(), ..Prefs::default() };
            assert_eq!(Prefs::read(&p.write()).upscale, value);
        }
    }
    #[test]
    fn rays_stay_off_until_they_are_chosen() {
        let mut p = Prefs::read("{}");
        assert!(!p.rays && !p.on(true).contains(&Toggle::Rays));
        p.toggle(Toggle::Rays, true);
        assert!(Prefs::read(&p.write()).on(true).contains(&Toggle::Rays));
    }
    #[test]
    fn keeps_the_web_format() {
        let p = Prefs::read(r#"{"muted":true,"volume":0.5,"mouseLook":true,"time":"25:00","weather":"storm","light":"dusk","new":1}"#);
        assert!(p.muted && p.mouse_look && p.terrain);
        // Off counts only if it was chosen since the mouse turns the view
        // from the start.
        assert!(Prefs::read(r#"{"mouseLook":false}"#).mouse_look);
        let mut off = Prefs::default();
        off.toggle(Toggle::MouseLook, true);
        assert!(!Prefs::read(&off.write()).mouse_look);
        assert_eq!(Prefs::read(r#"{"lookSpeed":900}"#).look_speed, 200.);
        off.slide(Bar::Look, 33.);
        assert_eq!(off.look_speed, 100.);
        assert_eq!((p.volume, &*p.time, &*p.weather, p.fixed_time()), (0.5, "", "clear", Some("18:00")));
        assert_eq!(Prefs::read(&p.write()), p);
        // Nothing is chosen until it is touched. Then that counts.
        assert!(p.captions.is_none() && !p.write().contains("captions"));
        for voiced in [false, true] {
            let mut p = p.clone();
            assert_eq!(p.on(voiced).contains(&Toggle::Captions), !voiced);
            p.toggle(Toggle::Captions, voiced);
            assert_eq!(Prefs::read(&p.write()).captions, Some(voiced));
            assert_eq!(p.on(!voiced), p.on(voiced));
        }
        // Two settings, of which none switches the other.
        let mut p = Prefs::default();
        assert!(!p.fps && !p.debug);
        p.toggle(Toggle::Debug, true);
        assert!(!p.fps && Prefs::read(&p.write()).debug);
        p.toggle(Toggle::Fps, true);
        p.toggle(Toggle::Debug, true);
        assert!(p.fps && !p.debug);
        for (stored, turn) in [("landscape", "landscape"), ("portrait", "portrait"), ("upside down", "auto")] {
            let p = Prefs::read(&format!(r#"{{"turn":"{stored}"}}"#));
            assert_eq!((&*p.turn, Prefs::read(&p.write())), (turn, p.clone()));
        }
        assert_eq!(Prefs::read("{}").turn, "auto");
        assert!(valid_time("23:59") && !valid_time("24:00") && !valid_time("1:00") && !valid_time("12:60"));
    }
    #[test]
    fn the_speed_to_fly_at_has_steps() {
        let mut p = Prefs::default();
        assert_eq!(p.flight_speed, 40.);
        assert!(p.pace(true) && p.flight_speed == 60.);
        assert!(p.pace(false) && p.pace(false) && p.flight_speed == 25.);
        while p.pace(true) {}
        assert_eq!(p.flight_speed, 470.);
        assert_eq!(Prefs::read(&p.write()).flight_speed, 470.);
        while p.pace(false) {}
        assert_eq!(p.flight_speed, 15.);
        // From another number to the next step.
        p.flight_speed = 50.;
        assert!(p.pace(false) && p.flight_speed == 40.);
        assert_eq!(Prefs::read(r#"{"flightSpeed":9000,"padSize":10}"#).flight_speed, 470.);
        assert_eq!(Prefs::read(r#"{"flightSpeed":9000,"padSize":10}"#).pad_size, 80.);
    }
}
