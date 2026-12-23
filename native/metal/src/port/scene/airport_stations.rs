//! src/scene/airport-stations.ts
use crate::course::Platform;
use crate::geom::color;
use crate::js;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::scene::geometry::*;
use crate::scene::materials::LightMode;
use crate::scene::open_station::{Apron, Bench};
use crate::scene::signs::Signs;
use crate::scene::platform_details::platform_details;
use crate::scene::station_survey::{station_survey, Lights};

const TRIM: u32 = 0x959fa3;
const PALE: u32 = 0xe3e5e3;
const SILVER: u32 = 0xbcc4c8;
const INK: u32 = 0x262e38;

pub const DAYLIGHT: Mat = mat("arex-skylight");

pub fn airport_light(kit: &Surfaces, mode: LightMode) {
    if !kit.has(DAYLIGHT) {
        return;
    }
    let sky = match mode {
        LightMode::Day => 0xc5e7ff,
        LightMode::Dusk => 0xffc7a1,
        LightMode::Night => 0x27374e,
    };
    // Called for every frame. An edit would upload the material again.
    if kit.material(DAYLIGHT).color != color(sky) {
        kit.edit(DAYLIGHT, false, |m| m.color = color(sky));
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
    use crate::oracle::{Value, check};
    use crate::scene::guro_yard::fixture::{KIT, bench, drawn, labels, station};
    use crate::scene::gyeongwon_yard::fixture::{course, floor, sides};
    use crate::scene::way::gap_at;

    #[test]
    fn same_as_web() {
        check("scene/airport-stations", |_, input| {
            let c = course(input);
            let hall = |code: &&str| {
                let st = station(&c, code);
                drawn(&c, |b| {
                    airport_station(
                        b,
                        st,
                        &sides(&c, st),
                        &labels(&KIT),
                        st.d - st.half,
                        st.d + st.half,
                        floor(&c),
                        gap_at(&c, st.d),
                        &bench(b),
                    )
                })
            };
            let halls: Vec<_> = ["A10", "A11"].iter().map(hall).collect();
            let light = [LightMode::Day, LightMode::Dusk, LightMode::Night].map(|mode| {
                airport_light(&KIT, mode);
                KIT.material(DAYLIGHT).color.to_array()
            });
            airport_light(&KIT, LightMode::Day);
            Value::object([("halls", halls.into()), ("light", light.to_vec().into())])
        });
    }
}
