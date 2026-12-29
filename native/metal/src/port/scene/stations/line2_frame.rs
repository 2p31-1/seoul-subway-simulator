//! Street sides of Seongsu (#27189, #13355 and #13362): a concrete frame of
//! two openings one above the other. The upper one, beside the ticket hall,
//! is filled with brick; the road runs through the lower one. Sizes are
//! estimates in metres from the rail.
use super::forecourt::{PAVED, Pavement, pave};
use crate::course::Platform;
use crate::geom::v3;
use crate::js;
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use crate::scene::props::{Lod, low_rise_kr::seongsu, placing::over_walk};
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
        shoe_shops(b, st);
    }
    for (wall, s) in [(lo, -1.), (hi, 1.)] {
        let x = |out: f64| wall + s * out;
        for (low, high) in [(head, top), (foot, sill)] {
            let profile = [P(x(0.05), low), P(x(0.75), low), P(x(0.75), high), P(x(0.05), high)];
            b.sweep(Mat::PIER, a - 0.6, z + 0.6, &profile, CONCRETE, 2.4, 3.2);
            // Weathered lower edge and a drip groove.
            b.sweep(Mat::PIER, a - 0.6, z + 0.6, &[P(x(0.755), low), P(x(0.755), low + 0.16)], EDGE, 1., 3.2);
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
                b.quad(Mat::PIER, p(0., 0., out), p(wide, 0., out), p(0., tall, out), p(0., tall, out), CONCRETE, 2.4);
            }
            b.quad(Mat::PIER, p(wide, 0., 0.74), p(0., tall, 0.74), p(0., tall, 0.3), p(wide, 0., 0.3), EDGE, 2.4);
        };
        let n = js::round(2. * half / BAY);
        let place = |i: f64| a + i * BAY;
        let clear = |d: f64| {
            let p = b.coord(d, x(0.4), 0.);
            land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|free| free(p.x, p.z, 0.5))
        };
        for i in js::range_to(0., n) {
            let d = place(i);
            b.box_(Mat::PIER, d, x(0.42), (head + sill) / 2., 0.72, head - sill, 1.1, CONCRETE);
            let down = clear(d);
            if down {
                let ground = rail_street(c, d, x(0.4), street) - 0.8;
                b.box_(Mat::PIER, d, x(0.36), (foot + ground) / 2., 0.86, foot - ground, 1.25, CONCRETE);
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
/// Seven numbered shoe shops along the north side (1456, 1492-1494, 21707): black
/// frames with folding glass, black ribs with pale edges above them, and pines in
/// stone beds on the other side of the walk. Seen from the walk 7 is the leftmost,
/// next to exit 2, and 1 the westernmost (1492, 1494, 21707). The carriageway of the
/// map, 14 m wide, reaches under the brick wall of the hall, so the row stands on the
/// pavement beside it, 1.6 m further out than in the photos. The exact stretch, the
/// places of the beds and all sizes are estimates.
///
/// The row is laid out in the world: three courses draw this station. `t` runs to the
/// right for who looks at the shops, from the middle of number 7, and `out` from
/// their fronts to the houses across the walk.
const SEVENTH: [f64; 2] = [6969.24, 2384.83];
/// Direction of `out`.
const OUT: [f64; 2] = [0.3474, -0.9377];
const SHOPS: usize = 7;
const DEEP: f64 = 1.8;
const BEDS: f64 = 3.;
fn beds() -> impl Iterator<Item = f64> {
    (1..SHOPS).map(|i| (i as f64 - 0.5) * BAY)
}
fn on_walk(t: f64, out: f64) -> [f64; 2] {
    [SEVENTH[0] + OUT[1] * t + OUT[0] * out, SEVENTH[1] - OUT[0] * t + OUT[1] * out]
}
/// Whether a post of this radius stands in a shop, before its door or in a bed.
pub fn at_shoe_shops(x: f64, z: f64, radius: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    let (dx, dz) = (x - SEVENTH[0], z - SEVENTH[1]);
    let (t, out) = (dx * OUT[1] - dz * OUT[0], dx * OUT[0] + dz * OUT[1]);
    let within = |v: f64, [lo, hi]: [f64; 2]| v > lo - radius && v < hi + radius;
    within(t, [-BAY / 2., (SHOPS as f64 - 0.5) * BAY]) && within(out, [-DEEP, 1.2])
        || beds().any(|m| within(t, [m - 1.8, m + 1.8]) && within(out, [BEDS - 0.7, BEDS + 0.7]))
}
fn shoe_shops(b: &Batch, st: &Platform) {
    const BLACK: u32 = 0x1b1c1e;
    const FAR: f64 = 45.;
    let c = &*b.course;
    let land = verge_land(c);
    let yaw = js::atan2(OUT[0], OUT[1]);
    let clear = |t: f64, out: f64, r: f64| {
        let [x, z] = on_walk(t, out);
        land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|f| f(x, z, r))
    };
    let ground = |t: f64, out: f64| {
        let [x, z] = on_walk(t, out);
        let y = land.as_ref().and_then(|l| l.ground.as_ref()).map_or(st.ground.unwrap_or(0.), |g| g(x, z));
        y + over_walk(c, x, z, y)
    };
    let at = |t: f64, out: f64, y: f64| {
        let [x, z] = on_walk(t, out);
        v3(x, y, z)
    };
    // The walk itself, beyond the pavement of the road.
    let last = (SHOPS as f64 - 0.5) * BAY;
    let on_course = |t: f64, out: f64| {
        let [x, z] = on_walk(t, out);
        cross_section(c, x, z, st.d)
    };
    let (ends, near, far) = ([on_course(-BAY / 2., 0.), on_course(last, 0.)], on_course(last / 2., 0.5).1, on_course(last / 2., 4.4).1);
    let paving = Pavement { color: 0xc2beb4, joint: 0xaba79d, pitch: 1.8, width: 0.06 };
    pave(b, js::min(ends[0].0, ends[1].0), js::max(ends[0].0, ends[1].0), near, far, &paving);
    for i in 0..SHOPS {
        let middle = i as f64 * BAY;
        let corners = || [-4.4, 0., 4.4].into_iter().flat_map(move |t| [-DEEP, 0.].map(|out| (middle + t, out)));
        if !corners().all(|(t, out)| clear(t, out, 0.05)) {
            continue;
        }
        let floor = corners().map(|(t, out)| ground(t, out)).fold(f64::NEG_INFINITY, js::max);
        let block = |key: Mat, t: f64, out: f64, up: f64, [long, tall, deep]: [f64; 3], color: u32| {
            let p = at(middle + t, out, floor + up);
            b.block(key, p.x, p.y, p.z, long, tall, deep, color, yaw);
        };
        let inside = |lo: f64, hi: f64| ((lo + hi) / 2., hi - lo);
        let (mid, deep) = inside(-DEEP, 0.);
        block(Mat::GRANITE, 0., mid, -0.22, [BAY, 0.6, deep], 0x8e8b85);
        // Sheet towards the road, light panel towards the shop.
        block(Mat::PAINT, 0., 0.03 - DEEP, 3.18, [BAY, 6.2, 0.06], 0x4a4b4d);
        block(Mat::PAINT, 0., 0.09 - DEEP, 1.64, [BAY - 0.12, 3.1, 0.06], 0xcfa468);
        for side in [-1., 1.] {
            block(Mat::PAINT, side * (BAY / 2. - 0.03), (-DEEP - 0.4) / 2., 1.64, [0.06, 3.1, DEEP - 0.52], 0x3a3632);
        }
        // Everything over the ceiling is closed.
        let (mid, deep) = inside(0.06 - DEEP, -0.18);
        block(Mat::PAINT, 0., mid, 4.71, [BAY, 3.14, deep], 0x3a3632);
        for t in [-3., -0.95, 1.1] {
            block(Mat::LAMP, t, -0.8, 3.11, [1.4, 0.04, 0.12], 0xffe2ae);
        }
        // Shelves with pairs of shoes.
        for row in 0..4 {
            let up = 0.6 + row as f64 * 0.55;
            block(Mat::BASE, -0.6, 0.29 - DEEP, up, [6.4, 0.04, 0.34], 0xe5d9bf);
            for j in 0..11 {
                let color = [0x2b2422, 0x6d3b24, 0x9b7a52, 0x3c3f46, 0x7c1f22][(j * 3 + row * 2 + i) % 5];
                block(Mat::BASE, -3.5 + j as f64 * 0.58, 0.29 - DEEP, up + 0.09, [0.24, 0.13, 0.26], color);
            }
        }
        // Red valances as in the later photo (21707).
        let front = at(middle, 0., floor);
        b.in_forms(front, FAR, |b, plain| seongsu::front(b, front, yaw, if plain { Lod::Mid } else { Lod::Near }, true));
        let face = |t: f64, up: f64| at(middle + t, 0.16, floor + up);
        let quad = [(face(-3.95, 3.), [0., 0.]), (face(-3.35, 3.), [1., 0.]), (face(-3.35, 3.6), [1., 1.]), (face(-3.95, 3.6), [0., 1.])];
        b.quad_uv(shop_number(b, SHOPS - i), quad, WHITE);
    }
    for t in beds() {
        let corners = || [-1.8, 0., 1.8].into_iter().flat_map(move |u| [-0.7, 0.7].map(|v| (t + u, BEDS + v)));
        if !corners().all(|(t, out)| clear(t, out, 0.3)) {
            continue;
        }
        // Sunk to the lowest corner of the paving; the plinth of the bed takes up the rest.
        let low = corners().map(|(t, out)| ground(t, out)).fold(f64::INFINITY, js::min);
        let p = at(t, BEDS, low + PAVED);
        b.in_forms(p, FAR, |b, plain| seongsu::pine_planter(b, p, yaw, if plain { Lod::Mid } else { Lod::Near }));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::seoul_land::{LandData, rail_pier_clear};
    /// The row stands beside the carriageway of the map, clear of the stairs of exit 2.
    #[test]
    fn the_shoe_shops_have_room() {
        let maps = LandData::load().unwrap();
        let free = |t: f64, out: f64, r: f64| {
            let [x, z] = on_walk(t, out);
            rail_pier_clear(&maps.streets, &maps.yards, x, z, r, false)
        };
        for i in 0..SHOPS {
            for t in [-4.4, 0., 4.4].map(|t| t + i as f64 * BAY) {
                assert!([-DEEP, 0.].into_iter().all(|out| free(t, out, 0.05)), "shop {} at {t}", SHOPS - i);
            }
        }
        for t in beds() {
            assert!([-1.8, 0., 1.8].into_iter().all(|u| free(t + u, BEDS, 1.)), "bed at {t}");
        }
        // The outward direction is a unit vector and leads away from the station.
        assert!(js::abs(js::hypot(&OUT) - 1.) < 0.001);
        let exit = crate::scene::subway_entrances::entrances().find(|e| e.station == "성수" && e.exit == "2").unwrap();
        assert!(!at_shoe_shops(exit.x, exit.z, exit.length));
        let [x, z] = on_walk(20., 0.5);
        assert!(at_shoe_shops(x, z, 0.));
    }
}
