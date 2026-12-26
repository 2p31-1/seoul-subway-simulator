//! src/scene/gyeongwon-verge.ts
use crate::canvas::{Align, Baseline, Font, Pen, Stack, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Side, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::gyeongwon_station::gwe_parked;
use crate::scene::road_models::RoadVehicle;
use crate::scene::seoul_facades::tree;
use crate::scene::gyeongwon_yard::gyeongwon_extra;
use crate::scene::stations::neighbour::bush_beside;
use crate::scene::open_concrete::cement;
use crate::scene::verge::{VergeLand, creeper as leaves, grass_clump, verge_land};
use crate::scene::way::gap_at;
use crate::seoul::noise::CREEPER;
use std::sync::{Arc, LazyLock};

// Window observations Xvh-pNZYm0U 5–75 s, Xh5pBU8MKYw 3:46–7:53,
// csWeFl3leX8 0:10–0:50. Endpoints and seasonal cover are estimates.
// Each distance is signed from the station centre toward Wangsimni.
/// Window wall or fence along a strip.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wall {
    Stripe,
    Blue,
    Screen,
    Mesh,
}
#[derive(Clone, Copy, Debug)]
struct Verge {
    code: &'static str,
    start: f64,
    end: f64,
    side: f64,
    offset: Option<f64>,
    wall: Option<Wall>,
    dense: bool,
    wood: bool,
    meadow: bool,
    brush: bool,
    climb: Option<f64>,
    planes: bool,
    willows: bool,
    crest: bool,
    turf: bool,
    hedge: bool,
    stones: bool,
    belt: bool,
}
const STRIP: Verge = Verge {
    code: "",
    start: 0.,
    end: 0.,
    side: 0.,
    offset: None,
    wall: None,
    dense: false,
    wood: false,
    meadow: false,
    brush: false,
    climb: None,
    planes: false,
    willows: false,
    crest: false,
    turf: false,
    hedge: false,
    stones: false,
    belt: false,
};
/// The terrain at the line, when the world supplies it.
struct Land(Option<Arc<VergeLand>>);
impl Land {
    fn of(c: &Course) -> Self {
        Self(verge_land(c))
    }
    fn ground(&self, x: f64, z: f64) -> Option<f64> {
        self.0.as_ref()?.ground.as_ref().map(|f| f(x, z))
    }
    fn clear(&self, x: f64, z: f64, width: f64) -> bool {
        self.0.as_ref().is_none_or(|l| (l.planting_clear)(x, z, width))
    }
}
const SANS: Stack = &["sans-serif"];
const WORK_FENCE: f64 = 14.6;

const STRIPS: &[Verge] = &[
    // Bushes behind the thin green fence and a long blue hoarding (59625, 59626).
    Verge { code: "K110", start: 395., end: 510., side: 1., dense: true, ..STRIP },
    Verge { code: "K110", start: 395., end: 545., side: 1., hedge: true, ..STRIP },
    Verge { code: "K110", start: 440., end: 560., side: 1., offset: Some(27.), wall: Some(Wall::Blue), ..STRIP },
    Verge { code: "K110", start: 495., end: 616., side: -1., dense: true, ..STRIP },
    Verge { code: "K110", start: 511., end: 630., side: 1., dense: true, ..STRIP },
    Verge { code: "K110", start: 679., end: 876., side: 1., dense: true, ..STRIP },
    Verge { code: "K110", start: 685., end: 871., side: -1., ..STRIP },
    // Nothing but grass stands before the wall with the bare patches (Xh5pBU8MKYw 95 s).
    Verge { code: "K111", start: -973., end: if WEB_LOOK { -120. } else { -813. }, side: 1., dense: true, ..STRIP },
    Verge { code: "K111", start: -735., end: if WEB_LOOK { -735. } else { -189. }, side: 1., dense: true, ..STRIP },
    // Low weeds before the road and its wall (Xh5pBU8MKYw 140-150 s).
    Verge { code: "K111", start: -189., end: if WEB_LOOK { -189. } else { -120. }, side: 1., ..STRIP },
    // Overgrown bank up to the window sill, a green fence on top (59637-59644).
    Verge { code: "K111", start: if WEB_LOOK { -640. } else { -735. }, end: -195., side: 1., crest: true, ..STRIP },
    Verge { code: "K111", start: -987., end: -184., side: -1., dense: true, ..STRIP },
    Verge { code: "K111", start: 113., end: 702., side: -1., dense: true, ..STRIP },
    // Saplings and weeds before the overgrown wall (59654-59656).
    Verge { code: "K111", start: 108., end: 326., side: 1., hedge: true, ..STRIP },
    Verge { code: "K111", start: 264., end: 695., side: 1., dense: true, wood: true, ..STRIP },
    Verge { code: "K112", start: -681., end: -454., side: -1., ..STRIP },
    Verge { code: "K112", start: -416., end: -270., side: -1., ..STRIP },
    Verge { code: "K112", start: -681., end: -577., side: 1., offset: Some(WORK_FENCE), wall: Some(Wall::Screen), ..STRIP },
    Verge { code: "K112", start: -577., end: -552., side: 1., offset: Some(WORK_FENCE), wall: Some(Wall::Mesh), ..STRIP },
    // Dry-laid stones in two heaps behind the grass past the church (59661).
    Verge { code: "K112", start: -550., end: -484., side: 1., offset: Some(12.4), stones: true, ..STRIP },
    Verge { code: "K112", start: -481., end: -454., side: 1., offset: Some(WORK_FENCE), ..STRIP },
    Verge { code: "K112", start: -337., end: -112., side: 1., offset: Some(35.8), wall: Some(Wall::Blue), ..STRIP },
    Verge { code: "K112", start: -76., end: 84., side: 1., offset: Some(36.1), ..STRIP },
    Verge { code: "K112", start: 183., end: 294., side: 1., offset: Some(36.8), wall: Some(Wall::Blue), ..STRIP },
    Verge { code: "K112", start: 318., end: 452., side: -1., ..STRIP },
    // Grass from the ballast on and thick scrub behind (59678, 59679).
    Verge { code: "K112", start: 300., end: 528., side: 1., meadow: true, dense: true, ..STRIP },
    Verge { code: "K112", start: 300., end: 610., side: 1., turf: true, ..STRIP },
    Verge { code: "K112", start: 465., end: 600., side: 1., hedge: true, ..STRIP },
    Verge { code: "K112", start: 528., end: 886., side: 1., dense: true, ..STRIP },
    Verge { code: "K112", start: 925., end: 1141., side: 1., ..STRIP },
    // No trees before the wall of the riverside road (Xh5pBU8MKYw 450, 455 s).
    Verge { code: "K113", start: -1072., end: if WEB_LOOK { -132. } else { -511. }, side: 1., dense: true, ..STRIP },
    Verge { code: "K113", start: -401., end: if WEB_LOOK { -401. } else { -132. }, side: 1., dense: true, ..STRIP },
    // An unbroken belt of shrubs, taller than a person, fills the narrow strip
    // before Seobinggo-ro. The road and its traffic show over it (aerials of
    // July 2020, data.si.re.kr 06U00201Ba62000 and 06U00204Ba22000). West of
    // the ramp over the tracks 06U00203Ba62000 shows the same belt; its end
    // there is an estimate.
    Verge { code: "K113", start: -1400., end: -174., side: -1., belt: true, ..STRIP },
    // Undergrowth climbs the foot of the riverside road wall (59692, 59693).
    Verge { code: "K113", start: -560., end: -370., side: 1., brush: true, ..STRIP },
    // Creeper that swells over the top of its fence (59687, 59688, 59707).
    Verge { code: "K113", start: -1078., end: -726., side: 1., climb: Some(1.75), ..STRIP },
    Verge { code: "K113", start: 130., end: 425., side: 1., climb: Some(0.15), ..STRIP },
    // Bushes behind the two-rail fence (59710).
    Verge { code: "K113", start: 470., end: 690., side: 1., climb: Some(-0.3), ..STRIP },
    Verge { code: "K114", start: 800., end: 1400., side: 1., meadow: true, dense: true, ..STRIP },
    // Willows and round crowns behind the meadow leave little of the river
    // (59734, 59736).
    Verge { code: "K114", start: 740., end: 1300., side: 1., willows: true, ..STRIP },
    // Plane trees close the view of the river (59739, 59740).
    Verge { code: "K115", start: -400., end: -235., side: 1., meadow: true, planes: true, ..STRIP },
    Verge { code: "K115", start: 178., end: 705., side: 1., wall: Some(Wall::Stripe), dense: true, ..STRIP },
    Verge { code: "K115", start: 176., end: 667., side: -1., dense: true, ..STRIP },
];

fn draw_ivy(g: &Pen, w: f64, h: f64) {
    let rng = random(913724.);
    for _ in js::range(0., 312.) {
        let y = rng.next() * h;
        let extent = (0.054 + js::pow(rng.next(), 2.) * 0.36) * (0.73 + 0.24 * js::cos(y * 0.037) + 0.18 * js::sin(y * 0.095));
        let lean = (rng.next() - 0.5) * 0.67;
        let start = (rng.next() - 0.12) * 25.;
        g.begin_path();
        g.move_to(start, y);
        g.set_stroke_style(css("#47512a"));
        g.set_line_width(1.8);
        g.line_to(extent * w, y + lean * extent * w);
        g.stroke();
        for _ in js::range(0., extent * 94.) {
            let u = rng.next() * extent * w;
            let v = y + lean * u + (rng.next() - 0.5) * 22.;
            let size = 3.5 + rng.next() * 6.5;
            g.set_fill_style(css((["#354922", "#657934", "#405426", "#768637", "#83924d", "#4b632a"])[(rng.next() * 6.).floor() as usize]));
            g.save();
            g.translate(u, v);
            g.rotate(rng.next() * 2.2 - 1.1);
            g.begin_path();
            g.move_to(-size * 0.53, 0.);
            g.quadratic_curve_to(-size, -size * 1.04, size * 0.36, -size * 0.46);
            g.line_to(size * 1.11, 0.);
            g.line_to(size * 0.26, size * 0.43);
            g.quadratic_curve_to(-size * 0.96, size * 0.86, -size * 0.53, 0.);
            g.fill();
            g.restore();
        }
    }
}

// Hanging shoots over the ribbed acoustic panels. Texture U measures the
// fall from the top of the wall and V follows the running line.
fn creeper(b: &Batch) -> Mat {
    let key = mat("Gyeongwon ivy");
    if b.kit.has(key) {
        return key;
    }
    let map = canvas_map(384., 1024., draw_ivy).repeating();
    b.kit.set("Gyeongwon ivy", super::season::grass(Material { map: Some(Arc::new(map)), alpha_test: 0.39, roughness: 1., ..Material::standard() }));
    // The wall is drawn with the copy that has vertex colours, which leaves the season out.
    if !WEB_LOOK {
        b.kit.edit(key, true, |m| *m = super::season::grass(m.clone()));
    }
    key
}

/// How far the shoots `u` metres from the station hang, of the longest. The print comes round
/// every 5 m, this does not. An estimate, no photograph shows the wall.
fn fall(u: f64) -> f64 {
    0.8 + 0.1 * js::sin(u * 0.21) + 0.06 * js::sin(u * 0.083 + 1.3) + 0.04 * js::sin(u * 0.57 + 0.4)
}

/// Section of the overgrown bank past Yongsan, offsets from its foot.
const BANK: [[f64; 2]; 5] = [[0., -0.6], [2.2, 0.5], [5.4, 1.7], [8., 1.7], [9.5, -1.]];
fn bank_top(o: f64) -> f64 {
    for pair in BANK.windows(2) {
        let ([u, y], [v, h]) = (pair[0], pair[1]);
        if o <= v {
            return y + (h - y) * js::max(0., o - u) / (v - u);
        }
    }
    -1.
}

/// Share of the full height `u` metres along the stones of 59661: a heap with a steep near
/// end that has slumped at the far one, a gap, and a lower one. Lengths are estimates.
fn stone_heaps(u: f64) -> f64 {
    let heap = |a: f64, z: f64, near: f64, far: f64| js::max(0., js::min_of([1., (u - a) / near, (z - u) / far]));
    js::max(heap(5., 37., 0.9, 9.), 0.8 * heap(41., 64., 5., 2.))
}
fn vegetation(b: &Batch, st: &Platform, strip: &Verge, a: f64, z: f64) {
    let c = &b.course;
    let s = c.dir;
    let lo = js::max(a, st.d + (if s > 0. { strip.start } else { strip.end }) * s);
    let hi = js::min(z, st.d + (if s > 0. { strip.end } else { strip.start }) * s);
    if hi <= lo {
        return;
    }
    let sign = strip.side * s;
    let land = Land::of(c);
    let outer = |d: f64| match strip.offset {
        None => {
            if sign > 0. {
                gap_at(c, d)
            } else {
                0.
            }
        }
        Some(offset) => (if s > 0. { 0. } else { gap_at(c, d) }) + s * (offset - 4.48),
    };
    let along = |d: f64| (d - st.d) * s;
    let anchor = |d: f64| outer(d) + sign * 4.48;
    let wall = strip.wall;
    if let Some(Wall::Screen | Wall::Mesh) = wall {
        // Light green sound screen at the church, then a blue mesh belt
        // at the apartment site (Xvh-pNZYm0U, 40–52 s). Keep the spur visible.
        let screen = wall == Some(Wall::Screen);
        let height = if screen { 3.49 } else { 2.25 };
        let name = if screen { "Gyeongwon screen" } else { "Gyeongwon mesh" };
        let glass = mat(name);
        if !b.kit.has(glass) {
            b.kit.set(
                name,
                Material {
                    color: color(if screen { 0xa6c1bd } else { 0x3b5990 }),
                    roughness: 0.46,
                    transparent: true,
                    depth_write: false,
                    opacity: if screen { 0.32 } else { 0.69 },
                    ..Material::standard()
                },
            );
        }
        b.sweep_with(
            Mat::CEMENT,
            lo,
            hi,
            &[P(-0.1, -2.14), P(-0.1, 0.11), P(0.1, 0.11), P(0.1, -2.14)],
            0x8b918b,
            1.6,
            2.,
            Sweep { shift: Some(&anchor), ..Sweep::default() },
        );
        b.sweep_with(
            glass,
            lo,
            hi,
            &[P(0., if screen { 0.09 } else { 0.73 }), P(0., height - 0.36), P(sign * 0.16, height)],
            0xffffff,
            2.,
            2.,
            Sweep { shift: Some(&anchor), ..Sweep::default() },
        );
        if screen {
            for y in [0.18, 0.89, 1.66, 2.42, 3.11, 3.47] {
                let x = if y > 3.2 { sign * 0.175 } else { 0. };
                b.sweep_with(
                    Mat::STEEL,
                    lo,
                    hi,
                    &[P(x - 0.053, y), P(x - 0.053, y + 0.083), P(x + 0.053, y + 0.083), P(x + 0.053, y)],
                    if y > 3.2 { 0xbcaf48 } else { 0x98a9a4 },
                    1.6,
                    2.,
                    Sweep { shift: Some(&anchor), ..Sweep::default() },
                );
            }
        }
        let start = js::min(along(lo), along(hi));
        let mut j = (start / 2.58).floor();
        while j * 2.58 <= start + hi - lo + 0.01 {
            'next: {
                let d = st.d + s * j * 2.58;
                if d < lo || d >= hi {
                    break 'next;
                }
                b.box_(Mat::STEEL, d, anchor(d), height / 2. - 0.2, 0.135, height - 0.28, 0.124, 0x7f9490);
                b.box_r(Mat::STEEL, d, anchor(d) + sign * 0.087, height - 0.2, 0.121, 0.464, 0.117, 0x7f9490, 0., 0., -sign * 0.4);
            }
            j += 1.;
        }
    } else if wall.is_some() {
        let stripe = wall == Some(Wall::Stripe);
        let blue = wall == Some(Wall::Blue);
        let height = if blue { 1.85 } else { if stripe { 2.92 } else { 2.51 } };
        let face = if blue { 0x4f7596 } else { if stripe { 0xb0a88b } else { 0xc2c5b6 } };
        b.sweep_with(
            Mat::CEMENT,
            lo,
            hi,
            &[P(-0.11, -3.41), P(-0.11, 0.19), P(0.11, 0.19), P(0.11, -3.41)],
            0x98958b,
            1.4,
            2.,
            Sweep { shift: Some(&anchor), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::BASE,
            lo,
            hi,
            &[P(-0.078, 0.15), P(-0.078, height), P(0.078, height), P(0.078, 0.15)],
            face,
            1.8,
            2.,
            Sweep { shift: Some(&anchor), ..Sweep::default() },
        );
        for j in js::range(0., 17.) {
            let y = 0.21 + (height - 0.24) * j / 17.;
            let bar = stripe && (j == 8. || j == 9. || j == 14.);
            b.sweep_with(
                Mat::BASE,
                lo,
                hi,
                &[P(-sign * 0.08, y), P(-sign * 0.114, y + 0.017), P(-sign * 0.099, y + (if bar { 0.151 } else { 0.032 }))],
                if bar { 0x609877 } else { if blue { 0x486281 } else { 0x857f70 } },
                1.1,
                2.,
                Sweep { shift: Some(&anchor), ..Sweep::default() },
            );
        }
        if !blue {
            let vine = creeper(b);
            let top = height - 0.22;
            let hang = |d: f64, _: f64, y: f64| if y < top - 0.1 { top + (y - top) * fall(along(d)) } else { y };
            b.sweep_with(
                vine,
                lo,
                hi,
                &[P(-sign * 0.15, height + 0.091), P(-sign * 0.25, height - 0.22), P(-sign * 0.27, height - 2.09)],
                0xffffff,
                5.,
                1.7,
                Sweep {
                    shift: Some(&anchor),
                    uv_origin: st.d,
                    back: b.back(),
                    height: if WEB_LOOK { None } else { Some(&hang) },
                    ..Sweep::default()
                },
            );
        }
        let start = js::min(along(lo), along(hi));
        let mut j = (start / 3.17).floor();
        while j * 3.17 <= start + hi - lo + 0.01 {
            'next: {
                let d = st.d + s * j * 3.17;
                if d < lo || d >= hi {
                    break 'next;
                }
                let x = anchor(d);
                b.box_(Mat::STEEL, d, x, height / 2., 0.243, height + 0.16, 0.113, 0x686f6b);
                if stripe && j % 17. == 0. {
                    let q = x - sign * 0.157;
                    b.box_(Mat::BASE, d, q, 1.77, 0.12, 0.94, 0.96, 0x75907a);
                    b.box_(Mat::PAINT, d, q - sign * 0.074, 1.77, 0.052, 0.79, 0.78, 0xd6d6c6);
                }
            }
            j += 1.;
        }
    }
    // Profiles run outwards on the right-hand side, the other way on the left.
    let profile = |points: &[[f64; 2]]| -> Vec<ProfilePoint> {
        let line = points.iter().map(|&[o, y]| P(sign * o, y));
        if sign > 0. { line.collect() } else { line.rev().collect() }
    };
    let ramp = |u: f64| js::min(1., js::max(0.05, js::min(u - strip.start, strip.end - u) / 25.));
    if strip.crest {
        let foot = |d: f64| outer(d) + sign * 2.7;
        let rise = |d: f64, _: f64, y: f64| if y <= -0.6 { y } else { -0.6 + (y + 0.6) * ramp(along(d)) };
        // Leaves cover all of the slope.
        leaves(b);
        let form = Sweep { shift: Some(&foot), uv_origin: st.d, back: b.back(), height: Some(&rise), ..Sweep::default() };
        b.sweep_with(CREEPER, lo, hi, &profile(&BANK), 0xb9c69a, 3., 4., form);
        let fence = |d: f64| outer(d) + sign * 9.2;
        let form = || Sweep { shift: Some(&fence), uv_origin: st.d, back: b.back(), height: Some(&rise), ..Sweep::default() };
        let name = "Gyeongwon crest";
        if !b.kit.has(mat(name)) {
            b.kit.set(
                name,
                Material {
                    color: color(0x5fa586),
                    roughness: 0.6,
                    transparent: true,
                    depth_write: false,
                    opacity: 0.5,
                    side: Side::Double,
                    ..Material::standard()
                },
            );
        }
        b.sweep_with(mat(name), lo, hi, &[P(0., 1.6), P(0., 3.2)], 0xffffff, 2., 6., form());
        for y in [1.75, 2.45, 3.17] {
            for [p, q] in [[y, y + 0.045], [y + 0.045, y]] {
                b.sweep_with(Mat::STEEL, lo, hi, &[P(0., p), P(0., q)], 0x4fa07c, 2., 6., form());
            }
        }
        let start = js::min(along(lo), along(hi));
        for j in js::range(js::ceil(start / 2.5), f64::INFINITY).take_while(|j| j * 2.5 <= start + hi - lo) {
            let d = st.d + s * j * 2.5;
            let y = rise(d, 0., 2.4);
            if d >= lo && d < hi {
                b.box_(Mat::STEEL, d, fence(d), y, 0.07, 1.6, 0.07, 0x3f8f6c);
            }
        }
    }
    if strip.stones {
        // Ten courses, each set back a little. Loose blocks stand proud of a dark core.
        const COURSES: usize = 10;
        const COURSE: f64 = 0.231;
        let top = |d: f64| stone_heaps(along(d) - strip.start);
        let slump = |d: f64, _: f64, h: f64| -0.75 + (h + 0.75) * js::max(0.03, top(d));
        let form = || Sweep { shift: Some(&anchor), uv_origin: st.d, back: b.back(), height: Some(&slump), ..Sweep::default() };
        for i in 0..COURSES {
            let k = i as f64;
            let (o, y) = (sign * k * 0.077, -0.75 + k * COURSE);
            let mut course = [P(o, y), P(o, y + COURSE - 0.02), P(o + sign * 0.1, y + COURSE)];
            if sign <= 0. {
                course.reverse();
            }
            b.sweep_with(cement(b), lo, hi, &course, 0x868880, 1.1, 3., form());
        }
        let last = js::max(along(lo), along(hi));
        let blocks = js::range(js::floor(js::min(along(lo), along(hi)) / 0.86), f64::INFINITY).take_while(|n| n * 0.86 < last);
        for (n, i) in blocks.flat_map(|n| (0..COURSES).map(move |i| (n, i as f64))) {
            let rng = random(js::imul((n * COURSES as f64 + i) as i32, js::to_int32(2654435761.)) as f64);
            let d = st.d + s * (n + i % 2. * 0.5) * 0.86;
            let k = js::max(0.03, top(d));
            if d < lo || d >= hi || k < 0.12 || rng.next() < 0.05 {
                continue;
            }
            let grey = 0xa4 + js::floor(rng.next() * 52.) as u32;
            let x = anchor(d) + sign * (i * 0.077 + 0.06 - rng.next() * if k < 0.9 { 0.2 } else { 0.07 });
            let (y, long) = (-0.75 + (i + 0.5) * COURSE * k, 0.62 + rng.next() * 0.2);
            b.box_(cement(b), d, x, y, 0.26, (COURSE - 0.045) * k, long, grey << 16 | (grey + 1) << 8 | (grey - 5));
        }
        leaves(b);
        b.sweep_with(CREEPER, lo, hi, &profile(&[[0.72, 1.52], [3.6, 1.7], [4.4, -1.2]]), 0xb9c69a, 3., 4., form());
    }
    if strip.turf || strip.hedge {
        // Low grass and weeds from the ballast to the foot of the viaduct.
        leaves(b);
        let (far, edge) = if strip.hedge { (7.3, 7.6) } else { (8.4, 8.8) };
        let form = Sweep { shift: Some(&outer), uv_origin: st.d, back: b.back(), ..Sweep::default() };
        b.sweep_with(CREEPER, lo, hi, &profile(&[[2.5, -0.62], [3.2, -0.56], [far, -0.56], [edge, -1.4]]), 0xc4d08e, 1.3, 4., form);
    }
    let low = js::min(along(lo), along(hi));
    let high = js::max(along(lo), along(hi));
    let thick = strip.dense;
    for n in js::range_to(low.floor(), high) {
        let rng = random(js::imul(n as i32, 1337231) as f64 + strip.side * 51257. + st.stop.code.as_bytes()[3] as f64 * 23759.);
        let d = st.d + s * (n + rng.next());
        if d < lo || d >= hi {
            continue;
        }
        let patch = 0.47 + 0.27 * js::sin(n * 0.157) + 0.24 * js::sin(n * 0.43) + 0.11 * js::cos(n * 0.84);
        // The roads of the yards cross these strips. Nothing grows between their rails.
        let free = |at: f64, x: f64| gyeongwon_extra(c, at).iter().all(|q| js::abs(x - q) > 2.);
        // No twig of a bush reaches a train on the mains or on these roads.
        let bush = |at: f64, x: f64, y: f64, height: f64, width: f64| {
            let near = gyeongwon_extra(c, at).iter().fold(f64::INFINITY, |near, q| js::min(near, js::abs(x - q)));
            let fit = bush_beside(c, at, x, js::min(width, (near - 1.65) / 0.95)).filter(|w| *w > 0.6);
            if let Some(width) = fit {
                let p = b.coord(at, x, y);
                tree(b, p.x, p.y, p.z, height, &rng, width, true);
            }
        };
        let tuft = |step: f64, k: f64, x: f64, y: f64, height: f64| {
            if free(d + step * k, x) {
                grass_clump(b, d + step * k, x, y, height, &rng);
            }
        };
        if strip.crest {
            let k = ramp(along(d));
            for o in [0.5, 1.7, 3., 4.4, 5.9] {
                if rng.next() < 0.12 {
                    continue;
                }
                // Crowns stand on the slope itself, `tree` sinks low thickets.
                let q = o + rng.next() * 0.9;
                let h = 0.9 + js::pow(rng.next(), 2.) * 1.2;
                bush(d + rng.next(), outer(d) + sign * (2.7 + q), -0.6 + (bank_top(q) + 0.6) * k + h * 0.14, h, 1.9 + rng.next() * 1.3);
            }
            if n % 7. == 0. {
                // Round street trees and pines behind the fence.
                let h = 5. + rng.next() * 3.;
                let p = b.coord(d, outer(d) + sign * (11.4 + rng.next() * 2.6), 0.);
                if land.clear(p.x, p.z, 3.) {
                    tree(b, p.x, land.ground(p.x, p.z).unwrap_or(p.y), p.z, h, &rng, h * 0.62, false);
                }
            }
            for k in [0., 1., 2.] {
                tuft(0.3, k, outer(d) + sign * (2.45 + rng.next() * 0.6), -0.6, 0.25 + rng.next() * 0.4);
            }
            continue;
        }
        if strip.stones {
            for k in js::range(0., 4.) {
                tuft(0.25, k, anchor(d) - sign * (0.3 + rng.next() * 3.2), -0.66, 0.25 + js::pow(rng.next(), 2.) * 0.6);
            }
            if rng.next() < 0.3 {
                let out = if rng.next() < 0.6 { 1.6 + rng.next() * 1.6 } else { -0.5 };
                let y = if rng.next() < 0.6 { -0.6 + 2. * stone_heaps(along(d) - strip.start) } else { -0.6 };
                bush(d, anchor(d) + sign * out, y, 0.9 + rng.next() * 1.1, 1.7 + rng.next() * 1.3);
            }
            // Broad crowns over the wall, in front of the flats.
            if n % 6. == 0. {
                let p = b.coord(d, anchor(d) + sign * (5.5 + rng.next() * 4.), 1.);
                let h = 9.5 + rng.next() * 4.;
                if land.clear(p.x, p.z, 3.) {
                    tree(b, p.x, land.ground(p.x, p.z).unwrap_or(p.y), p.z, h, &rng, h * 0.66, false);
                }
            }
            continue;
        }
        if strip.hedge {
            // Taller towards the far end, where the shoots of the wall meet them.
            let grown = js::min(1., (along(d) - strip.start) / 90.);
            for k in [0., 0.5] {
                if rng.next() < 0.62 + 0.3 * grown {
                    let x = outer(d) + sign * (4.6 + rng.next() * 1.5);
                    let h = 1.2 + grown * 0.7 + js::pow(rng.next(), 2.) * 1.7;
                    bush(d + k, x, -0.64, h, 1.8 + rng.next() * 1.1);
                }
            }
            for k in js::range(0., 4.) {
                tuft(0.25, k, outer(d) + sign * (2.5 + rng.next() * 1.9), -0.6, 0.2 + js::pow(rng.next(), 2.) * 0.55);
            }
            continue;
        }
        if strip.belt {
            for (i, o) in [4.7, 6.3, 7.9, 9.5, 11.1].into_iter().enumerate() {
                let (at, x) = (d + i as f64 * 0.2, outer(d) + sign * (o + rng.next() * 0.9));
                let p = b.coord(at, x, -0.78);
                if land.clear(p.x, p.z, 1.2) {
                    let h = 2.1 + js::pow(rng.next(), 2.) * 1.9;
                    let Some(width) = bush_beside(c, at, x, 2. + rng.next() * 1.3) else { continue };
                    tree(b, p.x, land.ground(p.x, p.z).unwrap_or(p.y), p.z, h, &rng, width, true);
                }
            }
            for k in js::range(0., 3.) {
                tuft(0.3, k, outer(d) + sign * (2.96 + rng.next() * 1.1), -0.61, 0.2 + rng.next() * 0.5);
            }
            continue;
        }
        if strip.turf {
            for k in js::range(0., 4.) {
                tuft(0.25, k, outer(d) + sign * (2.7 + rng.next() * 4.5), -0.58, 0.12 + js::pow(rng.next(), 3.) * 0.6);
            }
            // Shrubs close the far edge of the grass, as high as a person (59678).
            if rng.next() < 0.62 {
                let x = outer(d) + sign * (7. + rng.next() * 1.5);
                bush(d, x, -0.6, 1.7 + js::pow(rng.next(), 2.) * 2.2, 2. + rng.next() * 1.6);
            }
            continue;
        }
        if let Some(climb) = strip.climb {
            if n % 3. == 2. {
                continue;
            }
            let x = outer(d) + sign * (3.2 + rng.next() * 0.25);
            bush(d, x, climb, 1.35 + js::pow(rng.next(), 2.) * 1.1, 1.9 + rng.next() * 0.9);
            for k in [0., 1.] {
                tuft(0.4, k, outer(d) + sign * (2.5 + rng.next() * 0.35), -0.5, 0.3 + rng.next() * 0.4);
            }
            continue;
        }
        if strip.brush {
            for k in [0., 0.5] {
                let x = outer(d) + sign * (2.72 + rng.next() * 0.2);
                bush(d + k, x, -0.62, 1.3 + js::pow(rng.next(), 2.) * 2.2, 1.3 + rng.next() * 0.5);
            }
            for k in js::range(0., 4.) {
                grass_clump(b, d + 0.3 * k, outer(d) + sign * (2.42 + rng.next() * 0.3), -0.6, 0.3 + rng.next() * 0.5, &rng);
            }
            continue;
        }
        if strip.offset == Some(WORK_FENCE) {
            // Close to the 405493977 buffer stop, low scrub covers the ground
            // on both sides. Keep it below rail height near the wheels.
            let q = anchor(d) - sign * (0.74 + rng.next() * 0.64);
            if rng.next() < patch + 0.4 {
                bush(d, q, -0.84, 0.87 + rng.next() * 1.07, 1.73 + rng.next() * 1.16);
            }
            for k in js::range(0., 4.) {
                grass_clump(b, d + 0.23 * k, q - sign * rng.next() * 1.01, -0.68, 0.48 + rng.next() * 0.65, &rng);
            }
        } else if strip.offset.is_none() && rng.next() < patch + 0.12 {
            let q = outer(d) + sign * (2.96 + rng.next() * 0.43);
            for k in js::range(0., 3.) {
                grass_clump(b, d + 0.29 * k, q, -0.61, 0.15 + rng.next() * 0.49, &rng);
            }
        }
        let h = 1.36 + js::pow(rng.next(), 2.) * (if thick { 2.69 } else { 1.26 });
        let plant = |offset: f64, height: f64, width: f64, tall: bool| {
            let pt = b.coord(d, outer(d) + sign * offset, -0.78);
            if !land.clear(pt.x, pt.z, width) {
                return;
            }
            let y = land.ground(pt.x, pt.z).unwrap_or(pt.y);
            let x = outer(d) + sign * offset;
            let Some(width) = (if tall { Some(width) } else { bush_beside(c, d, x, width) }) else { return };
            tree(b, pt.x, y, pt.z, height, &rng, width, !tall);
        };
        if strip.willows {
            if n % 2. == 0. {
                plant(10.5 + rng.next() * 8., 7. + js::pow(rng.next(), 2.) * 4.5, 5.4 + rng.next() * 2.8, true);
            } else {
                // A second row nearer the river closes the gaps between the crowns.
                plant(20. + rng.next() * 7., 8. + rng.next() * 4., 6. + rng.next() * 2.6, true);
            }
            continue;
        }
        if rng.next() < patch + (if thick { 0.36 } else { -0.11 }) {
            plant(5.63 + rng.next() * 1.6, h, 1.41 + rng.next() * 2.54, false);
        }
        if thick && rng.next() < 0.48 {
            plant(8.08 + rng.next() * 2.55, 2.77 + rng.next() * 3.63, 3.23 + rng.next() * 3.43, false);
        }
        // Window view of the stretch past Ichon: the crowns close up and hide
        // the buildings behind.
        if strip.wood {
            if n % 3. == 0. {
                plant(8.6 + rng.next() * 2., 6.4 + rng.next() * 3., 5.2 + rng.next() * 2.4, true);
            }
            if n % 4. == 0. {
                plant(12. + rng.next() * 3., 9. + rng.next() * 4., 6.4 + rng.next() * 2.6, true);
            }
        }
        if strip.planes && n % 4. == 0. {
            plant(9.4 + rng.next() * 2.4, 10.5 + rng.next() * 3.4, 6.8 + rng.next() * 2.2, true);
        }
        // Tall grass with white umbels between Oksu and Eungbong.
        if strip.meadow {
            for k in [0., 1., 2.] {
                let o = 3.4 + rng.next() * 4.4;
                grass_clump(b, d + 0.3 * k, outer(d) + sign * o, -0.7, 0.75 + rng.next() * 0.7, &rng);
            }
        }
        if thick && n % 6. == 0. {
            plant(12.44 + rng.next() * 3.16, 6.72 + rng.next() * 4.33, 4.78 + rng.next() * 3.16, true);
        }
    }
}

static INSCRIPTION: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(PlaneGeometry(&[]).bound()));

fn draw_church_name(g: &Pen, w: f64, h: f64) {
    let spacing = w / 5.;
    g.set_text_align(Align::Center);
    g.set_text_baseline(Baseline::Middle);
    g.set_font(Font::new(SANS, 700, 83.));
    for (i, ch) in ["한", "강", "교", "회"].into_iter().enumerate() {
        let i = i as f64;
        g.set_fill_style(css("#352e2b"));
        g.fill_text(ch, (i + 1.5) * spacing + 4., h * 0.55, None);
        g.set_fill_style(css("#f1ebdc"));
        g.fill_text(ch, (i + 1.5) * spacing, h * 0.52, None);
    }
    g.set_fill_style(css("#3068a9"));
    g.fill_rect(spacing * 0.5 - 8., 9., 16., 103.);
    g.set_fill_style(css("#ad584d"));
    g.fill_rect(spacing * 0.5 - 37., 31., 74., 15.);
}

fn hangang_church(b: &Batch) {
    // OSM 412420710. Retain the actual skew to the rails, with the name
    // spanning five relief panels on the brick side (window view at 40 s).
    let yaw = 0.445;
    let co = js::cos(yaw);
    let si = js::sin(yaw);
    let point = |u: f64, h: f64, v: f64| Vector3::new(287. + co * u + si * v, 19.09 + h, 5157. - si * u + co * v);
    let box_ = |key: Mat, u: f64, h: f64, v: f64, w: f64, l: f64, d: f64, color: u32| {
        let p = point(u, h, v);
        b.block(key, p.x, p.y, p.z, w, l, d, color, yaw);
    };
    let brick = 0x836359;
    let cream = 0xc8c5bd;
    box_(Mat::BASE, 0., 6.21, 0., 50.8, 16.41, 33., brick);
    box_(Mat::CEMENT, 0., 14.69, 0., 51.36, 0.57, 33.47, cream);
    box_(Mat::BASE, 3., 16.22, 4., 31., 2.54, 16.51, 0xafb0a5);
    for i in js::range_to(-2., 2.) {
        box_(Mat::BASE, i * 7.55, 8.64, -16.85, 7.06, 11.33, 0.81, if i % 2. != 0. { 0x84655a } else { brick });
    }
    for s in [-1., 1.] {
        box_(Mat::BASE, s * 22.2, 7.81, 0., 6.79, 15.74, 34.72, cream);
        box_(Mat::BASE, s * 22.27, 8.43, -17.52, 4.67, 13.62, 0.11, 0x475e6a);
        for k in js::range_to(-1., 1.) {
            box_(Mat::STEEL, s * 22.27 + k * 1.31, 8.41, -17.65, 0.112, 13.56, 0.18, 0xb7bab0);
        }
        for i in js::range(0., 4.) {
            box_(Mat::STEEL, s * 22.27, 3.1 + i * 3.31, -17.62, 4.8, 0.21, 0.14, 0xb9b9b6);
            box_(Mat::BASE, s * 25.64, 2.44 + i * 3.31, 0., 0.18, 1.81, 30.5, 0x405561);
            for j in js::range_to(-6., 6.) {
                box_(Mat::STEEL, s * 25.74, 2.44 + i * 3.31, j * 2.23, 0.16, 1.86, 0.14, 0xc1c3be);
            }
        }
    }
    {
        const CHURCH: Mat = mat("Gyeongwon Hangang Church");
        let key = CHURCH;
        if !b.kit.has(key) {
            let map = canvas_map(1536., 128., draw_church_name);
            b.kit.set(
                "Gyeongwon Hangang Church",
                Material { map: Some(Arc::new(map)), alpha_test: 0.41, roughness: 0.72, ..Material::standard() },
            );
        }
        b.own_sign(key);
        let p = point(0., 12.16, -17.31);
        let m = *Matrix4::new().make_rotation_y(PI + yaw).scale(v3(37.75, 3.15, 1.)).set_position(p.x, p.y, p.z);
        b.add(&INSCRIPTION, key, &m, 0xffffff);
    }
}

fn ichon_works(b: &Batch) {
    // The dated aerial still shows works in OSM 412420707. The July
    // train window instead shows finished glazing, red scaffolding at the
    // end bays and a blue sheet around the stair core. Heights estimated.
    let rng = random(412420707.);
    let ivory = 0xc6c8c5;
    let tower = |x: f64, z: f64, levels: f64| {
        let height = levels * 2.84;
        let top = 19.26 + height;
        b.block(Mat::BASE, x, 18.2 + height * 0.5, z, 16.62, height + 2.12, 30.51, ivory, 0.);
        b.block(Mat::BASE, x, top + 0.85, z + 6.5, 7.63, 2.15, 8.76, 0x848d92, 0.);
        b.block(Mat::CEMENT, x, top, z, 16.97, 0.45, 30.88, 0xb4bab7, 0.);
        for s in [-1., 1.] {
            let v = z + s * 15.34;
            let u = x + s * 8.42;
            b.block(Mat::BASE, x, top - height * 0.5, v, 16.55, height, 0.16, 0x667887, 0.);
            b.block(Mat::BASE, u, top - height * 0.5, z, 0.19, height, 29.95, 0x536878, 0.);
            for j in js::range_to(-2., 2.) {
                b.block(Mat::CEMENT, x + j * 3.82, top - height * 0.5, v + s * 0.23, 0.54, height, 0.56, ivory, 0.);
            }
            for j in js::range_to(-4., 4.) {
                b.block(Mat::CEMENT, u + s * 0.16, top - height * 0.5, z + j * 3.58, 0.55, height, 0.49, ivory, 0.);
            }
            for i in js::range(0., levels) {
                let h = 19.67 + i * 2.84;
                b.block(Mat::BASE, x, h, v + s * 0.11, 16.65, 1.12, 0.23, 0xa7acae, 0.);
                b.block(Mat::BASE, u + s * 0.09, h, z, 0.22, 1.09, 30.32, 0xa6aeb2, 0.);
                if rng.next() < 0.45 {
                    b.block(
                        Mat::BASE,
                        x + (if rng.next() < 0.5 { 5.76 } else { -5.76 }),
                        h + 1.42,
                        v + s * 0.1,
                        3.18,
                        1.69,
                        0.042,
                        0xa8b6b9,
                        0.,
                    );
                }
            }
        }
        for u in [x - 7.93, x + 7.97] {
            b.block(Mat::BASE, u, top - height * 0.5, z - 15.91, 2.76, height, 0.28, 0xa9534e, 0.);
            for i in js::range(0., levels) {
                b.block(Mat::STEEL, u, 19.57 + i * 2.84, z - 16.08, 2.86, 0.087, 0.12, 0x864740, 0.);
            }
        }
        b.block(Mat::BASE, x - 8.93, top - height * 0.5, z - 9.62, 0.15, height, 8.16, 0x46618b, 0.);
    };
    tower(373., 5185., 19.);
    tower(373., 5217., 19.);
}

// The long shed beside Dongjak Bridge has a low grey pitched roof and
// shallow loading apron. Its doors face the road behind the storage tracks.
fn seobinggo_store(b: &Batch, st: &Platform) {
    let c = &b.course;
    let dir = c.dir;
    let at = |u: f64| st.d + dir * u;
    let x = |q: f64| if dir == 1. { q } else { gap_at(c, at(-320.)) - q };
    let centre = at(-321.);
    b.box_(Mat::CEMENT, centre, x(21.92), -0.85, 13.87, 1.08, 134., 0x91877b);
    b.box_(Mat::BASE, centre, x(21.92), 1.92, 11.63, 4.5, 130.62, 0xa6aaa0);
    for sign in [-1., 1.] {
        b.box_r(Mat::STEEL, centre, x(21.92 + sign * 3.16), 4.76, 6.58, 0.21, 132.64, 0x919892, 0., 0., -sign * dir * 0.186);
        b.box_(Mat::STEEL, centre, x(21.92 + sign * 6.39), 4.13, 0.15, 0.24, 132.85, 0x6b756e);
        let d = at(-321. + sign * 65.42);
        for i in js::range(0., 8.) {
            b.box_(Mat::BASE, d, x(21.92), 4.16 + i * 0.148, 11.69 - i * 1.48, 0.17, 0.23, 0xa1a79e);
        }
    }
    for i in js::range(0., 39.) {
        let d = at(-385. + i * 3.35);
        b.box_(Mat::STEEL, d, x(16.08), 1.94, 0.12, 4.48, 0.083, 0x65716f);
        if i % 3. == 0. {
            b.box_(Mat::STEEL, d, x(16.03), 1.72, 0.104, 4.2, 0.122, 0x777b74);
        }
        // Pairs of high windows between the ribs, inside the eave overhang.
        if i < 38. && i % 3. != 2. {
            let bay = at(-385. + (i + 0.5) * 3.35);
            b.box_(Mat::BASE, bay, x(16.08), 3.23, 0.09, 0.88, 2.85, if i % 3. != 0. { 0x536671 } else { 0x60737a });
            b.box_(Mat::STEEL, bay, x(16.02), 3.23, 0.06, 0.92, 0.085, 0xb4bbb5);
            b.box_(Mat::STEEL, bay, x(16.03), 2.76, 0.15, 0.09, 3.01, 0x747e79);
        }
        if i % 4. == 0. {
            b.box_(Mat::BASE, d, x(27.79), 1.17, 0.14, 3.13, 3.12, 0x5c645b);
        }
    }
    b.box_(Mat::BASE, at(-364.), x(32.24), -0.85, 8.5, 0.47, 56.3, 0x7d7b6f);
    for n in js::range(0., 9.) {
        let d = at(-376. + n * 5.22);
        gwe_parked(
            b,
            d,
            x(31.82),
            -0.61,
            dir * HALF,
            if n % 4. != 0. { RoadVehicle::Sedan } else { RoadVehicle::Van },
            if n % 2. != 0. { 0xc6cac4 } else { 0x454b4f },
        );
    }
    let rng = random(16389.);
    b.box_(Mat::BASE, at(-197.), x(44.), -0.92, 14., 0.42, 86., 0x858375);
    for n in js::range(0., 11.) {
        let d = at(-235. + n * 7.58);
        gwe_parked(
            b,
            d,
            x(43.19 + rng.next()),
            -0.64,
            dir * (HALF + rng.next() * 0.12),
            if n % 3. == 0. { RoadVehicle::Van } else { RoadVehicle::Truck },
            if n % 3. == 2. { 0x2367a0 } else { 0xdadcd6 },
        );
    }
    let rng2 = random(475311.);
    for i in js::range(0., 44.) {
        let d = at(-393. + i * 3.24);
        let height = 19.85 + (b.coord(d, x(51.), 0.).x - 575.) * 0.00191 - b.frame(d).y;
        b.box_(Mat::BASE, d, x(51.), height - 0.57, 17., 1.08, 3.28, 0x61615d);
        if i >= 17. && i <= 21. {
            continue;
        }
        for u in [45.51, 56.41] {
            let q = x(u);
            let pt = b.coord(d, q, 0.);
            let road = 19.85 + (pt.x - 575.) * 0.00191;
            b.box_(Mat::BASE, d, q, road - pt.y - 0.56, 5.89, 1.08, 3.28, 0x64645d);
            b.box_(Mat::PAINT, d + 0.03, q, road - pt.y - 0.011, 5.22, 0.023, 0.079, PALE);
            if rng2.next() < 0.21 {
                continue;
            }
            let paint = ([0xdcdcd9, 0xbcb5b0, 0x34373c, 0x464e60, 0xb6bbbe])[(rng2.next() * 5.).floor() as usize];
            gwe_parked(
                b,
                d + 1.45,
                q,
                road - pt.y - 0.018,
                if u == 45.51 { HALF } else { -HALF },
                if rng2.next() < 0.34 { RoadVehicle::Suv } else { RoadVehicle::Sedan },
                paint,
            );
        }
    }
    dongbinggo(b);
}

const PALE: u32 = 0xe2e1db;

fn dongbinggo(b: &Batch) {
    // OSM 1571979552 is the grounds (building=no), not a 177 by 128 m
    // office block. Restore the adjoining parking, football pitch 364000410
    // and the patch of bare earth on the west side of Dongbinggo park.
    let rng = random(1571979539.);
    let land = Land::of(&b.course);
    let level = |x: f64, z: f64| land.ground(x, z).unwrap_or(19.75);
    let x = 552.64;
    let z = 5239.1;
    let y = 20.04;
    b.block(Mat::BASE, x, y - 0.75, z, 36.17, 1.5, 20.91, 0x50754b, 0.);
    for i in js::range_to(-8., 8.) {
        b.block(Mat::BASE, x + i * 2., y + 0.012, z, 2., 0.021, 19., if i % 2. != 0. { 0x4b7847 } else { 0x4e7b4c }, 0.);
    }
    for side in [-1., 1.] {
        b.block(Mat::PAINT, x + side * 16.8, y + 0.034, z, 0.13, 0.02, 18.67, PALE, 0.);
        b.block(Mat::PAINT, x, y + 0.034, z + side * 9.33, 33.6, 0.02, 0.13, PALE, 0.);
        b.block(Mat::PAINT, x + side * 13.2, y + 0.034, z, 0.126, 0.02, 9.19, PALE, 0.);
        b.block(Mat::PAINT, x + side * 16.8, y + 2.11, z, 0.102, 0.127, 4.27, PALE, 0.);
        for sign in [-1., 1.] {
            b.block(Mat::PAINT, x + side * 16.8, y + 1.08, z + sign * 2.08, 0.122, 2.12, 0.122, PALE, 0.);
            b.block(Mat::PAINT, x + side * 15., y + 0.035, z + sign * 4.59, 3.73, 0.021, 0.12, PALE, 0.);
        }
        for k in js::through(-18., 18., 4.) {
            b.block(Mat::STEEL, x + k, y + 1.49, z + side * 10.37, 0.078, 3.07, 0.078, 0x265842, 0.);
        }
        for k in js::through(-7.8, 7.8, 2.6) {
            b.block(Mat::STEEL, x + side * 18., y + 1.51, z + k, 0.078, 3.09, 0.078, 0x265842, 0.);
        }
        b.block(Mat::STEEL, x, y + 3., z + side * 10.37, 36., 0.083, 0.084, 0x265842, 0.);
        b.block(Mat::STEEL, x + side * 18., y + 3., z, 0.084, 0.083, 20.74, 0x265842, 0.);
    }
    b.block(Mat::PAINT, x, y + 0.035, z, 0.129, 0.023, 18.67, PALE, 0.);
    for n in js::range(0., 32.) {
        let angle = 2. * PI * n / 32.;
        b.block(Mat::PAINT, x + js::sin(angle) * 3.5, y + 0.034, z + js::cos(angle) * 3.5, 0.72, 0.023, 0.133, PALE, angle);
    }
    let p = |u: f64, v: f64| Vector3::new(u, level(u, v) + 0.16, v);
    for u in js::upto(507., 568., 5.) {
        for v in js::upto(5257., 5319., 5.) {
            if js::hypot(&[u - 536., v - 5286.]) > 31. {
                continue;
            }
            b.quad(Mat::STONE, p(u, v), p(u, v + 5.), p(u + 5., v + 5.), p(u + 5., v), 0xbc9e79, 3.4);
        }
    }
    for n in js::range(0., 135.) {
        let angle = (n + rng.next()) / 135. * PI * 2.;
        let r = 34. + rng.next() * 8.;
        let u = 535. + r * js::sin(angle);
        let v = 5286. + r * js::cos(angle);
        if v < 5256. || u < 499. {
            continue;
        }
        if !land.clear(u, v, 3.84) {
            continue;
        }
        tree(b, u, level(u, v), v, 4.59 + rng.next() * 5.88, &rng, 3.18 + rng.next() * 4.62, false);
    }
}

// The east end of the yard is framed by a service lane (913603061)
// and small metal-roofed sheds. The parking, roof outlines and shrubs
// are estimated from the orthophoto, not the rectangular infill layer.
fn seobinggo_lane(b: &Batch) {
    let land = Land::of(&b.course);
    let rng = random(913603061.);
    let ground = |x: f64, z: f64| land.ground(x, z).unwrap_or(19.44);
    let route: [[f64; 2]; 8] = [
        [1384.36, 5146.15],
        [1351.12, 5149.5],
        [1332.39, 5152.1],
        [1281.18, 5155.16],
        [1254.39, 5158.],
        [1224.04, 5162.01],
        [1191.31, 5170.05],
        [1174.48, 5170.05],
    ];
    for (i, pair) in route.windows(2).enumerate() {
        let i = i as f64 + 1.;
        let ([x, z], [u, v]) = (pair[0], pair[1]);
        let pieces = ((x - u) / 6.).ceil();
        let p = |j: f64, q: f64, h: f64| {
            let a = x + (u - x) * j / pieces;
            let t = z + (v - z) * j / pieces + q;
            Vector3::new(a, js::max(19.47, ground(a, t) + 0.15) + h, t)
        };
        for j in js::range(0., pieces) {
            b.quad(Mat::BASE, p(j, -2.27, 0.), p(j + 1., -2.27, 0.), p(j + 1., 2.27, 0.), p(j, 2.27, 0.), 0x716e67, 3.);
            for q in [-2.27, 2.27] {
                b.quad(Mat::STONE, p(j, q, 0.), p(j + 1., q, 0.), p(j + 1., q * 1.34, -1.45), p(j, q * 1.34, -1.45), 0x958674, 1.52);
            }
            if i < 2. && j == 0. {
                continue;
            }
            let a = p(j, -2.52, 0.);
            let z = p(j + 1., -2.52, 0.);
            b.rod(Mat::STEEL, a, *a.clone().set_y(a.y + 1.09), 0.046, 0x535953, 0.);
            for h in [0.41, 0.96] {
                b.rod(Mat::STEEL, p(j, -2.52, h), p(j + 1., -2.52, h), 0.027, 0x7b8079, 0.);
            }
            if i < 6. && rng.next() < 0.81 {
                tree(b, z.x, z.y - 0.36, z.z - 1.41, 0.9 + rng.next() * 1.28, &rng, 2.16 + rng.next() * 1.84, true);
            }
        }
    }
    let roofs = [0x738796, 0xb9beb8, 0xa5a396, 0x939e9d, 0x526981, 0x878176];
    let shed = |x: f64, z: f64, w: f64, l: f64, h: f64, index: usize| {
        let y = ground(x, z);
        b.block(Mat::CEMENT, x, y - 0.72, z, w + 0.65, 1.81, l + 0.67, 0xa49d8b, 0.);
        b.block(Mat::BASE, x, y + h / 2., z, w, h, l, if index % 3 == 1 { 0x8f6a52 } else { 0xbab9ae }, 0.);
        b.block(Mat::STEEL, x, y + h + 0.18, z, w + 0.38, 0.36, l + 0.44, roofs[index % roofs.len()], 0.);
        let sign = if z < 5140. { 1. } else { -1. };
        let q = z + sign * (l / 2. + 0.084);
        for j in js::upto(1., w - 1., 2.83) {
            let u = x - w / 2. + j + 0.5;
            if j < 3.5 {
                b.block(Mat::BASE, u, y + 1.36, q, 1.52, 2.27, 0.18, 0x5b605b, 0.);
            } else {
                b.block(Mat::BASE, u, y + 1.84, q, 1.64, 0.85, 0.17, 0x465455, 0.);
                b.block(Mat::STEEL, u, y + 1.84, q + 0.11 * sign, 0.058, 0.91, 0.08, 0x909795, 0.);
            }
        }
    };
    let lots = [
        [1063., 5118., 35., 9., 4.36],
        [1113., 5118., 16., 8.5, 3.86],
        [1130., 5119., 16., 7.7, 3.76],
        [1146., 5121., 14., 7.2, 3.05],
        [1197., 5122., 9., 7.6, 3.44],
        [1210., 5122., 12., 6.14, 3.02],
        [1162., 5182., 16., 8., 3.55],
        [1182., 5180., 17., 9., 4.6],
        [1202., 5177., 18., 9., 3.54],
        [1227., 5172., 17., 8., 4.08],
        [1247., 5169., 17., 7., 3.7],
        [1259., 5166., 6., 7., 3.21],
        [1184., 5193., 20., 13., 3.51],
        [1204., 5192., 14., 14., 3.2],
        [1226., 5187., 22., 12., 3.1],
        [1248., 5182., 21., 13., 3.23],
        [1267., 5177., 13., 12., 3.61],
        [1287., 5167., 14., 12., 6.77],
    ];
    for (i, [x, z, w, l, h]) in lots.into_iter().enumerate() {
        shed(x, z, w, l, h, i);
    }
    // Keep the portal itself and the open forecourt of the crossing clear.
    for _ in js::range(0., 188.) {
        let x = 1156. + rng.next() * 217.;
        let z = 5161. + rng.next() * 69.;
        if x + z > 6528. && x < 1304. || x + z > 6560. || x >= 1296. && x + z < 6502. {
            continue;
        }
        if z < 5173. && x < 1301. || lots.iter().any(|&[a, v, w, l, _]| (x - a).abs() < w / 2. + 2. && (z - v).abs() < l / 2. + 2.) {
            continue;
        }
        if !land.clear(x, z, 4.) {
            continue;
        }
        tree(b, x, ground(x, z), z, 2.91 + rng.next() * 4.8, &rng, 3.74 + rng.next() * 3.88, true);
    }
}

// OSM 471832319 and Seoul Institute aerial 06P02201Dc32000. The
// tree-lined square is split by the two one-way legs of Wangsimni Plaza
// Road. Use small patches to keep paving flush with the sloping terrain.
fn wangsimni_plaza(b: &Batch) {
    let land = Land::of(&b.course);
    let rng = random(471832319.);
    let pos = |t: f64, q: f64, h: f64| {
        let x = 5342. + 0.987 * q - 0.16 * t;
        let z = 518. - 0.16 * q - 0.987 * t;
        Vector3::new(x, (land.ground(x, z).unwrap_or(21.12)) + h, z)
    };
    for j in js::range(-13., 24.) {
        let t = j * 3.35;
        if t >= -3.36 && t < 23.4 {
            continue;
        }
        let p = |a: f64, k: f64| {
            let lo = if t < 0. { -131. - a * 0.28 } else { -131. };
            let hi = if t < 0. { -75. + a * 0.91 } else { -67. };
            pos(a, lo + (hi - lo) * k / 12., 0.18)
        };
        for i in js::range(0., 12.) {
            b.quad(
                Mat::BASE,
                p(t, i),
                p(t, i + 1.),
                p(t + 3.35, i + 1.),
                p(t + 3.35, i),
                if j % 2. != 0. { 0xc1beb3 } else { 0x949694 },
                2.2,
            );
        }
    }
    // Diagonal walk at the entrance, inside the existing stop lines.
    b.block(Mat::PAINT, 5291.74, 21.83, 526.48, 14.94, 0.03, 12.17, 0x9a3d32, -0.023);
    for side in [-1., 1.] {
        for j in js::range_to(-7., 7.) {
            if j == 0. && side < 0. {
                continue;
            }
            b.block(Mat::PAINT, 5291.74 + j * 0.85, 21.856, 526.48 + side * j * 0.67, 2.63, 0.022, 0.48, 0xe6e0d4, side * 0.903);
        }
    }
    // Stepped circular outdoor stage and adjoining rows of plane trees.
    let stage = pos(58., -81., 0.);
    for i in js::range(0., 4.) {
        let r = 10.1 - i * 0.91;
        for k in js::range(0., 28.) {
            let a = k * PI / 14.;
            b.block(
                Mat::GRANITE,
                stage.x + r * js::sin(a),
                stage.y + 0.07 + i * 0.19,
                stage.z + r * js::cos(a),
                2.35,
                0.36,
                1.04,
                if i % 2. != 0. { 0x918679 } else { 0xb8a798 },
                a,
            );
        }
    }
    b.block(Mat::BASE, stage.x, stage.y + 0.24, stage.z, 11.82, 0.78, 11.82, 0x875a43, 0.);
    for q in [-128., -124., -71.] {
        for t in js::upto(-57., 84., 4.87) {
            if t > -16. && t < 27. || q == -71. && t < 73. || t < -31. && q == -128. {
                continue;
            }
            let p = pos(t, q + rng.next() * 2., 0.);
            if !land.clear(p.x, p.z, 5.81) {
                continue;
            }
            tree(b, p.x, p.y, p.z, 6.04 + rng.next() * 3.68, &rng, 5.47 + rng.next() * 2.71, false);
        }
    }
    for _ in js::range(0., 56.) {
        let t = rng.next() * 42. - 56.;
        let q = -82. + rng.next() * 23.;
        let p = pos(t, q, 0.);
        if q < -77. + t * 0.86 || !land.clear(p.x, p.z, 4.51) {
            continue;
        }
        tree(b, p.x, p.y, p.z, 2.11 + rng.next() * 4.11, &rng, 3.17 + rng.next() * 2.6, true);
    }
}

fn eungbong_square(b: &Batch) {
    // Gwanghui Middle School field (OSM 468972093) sits on the terrace
    // above the station driveway. The retaining wall follows the school,
    // not the curve of the railway.
    let yaw = 0.157;
    let co = js::cos(yaw);
    let si = js::sin(yaw);
    let box_ = |mat: Mat, u: f64, v: f64, y: f64, w: f64, h: f64, l: f64, color: u32| {
        b.block(mat, 5007.4 + co * u + si * v, y, 1603.6 - si * u + co * v, w, h, l, color, yaw)
    };
    box_(Mat::CEMENT, 0., 0., 16.28, 55.66, 10.97, 81.12, 0x9f9a8b);
    box_(Mat::BASE, 0., 0., 21.83, 55.72, 0.18, 81.18, 0x4c7b49);
    for j in js::range_to(-5., 5.) {
        box_(Mat::BASE, 0., 7. * j, 21.93, 53., 0.06, 7., if j % 2. != 0. { 0x537f4b } else { 0x4e774a });
    }
    for side in [-1., 1.] {
        box_(Mat::PAINT, side * 25., 0., 21.99, 0.19, 0.04, 75.12, PALE);
        box_(Mat::PAINT, 0., side * 37.5, 21.99, 50., 0.04, 0.17, PALE);
        box_(Mat::PAINT, 0., side * 28.5, 21.99, 21., 0.04, 0.15, PALE);
        box_(Mat::PAINT, 0., side * 37.5, 24.22, 6.16, 0.15, 0.14, PALE);
        for x in [-1., 1.] {
            box_(Mat::PAINT, x * 10.5, side * 33., 21.99, 0.15, 0.04, 9., PALE);
            box_(Mat::PAINT, x * 3., side * 37.5, 23.05, 0.15, 2.4, 0.14, PALE);
        }
        for j in js::through(-40., 40., 4.) {
            box_(Mat::STEEL, side * 27.81, j, 18.96, 0.24, 13.69, 0.19, 0x365843);
        }
        box_(Mat::STEEL, side * 27.81, 0., 25.64, 0.18, 0.18, 80.4, 0x365843);
        for y in [15.01, 17.37, 19.56, 21.47] {
            box_(Mat::BASE, side * 27.82, 0., y, 0.18, 0.24, 81., 0x887d70);
        }
    }
    box_(Mat::PAINT, 0., 0., 21.99, 50., 0.04, 0.19, PALE);
    for i in js::range(0., 32.) {
        let a = i * PI / 16.;
        b.block(Mat::PAINT, 5007.4 + js::sin(a) * 6., 21.99, 1603.6 + js::cos(a) * 6., 1.21, 0.04, 0.17, PALE, a);
    }
    // Service aisle 476100291 / 1506839730 past the school frontage.
    let land = Land::of(&b.course);
    let rng = random(1506839730.);
    let lane: [[f64; 2]; 8] =
        [[5043., 1644.], [5023., 1671.], [5021., 1680.], [5013., 1693.], [4990., 1731.], [4987., 1737.], [4973., 1769.], [4961., 1794.]];
    for (j, pair) in lane.windows(2).enumerate() {
        let j = j as f64 + 1.;
        let ([x, z], [u, v]) = (pair[0], pair[1]);
        let n = (js::hypot(&[x - u, z - v]) / 4.6).ceil();
        let p = |k: f64, q: f64| {
            let a = x + (u - x) * k / n + q;
            let t = z + (v - z) * k / n + 0.51 * q;
            Vector3::new(a, (land.ground(a, t).unwrap_or(13.)) + 0.18, t)
        };
        for k in js::range(0., n) {
            let left = if j < 3. { -1.93 } else { -4.08 };
            b.quad(Mat::BASE, p(k, left), p(k + 1., left), p(k + 1., 3.), p(k, 3.), 0x69665d, 2.);
            let t = p(k, 5.17);
            if land.clear(t.x, t.z, 3.5) {
                tree(b, t.x, t.y - 0.23, t.z, 3. + rng.next() * 3.3, &rng, 3.3 + rng.next() * 1.32, false);
            }
        }
    }
}

pub fn gyeongwon_verge(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    if !b.kit.has(mat("Seoul foliage")) {
        return;
    }
    let station = |code: &str| c.stations.iter().find(|p| p.stop.code == code);
    for strip in STRIPS {
        if let Some(st) = station(strip.code) {
            vegetation(b, st, strip, a, z);
        }
    }
    if let Some(st) = station("K112") {
        if st.d - 610. * c.dir >= a && st.d - 610. * c.dir < z {
            hangang_church(b);
        }
        if st.d - 529. * c.dir >= a && st.d - 529. * c.dir < z {
            ichon_works(b);
        }
        if st.d - 321. * c.dir >= a && st.d - 321. * c.dir < z {
            seobinggo_store(b, st);
        }
        if st.d + 324. * c.dir >= a && st.d + 324. * c.dir < z {
            seobinggo_lane(b);
        }
    }
    if let Some(wang) = station("K116")
        && wang.d >= a
        && wang.d < z
    {
        wangsimni_plaza(b);
    }
    if let Some(eung) = station("K115")
        && eung.d + 115. * c.dir >= a
        && eung.d + 115. * c.dir < z
    {
        eungbong_square(b);
    }
}

// The shapes are compared by the test of gyeongwon_river.rs, which calls
// `gyeongwon_verge` over the whole line.
