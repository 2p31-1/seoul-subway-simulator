//! src/scene/airport-stations.ts
use crate::course::Platform;
use crate::geom::{Color, color, rgb};
use crate::js;
use crate::material::{Mat, Material, Surfaces, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::materials::{LightMode, Turn, afterglow_lost, into_night};
use crate::scene::open_station::{Apron, Bench};
use crate::scene::signs::Signs;
use crate::scene::platform_details::platform_details;
use crate::scene::station_survey::{station_survey, Lights};
use crate::scene::weather::clouds_at_dusk;
use crate::seoul::environment::Weather;

const TRIM: u32 = 0x959fa3;
const PALE: u32 = 0xe3e5e3;
const SILVER: u32 = 0xbcc4c8;
const INK: u32 = 0x262e38;

pub const DAYLIGHT: Mat = mat("arex-skylight");
/// 정오의 천창.
const NOON: u32 = 0xc5e7ff;
/// 등의 재질이던 천창. 정점 색이 낮을 희게 태울 만큼 밝아, 밤에는 그 배수만큼 하늘을 낮춘다.
const BRIGHT: [(Mat, Mat, &str, f64); 2] = [
    (Mat::LAMP, mat("lamp-skylight"), "lamp-skylight", 3.75),
    (Mat::STRIP, mat("strip-skylight"), "strip-skylight", 1.85),
];

/// 천창에 비친 하늘. `turn`은 하늘이 넘어가는 중(`sky_turn`)이고 `left`는 저녁에 남은 낮의 몫이다. 낮과 밤은 정한 색
/// 그대로이고, 그 사이는 강물처럼 하늘을 따른다. 사이의 색은 추정이다.
fn pane_sky(mode: LightMode, turn: Option<Turn>, left: f64, weather: Weather) -> Color {
    let day = color(NOON);
    let tone = |mode| match mode {
        LightMode::Day => day,
        LightMode::Dusk => {
            let mut own = match clouds_at_dusk(weather) {
                _ if WEB_LOOK => color(0xffc7a1),
                // 맑은 저녁에도 머리 위는 파랗고 노을은 지평선 가까이에 모인다. 색은 저녁 하늘의 그림에서 높이 45도
                // 위를 쟀고, 밝기는 낮의 0.85배다. 같은 데서 잰 하늘은 0.82배다.
                None => color(0xbad4fd),
                // 흐린 날은 구름이 낮보다 어두워진 만큼 어둡다.
                Some(dim) => {
                    let mut own = day;
                    *own.multiply(dim)
                }
            };
            if left > 0. {
                own.lerp(day, left);
            }
            own
        }
        LightMode::Night => color(0x27374e),
    };
    let Some(t) = turn else { return tone(mode) };
    let mut from = tone(t.from);
    if t.to != LightMode::Night {
        return into_night(from, tone(t.to), t.share, 0.);
    }
    // 머리 위의 하늘은 지평선보다 먼저 제 색을 잃는다.
    let grey = 0.2126 * from.r + 0.7152 * from.g + 0.0722 * from.b;
    from.lerp(rgb(grey, grey, grey), afterglow_lost(t.share)[1]);
    into_night(from, tone(t.to), t.share, 1.)
}
/// 등의 재질 `key`에 `own`을 칠해 밝히던 천창과 창을 하늘을 따르게 할 때의 재질과 정점 색. 낮에는 전과 똑같이
/// 보인다. 밤의 밝기는 다른 천창처럼 낮과의 비율로 정한 추정이다.
pub fn sky_pane(kit: &Surfaces, key: Mat, own: u32) -> (Mat, Color) {
    let mut own = color(own);
    if WEB_LOOK {
        return (key, own);
    }
    let (pane, name) = BRIGHT.iter().find(|b| b.0 == key).map_or((DAYLIGHT, "arex-skylight"), |b| (b.1, b.2));
    if !kit.has(pane) {
        kit.set(name, Material { color: color(NOON), ..Material::basic() });
    }
    let (lamp, noon) = (kit.material(key).color, color(NOON));
    own.multiply(rgb(lamp.r / noon.r, lamp.g / noon.g, lamp.b / noon.b));
    (pane, own)
}
pub fn airport_light(kit: &Surfaces, mode: LightMode, turn: Option<Turn>, left: f64, weather: Weather) {
    let panes = [(DAYLIGHT, 1.)].into_iter().chain(BRIGHT.iter().map(|b| (b.1, b.3)));
    for (pane, gain) in panes.filter(|p| kit.has(p.0)) {
        let mut sky = pane_sky(mode, turn, left, weather);
        if gain != 1. {
            let light = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
            let k = 1. / gain + (1. - 1. / gain) * js::min(1., light(sky) / light(color(NOON)));
            sky.multiply(rgb(k, k, k));
        }
        // Called for every frame. An edit would upload the material again.
        if kit.material(pane).color != sky {
            kit.edit(pane, false, |m| m.color = sky);
        }
        // 색이 정점에 있는 천창(월곶, 대합실의 둥근 지붕 따위)은 재질의 사본을 쓴다.
        if !WEB_LOOK && kit.vertex_material(pane).color != sky {
            kit.edit(pane, true, |m| m.color = sky);
        }
    }
}

// AREX emergency_incheon.pdf (B4), emergency_incheonT2.pdf (B3).
// Both stations are underground. Recessed light wells open into the higher
// concourse, not the open air. Dimensions and bay spacing are modelled.
fn light_well(b: &Batch, mid: f64, x: f64, width: f64, top: f64, first: bool) {
    let high = if first { 11.9 } else { 10.1 };
    let a = mid - 9.;
    let z = mid + 9.;
    if first && !b.kit.has(DAYLIGHT) {
        b.kit.set("arex-skylight", Material { color: color(0xc5e7ff), ..Material::basic() });
    }
    for s in [-1., 1.] {
        let edge = x + s * width / 2.;
        b.sweep(Mat::BASE, a, z, &[P(edge, top), P(edge, high)], PALE, 1., 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(edge - s * 0.31, top + 1.02), P(edge - s * 0.31, high - 0.49)], 0x8cc0cc, 1., 3.2);
        b.sweep(Mat::STEEL, a, z, &[P(edge - s * 0.39, top + 0.89), P(edge - s * 0.39, top + 1.08), P(edge, top + 1.08)], TRIM, 1., 3.2);
        b.box_(Mat::BASE, mid + s * 9., x, (top + high) / 2., width, high - top, 0.1, PALE);
        for d in js::through(a, z, 3.) {
            b.box_(Mat::STEEL, d, edge - s * 0.33, (top + high) / 2., 0.09, high - top, 0.1, TRIM);
        }
    }
    // The second terminal has an interior lighting slot below the concourse.
    b.box_(if first { DAYLIGHT } else { Mat::STRIP }, mid, x, high, width, 0.06, 18., if first { 0xffffff } else { 0xccd6df });
    for d in js::through(a, z, 3.) {
        b.box_(Mat::PAINT, d, x, high - 0.17, width, 0.27, 0.13, SILVER);
    }
    b.box_(Mat::PAINT, mid, x, high - 0.14, 0.14, 0.3, 18., SILVER);
}

// AREX normal/info/100/0 and /110/0, and the two platform photographs
// in docs/seoul-station-survey.md. T1 has round downlights in recessed
// coffers. T2 has paired short strips between flush panel joints.
fn platform(b: &Batch, st: &Platform, labels: &Signs, a: f64, z: f64, f: f64, apron: &Apron, bench: Bench) {
    let left = apron.left;
    let right = apron.right;
    let m = (left + right) / 2.;
    let w = right - left;
    let first = st.stop.code == "A10";
    let top = f + (if first { 4.14 } else { 3.87 });
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let ceiling = survey.ceiling.unwrap_or(PALE);
    let disc = survey.lights.map_or(first, |lights| lights == Lights::Disc);
    let half = js::min(2.1, w * 0.24);
    let wells = [st.d - 21., st.d + 21.];
    let mut start = a;
    for mid in wells {
        b.sweep(Mat::BASE, start, mid - 9., &[P(m - half, top), P(m + half, top)], ceiling, 1., 3.2);
        light_well(b, mid, m, half * 2., top, first);
        start = mid + 9.;
    }
    b.sweep(Mat::BASE, start, z, &[P(m - half, top), P(m + half, top)], ceiling, 1., 3.2);
    for s in [-1., 1.] {
        let edge = if s < 0. { left } else { right };
        let x = edge - s * 0.18;
        let r = m + s * half;
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(x, f + 2.95), P(x, top + 0.1), P(r, top + 0.1), P(r, top), P(x - s * 0.14, top), P(x - s * 0.14, f + 2.95)],
            SILVER,
            1.,
            3.2,
        );
        let span = (r - x).abs();
        let center = (x + r) / 2.;
        b.sweep(
            Mat::BASE, a, z, &[P(edge - s * 0.29, top - 0.013), P(r, top - 0.013)],
            if first { 0x817d75 } else { ceiling }, 1., 3.2,
        );
        if survey.mesh == Some(true) {
            for i in js::range_to(0., 5.) {
                let q = x - s * (0.15 + i * (span - 0.15) / 5.);
                b.sweep(
                    Mat::BASE, a, z,
                    &[P(q, top - 0.013), P(q, top - 0.073), P(q + 0.032, top - 0.073)],
                    if first { ceiling } else { TRIM }, 1., 3.2,
                );
            }
        }
        let pitch = if first { 0.84 } else { 1.25 };
        for d in js::upto(a + 1., z, pitch) {
            b.box_(Mat::BASE, d, center, top - 0.051, span, 0.078,
                if first { 0.075 } else { 0.016 }, if first { ceiling } else { TRIM });
            if survey.mesh == Some(true) && d + pitch / 2. < z {
                b.box_(Mat::BASE, d + pitch / 2., center, top - 0.045, span, 0.064,
                    if first { 0.05 } else { 0.012 }, if first { ceiling } else { TRIM });
            }
            if d + pitch > z {
                continue;
            }
            if disc {
                let at = d + pitch / 4.;
                b.pole(Mat::STEEL, at, center, top - 0.068, 0.165, 0.108, TRIM);
                b.pole(Mat::LAMP, at, center, top - 0.127, 0.129, 0.032, 0xfff7e8);
            } else {
                for k in [-1., 1.] {
                    let q = center + k * span * 0.238;
                    b.box_(Mat::BASE, d + 0.6, q, top - 0.083, span * 0.34, 0.064, 0.113, PALE);
                    b.box_(Mat::LAMP, d + 0.6, q, top - 0.119, span * 0.318, 0.022, 0.076, 0xe4f5ff);
                }
            }
        }
        for d in js::upto(a + 1., z, 2.5) {
            b.box_(Mat::STEEL, d, x - s * 0.147, top - 0.47, 0.025, 0.81, 0.016, TRIM);
        }
        for offset in [-44., -24., 4., 16., 36., 56.] {
            let d = st.d + offset;
            if d > z - 2. || d < a + 2. {
                continue;
            }
            let key = if offset == 4. { labels.exit } else { if offset == 36. { labels.led } else { labels.platform } };
            let sign = x - s * 1.37;
            let h = f + 2.72;
            let l = if key == labels.led { 0.69 } else { 0.47 };
            if s < 0. || key == labels.exit {
                b.box_(Mat::RUBBER, d, sign, h, 2.45, l + 0.074, 0.14, INK);
                for end in [-1., 1.] {
                    b.face(key, d + end * 0.075, sign, h, 2.37, l, if end < 0. { 0. } else { PI }, 0xffffff, 0.);
                }
                for k in [-1., 1.] {
                    b.box_(Mat::STEEL, d, sign + k * 0.83, (top + h) / 2., 0.043, top - h, 0.043, TRIM);
                }
            }
            b.face(labels.name_for(s > 0.), d + 1., x - s * 0.156, (top + f + 2.95) / 2., 2.16, 0.44, -s * HALF, 0xffffff, 0.);
        }
    }
    for i in js::range_to(-6., 6.) {
        let d = st.d + i * 10.;
        if d < a + 1. || d > z - 1. {
            continue;
        }
        for s in [-1., 1.] {
            let x = m + s * (half + 0.27);
            let detail = platform_details(&b.course.line.code, &st.stop.code, -s * b.course.dir);
            let plinth = detail.base_height.unwrap_or(0.084);
            let h = top - f;
            let shell = |key, y, r: f64, height, color: u32| {
                if survey.round == Some(false) {
                    b.box_(key, d, x, y, r * 2., height, r * 2., color);
                } else {
                    b.pole(key, d, x, y, r, height, color);
                }
            };
            shell(Mat::BASE, f + h / 2., 0.46, h, survey.post_color.unwrap_or(PALE));
            shell(Mat::STEEL, f + plinth / 2., 0.467, plinth, detail.base.or(survey.base).unwrap_or(TRIM));
            for j in js::range(1., 5.) {
                shell(Mat::STEEL, f + j * h / 5., 0.463, 0.009, 0x666763);
            }
            b.box_(Mat::BASE, d, x + s * 0.48, f + 0.40, 0.112, 0.19, 0.14, PALE);
            b.box_(Mat::LIGHT, d, x + s * 0.54, f + 0.40, 0.018, 0.056, 0.089, 0x62cda6);
            if i == 0. || i.abs() == 4. {
                bench(d + 3., x, -s);
            }
        }
    }
    for s in [-1., 1.] {
        let d = st.d + s * 14.;
        for i in js::range(0., 36.) {
            b.box_(Mat::STEEL, d + s * 0.35 * i, m, f + 0.081 + 0.175 * i, 1.48, 0.173, 0.35, SILVER);
        }
        let land = d + 14.3 * s;
        b.box_(Mat::GRANITE, land, m, f + 6.2, half * 2., 0.2, 3.4, PALE);
        b.box_(Mat::RUBBER, land + 1.6 * s, m, f + 7.48, 2.35, 2.36, 0.13, INK);
        b.face(labels.exit, land + 1.49 * s, m, f + 8.85, 2.22, 0.55, if s > 0. { 0. } else { PI }, 0xffffff, 0.);
        for k in [-1., 1.] {
            let x = m + k * 0.8;
            b.box_(Mat::STEEL, land, m + k * 1.2, f + 7.42, 0.11, 2.24, 0.15, TRIM);
            for h in [0.08, 0.93] {
                b.rod(
                    if h > 0.5 { Mat::RUBBER } else { Mat::STEEL },
                    b.coord(d, x, f + h),
                    b.coord(d + 12.6 * s, x, f + h + 6.3),
                    0.064,
                    if h > 0.5 { INK } else { SILVER },
                    0.14,
                );
            }
            for i in js::range(0., 12.) {
                b.box_(Mat::GLASS, d + s * (i + 0.5) * 1.05, x, f + 0.77 + i * 0.525, 0.093, 0.9, 1.05, 0x93bec9);
            }
        }
        b.box_(Mat::BASE, st.d + s * 3., m, (f + top) / 2., 2.04, top - f, 2.21, PALE);
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, st.d + s * 3., m + k * 1.034, f + 0.09, 0.041, 0.18, 2.23, TRIM);
            b.box_(Mat::PAINT, st.d + s * 3., m + k * 1.034, f + 2.99, 0.041, 0.21, 2.23, if first { 0x78afd2 } else { TRIM });
            b.face(labels.map, st.d + s * 3., m + k * 1.06, f + 1.53, 2.02, 0.505, k * HALF, 0xffffff, 0.);
        }
        b.box_(Mat::STEEL, st.d + s * 1.88, m, f + 1.13, 1.43, 2.26, 0.073, TRIM);
        b.box_(Mat::RUBBER, st.d + s * 1.83, m, f + 1.13, 0.017, 2.26, 0.04, INK);
        b.box_(Mat::LIGHT, st.d + s * 1.83, m, f + 2.44, 0.37, 0.128, 0.041, 0x69e6b1);
        let end = if s < 0. { a } else { z };
        b.box_(Mat::CEMENT, end, m, top / 2., w, top, 0.21, 0xb6bdbe);
        b.box_(Mat::STEEL, end - s * 0.13, m, f + 1.09, 1.27, 2.18, 0.12, TRIM);
    }
}

pub fn airport_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, a: f64, z: f64, f: f64, gap: f64, bench: Bench) {
    for apron in aprons {
        platform(b, st, labels, a, z, f, apron, bench);
    }
    let high = 6.4;
    for s in [-1., 1.] {
        let track = if s < 0. { 0. } else { gap };
        let x = track + s * 2.65;
        let inner = track - s * st.edge;
        b.sweep(Mat::CEMENT, a, z, &[P(x, -0.51), P(x, high + 0.5), P(inner, high + 0.5), P(inner, f + 2.95)], 0x9d9c96, 2., 3.2);
        b.sweep(Mat::BED, a, z, &[P(x, -0.39), P(track, -0.39)], 0x4f4e4c, 2.8, 3.2);
        for h in [0.45, 0.63, 0.81] {
            b.sweep(Mat::STEEL, a, z, &[P(x - s * 0.12, h), P(x - s * 0.24, h), P(x - s * 0.24, h + 0.08)], TRIM, 1., 3.2);
        }
        for d in js::through(st.d - 60., st.d + 60., 10.) {
            if d < a || d > z {
                continue;
            }
            b.box_(Mat::BASE, d, (x + inner) / 2., high + 0.23, (x - inner).abs(), 0.46, 0.43, 0x9fa4a7);
            b.box_(Mat::PAINT, d, x - s * 0.12, 3.19, 0.26, 6.42, 0.37, TRIM);
            if d < z - 9. {
                // High-level borrowed light on the track side is an approximation.
                // Keep the outer wall and the 6.4 m overhead support envelope intact.
                let lit = st.stop.code == "A10" && (d + 5. - st.d).abs() < 31.;
                let rail = x - s * 0.13;
                b.box_(Mat::PAINT, d + 5., rail, 5.25, 0.17, 1.62, 9.58, TRIM);
                for i in js::range(0., 6.) {
                    let u = d + 1.125 + i * 1.55;
                    b.box_(
                        if lit { DAYLIGHT } else { Mat::BASE },
                        u,
                        rail - s * 0.105,
                        5.25,
                        0.058,
                        1.41,
                        1.46,
                        if lit { 0xffffff } else { 0x778088 },
                    );
                    if !lit {
                        for j in js::range(0., 5.) {
                            b.box_(Mat::STEEL, u, rail - s * 0.14, 4.75 + j * 0.25, 0.046, 0.085, 1.46, TRIM);
                        }
                    }
                }
            }
            b.box_(Mat::LAMP, d + 2., x - s * 0.13, 3.68, 0.1, 0.12, 2.36, 0xe8f7ff);
            b.box_(Mat::STEEL, d + 2., x - s * 0.1, 2.52, 0.16, 0.85, 3.93, INK);
            b.face(labels.name_for(s > 0.), d + 2., x - s * 0.188, 2.52, 3.82, 0.79, -s * HALF, 0xffffff, 0.);
        }
        b.box_(Mat::CEMENT, if s < 0. { a } else { z }, gap / 2., 6.53, gap + 5.3, 0.74, 0.24, 0x969792);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::materials::{daylight_left, lighting_mode, sky_turn, sun_height};

    /// 정오와 22시의 천창은 정한 색 그대로이고, 그 사이는 어느 날씨에나 5초에 100분의 1을 넘게 뛰지 않는다. 노을처럼
    /// 붉어지지도 않고, 색이 정점에 있는 천창도 같은 색이다.
    #[test]
    fn skylights_follow_the_sky_without_a_jump() {
        if WEB_LOOK {
            return;
        }
        // 2026년 3월 20일, 6월 15일, 12월 15일 0시(한국 표준시).
        for midnight in [1773932400000., 1781449200000., 1797260400000.] {
            for weather in Weather::ALL {
                let kit = Surfaces::open();
                kit.set("arex-skylight", Material::basic());
                let at = |second: f64| {
                    let time = midnight + second * 1000.;
                    airport_light(&kit, lighting_mode(None, time), sky_turn(None, time), daylight_left(sun_height(time)), weather);
                    let sky = kit.material(DAYLIGHT).color;
                    assert_eq!(kit.vertex_material(DAYLIGHT).color, sky);
                    sky
                };
                let noon = color(0xc5e7ff);
                let mut last = at(43200.);
                assert_eq!(last, noon);
                for i in 1..=7200 {
                    let now = at(43200. + 5. * f64::from(i));
                    assert!(now.to_array().iter().zip(last.to_array()).all(|(a, b)| js::abs(a - b) < 0.01), "{midnight} {weather:?} {i}: {last:?} {now:?}");
                    assert!(now.r / now.b < 1.1 * noon.r / noon.b, "{midnight} {weather:?} {i}: {now:?}");
                    last = now;
                }
                assert_eq!(last, color(0x27374e));
            }
        }
    }
    /// 등의 재질을 쓰던 천창은 낮에는 전과 같고, 밤에는 하늘을 따라 어둡다.
    #[test]
    fn panes_once_lit_like_lamps_follow_the_sky() {
        if WEB_LOOK {
            return;
        }
        for (key, own) in [(Mat::LAMP, 0xdcebee), (Mat::STRIP, 0xf4f9ff), (Mat::LIGHT, 0xe3ebee)] {
            let kit = Surfaces::open();
            let (pane, tint) = sky_pane(&kit, key, own);
            assert!((pane == DAYLIGHT) == (key == Mat::LIGHT));
            let shown = |mode| {
                airport_light(&kit, mode, None, 0., Weather::Clear);
                let mut c = kit.vertex_material(pane).color;
                c.multiply(tint).to_array()
            };
            let (day, night) = (shown(LightMode::Day), shown(LightMode::Night));
            let mut old = color(own);
            let old = old.multiply(kit.material(key).color).to_array();
            for k in 0..3 {
                assert!(js::abs(day[k] - old[k]) < 1e-9, "{own:x}: {day:?} {old:?}");
                // 밤에는 어느 천창이나 정한 밤하늘의 색에 가깝다.
                assert!(night[k] < 0.1 * day[k] && night[k] < 1.6 * color(0x27374e).to_array()[k], "{own:x}: {night:?} {day:?}");
            }
        }
    }
    /// 흐린 날의 천창은 같은 저녁의 맑은 날보다 어둡다.
    #[test]
    fn a_closed_sky_dims_the_skylights() {
        if WEB_LOOK {
            return;
        }
        let bright = |weather| {
            let c = pane_sky(LightMode::Dusk, None, 0., weather);
            0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
        };
        for weather in [Weather::Cloudy, Weather::Rain, Weather::Snow, Weather::Fog] {
            assert!(bright(weather) < 0.5 * bright(Weather::Clear), "{weather:?}");
        }
    }
}
