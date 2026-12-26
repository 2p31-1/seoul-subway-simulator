//! src/scene/stations/dongincheon.ts
//!
//! Dongincheon is reached from below, but a glazed truss bridge (#24547, #28210)
//! crosses both islands and a former department store with the station's name
//! stands on the south square (#18848). Plans follow two OSM footprints, the
//! first of them mapped one level up. Heights are estimates, read off against
//! the doors, the canopies and the cars in the photographs.
//! `u` runs away from Seoul, `x` from the middle of the four tracks to the right of a train to Incheon.
use super::street_face::{StreetFace, cut_letters};
use crate::canvas::{canvas_map, css};
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::{Batch, HALF, PI, WHITE, random};
use crate::scene::way::gap_at;

pub const BRIDGE: Bridge = Bridge { from: -5.9, to: 0.3, left: -25.1, right: 13.4, soffit: 6.9, top: 11.1 };
pub struct Bridge {
    pub from: f64,
    pub to: f64,
    left: f64,
    right: f64,
    pub soffit: f64,
    top: f64,
}
/// Middle of the lift tower. It ends on the canopy: its foot was not seen.
const LIFT: [f64; 2] = [1.9, -6.75];
const STEEL: u32 = 0x3f78ad;
const PANE: u32 = 0x7fb7ae;
const SHADE: u32 = 0x5b6f78;
const LOW: f64 = -2.4;
pub fn draw_dongincheon(b: &Batch, st: &Platform, name: Option<Mat>) {
    let c = &*b.course;
    let k = c.dir;
    let d = |u: f64| st.d + k * u;
    let at = |u: f64, x: f64| gap_at(c, d(u)) / 2. + k * x;
    let p = |u: f64, x: f64, y: f64| b.coord(d(u), at(u, x), y);
    let block = |key: Mat, u: f64, x: f64, y: f64, l: f64, w: f64, h: f64, color: u32| b.box_(key, d(u), at(u, x), y, w, h, l, color);
    let rod = |q: [f64; 3], r: [f64; 3], size: f64| b.rod(Mat::PAINT, p(q[0], q[1], q[2]), p(r[0], r[1], r[2]), size, STEEL, size * 1.6);
    let Bridge { from, to, left, right, soffit, top } = BRIDGE;
    let wide = right - left;
    let mid = (left + right) / 2.;
    let deep = to - from;
    let half = (from + to) / 2.;
    // Deck, roof and the panes between the trusses.
    block(Mat::CEMENT, half, mid, soffit + 0.2, deep - 0.2, wide, 0.4, 0x8d9391);
    block(Mat::BASE, half, mid, top + 0.1, deep + 0.5, wide + 0.5, 0.2, SHADE);
    let n = 7.;
    let bay = wide / n;
    for u in [from, to] {
        block(Mat::GLASS, u, mid, (soffit + top) / 2. + 0.2, 0.04, wide, top - soffit - 0.5, PANE);
        for y in [soffit + 0.2, top - 0.15] {
            block(Mat::PAINT, u, mid, y, 0.3, wide, 0.36, STEEL);
        }
        for i in js::range(0., n) {
            let l = left + i * bay;
            rod([u, l, soffit + 0.3], [u, l + bay / 2., top - 0.2], 0.12);
            rod([u, l + bay / 2., top - 0.2], [u, l + bay, soffit + 0.3], 0.12);
        }
        for x in [left, right] {
            block(Mat::PAINT, u, x, (soffit + top) / 2., 0.3, 0.3, top - soffit, STEEL);
        }
    }
    for x in [left, right] {
        block(Mat::GLASS, half, x, (soffit + top) / 2. + 0.2, deep - 0.3, 0.04, top - soffit - 0.5, PANE);
    }
    // Legs stand on both islands, seen above the canopies.
    for x in [-6.75, 6.75] {
        for u in [from + 0.5, to - 0.5] {
            block(Mat::PAINT, u, x, (4.9 + soffit) / 2., 0.36, 0.36, soffit - 4.9, STEEL);
        }
    }
    // Lift tower: glass in a blue grid.
    let [u, x] = LIFT;
    let head = top + 0.9;
    let w = 2.7;
    block(Mat::GLASS, u, x, (4.9 + head) / 2., w - 0.1, w - 0.1, head - 4.9, PANE);
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            block(Mat::PAINT, u + s * w / 2., x + t * w / 2., (4.9 + head) / 2., 0.16, 0.16, head - 4.9, STEEL);
        }
    }
    for y in js::through(4.9, head + 0.01, (head - 4.9) / 5.) {
        block(Mat::PAINT, u, x, y, w + 0.12, w + 0.12, 0.09, STEEL);
    }
    // Glazed lobby at the south end, one level up on round columns.
    for [u0, u1, x0, x1] in [[0.5, 38.1, -25.1, -16.4], [10.4, 38.1, -34.5, -25.1]] {
        let m = (u0 + u1) / 2.;
        let q = (x0 + x1) / 2.;
        block(Mat::CEMENT, m, q, soffit + 0.2, u1 - u0, x1 - x0, 0.4, 0x8d9391);
        block(Mat::BASE, m, q, top + 0.1, u1 - u0 + 0.4, x1 - x0 + 0.4, 0.2, SHADE);
        for i in js::range_to(0., 3.) {
            b.pole(
                Mat::CEMENT,
                d(u0 + 1. + (u1 - u0 - 2.) * i / 3.),
                at(u0 + 1. + (u1 - u0 - 2.) * i / 3., q),
                (LOW + soffit) / 2.,
                0.4,
                soffit - LOW,
                0xbab7b0,
            );
        }
    }
    let wall = |q: [f64; 2], r: [f64; 2]| {
        let length = js::hypot(&[r[0] - q[0], r[1] - q[1]]);
        let m = js::max(1., js::round(length / 2.4));
        let y0 = soffit + 0.4;
        b.quad(Mat::GLASS, p(q[0], q[1], y0), p(r[0], r[1], y0), p(r[0], r[1], top), p(q[0], q[1], top), PANE, 1.);
        for i in js::range_to(0., m) {
            block(Mat::PAINT, q[0] + (r[0] - q[0]) * i / m, q[1] + (r[1] - q[1]) * i / m, (y0 + top) / 2., 0.1, 0.1, top - y0, STEEL);
        }
        for y in [y0 + 1.1, top - 0.9] {
            rod([q[0], q[1], y], [r[0], r[1], y], 0.04);
        }
    };
    let plan = [[0.5, -16.4], [38.1, -16.4], [38.1, -34.5], [10.4, -34.5], [10.4, -25.1], [0.5, -25.1]];
    for pair in plan.windows(2) {
        wall(pair[0], pair[1]);
    }
    // The store: a tall rear block, the lower front with an orange corner, and
    // the glazed entrance under a lens-shaped roof.
    // 건물의 앞면은 하행 완행에서 3 m쯤 떨어져 있다(OSM의 윤곽을 1 m로 반올림한 자료에서 잼). 네 선로의 가운데에서 잰
    // 자리로는 1.8 m까지 붙어 열차에 닿으므로, 건물 전체를 그만큼 물린다. 3.2 m는 추정이다.
    let back = js::max(0., gap_at(c, d(105.)) / 2. + 3.2 - 14.2);
    let at = |u: f64, x: f64| at(u, x - back);
    let p = |u: f64, x: f64, y: f64| b.coord(d(u), at(u, x), y);
    let block = |key: Mat, u: f64, x: f64, y: f64, l: f64, w: f64, h: f64, color: u32| b.box_(key, d(u), at(u, x), y, w, h, l, color);
    let cream = 0xe0c48c;
    let orange = 0xcf9250;
    let grey = 0xb9bab6;
    let solid = |u0: f64, u1: f64, x0: f64, x1: f64, y0: f64, y1: f64, color: u32| {
        block(mat("front-panel"), (u0 + u1) / 2., (x0 + x1) / 2., (y0 + y1) / 2., u1 - u0, x1 - x0, y1 - y0, color)
    };
    solid(64.4, 146., -44.4, -14.2, LOW + 4.2, LOW + 25.5, cream);
    solid(64.8, 145.6, -44., -14.6, LOW, LOW + 4.2, 0x8f9190);
    solid(74.4, 107., -61.8, -44.4, LOW + 4.2, LOW + 22.4, cream);
    solid(75., 107., -61., -44.4, LOW, LOW + 4.2, 0x7c8083);
    solid(107., 124.2, -62.6, -44.4, LOW + 3.6, LOW + 22.8, orange);
    solid(107.4, 123.8, -62.1, -44.4, LOW, LOW + 3.6, 0xa9743f);
    // Projecting ledge over the ground floor, and the screened plant room.
    block(Mat::BASE, 99.3, -62.2, LOW + 4.1, 50., 1.3, 0.35, orange);
    solid(125., 141., -40., -28., LOW + 25.5, LOW + 31., grey);
    block(Mat::STEEL, 133., -40.06, LOW + 28.4, 11.6, 0.06, 3.9, 0x3b4044);
    for i in js::range_to(0., 6.) {
        block(Mat::BASE, 127.2 + i * 11.6 / 6., -40.14, LOW + 28.4, 0.12, 0.1, 3.9, 0xc9cbc8);
    }
    solid(124.6, 145.4, -56., -44.4, LOW, LOW + 12.2, 0xc9c4b8);
    block(Mat::STEEL, 135., -56.06, LOW + 8.1, 16.4, 0.06, 6.6, 0x6f9d98);
    for i in js::range_to(0., 8.) {
        block(Mat::BASE, 126.8 + i * 16.4 / 8., -56.12, LOW + 8.1, 0.09, 0.08, 6.6, 0xc9d2cf);
    }
    for j in js::range_to(0., 3.) {
        block(Mat::BASE, 135., -56.12, LOW + 4.8 + j * 2.2, 16.4, 0.08, 0.09, 0xc9d2cf);
    }
    block(Mat::STEEL, 135., -56.06, LOW + 1.9, 12., 0.06, 3.2, 0x2f3b40);
    // Both edges of the roof curve, the upper more than the lower.
    let m = 12.;
    let span = 23.6;
    let at0 = 135.;
    let edge = |i: f64, h: f64| LOW + 12.2 + h * (1. - js::pow(i / m * 2. - 1., 2.));
    for i in js::range(0., m) {
        let a = at0 - span / 2. + span * i / m;
        let z = a + span / m;
        let hi = |j: f64| edge(j, 4.);
        let lo = |j: f64| edge(j, -0.5);
        for q in [-57.6, -44.2] {
            b.quad(Mat::BASE, p(a, q, lo(i)), p(z, q, lo(i + 1.)), p(z, q, hi(i + 1.)), p(a, q, hi(i)), SHADE, 1.);
        }
        b.quad(Mat::BASE, p(a, -57.6, hi(i)), p(z, -57.6, hi(i + 1.)), p(z, -44.2, hi(i + 1.)), p(a, -44.2, hi(i)), 0x7d868a, 1.);
        b.quad(Mat::BASE, p(a, -57.6, lo(i)), p(z, -57.6, lo(i + 1.)), p(z, -44.2, lo(i + 1.)), p(a, -44.2, lo(i)), 0x6b7378, 1.);
    }
    let Some(name) = name else { return };
    for [u, x, y, w] in [[135., -57.7, LOW + 12.6, 4.8], [91., -45.5, LOW + 26.6, 4.]] {
        block(Mat::PAINT, u, x, y, w + 0.2, 0.3, w * 0.375 + 0.2, 0xc9cdcd);
        b.face(name, d(u), at(u, x - 0.18), y, w, w * 0.375, -k * HALF, WHITE, 0.);
    }
}

/// North square, photograph 28230: the stair tower of exit 4 stands in front of
/// the bank. Its face carries a steel picture of the first station house, and
/// the side shows the concrete frame. A black guard's van stands under a roof
/// to the left. The place along the bank and all sizes are estimates. The tower
/// ends short of the outer track, 9.65 m behind its face.
pub fn dongincheon_north(f: &StreetFace) {
    let b = f.b;
    let (half, tall, back) = (4., 13.4, -6.2);
    let concrete = 0xb4b5b3;
    f.slab(Mat::BASE, [-half, half], [back, 0.], [3.6, tall], concrete);
    f.slab(Mat::BASE, [-half - 0.1, half + 0.1], [back, 0.12], [tall, tall + 0.35], 0xc3c4c1);
    for x in [-half + 0.25, half - 0.25] {
        f.slab(Mat::BASE, [x - 0.25, x + 0.25], [back, 0.], [-1.2, 3.7], 0xa6a7a5);
        f.slab(Mat::BASE, [x - 0.12, x + 0.12], [-0.4, 0.1], [tall, tall + 1.1], concrete);
    }
    f.slab(Mat::BASE, [-half, half], [-0.4, 0.], [2.9, 3.7], 0x8f918f);
    f.slab(Mat::STEEL, [-half + 0.5, half - 0.5], [-3.4, -3.3], [-0.6, 2.9], 0x2a3033);
    f.slab(Mat::GRANITE, [-half, half], [-3.3, 1.8], [-0.5, 0.04], 0x9a9891);
    f.slab(Mat::BASE, [-0.4, 0.4], [-0.7, -0.05], [-0.6, 2.9], 0xb9bab6);
    for x in [-2.3, 2.3] {
        f.glazing([x - 1.2, x + 1.2], -0.3, [0.05, 2.75], [1.2, 2.7], 0x6e8f8c, 0x5f6d6c);
    }
    f.slab(Mat::DIM, [-half + 0.6, half - 0.6], [-3., -0.6], [2.8, 2.86], 0xf0eee2);
    // White canopy with the name, on two round posts.
    f.slab(Mat::PAINT, [-half - 0.5, half + 0.2], [-0.05, 1.7], [3.75, 4.75], 0xeef0f0);
    for x in [-half - 0.2, half - 0.15] {
        f.pole(Mat::PAINT, x, 1.4, [0., 3.75], 0.13, 0xe9ebeb);
    }
    let name = cut_letters(b, "dongincheon-north", [2048., 256.], &[("동인천역 Dongincheon Stn.  4 출입구", 0.5, 0.5, 0., 0x20242a)]);
    f.sign(name, -0.15, 1.72, 4.25, 7.9, 0.98);
    for x in [-2.6, 0., 2.6] {
        f.box_(Mat::LAMP, x, 0.9, 3.72, 0.3, 0.04, 0.3, 0xfff4da);
    }
    // Steel relief of the old house, some way in front of the wall.
    let key = mat("dongincheon-relief");
    if !b.kit.has(key) {
        let map = canvas_map(1024., 448., |p, w, h| {
            p.clear_rect(0., 0., w, h);
            p.set_fill_style(css("#5d656b"));
            p.fill_rect(w * 0.02, h * 0.34, w * 0.4, h * 0.66);
            p.begin_path();
            for (i, [x, y]) in [[0.42, 0.3], [0.6, 0.22], [0.97, 0.12], [0.97, 1.], [0.42, 1.]].into_iter().enumerate() {
                if i == 0 { p.move_to(w * x, h * y) } else { p.line_to(w * x, h * y) }
            }
            p.fill();
            // Bell turret.
            p.fill_rect(w * 0.24, h * 0.12, w * 0.07, h * 0.24);
            p.begin_path();
            p.move_to(w * 0.225, h * 0.13);
            p.line_to(w * 0.275, 0.);
            p.line_to(w * 0.325, h * 0.13);
            p.fill();
            let light = |x: f64, y: f64, u: f64, v: f64, round: bool| {
                p.set_fill_style(css("#aab1b4"));
                p.fill_rect(w * x, h * y, w * u, h * v);
                if round {
                    p.begin_path();
                    p.arc(w * (x + u / 2.), h * y, w * u / 2., PI, 2. * PI);
                    p.fill();
                }
                p.set_stroke_style(css("#3f474c"));
                p.set_line_width(5.);
                p.stroke_rect(w * x, h * y, w * u, h * v);
                p.fill_rect(0., 0., 0., 0.);
            };
            light(0.235, 0.46, 0.09, 0.4, true);
            for x in [0.06, 0.14, 0.35] {
                light(x, 0.52, 0.05, 0.28, false);
            }
            for x in [0.47, 0.57, 0.67, 0.77, 0.87] {
                light(x, 0.44, 0.06, 0.34, true);
            }
        });
        b.kit.set("dongincheon-relief", Material { map: Some(std::sync::Arc::new(map)), alpha_test: 0.5, roughness: 0.5, ..Material::standard() });
    }
    b.own_sign(key);
    f.letters(key, -0.4, 0.42, 6.3, 6.9, 3., 0.1);
    for (x, h) in [(1.5, 1.5), (2.2, 1.35), (2.9, 1.6)] {
        f.pole(Mat::PAINT, x, 0.7, [4.75, 4.75 + h * 0.8], 0.17, 0x4a5054);
        f.pole(Mat::PAINT, x, 0.7, [4.75 + h * 0.82, 4.75 + h], 0.1, 0x4a5054);
    }
    let old = cut_letters(b, "dongincheon-old-name", [768., 256.], &[("동인천역 최초의 역명", 0.3, 0.26, 0.05, 0x3c4043), ("축현역", 0.72, 0.36, 0.25, 0x3c4043)]);
    f.sign(old, 1.9, 0.02, 11.7, 3.2, 1.07);
    // Frame of the side walls: a deep rib at each landing, three thin uprights.
    for o in [-1., 1.] {
        let x = o * half;
        for y in [5.4, 8.3, 11.2] {
            f.slab(Mat::BASE, if o > 0. { [x, x + 0.75] } else { [x - 0.75, x] }, [back + 0.3, -0.6], [y - 0.3, y + 0.3], 0xc0c1be);
        }
        for v in [back + 0.4, -3.3, -0.8] {
            f.slab(Mat::BASE, if o > 0. { [x, x + 0.42] } else { [x - 0.42, x] }, [v - 0.2, v + 0.2], [3.4, 12.6], 0xaaaba8);
        }
    }
    // Hedge and fence along the foot of the bank.
    for [a, z] in [[-34., -6.2], [6., 34.]] {
        let rng = random(160. + a);
        for x in js::upto(a, z, 0.9) {
            if !f.free(x, 1., 1.) {
                continue;
            }
            let y = f.ground(x, 1.);
            f.box_(Mat::BASE, x, 0.6, y + 0.42, 0.95, 0.75 + rng.next() * 0.16, 0.9, [0x4c6238, 0x566c3e, 0x445933][(rng.next() * 3.) as usize]);
            f.box_(Mat::PAINT, x, 1.35, y + 0.5, 0.05, 1., 0.05, 0x5b4638);
            for h in [0.35, 0.8] {
                f.box_(Mat::PAINT, x + 0.45, 1.35, y + h, 0.9, 0.05, 0.05, 0x5b4638);
            }
        }
    }
    // The van and its roof.
    let (m, v) = (-17., 3.4);
    if f.free(m, v, 4.) {
        let y = f.ground(m, v);
        f.slab(Mat::BED, [m - 5.4, m + 5.4], [v - 1.7, v + 1.7], [y - 0.4, y + 0.16], 0x9a948a);
        for u in [-0.72, 0.72] {
            f.slab(Mat::STEEL, [m - 5.4, m + 5.4], [v + u - 0.04, v + u + 0.04], [y + 0.16, y + 0.32], 0x6d5a4d);
            for x in [-2.9, 2.9] {
                f.box_(Mat::STEEL, m + x, v + u, y + 0.68, 0.76, 0.76, 0.12, 0x24272a);
            }
        }
        f.slab(Mat::PAINT, [m - 4.2, m + 4.2], [v - 1.25, v + 1.25], [y + 0.95, y + 1.15], 0x1f2224);
        f.slab(Mat::PAINT, [m - 2.9, m + 2.9], [v - 1.25, v + 1.25], [y + 1.15, y + 3.1], 0x282c2f);
        f.slab(Mat::PAINT, [m - 4.2, m + 4.2], [v - 1.4, v + 1.4], [y + 3.1, y + 3.22], 0x1f2224);
        f.slab(Mat::PAINT, [m - 0.9, m + 0.9], [v - 1.0, v + 1.0], [y + 3.22, y + 3.8], 0x282c2f);
        for x in [-2., 0., 2.] {
            f.slab(Mat::STEEL, [m + x - 0.4, m + x + 0.4], [v + 1.25, v + 1.27], [y + 2., y + 2.7], 0x55666c);
        }
        for x in [-4.1, 4.1] {
            for u in [-1.2, 1.2] {
                f.rod([m + x, v + u, y + 1.1], [m + x, v + u, y + 3.1], 0.03, 0x3a3f42);
            }
            f.rod([m + x, v - 1.2, y + 2.], [m + x, v + 1.2, y + 2.], 0.03, 0x3a3f42);
        }
        for x in [-5.2, 0., 5.2] {
            for u in [-1.9, 1.9] {
                f.box_(Mat::PAINT, m + x, v + u, y + 2.3, 0.14, 4.6, 0.14, 0x757c7e);
            }
        }
        f.quad(Mat::STEEL, [[m - 6., v + 2.5, y + 4.75], [m + 6., v + 2.5, y + 4.75], [m + 6., v - 2.3, y + 4.5], [m - 6., v - 2.3, y + 4.5]], 0x9aa1a2, 1.);
    }
}
