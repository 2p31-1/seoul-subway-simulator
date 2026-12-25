//! Roof of Seongsu, over four tracks and two islands (1434, 19852, 19853 from
//! above; 25487, 25636, 25755, 46830 from the platforms). Every island has a
//! roof of its own with a gutter above the columns. The two rise to an open
//! slit between the inner tracks, and on the outside to a quarter round of
//! glass above the wall. The roof stops short of the platforms. Low white
//! canopies with green edges cover the rest in two steps.
//! Heights and lengths are estimates in metres from the photographs.
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_finish::Wall;
use crate::scene::way::{gap_at, siding_at};

const SHEET: Mat = mat("dangsan-skylight");
/// Half the slit between the two roofs.
const SLIT: f64 = 0.42;
const RIDGE: f64 = 8.5;
const GUTTER: f64 = 6.95;
const CREST: f64 = 7.9;
/// Foot of the quarter round, and how far it reaches inwards.
const SPRING: f64 = 5.05;
const ROUND: f64 = 2.3;
/// Length of a platform beyond the roof, and undersides of its two canopies.
const OPEN: f64 = 21.;
const LOW: [f64; 2] = [5., 4.25];

const BEIGE: u32 = 0xcdb98d;
const BLUE: u32 = 0x4c86d2;
const LINING: u32 = 0x39463f;
const CONCRETE: u32 = 0xa19f97;
const ZINC: u32 = 0xbac0bc;

/// Whether the new roof stands here.
pub fn seongsu_roofed(c: &Course, st: &Platform) -> bool {
    !WEB_LOOK && c.line.code.starts_with("K2") && st.stop.code == "211"
}
/// The branch course has only the short platform of its own trains, all of it
/// under the large roof.
fn half(st: &Platform) -> f64 {
    if st.half > 60. { st.half - OPEN } else { st.half }
}
/// Underside of the low canopy at `d`, or none below the large roof.
pub fn low_canopy(st: &Platform, d: f64) -> Option<f64> {
    let out = js::abs(d - st.d) - half(st);
    (out > 0.).then(|| LOW[(out > OPEN / 2.) as usize])
}
/// Cross section as distances from the middle and heights.
struct Section {
    middle: f64,
    wall: f64,
    line: Vec<(f64, f64)>,
}
impl Section {
    fn new(c: &Course, st: &Platform, lo: f64, hi: f64) -> Self {
        let gutter = js::abs(siding_at(c, st.d) - gap_at(c, st.d)) / 2.;
        let wall = (hi - lo) / 2. + 0.39;
        let mid = (SLIT + gutter) / 2.;
        let crest = wall - ROUND;
        let far = (gutter + crest) / 2.;
        let mut line = vec![(SLIT, RIDGE), (mid, (RIDGE + GUTTER) / 2.), (gutter, GUTTER), (far, (GUTTER + CREST) / 2.)];
        for i in 0..=6 {
            let t = PI * 0.5 * i as f64 / 6.;
            line.push((crest + ROUND * js::sin(t), SPRING + (CREST - SPRING) * js::cos(t)));
        }
        Self { middle: (lo + hi) / 2., wall, line }
    }
    fn height(&self, x: f64) -> f64 {
        let u = js::abs(x - self.middle);
        let Some(j) = self.line.iter().skip(1).position(|p| p.0 >= u) else { return SPRING };
        let ((l, a), (r, b)) = (self.line[j], self.line[j + 1]);
        a + (b - a) * js::max(0., (u - l) / (r - l))
    }
}
/// Height of the sheets above the rails at `x`.
pub fn seongsu_height(c: &Course, st: &Platform, lo: f64, hi: f64, x: f64) -> f64 {
    Section::new(c, st, lo, hi).height(x)
}

pub fn seongsu_shed(b: &Batch, st: &Platform, aprons: &[Apron], lo: f64, hi: f64, f: f64, steel: u32) {
    let c = &*b.course;
    let cut = Section::new(c, st, lo, hi);
    let (a, z) = (st.d - half(st), st.d + half(st));
    let bays = js::ceil((z - a) / 5.36);
    let pitch = (z - a) / bays;
    for k in [-1., 1.] {
        let x = |u: f64| cut.middle + k * u;
        for (j, pair) in cut.line.windows(2).enumerate() {
            let [(u, y), (v, h)] = [pair[0], pair[1]];
            let face = |drop: f64| [P(x(u), y - drop), P(x(v), h - drop)];
            match j {
                0 | 3 => {
                    b.sweep(SHEET, a, z, &face(0.), BEIGE, 1., 3.2);
                    b.sweep(SHEET, a, z, &face(0.03), 0xfff4d8, 1., 3.2);
                }
                1 | 2 => {
                    b.sweep(Mat::BASE, a, z, &face(0.), BLUE, 1., 3.2);
                    b.sweep(Mat::BASE, a, z, &face(0.05), LINING, 1., 3.2);
                }
                _ => b.sweep(Mat::GLASS, a, z, &face(0.), 0xc6d2cc, 1., 3.2),
            }
            // Purlins under the sheets, hoops in the round.
            let rows = if j < 4 { 4 } else { 1 };
            for i in 0..rows {
                let t = i as f64 / rows as f64;
                let (u, y) = (u + (v - u) * t, y + (h - y) * t);
                let bar = [P(x(u), y - 0.05), P(x(u), y - 0.15), P(x(u + 0.06), y - 0.15), P(x(u + 0.06), y - 0.05)];
                b.sweep(Mat::PAINT, a, z, &bar, steel, 1., 3.2);
            }
            for i in js::through(0., bays, 1.) {
                let d = a + i * pitch;
                b.rod(Mat::PAINT, b.coord(d, x(u), y - 0.2), b.coord(d, x(v), h - 0.2), 0.085, steel, 0.198);
                if i == bays {
                    continue;
                }
                let between: &[f64] = match j {
                    1 | 2 => &[],
                    0 | 3 => &[1. / 3., 2. / 3.],
                    _ => &[0.25, 0.5, 0.75],
                };
                for t in between {
                    let d = d + t * pitch;
                    b.rod(Mat::PAINT, b.coord(d, x(u), y - 0.05), b.coord(d, x(v), h - 0.05), 0.04, steel, 0.07);
                }
            }
            // Edge of the sheets at both ends: white by the slit, else green.
            for (d, out) in [(a, -0.1), (z, 0.1)] {
                let rgb = if j == 0 { 0xdfe1dc } else { steel };
                b.rod(Mat::PAINT, b.coord(d + out, x(u), y - 0.06), b.coord(d + out, x(v), h - 0.06), 0.2, rgb, 0.26);
            }
        }
        // White lip along the slit, dark gutter, green rail on the crest.
        let lip = [P(x(SLIT), RIDGE - 0.2), P(x(SLIT), RIDGE + 0.14), P(x(SLIT + 0.2), RIDGE + 0.12), P(x(SLIT + 0.2), RIDGE - 0.02)];
        b.sweep(Mat::PAINT, a, z, &lip, 0xe3e4df, 1., 3.2);
        let (gutter, crest) = (cut.line[2].0, cut.line[4].0);
        let trough = [P(x(gutter - 0.22), GUTTER + 0.075), P(x(gutter), GUTTER + 0.03), P(x(gutter + 0.22), GUTTER + 0.075)];
        b.sweep(Mat::BASE, a, z, &trough, 0x4a4d4c, 1., 3.2);
        let rail = [P(x(crest - 0.09), CREST - 0.03), P(x(crest - 0.09), CREST + 0.07), P(x(crest + 0.09), CREST + 0.07), P(x(crest + 0.09), CREST - 0.03)];
        b.sweep(Mat::PAINT, a, z, &rail, steel, 1., 3.2);

        side_wall(b, cut.middle, k, cut.wall, f, steel, [a, z], bays);
        hall_side(b, st, cut.middle, k, cut.wall);
        for (from, to) in [(st.d - st.half, a), (z, st.d + st.half)] {
            if to - from < 1. {
                continue;
            }
            open_wall(b, x(cut.wall), k, f, [from, to], from > st.d);
        }
    }
    // Bearers under the roof for the registration hangers.
    let (gap, siding) = (gap_at(c, st.d), siding_at(c, st.d));
    for x in [0., gap, siding, gap - siding] {
        let y = cut.height(x) - 0.3;
        b.sweep(Mat::STEEL, a, z, &[P(x - 0.105, y + 0.09), P(x - 0.105, y - 0.05), P(x + 0.105, y - 0.05), P(x + 0.105, y + 0.09)], steel, 1., 3.2);
    }
    for apron in aprons.iter().filter(|_| half(st) < st.half) {
        for s in [-1., 1.] {
            canopies(b, st, apron, s, steel);
        }
    }
}
/// Brown brick, a window band and cream panels, split by green rails.
#[allow(clippy::too_many_arguments)]
fn side_wall(b: &Batch, middle: f64, k: f64, wall: f64, f: f64, steel: u32, [a, z]: [f64; 2], bays: f64) {
    let wall = middle + k * wall;
    let (sill, head, top) = (f + 1.12, f + 2.5, SPRING);
    let pitch = (z - a) / bays;
    parapet(b, wall, k, sill, a, z);
    b.sweep(Mat::GLASS, a, z, &[P(wall, sill), P(wall, head)], 0xc6d6d4, 1., 3.2);
    b.sweep(Mat::BASE, a, z, &[P(wall - k * 0.05, head), P(wall - k * 0.05, top)], 0xe6e3d0, 1., 3.2);
    // Grey slats outside of the panels.
    let slats = 7;
    for i in 0..slats {
        let y = head + (top - head) * i as f64 / slats as f64;
        let h = (top - head) / slats as f64;
        b.sweep(Mat::BASE, a, z, &[P(wall + k * 0.075, y), P(wall + k * 0.03, y + h * 0.92)], 0xb4b6ae, 1., 3.2);
    }
    for (y, h) in [(sill, 0.05), (f + 1.72, 0.075), (head, 0.055), ((head + top) / 2., 0.09), (top - 0.06, 0.055)] {
        let rail = [P(wall - k * 0.1, y - h), P(wall - k * 0.1, y + h), P(wall + k * 0.055, y + h)];
        b.sweep(Mat::STEEL, a, z, &rail, steel, 1., 3.2);
    }
    for i in js::through(0., bays, 1.) {
        let d = a + i * pitch;
        b.box_(Mat::PAINT, d, wall - k * 0.06, (top + sill) / 2., 0.24, top - sill, 0.215, steel);
        if i == bays {
            continue;
        }
        for j in js::upto(1., 4., 1.) {
            let at = d + j * pitch / 4.;
            b.box_(Mat::BASE, at, wall, (head + sill) / 2., 0.085, head - sill, 0.068, ZINC);
            b.box_(Mat::BASE, at, wall - k * 0.055, (head + top) / 2., 0.014, top - head, 0.022, 0x9d9b8b);
        }
    }
}
/// Brick towards the track, weathered concrete towards the street.
fn parapet(b: &Batch, wall: f64, k: f64, sill: f64, a: f64, z: f64) {
    let inner = wall - k * 0.146;
    b.sweep(Mat::CEMENT, a, z, &[P(wall + k * 0.08, -1.23), P(wall + k * 0.08, sill), P(inner, sill)], CONCRETE, 1.85, 3.2);
    b.sweep(Wall::Brick.material(), a, z, &[P(inner, -1.23), P(inner, sill)], 0xa9714c, Wall::Brick.pitch(), 3.2);
}
/// Beside the low canopies only the parapet goes on (1434). At the Konkuk end
/// it carries a grey noise barrier on posts (19852).
fn open_wall(b: &Batch, wall: f64, k: f64, f: f64, [a, z]: [f64; 2], late: bool) {
    let sill = f + 1.12;
    parapet(b, wall, k, sill, a, z);
    let east = (b.frame(z).x > b.frame(a).x) == late;
    if !east {
        return;
    }
    let top = sill + 1.75;
    for i in 0..6 {
        let y = sill + 0.05 + i as f64 * 0.28;
        b.sweep(Mat::BASE, a, z, &[P(wall + k * 0.04, y), P(wall - k * 0.01, y + 0.26)], 0xb9bdba, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(wall - k * 0.05, y), P(wall - k * 0.05, y + 0.27)], 0xa7aba8, 1., 3.2);
    }
    for d in js::through(a + 0.2, z - 0.2, 2.55) {
        b.box_(Mat::STEEL, d, wall, (sill + top) / 2., 0.14, top - sill, 0.12, 0x9ba09e);
        // Tips bend towards the street.
        b.rod(Mat::STEEL, b.coord(d, wall, top), b.coord(d, wall + k * 0.38, top + 0.55), 0.06, 0x9ba09e, 0.);
    }
}
/// Fascia under the platform edge and the windows of the hall below.
fn hall_side(b: &Batch, st: &Platform, middle: f64, k: f64, wall: f64) {
    let wall = middle + k * wall;
    let (a, z) = (st.d - st.half, st.d + st.half);
    b.sweep(Mat::CEMENT, a, z, &[P(wall, -0.91), P(wall, -1.48), P(wall - k * 0.75, -1.48)], 0x888a88, 1.85, 3.2);
    let length = 69.;
    let (a, z) = (st.d - length, st.d + length);
    b.sweep(Mat::BASE, a, z, &[P(wall - k * 0.22, -1.48), P(wall - k * 0.22, -4.93), P(middle, -4.93)], 0xc4c1b4, 1., 3.2);
    b.sweep(Mat::STEEL, a, z, &[P(wall, -2.09), P(wall, -3.88)], 0x486068, 1., 3.2);
    for j in js::through(-length, length, 1.73) {
        b.box_(Mat::BASE, st.d + j, wall, -2.98, 0.088, 1.83, 0.075, ZINC);
    }
}
/// Two flat canopies, the outer one a step lower.
fn canopies(b: &Batch, st: &Platform, apron: &Apron, s: f64, steel: u32) {
    let (l, r) = (apron.left + 0.25, apron.right - 0.25);
    let (mid, wide) = ((l + r) / 2., r - l);
    let start = st.d + s * half(st);
    for (i, under) in LOW.into_iter().enumerate() {
        let ends = [start + s * i as f64 * OPEN / 2., start + s * (i as f64 + 1.) * OPEN / 2.];
        let (a, z) = (js::min(ends[0], ends[1]), js::max(ends[0], ends[1]));
        let top = under + 0.34;
        b.sweep(Mat::BASE, a, z, &[P(l, top), P(r, top)], 0xc9ccc9, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(l, under), P(r, under)], 0x9aa39d, 1., 3.2);
        for (x, out) in [(l, -1.), (r, 1.)] {
            b.sweep(Mat::PAINT, a, z, &[P(x, under - 0.04), P(x + out * 0.03, under - 0.04), P(x + out * 0.03, top + 0.06), P(x, top + 0.06)], steel, 1., 3.2);
        }
        // The step up to the inner canopy is a white panel over a green edge.
        let drop = if i == 0 { 0. } else { LOW[0] - under };
        b.box_(Mat::PAINT, ends[1], mid, (under + top) / 2., wide + 0.06, top - under + 0.1, 0.06, steel);
        if drop > 0. {
            b.box_(Mat::BASE, ends[0] + s * 0.05, mid, top + drop / 2. - 0.17, wide, drop, 0.06, 0xb9bdba);
        }
        for d in js::through(a + 1.2, z - 0.4, 2.6) {
            b.box_(Mat::PAINT, d, mid, under - 0.06, wide - 0.1, 0.12, 0.08, steel);
        }
    }
}

#[cfg(test)]
mod seongsu_tests {
    use super::*;

    /// 승강장 기둥 위가 골이고 두 지붕의 안쪽과 바깥쪽이 높다. 어디도 전차선 보에 닿지 않는다.
    #[test]
    fn seongsu_roof_clears_the_wires() {
        use crate::seoul::network::{Database, departure, seoul_network};
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
        crate::seoul::city::set_source_dir(format!("{root}native/assets"));
        let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
        let net = std::sync::Arc::new(seoul_network(&db));
        for (code, dir) in [("K2", 1.), ("K2", -1.), ("K2S", 1.), ("K2S", -1.)] {
            let line = net.iter().find(|l| l.code == code).unwrap();
            let at = line.stops.iter().position(|s| s.name == if dir > 0. { "성수" } else if code == "K2" { "성수" } else { "신설동" }).unwrap();
            let (plan, tracks) = departure(&db, code, at, dir, None, None);
            let c = Course::new(&plan.line, plan.dir, &tracks);
            let st = c.stations.iter().find(|s| s.stop.name == "성수").unwrap();
            let (gap, siding) = (gap_at(&c, st.d), siding_at(&c, st.d));
            let roads = [0., gap, siding, gap - siding];
            let lo = js::min_of(roads) - st.edge;
            let hi = js::max_of(roads) + st.edge;
            let cut = Section::new(&c, st, lo, hi);
            assert!(cut.line.windows(2).all(|p| p[0].0 < p[1].0 + 1e-9), "단면이 되돌아간다");
            for x in roads {
                assert!(cut.height(x) - 0.3 > 6.45, "{code} {x}: {}", cut.height(x));
            }
            assert!(cut.height(siding / 2.) < cut.height(0.) && cut.height(siding / 2.) < cut.height(siding));
            assert!(half(st) > 40.);
        }
    }
}
