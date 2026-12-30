//! src/scene/incheon-terminal.ts
use crate::scene::open_concrete;
use crate::scene::props::placing::platform as fittings;
use super::platform_details::{platform_details, PlatformDetails};
use super::station_survey::station_survey;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::smoothstep;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::track_boards::hang_track_boards;
use crate::scene::catenary::{support, supports_on};
use crate::scene::gates::Gates;
use crate::scene::geometry::*;
use crate::scene::open_station::{Bench, station_doors};
use crate::scene::platform_finish::OPEN_PAVING;
use crate::scene::signs::Signs;
use crate::scene::stations::incheon_front::incheon_front;
use crate::scene::stations::korail_boards::RIM;
use crate::scene::stations::street_face::StreetFace;
use crate::scene::turnout::{Axis, junction};
use crate::scene::way::rails;
use crate::seoul::track_spacing::spacing;
use std::sync::Arc;

// Distances along the terminal increase towards the ticket hall. Datum is
// the formation centre on track 1, 100 m before OSM node 5902085994.
// Buffer nodes 2394400586, 2394400540 and 2394400539 project to +118.2,
// +182.5 and +182.6 m. The rebuilt track 2 boarding area is 80 m closer
// to the hall than stop node 5204562065 (NIB, youtube.com/watch?v=Xfu1MQ4NKJA).
pub const OFFSET: f64 = 64.3;
const THROAT: f64 = -197.;
const CLEARANCE: f64 = 118.2;
/// 1번과 2번 선로 사이의 섬이 시작하고 끝나는 자리.
const ISLAND: [f64; 2] = [-105., 196.3];

const ICE: u32 = 0xe1e5e4;
const NAVY: u32 = 0x164789;
const METAL: u32 = 0x788081;

fn origin(c: &Course, st: &Platform) -> f64 {
    st.d + (if c.dir < 0. { OFFSET } else { 0. })
}

/// The things under the roofs are counted from the middle of track 2 in both
/// directions. The trains out and back stop 64 m apart.
pub fn incheon_access(c: &Course, st: &Platform) -> f64 {
    origin(c, st) + c.dir * OFFSET
}

/// 1번과 2번 선로 사이에 그려지는 섬의 두 끝, 선로를 따라 잰 거리. 두 선로의 열차가 64 m 어긋나 서므로
/// (`map::set_back`) 섬은 1번 선로의 정차점에서 앞뒤로 같은 길이가 아니다.
pub fn incheon_island(c: &Course, st: &Platform) -> [f64; 2] {
    let [a, z] = ISLAND.map(|u| origin(c, st) + c.dir * u);
    [js::min(a, z), js::max(a, z)]
}

/// The station at the Incheon end of the course.
fn end_station(c: &Course) -> &Platform {
    &c.stations[if c.dir > 0. { c.stations.len() - 1 } else { 0 }]
}
pub fn incheon_start(c: &Course) -> Option<f64> {
    if c.line.code != "K1" {
        return None;
    }
    let st = end_station(c);
    (st.stop.code == "161").then(|| origin(c, st) + c.dir * THROAT)
}

pub fn incheon_gap(c: &Course, st: &Platform, d: f64, base: f64) -> f64 {
    let u = (d - origin(c, st)) * c.dir;
    base + (2. * st.edge + st.width.unwrap() - base) * smoothstep(THROAT, -105., u)
}

/// The spur beside track 2 or 3, where it is drawn.
pub fn incheon_spur(c: &Course, d: f64) -> Option<f64> {
    let start = incheon_start(c)?;
    if (d - start) * c.dir < 0. {
        return None;
    }
    let st = end_station(c);
    let main = if c.dir > 0. { incheon_gap(c, st, d, spacing(c, d)) } else { 0. };
    Some(main + c.dir * 4.32 * smoothstep(THROAT, -99., (d - origin(c, st)) * c.dir))
}

// Local x is positive from track 1 to track 3. Reverse the whole plan,
// including the spur and concourse, when driving out of the station.
#[derive(Clone, Copy)]
struct Road {
    x: f64,
    centre: f64,
    /// Where the buffers stand.
    face: f64,
}
struct Layout {
    dir: f64,
    zero: f64,
    gap: f64,
    roads: [Road; 3],
}
impl Layout {
    fn at(&self, u: f64) -> f64 {
        self.zero + self.dir * u
    }
    fn x(&self, q: f64) -> f64 {
        if self.dir > 0. { q } else { self.gap - q }
    }
}
fn layout(c: &Course, st: &Platform, gap: f64) -> Layout {
    let road = Road { x: 0., centre: 0., face: 0. };
    let mut g = Layout { dir: c.dir, zero: origin(c, st), gap, roads: [road; 3] };
    g.roads = [(0., 0.), (gap, OFFSET), (gap + 4.32, OFFSET)].map(|(q, centre)| Road {
        x: g.x(q),
        centre: g.at(centre),
        face: g.at(centre + CLEARANCE),
    });
    g
}

/// `way::rails`, or a stand-in in comparisons.
type Rails<'a> = &'a dyn Fn(&Batch, f64, f64, bool, u8, Option<Axis>);
pub fn incheon_track(b: &Batch, a: f64, z: f64) {
    lay_track(b, a, z, &rails);
}
fn lay_track(b: &Batch, a: f64, z: f64, rails: Rails) {
    let c = &b.course;
    let dir = c.dir;
    let st = end_station(c);
    let g = layout(c, st, 2. * st.edge + st.width.unwrap());
    let (at, x, zero) = (|u: f64| g.at(u), |q: f64| g.x(q), g.zero);
    // Beyond the buffers there is a level pedestrian connection between
    // both platforms. Keep the overhead contact lines out of this area too.
    let lo = if dir > 0. { a } else { js::max(a, at(188.)) };
    let hi = if dir > 0. { js::min(z, at(188.)) } else { z };
    if hi <= lo {
        return;
    }
    let gap = |d: f64| incheon_gap(c, st, d, spacing(c, d));
    let main = |d: f64| if dir > 0. { gap(d) } else { 0. };
    // Spur 317148744 diverges about 197 m before the datum. The pair of
    // crossovers to the remaining yard is outside this three-track model.
    let spur = |d: f64| incheon_spur(c, d).unwrap_or_else(|| main(d));
    let first = |d: f64| if dir > 0. { 0. } else { gap(d) };
    let tracks: [&dyn Fn(f64) -> f64; 3] = [&first, &main, &spur];
    for (i, Road { x: q, face, .. }) in g.roads.into_iter().enumerate() {
        let start = if dir > 0. { a } else { js::max(a, face - 2.26) };
        let end = if dir > 0. { js::min(z, face + 2.26) } else { z };
        if end > start {
            rails(b, start, end, i != usize::from(dir <= 0.), 0, Some(tracks[i]));
        }
        if face >= a && face < z {
            crate::scene::props::placing::incheon_stop(b, face, q, dir);
            if !crate::material::WEB_LOOK && i == 1 {
                crate::scene::props::placing::stones_before(b, face, q, dir);
            }
        }
    }
    let toe = at(THROAT);
    if toe >= a && toe < z {
        junction(b, toe, at(-99.), &main, &spur);
    }
    let mut edges = [x(-4.), x(25.)];
    edges.sort_by(f64::total_cmp);
    b.sweep(Mat::STONE, lo, hi, &[P3(edges[0], -0.53, 0.61), P3(edges[1], -0.53, 0.61)], 0xafa99c, 1.7, 3.2);
    supports_on(&b.course, lo, hi, |d, _| {
        let u = (d - zero) * dir;
        if u > OFFSET + CLEARANCE {
            return;
        }
        let all = [first(d), main(d), spur(d)];
        let mut axes = &all[..];
        if u > CLEARANCE {
            axes = &all[1..];
        }
        let east = x(if u > 121. { 2.1 } else { -2.82 });
        let west = x(24.5);
        support(b, d, axes, js::min(east, west), js::max(east, west));
    });
}

fn draw_panel(p: &Pen, w: f64, h: f64, n: f64) {
    p.set_fill_style(if n != 0. { css("#163b72") } else { css("#e4e2d9") });
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(if n != 0. { css("#fff") } else { css("#123869") });
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(&["Noto Sans KR Variable", "sans-serif"], 700, if n != 0. { 146. } else { 107. }));
    p.fill_text(&if n != 0. { js::string(n) } else { "인  천  역".into() }, w / 2., if n != 0. { h * 0.48 } else { 62. }, None);
    if n == 0. {
        p.set_font(Font::new(&["Inter Variable", "sans-serif"], 600, 42.));
        p.fill_text("Incheon Station", w / 2., 150., None);
    }
}

fn panel(b: &Batch, n: f64) -> Mat {
    let name = format!("incheon-plate-{n}");
    let key = mat(&name);
    if !b.kit.has(key) {
        let tex = canvas_map(if n != 0. { 192. } else { 1024. }, 192., |p, w, h| draw_panel(p, w, h, n));
        b.kit.sign(&name, &Arc::new(tex), 0.68);
    }
    b.own_sign(key);
    key
}

// A shallow folded metal roof, with the suspended signs in the central
// aisle. Dimensions and the spacing of the trusses are visual estimates.
fn canopy(b: &Batch, st: &Platform, a: f64, z: f64, m: f64, w: f64, f: f64, labels: &Signs, bench: Bench, third: bool, detail: PlatformDetails) {
    let dir = b.course.dir;
    let round = detail.round == Some(true);
    let plinth = detail.base_height.unwrap_or(0.52);
    let h = 5.16;
    let l = m - w / 2.;
    let r = m + w / 2.;
    // Over tracks 1 and 2 the sheets rise from the row of posts to both edges
    // (#2963, #46652, #4349). No photograph shows the section over track 3.
    let valley = !third && !crate::material::WEB_LOOK;
    let top = |x: f64| {
        let t = js::min(1., js::abs(x - m) / (w / 2.));
        h + if valley { 0.55 * t } else { 0.42 * (1. - t) }
    };
    let ridge = top(m) - if valley { 0.14 } else { 0.17 };
    b.sweep(open_concrete::roof(b), a, z, &[P(l, top(l) - 0.14), P(l, top(l)), P(m, top(m)), P(r, top(r)), P(r, top(r) - 0.14)], ICE, 1., 3.2);
    b.sweep(Mat::BASE, a, z, &[P(r, top(r) - 0.14), P(m, ridge), P(l, top(l) - 0.14)], detail.ceiling.unwrap_or(ICE), 1., 3.2);
    // What hangs on the eaves goes up with them.
    let up = top(l) - h;
    for x in [l, r] {
        let h = h + up;
        b.sweep(Mat::PAINT, a, z, &[P(x, h + 0.04), P(x, h - 0.23)], NAVY, 1., 3.2);
        b.sweep(Mat::STEEL, a, z, &[P(x, h - 0.23), P(x, h - 0.26)], METAL, 1., 3.2);
    }
    for d in js::upto(a + 0.8, z, 1.25) {
        for s in [-1., 1.] {
            b.rod(Mat::STEEL, b.coord(d, m, top(m) + 0.016), b.coord(d, m + s * w * 0.5, h + up + 0.018), 0.017, 0xabb4b7, 0.027);
        }
    }
    for x in [m - w * 0.24, m + w * 0.24] {
        let h = h + up * 0.3;
        b.sweep(Mat::BASE, a, z, &[P(x - 0.095, h - 0.08), P(x + 0.095, h - 0.08)], METAL, 1., 3.2);
        for d in js::upto(a + 3., z - 2., 5.) {
            b.box_(Mat::STEEL, d, x, h - 0.19, 0.19, 0.086, 2.62, METAL);
            b.box_(Mat::LAMP, d, x, h - 0.25, 0.135, 0.042, 2.54, 0xfff9eb);
        }
    }
    // Behind track 3 there is a fence instead of a track.
    let fence = if third { dir } else { 0. };
    let eaves = fittings::Edges { from: a, to: z, left: l, right: r, fence, access: incheon_access(&b.course, st), floor: f };
    fittings::cameras(b, &st.stop.code, &eaves, |u| if valley { top(u) - 0.14 } else { h - 0.14 });
    for (j, t) in js::upto(3., z - a - 1., 10.).enumerate() {
        let d = if dir > 0. { a + t } else { z - t };
        if round {
            b.pole(Mat::TILE, d, m, (f + h) / 2., 0.298, h - f, detail.post_color.unwrap_or(ICE));
            b.pole(Mat::BASE, d, m, f + plinth / 2., 0.306, plinth, detail.base.unwrap_or(0x373336));
        } else {
            b.box_(Mat::PAINT, d, m, (f + h) / 2., 0.24, h - f, 0.28, ICE);
            b.box_(Mat::CEMENT, d, m, f + 0.26, 0.41, 0.52, 0.43, 0xa8acac);
            b.box_(Mat::PAINT, d, m, f + 0.62, 0.25, 0.2, 0.29, NAVY);
        }
        b.upright(d, m, if round { 0.3 } else { 0.21 }, f);
        for s in [-1., 1.] {
            if valley {
                // Deep arms leave the head of the post.
                b.rod(Mat::BASE, b.coord(d, m, h - 0.3), b.coord(d, m + s * w * 0.49, h + up - 0.24), 0.08, detail.beam.unwrap_or(METAL), 0.2);
            } else {
                b.rod(Mat::BASE, b.coord(d, m, f + 2.52), b.coord(d, m + s * w * 0.38, h - 0.055), 0.071, detail.beam.unwrap_or(ICE), 0.131);
                b.rod(Mat::STEEL, b.coord(d, m, h + 0.14), b.coord(d, m + s * w * 0.49, h - 0.09), 0.072, detail.beam.unwrap_or(METAL), 0.115);
            }
            b.face(labels.pole, d, m + s * (b.print_gap(d) + if round { 0.304 } else { 0.125 }), f + 1.62, 0.36, 0.49, s * HALF, 0xffffff, 0.);
        }
        if j % 3 == 0 {
            // The board of the other platforms of Line 1 (3542).
            let y = f + 2.68;
            b.box_(Mat::BASE, d + dir * 3., m, y, 0.136, 0.876, 2.51, RIM);
            for s in [-1., 1.] {
                b.face(labels.name_for(s == 1.), d + dir * 3., m + s * (0.072 + b.grid_gap(d)), y, 2.4, 0.8, s * HALF, 0xffffff, 0.);
            }
            for k in [-1., 1.] {
                b.box_(Mat::STEEL, d + dir * 3. + k * 0.9, m, (y + 0.43 + h) / 2., 0.04, h - y - 0.43, 0.043, METAL);
            }
        } else if !third && j % 3 == 1 {
            hang_track_boards(b, st, labels, d + dir * 4., [m - w / 2., m + w / 2., 0.], f, &|u| if valley { top(u) - 0.14 } else { h }, 0.);
        } else if !third {
            for s in [-1., 1.] {
                bench(d + dir * 4., m - s * 0.39, s);
            }
        }
    }
}

// Low street-facing buildings, OSM 1161626606 and 231020897. The exit
// is to the east of the island with a level path behind the first buffer.
fn concourse(b: &Batch, g: &Layout, f: f64, labels: &Signs) {
    let (at, x) = (|u: f64| g.at(u), |q: f64| g.x(q));
    let dir = b.course.dir;
    let face = if dir > 0. { 0. } else { PI };
    let tan = 0xddd9cd;
    let stone = 0xb3ada0;
    let building = |a: f64, z: f64, left: f64, right: f64, h: f64| {
        let d = at((a + z) / 2.);
        let m = x((left + right) / 2.);
        let length = z - a;
        let w = right - left;
        b.box_(Mat::BASE, d, m, f + h / 2. - 0.45, w, h + 0.9, length, tan);
        b.box_(Mat::BASE, d, m, f + h + 0.08, w + 0.35, 0.28, length + 0.34, stone);
        b.box_(Mat::PAINT, d, m, f + h + 0.27, w + 0.36, 0.11, length + 0.36, ICE);
        b.box_(Mat::CEMENT, d, m, 0.17, w + 0.08, 2.08, length + 0.08, 0x797970);
        b.box_(Mat::BASE, d, x(right + 0.06), f + 3.4, 0.16, 0.14, length, stone);
        b.box_(Mat::PAINT, d, x(right + 0.1), f + 3.3, 0.11, 0.08, length, NAVY);
        for q in js::upto(left + 1.35, right - 1., 2.3) {
            if q > -3.6 && a == 133. {
                continue;
            }
            b.box_(Mat::STEEL, at(a - 0.067), x(q), f + 4.34, 1.72, 1.66, 0.13, METAL);
            for k in [-1., 1.] {
                b.box_(Mat::GLASS, at(a - 0.14), x(q + k * 0.4), f + 4.34, 0.742, 1.51, 0.05, 0x506375);
            }
        }
        for u in js::upto(a + 1.45, z - 1., 2.5) {
            b.box_(Mat::BASE, at(u), x(right + 0.07), f + 2.74, 0.17, 5.48, 0.22, 0xe7e2d6);
            b.box_(Mat::RUBBER, at(u - 1.23), x(right + 0.02), f + 4.41, 0.04, 1.6, 1.9, 0x454e52);
            for side in [-1., 1.] {
                b.box_(Mat::GLASS, at(u - 1.23 + side * 0.45), x(right + 0.058), f + 4.4, 0.054, 1.44, 0.83, 0xb0ccd5);
            }
            b.box_(Mat::BASE, at(u - 1.23), x(right + 0.2), f + 3.21, 0.43, 0.083, 2.29, ICE);
            b.box_(Mat::LAMP, at(u - 1.23), x(right + 0.24), f + 3.158, 0.106, 0.031, 1.32, 0xfff6d5);
        }
    };
    building(94., 133., -17., -3.5, 5.75);
    if WEB_LOOK {
        building(133., 191., -11., 1.18, 6.1);
    } else {
        // The house itself, with the annex and the low row to the south of it.
        building(133., 163., -10.6, 1.18, 6.7);
        building(163., 173., -8., 1.18, 5.4);
        incheon_front(&StreetFace::new(b, at(148.), x(-11.), -dir, &|_| 0.));
    }
    for u in [98., 109., 119.] {
        b.box_(Mat::STEEL, at(u), x(-3.39), f + 1.66, 0.104, 1.13, 3.18, METAL);
        for i in js::range_to(-1., 1.) {
            b.box_(Mat::GLASS, at(u + i), x(-3.32), f + 1.66, 0.05, 1.04, 0.95, 0x658593);
        }
        b.box_(Mat::CEMENT, at(u), x(-3.28), f + 1.03, 0.44, 0.084, 3.29, 0xb4b4ad);
    }
    for u in [138., 153., 171., 185.] {
        b.box_(Mat::STEEL, at(u), x(1.24), f + 1.45, 0.163, 2.9, 4.33, METAL);
        for j in js::range(0., 4.) {
            let d = at(u + 1.5625 - j * 1.042);
            b.box_(Mat::GLASS, d, x(1.341), f + 1.52, 0.038, 2.6, 0.965, 0x88a3a9);
            b.box_(Mat::PAINT, d, x(1.364), f + 1.13, 0.016, 0.082, 0.965, NAVY);
        }
        b.face(labels.exit, at(u), x(1.363), f + 2.56, 2.46, 0.62, dir * HALF, 0xffffff, 0.);
    }
    for u in [101., 113., 125.] {
        b.box_(Mat::BASE, at(u), x(-12.4), f + 6.41, 3.6, 0.64, 3.8, METAL);
        for i in js::range_to(-4., 4.) {
            b.box_(Mat::STEEL, at(u + i * 0.39), x(-12.4), f + 6.751, 3.2, 0.052, 0.119, 0x343a3b);
        }
    }
    for j in js::range(0., 5.) {
        let q = -2.98 + j * 0.91;
        b.box_(Mat::RUBBER, at(132.94), x(q), f + 1.41, 0.83, 2.83, 0.09, 0x26353d);
        b.box_(Mat::GLASS, at(132.87), x(q), f + 1.5, 0.734, 2.46, 0.04, 0x819da3);
        b.box_(Mat::STEEL, at(132.84), x(q), f + 1.05, 0.78, 0.068, 0.057, METAL);
    }
    b.box_(Mat::BASE, at(131.15), x(-0.98), f + 3.17, 5.45, 0.24, 3.84, stone);
    b.box_(Mat::LAMP, at(130.), x(-0.98), f + 3.02, 3.01, 0.047, 0.17, 0xfff5e1);
    b.face(labels.exit, at(130.88), x(-0.98), f + 2.676, 2.5, 0.621, face, 0xffffff, 0.);
    let name = panel(b, 0.);
    b.face(name, at(93.91), x(-8.), f + 2.11, 6.63, 1.244, face, 0xffffff, 0.);
    b.face(name, at(132.81), x(-1.1), f + 4.61, 4.5, 0.844, face, 0xffffff, 0.);
    if WEB_LOOK {
        b.face(name, at(162.), x(-11.06), f + 4.52, 8.2, 1.54, -dir * HALF, 0xffffff, 0.);
    }
    for u in [145., 162., 179.] {
        b.box_(Mat::BASE, at(u), x(1.28), f + 1.71, 0.15, 2.14, 3.45, METAL);
        b.face(
            if u == 162. { labels.map } else { labels.exit },
            at(u),
            x(1.37),
            f + 1.71,
            3.31,
            if u == 162. { 1.94 } else { 0.812 },
            dir * HALF,
            0xffffff,
            0.,
        );
    }
    // Overhead monorail station at the end of the concourse, ways
    // 863219616/7. Model just the glazed envelope adjoining the forecourt.
    b.box_(Mat::CEMENT, at(204.), x(6.5), 7.39, 9., 15.83, 12., 0xb1b5b3);
    b.box_(Mat::BASE, at(214.5), x(25.), 8.73, 46., 9.97, 19., 0x71838e);
    b.box_(Mat::PAINT, at(214.5), x(25.), 13.88, 46.46, 0.34, 19.38, ICE);
    for j in js::range(0., 23.) {
        let q = x(3. + j * 2.);
        b.box_(Mat::GLASS, at(204.96), q, 9.67, 1.89, 5.92, 0.071, 0x83a6b3);
        b.box_(Mat::STEEL, at(204.88), q, 9.71, 0.086, 6.12, 0.084, METAL);
        if j % 4. == 2. {
            b.pole(Mat::CEMENT, at(210.), q, 1.43, 0.51, 5.32, 0xbebfb9);
        }
    }
}

pub fn incheon_terminal(b: &Batch, st: &Platform, labels: &Signs, f: f64, gap: f64, leaves: [&Batch; 2], bench: Bench, steps: &Batch) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let c = &b.course;
    let t = &c.line.train;
    let dir = c.dir;
    let e = st.edge;
    let g = layout(c, st, gap);
    let (at, x) = (|u: f64| g.at(u), |q: f64| g.x(q));
    let side = gap + 4.32 + e;
    let slab = |u: f64, v: f64, l: f64, r: f64| {
        let a = js::min(at(u), at(v));
        let z = js::max(at(u), at(v));
        let left = js::min(x(l), x(r));
        let right = js::max(x(l), x(r));
        b.sweep(
            Mat::CEMENT,
            a,
            z,
            &[P3(left, -0.56, 0.32), P3(left, f - 0.13, 0.64), P3(right, f - 0.13, 0.64), P3(right, -0.56, 0.32)],
            0x9c9a91,
            1.5,
            3.2,
        );
        b.sweep(OPEN_PAVING, a, z, &[P(left, f - 0.15), P(left, f), P(right, f), P(right, f - 0.15)], survey.floor.unwrap_or(0xf4f4ee), 2.1, 3.2);
        for d in [a, z] {
            b.box_(Mat::CEMENT, d, (left + right) / 2., (f - 0.56) * 0.5, right - left, f + 0.56, 0.022, 0xabab9e);
        }
    };
    // Island ways 231020827 + 625094674 and side platform 625094675.
    slab(ISLAND[0], ISLAND[1], e, gap - e);
    slab(-41., 196.3, side, side + 6.41);
    slab(191.7, 196.3, gap - e, side);
    slab(121., 133., -3.49, e);
    slab(133., 191., 1.18, e);
    // Tactile connecting route behind both buffer frames.
    let guide = |u: f64, v: f64, q: f64| {
        b.sweep(
            open_concrete::tactile(b, Mat::RIBS, true),
            js::min(at(u), at(v)),
            js::max(at(u), at(v)),
            &[P(x(q) - 0.15, f + 0.014), P(x(q) + 0.15, f + 0.014)],
            0xffdb84,
            0.3,
            3.2,
        );
    };
    guide(87., 194., 4.06);
    guide(124., 132., -1.04);
    guide(110., 194., side + 1.36);
    for [u, l, r] in [[124., -1.04, 4.06], [194., 4.06, side + 1.36]] {
        b.box_(Mat::RIBS, at(u), x((l + r) / 2.), f + 0.0045, r - l, 0.009, 0.304, 0xffdb84);
        for q in [l, r] {
            b.box_(Mat::BUMPS, at(u), x(q), f + 0.0105, 0.45, 0.012, 0.45, 0xffdf85);
        }
    }
    for [u, l, r] in [[-105., e, gap - e], [-41., side, side + 6.41], [196.2, e, side + 6.41]] {
        let count = ((r - l) / 1.7).ceil();
        for i in js::range_to(0., count) {
            b.pole(Mat::STEEL, at(u), x(l + (r - l) * i / count), f + 0.64, 0.034, 1.28, METAL);
        }
        for h in [0.34, 0.72, 1.26] {
            b.box_(Mat::STEEL, at(u), x((l + r) / 2.), f + h, r - l, 0.055, 0.058, METAL);
        }
    }
    for (i, road) in g.roads.into_iter().enumerate() {
        let s = (if i == 1 { -1. } else { 1. }) * dir;
        let edge = road.x + s * e;
        let half = c.half_train;
        let a = road.centre - half - 4.5;
        let z = road.centre + half + 4.5;
        let mut positions: Vec<f64> = vec![];
        let active = st.platform.as_ref().is_some_and(|p| *p == (i + 1).to_string());
        // Where both directions share the model, the train may stand at the other face.
        let active = b.far.map_or(active, |face| face.is(edge, s));
        for j in js::range(0., t.count) {
            let centre = c.car(road.centre, j);
            let body = Some(c.coach(centre));
            for &dz in &t.doors {
                let d = c.shift(centre, -dz);
                positions.push(d);
                // Shared platforms get the gap fillers of both trains (station.rs).
                if !active || labels.both() {
                    continue;
                }
                let sill = c.body_edge(centre, dz, 1., body);
                if e - sill > 0.112 {
                    steps.box_r(Mat::STEEL, d, sill + 0.745, f - 0.03, t.door_width + 0.14, 0.035, 0.46, 0xb7b6af, HALF, 0., 0.);
                    steps.box_r(Mat::PAINT, d, sill + 0.541, f - 0.0135, t.door_width + 0.136, 0.012, 0.044, 0xf8bb43, HALF, 0., 0.);
                }
            }
        }
        // Silver gates and blue trim, youtube.com/watch?v=204wq0NDGyU.
        // Track 3 is a stabling road. Its gates stay closed.
        positions.sort_by(f64::total_cmp);
        let row = (!active).then(|| Gates::new(b));
        station_doors(b, labels, &positions, edge, s, f, js::max(1.96, t.door_width + 0.44), NAVY as f64, a, z, Some(row.as_ref().map_or(leaves, Gates::both)), None);
        if let Some(row) = row {
            row.keep(b, &positions, edge, f);
        }
        let strip = edge + s * 0.73;
        b.sweep(open_concrete::tactile(b, Mat::BUMPS, true), a, z, &[P(strip - 0.147, f + 0.0105), P(strip + 0.147, f + 0.0105)], 0xffffff, 0.295, 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(edge + s * 0.35 - 0.021, f + 0.009), P(edge + s * 0.35 + 0.021, f + 0.009)], 0xf4d97c, 1., 3.2);
        let key = panel(b, i as f64 + 1.);
        for v in [-95., -49., 0., 49., 95.] {
            let d = road.centre + v;
            let q = edge + s * 0.36;
            b.box_(Mat::BASE, d, q, f + 2.58, 0.08, 0.57, 0.58, ICE);
            b.face(key, d, q - s * (0.046 + b.print_gap(d)), f + 2.58, 0.54, 0.54, -s * HALF, 0xffffff, 0.);
        }
        for j in [-1., 1.] {
            let start = road.centre + j * (half + 4.5);
            let end = if j == dir { road.face + j * 2.82 } else { at(if i == 2 { -41. } else { -105. }) };
            let count = ((end - start).abs() / 2.22).ceil();
            let q = edge + s * 0.19;
            for k in js::range_to(0., count) {
                b.pole(Mat::STEEL, start + (end - start) * k / count, q, f + 0.64, 0.03, 1.28, METAL);
            }
            for h in [0.3, 0.68, 1.24] {
                b.pipe(Mat::STEEL, start, end, q, f + h, 0.03, METAL);
            }
        }
        let d = road.face + dir * 2.57;
        if i != 1 {
            let centre = if i == 0 { x(-0.86) } else { x(gap + 2.16) };
            let span = if i == 0 { e + 2.78 } else { side - (gap - e) };
            for k in js::range_to(-2., 2.) {
                b.pole(Mat::STEEL, d, centre + span * k / 4., f * 0.46, 0.05, f + 2.06, METAL);
            }
            for h in [f + 0.44, f + 0.84, f + 1.05] {
                b.box_(Mat::STEEL, d, centre, h, span, 0.058, 0.08, METAL);
            }
        }
    }
    crate::scene::props::board_kr::incheon(b, &at, &x, f, e, gap);
    let roof = |u: f64, v: f64, q: f64, w: f64, third: bool| {
        canopy(b, st, js::min(at(u), at(v)), js::max(at(u), at(v)), x(q), w, f, labels, bench, third,
            if third { PlatformDetails::default() } else { platform_details(&c.line.code, &st.stop.code, 0.) })
    };
    roof(-29., 192., gap / 2., gap - e * 2. + 0.5, false);
    roof(143., 192., side + 3.1, 5.98, true);
    let fence = x(side + 6.22);
    for u in js::upto(-40., 196., 3.) {
        b.pole(Mat::STEEL, at(u), fence, f + 0.69, 0.036, 1.38, METAL);
    }
    for y in [0.35, 0.77, 1.36] {
        for u in js::upto(-40., 196., 6.) {
            b.pipe(Mat::STEEL, at(u), at(js::min(196., u + 6.)), fence, f + y, 0.033, METAL);
        }
    }
    for u in js::through(-32., 130., 18.) {
        let q = x(side + 5.);
        b.pole(Mat::STEEL, at(u), q, f + 2.37, 0.071, 4.74, METAL);
        b.box_(Mat::STEEL, at(u), q - dir * 0.64, f + 4.7, 1.34, 0.077, 0.11, METAL);
        b.box_(Mat::LAMP, at(u), q - dir * 1.08, f + 4.61, 0.68, 0.12, 0.28, 0xffedcd);
    }
    concourse(b, &g, f, labels);
}
