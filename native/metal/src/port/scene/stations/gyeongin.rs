//! src/scene/stations/gyeongin.ts
use super::gyeongin_halls::{Form, Hall, Roof, SLAB, Wall, beside_yard, form_of, middle, shed};
use super::oryudong::oryu_dong;
use crate::course::Platform;
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::catenary::{support, supports, suspension};
use crate::scene::geometry::*;
use crate::scene::open_station::{Apron, below_concourse, catenary, overpass, stairs, window_wall};
use crate::scene::platform_details::platform_details;
use crate::scene::signs::Signs;
use crate::scene::station_survey::{Lights, station_survey};
use crate::scene::turnout::platform_end;
use crate::scene::way::{gap_at, siding_at};

/// Colours of one platform. Its own observations go before the station's.
#[derive(Clone, Copy)]
struct Look {
    round: bool,
    lit_strips: bool,
    post: Option<u32>,
    base: Option<u32>,
    band: Option<u32>,
    tile: Option<u32>,
    bench: Option<u32>,
    beam: Option<u32>,
    ceiling: Option<u32>,
    fascia: Option<u32>,
    base_height: Option<f64>,
}
fn look(route: &str, id: &str, dir: f64, beam: Option<u32>) -> Look {
    let (common, own) = (station_survey(route, id), platform_details(route, id, dir));
    Look {
        round: own.round.or(common.round) == Some(true),
        lit_strips: own.lights.or(common.lights) == Some(Lights::Line),
        post: own.post_color.or(beam).or(common.post_color),
        base: own.base.or(common.base),
        band: own.band.or(common.band),
        tile: own.tile.or(common.tile),
        bench: own.bench,
        beam: own.beam.or(beam).or(common.beam),
        ceiling: own.ceiling.or(common.ceiling),
        fascia: common.fascia,
        base_height: own.base_height,
    }
}

// Gaebong (commons 20240914) and Singil (20230711): two rows of posts carry
// lengthwise girders, a low gable between them and wings which rise towards
// the trains. Juan (20250703) and Dowon have bowed sheets on the same frame.
const VALLEY: f64 = 4.52;
/// Section of a canopy: the row of posts and the edge, from its middle.
#[derive(Clone, Copy)]
struct Section {
    roof: Roof,
    r: f64,
    reach: f64,
}
impl Section {
    /// Seonghwan (#24528) and Geumcheon-gu Office (#279): wings of a single girder.
    fn single(&self) -> bool {
        matches!(self.roof, Roof::Wing | Roof::Gull)
    }
    fn height(&self, u: f64) -> f64 {
        let &Section { roof, r, reach } = self;
        let q = js::abs(u);
        if self.single() {
            let t = js::max(0., (q - r) / (reach - r));
            return VALLEY + if roof == Roof::Wing { 0.62 * t } else { 0.84 * js::sin(t * 1.85) };
        }
        let fold = roof == Roof::Fold;
        if q < r {
            return VALLEY + if fold { 0.86 * (1. - q / r) } else { 0.98 * (1. - js::pow(q / r, 2.)) };
        }
        let t = (q - r) / (reach - r);
        VALLEY + if fold { 0.6 * t } else { 0.68 * js::sin(t * HALF) }
    }
}

type Span = [f64; 2];
// Soyosan (#499, #502) and Cheongsan (#2156, #2159): grey steel from a row of
// posts beside the glazed wall, open at the platform doors. Heights estimated.
const LEAN_WALL: f64 = 5.;
const LEAN_EDGE: f64 = 5.5;
fn lean(b: &Batch, [a, z]: Span, x: f64, w: f64, s: f64, look: &Look) {
    let wall = x + s * (w / 2. + 0.02);
    let edge = x - s * (w / 2. + 0.42);
    let run = w + 0.44;
    let y = |u: f64| LEAN_WALL + (LEAN_EDGE - LEAN_WALL) * js::abs(u - wall) / run;
    let steel = look.beam.unwrap_or(0x706b73);
    let ends = if s < 0. { [wall, edge] } else { [edge, wall] };
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 6.);
    sweep(Mat::BASE, &ends.map(|u| P3(u, y(u) + 0.05, 2.2)), look.ceiling.unwrap_or(0x5d5a60));
    sweep(Mat::BASE, &ends.map(|u| P(u, y(u) + 0.14)), 0x8b9094);
    for (u, h) in [(wall - s * 0.95, 0.34), (x - s * 0.4, 0.12), (x - s * 1.9, 0.12)] {
        sweep(Mat::PAINT, &[P(u - 0.06, y(u) + 0.03), P(u - 0.06, y(u) - h), P(u + 0.06, y(u) - h), P(u + 0.06, y(u) + 0.03)], steel);
    }
    let fascia = [P(edge - 0.03, y(edge) - 0.16), P(edge + 0.03, y(edge) - 0.16), P(edge + 0.03, y(edge) + 0.2), P(edge - 0.03, y(edge) + 0.2)];
    sweep(Mat::PAINT, &fascia, look.fascia.unwrap_or(0x9da1a3));
    let n = js::max(1., js::round((z - a) / 4.8));
    for i in js::range_to(0., n) {
        let d = if i == 0. {
            a + 0.2
        } else if i == n {
            z - 0.2
        } else {
            a + i * (z - a) / n
        };
        b.rod(Mat::PAINT, b.coord(d, wall, y(wall) - 0.14), b.coord(d, edge, y(edge) - 0.14), 0.05, steel, 0.28);
    }
    let tube = x - s * 0.9;
    let level = y(tube) - 0.36;
    for d in js::upto(a + 1.8, z - 1.3, 3.4) {
        b.box_(Mat::LAMP, d, tube, level, 0.12, 0.045, 1.2, TUBE);
    }
    let holder = [P(tube - 0.075, level + 0.03), P(tube - 0.075, level + 0.09), P(tube + 0.075, level + 0.09), P(tube + 0.075, level + 0.03)];
    sweep(Mat::STEEL, &holder, 0x8d9391);
}
fn span(p: f64, q: f64) -> Span {
    [js::min(p, q), js::max(p, q)]
}
/// Pieces of a span which remain outside the given openings.
fn clear([a, z]: Span, holes: &[Span]) -> Vec<Span> {
    let mut out = vec![];
    let mut from = a;
    let mut holes = holes.to_vec();
    js::sort_by(&mut holes, |x, y| x[0] - y[0]);
    for [p, q] in holes {
        if q <= from || p >= z {
            continue;
        }
        if p - from > 0.4 {
            out.push([from, p]);
        }
        from = js::max(from, q);
    }
    if z - from > 0.4 {
        out.push([from, z]);
    }
    out
}

const TUBE: u32 = 0xdce8f9;
const FLIGHT: f64 = 14.4;
const RISER: f64 = 0.163;
// Up to the concourse. The last tread meets the wall of the hall, and the
// glazed cover begins where the climb would reach the gable.
fn hall_stairs(b: &Batch, x: f64, f: f64, at: f64, s: f64, labels: &Signs, paint: u32) {
    let top = SLAB + 1.16;
    let n = js::ceil((top - f) / RISER);
    let pitch = FLIGHT / n;
    let w = 2.14;
    let foot = at - s * FLIGHT;
    for j in js::upto(0., n, 1.) {
        let d = foot + s * (j + 0.5) * pitch;
        let h = (j + 1.) * (top - f) / n;
        b.box_(Mat::CEMENT, d, x, f + h / 2., w, h, pitch + 0.006, 0x959491);
        b.box_(Mat::STEEL, d - s * pitch * 0.41, x, f + h, w, 0.018, 0.057, 0xcdc9bf);
    }
    let point = |t: f64, q: f64, h: f64| b.coord(foot + s * FLIGHT * t, x + q, f + (top - f) * t + h);
    let lift = 2.56;
    let start = 0.3;
    for k in [-1., 1.] {
        let q = k * (w / 2. + 0.09);
        b.rod(Mat::STEEL, point(0., q - k * 0.09, 0.93), point(1., q - k * 0.09, 0.93), 0.034, 0xc7c9c5, 0.);
        b.quad(Mat::BASE, point(0., q, 0.), point(1., q, 0.), point(1., q, 0.62), point(0., q, 0.62), 0xd3cdbf, 1.2);
        b.quad(Mat::GLASS, point(start, q, 0.62), point(1., q, 0.62), point(1., q, lift), point(start, q, lift), 0x9fd0c6, 1.);
        b.rod(Mat::PAINT, point(start, q, lift), point(1., q, lift), 0.06, paint, 0.13);
        for i in [0., 1., 2., 3., 4.] {
            let t = start + (1. - start) * i / 4.;
            b.rod(Mat::PAINT, point(t, q, 0.62), point(t, q, lift), 0.045, paint, 0.09);
        }
    }
    let e = w / 2. + 0.24;
    let cover = lift + 0.1;
    b.quad(Mat::BASE, point(start, -e, cover), point(1., -e, cover), point(1., e, cover), point(start, e, cover), 0x7f8c90, 1.);
    b.box_(Mat::BASE, foot - s * 0.62, x, f + 2.41, 2.35, 0.601, 0.174, 0x162434);
    b.face(labels.exit, foot - s * 0.72, x, f + 2.41, 2.29, 0.55, if s == 1. { 0. } else { PI }, WHITE, 0.);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, foot - s * 0.62, x + k * 0.8, (VALLEY + f + 2.71) / 2., 0.048, VALLEY - f - 2.71, 0.048, 0x899393);
    }
    b.box_(Mat::BUMPS, foot - s * 0.55, x, f + 0.011, w, 0.024, 0.33, WHITE);
}

fn canopy(b: &Batch, [a, z]: Span, x: f64, form: &Form, section: Section, look: &Look, holes: &[Span]) {
    let Section { roof, r, reach } = section;
    let y = |u: f64| section.height(u);
    let steel = look.beam.unwrap_or(0xa9b1ac);
    let under = look.ceiling.unwrap_or(0x59636a);
    // The underside receives light from the floor, which the renderer omits.
    let glow = 2.5;
    let alone = section.single();
    let inner = match roof {
        _ if alone => vec![-r, r],
        Roof::Fold => vec![-r, 0., r],
        _ => vec![-r, -r * 0.66, -r * 0.33, 0., r * 0.33, r * 0.66, r],
    };
    let outer = match roof {
        Roof::Gull => [0., 0.22, 0.45, 0.72, 1.].map(|t| r + (reach - r) * t).to_vec(),
        Roof::Arch => vec![r, r + (reach - r) * 0.4, reach],
        _ => vec![r, reach],
    };
    let sweep = |key: Mat, p: f64, q: f64, points: &[ProfilePoint], color: u32| b.sweep(key, p, q, points, color, 1., 6.);
    let skin = |p: f64, q: f64, us: &[f64]| {
        let line = |h: f64, k: f64| us.iter().map(|&u| P3(x + u, y(u) + h, k)).collect::<Vec<_>>();
        sweep(Mat::BASE, p, q, &line(0.05, glow), under);
        sweep(Mat::BASE, p, q, &line(0.13, 1.), 0x6f9fbd);
    };
    // Member below the sheets at `u`, `w` wide and `h` deep.
    let purlin = |p: f64, q: f64, u: f64, top: f64, w: f64, depth: f64| {
        let (l, r) = (x + u - w, x + u + w);
        sweep(Mat::PAINT, p, q, &[P(l, y(u) + top), P(l, y(u) - depth), P(r, y(u) - depth), P(r, y(u) + top)], steel);
    };
    for [p, q] in clear([a, z], holes) {
        if let Some(skylight) = form.skylight {
            let fold = roof == Roof::Fold;
            if fold {
                skin(p, q, &[-r, -0.55]);
                skin(p, q, &[0.55, r]);
            } else {
                let l = inner.iter().position(|u| *u >= 0.).unwrap();
                skin(p, q, &inner[..l]);
                skin(p, q, &inner[l + 1..]);
            }
            let c = if fold { 0.55 } else { r * 0.33 };
            // Daylight through milky sheets, carried on glazing bars.
            sweep(Mat::BASE, p, q, &[P3(x - c, y(c) + 0.1, 3.4), P3(x, y(0.) + 0.1, 3.4), P3(x + c, y(c) + 0.1, 3.4)], skylight);
            for d in js::upto(p + 0.6, q - 0.3, 1.2) {
                for s in [-1., 1.] {
                    b.rod(Mat::PAINT, b.coord(d, x + s * c, y(c) + 0.06), b.coord(d, x, y(0.) + 0.06), 0.03, steel, 0.);
                }
            }
        } else {
            skin(p, q, &inner);
        }
        if alone {
            continue;
        }
        // Purlins follow the sheets. The ridge member is deeper.
        sweep(Mat::PAINT, p, q, &[P(x - 0.07, y(0.) + 0.05), P(x - 0.07, y(0.) - 0.17), P(x + 0.07, y(0.) - 0.17), P(x + 0.07, y(0.) + 0.05)], steel);
        for u in [-r * 0.5, r * 0.5] {
            purlin(p, q, u, 0.03, 0.04, 0.08);
        }
    }
    let fascia = look.fascia.unwrap_or(0x3873a5);
    // Fascia board across the end of a sheet.
    let gable = |d: f64, u: f64, v: f64| {
        let at = |u: f64, h: f64| b.coord(d, x + u, y(u) + h);
        b.quad(Mat::PAINT, at(u, -0.12), at(v, -0.12), at(v, 0.23), at(u, 0.23), fascia, 1.);
    };
    for s in [-1., 1.] {
        let line: Vec<f64> = outer.iter().map(|u| s * u).collect();
        skin(a, z, &line);
        if let Some(patch) = form.patch {
            let us = &line[1..line.len() - 1];
            for d in js::upto(a + 4.8, z - 3., 9.6) {
                let points = |h: f64, k: f64| us.iter().map(|&u| P3(x + u, y(u) + h, k)).collect::<Vec<_>>();
                sweep(Mat::BASE, d - 1.45, d + 1.45, &points(0.035, 3.), patch);
                sweep(Mat::BASE, d - 1.45, d + 1.45, &points(0.145, 1.), patch);
            }
        }
        let g = if alone { x } else { x + s * r };
        let e = x + s * reach;
        let m = (r + reach) / 2.;
        // Girder over the posts, with its lower flange visible from the platform.
        if !alone || s > 0. {
            let girder = [
                P(g - 0.05, VALLEY + 0.05),
                P(g - 0.05, VALLEY - 0.27),
                P(g - 0.12, VALLEY - 0.27),
                P(g - 0.12, VALLEY - 0.32),
                P(g + 0.12, VALLEY - 0.32),
                P(g + 0.12, VALLEY - 0.27),
                P(g + 0.05, VALLEY - 0.27),
                P(g + 0.05, VALLEY + 0.05),
            ];
            sweep(Mat::PAINT, a, z, &girder, steel);
        }
        let (l, h) = (x + s * m, y(m));
        sweep(Mat::PAINT, a, z, &[P(l - 0.04, h + 0.03), P(l - 0.04, h - 0.08), P(l + 0.04, h - 0.08), P(l + 0.04, h + 0.03)], steel);
        let h = y(reach);
        sweep(Mat::PAINT, a, z, &[P(e - s * 0.05, h - 0.12), P(e, h - 0.12), P(e, h + 0.23), P(e - s * 0.05, h + 0.23)], fascia);
        // Perforated cable tray and the row of tubes beside it.
        let tray = x + s * (r + 0.42);
        let t = if alone { 0.06 } else { 0.13 };
        let trough = [P(tray - t, VALLEY - 0.05), P(tray - t, VALLEY - 0.16), P(tray + t, VALLEY - 0.16), P(tray + t, VALLEY - 0.05)];
        sweep(Mat::PAINT, a, z, &trough, if alone { 0x8f9691 } else { 0xb9ae97 });
        let tube = x + s * (r + (reach - r) * 0.62);
        let level = y(r + (reach - r) * 0.62) - 0.3;
        if look.lit_strips {
            let lamp = [P(tube - 0.06, level), P(tube - 0.06, level - 0.045), P(tube + 0.06, level - 0.045), P(tube + 0.06, level)];
            sweep(Mat::LAMP, a, z, &lamp, TUBE);
        } else {
            for d in js::upto(a + 1.8, z - 1.3, 3.4) {
                b.box_(Mat::LAMP, d, tube, level, 0.12, 0.045, 1.2, TUBE);
            }
        }
        let holder = [P(tube - 0.075, level + 0.03), P(tube - 0.075, level + 0.09), P(tube + 0.075, level + 0.09), P(tube + 0.075, level + 0.03)];
        sweep(Mat::STEEL, a, z, &holder, 0x8d9391);
        for d in [a, z] {
            for pair in line.windows(2) {
                gable(d, pair[0], pair[1]);
            }
        }
    }
    for d in [a, z] {
        if holes.iter().any(|[p, q]| d >= *p && d <= *q) {
            continue;
        }
        for pair in inner.windows(2) {
            gable(d, pair[0], pair[1]);
        }
    }
    let n = js::max(1., js::round((z - a) / 4.8));
    let pitch = (z - a) / n;
    // Points of the ribs under the middle sheets and the outer ones.
    let middle = if roof == Roof::Fold { inner.clone() } else { vec![-r, -r * 0.5, 0., r * 0.5, r] };
    let wing = if roof == Roof::Arch { vec![r, (r + reach) / 2., reach] } else { outer.clone() };
    for i in js::through(0., n, 1.) {
        let d = if i == 0. {
            a + 0.2
        } else if i == n {
            z - 0.2
        } else {
            a + i * pitch
        };
        let rib = |us: &[f64], k: f64| {
            for pair in us.windows(2) {
                let at = |u: f64| b.coord(d, x + k * u, y(u) - 0.1);
                b.rod(Mat::PAINT, at(pair[0]), at(pair[1]), 0.045, steel, 0.21);
            }
        };
        if !holes.iter().any(|[p, q]| d > p - 0.1 && d < q + 0.1) {
            rib(&middle, 1.);
        }
        for s in [-1., 1.] {
            rib(&wing, s);
        }
    }
}

// Banghak (#785, #26748) and Dobong (#784): steel frames from wall to wall,
// opaque sheets over the platforms and clear ones over the tracks. Deokgye
// (#24516) and Nogyang have the same plan on curved ribs.
fn hangar(b: &Batch, a: f64, z: f64, lo: f64, hi: f64, form: &Form, look: &Look) {
    use shed::*;
    let x = (lo + hi) / 2.;
    let half = (hi - lo) / 2.;
    let rise = RIDGE - EAVE;
    let bow = form.roof == Roof::Vault;
    let y = |u: f64| {
        let t = js::abs(u) / half;
        EAVE + rise * if bow { js::pow(js::cos(js::min(1., t) * HALF), 0.8) } else { 1. - t }
    };
    let steel = look.beam.unwrap_or(0xc3c8c4);
    let under = look.ceiling.unwrap_or(0xb9bdb8);
    let open = 3.1;
    let us = if bow { vec![open, half * 0.55, half * 0.78, half] } else { vec![open, half] };
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 8.);
    for s in [-1., 1.] {
        let line = |h: f64, k: f64| us.iter().map(|&u| P3(x + s * u, y(u) + h, k)).collect::<Vec<_>>();
        sweep(Mat::BASE, &line(0.05, 1.9), under);
        sweep(Mat::BASE, &line(0.14, 1.), 0x8fa7a4);
        sweep(Mat::GLASS, &[P(x + s * open, y(open) + 0.1), P(x + s * open * 0.5, y(open * 0.5) + 0.1), P(x, y(0.) + 0.1)], 0xcfe3dc);
        for u in [open, half * 0.68] {
            let q = x + s * u;
            sweep(Mat::PAINT, &[P(q - 0.06, y(u) + 0.03), P(q - 0.06, y(u) - 0.16), P(q + 0.06, y(u) - 0.16), P(q + 0.06, y(u) + 0.03)], steel);
        }
        let e = x + s * half;
        sweep(Mat::PAINT, &[P(e - s * 0.05, EAVE - 0.2), P(e + s * 0.12, EAVE - 0.2), P(e + s * 0.12, EAVE + 0.18)], look.fascia.unwrap_or(0x6f8d86));
        let tube = x + s * (half - 2.1);
        let level = y(half - 2.1) - 0.42;
        for d in js::upto(a + 1.8, z - 1.3, 3.4) {
            b.box_(Mat::LAMP, d, tube, level, 0.13, 0.05, 1.3, TUBE);
        }
        let holder = [P(tube - 0.08, level + 0.03), P(tube - 0.08, level + 0.09), P(tube + 0.08, level + 0.09), P(tube + 0.08, level + 0.03)];
        sweep(Mat::STEEL, &holder, 0x8d9391);
    }
    let n = js::round((z - a) / 6.4);
    let pitch = (z - a) / n;
    let line = if bow { vec![0., half * 0.3, half * 0.55, half * 0.78, half] } else { vec![0., half] };
    for i in js::through(0., n, 1.) {
        let d = if i == 0. {
            a + 0.15
        } else if i == n {
            z - 0.15
        } else {
            a + i * pitch
        };
        for s in [-1., 1.] {
            for pair in line.windows(2) {
                let at = |u: f64| b.coord(d, x + s * u, y(u) - 0.1);
                b.rod(Mat::PAINT, at(pair[0]), at(pair[1]), 0.06, steel, 0.24);
            }
            b.box_(Mat::PAINT, d, x + s * (half - 0.1), EAVE / 2. - 0.3, 0.2, EAVE + 0.6, 0.24, steel);
        }
        if !bow {
            let at = |u: f64| b.coord(d, x + u, y(half * 0.42) - 0.2);
            b.rod(Mat::PAINT, at(-half * 0.42), at(half * 0.42), 0.045, steel, 0.12);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn post(b: &Batch, d: f64, x: f64, f: f64, top: f64, look: &Look, labels: &Signs, flat: f64) {
    let paint = look.post.unwrap_or(0x8fa8a2);
    let base = look.base.unwrap_or(0x2b2f31);
    let r = if look.round { 0.165 } else { 0.15 };
    let foot = look.base_height.unwrap_or(0.24);
    if look.round {
        b.pole(Mat::PAINT, d, x, (f + top) / 2., r, top - f, paint);
        b.pole(Mat::STEEL, d, x, f + foot / 2., r + 0.02, foot, base);
        if let Some(band) = look.band {
            b.pole(Mat::PAINT, d, x, f + 1.62, r + 0.008, 0.3, band);
        }
    } else {
        b.box_(Mat::PAINT, d, x, (f + top) / 2., 2. * r, top - f, 2. * r, paint);
        b.box_(Mat::STEEL, d, x, f + foot / 2., 2. * r + 0.04, foot, 2. * r + 0.04, base);
        if let Some(band) = look.band {
            b.box_(Mat::PAINT, d, x, f + 1.62, 2. * r + 0.016, 0.3, 2. * r + 0.016, band);
        }
    }
    b.pole(Mat::BASE, d + r + 0.07, x, (f + top) / 2., 0.045, top - f, 0xc8cdcb);
    b.face(Mat::SHADOW, d, x, f + 0.036, 1.5, 1.7, 0., 0xffffff, -HALF);
    for o in [-1., 1.] {
        b.box_(Mat::BASE, d, x + o * (r + 0.02), f + 1.96, 0.03, 0.94, 0.34, 0x24548f);
        b.face(labels.pole, d, x + o * (r + 0.04 + flat), f + 1.96, 0.32, 0.88, o * HALF, WHITE, 0.);
    }
}

// Doksan platform (#752): four tubes spread from a hazard-painted plinth.
fn splayed(b: &Batch, d: f64, x: f64, f: f64, roof: f64, look: &Look) {
    let paint = look.beam.unwrap_or(0x7fb5a4);
    b.box_(Mat::CEMENT, d, x, f + 0.15, 0.86, 0.3, 0.86, 0x3a3d3c);
    b.box_(Mat::PAINT, d, x, f + 0.32, 0.7, 0.05, 0.7, 0xc9a22e);
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            b.rod(Mat::PAINT, b.coord(d + t * 0.16, x + s * 0.14, f + 0.32), b.coord(d + t * 1.5, x + s * 1.72, roof - 0.12), 0.085, paint, 0.);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.034, 1.7, 1.7, 0., 0xffffff, -HALF);
}

// Outer edge of a side platform. Windows come from station-glazing.json.
#[allow(clippy::too_many_arguments)]
fn edge(b: &Batch, st: &Platform, x: f64, s: f64, a: f64, z: f64, f: f64, look: &Look, form: &Form) {
    let roof = if form.roof == Roof::Lean {
        LEAN_WALL
    } else if form.covers() {
        shed::EAVE
    } else {
        VALLEY + 0.45
    };
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 3.2);
    if let Some(tile) = look.tile.filter(|_| st.stop.code == "P158") {
        sweep(Mat::BASE, &[P(x, -1.3), P(x, roof), P(x - s * 0.122, roof), P(x - s * 0.122, f)], tile);
        for h in [f + 0.18, f + 1.67] {
            sweep(Mat::STEEL, &[P(x - s * 0.139, h), P(x - s * 0.139, h + 0.046)], 0x8c8e87);
        }
        for d in js::upto(a, z, 2.12) {
            b.box_(Mat::STEEL, d, x - s * 0.122, (f + roof) / 2., 0.021, roof - f, 0.013, 0xb4b1a6);
        }
        return;
    }
    if form.wall == Some(Wall::Glazed) {
        // Asan (#25143, #290) and Onyangoncheon (#46433).
        let q = x - s * 0.14;
        let sill = f + 0.95;
        let top = roof - 0.28;
        sweep(Mat::BASE, &[P(x, -1.3), P(x, sill), P(q, sill), P(q, f)], look.tile.unwrap_or(0xc9c9c3));
        sweep(Mat::GLASS, &[P(x, sill), P(x, top)], 0xb4d0cf);
        for h in [sill, (sill + top) / 2., top] {
            sweep(Mat::STEEL, &[P(x - s * 0.1, h - 0.04), P(x - s * 0.1, h + 0.05), P(x + s * 0.03, h + 0.05)], 0x93a09d);
        }
        for d in js::through(a, z, 1.6) {
            b.box_(Mat::STEEL, d, x - s * 0.05, (sill + top) / 2., 0.09, top - f - 0.95, 0.07, 0x93a09d);
        }
        return;
    }
    if window_wall(b, st, x, s, a, z, f, roof, look.tile) {
        return;
    }
    if form.covers() {
        // Ganeung and Mangwolsa: tiled dado, a band of windows, ribbed sheet above.
        let q = x - s * 0.14;
        sweep(Mat::BASE, &[P(x, -1.3), P(x, f + 1.2), P(q, f + 1.2), P(q, f)], look.tile.unwrap_or(0xd3d2ca));
        sweep(Mat::GLASS, &[P(x, f + 1.2), P(x, f + 2.3)], 0xb8d0dc);
        sweep(Mat::BASE, &[P(x, f + 2.3), P(x, roof), P(q, roof), P(q, f + 2.3)], 0xc6cbc5);
        for h in [1.2, 2.3] {
            sweep(Mat::STEEL, &[P(q, f + h - 0.04), P(q, f + h + 0.04)], 0x8d9694);
        }
        for d in js::through(a, z, 1.6) {
            b.box_(Mat::STEEL, d, x - s * 0.06, f + 1.75, 0.08, 1.1, 0.06, 0x8d9694);
        }
        return;
    }
    if form.wall == Some(Wall::Brick) {
        // Hwaseo (#46533): brick parapet and a wire fence on dark posts.
        sweep(Mat::BASE, &[P3(x, -1.3, 0.6), P(x, f + 1.06), P(x - s * 0.2, f + 1.06), P3(x - s * 0.2, f, 0.8)], 0x70463b);
        let coping = [P(x + s * 0.03, f + 1.06), P(x + s * 0.03, f + 1.13), P(x - s * 0.23, f + 1.13), P(x - s * 0.23, f + 1.06)];
        sweep(Mat::CEMENT, &coping, 0x9a8f86);
        for h in [1.32, 1.72, 2.12] {
            sweep(Mat::STEEL, &[P(x - s * 0.1, f + h), P(x - s * 0.1, f + h + 0.03)], 0x3b4142);
        }
        for d in js::through(a, z, 2.4) {
            b.box_(Mat::STEEL, d, x - s * 0.1, f + 1.64, 0.06, 1.04, 0.06, 0x34393a);
        }
        return;
    }
    b.sweep(Mat::CEMENT, a, z, &[P3(x, -1.3, 0.5), P(x, f + 0.32), P(x - s * 0.16, f + 0.32), P(x - s * 0.16, f)], 0x9b9c98, 2., 3.2);
    for h in [0.52, 0.89, 1.27] {
        sweep(Mat::STEEL, &[P(x, f + h), P(x, f + h + 0.042), P(x - s * 0.062, f + h + 0.042)], 0x858d93);
    }
    for d in js::upto(a, z, 1.8) {
        b.box_(Mat::STEEL, d, x, f + 0.8, 0.091, 1.12, 0.063, 0x8d9499);
    }
}

// Backless timber seats, Dohwa and Ganseok platform photographs.
fn timber_seat(b: &Batch, d: f64, x: f64, f: f64, color: u32) {
    for o in [-1., 0., 1.] {
        b.box_(Mat::BASE, d, x + o * 0.168, f + 0.43, 0.155, 0.06, 1.86, color);
    }
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, d + s * 0.62, x, f + 0.39, 0.46, 0.035, 0.07, 0x8c9192);
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, d + s * 0.62, x + o * 0.2, f + 0.195, 0.045, 0.39, 0.07, 0x8c9192);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.1, 2.7, 0., 0xffffff, -HALF);
}

fn tiled_post(b: &Batch, d: f64, x: f64, f: f64, top: f64, hall: &Hall) {
    let h = top - f;
    let y = (top + f) / 2.;
    let (joint, foot) = (0x77726a, 0x373634);
    if hall.round {
        b.pole(Mat::BASE, d, x, y, 0.41, h, hall.tile);
        for j in js::upto(1., h / 0.52, 1.) {
            b.pole(Mat::BASE, d, x, f + j * 0.52, 0.413, 0.014, joint);
        }
        if let Some(belt) = hall.belt {
            for q in [1.04, 1.56, 2.6] {
                b.pole(Mat::BASE, d, x, f + q + 0.13, 0.416, 0.25, belt);
            }
        }
        b.pole(Mat::BASE, d, x, f + 0.1, 0.42, 0.2, foot);
    } else {
        b.box_(Mat::BASE, d, x, y, 0.76, h, 0.76, hall.tile);
        for j in js::upto(1., h / 0.66, 1.) {
            b.box_(Mat::BASE, d, x, f + j * 0.66, 0.766, 0.014, 0.766, joint);
        }
        if let Some(belt) = hall.belt {
            b.box_(Mat::BASE, d, x, f + 2.17, 0.772, 0.29, 0.772, belt);
        }
        b.box_(Mat::BASE, d, x, f + 0.1, 0.78, 0.2, 0.78, foot);
    }
    b.face(Mat::SHADOW, d, x, f + 0.034, 2., 2.2, 0., 0xffffff, -HALF);
}

/// Closed box following the tracks. `axis` is the middle of the four.
#[allow(clippy::too_many_arguments)]
pub fn shell(b: &Batch, a: f64, z: f64, l: f64, r: f64, low: f64, high: f64, color: u32, axis: &dyn Fn(f64) -> f64, key: Mat) {
    let around = [P3(l, low, 0.8), P(l, high), P3(r, high, 1.05), P3(r, low, 0.8), P3(l, low, 0.42)];
    b.sweep_with(key, a, z, &around, color, 2.4, 8., Sweep { shift: Some(axis), ..Default::default() });
    for d in [a, z] {
        let x = axis(d);
        b.quad(key, b.coord(d, x + l, low), b.coord(d, x + r, low), b.coord(d, x + r, high), b.coord(d, x + l, high), color, 2.4);
    }
}

fn hall_over(b: &Batch, st: &Platform, hall: &Hall, aprons: &[Apron], f: f64) {
    let c = &*b.course;
    let [a, z] = span(st.d + c.dir * hall.from, st.d + c.dir * hall.to);
    let axis = |d: f64| middle(c, d);
    let [l, r] = if c.dir > 0. { [hall.left, hall.right] } else { [-hall.right, -hall.left] };
    let sweep = |key: Mat, a: f64, z: f64, points: &[ProfilePoint], color: u32, tile: f64| {
        b.sweep_with(key, a, z, points, color, tile, 8., Sweep { shift: Some(&axis), ..Default::default() });
    };
    shell(b, a, z, l, r, SLAB, SLAB + 1.16, 0x8b8984, &axis, Mat::CEMENT);
    sweep(Mat::CEMENT, a + 0.3, z - 0.3, &[P3(l + 0.3, SLAB - 0.012, 1.9), P3(r - 0.3, SLAB - 0.012, 1.9)], 0x8b8984, 2.4);
    shell(b, a + 0.15, z - 0.15, l + 0.15, r - 0.15, SLAB + 1.16, hall.top, hall.wall, &axis, Mat::BASE);
    shell(b, a - 0.12, z + 0.12, l - 0.12, r + 0.12, hall.top, hall.top + 0.34, hall.roof, &axis, Mat::BASE);
    // Bands and glazing for every storey, set just outside the walls.
    let floors = js::max(1., js::round((hall.top - SLAB - 1.5) / 4.1));
    let storey = (hall.top - SLAB - 1.3) / floors;
    let sides = [(l + 0.15, -1.), (r - 0.15, 1.)];
    for i in js::upto(0., floors, 1.) {
        let low = SLAB + 1.3 + i * storey;
        let mid = low + storey * 0.55;
        let h = storey * 0.42;
        for (x, s) in sides {
            sweep(Mat::STEEL, a + 1.2, z - 1.2, &[P(x + s * 0.04, mid - h / 2.), P(x + s * 0.04, mid + h / 2.)], hall.glass, 1.);
            sweep(Mat::BASE, a, z, &[P(x + s * 0.05, low), P(x + s * 0.05, low + 0.34)], hall.stripe, 1.);
        }
        for (d, s) in [(a + 0.15, -1.), (z - 0.15, 1.)] {
            let across = |key: Mat, y: f64, w: f64, h: f64, color: u32| {
                b.box_(key, d + s * 0.03, axis(d) + (l + r) / 2., y, w, h, 0.1, color);
            };
            across(Mat::STEEL, mid, r - l - 2.6, h, hall.glass);
            across(Mat::BASE, low + 0.17, r - l - 0.2, 0.34, hall.stripe);
            let n = js::floor((r - l - 2.6) / 3.1);
            for j in js::through(0., n, 1.) {
                b.box_(Mat::BASE, d + s * 0.07, axis(d) + (l + r) / 2. + (j - n / 2.) * 3.1, mid, 0.34, h + 0.05, 0.12, hall.wall);
            }
        }
        let n = js::floor((z - a - 2.4) / 4.6);
        for j in js::through(0., n, 1.) {
            let d = (a + z) / 2. + (j - n / 2.) * 4.6;
            let x = axis(d);
            for (q, s) in sides {
                b.box_(Mat::BASE, d, x + q + s * 0.07, mid, 0.12, h + 0.05, 0.42, hall.wall);
            }
        }
    }
    if hall.vault > 0. {
        let m = (l + r) / 2.;
        let w = (r - l) * 0.36;
        let points: Vec<_> = (0..=12)
            .map(|i| {
                let t = -1. + i as f64 / 6.;
                P(m + w * t, hall.top + 0.3 + hall.vault * js::sqrt(js::max(0., 1. - t * t)))
            })
            .collect();
        sweep(Mat::BASE, a + 1., z - 1., &points, hall.roof, 1.);
        for d in [a + 1., z - 1.] {
            let x = axis(d);
            for i in (1..12).step_by(2) {
                let top = |j: usize| b.coord(d, x + points[j][0], points[j][1]);
                let foot = |j: usize| b.coord(d, x + points[j][0], hall.top + 0.3);
                b.quad(Mat::STEEL, foot(i - 1), foot(i + 1), top(i + 1), top(i - 1), hall.glass, 1.);
            }
        }
    } else {
        for t in [0.3, 0.68] {
            for k in [-0.2, 0.24] {
                let d = a + (z - a) * t;
                b.box_(Mat::BASE, d, axis(d) + (l + r) / 2. + k * (r - l), hall.top + 0.95, 2.5, 1.24, 4.6, 0xbec0bb);
            }
        }
    }
    // Shops and stairwells occupy the ground floor on both sides of the cut.
    let m = middle(c, st.d);
    let (s0, g0) = (siding_at(c, st.d), gap_at(c, st.d));
    let roads = [0., g0, s0, g0 - s0].map(|x| js::abs(x - m) + 3.3);
    let inside = js::max_of(roads.into_iter().chain(aprons.iter().flat_map(|p| [p.left, p.right]).map(|x| js::abs(x - m) + 0.5)));
    let free = |s: f64| js::max(inside, beside_yard(c, st, s));
    for (s, edge) in [(-1., l), (1., r)] {
        let near = free(s);
        if edge * s - near < 3.6 {
            continue;
        }
        let [q, v] = if s < 0. { [l + 0.5, -near] } else { [near, r - 0.5] };
        shell(b, a + 0.8, z - 0.8, q, v, -3.6, SLAB, hall.wall, &axis, Mat::BASE);
        sweep(Mat::STEEL, a + 2., z - 2., &[P(edge - s * 0.45, -1.7), P(edge - s * 0.45, 1.2)], hall.glass, 1.);
        let awning = [P(edge - s * 0.45, 1.5), P(edge + s * 1.1, 1.5), P(edge + s * 1.1, 1.85), P(edge - s * 0.45, 1.85)];
        sweep(Mat::BASE, a + 1., z - 1., &awning, hall.stripe, 1.);
    }
    // Transverse beams and the posts on the platforms and outside the tracks.
    let n = js::max(2., js::round((z - a) / 8.4));
    let pitch = (z - a) / n;
    let start = platform_end(c, st, -1.);
    let end = platform_end(c, st, 1.);
    for i in js::upto(0., n, 1.) {
        let d = a + (i + 0.5) * pitch;
        let x = axis(d);
        b.box_(Mat::CEMENT, d, x + (l + r) / 2., SLAB - 0.17, r - l - 0.4, 0.34, 0.6, 0x6f6e6a);
        for s in [l + 0.9, r - 0.9] {
            let near = free(js::sign(s));
            if js::abs(s) > near - 0.6 && js::abs(s) - near < 3. {
                b.box_(Mat::CEMENT, d, x + s, (SLAB - 3.4) / 2., 0.8, SLAB + 3.4, 0.9, 0xb1aea6);
            }
        }
        if d < start + 1. || d > end - 1. {
            continue;
        }
        for p in aprons {
            let w = p.right - p.left;
            let m = (p.left + p.right) / 2.;
            if w > 7.2 {
                let row = w / 2. - 2.15;
                tiled_post(b, d, m - row, f, SLAB - 0.3, hall);
                tiled_post(b, d, m + row, f, SLAB - 0.3, hall);
            } else {
                tiled_post(b, d, m, f, SLAB - 0.3, hall);
            }
        }
    }
    let from = js::max(a, start);
    let to = js::min(z, end);
    if to - from < 2. {
        return;
    }
    for p in aprons {
        let m = (p.left + p.right) / 2.;
        let w = p.right - p.left;
        if let Some(ceiling) = hall.ceiling {
            let y = SLAB - 1.06;
            let tray = [P(p.left - 0.1, y + 0.6), P(p.left - 0.1, y), P(p.right + 0.1, y), P(p.right + 0.1, y + 0.6)];
            b.sweep(Mat::BASE, from, to, &tray, ceiling, 1., 8.);
            for k in js::upto(1., w / 0.9, 1.) {
                let x = p.left + k * 0.9;
                b.sweep(Mat::BASE, from, to, &[P(x - 0.012, y - 0.006), P(x + 0.012, y - 0.006)], 0x6d6a64, 1., 8.);
            }
        }
        for s in [-1., 1.] {
            let x = m + s * (w / 2. - 1.05);
            let y = if hall.ceiling.is_none() { SLAB - 1.2 } else { SLAB - 1.13 };
            for d in js::upto(from + 1.6, to - 1., 3.1) {
                b.box_(Mat::LAMP, d, x, y, 0.15, 0.05, 1.3, TUBE);
                if hall.ceiling.is_none() {
                    b.box_(Mat::STEEL, d, x, (y + SLAB) / 2., 0.03, SLAB - y, 0.03, 0x747a7b);
                }
            }
        }
    }
}

// Jihaeng (#2521, #18738) and Dongducheon Jungang (#1046): one barrel over
// both islands. Glass follows the shoulders down to a parapet outside the
// outer roads, with a strip of rooflights along the crown.
const RIB: [[f64; 2]; 9] =
    [[0., 9.7], [3.1, 9.6], [7., 9.15], [11.2, 8.35], [14.2, 7.45], [16., 6.25], [16.95, 4.7], [17.2, 2.9], [17.2, 1.15]];
fn barrel(b: &Batch, a: f64, z: f64, x: f64, half: f64, look: &Look) {
    let at = |i: usize| [RIB[i][0] * half / 17.2, RIB[i][1]];
    let steel = look.beam.unwrap_or(0xb9bdba);
    let under = look.ceiling.unwrap_or(0x9a9d9a);
    let line = |s: f64, p: usize, q: usize, h: f64, k: f64| (p..=q).map(|i| P3(x + s * at(i)[0], at(i)[1] + h, k)).collect::<Vec<_>>();
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 8.);
    let mut crown = line(-1., 0, 1, 0.06, 1.);
    crown.reverse();
    crown.extend(line(1., 1, 1, 0.06, 1.));
    sweep(Mat::GLASS, &crown, 0xcfe3dc);
    for s in [-1., 1.] {
        sweep(Mat::BASE, &line(s, 1, 3, 0.05, 1.8), under);
        sweep(Mat::BASE, &line(s, 1, 3, 0.15, 1.), 0x8f9a9c);
        sweep(Mat::GLASS, &line(s, 3, 8, 0.06, 1.), 0x9fb9c2);
        for u in [5.4, 9.6] {
            let level = if u < 7. { 9.33 } else { 8.7 } - 0.4;
            for d in js::upto(a + 1.8, z - 1.3, 3.4) {
                b.box_(Mat::LAMP, d, x + s * u, level, 0.13, 0.05, 1.3, TUBE);
            }
            let q = x + s * u;
            sweep(Mat::STEEL, &[P(q - 0.08, level + 0.03), P(q - 0.08, level + 0.09), P(q + 0.08, level + 0.09), P(q + 0.08, level + 0.03)], 0x8d9391);
        }
        let e = x + s * half;
        let parapet = [P3(e - s * 0.14, -1.3, 0.5), P(e - s * 0.14, 1.15), P(e + s * 0.16, 1.15), P3(e + s * 0.16, -1.3, 0.6)];
        b.sweep(Mat::CEMENT, a, z, &parapet, 0xc3c2bb, 2., 8.);
        for i in [1, 3, 4, 5, 6, 7] {
            let [u, y] = at(i);
            let q = x + s * u;
            sweep(Mat::PAINT, &[P(q - 0.05, y + 0.09), P(q - 0.05, y - 0.07), P(q + 0.05, y - 0.07), P(q + 0.05, y + 0.09)], steel);
        }
    }
    let n = js::round((z - a) / 6.4);
    for i in js::range_to(0., n) {
        let d = if i == 0. {
            a + 0.15
        } else if i == n {
            z - 0.15
        } else {
            a + i * (z - a) / n
        };
        for s in [-1., 1.] {
            for j in 1..RIB.len() {
                let ([u, y], [v, h]) = (at(j - 1), at(j));
                b.rod(Mat::PAINT, b.coord(d, x + s * u, y - 0.08), b.coord(d, x + s * v, h - 0.08), 0.07, steel, 0.26);
            }
        }
    }
}

/// Drop the overhead line from a slab, where a portal would cross it.
pub fn under_slab(b: &Batch, d: f64, axes: &[f64], soffit: f64) {
    let lo = js::min_of(axes.iter().copied()) - 1.95;
    let hi = js::max_of(axes.iter().copied()) + 1.95;
    let top = js::min(6.32, soffit - 0.12);
    b.box_(Mat::STEEL, d, (lo + hi) / 2., top, hi - lo, 0.12, 0.28, 0x797f81);
    for &x in axes {
        if soffit - top > 0.2 {
            b.box_(Mat::BASE, d, x, (top + soffit) / 2., 0.1, soffit - top, 0.12, 0x757f7f);
        }
        suspension(b, d, x, if x < (lo + hi) / 2. { -1. } else { 1. }, top, None);
    }
}

pub fn gyeongin_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64) {
    let c = &*b.course;
    let (route, id) = (&*c.line.code, &*st.stop.code);
    let form = form_of(id).expect("a station with a form");
    let hall = form.hall.as_ref();
    let a = platform_end(c, st, -1.);
    let z = platform_end(c, st, 1.);
    let common = station_survey(route, id);
    let origin = b.frame(st.d);
    let flat = if js::max(js::abs(origin.x), js::abs(origin.z)) >= 65536. { 0.015 } else { 0. };
    let mut covered: Vec<Span> = vec![];
    for hall in [hall, form.second.as_ref()].into_iter().flatten() {
        covered.push(span(st.d + c.dir * hall.from, st.d + c.dir * hall.to));
    }
    let mut flights: Vec<(f64, f64)> = covered.iter().take(hall.is_some() as usize).flat_map(|&[p, q]| [(p, 1.), (q, -1.)]).collect();
    flights.retain(|(d, s)| d - s * (FLIGHT + 3.) > a && d - s * (FLIGHT + 3.) < z);
    if id == "144" {
        covered.push(oryu_dong(b, st, aprons, f));
    }
    // The sheets end short of the platforms, which stay open to the sky.
    let whole = form.covers();
    let leaning = form.roof == Roof::Lean;
    let tall = whole && st.layout.as_deref() == Some("island");
    let roofs = clear([a + 8., z - 8.], &covered);
    let under = below_concourse(st);
    let bridge = hall.is_none() && !under;
    let mut holes: Vec<Span> =
        flights.iter().map(|&(d, s)| if s > 0. { [d - FLIGHT * 0.72, d] } else { [d, d + FLIGHT * 0.72] }).collect();
    if bridge {
        holes.push([st.d - 1., st.d + 11.]);
    }
    let below = hall.is_none() || under;
    // Observations of one side stay on that side when the course reverses.
    let split = match st.layout.as_deref() {
        Some("twin") => st.side > 0.,
        Some("side") => st.side == -1. && matches!(st.siding.as_deref(), None | Some("through")),
        _ => false,
    };
    for &Apron { left, right, fence } in aprons {
        let w = right - left;
        let x = (left + right) / 2.;
        let active = left <= st.edge + 0.05 && right >= -st.edge - 0.05;
        let side = if left > 0. { 1. } else { -1. };
        let dir = if !split {
            0.
        } else if active {
            c.dir
        } else {
            -c.dir
        };
        let look = look(route, id, dir, form.beam);
        // The side of the wall, or away from the tracks.
        let outer = js::or(fence, side);
        let single = matches!(form.roof, Roof::Wing | Roof::Gull);
        let double = form.rows == 2;
        let r = if single {
            0.2
        } else if double {
            js::min(2.1, w / 2. - 1.62)
        } else {
            js::min(1.9, w * 0.21)
        };
        let section = Section { roof: form.roof, r, reach: w / 2. + 0.42 };
        for end in [a, z] {
            b.box_(Mat::CEMENT, end, x, (f - 0.51) / 2., w, f + 0.51, 0.16, 0x777875);
            b.box_(Mat::GRANITE, end, x, f - 0.085, w, 0.161, 0.18, 0xc9ccc8);
            for j in [0., 1., 2., 3.] {
                b.box_(Mat::STEEL, end, x, f + 0.19 + j * 0.31, w, 0.04, 0.04, 0x899197);
            }
            let n = js::ceil(w / 1.2);
            for j in js::through(0., n, 1.) {
                b.box_(Mat::STEEL, end, left + 0.043 + j * (w - 0.086) / n, f + 0.56, 0.05, 1.13, 0.06, 0x888d90);
            }
        }
        if fence != 0. {
            edge(b, st, if fence < 0. { left } else { right }, fence, a, z, f, &look, form);
        }
        if leaning {
            for &span in &roofs {
                lean(b, span, x, w, outer, &look);
            }
        } else if !whole {
            for &span in &roofs {
                canopy(b, span, x, form, section, &look, &holes);
            }
        }
        for &(d, s) in &flights {
            hall_stairs(b, x, f, d, s, labels, look.beam.unwrap_or(0x5c7f78));
        }
        if below {
            stairs(b, st, x, f, labels, false, VALLEY + 0.4, st.d);
            // Tiled parapet around the opening, Bupyeong and Juan photographs.
            if under {
                for s in [-1., 1.] {
                    b.box_(Mat::BASE, st.d, x + s * 1.15, f + 0.52, 0.13, 1.04, 14.1, look.tile.unwrap_or(0xc6c4bb));
                }
            }
        }
        let busy = |d: f64, m: f64| {
            flights.iter().any(|&(p, s)| {
                let [from, to] = span(p, p - s * (FLIGHT + 1.4));
                d > from - m && d < to + m
            }) || below && js::abs(d - st.d) < if bridge { 11. } else { 7.6 } + m
        };
        let beam = look.beam.unwrap_or(0xa9b1ac);
        for &[p, q] in &roofs {
            let n = js::max(1., js::round((q - p) / 9.6));
            let pitch = (q - p) / n;
            for i in js::upto(0., n, 1.) {
                let d = p + (i + 0.5) * pitch;
                let stair = busy(d, 0.3);
                if tall {
                    let u = js::abs(x - gap_at(c, st.d) / 2.);
                    let j = (1..RIB.len()).find(|&j| RIB[j][0] >= u).expect("a post under the barrel");
                    let ([p, y], [q, h]) = (RIB[j - 1], RIB[j]);
                    let top = y + (h - y) * ((u - p) / (q - p)) - 0.2;
                    for o in if stair { &[-1.52, 1.52][..] } else { &[0.] } {
                        post(b, d, x + o, f, top, &look, labels, flat);
                    }
                    continue;
                }
                if whole {
                    let u = x + if x < gap_at(c, st.d) / 2. { -1. } else { 1. } * if stair { w / 2. - 0.7 } else { 0. };
                    post(b, d, u, f, shed::EAVE + 0.5, &look, labels, flat);
                    continue;
                }
                if leaning {
                    post(b, d, x + outer * (w / 2. - 0.93), f, LEAN_WALL - 0.2, &look, labels, flat);
                    continue;
                }
                if form.splay && !stair {
                    splayed(b, d, x, f, section.height(1.72), &look);
                    continue;
                }
                let wing = if single && stair { section.height(1.52) - 0.16 } else { VALLEY - 0.32 };
                // Beside a flight the single row gives way to a pair of posts.
                let rows: &[f64] = if double {
                    &[-r, r]
                } else if stair {
                    &[-1.52, 1.52]
                } else {
                    &[0.]
                };
                for u in rows {
                    post(b, d, x + u, f, if double { VALLEY - 0.28 } else { wing }, &look, labels, flat);
                }
                if form.roof == Roof::Wing && !stair {
                    for o in [-1., 1.] {
                        let tip: Vector3 = b.coord(d, x + o * 1.72, section.height(1.72) - 0.16);
                        b.rod(Mat::PAINT, b.coord(d, x + o * 0.12, VALLEY - 1.05), tip, 0.05, beam, 0.11);
                    }
                }
                if !double && !single {
                    b.box_(Mat::PAINT, d, x, VALLEY - 0.19, 2. * r + 0.3, 0.25, 0.2, beam);
                }
            }
        }
        // Boards hang from the ridge or from the slab, midway between posts.
        let step = 9.6;
        let count = js::floor((z - a - 6.) / step);
        let first = (a + z) / 2. - (count - 1.) * step / 2.;
        for i in js::upto(0., count, 1.) {
            let d = first + i * step;
            if busy(d, 2.2) {
                continue;
            }
            let soffit = if tall {
                Some(RIB[2][1] - 0.6)
            } else if whole {
                Some(shed::EAVE + 0.9)
            } else if roofs.iter().any(|[p, q]| d > p + 1. && d < q - 1.) {
                Some(VALLEY + 0.5)
            } else {
                covered.iter().any(|[p, q]| d > *p && d < *q).then_some(SLAB - 0.2)
            };
            let kind = i % 4.;
            if kind == 1. || kind == 3. {
                timber_seat(b, d, if leaning { x + outer * (w / 2. - 0.52) } else { x }, f, look.bench.unwrap_or(0x8a5a35));
            }
            let Some(soffit) = soffit else { continue };
            let y = f + 2.72;
            if kind == 0. {
                b.box_(Mat::STEEL, d, x, y, 0.136, 0.78, 3.49, 0x4a5055);
                for o in [-1., 1.] {
                    b.box_(Mat::STEEL, d + o * 1.26, x, (y + soffit) / 2., 0.05, soffit - y, 0.05, 0x888d92);
                    if o != fence {
                        b.face(labels.name_for(o == st.side), d, x + o * (0.072 + flat), y, 3.38, 0.704, o * HALF, WHITE, 0.);
                    }
                }
            } else if kind == 2. && active {
                let screen = i % 8. == 2.;
                let sign = if screen { labels.led } else { labels.platform };
                let q = x - side * 0.55;
                b.box_(Mat::RUBBER, d, q, y, 2.49, if screen { 0.756 } else { 0.576 }, 0.17, 0x22272b);
                for o in [-1., 1.] {
                    b.face(sign, d + o * (0.091 + flat), q, y, 2.38, if screen { 0.67 } else { 0.484 }, if o > 0. { PI } else { 0. }, WHITE, 0.);
                    b.box_(Mat::STEEL, d, q + o * 0.83, (soffit + y) / 2., 0.035, soffit - y, 0.035, 0x74787b);
                }
            }
        }
    }
    for hall in [hall, form.second.as_ref()].into_iter().flatten() {
        hall_over(b, st, hall, aprons, f);
    }
    let lo = js::min_of(aprons.iter().map(|p| p.left));
    let hi = js::max_of(aprons.iter().map(|p| p.right));
    if st.layout.as_deref() != Some("twin") {
        let out = js::min(0., siding_at(c, st.d));
        let left = js::min(lo, out - 2.36);
        let right = js::max(hi, gap_at(c, st.d) - out + 2.36);
        let wide = if tall { 0.5 } else { 0. };
        b.sweep(Mat::CEMENT, a, z, &[P(left - wide, -1.36), P(left - wide, -0.42), P(right + wide, -0.42), P(right + wide, -1.36)], 0x767771, 2.2, 3.2);
        if tall {
            barrel(b, a, z, (left + right) / 2., (right - left) / 2. + wide - 0.17, &look(route, id, 0., None));
        } else if whole {
            // The frames take the survey of the station, without either side's.
            let plain = Look { beam: common.beam, ceiling: common.ceiling, ..look(route, id, 0., None) };
            hangar(b, a, z, left + 0.02, right - 0.02, form, &plain);
        }
        if bridge {
            overpass(b, st.d + 5., left, right, common.fascia.unwrap_or(0x2e5986), false);
        }
        catenary(b, st, left, right, false, false);
        return;
    }
    supports(a, z, |d, _| {
        let (gap, siding) = (gap_at(c, d), siding_at(c, d));
        let roads = [0., gap, siding, gap - siding];
        let left = js::min(lo, js::min_of(roads.iter().map(|x| x - 2.61)));
        let right = js::max(hi, js::max_of(roads.iter().map(|x| x + 2.61)));
        support(b, d, &roads, left, right);
    });
}
