//! src/scene/stations/everline.ts
//!
//! Yongin EverLine. One hall covers both tracks at every stop. Sources are
//! linked station by station in docs/seoul-everline.md. Heights and bays are estimated from the people,
//! doors and vehicle in the photographs, in metres.
use super::bridge_hall::deck_slab;
use crate::scene::open_concrete;
use super::cross_beam::cross_beam;
use super::everline_access::{access as exitway, accesses, end_stairs, footbridge, footbridges, name_pylon, plaza_steps};
use super::escalator_gates::prints;
use super::moving_stairs::{Climb, Side};
use super::everline_hall::{door_heads, storey_hall, upper_hall, window, window_heights};
use super::forecourt::{BLOCK, Pavement, SLAB, pave, street};
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::korean_signs::everline_hue;
use crate::scene::open_station::{Apron, lay_deck, stairs};
use crate::scene::platform_access::{STAIR_HALF, Stairwell, UNDERPASS_DROP, underpass_steps, underpass_steps_facing};
use crate::scene::platform_details::platform_details;
use crate::scene::props::placing::platform::ends_light;
use crate::scene::rail_ground::{rail_foot, rail_pier_site};
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;
use crate::scene::turnout::platform_end;
use crate::scene::way::gap_at;

fn shed(st: &Platform) -> bool {
    matches!(&*st.stop.code, "Y112" | "Y113" | "Y114" | "Y115" | "Y116" | "Y121" | "Y122")
}
fn vault(st: &Platform) -> bool {
    matches!(&*st.stop.code, "Y117" | "Y118" | "Y119" | "Y120" | "Y123")
}
fn under(st: &Platform) -> bool {
    matches!(&*st.stop.code, "Y111" | "Y124")
}
/// Platforms above the ticket hall. The stairs lead down.
fn everline_upper(st: &Platform) -> bool {
    shed(st) || vault(st) || st.stop.code == "Y110"
}
pub fn everline(c: &Course, st: &Platform) -> bool {
    c.line.code == "Kk" && (everline_upper(st) || under(st))
}

/// An escalator goes down beside the stairs, as in Commons photographs of
/// 2013 of every stop between Jiseok and Jeondae·Everland. It is on the
/// window side, except at Samga. Offsets run from the middle of the platform
/// towards the windows. City Hall, Myongji Univ., Jungang Market and Dunjeon
/// have it too (31023, 217, 31015, 18844).
#[derive(Clone, Copy)]
pub struct SideBelt {
    stairs: f64,
    moving: f64,
}
pub fn side_belt(c: &Course, st: &Platform) -> Option<SideBelt> {
    if c.line.code != "Kk" {
        return None;
    }
    match &*st.stop.code {
        "Y112" | "Y113" | "Y114" | "Y115" | "Y119" | "Y121" | "Y122" => Some(SideBelt { stairs: 0., moving: 1.72 }),
        "Y117" | "Y118" | "Y120" | "Y123" if !WEB_LOOK => Some(SideBelt { stairs: 0., moving: 1.72 }),
        // The stairs run along the windows, and the way past the doors is as wide as elsewhere (24288).
        "Y116" => Some(SideBelt { stairs: 1.24, moving: -0.48 }),
        _ => None,
    }
}
impl SideBelt {
    /// Reach of the floor opening from the middle of the platform.
    pub fn opening(&self) -> Stairwell {
        let belt = 0.6;
        let inner = js::min(self.stairs - STAIR_HALF, self.moving - belt);
        Stairwell { inner: -inner, outer: js::max(self.stairs + STAIR_HALF, self.moving + belt) }
    }
}
/// Half the width of the stairs at Giheung. They are narrower than elsewhere, so that about 1.7 m
/// stays free on either side of the opening.
const TWIN_STEPS: f64 = 0.65;
/// Half the width of the opening there: the stairs and two belts of 1.2 m.
const TWIN_HALF: f64 = TWIN_STEPS + 1.2;
/// Giheung has two escalators side by side in the middle of the island (50300 to 50307, 31346, 42244).
/// The stairs climb somewhere else there (31346, 24397). The island of 40 m has no room for a second
/// opening beside the lift, so here they stay next to the belts. That and the widths are estimates.
pub fn twin_well(c: &Course, st: &Platform) -> Option<f64> {
    (!WEB_LOOK && c.line.code == "Kk" && st.stop.code == "Y110").then_some(TWIN_HALF)
}
/// Both ends of that opening and half its width, where it meets the track between `a` and `z`.
pub fn twin_hole(c: &Course, a: f64, z: f64) -> Option<([f64; 2], f64)> {
    let holes = c.stations.iter().filter_map(|st| Some(([st.d - 7., st.d + 7.], twin_well(c, st)?)));
    holes.filter(|([u, v], _)| *v > a && *u < z).map(|([u, v], half)| ([js::max(a, u), js::min(z, v)], half)).next()
}
/// Middle and width of each way into the hall: the stairs and the escalator beside them.
fn doorways(c: &Course, st: &Platform, aprons: &[Apron], mid: f64) -> Vec<[f64; 2]> {
    let Some(Stairwell { inner, outer }) = side_belt(c, st).map(|belt| belt.opening()) else { return vec![] };
    let door = |p: &Apron| {
        let s = js::or(p.fence, if p.left < mid { -1. } else { 1. });
        [(p.left + p.right) / 2. + s * (outer - inner) / 2., inner + outer]
    };
    aprons.iter().map(door).collect()
}
/// Both ends of a window band whose middle is `at` along the storey.
fn window_run(c: &Course, st: &Platform, a: f64, z: f64, at: f64, long: f64) -> [f64; 2] {
    let (u, v) = (a - 0.4, z + 0.4);
    let l = js::min(long, v - u - 1.2);
    let w = if long > v - u { (u + v) / 2. } else { st.d + c.dir * (z - a) * at };
    [w - l / 2., w + l / 2.]
}
/// The band on the wall at `side` as far as no bridge to the street stands before it.
fn daylight(c: &Course, st: &Platform, a: f64, z: f64, side: f64) -> Option<[f64; 2]> {
    let [at, long, ..] = facade(&st.stop.code, side * c.dir).glass?;
    let [mut p, mut q] = window_run(c, st, a, z, at, long);
    for o in accesses(&st.stop.code).iter().filter(|o| o.side * c.dir == side) {
        let (m, n) = (st.d + c.dir * o.at - 1.7, st.d + c.dir * o.at + 1.7);
        if n > p && m < q {
            (p, q) = if q - n > m - p { (n, q) } else { (p, m) };
        }
    }
    Some([p, q])
}
/// The indicator above the track nearest to a wall.
fn led(b: &Batch, st: &Platform, labels: &Signs, x: f64) -> Mat {
    labels.far_led.filter(|_| x > gap_at(&b.course, st.d) / 2.).unwrap_or(labels.led)
}

const PALE: u32 = 0xc9c6bd;
const CLAD: u32 = 0xa79d8f;
const JOINT: u32 = 0x857d72;
const RAIL: u32 = 0xb9bcba;
const PANE: u32 = 0x9fc4c0;
pub fn everline_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64) {
    if st.stop.code == "Y110" {
        terminus(b, st, labels, f, gap);
        return;
    }
    let a = platform_end(&b.course, st, -1.);
    let z = platform_end(&b.course, st, 1.);
    let lo = js::min_of(aprons.iter().map(|p| p.left));
    let hi = js::max_of(aprons.iter().map(|p| p.right));
    lay_deck(b, st, aprons, a, z, lo, hi, 0x8d8b85);
    if under(st) {
        lower_hall(b, st, aprons, labels, f, a, z, lo, hi);
    } else {
        train_hall(b, st, aprons, labels, f, gap / 2., a, z, lo, hi);
    }
}

struct Tone {
    floor: Option<u32>,
    beam: Option<u32>,
    ceiling: Option<u32>,
    post: Option<u32>,
}
fn paint(b: &Batch, st: &Platform) -> Tone {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let details = platform_details(&b.course.line.code, &st.stop.code, 0.);
    Tone {
        floor: details.floor.or(survey.floor),
        beam: details.beam.or(survey.beam),
        ceiling: details.ceiling.or(survey.ceiling),
        post: details.post_color.or(survey.post_color),
    }
}

/// The posts along the walls of a hall: the depth of their axis from the wall, and
/// their radius where they are round.
pub(crate) const POST: [f64; 2] = [0.42, 0.19];
/// Where they stand between the ends of the platform.
pub(crate) fn posts(a: f64, z: f64) -> Vec<f64> {
    let bays = js::round((z - a) / 5.);
    let pitch = (z - a) / bays;
    let at = |i: f64| if i == 0. { a + 0.2 } else { if i == bays { z - 0.2 } else { a + i * pitch } };
    js::range_to(0., bays).map(at).collect()
}

fn train_hall(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, mid: f64, a: f64, z: f64, lo: f64, hi: f64) {
    let dir = b.course.dir;
    let tone = paint(b, st);
    let arched = vault(st);
    let beam = tone.beam.unwrap_or(0xa39d91);
    let ceiling = tint(tone.ceiling.unwrap_or(0x766f67), 1.9);
    let post = tone.post.unwrap_or(0xbeb8b0);
    let over = if arched { 0.95 } else { 1.25 };
    let l = lo - over;
    let r = hi + over;
    let half = (r - l) / 2.;
    let slit = 2.05;
    // The plain roofs rise towards Everland, steeply at first and then
    // almost level. The vaults keep one section along the whole platform.
    let crown = |d: f64| {
        if arched { f + 6.5 } else { f + 6.6 - 2.85 * js::pow((1. - js::max(-1., js::min(1., (d - st.d) * dir / (z - st.d)))) / 2., 2.1) }
    };
    // City Hall·Yongin Univ. curls down on the Everland-bound side only. The
    // other side is a thin eave that reaches past the wall on slanted struts.
    let flat = if st.stop.code == "Y117" { dir } else { 0. };
    let reach = |s: f64| half + if s == flat { 1.5 } else { 0. };
    let span = |t: f64| mid + t * reach(js::sign(t));
    let drop = |x: f64| {
        if !arched {
            0.
        } else if js::sign(x - mid) == flat {
            -1.75 * js::pow(js::abs((x - mid) / (half + 1.5)), 2.1)
        } else {
            -3.25 * js::pow(js::abs((x - mid) / half), 2.5)
        }
    };
    let top = |d: f64, x: f64| crown(d) + drop(x);
    let follow = |d: f64, x: f64, h: f64| top(d, x) + h;
    let strip = |key: Mat, points: &[ProfilePoint], color: Shade| {
        let o = Sweep { height: Some(&follow), ..Default::default() };
        b.sweep_with(key, a - 1.1, z + 1.1, points, color, 1.4, if arched { 20. } else { 3.4 }, o);
    };
    for s in [-1., 1.] {
        let half = reach(s);
        let cuts: &[f64] = if arched { &[half, half * 0.86, half * 0.7, half * 0.52, half * 0.34, slit] } else { &[half, slit] };
        let row: Vec<f64> = cuts.iter().map(|q| mid + s * q).collect();
        strip(open_concrete::roof(b), &row.iter().map(|&x| P(x, 0.31)).collect::<Vec<_>>(), 0xa9a79f.into());
        strip(Mat::BASE, &row.iter().map(|&x| P(x, 0.)).collect::<Vec<_>>(), ceiling.into());
        // Folded steel decking and its purlins.
        for q in js::upto(slit + 0.42, half - 0.2, 0.62) {
            strip(Mat::BASE, &[P(mid + s * q, -0.004), P(mid + s * (q + 0.08), -0.05), P(mid + s * (q + 0.16), -0.004)], ceiling.into());
        }
        for q in [slit, half * 0.45, half * 0.66, half * 0.85] {
            let x = mid + s * q;
            strip(Mat::PAINT, &[P(x - 0.055, 0.), P(x - 0.055, -0.17), P(x + 0.055, -0.17), P(x + 0.055, 0.)], beam.into());
        }
        let e = mid + s * half;
        strip(Mat::PAINT, &[P(e - s * 0.12, -0.1), P(e, -0.1), P(e, 0.38), P(e - s * 0.12, 0.38)], PALE.into());
        strip(
            Mat::PAINT,
            &[P(mid + s * slit, 0.28), P(mid + s * slit, 0.47), P(mid + s * (slit + 0.12), 0.47), P(mid + s * (slit + 0.12), 0.3)],
            PALE.into(),
        );
    }
    strip(Mat::GLASS, &[P(mid - slit, 0.4), P(mid, 0.4), P(mid + slit, 0.4)], 0xe4eff0.into());
    strip(Mat::PAINT, &[P(mid - 0.05, 0.41), P(mid - 0.05, 0.28), P(mid + 0.05, 0.28), P(mid + 0.05, 0.41)], beam.into());
    let segments: &[f64] = if arched { &[-1., -0.86, -0.7, -0.52, -0.34, -0.15, 0.15, 0.34, 0.52, 0.7, 0.86, 1.] } else { &[-1., 1.] };
    for d in [a - 1.1, z + 1.1] {
        for pair in segments.windows(2) {
            let [u, v] = [pair[0], pair[1]].map(&span);
            cross_beam(b, Mat::PAINT, d, u, top(d, u) + 0.13, v, top(d, v) + 0.13, 0.18, 0.56, PALE);
        }
    }
    let bays = js::round((z - a) / 5.);
    let pitch = (z - a) / bays;
    for (i, d) in js::range_to(0., bays).zip(posts(a, z)) {
        for pair in segments.windows(2) {
            let [u, v] = [pair[0], pair[1]].map(&span);
            cross_beam(b, Mat::PAINT, d, u, top(d, u) - 0.24, v, top(d, v) - 0.24, 0.2, 0.4, beam);
        }
        for s in [-1., 1.] {
            let wall = if s < 0. { lo } else { hi };
            let x = wall - s * POST[0];
            let y = top(d, x) - 0.35;
            if arched {
                b.box_(Mat::PAINT, d, x, (f + y) / 2., 0.34, y - f, 0.24, post);
                // The posts bend into the arch above head height (Dunjeon platform).
                let (p, q) = (x - s * 0.34, x - s * 1.05);
                cross_beam(b, Mat::PAINT, d, x - s * 0.02, y - 1.5, p, y - 0.55, 0.2, 0.34, post);
                cross_beam(b, Mat::PAINT, d, p, y - 0.55, q, top(d, q) - 0.42, 0.2, 0.34, post);
            } else {
                b.pole(Mat::PAINT, d, x, (f + y) / 2., POST[1], y - f, post);
                b.box_(Mat::CEMENT, d, x, f + 0.2, 0.62, 0.4, 0.62, 0xa9a498);
            }
            // Floodlight on a short bracket and the hanging lamp over the aisle.
            b.box_(Mat::STEEL, d, x - s * 0.42, f + 2.96, 0.5, 0.045, 0.05, 0x8f908d);
            b.box_(Mat::PAINT, d, x - s * 0.72, f + 3.02, 0.34, 0.09, 0.3, 0xa9aaa5);
            if i == bays {
                continue;
            }
            let e = d + pitch / 2.;
            let q = mid + s * (slit + 1.7);
            let h = top(e, q);
            b.pole(Mat::STEEL, e, q, h - 0.31, 0.016, 0.5, 0x8d8e8b);
            b.pole(Mat::STEEL, e, q, h - 0.58, 0.17, 0.1, 0xa9aaa7);
            b.pole(Mat::LAMP, e, q, h - 0.64, 0.13, 0.03, 0xfff3df);
            for k in (1..4).map(f64::from) {
                let g = d + pitch * k / 4.;
                if s < 0. {
                    b.box_(Mat::PAINT, g, mid, top(g, mid) + 0.37, 2. * slit, 0.07, 0.06, beam);
                }
            }
        }
    }
    // Flat bracing below the glass at either end of the hall.
    for [u, v] in [[a + 0.2, a + pitch], [z - pitch, z - 0.2]] {
        for s in [-1., 1.] {
            b.rod(
                Mat::PAINT,
                b.coord(u, mid - s * slit, top(u, mid) - 0.12),
                b.coord(v, mid + s * slit, top(v, mid) - 0.12),
                0.045,
                beam,
                0.,
            );
        }
    }
    for s in [-1., 1.] {
        let wall = if s < 0. { lo } else { hi };
        glazing(b, a, z, wall, s, f, |d| top(d, wall) - (if arched { 0.12 } else { 0.06 }), arched);
        if arched && s == flat {
            eave_side(b, a, z, wall, s, f, mid + s * reach(s), |x| top(st.d, x), dir);
        } else if arched {
            ribs(b, a, z, wall, s, f, top(st.d, wall + s * over));
        }
        // The screen doors of today turn the corner at two stations.
        let turned = ends_light::turned(&b.course.line.code, &st.stop.code);
        let from = if turned { ends_light::REACH } else { 0.55 };
        end_screens(b, a, z, wall, s, f, top, (if s < 0. { aprons[0].right } else { aprons[aprons.len() - 1].left }) + s * from, ends_light::cases());
    }
    let hall = storey_hall(&b.course, st, &doorways(&b.course, st, aprons, mid), [lo, hi], f, daylight(&b.course, st, a, z, -1.));
    let hall = hall.as_deref();
    for p in aprons.iter() {
        let s = js::or(p.fence, if p.left < mid { -1. } else { 1. });
        let wall = if s < 0. { p.left } else { p.right };
        // The panes of the roof light lie as pale patches on the polished stone.
        let glint = (if s < 0. { p.right } else { p.left }) + s * 1.75;
        let panes = bays * 4.;
        for i in js::range(0., panes) {
            let d = a + (i + 0.5) * (z - a) / panes;
            b.face(Mat::REFLECTION, d, glint, f + 0.021, 1.9, (z - a) / panes - 0.2, 0., 0xf4f7fa, -HALF);
        }
        let belt = side_belt(&b.course, st);
        let axis = (p.left + p.right) / 2.;
        let (stairs, moving) = belt.map_or((0., 0.), |w| (w.stairs, s * (w.moving - w.stairs)));
        opening(b, st, axis + s * stairs, f, labels, |d| top(d, axis), moving, hall.is_some());
        lift(b, if dir * s < 0. { z - 2.6 } else { a + 2.6 }, axis, f);
        stone_bands(b, st, p, f, a, z);
        furniture(b, st, labels, wall, s, f, |d| top(d, wall), a, z, mid, belt.is_some());
    }
    body(b, st, a, z, lo, hi, mid, labels, hall);
    super::ku_yongin::masts(b, [a, z], mid, half, |d, x| top(d, x) + 0.31);
}

// Giheung. A broad island lies between the two tracks. Trains also face a
// narrow railed platform on the outside. The roof is a shallow arch on
// lattice girders, closed at the buffers and above the line towards Everland.
fn terminus(b: &Batch, st: &Platform, labels: &Signs, f: f64, gap: f64) {
    let c = &b.course;
    let dir = c.dir;
    let a = platform_end(c, st, -1.);
    let z = platform_end(c, st, 1.);
    let mid = gap / 2.;
    let e = st.edge;
    let lo = -e - 3.2;
    let hi = gap + e + 3.2;
    let half = (hi - lo) / 2. + 0.7;
    let slit = 1.9;
    let tone = paint(b, st);
    let beam = 0xb7b3aa;
    let ceiling = tint(tone.ceiling.unwrap_or(0x8d8880), 1.7);
    let top = |x: f64| f + 7.1 - 2.2 * js::pow((x - mid) / half, 2.);
    lay_deck(b, st, &[Apron { left: e, right: gap - e, fence: 0. }], a, z, lo, hi, 0x8d8b85);
    for s in [-1., 1.] {
        let cuts = [half, half * 0.82, half * 0.62, half * 0.42, slit].map(|q| mid + s * q);
        b.sweep(Mat::BASE, a - 0.6, z + 0.6, &cuts.map(|x| P(x, top(x))), ceiling, 1.4, 3.2);
        for q in js::upto(slit + 0.5, half - 0.2, 0.8) {
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[
                    P(mid + s * q, top(mid + s * q) - 0.004),
                    P(mid + s * (q + 0.1), top(mid + s * q) - 0.06),
                    P(mid + s * (q + 0.2), top(mid + s * (q + 0.2)) - 0.004),
                ],
                ceiling,
                1.4,
                3.2,
            );
        }
    }
    // Outside, the roof is flat with round shoulders (cab frames 8727 and 8728).
    let crown = f + 7.44;
    let bend = 2.7;
    let skin = |x: f64| {
        let t = js::max(0., (js::abs(x - mid) - half + bend) / bend);
        crown - 0.02 - 2.9 * (1. - js::sqrt(js::max(0., 1. - t * t)))
    };
    let shoulder = |t: f64| half - bend + t * bend;
    let rim = [slit, half - bend, shoulder(0.35), shoulder(0.6), shoulder(0.8), shoulder(0.93), shoulder(1.)];
    for s in [-1., 1.] {
        let mut line = rim.map(|q| P(mid + s * q, skin(mid + s * q)));
        if s < 0. {
            line.reverse();
        }
        b.sweep(open_concrete::roof(b), a - 0.6, z + 0.6, &line, 0xb9b7af, 1.6, 3.2);
    }
    b.sweep(Mat::GLASS, a - 0.6, z + 0.6, &[P(mid - slit, crown), P(mid, crown + 0.1), P(mid + slit, crown)], 0xe4eff0, 1., 3.2);
    let bays = 8.;
    let pitch = (z - a) / bays;
    let parts = 16.;
    for i in js::range_to(0., bays) {
        let d = if i == 0. {
            a + 0.25
        } else if i == bays {
            z - 0.25
        } else {
            a + i * pitch
        };
        for j in js::range(0., parts) {
            let u = mid + half * (2. * j / parts - 1.);
            let v = mid + half * (2. * (j + 1.) / parts - 1.);
            let y = top(u) - 0.14;
            let h = top(v) - 0.14;
            let (near, far) = if j % 2. != 0. { (0.62, 0.) } else { (0., 0.62) };
            b.rod(Mat::PAINT, b.coord(d, u, y), b.coord(d, v, h), 0.055, beam, 0.);
            b.rod(Mat::PAINT, b.coord(d, u, y - 0.62), b.coord(d, v, h - 0.62), 0.055, beam, 0.);
            b.rod(Mat::PAINT, b.coord(d, u, y - near), b.coord(d, v, h - far), 0.032, beam, 0.);
        }
        for s in [-1., 1.] {
            let x = (if s < 0. { lo } else { hi }) - s * 0.3;
            b.pole(Mat::PAINT, d, x, (f + top(x)) / 2., 0.15, top(x) - f, 0xc9c6be);
        }
    }
    for s in [-1., 1.] {
        let wall = if s < 0. { lo } else { hi };
        let edge = if s < 0. { -e } else { gap + e };
        let l = js::min(wall, edge);
        let r = js::max(wall, edge);
        b.sweep(Mat::GRANITE, a, z, &[P(l, f - 0.16), P(l, f), P(r, f), P(r, f - 0.16)], tone.floor.unwrap_or(0xf3efe8), 2.12, 3.2);
        b.sweep(Mat::CEMENT, a, z, &[P(edge, -0.5), P(edge, f - 0.16)], 0xa4a39d, 2., 3.2);
        glazing(b, a, z, wall, s, f, |_| top(wall) - 0.1, false);
        // Continuous green glass railing beside the track.
        let q = edge + s * 0.42;
        b.sweep(Mat::GLASS, a, z, &[P(q, f + 0.12), P(q, f + 1.02)], 0x5fa79b, 1., 3.2);
        b.pipe(Mat::STEEL, a, z, q, f + 1.12, 0.032, RAIL);
        for d in js::upto(a + 0.6, z, 1.7) {
            b.box_(Mat::STEEL, d, q, f + 0.56, 0.05, 1.1, 0.05, RAIL);
        }
    }
    // The end wall behind the buffers and the pierced wall towards Everland.
    let closed = if dir > 0. { a - 0.5 } else { z + 0.5 };
    let open = if dir > 0. { z + 0.5 } else { a - 0.5 };
    let end: Vec<f64> = rim[1..].iter().rev().map(|q| mid - q).chain(rim[1..].iter().map(|q| mid + q)).collect();
    // Tan panels below the shoulders, pale ribbed metal above them.
    let wall = |d: f64, l: f64, r: f64, low: f64, color: u32| {
        let band = f + 4.5;
        let cut: Vec<f64> = [l].into_iter().chain(end.iter().copied().filter(|&x| x > l + 0.05 && x < r - 0.05)).chain([r]).collect();
        let sheet = |[u, v]: [f64; 2], g: f64, [h, j]: [f64; 2], tone: u32| {
            for o in [-1., 1.] {
                let q = d + o * 0.07;
                let ((m, n), (p, t)) = if o > 0. { ((v, u), (j, h)) } else { ((u, v), (h, j)) };
                b.quad(Mat::BASE, b.coord(q, m, g), b.coord(q, n, g), b.coord(q, n, t), b.coord(q, m, p), tone, 1.6);
            }
        };
        if low < band {
            sheet([l, r], low, [band, band], color);
        }
        for pair in cut.windows(2) {
            sheet([pair[0], pair[1]], js::max(low, band), [skin(pair[0]), skin(pair[1])], 0xb9b7af);
        }
        for o in [-1., 1.] {
            for h in js::upto(low + 1.6, crown - 1., 1.55) {
                if h > low + 0.3 && (h < band + 0.2 || r - l < 9.) {
                    b.box_(Mat::BASE, d + o * 0.075, (l + r) / 2., js::min(h, band), r - l, 0.025, 0.012, 0x77715f);
                }
            }
            b.box_(Mat::STEEL, d + o * 0.08, (l + r) / 2., js::max(band, low + 0.05), r - l, 0.05, 0.02, 0x8f8c83);
        }
        for x in [l, r] {
            if js::abs(x - mid) < half - 0.2 {
                b.box_(Mat::BASE, d, x, (low + skin(x)) / 2., 0.02, skin(x) - low, 0.14, color);
            }
        }
    };
    wall(closed, mid - half, mid + half, -1.3, 0xa6a29d);
    b.box_(Mat::RUBBER, closed + dir * 0.09, mid, f + 4.9, 3., 0.8, 0.03, 0x55585a);
    for i in (0..5).map(f64::from) {
        b.box_(Mat::STEEL, closed + dir * 0.12, mid, f + 4.6 + i * 0.15, 3., 0.04, 0.05, 0x8e9090);
    }
    for [l, r] in [[mid - half, -2.05], [2.05, gap - 2.05], [gap + 2.05, mid + half]] {
        wall(open, l, r, -1.3, 0x938a74);
    }
    for x in [0., gap] {
        wall(open, x - 2.05, x + 2.05, 6.3, 0x938a74);
    }
    let hall = twin_well(c, st).and_then(|half| storey_hall(c, st, &[[mid, 2. * half]], [lo, hi], f, daylight(c, st, a, z, dir)));
    let hall = hall.as_deref();
    if twin_well(c, st).is_some() {
        twin_opening(b, st, mid, f, labels, top(mid), hall.is_some());
    } else {
        opening(b, st, mid, f, labels, |_| top(mid), 0., false);
    }
    lift(b, st.d - dir * 13.2, mid, f);
    // Black posts with two curved arms carry the lamps along the island.
    for off in [-10.4, 10.4, 15.6] {
        let d = st.d + dir * off;
        b.pole(Mat::PAINT, d, mid, f + 1.75, 0.07, 3.5, 0x292b2c);
        b.pole(Mat::PAINT, d, mid, f + 0.13, 0.17, 0.26, 0x292b2c);
        for s in [-1., 1.] {
            b.rod(Mat::PAINT, b.coord(d, mid, f + 3.1), b.coord(d, mid + s * 0.95, f + 3.62), 0.035, 0x292b2c, 0.);
            b.pole(Mat::STEEL, d, mid + s * 0.95, f + 3.56, 0.2, 0.09, 0xa9aaa7);
            b.pole(Mat::LAMP, d, mid + s * 0.95, f + 3.5, 0.16, 0.03, 0xfff3df);
        }
    }
    for s in [-1., 1.] {
        let d = st.d + dir * 12.6;
        let x = mid + s * 2.1;
        b.box_(Mat::RUBBER, d, x, f + 2.62, 2.5, 0.42, 0.2, 0x262b2f);
        for k in [-1., 1.] {
            b.face(led(b, st, labels, x), d + k * (0.105 + b.print_gap(d)), x, f + 2.62, 1.42, 0.36, if k > 0. { PI } else { 0. }, WHITE, 0.);
            b.pole(Mat::STEEL, d, x + k * 0.6, (top(x) + f + 2.8) / 2., 0.018, top(x) - f - 2.8, 0x8b8d8b);
        }
        // Name boards stand on the outer platforms and face the island.
        let q = (if s < 0. { lo } else { hi }) - s * 1.05;
        for off in [-9., 8.] {
            let at = st.d + dir * off;
            b.box_(Mat::RUBBER, at, q, f + 2.36, 0.09, 0.58, 2.9, 0x30333f);
            b.face(labels.name_for(-s == st.side), at, q - s * (0.05 + b.print_gap(at)), f + 2.36, 2.84, 0.54, -s * HALF, WHITE, 0.);
            for k in [-1., 1.] {
                b.pole(Mat::STEEL, at + k * 0.95, q, (f + 2.1 + f) / 2., 0.03, 2.1, 0x4c4f52);
            }
        }
    }
    super::ku_yongin::masts(b, [a, z], mid, half, |_, x| skin(x));
    super::ku_yongin::island(b, st, labels, mid, f);
    let seat = st.d + dir * 17.6;
    for k in [-1., 1.] {
        b.box_(Mat::CEMENT, seat + k * 0.75, mid, f + 0.2, 0.5, 0.4, 0.24, 0xaaa69d);
    }
    b.box_(Mat::PAINT, seat, mid, f + 0.44, 1.1, 0.09, 2.1, 0x55504b);
    body(b, st, a, z, lo, hi, mid, labels, hall);
    shell(b, closed, -dir, lo - 0.75, hi + 0.75, a, z, top, f);
}

// The cladding of Giheung wraps over the roof, bulges round the end behind
// the buffers and returns below the hall. Dark blades cross the green glass.
#[allow(clippy::too_many_arguments)]
fn shell(b: &Batch, end: f64, out: f64, l: f64, r: f64, a: f64, z: f64, top: impl Fn(f64) -> f64, f: f64) {
    let low = -6.5;
    let high = top(l) + 0.4;
    let cy = (low + high) / 2.;
    let ry = (high - low) / 2.;
    let bulge = 5.6;
    let parts = 14.;
    let at = |t: f64, x: f64, k: f64| {
        // The upper half meets the arched roof, the lower half stays level.
        let q = PI * (t - 0.5);
        let lift = if t > 0.5 { (top(x) + 0.36 - high) * js::sin(q) } else { 0. };
        [end + out * bulge * js::cos(q) * k, cy + ry * js::sin(q) * k + lift]
    };
    let cuts = [0., 0.12, 0.26, 0.42, 0.58, 0.74, 0.88, 1.].map(|t| l + (r - l) * t);
    let p = |t: f64, x: f64, k: f64| {
        let [d, y] = at(t, x, k);
        b.coord(d, x, y)
    };
    for i in js::range(0., parts) {
        let t = i / parts;
        let u = (i + 1.) / parts;
        // A window band runs across the middle of the bulge.
        let window = i == 8. || i == 9.;
        for (j, pair) in cuts.windows(2).enumerate() {
            let [x, y] = [pair[0], pair[1]];
            let (key, color) = if window && j > 0 && j < cuts.len() - 2 {
                (Mat::STEEL, 0x4a5254)
            } else {
                (Mat::BASE, if i % 2. != 0. { 0xa8a096 } else { 0xa49c92 })
            };
            b.quad(key, p(t, x, 1.), p(t, y, 1.), p(u, y, 1.), p(u, x, 1.), color, 1.6);
        }
        // Solid rim on both sides, with the glass set inside it.
        for x in [l, r] {
            b.quad(Mat::BASE, p(t, x, 1.), p(u, x, 1.), p(u, x, 0.62), p(t, x, 0.62), 0xaca59a, 1.6);
            let inner = x - js::sign(x - (l + r) / 2.) * 0.12;
            let c = b.coord(end, inner, cy);
            let g = |v: f64| {
                let [d, y] = at(v, x, 0.64);
                b.coord(d, inner, y)
            };
            b.quad(Mat::GLASS, g(t), g(u), c, c, 0x5fa39c, 1.);
        }
    }
    for s in [-1., 1.] {
        let x = if s < 0. { l } else { r };
        for [y, h] in [[low + 0.45, 0.95], [high - 0.5, 1.]] {
            let edge = [P(x, y - h / 2.), P(x, y + h / 2.), P(x - s * 0.8, y + h / 2.)];
            b.sweep(Mat::BASE, a - 0.5, z + 0.5, &edge, 0xaca59a, 1.6, 20.);
        }
        b.sweep(Mat::BASE, a - 0.5, z + 0.5, &[P(x, low), P((l + r) / 2., low)], 0x8f8a82, 1.6, 20.);
        for y in js::upto(low + 1.3, high - 1.2, 0.74) {
            if js::abs(y - f) > 0.3 {
                b.sweep(Mat::PAINT, a - 0.5, z + 0.5, &[P(x - s * 0.32, y), P(x - s * 0.05, y + 0.05)], 0x59605f, 1., 20.);
            }
        }
    }
}

// Transoms at 1 m, 1.45 m and 2.7 m. The lowest row holds the small vents.
fn glazing(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64, top: impl Fn(f64) -> f64, arched: bool) {
    let frame = 0xa9a69c;
    let sill = if arched { f + 1.02 } else { f + 0.12 };
    b.sweep(
        Mat::BASE,
        a,
        z,
        &[P(x, f - 0.5), P(x, sill), P(x - s * 0.12, sill), P(x - s * 0.12, f)],
        if arched { 0xb7b2a9 } else { 0xb0aca2 },
        1.2,
        3.2,
    );
    b.sweep_with(
        Mat::GLASS,
        a,
        z,
        &[P(x, 0.), P(x, 1.)],
        PANE,
        1.,
        3.4,
        Sweep { height: Some(&|d, _, h| if h != 0. { top(d) } else { sill }), ..Default::default() },
    );
    let bars: &[f64] = if arched { &[1.02, 1.5, 2.45] } else { &[0.12, 1., 1.42, 2.72] };
    for h in bars {
        b.sweep(Mat::PAINT, a, z, &[P(x - s * 0.07, f + h), P(x - s * 0.07, f + h + 0.075), P(x + s * 0.05, f + h + 0.075)], frame, 1., 4.);
    }
    if !arched {
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(x - s * 0.07, -0.4), P(x - s * 0.07, -0.31), P(x + s * 0.05, -0.31)],
            frame,
            1.,
            3.4,
            Sweep { height: Some(&|d, _, h| top(d) + h), ..Default::default() },
        );
    }
    let n = js::round((z - a) / 1.66);
    for i in js::range_to(0., n) {
        let d = a + (z - a) * i / n;
        let h = top(d);
        b.box_(Mat::PAINT, d, x, (h + sill) / 2., 0.13, h - sill, 0.075, frame);
    }
}

// Curved outer ribs with horizontal sun louvres, bulging from the roof edge
// and returning to the wall below the platform windows. They run a little
// past both ends of the hall, as at Gimnyangjang and Yongin Jungang Market.
fn ribs(b: &Batch, a: f64, z: f64, wall: f64, s: f64, f: f64, eave: f64) {
    let at = |t: f64| {
        let q = if t < 0.36 { (0.36 - t) / 0.62 } else { (t - 0.36) / 0.64 };
        [wall + s * (0.1 + 1.32 * js::sqrt(js::max(0., 1. - q * q))), eave - (eave - f + 1.05) * t]
    };
    let n = js::round((z - a + 2.4) / 2.35);
    for i in js::range_to(0., n) {
        let d = a - 1.2 + (z - a + 2.4) * i / n;
        for j in js::range(0., 8.) {
            let [x, y] = at(j / 8.);
            let [u, v] = at((j + 1.) / 8.);
            cross_beam(b, Mat::PAINT, d, x, y, u, v, 0.11, 0.2, PALE);
        }
    }
    for j in js::range(1., 15.) {
        let [x, y] = at(j / 15.5);
        b.sweep(Mat::PAINT, a - 1.2, z + 1.2, &[P(x - s * 0.1, y - 0.045), P(x + s * 0.08, y + 0.045)], PALE, 1., 20.);
    }
}

/// V-shaped struts from the foot of the glass to the eave, and the ribbed
/// sheet that rolls down over the last bay towards Everland.
#[allow(clippy::too_many_arguments)]
fn eave_side(b: &Batch, a: f64, z: f64, wall: f64, s: f64, f: f64, eave: f64, top: impl Fn(f64) -> f64, dir: f64) {
    let long = 8.6;
    let end = if dir > 0. { z + 1.1 } else { a - 1.1 };
    let start = end - dir * long;
    let (from, to) = if dir > 0. { (a, start) } else { (start, z) };
    let (u, v) = (js::min(from, to), js::max(from, to));
    let n = js::round((v - u) / 4.6);
    let pitch = (v - u) / n;
    let x = eave - s * 0.45;
    for i in js::range(0., n) {
        for k in [0., 1.] {
            let foot = b.coord(u + (i + 0.5) * pitch, wall + s * 0.16, f + 0.35);
            b.rod(Mat::PAINT, foot, b.coord(u + (i + k) * pitch, x, top(x) - 0.12), 0.07, PALE, 0.);
        }
    }
    let (high, low) = (top(eave) + 0.3, f - 1.35);
    let (mid, r) = ((high + low) / 2., (high - low) / 2.);
    let parts = 12.;
    let at = |i: f64| {
        let q = PI * (i / parts - 0.5);
        [eave + s * 1.05 * js::cos(q) - s * (1. - i / parts) * js::abs(eave - wall - s * 0.1), mid + r * js::sin(q)]
    };
    let arc: Vec<_> = js::range_to(0., parts)
        .map(|i| {
            let [x, y] = at(i);
            P3(x, y, 0.72 + 0.28 * i / parts)
        })
        .collect();
    let (m, w) = (js::min(start, end), js::max(start, end));
    b.sweep(Mat::BASE, m, w, &arc, 0xb1aea6, 1.2, 20.);
    for d in js::upto(m + 0.3, w, 0.42) {
        for i in js::range(2., parts) {
            let ([p, q], [g, h]) = (at(i), at(i + 1.));
            cross_beam(b, Mat::BASE, d, p + s * 0.02, q, g + s * 0.02, h, 0.05, 0.05, 0x8f8c85);
        }
    }
    // Closed cheek and a solid rim at both ends of the roll.
    for d in [m, w] {
        for i in js::range(0., parts) {
            let ([p, q], [g, h]) = (at(i), at(i + 1.));
            cross_beam(b, Mat::PAINT, d, p, q, g, h, 0.16, 0.42, PALE);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn end_screens(b: &Batch, a: f64, z: f64, wall: f64, s: f64, f: f64, top: impl Fn(f64, f64) -> f64, edge: f64, cabinet: bool) {
    let w = js::abs(edge - wall);
    let frame = 0xa9a69c;
    for d in [a + 0.06, z - 0.06] {
        let n = 4.;
        for i in js::range(0., n) {
            let u = wall + (edge - wall) * i / n;
            let v = wall + (edge - wall) * (i + 1.) / n;
            b.quad(
                Mat::GLASS,
                b.coord(d, u, f + 0.1),
                b.coord(d, v, f + 0.1),
                b.coord(d, v, top(d, v) - 0.4),
                b.coord(d, u, top(d, u) - 0.4),
                PANE,
                1.,
            );
            b.box_(Mat::PAINT, d, v, (f + top(d, v) - 0.4) / 2., if i == n - 1. { 0.16 } else { 0.07 }, top(d, v) - 0.4 - f, 0.1, frame);
        }
        for h in [0.1, 1.02, 2.7, 3.75] {
            if f + h < top(d, wall) - 0.4 {
                b.box_(Mat::PAINT, d, (wall + edge) / 2., f + h, w, 0.075, 0.09, frame);
            }
        }
        // Stainless cabinet where the platform barrier meets the end ladder.
        let q = edge - s * 0.1;
        let out = if d < (a + z) / 2. { 1. } else { -1. };
        if cabinet {
            b.box_(Mat::STEEL, d + out * 0.42, q, f + 0.62, 0.42, 1.24, 0.5, 0x9c9f9e);
            b.box_(Mat::PAINT, d + out * 0.42, q - s * 0.216, f + 0.92, 0.012, 0.3, 0.36, 0xe6c62e);
        }
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d - out * 0.16, edge - s * 0.02 + k * 0.2, f + 2.1, 0.035, 4.2, 0.035, frame);
        }
        for j in (0..13).map(f64::from) {
            b.box_(Mat::STEEL, d - out * 0.16, edge - s * 0.02, f + 0.2 + j * 0.31, 0.4, 0.025, 0.025, frame);
        }
    }
}

/// `moving` is the offset of an escalator beside the stairs, 0 for none. `hall`: people walk on
/// from its foot.
#[allow(clippy::too_many_arguments)]
fn opening(b: &Batch, st: &Platform, x: f64, f: f64, labels: &Signs, top: impl Fn(f64) -> f64, moving: f64, hall: bool) {
    let d = st.d;
    underpass_steps(b, d, x, f);
    let more = if moving != 0. { js::abs(moving) - 0.48 } else { 0. };
    if moving != 0. {
        descending(b, d - 7., x + moving, f, js::sign(moving), 1., hall);
    }
    b.box_(Mat::BUMPS, d - 7.32, x, f + 0.0105, 2.18, 0.025, 0.4, WHITE);
    // Green glass balustrade with a steel top rail around the stairwell.
    for s in [-1., 1.] {
        // The guard rail runs round the outside of the escalator.
        balustrade(b, d, x + s * 1.13 + if s == js::sign(moving) { s * more } else { 0. }, f);
    }
    let back = x + js::sign(moving) * more / 2.;
    b.box_(Mat::GLASS, d + 7., back, f + 0.6, 2.2 + more, 0.86, 0.02, 0x5fa79b);
    b.box_(Mat::STEEL, d + 7., back, f + 1.12, 2.26 + more, 0.06, 0.06, RAIL);
    exit_board(b, d - 7.5, x, f, labels, top(d - 7.5));
}
/// Bands of brown stone across the platform (18833, 18845, 46444). Their distance is an estimate, and
/// none is laid beside the stairs.
fn stone_bands(b: &Batch, st: &Platform, p: &Apron, f: f64, a: f64, z: f64) {
    if WEB_LOOK {
        return;
    }
    let (l, r) = if p.left < 0. && p.right > 0. { return } else { (p.left + 0.95, p.right - 0.95) };
    for d in js::upto(a + 2.5, z - 1., 5.) {
        if js::abs(d - st.d) > 9.2 {
            b.face(Mat::GRANITE, d, (l + r) / 2., f + 0.008, r - l, 0.6, 0., 0xa58f84, -HALF);
        }
    }
}
/// The glass along one side of a stairwell.
fn balustrade(b: &Batch, d: f64, q: f64, f: f64) {
    b.box_(Mat::GRANITE, d, q, f + 0.05, 0.13, 0.1, 14., 0xb6b7b6);
    b.box_(Mat::GLASS, d, q, f + 0.6, 0.02, 0.86, 13.9, 0x5fa79b);
    b.pipe(Mat::STEEL, d - 7., d + 7., q, f + 1.12, 0.03, RAIL);
    for i in (0..=8).map(f64::from) {
        b.box_(Mat::STEEL, d - 7. + i * 1.75, q, f + 0.58, 0.05, 1.08, 0.05, RAIL);
    }
}
/// The opening at Giheung. One comes up facing Everland (50306 to 50309), so its heads are at that end
/// and the railing closes the other, behind a lamp post (42244). Which side the stairs are on is an estimate.
fn twin_opening(b: &Batch, st: &Platform, mid: f64, f: f64, labels: &Signs, roof: f64, hall: bool) {
    let (d, dir) = (st.d, b.course.dir);
    let (head, back) = (d + dir * 7., d - dir * 7.);
    let across = |inset: f64| mid + dir * (TWIN_HALF - inset);
    let steps = mid - dir * (TWIN_HALF - TWIN_STEPS);
    underpass_steps_facing(b, d, steps, f, -dir, TWIN_STEPS);
    b.box_(Mat::BUMPS, head + dir * 0.32, steps, f + 0.0105, 2. * TWIN_STEPS, 0.025, 0.4, WHITE);
    // Nothing stands between the belts, and the stairs have a cheek of their own.
    descending(b, head, across(1.8), f, 0., -dir, hall);
    descending(b, head, across(0.6), f, dir, -dir, hall);
    b.box_(Mat::RUBBER, d, across(1.2), f - 6.17, 2.4, 0.039, 14.02, 0x202423);
    for s in [-1., 1.] {
        balustrade(b, d, mid + s * (TWIN_HALF + 0.05), f);
    }
    b.box_(Mat::GLASS, back, mid, f + 0.6, 2. * TWIN_HALF + 0.04, 0.86, 0.02, 0x5fa79b);
    b.box_(Mat::STEEL, back, mid, f + 1.12, 2. * TWIN_HALF + 0.1, 0.06, 0.06, RAIL);
    exit_board(b, head + dir * 0.5, mid, f, labels, roof);
}
/// The way out, hung from the roof over the head of the stairs.
fn exit_board(b: &Batch, at: f64, x: f64, f: f64, labels: &Signs, roof: f64) {
    let h = f + 2.95;
    b.box_(Mat::RUBBER, at, x, h, 2.35, 0.5, 0.14, 0x222b30);
    b.face(labels.exit, at - (0.075 + b.print_gap(at)), x, h, 2.28, 0.46, 0., WHITE, 0.);
    b.face(labels.exit, at + (0.075 + b.print_gap(at)), x, h, 2.28, 0.46, PI, WHITE, 0.);
    for s in [-1., 1.] {
        b.pole(Mat::STEEL, at, x + s * 0.8, (roof + h) / 2., 0.022, roof - h, 0x8b8d8b);
    }
}

fn lift(b: &Batch, d: f64, x: f64, f: f64) {
    let h = 2.85;
    for s in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + s * 1.02, f + h / 2., 0.03, h, 2.1, PANE);
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d + k * 1.05, x + s * 1.02, f + h / 2., 0.15, h, 0.15, 0xa5a59f);
        }
        b.box_(Mat::GLASS, d + s * 1.05, x, f + h / 2., 1.9, h, 0.03, PANE);
        b.box_(Mat::STEEL, d + s * 1.07, x, f + 1.08, 1.02, 2.16, 0.05, 0x8b9190);
        b.box_(Mat::RUBBER, d + s * 1.1, x, f + 1.08, 0.02, 2.1, 0.03, 0x33383a);
    }
    b.box_(Mat::BASE, d, x, f + h + 0.12, 2.3, 0.26, 2.3, 0x9e9d97);
}

fn furniture(
    b: &Batch,
    st: &Platform,
    labels: &Signs,
    wall: f64,
    s: f64,
    f: f64,
    top: impl Fn(f64) -> f64,
    a: f64,
    z: f64,
    mid: f64,
    moving: bool,
) {
    let x = wall - s * 0.62;
    let dir = b.course.dir;
    // Timber seats on concrete feet below the windows.
    for off in [-12.5, 12.5] {
        let d = st.d + off * dir;
        for k in [-1., 1.] {
            b.box_(Mat::CEMENT, d + k * 0.92, x, f + 0.2, 0.42, 0.4, 0.26, 0xaaa69d);
        }
        b.box_(Mat::PAINT, d, x, f + 0.44, 0.48, 0.09, 2.5, 0xb98a56);
    }
    let away = if moving { 9.9 } else { 7.5 };
    for off in [-12.5, -2.5, 12.5] {
        if moving && off == -2.5 {
            continue;
        }
        let d = st.d + off * dir;
        if d < a + 1.6 || d > z - 1.6 {
            continue;
        }
        let q = wall - s * 0.86;
        let y = f + 2.36;
        let h = top(d) - 0.35;
        b.box_(Mat::RUBBER, d, q, y, 0.09, 0.58, 2.9, 0x30333f);
        // The far face of the board is behind the glass.
        b.face(labels.name_for(-s == st.side), d, q - s * (0.05 + b.print_gap(d)), y, 2.84, 0.54, -s * HALF, WHITE, 0.);
        for k in [-1., 1.] {
            b.pole(Mat::STEEL, d + k * 0.95, q, (h + y) / 2., 0.018, h - y, 0x8b8d8b);
        }
    }
    // Fire cabinet with the station plan, extinguisher and drinks machine.
    let c = st.d - away * dir;
    let v = st.d + away * dir;
    if WEB_LOOK {
        b.box_(Mat::STEEL, c, x, f + 0.98, 0.36, 1.96, 1.05, 0xa8abaa);
        b.box_(Mat::RUBBER, c - 0.26, x - s * 0.186, f + 1.45, 0.014, 0.5, 0.4, 0x25282b);
        b.box_(Mat::PAINT, c - 0.26, x - s * 0.197, f + 1.36, 0.01, 0.2, 0.2, 0xc42c31);
        b.box_(Mat::PAINT, c + 0.3, x - s * 0.19, f + 1.1, 0.03, 0.13, 0.13, 0xb42a29);
        b.box_(Mat::PAINT, c + 0.78, x, f + 0.27, 0.16, 0.5, 0.16, 0xb42a29);
        b.box_(Mat::PAINT, v, x, f + 0.93, 0.72, 1.84, 1.02, 0x2a7f4a);
        b.box_(Mat::LAMP, v, x - s * 0.366, f + 1.32, 0.012, 0.86, 0.82, 0x6f8693);
        b.box_(Mat::RUBBER, v, x - s * 0.37, f + 0.45, 0.014, 0.2, 0.7, 0x1b2422);
    } else {
        super::ku_yongin::fittings(b, st, [c, v], x, wall, s, f, [a, z]);
    }
    // Double sided indicator above the edge of the platform.
    let near = mid + s * (mid + st.edge + 1.15);
    let d = st.d - 9.2 * dir;
    let h = f + 3.12;
    let roof = top(d);
    b.box_(Mat::RUBBER, d, near, h, 1.5, 0.42, 0.2, 0x262b2f);
    for k in [-1., 1.] {
        b.face(led(b, st, labels, wall), d + k * (0.105 + b.print_gap(d)), near, h, 1.42, 0.36, if k > 0. { PI } else { 0. }, WHITE, 0.);
        b.pole(Mat::STEEL, d, near + k * 0.5, (roof + h) / 2. + 0.6, 0.018, js::max(0.1, roof - h + 1.2), 0x8b8d8b);
    }
}

// Panelled ticket hall below the tracks. It meets the plaza at Dongbaek and
// Chodang and stands on the viaduct columns above a road or stream elsewhere.
// Outer walls. Shapes follow the photographs. Where they show one side only, the
// other is assumed to match. Positions run from -.5 at Giheung to .5 at Everland.
struct Facade {
    clad: u32,
    name: f64,
    louvre: bool,
    /// Centre, length, middle height, height and rows of panes, in metres.
    glass: Option<[f64; 5]>,
    vents: &'static [(f64, f64)],
}
const SLOTS: &[(f64, f64)] = &[(0.2, -2.9), (0.18, -2.9), (0.16, -2.9), (0.08, -3.), (-0.02, -3.1), (-0.06, -3.1)];
/// Gimnyangjang (19059, 25070).
const ROW: &[(f64, f64)] =
    &[(-0.2, -1.7), (-0.09, -1.7), (0.055, -1.1), (0.085, -1.6), (0.14, -1.6), (0.18, -0.8), (0.195, -0.8), (0.27, -0.7), (0.3, -0.7)];
/// City Hall·Yongin Univ. from the side of its eave (25108).
const EAVE: &[(f64, f64)] =
    &[(0.184, -1.7), (0.094, -1.9), (0.037, -1.9), (-0.064, -1.9), (-0.106, -2.), (-0.17, -2.1), (-0.21, -1.9), (-0.31, -1.9), (-0.415, -2.)];
/// Dongbaek, on the plaza (25479, 46481).
const PLAZA: &[(f64, f64)] = &[(0.365, -2.), (0.35, -2.), (0.33, -2.), (0.315, -2.), (0.285, -2.), (0.22, -2.), (0.17, -3.1), (0.01, -3.1)];
/// Eojeong (25458).
const EOJEONG: &[(f64, f64)] = &[(0.35, -2.9), (0.31, -2.9), (0.23, -2.9), (0.18, -3.), (0.145, -3.1), (0.095, -3.1)];
/// Chodang (25461).
const CHODANG: &[(f64, f64)] = &[(0.335, -2.2), (0.22, -2.2), (0.19, -2.2), (0.117, -3.2)];
const DUNJEON: &[(f64, f64)] = &[(0.4, -3.3), (0.1, -2.2), (0.06, -2.2), (-0.1, -2.1), (-0.24, -2.)];
/// The same on the side of the stairs, where the row begins at the other end (25074).
const DUNJEON_STREET: &[(f64, f64)] = &[(-0.4, -3.3), (-0.1, -2.2), (-0.06, -2.2), (0.1, -2.1), (0.24, -2.)];
/// The end with the glass towers and the folded stairs, as seen at Jiseok (25460), City Hall
/// (25108), Myongji Univ. (19058), Gimnyangjang (46713), Bopyeong (47011, 46592), Dunjeon (47026)
/// and Chodang (25461). At Samga the end by the crossover has none (19056, 25068).
fn towers(code: &str) -> Option<f64> {
    match code {
        "Y112" | "Y115" | "Y119" | "Y122" => Some(-1.),
        "Y116" | "Y117" | "Y118" | "Y121" | "Y123" => Some(1.),
        _ => None,
    }
}
/// The end wall with the name on its louvres (47033, 46714, 47026). The other ends are not seen.
fn named_end(code: &str) -> Option<f64> {
    match code {
        "Y118" | "Y119" => Some(-1.),
        "Y123" => Some(1.),
        _ => None,
    }
}
/// The name there is without the Chinese characters of the side walls.
fn end_name(b: &Batch, st: &Platform) -> Mat {
    super::hall_fittings::print(b, &format!("Yongin end {}", st.stop.code), 1280., 256., 1., |p| {
        crate::scene::concourse::rect(p, "#918a80", 0., 0., 1280., 256.);
        crate::scene::concourse::write(p, &format!("{}역", st.stop.name), 640., 96., 136., 1100., "#f0f0ea", 700);
        crate::scene::concourse::write(p, &st.stop.en, 640., 208., 62., 1000., "#f0f0ea", 600);
    })
}
/// `side` is that of `Access`: 1 is on the left of a train bound for Everland.
fn facade(code: &str, side: f64) -> Facade {
    let of = |clad, name, louvre, glass, vents| Facade { clad, name, louvre, glass, vents };
    match code {
        "Y110" => of(0xa39d94, -0.3, false, Some([0., 99., -2.9, 5.4, 4.]), &[]),
        "Y112" => of(0x9b938a, -0.38, false, Some([-0.32, 10., -3.3, 2.6, 3.]), &[(0.35, -2.9), (0.45, -2.9)]),
        "Y113" => of(0xa3978a, 0.355, false, None, EOJEONG),
        // Both photographs (25479, 46481) are of the plaza. The other side is an estimate.
        "Y114" if side > 0. => of(0xa3917a, 0.38, false, Some([-0.325, 10., -3.3, 4.2, 6.]), PLAZA),
        "Y114" => of(0xa3917a, 0.38, false, None, SLOTS),
        // Window at the low end, beside the steps (25461, 46904).
        "Y115" if side > 0. => of(0xa5957e, 0.39, false, Some([-0.345, 8.6, -3.3, 2., 4.]), CHODANG),
        "Y115" => of(0xa5957e, 0.39, false, None, CHODANG),
        "Y116" => of(0x9c958c, 0.3, false, Some([0.19, 14.4, -3.3, 4.6, 8.]), &[(-0.14, -1.6), (-0.17, -1.6), (-0.28, -3.2)]),
        "Y117" if side > 0. => of(0xb1ada5, -0.25, true, Some([0.38, 10., -3.3, 2.4, 3.]), EAVE),
        "Y117" => of(0xb1ada5, -0.33, true, Some([0.12, 29., -3.8, 1.9, 2.]), &[]),
        "Y118" => of(0xaaa49a, -0.34, true, Some([0.24, 20., -3.1, 2.1, 2.]), &[]),
        "Y119" => of(0xb0aba2, -0.36, true, Some([-0.36, 11., -3.3, 2., 2.]), ROW),
        // One photograph (19079), taken from the side without the two flights.
        "Y120" => of(0xaca69d, -0.28, true, Some([0.24, 20., -3., 2., 2.]), &[(-0.22, -1.9), (-0.14, -1.8), (-0.4, -2.9)]),
        "Y121" => of(0xc2baad, -0.36, false, Some([0., 99., -3.6, 1.7, 2.]), &[]),
        "Y122" => of(0xa89e92, if side > 0. { 0.35 } else { -0.4 }, false, Some([-0.32, 9.4, -3.2, 2.7, 3.]), &[(0.02, -2.7), (0.06, -2.7), (0.2, -2.7)]),
        // The name is seen on the side of the stairs (25074).
        _ => of(0xa3957f, if side > 0. { 0.34 } else { -0.34 }, true, None, if side > 0. { DUNJEON } else { DUNJEON_STREET }),
    }
}

/// Along the line towards Everland, then outwards from the wall of the second track.
fn plaza(code: &str) -> Option<([f64; 4], &'static Pavement)> {
    match code {
        "Y113" => Some(([-16., 14., 7., 20.], &BLOCK)),
        "Y114" => Some(([-24., 24., 0.2, 18.], &SLAB)),
        "Y115" => Some(([-24., 24., 0.2, 24.], &BLOCK)),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn body(b: &Batch, st: &Platform, a: f64, z: f64, lo: f64, hi: f64, axis: f64, labels: &Signs, hall: Option<&Hall>) {
    let c = &b.course;
    let l = lo - 0.16;
    let r = hi + 0.16;
    let mid = (l + r) / 2.;
    let u = a - 0.4;
    let v = z + 0.4;
    let clad = facade(&st.stop.code, 1.).clad;
    let foot = js::min(
        js::min(rail_foot(c, a, mid, -30., r - l, 1.), rail_foot(c, z, mid, -30., r - l, 1.)),
        rail_foot(c, st.d, mid, -30., r - l, 1.),
    );
    // The walls of Dongbaek and Chodang reach the plaza. City Hall·Yongin
    // Univ. stands on piers above lower ground.
    let grounded = matches!(&*st.stop.code, "Y114" | "Y115");
    let bottom = if st.stop.code != "Y117" && (foot > -9.4 || grounded) { js::min(-6.2, foot) } else { -6.2 };
    for s in [-1., 1.] {
        let x = if s < 0. { l } else { r };
        let look = facade(&st.stop.code, s * c.dir);
        // Behind the glass the wall is open where the hall has its window.
        let light = hall.and_then(window).filter(|(_, side)| *side == s).map(|(run, _)| run);
        let beside = |[p, q]: [f64; 2]| {
            let runs = light.map_or([[p, q], [q, q]], |[m, n]| [[p, js::min(q, m)], [js::max(p, n), q]]);
            runs.into_iter().filter(|[p, q]| q - p > 0.01)
        };
        let [low, high] = look.glass.map_or([0.; 2], |[_, _, y, h, _]| [y - h / 2., y + h / 2.]);
        for [p, q] in beside([u, v]) {
            b.sweep(Mat::BASE, p, q, &[P(x, bottom), P(x, 0.5), P(x - s * 0.3, 0.5)], clad, 1.6, 5.);
        }
        if let (Some([m, n]), Some(hall)) = (light, hall) {
            b.sweep(Mat::BASE, m, n, &[P(x, bottom), P(x, low)], clad, 1.6, 5.);
            b.sweep(Mat::BASE, m, n, &[P(x, high), P(x, 0.5), P(x - s * 0.3, 0.5)], clad, 1.6, 5.);
            // The reveal between this wall and that of the hall.
            let inner = if s < 0. { hall.left } else { hall.right };
            let [sill, head] = window_heights(hall);
            let (at, w) = ((x + inner) / 2., js::abs(inner - x));
            for y in [sill - 0.02, head + 0.02] {
                b.box_(Mat::BASE, (m + n) / 2., at, y, w, 0.04, n - m, 0xb9b4aa);
            }
            for d in [m - 0.02, n + 0.02] {
                b.box_(Mat::BASE, d, at, (sill + head) / 2., w, head - sill + 0.08, 0.04, 0xb9b4aa);
            }
        }
        for y in std::iter::successors(Some(-0.55), |y| Some(y - 1.12)).take_while(|&y| y > -6.) {
            for [p, q] in if y > low && y < high { beside([u, v]).collect::<Vec<_>>() } else { vec![[u, v]] } {
                b.sweep(Mat::BASE, p, q, &[P(x + s * 0.006, y), P(x + s * 0.006, y + 0.024)], JOINT, 1., 5.);
            }
        }
        let n = js::round((v - u) / 1.9);
        for i in js::range(1., n) {
            if light.is_some_and(|[p, q]| (p..q).contains(&(u + (v - u) * i / n))) {
                continue;
            }
            b.box_(Mat::BASE, u + (v - u) * i / n, x + s * 0.004, (-6.2 + 0.5) / 2., 0.016, 6.7, 0.024, JOINT);
        }
        // Ticket hall window, vents and the louvred plant floor.
        // Sweeps keep the long bands on the wall where the platforms curve.
        let strip = |key: Mat, out: f64, y: f64, h: f64, color: u32, [p, q]: [f64; 2]| {
            b.sweep(key, p, q, &[P(x + s * out, y - h / 2.), P(x + s * out, y + h / 2.)], color, 1., 5.);
        };
        if let Some([at, long, y, h, rows]) = look.glass {
            // The doors to the bridges stand between the windows.
            let mut runs = vec![window_run(c, st, a, z, at, long)];
            for e in accesses(&st.stop.code).iter().filter(|e| e.side * c.dir == s) {
                let door = st.d + c.dir * e.at;
                runs = runs.into_iter().flat_map(|[p, q]| [[p, js::min(q, door - 1.65)], [js::max(p, door + 1.65), q]]).filter(|[p, q]| q - p > 1.).collect();
            }
            for span in runs {
                let (p, l) = (span[0], span[1] - span[0]);
                strip(Mat::GLASS, 0.03, y, h, if st.stop.code == "Y110" { 0x5fa39c } else { 0x7d9da0 }, span);
                for run in beside(span) {
                    strip(Mat::RUBBER, 0.014, y, h, 0x506166, run);
                }
                let n = js::round(l / 1.6);
                for i in js::range_to(0., n) {
                    b.box_(Mat::PAINT, p + l * i / n, x + s * 0.05, y, 0.07, h + 0.06, 0.08, PALE);
                }
                for i in js::range_to(0., rows) {
                    strip(Mat::PAINT, 0.09, y + h * (i / rows - 0.5), 0.07, PALE, span);
                }
            }
        }
        for &(at, y) in look.vents {
            b.box_(Mat::RUBBER, st.d + c.dir * (z - a) * at, x + s * 0.02, y, 0.03, 0.34, 0.62, 0x3a3f41);
        }
        if look.louvre {
            strip(Mat::BASE, 0.05, -5.5, 1.18, 0x918a80, [u, v]);
            for i in (0..8).map(f64::from) {
                strip(Mat::RUBBER, 0.065, -5.98 + i * 0.14, 0.03, 0x5b5853, [u, v]);
            }
        }
        b.face(labels.exterior, st.d + c.dir * (z - a) * look.name, x + s * 0.1, if st.stop.code == "Y117" { -0.75 } else { -1.35 }, 6.4, 1.28, s * HALF, WHITE, 0.);
    }
    for d in [u, v] {
        b.box_(Mat::BASE, d, mid, (bottom - 1.3) / 2., r - l, -1.3 - bottom, 0.12, clad);
        for s in [-1., 1.] {
            let wall = if s < 0. { l } else { r };
            let edge = axis + s * (axis + st.edge + 0.17);
            b.box_(Mat::BASE, d, (wall + edge) / 2., -0.4, js::abs(wall - edge), 1.8, 0.12, clad);
        }
        let out = if d == u { -1. } else { 1. };
        if named_end(&st.stop.code) == Some(out * c.dir) {
            b.box_(Mat::BASE, d + out * 0.08, mid, -5.5, r - l, 1.18, 0.05, 0x918a80);
            for i in (0..8).map(f64::from) {
                b.box_(Mat::RUBBER, d + out * 0.11, mid, -5.98 + i * 0.14, r - l, 0.03, 0.012, 0x5b5853);
            }
            let key = end_name(b, st);
            b.face(key, d + out * 0.14, mid, -5.5, 4.5, 0.9, if out > 0. { PI } else { 0. }, WHITE, 0.);
        }
    }
    if let Some(hall) = hall {
        door_heads(b, hall, c.line.train.floor - 0.026);
    }
    // The floor of the ticket hall, at the foot of the stairs. The hall lays its own.
    if st.stop.code != "Y110" {
        let low = c.line.train.floor - 0.026 - UNDERPASS_DROP - if hall.is_some() { 0.05 } else { 0. };
        b.sweep(Mat::GRANITE, u, v, &[P(l, low - 0.002), P(r, low - 0.002)], 0xb9b6ae, 1.2, 5.);
    }
    let deck = js::max(bottom, -6.2) + 0.7;
    for o in accesses(&st.stop.code) {
        exitway(b, st.d, if o.side * c.dir < 0. { l } else { r }, deck, o, c.dir, labels.pylon, everline_hue(&st.stop.code));
    }
    if let Some(route) = footbridges(&st.stop.code) {
        footbridge(b, st.d, axis, if c.dir > 0. { r } else { l }, deck, route, c.dir, labels.pylon, everline_hue(&st.stop.code));
    }
    // Paving seen in front of the halls. It follows the terrain and leaves roads free.
    if let Some(([from, to, near, far], kind)) = plaza(&st.stop.code) {
        let m = |d: f64| st.d + c.dir * d;
        let wall = if c.dir > 0. { r } else { l };
        pave(b, js::min(m(from), m(to)), js::max(m(from), m(to)), wall + c.dir * near, wall + c.dir * far, kind);
    }
    if st.stop.code == "Y115" {
        plaza_steps(b, st.d - c.dir * 6., if c.dir > 0. { r } else { l }, deck, c.dir);
    }
    // Stairs and lift outside one end.
    if let Some(out) = towers(&st.stop.code).map(|end| end * c.dir) {
        let end = if out > 0. { v } else { u };
        let f = c.line.train.floor - 0.026;
        for s in [-1., 1.] {
            let wall = if s < 0. { l } else { r };
            let exit = st.stop.code == "Y121" && s == -c.dir;
            let ground = exit.then(|| street(b, end + out * 1.75, wall - s * 1.4));
            end_stairs(b, end, wall, out, -s, f, -5.9, f + 4.4, ground);
            if exit {
                name_pylon(b, labels.pylon, end + out * 5.5, wall + s * 1.2, everline_hue(&st.stop.code));
            }
        }
    }
    if bottom < -6.2 {
        return;
    }
    b.sweep(Mat::CEMENT, u, v, &[P(l, bottom), P(r, bottom)], 0x9d9a92, 2.4, 5.);
    // Three pairs of square piers carry the hall over the street or stream.
    for at in [-0.34, 0., 0.34] {
        for s in [-1., 1.] {
            let Some(site) = rail_pier_site(c, (u + v) / 2. + (v - u) * at, &|_| mid + s * (r - l) * 0.27, &[0.]) else {
                continue;
            };
            if site.d < u + 1.4 || site.d > v - 1.4 {
                continue;
            }
            let x = mid + s * (r - l) * 0.27 + site.posts[0];
            if x < l + 1.1 || x > r - 1.1 {
                continue;
            }
            let base = rail_foot(c, site.d, x, -16., 2., 2.4);
            b.box_(Mat::COLUMN, site.d, x, (base - 6.2) / 2., 2., -6.2 - base, 2.4, 0xa19a8d);
        }
    }
}

// Parallel to stairs() in open_station: the same foot, run and rise.
fn escalator(b: &Batch, foot: f64, x: f64, f: f64) {
    let top = 7.62;
    let run = 14.4;
    let n = js::ceil((top - f) / 0.2);
    for i in js::range(0., n) {
        let h = f + (top - f) * (i + 1.) / n;
        b.box_(Mat::RUBBER, foot + run * (i + 0.5) / n, x, h - 0.16, 0.84, 0.32, run / n + 0.006, 0x3b3e40);
    }
    let climb = Climb { b, d: foot, way: 1., f, steps: n, run: run / n, rise: (top - f) / n, drift: 0., crest: false };
    climb.treads(x, 0.84);
    climb.plate(x, 0.9);
    for s in [-1., 1.] {
        climb.side(x + s * 0.52, Side::Glass(0x7fa9a4));
    }
    climb.post(x + 0.52, true);
    climb.rig(|r| prints(r, &[x], 1.75));
}

// Down to the same landing as underpass_steps. The well has its own cheek
// away from the stairs, a dark floor and an end wall. `s` is the side of that
// cheek, 0 for none, and `way` leads down along the line. With a `hall` the end
// stays open.
pub fn descending(b: &Batch, from: f64, x: f64, f: f64, s: f64, way: f64, hall: bool) {
    let low = f - UNDERPASS_DROP;
    let foot = from + way * 1.05;
    let run = UNDERPASS_DROP / js::tan(PI / 6.);
    let n = js::round(UNDERPASS_DROP / 0.2);
    let end = foot + way * run;
    for i in js::range(0., n) {
        let h = f - UNDERPASS_DROP * (i + 1.) / n;
        b.box_(Mat::RUBBER, foot + way * run * (i + 0.5) / n, x, h - 0.16, 0.84, 0.32, run / n + 0.006, 0x3b3e40);
    }
    b.box_(Mat::RUBBER, (end + from + way * 14.) / 2., x, low - 0.03, 1.18, 0.06, js::abs(from + way * 14. - end), 0x313339);
    if s != 0. {
        b.box_(Mat::CEMENT, from + way * 7., x + s * 0.6, f - 3., 0.052, 6., 14., 0xa9adab);
    }
    if !hall {
        b.box_(Mat::CEMENT, from + way * 13.97, x, f - 3., 1.2, 6., 0.05, 0xa9adab);
    }
    // Seen from the foot it climbs towards the platform.
    let climb = Climb { b, d: end, way: -way, f: low, steps: n, run: run / n, rise: UNDERPASS_DROP / n, drift: 0., crest: true };
    climb.treads(x, 0.84);
    climb.plate(x, 0.9);
    for k in [-1., 1.] {
        let q = x + k * 0.5;
        climb.side(q, Side::Glass(0x7fa9a4));
        // Post with an upright notice at the head of the belt.
        b.box_(Mat::STEEL, from - way * 0.75, q, f + 0.55, 0.15, 1.1, 0.1, 0xb9bcba);
        b.box_(Mat::PAINT, from - way * 0.803, q, f + 0.62, 0.11, 0.78, 0.012, 0xeceeea);
    }
}

// Gangnam Univ. and Jeondae·Everland have the ticket hall over the tracks.
fn lower_hall(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, a: f64, z: f64, lo: f64, hi: f64) {
    let tone = paint(b, st);
    let mid = (lo + hi) / 2.;
    let dir = b.course.dir;
    let y = f + 3.62;
    let ceiling = if WEB_LOOK { tint(tone.ceiling.unwrap_or(0xa38e76), 1.9) } else { super::ku_yongin::soffit() };
    let access = st.d;
    let panel = |u: f64, v: f64, l: f64, r: f64| {
        b.sweep(Mat::PAINT, u, v, &[P(l, y), P(r, y)], ceiling, 1.2, 20.);
    };
    let cx = |p: &Apron| (p.left + p.right) / 2.;
    // An escalator runs beside the stairs, on the window side, at both stations.
    let kangnam = st.stop.code == "Y111";
    let side = |p: &Apron| js::or(p.fence, if p.left < mid { -1. } else { 1. });
    let far = 2.42;
    let mut wells: Vec<[f64; 2]> =
        aprons.iter().map(|p| if side(p) < 0. { [cx(p) - far, cx(p) + 1.17] } else { [cx(p) - 1.17, cx(p) + far] }).collect();
    js::sort_by(&mut wells, |p, q| p[0] - q[0]);
    let hall = upper_hall(&b.course, st, &wells, [lo, hi]);
    let over = |x: f64| wells.iter().any(|&[p, q]| x > p - 0.03 && x < q + 0.03);
    panel(a, access - 6., lo, hi);
    panel(access + 6., z, lo, hi);
    let mut from = lo;
    for &[p, q] in &wells {
        panel(access - 6., access + 6., from, p);
        from = q;
    }
    panel(access - 6., access + 6., from, hi);
    let clear = |x: f64, d: f64| js::abs(d - access) > 6.1 || !over(x);
    for x in js::upto(lo + 0.6, hi, 1.2) {
        if !over(x) {
            b.sweep(Mat::BASE, a, z, &[P(x - 0.012, y - 0.006), P(x + 0.012, y - 0.006)], JOINT, 1., 20.);
        } else {
            for [u, v] in [[a, access - 6.], [access + 6., z]] {
                b.sweep(Mat::BASE, u, v, &[P(x - 0.012, y - 0.006), P(x + 0.012, y - 0.006)], JOINT, 1., 20.);
            }
        }
    }
    for d in js::upto(a + 0.6, z, 0.6) {
        if js::abs(d - access) > 6. {
            b.box_(Mat::BASE, d, mid, y - 0.004, hi - lo, 0.006, 0.02, JOINT);
        }
    }
    for p in aprons.iter() {
        let s = js::or(p.fence, if p.left < mid { -1. } else { 1. });
        let wall = if s < 0. { p.left } else { p.right };
        let edge = if s < 0. { p.right } else { p.left };
        let row = edge + s * 0.95;
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(row - 0.1, y - 0.01), P(row - 0.1, y - 0.07), P(row + 0.1, y - 0.07), P(row + 0.1, y - 0.01)],
            0xd6d6d0,
            1.,
            20.,
        );
        b.sweep(Mat::LAMP, a, z, &[P(row - 0.062, y - 0.074), P(row + 0.062, y - 0.074)], 0xeef2f4, 1., 20.);
        for d in js::upto(a + 2.4, z - 1., 2.4) {
            for q in [cx(p) - 1.55, cx(p) + 1.55] {
                if clear(q, d) {
                    b.box_(Mat::LAMP, d, q, y - 0.01, 0.6, 0.02, 1.18, 0xcfd8dc);
                    for j in (-2..=2).map(f64::from) {
                        b.box_(Mat::STEEL, d + j * 0.2, q, y - 0.026, 0.6, 0.02, 0.016, 0xd7d9d7);
                    }
                }
            }
        }
        // White mosaic columns with a flared metal head.
        for off in [-15.6, 10.2] {
            let d = st.d + off * dir;
            let x = cx(p);
            if super::ku_yongin::column(b, d, x, f, y) {
                continue;
            }
            b.pole(Mat::TILE, d, x, (f + y - 0.72) / 2., 0.52, y - 0.72 - f, tone.post.unwrap_or(0xdcdcd8));
            b.pole(Mat::STEEL, d, x, f + 0.07, 0.54, 0.14, 0xb7b4ac);
            b.pole(Mat::STEEL, d, x, y - 0.76, 0.535, 0.09, 0xb7b4ac);
            for j in (0..4).map(f64::from) {
                b.pole(Mat::PAINT, d, x, y - 0.64 + j * 0.18, 0.58 + j * 0.075, 0.18, 0xa9a49a);
            }
        }
        stairs(b, st, cx(p), f, labels, false, y, access);
        escalator(b, st.d - 7.8, cx(p) + s * 1.76, f);
        glazing(b, a, z, wall, s, f, |_| y, false);
        end_screens(b, a, z, wall, s, f, |_, _| y + 0.4, edge + s * 0.55, true);
        stone_bands(b, st, p, f, a, z);
        furniture(b, st, labels, wall, s, f, |_| y, a, z, mid, true);
        // The front of the terminus towards Giheung has no lift towers. Kangnam Univ. has one
        // towards Everland, on the side of the hill (25106).
        for d in [a - 1.3, z + 1.3] {
            let ahead = (d - st.d) * dir > 0.;
            let built = if kangnam { !ahead || s != dir } else { ahead };
            if built {
                tower(b, d, wall - s * 1.55, f);
            }
        }
    }
    // Glazed upper storey and light spandrel over the tracks. The roof bows
    // along the line, highest past the middle, and turns down at its edges.
    // Over a hall it is higher and flatter, to clear the ceiling at either end. An estimate.
    let (peak, fall) = if hall.is_some() { (f + 10.65, 0.45) } else { (f + 9.5, 1.) };
    let u = a - 0.5;
    let v = z + 0.5;
    let l = lo - 0.3;
    let r = hi + 0.3;
    if let Some(hall) = &hall {
        deck_slab(b, st, hall, [u - st.d + 0.15, v - st.d - 0.15], [l + 0.05, r - 0.05], 0x8b8984);
    }
    let bow = |d: f64| {
        let t = (d - st.d) * dir / (z - st.d) - 0.25;
        let (half, scale) = if t < 0. { (1.25, fall) } else { (0.75, 0.45) };
        -2.1 * js::pow(t / half, 2.) * scale
    };
    let strip = |points: &[ProfilePoint], color: u32| {
        b.sweep_with(Mat::BASE, u, v, points, color, 1.6, 2.6, Sweep { height: Some(&|d, _, h| h + bow(d)), ..Default::default() })
    };
    for s in [-1., 1.] {
        let x = if s < 0. { l } else { r };
        b.sweep(Mat::BASE, u, v, &[P(x, y - 0.1), P(x, y + 1.25)], CLAD, 1.6, 20.);
        let glaze = |p: f64, q: f64, sill: f64| {
            let pane = |d: f64, _: f64, h: f64| if h != 0. { peak - 0.6 + bow(d) } else { sill };
            b.sweep_with(Mat::STEEL, p, q, &[P(x, 0.), P(x, 1.)], 0x587478, 1., 2.6, Sweep { height: Some(&pane), ..Default::default() });
        };
        // The storey has dark panes all round, clear ones where the hall has its window.
        match hall.as_deref().and_then(|hall| Some((window(hall).filter(|(_, side)| *side == s)?.0, window_heights(hall)))) {
            Some(([m, n], [sill, head])) => {
                glaze(u, m, y + 1.25);
                glaze(n, v, y + 1.25);
                glaze(m, n, head);
                b.sweep(Mat::STEEL, m, n, &[P(x, y + 1.25), P(x, sill)], 0x587478, 1., 2.6);
                b.sweep(Mat::GLASS, m, n, &[P(x, sill), P(x, head)], 0x7d9da0, 1., 2.6);
            }
            None => glaze(u, v, y + 1.25),
        }
        strip(&[P(x, peak - 0.6), P(x - s * 0.2, peak - 0.18), P(x - s * 0.8, peak)], 0xb4b2aa);
        for h in [2.3, 3.35] {
            b.sweep(Mat::PAINT, u, v, &[P(x + s * 0.05, y + h), P(x + s * 0.05, y + h + 0.07)], PALE, 1., 20.);
        }
        let n = js::round((v - u) / 1.6);
        // The street side of Kangnam Univ. is panelled towards Everland and
        // glazed towards Giheung. The far side has no photograph.
        let solid = kangnam && s == dir;
        if solid {
            let [g, h] = if dir > 0. { [st.d + 1., v] } else { [u, st.d - 1.] };
            let panel = |d: f64, _: f64, k: f64| if k != 0. { peak - 0.6 + bow(d) } else { y - 0.1 };
            let o = Sweep { height: Some(&panel), ..Default::default() };
            b.sweep_with(Mat::BASE, g, h, &[P(x + s * 0.09, 0.), P(x + s * 0.09, 1.)], 0xb9ad9a, 1.6, 2.6, o);
            for k in js::upto(1.3, 5.2, 1.15) {
                b.sweep(Mat::BASE, g, h, &[P(x + s * 0.095, y + k), P(x + s * 0.095, y + k + 0.024)], JOINT, 1., 20.);
            }
            for d in js::upto(g + 1.9, h, 1.9) {
                let top = peak - 0.6 + bow(d);
                b.box_(Mat::BASE, d, x + s * 0.094, (y + peak - 0.6 + bow(d)) / 2., 0.012, top - y, 0.024, JOINT);
            }
        }
        for i in js::range_to(0., n) {
            let d = u + (v - u) * i / n;
            let top = peak - 0.6 + bow(d);
            if solid && (d - st.d) * dir > 1. {
                continue;
            }
            b.box_(Mat::PAINT, d, x + s * 0.03, (y + 1.25 + top) / 2., 0.09, top - y - 1.25, 0.07, PALE);
        }
        let (along, out) = if solid { (14., 0.14) } else { (4., 0.1) };
        b.face(labels.exterior, st.d + dir * along, x + s * out, peak - 1.5, 6.4, 1.28, s * HALF, WHITE, 0.);
    }
    for o in accesses(&st.stop.code) {
        exitway(b, st.d, if o.side * dir < 0. { l } else { r }, y + 0.55, o, dir, labels.pylon, everline_hue(&st.stop.code));
    }
    strip(&[P(l + 0.8, peak), P(mid, peak + 0.12), P(r - 0.8, peak)], 0xa5a49e);
    super::ku_yongin::masts(b, [u, v], mid, (r - l) / 2., |d, _| peak + bow(d));
    let (giheung, everland) = if dir > 0. { (u, v) } else { (v, u) };
    if !kangnam {
        hood(b, giheung, -dir, -dir, l, r, y, peak + bow(giheung));
    }
    let ends = if kangnam { vec![u, v] } else { vec![everland] };
    for d in ends {
        let s = if d == u { -1. } else { 1. };
        let top = peak + bow(d);
        b.box_(Mat::BASE, d, mid, y + 0.6, r - l, 1.4, 0.16, 0xaeaaa2);
        b.box_(Mat::BASE, d, mid, top - 0.2, r - l - 0.7, 0.4, 0.3, 0xb4b2aa);
        // Panels with two sets of small panes side by side close Kangnam Univ. towards Everland (25106).
        if kangnam && d == everland {
            b.box_(Mat::BASE, d, mid, (y + 1.3 + top - 0.4) / 2., r - l, top - y - 1.7, 0.1, 0xb9b5ac);
            for h in js::upto(y + 1.9, top - 0.6, 1.15) {
                b.box_(Mat::BASE, d + s * 0.055, mid, h, r - l, 0.024, 0.012, JOINT);
            }
            for i in js::range(1., 7.) {
                b.box_(Mat::BASE, d + s * 0.055, l + (r - l) * i / 7., (y + 1.3 + top - 0.4) / 2., 0.024, top - y - 1.7, 0.012, JOINT);
            }
            for side in [-1., 1.] {
                for i in (0..4).map(f64::from) {
                    let x = mid + side * (r - l) * 0.2 + (i - 1.5) * 0.52;
                    b.box_(Mat::RUBBER, d + s * 0.06, x, top - 1.7, 0.46, 0.3, 0.02, 0x3a4447);
                }
            }
            continue;
        }
        b.box_(Mat::STEEL, d, mid, (y + 1.3 + top - 0.4) / 2., r - l, top - y - 1.7, 0.1, 0x587478);
        for h in [2.3, 3.35] {
            b.box_(Mat::PAINT, d + s * 0.06, mid, y + h, r - l, 0.07, 0.06, PALE);
        }
        for i in (0..=11).map(f64::from) {
            b.box_(Mat::PAINT, d + s * 0.06, l + (r - l) * i / 11., (y + 1.3 + top - 0.4) / 2., 0.07, top - y - 1.7, 0.06, PALE);
        }
    }
}

/// West front of Jeondae·Everland (Jt-wJk5vgaQ, 1645 to 1700 s): a blank grey
/// metal box over the tracks. Its far corner is rounded and leans inwards to a
/// recessed soffit, and a thin roof slab runs out on the near side.
/// `out` points along the track, `right` to the rounded side.
#[allow(clippy::too_many_arguments)]
fn hood(b: &Batch, end: f64, out: f64, right: f64, l: f64, r: f64, y: f64, top: f64) {
    let (mid, half) = ((l + r) / 2., (r - l) / 2. + 0.35);
    let face = end + out * 2.4;
    let (color, seam) = (0x9aa1a4, 0x7d8487);
    // Height above the soffit, then how far each side stands in.
    let rows = [
        (-0.1, 1.55, 0.55),
        (1.1, 1.05, 0.32),
        (2.6, 0.55, 0.12),
        (top - y - 1.5, 0.2, 0.),
        (top - y - 0.75, 0.28, 0.),
        (top - y - 0.3, 0.62, 0.),
        (top - y + 0.02, 1.15, 0.),
        (top - y + 0.12, 1.9, 0.),
    ];
    let at = |d: f64, row: (f64, f64, f64), s: f64| b.coord(d, mid + s * right * (half - if s > 0. { row.1 } else { row.2 }), y + row.0);
    for (i, pair) in rows.windows(2).enumerate() {
        let (p, q) = (pair[0], pair[1]);
        let tone = if i == 0 { 0x8b9194 } else { color };
        let [g, h, j, k] = [at(face, p, -1.), at(face, p, 1.), at(face, q, 1.), at(face, q, -1.)];
        if right * out > 0. {
            b.quad(Mat::BASE, h, g, k, j, tone, 1.6);
        } else {
            b.quad(Mat::BASE, g, h, j, k, tone, 1.6);
        }
        for s in [-1., 1.] {
            let [m, n, o, t] = [at(face, p, s), at(end, p, s), at(end, q, s), at(face, q, s)];
            if s * right * out > 0. {
                b.quad(Mat::BASE, m, n, o, t, tone, 1.6);
            } else {
                b.quad(Mat::BASE, n, m, t, o, tone, 1.6);
            }
        }
    }
    for h in [1.55, 3.05, 4.5] {
        if h < top - y - 1.4 {
            let x = |s: f64| mid + s * right * (half - if s > 0. { 0.62 } else { 0.2 });
            b.rod(Mat::BASE, b.coord(face + out * 0.012, x(-1.), y + h), b.coord(face + out * 0.012, x(1.), y + h), 0.012, seam, 0.);
        }
    }
    for x in js::upto(mid - half + 2.2, mid + half - 1.6, 2.1) {
        b.box_(Mat::BASE, face + out * 0.008, x, y + (top - y) * 0.47, 0.022, (top - y) * 0.78, 0.012, seam);
    }
    b.box_(Mat::BASE, (end + face) / 2., mid - right * 0.5, y - 0.06, 2. * half - 2.1, 0.12, 2.4, 0xa3957e);
    // The slab runs out past the near wall on slanted brackets.
    let w = 2. * half + 0.1;
    let x = mid - right * (half + 1.85 - w / 2.);
    b.box_(Mat::BASE, (end + face) / 2. + out * 0.2, x, top + 0.1, w, 0.16, 2.9, 0x9ba0a2);
    for o in [-0.7, 0.7] {
        let d = (end + face) / 2. + o;
        let foot = b.coord(d, mid - right * (half - 0.05), top - 1.);
        b.rod(Mat::PAINT, foot, b.coord(d, mid - right * (half + 1.4), top), 0.07, 0x9ba0a2, 0.);
    }
    // Sand-coloured round posts with flared heads stand outside both tracks.
    for s in [-1., 1.] {
        let q = mid + s * (mid + 3.05);
        let d = face - out * 0.75;
        b.pole(Mat::CEMENT, d, q, (y - 1.6) / 2., 0.42, y + 0.8, 0xb9a88b);
        let head = [P(q - 1.15, y - 0.12), P(q + 1.15, y - 0.12), P(q + 0.42, y - 0.95), P(q - 0.42, y - 0.95), P(q - 1.15, y - 0.12)];
        b.sweep(Mat::CEMENT, d - 0.5, d + 0.5, &head, 0xb9a88b, 1.6, 3.2);
    }
}

// Open steel lift tower outside each corner of the over-track building.
fn tower(b: &Batch, d: f64, x: f64, f: f64) {
    let h = f + 8.3;
    let base = -1.2;
    for s in [-1., 1.] {
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d + k * 0.95, x + s * 1.05, (h + base) / 2., 0.2, h - base, 0.2, 0xaaa9a3);
        }
    }
    for y in [f + 0.1, f + 2.7, f + 5.4, h] {
        for s in [-1., 1.] {
            b.box_(Mat::PAINT, d, x + s * 1.05, y, 0.18, 0.2, 1.9, 0xaaa9a3);
            b.box_(Mat::PAINT, d + s * 0.95, x, y, 2.1, 0.2, 0.18, 0xaaa9a3);
        }
    }
    for s in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + s * 1.02, (h + f) / 2., 0.03, h - f, 1.8, PANE);
        b.box_(Mat::GLASS, d + s * 0.92, x, (h + f) / 2., 2., h - f, 0.03, PANE);
        for y in [f + 0.1, f + 2.7] {
            b.rod(Mat::PAINT, b.coord(d + s * 0.98, x - 1., y), b.coord(d + s * 0.98, x + 1., y + 2.6), 0.05, 0xaaa9a3, 0.);
        }
    }
    b.box_(Mat::BASE, d, x, h + 0.12, 2.4, 0.16, 2.2, 0xa5a49e);
}
