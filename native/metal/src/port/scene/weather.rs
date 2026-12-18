//! src/scene/weather.ts
use super::bridges::{cheongdam_roof_end, spans};
use super::materials::LightMode;
use super::way::gap_at;
use super::yeongjong::yeongjong_span;
use crate::course::Course;
use crate::js;
use crate::seoul::environment::Weather;
use crate::three::{self, *};

const DAYLIGHT_HAZE: f64 = 0xbad4e6 as f64;

struct Tint {
    sun: f64,
    ambient: f64,
    fog: f64,
    day: f64,
    dusk: f64,
    night: f64,
}
impl Tint {
    fn at(&self, day: LightMode) -> f64 {
        match day {
            LightMode::Day => self.day,
            LightMode::Dusk => self.dusk,
            LightMode::Night => self.night,
        }
    }
}
fn tints(weather: Weather) -> Option<Tint> {
    let t = |sun, ambient, fog, day: u32, dusk: u32, night: u32| {
        Some(Tint { sun, ambient, fog, day: day.into(), dusk: dusk.into(), night: night.into() })
    };
    match weather {
        Weather::Clear => None,
        Weather::Cloudy => t(0.37, 1.32, 0.00144, 0xc3cfd8, 0x7b7881, 0x202b3f),
        Weather::Rain => t(0.18, 1.14, 0.00292, 0xa9b6c1, 0x5a6171, 0x1d293e),
        Weather::Snow => t(0.24, 1.47, 0.00375, 0xd8dfe3, 0x777f91, 0x334053),
        Weather::Fog => t(0.15, 1.35, 0.0102, 0xc6cacc, 0x807d85, 0x364257),
    }
}

/// `makeField`: one quad and 18000 seeds.
fn make_field() -> BufferGeometry {
    let g = BufferGeometry::instanced();
    g.set_attribute("position", Float32BufferAttribute(&[-1., -1., 0., 1., -1., 0., 1., 1., 0., -1., 1., 0.], 3));
    g.set_index(&[0, 1, 2, 0, 2, 3]);
    let mut state = 7919u32;
    let seeds: Vec<f32> = (0..18000 * 4)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state as f64 / 4294967296.) as f32
        })
        .collect();
    g.set_attribute("seed", InstancedBufferAttribute(seeds, 4));
    g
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cover {
    pub deck: Vector4,
    pub road: Vector4,
    pub plane: Vector4,
}

// Local road sections over the two railway decks. Each band contains its
// longitudinal limits, signed centre and half-width in camera track space.
// Match the road offsets in cheongdam.rs and yeongjong.rs. Approximate
// their bends by the tangent across the 35 m precipitation radius.
/// Without a deck overhead, the plane keeps its last value.
pub fn bridge_cover(c: &Course, d: f64, y: f64, pitch: f64, out: &mut Cover) {
    out.deck = Vector4::default();
    out.road = Vector4::default();
    let (code, dir) = (c.line.code.as_str(), c.dir);
    if code != "K7" && code != "Ke" {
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
        (out.road, side) = band(100., 850., 11.7, &|m| -3.7 - 1.5 * three::smoothstep(m, 300., 800.));
        height = 7.1;
    } else {
        let length = b - a;
        (out.deck, slope) = band(0., length, 16.4, &|m| -55. * three::smoothstep(m, 3350., 4370.));
        // Only the elevated portion of the north carriageway crosses the tracks.
        (out.road, side) = band(3930., length, 5.15, &|m| 40.2 - 74. * three::smoothstep(m, 3640., 4320.));
        height = 8.5;
    }
    out.plane.set(y + height, js::tan(pitch), slope, side);
}
