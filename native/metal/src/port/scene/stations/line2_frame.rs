//! Street sides of Seongsu (#27189, #13355 and #13362): a concrete frame of
//! two openings one above the other. The upper one, beside the ticket hall,
//! is filled with brick; the road runs through the lower one. Sizes are
//! estimates in metres from the rail.
use crate::course::Platform;
use crate::geom::v3;
use crate::js;
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use crate::scene::rail_ground::rail_street;
use crate::scene::verge::verge_land;
use crate::scene::wayside::cross_section;
use std::sync::Arc;

const CONCRETE: u32 = 0xa19f97;
const EDGE: u32 = 0x8b8a83;
const BRICK: u32 = 0xb08470;
const BAY: f64 = 9.;
/// Top of the parapet, both edges of the brick and the foot of the lower beam.
const LEVELS: [f64; 4] = [0.9, -2.55, -6.05, -7.15];

pub fn seongsu_frame(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let c = &b.course;
    let half = js::floor(st.half / BAY) * BAY;
    let (a, z) = (st.d - half, st.d + half);
    let [top, head, sill, foot] = LEVELS;
    let street = st.ground.unwrap_or(0.) - c.frame(st.d).y;
    let land = verge_land(c);
    // Underside of the hall floor over the road.
    b.sweep(Mat::BASE, a, z, &[P(lo - 0.2, foot + 0.3), P(hi + 0.2, foot + 0.3)], 0x8f8e87, 3., 3.2);
    if !WEB_LOOK {
        shoe_shops(b, st, lo, hi);
    }
    for (wall, s) in [(lo, -1.), (hi, 1.)] {
        let x = |out: f64| wall + s * out;
        for (low, high) in [(head, top), (foot, sill)] {
            let profile = [P(x(0.05), low), P(x(0.75), low), P(x(0.75), high), P(x(0.05), high)];
            b.sweep(Mat::BASE, a - 0.6, z + 0.6, &profile, CONCRETE, 2.4, 3.2);
            // Weathered lower edge and a drip groove.
            b.sweep(Mat::BASE, a - 0.6, z + 0.6, &[P(x(0.755), low), P(x(0.755), low + 0.16)], EDGE, 1., 3.2);
        }
        b.sweep(
            Mat::BASE,
            a - 0.6,
            z + 0.6,
            &[P(x(0.75), top - 0.35), P(x(0.86), top - 0.35), P(x(0.86), top - 0.2), P(x(0.75), top - 0.2)],
            EDGE,
            1.,
            3.2,
        );
        b.sweep(Wall::Brick.material(), a, z, &[P(x(0.3), sill), P(x(0.3), head)], BRICK, Wall::Brick.pitch(), 3.2);
        // Haunches in the corners of an opening. `k` points into it.
        let corner = |d: f64, y: f64, up: f64, k: f64, wide: f64, tall: f64| {
            let p = |u: f64, v: f64, out: f64| b.coord(d + k * u, x(out), y + up * v);
            for out in [0.74, 0.3] {
                b.quad(Mat::BASE, p(0., 0., out), p(wide, 0., out), p(0., tall, out), p(0., tall, out), CONCRETE, 2.4);
            }
            b.quad(Mat::BASE, p(wide, 0., 0.74), p(0., tall, 0.74), p(0., tall, 0.3), p(wide, 0., 0.3), EDGE, 2.4);
        };
        let n = js::round(2. * half / BAY);
        let place = |i: f64| a + i * BAY;
        let clear = |d: f64| {
            let p = b.coord(d, x(0.4), 0.);
            land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|free| free(p.x, p.z, 0.5))
        };
        for i in js::range_to(0., n) {
            let d = place(i);
            b.box_(Mat::BASE, d, x(0.42), (head + sill) / 2., 0.72, head - sill, 1.1, CONCRETE);
            let down = clear(d);
            if down {
                let ground = rail_street(c, d, x(0.4), street) - 0.8;
                b.box_(Mat::BASE, d, x(0.36), (foot + ground) / 2., 0.86, foot - ground, 1.25, CONCRETE);
            }
            for k in [-1., 1.] {
                if i + k < 0. || i + k > n {
                    continue;
                }
                corner(d + k * 0.55, head, -1., k, 1.5, 0.8);
                if down {
                    corner(d + k * 0.62, foot, -1., k, 1.7, 1.);
                }
            }
            b.box_(Mat::PAINT, d + 0.75, x(0.82), (top + foot) / 2., 0.11, top - foot, 0.11, 0xa9aaa4);
        }
        for i in js::range(0., n) {
            let d = place(i + 0.5);
            // Two small windows at the ends of the brick.
            for k in [-1., 1.] {
                let (w, h, y) = (1.15, 1.5, sill + 1.45);
                let u = d + k * 2.55;
                b.box_(Mat::BASE, u, x(0.31), y, 0.05, h, w, 0x2c3a3c);
                b.box_(Mat::GLASS, u, x(0.345), y, 0.02, h, w, 0x8ba39c);
                for (along, tall, du, dy) in [
                    (w + 0.1, 0.07, 0., h / 2.),
                    (w + 0.1, 0.07, 0., -h / 2.),
                    (0.07, h, w / 2., 0.),
                    (0.07, h, -w / 2., 0.),
                    (0.05, h, 0., 0.),
                ] {
                    b.box_(Mat::STEEL, u + du, x(0.36), y + dy, 0.07, tall, along, 0x3f4a48);
                }
            }
        }
    }
}

/// White figure on the beam over a shop.
fn shop_number(b: &Batch, n: usize) -> Mat {
    let id = format!("Seoul station front shop number {n}");
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(128., 128., |g, w, h| {
            g.set_fill_style(css("#1b1c1e"));
            g.fill_rect(0., 0., w, h);
            g.set_text_align(Align::Center);
            g.set_text_baseline(Baseline::Middle);
            g.set_fill_style(css("#e9e9e6"));
            g.set_font(Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 400, 104.));
            g.fill_text(&n.to_string(), w / 2., h / 2. + 4., None);
        });
        b.kit.set(&id, Material { map: Some(Arc::new(map)), roughness: 0.6, ..Material::standard() });
    }
    key
}
/// Seven numbered shoe shops under the north side (1492-1494, 21707): black
/// frames with folding glass, and above them black ribs with pale edges. They
/// end at exit 2 (1456). Their exact stretch and all sizes are estimates.
fn shoe_shops(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    const EXIT_TWO: [f64; 2] = [6987.3, 2389.3];
    const BLACK: u32 = 0x1b1c1e;
    let c = &*b.course;
    let land = verge_land(c);
    let (exit, q) = cross_section(c, EXIT_TWO[0], EXIT_TWO[1], st.d);
    let s = js::sign(q - (lo + hi) / 2.);
    let wall = if s < 0. { lo } else { hi };
    let x = |out: f64| wall + s * out;
    let along = js::sign(st.d - exit);
    let street = st.ground.unwrap_or(0.) - c.frame(st.d).y;
    let half = js::floor(st.half / BAY) * BAY;
    // First pier of the frame clear of the escalator, counted towards the middle.
    let first = st.d + js::round((exit + along * 14. - st.d + half) / BAY) * BAY - half;
    for i in 0..7usize {
        let middle = first + along * (i as f64 + 0.5) * BAY;
        if js::abs(middle - st.d) > half {
            continue;
        }
        let (front, back) = (1.05, -1.5);
        let free = [-4.2, 0., 4.2].into_iter().all(|t| {
            [back, front].into_iter().all(|out| {
                let p = b.coord(middle + t, x(out), 0.);
                land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|f| f(p.x, p.z, 0.1))
            })
        });
        if !free {
            continue;
        }
        let ground = rail_street(c, middle, x(front), street);
        let block = |key: Mat, t: f64, out: f64, up: f64, [long, tall, deep]: [f64; 3], color: u32| {
            b.box_(key, middle + along * t, x(out), ground + up, deep, tall, long, color);
        };
        let deep = front - back;
        block(Mat::GRANITE, 0., (front + back) / 2., 0.02, [BAY, 0.12, deep], 0x8e8b85);
        block(Mat::PAINT, 0., back, 1.6, [BAY, 3.2, 0.1], 0xcfa468);
        block(Mat::PAINT, 0., (front + back) / 2., 3.2, [BAY, 0.12, deep], 0x3a3632);
        for t in [-2.4, 0., 2.4] {
            block(Mat::LAMP, t, -0.4, 3.11, [1.4, 0.04, 0.12], 0xffe2ae);
        }
        // Shelves with pairs of shoes.
        for row in 0..4 {
            let up = 0.6 + row as f64 * 0.55;
            block(Mat::BASE, -0.6, back + 0.25, up, [6.4, 0.04, 0.34], 0xe5d9bf);
            for j in 0..11 {
                let color = [0x2b2422, 0x6d3b24, 0x9b7a52, 0x3c3f46, 0x7c1f22][(j * 3 + row * 2 + i) % 5];
                block(Mat::BASE, -3.5 + j as f64 * 0.58, back + 0.25, up + 0.09, [0.24, 0.13, 0.26], color);
            }
        }
        // Folding glass, a wooden door leaf and black piers.
        block(Mat::GLASS, -0.95, front - 0.12, 1.45, [6., 2.7, 0.03], 0x8c8a80);
        for j in 0..=6 {
            block(Mat::PAINT, -3.95 + j as f64, front - 0.1, 1.45, [0.07, 2.8, 0.08], BLACK);
        }
        block(Mat::PAINT, -0.95, front - 0.1, 0.12, [6., 0.12, 0.08], BLACK);
        block(Mat::BASE, 2.95, front - 0.1, 1.45, [1.7, 2.8, 0.08], 0x4a3226);
        for t in [-4.25, 4.15] {
            block(Mat::PAINT, t, front - 0.2, 1.45, [0.6, 2.9, 0.5], BLACK);
        }
        // Beam with a small canopy and the number.
        block(Mat::PAINT, 0., front, 3.3, [BAY, 0.8, 0.3], BLACK);
        block(Mat::PAINT, -0.95, front + 0.5, 2.93, [6.2, 0.06, 0.9], 0x26272a);
        let face = |t: f64, up: f64| b.coord(middle + t, x(front + 0.16), ground + up);
        // Left of the board for someone who looks at the shop.
        let (p, r) = (face(3.35, 0.), face(3.95, 0.));
        let (inward, outward) = (b.coord(middle, x(0.), 0.), b.coord(middle, x(1.), 0.));
        let look = v3(inward.x - outward.x, 0., inward.z - outward.z);
        let forward = (r.x - p.x) * -look.z + (r.z - p.z) * look.x > 0.;
        let [l, m] = if forward { [3.35, 3.95] } else { [3.95, 3.35] };
        let quad = [(face(l, 3.), [0., 0.]), (face(m, 3.), [1., 0.]), (face(m, 3.6), [1., 1.]), (face(l, 3.6), [0., 1.])];
        b.quad_uv(shop_number(b, i + 1), quad, WHITE);
        // Black ribs of the cladding, each with a pale edge.
        block(Mat::PAINT, 0., front - 0.12, 5., [BAY, 2.6, 0.1], 0x242629);
        for j in 0..20 {
            let t = -BAY / 2. + (j as f64 + 0.5) * BAY / 20.;
            block(Mat::PAINT, t, front, 5., [0.05, 2.6, 0.16], BLACK);
            block(Mat::PAINT, t + 0.04, front + 0.02, 5., [0.025, 2.6, 0.13], 0xb59d72);
        }
        block(Mat::PAINT, 0., front - 0.02, 6.33, [BAY, 0.08, 0.34], BLACK);
    }
}
