//! Street sides of Seongsu (#27189, #13355 and #13362): a concrete frame of
//! two openings one above the other. The upper one, beside the ticket hall,
//! is filled with brick; the road runs through the lower one. Sizes are
//! estimates in metres from the rail.
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use crate::scene::rail_ground::rail_street;
use crate::scene::verge::verge_land;

const CONCRETE: u32 = 0xa19f97;
const EDGE: u32 = 0x8b8a83;
const BRICK: u32 = 0xa9634a;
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
    b.sweep(Mat::CEMENT, a, z, &[P(lo - 0.2, foot + 0.3), P(hi + 0.2, foot + 0.3)], 0x8f8e87, 3., 3.2);
    for (wall, s) in [(lo, -1.), (hi, 1.)] {
        let x = |out: f64| wall + s * out;
        for (low, high) in [(head, top), (foot, sill)] {
            let profile = [P(x(0.05), low), P(x(0.75), low), P(x(0.75), high), P(x(0.05), high)];
            b.sweep(Mat::CEMENT, a - 0.6, z + 0.6, &profile, CONCRETE, 2.4, 3.2);
            // Weathered lower edge and a drip groove.
            b.sweep(Mat::BASE, a - 0.6, z + 0.6, &[P(x(0.755), low), P(x(0.755), low + 0.16)], EDGE, 1., 3.2);
        }
        b.sweep(
            Mat::CEMENT,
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
                b.quad(Mat::CEMENT, p(0., 0., out), p(wide, 0., out), p(0., tall, out), p(0., tall, out), CONCRETE, 2.4);
            }
            b.quad(Mat::CEMENT, p(wide, 0., 0.74), p(0., tall, 0.74), p(0., tall, 0.3), p(wide, 0., 0.3), EDGE, 2.4);
        };
        let n = js::round(2. * half / BAY);
        let place = |i: f64| a + i * BAY;
        let clear = |d: f64| {
            let p = b.coord(d, x(0.4), 0.);
            land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|free| free(p.x, p.z, 0.5))
        };
        for i in js::range_to(0., n) {
            let d = place(i);
            b.box_(Mat::CEMENT, d, x(0.42), (head + sill) / 2., 0.72, head - sill, 1.1, CONCRETE);
            let down = clear(d);
            if down {
                let ground = rail_street(c, d, x(0.4), street) - 0.8;
                b.box_(Mat::CEMENT, d, x(0.36), (foot + ground) / 2., 0.86, foot - ground, 1.25, CONCRETE);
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
