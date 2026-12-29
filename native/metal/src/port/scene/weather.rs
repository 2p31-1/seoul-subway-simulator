//! src/scene/weather.ts
use super::bridges::{cheongdam_roof_end, spans};
use super::derailment::Pose;
use super::materials::{LightMode, afterglow_lost, into_night};
use super::props::{self, placing::LowRoof};
use super::verge::verge_land;
use super::way::gap_at;
use super::weather_reach::{self, Reach};
use super::world::lighting::Lighting;
use super::world::view::{Body, Mode, View};
use super::yeongjong::yeongjong_span;
use crate::course::Course;
use crate::js::{self, PI};
use crate::drive::fall::Fall;
use crate::lines::mix;
use crate::material::{Mat, Surfaces, WEB_LOOK, mat};
use crate::seoul::environment::Weather;
use crate::geom::{Color, Quaternion, Vector3, Vector4, rgb, v3};
use std::sync::LazyLock;

/// `T.MathUtils.smoothstep(x, min, max)`.
fn ease(x: f64, min: f64, max: f64) -> f64 {
    if x <= min {
        return 0.;
    }
    if x >= max {
        return 1.;
    }
    let x = (x - min) / (max - min);
    x * x * (3. - 2. * x)
}

struct Mood {
    sun: f64,
    ambient: f64,
    fog: f64,
    day: Color,
    dusk: Color,
    night: Color,
}
struct Palette {
    haze: Color,
    flake: Color,
    drop: Color,
    /// In the order of `Weather`, without clear.
    moods: [Mood; 4],
}
static PALETTE: LazyLock<Palette> = LazyLock::new(|| {
    let hex = |c: u32| *Color::default().set_hex(c.into());
    let mood = |sun, ambient, fog, day, dusk, night| Mood { sun, ambient, fog, day: hex(day), dusk: hex(dusk), night: hex(night) };
    Palette {
        haze: hex(0xbad4e6),
        flake: hex(0xecf4ff),
        drop: hex(0xa6bdcf),
        moods: [
            mood(0.37, 1.32, 0.00144, 0xc3cfd8, 0x7b7881, 0x202b3f),
            mood(0.18, 1.14, 0.00292, 0xa9b6c1, 0x5a6171, 0x1d293e),
            mood(0.24, 1.47, 0.00375, 0xd8dfe3, 0x777f91, 0x334053),
            mood(0.15, 1.35, 0.0102, 0xc6cacc, 0x807d85, 0x364257),
        ],
    }
});

/// 해가 진 저녁의 구름이 낮의 몇 배로 보이는지. 맑은 날은 없다.
pub fn clouds_at_dusk(weather: Weather) -> Option<Color> {
    let mood = &PALETTE.moods[(weather as usize).checked_sub(1)?];
    let (day, dusk) = (mood.day, mood.dusk);
    Some(rgb(dusk.r / day.r, dusk.g / day.g, dusk.b / day.b))
}

/// 구름이 뒤의 맑은 하늘을 가리는 몫. 흐린 저녁에는 해가 진 쪽만 노을이 비쳐 분홍이 되므로 다 가린다.
fn thickness(weather: Weather, day: LightMode) -> f64 {
    match weather {
        Weather::Cloudy if WEB_LOOK || day != LightMode::Dusk => 0.89,
        _ => 1.,
    }
}

/// Particles in the field, and how many of them snow uses.
pub const DROPS: usize = 18000;
pub const FLAKES: usize = 14500;
/// At the usual strength. The heaviest rain and snow take this many times as
/// many.
pub const THICK: f64 = 2.4;
pub const SEEDS: usize = (DROPS as f64 * THICK) as usize;
/// `makeField`: the per-instance `seed`. The shape is the quad from -1 to 1.
pub fn field_seeds() -> Vec<[f32; 4]> {
    let mut state = 7919u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state as f64 / 4294967296.) as f32
    };
    (0..SEEDS).map(|_| std::array::from_fn(|_| next())).collect()
}

/// Wet and snowy ground: the share of cover each surface takes. The flag is
/// the variant with vertex colours. Terrain skins take `TERRAIN_COVER`.
pub const GROUND_COVER: [(Mat, bool, f64); 5] = [
    (mat("track-ballast"), true, 0.81),
    (mat("ballast"), true, 0.79),
    (Mat::SLEEPER, false, 0.66),
    (Mat::STONE, false, 0.7),
    (Mat::STONE, true, 0.7),
];
/// Beyond what the web covers: paved ground, platforms under the sky, roofs
/// and trees. The last pair scales the rain and the snow. Roads have puddles of
/// their own, and traffic keeps most of the snow off them.
const OPEN_COVER: [(Mat, bool, f64, [f64; 2]); 42] = [
    (mat("Sidewalk pavers"), false, 0.62, [1., 0.9]),
    (mat("Sidewalk pavers"), true, 0.62, [1., 0.9]),
    (mat("paving-open"), false, 0.6, [1., 0.8]),
    (mat("paving-open"), true, 0.6, [1., 0.8]),
    (super::platform_finish::WORN_PAVING, false, 0.6, [1., 0.8]),
    (super::platform_finish::WORN_PAVING, true, 0.6, [1., 0.8]),
    // Tactile paving of the platforms, faint under thin snow in photographs 42261 and 42262.
    (super::open_concrete::BUMPS, true, 0.6, [1., 0.8]),
    (super::open_concrete::RIBS, true, 0.6, [1., 0.8]),
    (super::open_concrete::STUDS, true, 0.6, [1., 0.8]),
    (mat("Street paving"), false, 0.5, [0., 0.55]),
    (mat("Street markings"), false, 0.5, [0., 0.4]),
    (mat("Seoul buildings day"), false, 0.7, [1., 1.2]),
    (mat("Seoul buildings dusk"), false, 0.7, [1., 1.2]),
    (mat("Seoul buildings night"), false, 0.7, [1., 1.2]),
    // Snow only dusts the pines and hedges in photos 27467, 27468 and 19985.
    (mat("Seoul foliage"), false, 0.55, [0.6, 0.5]),
    (super::avenue_trees::LEAVES, false, 0.55, [0.6, 0.5]),
    (super::avenue_trees::NEEDLES, false, 0.55, [0.6, 0.5]),
    (super::avenue_trees::WOOD, false, 0.55, [0.8, 0.35]),
    (super::avenue_trees::TWIGS, false, 0.55, [0.8, 0.35]),
    (mat("turf-stone"), true, 0.7, [1., 1.]),
    (mat("turf-stone"), false, 0.7, [1., 1.]),
    (mat("turf-rubber"), false, 0.7, [1., 1.]),
    (mat("turf-base"), true, 0.7, [1., 1.]),
    (mat("turf-base"), false, 0.7, [1., 0.6]),
    (mat("turf-bed"), true, 0.7, [1., 1.]),
    // The slopes of the banks and cuttings.
    (mat("rail-bank"), true, 0.7, [1., 1.]),
    (super::loop_bed::DRY_SOIL, true, 0.7, [1., 1.]),
    // Creepers over banks, and the lip of those over walls. Little stays on a steep face.
    (mat("creeper"), true, 0.7, [1., 1.]),
    (mat("Gyeongwon ivy"), true, 0.55, [0.6, 0.5]),
    (mat("turf-cement"), true, 0.7, [1., 1.]),
    (mat("rail-bank"), false, 0.7, [1., 1.]),
    (mat("yard-ballast"), false, 0.8, [1., 1.]),
    (mat("blade"), false, 0.55, [0.6, 0.7]),
    (mat("depot grass"), false, 0.7, [1., 1.]),
    // Above 0.75 no puddles stand on them.
    (super::open_concrete::OPEN, true, 0.76, [1., 1.]),
    // White all over in photographs 42265, 42270 and 46998.
    (super::open_concrete::ROOF, true, 0.95, [1., 1.]),
    (super::open_concrete::DECK, true, 0.95, [1., 1.]),
    // Props.
    (props::form::MATTE, false, 0.76, [1., 1.]),
    (props::form::GLOSSY, false, 0.76, [1., 1.]),
    (props::form::METAL, false, 0.76, [1., 1.]),
    (props::weathered::OPEN, false, 0.76, [1., 1.]),
    (mat("Town lawn"), false, 0.7, [1., 1.]),
];
pub const TERRAIN_COVER: f64 = 0.68;

/// How much water or snow lies under the open sky for the strength of the fall.
/// Up to 1 more of the ground gets wet or white. Beyond it water stands higher
/// and the snow closes over what still shows. An estimate.
pub fn lying(strength: f64) -> f64 {
    if strength > 0. { js::min(2., 0.3 + 0.7 * strength) } else { 0. }
}

/// Water on the roads under the open sky.
pub fn rain(prefs: &crate::seoul::environment::Preferences) -> f64 {
    match prefs.weather {
        Weather::Rain => lying(Fall { weather: Weather::Rain, amount: prefs.fall }.strength()),
        _ => 0.,
    }
}

/// How far precipitation reaches behind and ahead before a tunnel mouth.
pub fn weather_opening(course: &Course, d: f64) -> [f64; 2] {
    if course.tunnel(d) {
        return [0., 0.];
    }
    let limit = |sign: f64| {
        let mut k = 2.;
        while k <= 38. {
            if course.tunnel(d + k * sign) {
                return (k - 1.) * sign;
            }
            k += 2.;
        }
        40. * sign
    };
    [limit(-1.), limit(1.)]
}

/// `deck`, `carriageway` and `deckPlane`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    pub deck: Vector4,
    pub road: Vector4,
    pub plane: Vector4,
}
impl Default for Cover {
    fn default() -> Self {
        let none = Vector4::new(0., 0., 0., 1.);
        Self { deck: none, road: none, plane: none }
    }
}

// Local road sections over the two railway decks. Each band contains its
// longitudinal limits, signed centre and half-width in camera track space.
// Match the road offsets in cheongdam.rs and yeongjong.rs. Approximate
// their bends by the tangent across the 35 m precipitation radius.
/// Without a deck overhead, the plane keeps its last value.
pub fn bridge_cover(c: &Course, d: f64, y: f64, pitch: f64, out: &mut Cover) {
    out.deck = Vector4::new(0., 0., 0., 0.);
    out.road = Vector4::new(0., 0., 0., 0.);
    let (code, dir) = (c.line.code.as_str(), c.dir);
    if code != "K7" && code != "Ke" {
        let p = c.frame(d);
        // The two bands are free here.
        if let Some(ground) = verge_land(c).as_ref().and_then(|land| land.ground.as_ref()).filter(|_| !WEB_LOOK) {
            low_cover([p.x, p.z, p.dx, p.dz], &props::placing::low_roofs(c, p.x, p.z), ground, out);
        }
        return;
    }
    let span = if code == "Ke" { yeongjong_span(c).map(|s| (s.a, s.b)) } else { spans(c).first().map(|s| (s.a, s.b)) };
    let Some((a, b)) = span else { return };
    if d < a - 100. || d > b + 100. {
        return;
    }
    let start = if dir == 1. { a } else { b };
    let t = (d - start) * dir;
    let (sign, mid) = (c.layout_sign(d), gap_at(c, d) * 0.5);
    let band = |a: f64, b: f64, w: f64, offset: &dyn Fn(f64) -> f64| {
        let (lo, hi) = ((a - t) * dir, (b - t) * dir);
        let v = Vector4::new(js::min(lo, hi), js::max(lo, hi), sign * (mid + dir * offset(t)), w);
        (v, sign * (offset(t + 1.) - offset(t - 1.)) * 0.5)
    };
    let (slope, side, height);
    if code == "K7" {
        let end = (cheongdam_roof_end(c, a, b) - start) * dir;
        (out.deck, slope) = band(0., end, 5.6, &|_| 0.);
        (out.road, side) = band(100., 850., 11.7, &|m| -3.7 - 1.5 * ease(m, 300., 800.));
        height = 7.1;
    } else {
        let length = b - a;
        (out.deck, slope) = band(0., length, 16.4, &|m| -55. * ease(m, 3350., 4370.));
        // Only the elevated portion of the north carriageway crosses the tracks.
        (out.road, side) = band(3930., length, 5.15, &|m| 40.2 - 74. * ease(m, 3640., 4320.));
        height = 8.5;
    }
    out.plane.set(y + height, js::tan(pitch), slope, side);
}

/// The bands of `Cover` for one or two small roofs beside the track, in the
/// space of the shader: from `track`, a point and the way ahead. A roof across
/// the track is taken by its depth. Oblique ones are cut off square to the track.
fn low_cover(track: [f64; 4], roofs: &[LowRoof], ground: impl Fn(f64, f64) -> f64, out: &mut Cover) {
    // Above the ground, and below every pane, on which the snow stays.
    const UNDER: f64 = 1.2;
    let [x, z, dx, dz] = track;
    let turned = |[u, v]: [f64; 2]| [u * dx + v * dz, v * dx - u * dz];
    let mut first = None;
    for roof in roofs {
        let [along, beside] = turned([roof.at[0] - x, roof.at[1] - z]);
        let (row, deep) = (turned(roof.right), turned(roof.front));
        let ([ahead, aside], long, wide) =
            if js::abs(row[0]) >= js::abs(deep[0]) { (row, roof.half[0], roof.half[1]) } else { (deep, roof.half[1], roof.half[0]) };
        let (slope, reach) = (aside / ahead, long * js::abs(ahead));
        let band = Vector4::new(along - reach, along + reach, beside - along * slope, wide / js::abs(ahead));
        let level = ground(roof.at[0], roof.at[1]) + UNDER;
        match first {
            None => {
                first = Some(level);
                out.deck = band;
                out.plane.set(level, 0., slope, 0.);
            }
            // Both share the plane.
            Some(other) if js::abs(level - other) < 0.6 => {
                out.road = band;
                out.plane.w = slope;
            }
            _ => {}
        }
    }
}

/// The cloud dome around the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clouds {
    pub horizon: Color,
    pub cover: f64,
    pub texture: f64,
}
/// The particle field. Names follow the uniforms of the web shader.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    pub snow: bool,
    pub color: Color,
    pub amount: f64,
    /// Particles against the usual strength, up to `THICK`.
    pub dense: f64,
    pub speed: f64,
    pub roof_y: f64,
    /// Track position and direction at the eye: x, z, dx, dz.
    pub track: [f64; 4],
    /// Along the track between which the sky is open.
    pub opening: [f64; 2],
    pub platform: [f64; 3],
    /// Open sky between the roofs there (stations/roof_sky.rs).
    pub sky: [[f64; 4]; 3],
    pub half_coach: [f64; 2],
    /// Origin and direction of each coach: x, z, dx, dz.
    pub coaches: [[f64; 4]; 12],
    pub car_count: usize,
}
impl Field {
    /// How many of the seeds to draw.
    pub fn count(&self) -> usize {
        ((if self.snow { FLAKES } else { DROPS }) as f64 * self.dense) as usize
    }
}
/// Rain on the windows: a unit quad placed on the side nearest the gaze.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beads {
    pub position: Vector3,
    pub rotation: Quaternion,
    pub size: [f64; 2],
    pub amount: f64,
}
/// The shaders of all three also read `seconds`, which is the time elapsed
/// in the simulation; the renderer passes it on with the frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeatherEffects {
    pub clouds: Option<Clouds>,
    pub field: Option<Field>,
    pub beads: Option<Beads>,
    /// `deck`, `carriageway` and `deckPlane`, shared with wet ground.
    pub cover: Cover,
    /// Rain and snow on the ground. Both 0 when dry.
    pub ground: [f64; 2],
    /// Where the ground stays dry (weather_reach.rs).
    pub reach: Reach,
}

/// What a frame brings besides the lighting.
#[derive(Clone, Copy)]
pub struct WeatherFrame<'a> {
    pub course: &'a Course,
    pub view: &'a View,
    pub body: &'a Body,
    pub speed: f64,
    pub doors: f64,
    pub weather: Weather,
    /// How hard it rains or snows, 0 to 100.
    pub fall: f64,
    pub day: LightMode,
}

/// The last values given to the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundCover {
    precipitation: [f64; 2],
    track: [f64; 4],
    reach: Reach,
    cover: Cover,
}
impl WeatherEffects {
    /// 구름과 비의 색을 `other`의 때로 `share`만큼 옮긴다. 나머지는 때와 상관없다. `part`는 구름이
    /// 해가 진 하늘의 색을 따르는 몫이다(`into_night`). 밤으로 갈 때 구름은 뒤의 노을이 사라진 만큼만 열린다.
    pub fn turn_to(&mut self, other: &Self, share: f64, part: f64) {
        if let (Some(a), Some(b)) = (&mut self.clouds, &other.clouds) {
            a.horizon = into_night(a.horizon, b.horizon, share, part);
            a.cover = mix(a.cover, b.cover, mix(share, afterglow_lost(share)[0], part));
        }
        if let (Some(a), Some(b)) = (&mut self.field, &other.field) {
            a.color.lerp(b.color, share);
        }
    }
    /// Give the outdoor materials what their shaders need for wetness and
    /// snow. They take part from the first rain on, and are dry without it.
    /// `last` is the result for the frame before.
    pub fn cover_ground(&self, kit: &Surfaces, skins: impl Iterator<Item = Mat>, last: Option<GroundCover>) -> Option<GroundCover> {
        let wet = self.ground != [0., 0.];
        let now = match (&self.field, last) {
            (Some(f), _) => GroundCover { precipitation: self.ground, track: f.track, reach: self.reach, cover: self.cover },
            // The ground before the mouth, from deep in a tunnel.
            (None, _) if wet => GroundCover { precipitation: self.ground, track: self.reach.rails, reach: self.reach, cover: self.cover },
            (None, Some(last)) => GroundCover { precipitation: [0., 0.], ..last },
            (None, None) => return None,
        };
        let vector = |v: Vector4| vec![v.x, v.y, v.z, v.w];
        let plain = |(key, copy, weight)| (key, copy, weight, [1., 1.]);
        let more = super::clipped_leaves::COVER.into_iter().chain(super::open_concrete::COVER).chain(super::ballast::COVER);
        let open = OPEN_COVER.into_iter().chain(more).filter(|_| !WEB_LOOK);
        let skins = skins.map(|key| plain((key, false, TERRAIN_COVER)));
        for (key, copy, weight, [rain, snow]) in GROUND_COVER.into_iter().map(plain).chain(open).chain(skins) {
            if !kit.has(key) {
                continue;
            }
            let part = if copy { kit.vertex_material(key) } else { kit.material(key) }.weather.is_some();
            if part && last == Some(now) || !part && self.field.is_none() && !wet {
                continue;
            }
            kit.edit(key, copy, |m| {
                m.weather = Some(weight);
                m.set_param("precipitation", vec![now.precipitation[0] * rain, now.precipitation[1] * snow]);
                m.set_param("coverTrack", now.track.to_vec());
                let reach = if key == super::open_concrete::ROOF || key == super::open_concrete::DECK { now.reach.above() } else { now.reach };
                reach.give(m);
                m.set_param("deck", vector(now.cover.deck));
                m.set_param("carriageway", vector(now.cover.road));
                m.set_param("deckPlane", vector(now.cover.plane));
            });
        }
        Some(now)
    }
    /// `light` has just been set for clear weather and is changed here.
    pub fn update(&mut self, frame: &WeatherFrame, light: &mut Lighting) {
        let WeatherFrame { course, view, body, weather, day, .. } = *frame;
        let palette = &*PALETTE;
        let (mode, d) = (view.mode, view.eye_distance);
        let (outside, station) = (light.outside, light.station);
        self.clouds = None;
        self.field = None;
        self.beads = None;
        self.ground = [0., 0.];
        let flying = mode == Mode::Drone || mode == Mode::Free;
        let under = !flying && weather_reach::within(course, d);
        if outside <= 0. && !under || under && WEB_LOOK {
            return;
        }
        // The light of a tunnel stays as it is.
        let outside = if under { 0. } else { outside };
        // The base illumination is restored each frame. Increase the
        // sky contribution in daylight, keeping the cab instruments emissive
        // and allowing the existing portal adaptation to finish gradually.
        // 저녁에는 남은 낮의 몫만큼만 한다.
        let part = match day {
            LightMode::Day => 1.,
            LightMode::Dusk => light.left,
            LightMode::Night => 0.,
        };
        if part > 0. {
            let open = ease(outside, 0.5, 1.) * part;
            light.ambient.intensity *= 1. + 0.38 * open;
            light.sun.intensity *= 1. + 0.14 * open;
            light.reflection_intensity *= 1. + 0.21 * open;
            light.backdrop_intensity *= 1. + 0.9 * open;
            if weather == Weather::Clear && day == LightMode::Dusk {
                // 노을의 색은 두고 밝기만 낮의 안개에 맞춘다.
                let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
                let more = bright(palette.haze) / bright(light.fog.color);
                light.fog.color.multiply_scalar(mix(1., more, open));
            } else if weather == Weather::Clear {
                light.fog.color.lerp(palette.haze, open);
                light.fog.density += open * js::max(0., 0.00104 - light.fog.density);
            }
        }
        if weather == Weather::Clear {
            return;
        }
        let mood = &palette.moods[weather as usize - 1];
        let tint = match day {
            LightMode::Day => mood.day,
            LightMode::Dusk => *mood.dusk.clone().lerp(mood.day, light.left),
            LightMode::Night => mood.night,
        };
        // The sky and the haze beyond a mouth are cloudy from inside as well.
        let ray = if flying { f64::INFINITY } else { weather_reach::before(course, d) };
        weather_reach::cloud(light, ray, tint);
        let hazy = if ray < 0. && ray > -28. { light.outside } else { outside };
        // So is the sun that comes in there.
        let sunlight = hazy * (1. - 0.48 * station);
        light.sun.intensity *= 1. - sunlight * (1. - mood.sun);
        light.sun.color.lerp(tint, sunlight * 0.15);
        // Overcast light is flat, but a camera still stretches it.
        light.contrast *= 1. - 0.6 * sunlight * (1. - mood.sun);
        light.ambient.intensity *= 1. + sunlight * (mood.ambient - 1.);
        light.reflection_intensity *= 1. - 0.16 * sunlight;
        if let Some(open) = &mut light.open {
            open.intensity *= 1. - 0.16 * sunlight;
            open.glow.multiply_scalar(1. + sunlight * (mood.ambient - 1.));
        }
        light.fog.color.lerp(tint, hazy);
        // How far one sees depends on how thick it falls.
        let strength = Fall { weather, amount: frame.fall }.strength();
        let falling = matches!(weather, Weather::Rain | Weather::Snow);
        // The heaviest leaves 200 to 300 m.
        let fog = if falling { js::max(palette.moods[0].fog, mood.fog * js::pow(strength, 1.2)) } else { mood.fog };
        light.fog.density += hazy * js::max(0., fog - light.fog.density);
        self.clouds = Some(Clouds {
            horizon: tint,
            cover: outside * weather_reach::closed(ray, thickness(weather, day)),
            texture: match weather {
                Weather::Fog => 0.16,
                Weather::Cloudy => 1.,
                _ => 0.65,
            },
        });
        if under {
            self.clouds = None;
        }
        if !falling || strength == 0. {
            return;
        }
        self.reach = weather_reach::reach(course, d, under);
        if !self.reach.open() {
            return;
        }
        let air = if flying { outside } else { weather_reach::air(course, d, outside) };
        let snow = weather == Weather::Snow;
        let (p, st) = (course.frame(d), course.nearest(d));
        bridge_cover(course, d, p.y, p.pitch, &mut self.cover);
        let lies = air * lying(strength);
        self.ground = if snow { [0., lies] } else { [lies, 0.] };
        let cars = &view.coaches[..view.coaches.len().min(12)];
        let eye = view.eye.position;
        let mut coaches = [[0., 0., 0., 1.]; 12];
        let (mut closest, mut range) = (view.coaches[0], f64::INFINITY);
        for (car, slot) in cars.iter().zip(&mut coaches) {
            let v = *v3(0., 0., -1.).apply_quaternion(car.rotation);
            *slot = [car.position.x, car.position.z, v.x, v.z];
            let r = car.position.distance_to_squared(eye);
            if r < range {
                range = r;
                closest = *car;
            }
        }
        let shade = match day {
            LightMode::Night => 0.48,
            LightMode::Dusk => mix(0.72, 1.4, light.left),
            LightMode::Day => 1.4,
        };
        let opening = if flying { Some(weather_opening(course, d)) } else { weather_reach::flakes(course, d) };
        let Some(opening) = opening else { return };
        let roofs = super::stations::roof_sky::roofs(course, st, d);
        self.field = Some(Field {
            snow,
            color: *if snow { palette.flake } else { palette.drop }.multiply_scalar(shade),
            amount: air * js::min(1.6, js::max(1., strength)),
            dense: js::min(THICK, js::pow(strength, 1.4)),
            speed: frame.speed,
            roof_y: p.y + body.height,
            track: [p.x, p.z, p.dx, p.dz],
            opening,
            platform: roofs.shelter,
            sky: roofs.sky,
            half_coach: [body.length * 0.5 + 0.28, body.width * 0.5 + 0.154],
            coaches,
            car_count: cars.len(),
        });
        // The windows stay wet beside a canopy.
        let station = if roofs.wet_track() { 0. } else { station };
        if flying || under || snow || station > 0.98 || matches!(mode, Mode::Exterior | Mode::Front) {
            return;
        }
        let sheltered = |band: Vector4| band.x <= 0. && band.y >= 0. && band.z.abs() < band.w;
        if sheltered(self.cover.deck) || sheltered(self.cover.road) {
            return;
        }
        self.beads = Some(beads(closest, view, body, js::min(1., 0.4 + 0.6 * strength) * outside * (1. - station) * if mode == Mode::Cab { 1. } else { 1. - frame.doors }));
    }
}
fn beads(car: Pose, view: &View, body: &Body, amount: f64) -> Beads {
    let cab = view.mode == Mode::Cab;
    let size = if cab { [body.width * 0.86, 1.23] } else { [body.length - 0.92, 1.08] };
    let right = *v3(1., 0., 0.).apply_quaternion(car.rotation);
    let side = if view.eye.direction().dot(right) >= 0. { 1. } else { -1. };
    let mut position = v3(
        if cab { 0. } else { side * (body.width * 0.5 + 0.064) },
        body.floor + 1.39,
        if cab { -body.length * 0.5 - 0.095 } else { 0. },
    );
    position.apply_quaternion(car.rotation).add(car.position);
    let mut rotation = car.rotation;
    if !cab {
        rotation.multiply(*Quaternion::default().set_from_axis_angle(v3(0., 1., 0.), PI * 0.5));
    }
    Beads { position, rotation, size, amount }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::materials::{lighting_mode, sky_turn};
    use crate::seoul::environment::Preferences;

    /// 흐린 저녁의 구름은 노을을 비치지 않고, 정오와 22시에는 전과 같이 뒤의 하늘을 조금 비친다. 그 사이는 튀지 않는다.
    #[test]
    fn closed_clouds_hide_the_sunset() {
        if WEB_LOOK {
            return;
        }
        let under = |weather, day| {
            let clouds = Clouds { horizon: rgb(0.2, 0.2, 0.2), cover: thickness(weather, day), texture: 1. };
            WeatherEffects { clouds: Some(clouds), ..WeatherEffects::default() }
        };
        // 구름의 몫과, 뒤의 하늘에 든 노을의 몫.
        let at = |weather, time: f64| {
            let Some(t) = sky_turn(None, time) else {
                let day = lighting_mode(None, time);
                return (under(weather, day).clouds.unwrap().cover, if day == LightMode::Dusk { 1. } else { 0. });
            };
            let (mut now, night) = (under(weather, t.from), t.to == LightMode::Night);
            now.turn_to(&under(weather, t.to), t.share, if night { 1. } else { 0. });
            (now.clouds.unwrap().cover, if night { 1. - afterglow_lost(t.share)[0] } else { t.share })
        };
        // 2026년 3월 20일, 6월 15일, 12월 15일 0시(한국 표준시).
        for midnight in [1773932400000., 1781449200000., 1797260400000.] {
            for weather in [Weather::Cloudy, Weather::Rain, Weather::Snow, Weather::Fog] {
                let ends = if weather == Weather::Cloudy { 0.89 } else { 1. };
                let (mut last, mut most) = (at(weather, midnight + 43200e3).0, 0.);
                assert_eq!(last, ends, "{weather:?}");
                for i in 1..=7200 {
                    let (cover, glow) = at(weather, midnight + 43200e3 + 5000. * f64::from(i));
                    assert!(js::abs(cover - last) < 0.004, "{midnight} {weather:?} {i}: {last} {cover}");
                    assert!((1. - cover) * glow < 0.028, "{midnight} {weather:?} {i}: {cover} {glow}");
                    last = cover;
                    most = js::max(most, cover);
                }
                assert!(js::abs(last - ends) < 1e-12 && most == 1., "{weather:?}: {last} {most}");
            }
        }
    }

    /// `belowRoad` of cover-head.glsl.
    fn below(cover: &Cover, [x, z, dx, dz]: [f64; 4], [u, y, v]: [f64; 3]) -> bool {
        let (u, v) = (u - x, v - z);
        let (along, lateral) = (u * dx + v * dz, v * dx - u * dz);
        let within = |b: Vector4, slope: f64| along >= b.x && along <= b.y && js::abs(lateral - b.z - along * slope) < b.w;
        cover.deck.w != 0.
            && y <= cover.plane.x + along * cover.plane.y
            && (within(cover.deck, cover.plane.z) || within(cover.road, cover.plane.w))
    }
    #[test]
    fn small_roofs_keep_their_ground_dry() {
        // The way ahead, from 60 m before two roofs to 60 m behind them.
        for (turn, step) in [(0., -60.), (0.3, -8.), (2., 0.), (3.4, 5.), (5.1, 60.)] {
            let (s, c) = js::sin_cos(turn);
            let track = [1000. - c * step, -2000. - s * step, c, s];
            // Along the track, across it and 10 degrees off it.
            for off in [0., PI / 2., PI, 0.17] {
                let (rs, rc) = js::sin_cos(turn + off);
                let roof = |at: [f64; 2]| LowRoof { at, right: [rc, rs], front: [-rs, rc], half: [5.55, 0.8] };
                let roofs = [roof([1000. + 12. * s, -2000. - 12. * c]), roof([1000. + 30. * s, -2000. - 30. * c])];
                let mut cover = Cover { deck: Vector4::new(0., 0., 0., 0.), road: Vector4::new(0., 0., 0., 0.), ..Cover::default() };
                low_cover(track, &roofs, |_, _| 20., &mut cover);
                for r in &roofs {
                    let at = |u: f64, y: f64, v: f64| [r.at[0] + u * rc - v * rs, y, r.at[1] + u * rs + v * rc];
                    for (u, v) in [(0., 0.), (5.2, 0.), (-5.2, 0.), (0., 0.7), (0., -0.7), (5.2, 0.6), (-5.2, -0.6)] {
                        assert!(below(&cover, track, at(u, 20., v)), "{turn} {step} {off} {u} {v}");
                        // Not the snow on the panes.
                        assert!(!below(&cover, track, at(u, 21.4, v)));
                    }
                    for (u, v) in [(6., 0.), (-6., 0.), (0., 1.), (0., -1.)] {
                        assert!(!below(&cover, track, at(u, 20., v)), "{turn} {step} {off} {u} {v}");
                    }
                }
            }
        }
        // A roof on much lower ground is left out, as both share a height.
        let roof = |x: f64| LowRoof { at: [x, 0.], right: [0., 1.], front: [1., 0.], half: [3.7, 0.8] };
        let mut cover = Cover { deck: Vector4::new(0., 0., 0., 0.), road: Vector4::new(0., 0., 0., 0.), ..Cover::default() };
        low_cover([0., 0., 0., -1.], &[roof(10.), roof(20.)], |x, _| -x, &mut cover);
        assert!(cover.deck.w > 0. && cover.road.w == 0.);
    }

    #[test]
    fn more_falls_and_more_lies() {
        let at = |weather, fall| rain(&Preferences { weather, fall, ..Preferences::default() });
        let wet: Vec<f64> = (0..=100).map(|i| at(Weather::Rain, f64::from(i))).collect();
        assert_eq!((wet[0], wet[crate::drive::fall::USUAL as usize]), (0., 1.));
        assert!(wet.windows(2).all(|w| w[1] >= w[0]) && wet[90] > wet[40] && wet[100] <= 2., "{wet:?}");
        for weather in [Weather::Clear, Weather::Cloudy, Weather::Snow, Weather::Fog] {
            assert_eq!(at(weather, 90.), 0.);
        }
    }
}
