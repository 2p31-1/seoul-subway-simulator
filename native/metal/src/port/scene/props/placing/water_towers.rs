//! The two water towers beside the yard south of Suwon station, kept from the days of
//! steam: a round brick one (24434) and a tall concrete one with a wider head (24433).
//! 42617 has both along the walk. Places and widths are the footprints of OpenStreetMap
//! (ODbL, ways 804811094 and 804811093). Which of them is of brick follows from 42617, which
//! looks away from the station with the road on the left. Heights are measured on the
//! photographs against those widths, openings and railings are estimates.
use super::verge::ranged;
use super::*;
use crate::js::PI;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::platform_finish::{Wall, finish_materials};

const BRICK_AT: [f64; 2] = [2180.7, 33647.5];
const CONCRETE_AT: [f64; 2] = [2200.7, 33686.9];
/// The tile of the town they are drawn with, which has a building.
pub(crate) const WATER_TOWERS: (i32, i32) = (12, 191);
const SIDES: usize = 28;

/// Height above the ground and radius.
type Ring = [f64; 2];
const BRICK: [Ring; 12] = [
    [-0.8, 3.45], [0.5, 3.4], [5.7, 3.25], [5.7, 3.34], [6., 3.34], [6., 3.44], [6.4, 3.44], [6.4, 3.56], [7.1, 3.56],
    [7.3, 3.42], [11.9, 3.42], [11.9, 3.58],
];
const CONCRETE: [Ring; 8] =
    [[-0.8, 3.74], [0.4, 3.7], [7., 3.05], [14.2, 2.48], [16., 2.98], [16.7, 3.02], [16.7, 2.93], [19.6, 2.88]];

/// A point on a ring. The angle runs from south towards east.
fn on([x, z]: [f64; 2], floor: f64, turn: f64, [y, r]: Ring) -> Vector3 {
    let (s, c) = js::sin_cos(turn);
    v3(x + r * s, floor + y, z + r * c)
}
fn turned(b: &Batch, key: Mat, at: [f64; 2], floor: f64, rings: &[Ring], color: u32, tile: f64) {
    let turn = |i: usize| 2. * PI * i as f64 / SIDES as f64;
    // Along the wall the picture keeps the width of the foot, so that its joints meet.
    let round = 2. * PI * rings[0][1];
    let whole = js::max(1., js::round(round / tile)) / SIDES as f64;
    let mut up = 0.;
    for pair in rings.windows(2) {
        let [low, high] = [pair[0], pair[1]];
        let v = up + js::hypot(&[high[0] - low[0], high[1] - low[1]]) / tile;
        for i in 0..SIDES {
            let (p, q) = (turn(i), turn(i + 1));
            let (u, w) = (whole * i as f64, whole * (i + 1) as f64);
            let corners = [
                (on(at, floor, p, low), [u, up]),
                (on(at, floor, q, low), [w, up]),
                (on(at, floor, q, high), [w, v]),
                (on(at, floor, p, high), [u, v]),
            ];
            b.quad_uv(key, corners, color);
        }
        up = v;
    }
}
fn lid(b: &Batch, at: [f64; 2], floor: f64, ring: Ring, color: u32) {
    let [y, r] = ring;
    for i in 0..SIDES {
        let turn = |k: usize| 2. * PI * k as f64 / SIDES as f64;
        let middle = v3(at[0], floor + y, at[1]);
        b.quad(Mat::CEMENT, middle, on(at, floor, turn(i), [y, r]), on(at, floor, turn(i + 1), [y, r]), middle, color, 2.);
    }
}
/// A low white railing round the foot, on brown posts.
fn guard(b: &Batch, at: [f64; 2], floor: f64, r: f64) {
    let n = 22;
    for i in 0..n {
        let turn = |k: f64| 2. * PI * k / n as f64;
        let i = i as f64;
        b.rod(Mat::PAINT, on(at, floor, turn(i), [-0.2, r]), on(at, floor, turn(i), [0.8, r]), 0.05, 0x5a3a2c, 0.);
        for y in [0.2, 0.66] {
            b.rod(Mat::PAINT, on(at, floor, turn(i), [y, r]), on(at, floor, turn(i + 1.), [y, r]), 0.022, 0xe8e6de, 0.);
        }
        for k in 1..5 {
            let t = turn(i + f64::from(k) / 5.);
            b.rod(Mat::PAINT, on(at, floor, t, [0.2, r]), on(at, floor, t, [0.66, r]), 0.014, 0xe8e6de, 0.);
        }
    }
}
/// A flat board on the wall, from `low` up.
fn opening(b: &Batch, at: [f64; 2], floor: f64, turn: f64, r: f64, [low, high]: [f64; 2], wide: f64, color: u32) {
    let p = on(at, floor, turn, [(low + high) / 2., r]);
    b.block(Mat::PAINT, p.x, p.y, p.z, wide, high - low, 0.3, color, turn);
}
pub(crate) fn water_towers(b: &Batch, ground: &dyn Fn(f64, f64) -> f64) {
    finish_materials(&b.kit);
    let brick = Wall::Brick;
    let [low, tall] = [BRICK_AT, CONCRETE_AT].map(|[x, z]| ground(x, z));
    let center = v3(BRICK_AT[0], low, BRICK_AT[1]);
    // The walk with its road passes on the east.
    let road = PI / 2.;
    ranged(b, center, "Water towers of Suwon", [0., 1400.], |b| {
        turned(b, brick.material(), BRICK_AT, low, &BRICK, 0xa04a36, 0.9);
        turned(b, brick.material(), BRICK_AT, low, &[[11.9, 3.58], [12.4, 3.58], [12.4, 3.2]], 0x8d4030, 0.9);
        lid(b, BRICK_AT, low, [12.3, 3.3], 0x5d5650);
        opening(b, BRICK_AT, low, road, 3.27, [0.9, 2.6], 0.95, 0xa98a52);
        opening(b, BRICK_AT, low, road + 1.2, 3.2, [4.2, 5.2], 0.5, 0x2a2422);
        turned(b, Mat::CEMENT, CONCRETE_AT, tall, &CONCRETE, 0x8a8378, 2.4);
        lid(b, CONCRETE_AT, tall, [19.6, 2.88], 0x6b675f);
        opening(b, CONCRETE_AT, tall, road, 3.44, [1.5, 2.6], 1., 0x24211f);
        opening(b, CONCRETE_AT, tall, road + 0.6, 2.78, [9., 10.], 0.55, 0x24211f);
        // Pale repairs.
        for (turn, y, wide) in [(0.5, 3.2, 1.1), (1.1, 5.6, 0.9), (1.9, 7.4, 1.2), (2.4, 11., 0.8), (4.2, 5., 1.3), (5.2, 8.2, 1.)] {
            let r = 3.7 - 0.087 * y;
            opening(b, CONCRETE_AT, tall, turn, r - 0.12, [y, y + 0.55], wide, 0xb7b2a7);
        }
    });
    ranged(b, center, "Railings of the water towers", [0., 160.], |b| {
        guard(b, BRICK_AT, low, 5.1);
        guard(b, CONCRETE_AT, tall, 5.1);
        // The hoop on the head.
        for i in 0..SIDES {
            let turn = |k: usize| 2. * PI * k as f64 / SIDES as f64;
            b.rod(Mat::PAINT, on(CONCRETE_AT, tall, turn(i), [20.2, 2.75]), on(CONCRETE_AT, tall, turn(i + 1), [20.2, 2.75]), 0.03, 0x4f8fa0, 0.);
            if i % 2 == 0 {
                b.rod(Mat::PAINT, on(CONCRETE_AT, tall, turn(i), [19.6, 2.75]), on(CONCRETE_AT, tall, turn(i), [20.2, 2.75]), 0.03, 0x4f8fa0, 0.);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::cityscape::TILE;

    /// 두 급수탑이 함께 그려지는 칸에 들고, 벽의 면은 밖을 본다.
    #[test]
    fn the_water_towers_stand_in_their_tile_and_face_outwards() {
        for [x, z] in [BRICK_AT, CONCRETE_AT] {
            assert_eq!((js::floor(x / TILE) as i32, js::floor(z / TILE) as i32), WATER_TOWERS);
        }
        let at = |turn: f64, y: f64| on([0., 0.], 0., turn, [y, 1.]);
        let (a, b, c) = (at(0., 0.), at(0.1, 0.), at(0.1, 1.));
        let (u, v) = (*b.clone().sub(a), *c.clone().sub(a));
        assert!(u.x * v.y - u.y * v.x > 0.);
    }
}
