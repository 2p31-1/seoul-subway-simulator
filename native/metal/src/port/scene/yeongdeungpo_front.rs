//! 영등포역 앞 백화점 건물의 광장 쪽 정면.
//!
//! After photographs of the front from the plaza and from above it (19253,
//! 19643 and 26983 of the ledger): pale stone, a lower block on the left, a
//! glass slot, and a higher block with a rounded corner on the Sindorim side.
//! The place and the length are those the model had; the division of the front,
//! the heights and the pitch of the windows are read off the photographs.
use super::geometry::{Batch, HALF, WHITE};
use super::stations::street_face::cut_letters;
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, Material, Side, mat};

const STONE: u32 = 0xe3dfd5;
const JOINT: u32 = 0xc9c4b8;
const PANE: u32 = 0x6f8f99;
const FRAME: u32 = 0x9aa5a8;
/// Along the front, metres of the plan: the Singil end, the slot, and the far end.
const LEFT: f64 = -78.;
const SLOT: [f64; 2] = [-27., -12.];
const RIGHT: f64 = 44.;
/// Radius of the corner.
const ROUND: f64 = 10.;
/// The wall towards the plaza, and the back of the block.
const WALL: f64 = 51.5;
const BACK: f64 = 18.5;
const FOOT: f64 = 7.9;
const TOPS: [f64; 2] = [36.9, 42.6];
/// Bands of glass: the lowest pane, their pitch and height.
const FIRST: f64 = 12.2;
const STEP: f64 = 5.9;
const BAND: f64 = 2.7;

/// `at` and `x` turn the plan of the station into places of the line.
pub fn front(b: &Batch, at: &dyn Fn(f64) -> f64, x: &dyn Fn(f64) -> f64, dir: f64) {
    let make = |name: &str, roughness: f64, metalness: f64| {
        let key = mat(name);
        if !b.kit.has(key) {
            b.kit.set(name, Material { roughness, metalness, side: Side::Double, ..Material::standard() });
        }
        key
    };
    let stone = make("yeongdeungpo-stone", 0.72, 0.);
    let glass = make("yeongdeungpo-glass", 0.16, 0.2);
    // Between limits along the front, out of it and upwards.
    let block = |key: Mat, [t, end]: [f64; 2], [q, out]: [f64; 2], [low, high]: [f64; 2], color: u32| {
        b.box_(key, at((t + end) / 2.), x((q + out) / 2.), (low + high) / 2., out - q, high - low, end - t, color);
    };
    let p = |t: f64, q: f64, y: f64| -> Vector3 { b.coord(at(t), x(q), y) };

    // The two blocks. The corner is cut out of the right one.
    block(stone, [LEFT, SLOT[0]], [BACK, WALL], [FOOT, TOPS[0]], STONE);
    block(stone, [SLOT[1], RIGHT - ROUND], [BACK, WALL], [FOOT, TOPS[1]], STONE);
    block(stone, [RIGHT - ROUND, RIGHT], [BACK, WALL - ROUND], [FOOT, TOPS[1]], STONE);
    let parts = 12.;
    let bend = |k: f64, grow: f64| {
        let turn = HALF * k / parts;
        [RIGHT - ROUND + (ROUND + grow) * js::sin(turn), WALL - ROUND + (ROUND + grow) * js::cos(turn)]
    };
    for k in js::range(0., parts) {
        let ([t, q], [u, r]) = (bend(k, 0.), bend(k + 1., 0.));
        b.quad(stone, p(t, q, FOOT), p(u, r, FOOT), p(u, r, TOPS[1]), p(t, q, TOPS[1]), STONE, 4.);
        for y in [FOOT, TOPS[1]] {
            let middle = p(RIGHT - ROUND, WALL - ROUND, y);
            b.quad(stone, middle, p(t, q, y), p(u, r, y), middle, STONE, 4.);
        }
    }
    // Courses of the stone, 1.3 m high.
    for y in js::upto(FOOT + 1.3, TOPS[1] - 0.3, 1.3) {
        if y < TOPS[0] - 0.3 {
            block(Mat::PAINT, [LEFT, SLOT[0]], [WALL, WALL + 0.012], [y, y + 0.03], JOINT);
        }
        block(Mat::PAINT, [SLOT[1], RIGHT - ROUND], [WALL, WALL + 0.012], [y, y + 0.03], JOINT);
        for k in js::range(0., parts) {
            let ([t, q], [u, r]) = (bend(k, 0.012), bend(k + 1., 0.012));
            b.quad(stone, p(t, q, y), p(u, r, y), p(u, r, y + 0.03), p(t, q, y + 0.03), JOINT, 4.);
        }
    }

    // The slot between the blocks, glass from the ground floor to the roof.
    let slot = [SLOT[0], SLOT[1]];
    block(glass, slot, [BACK, WALL - 0.9], [FOOT - 2., TOPS[1] - 1.2], PANE);
    for t in js::through(slot[0], slot[1], 2.5) {
        block(Mat::BASE, [t - 0.05, t + 0.05], [WALL - 0.92, WALL - 0.75], [FOOT - 2., TOPS[1] - 1.2], FRAME);
    }
    for y in js::upto(FOOT, TOPS[1] - 1.2, 2.) {
        block(Mat::BASE, slot, [WALL - 0.92, WALL - 0.78], [y - 0.05, y + 0.05], FRAME);
    }

    // Bands of glass that stand a little out of the stone.
    let band = |[t, end]: [f64; 2], low: f64| {
        block(glass, [t, end], [WALL - 0.2, WALL + 0.75], [low, low + BAND], PANE);
        for y in [low, low + BAND * 0.62, low + BAND] {
            block(Mat::BASE, [t, end], [WALL + 0.7, WALL + 0.81], [y - 0.06, y + 0.06], FRAME);
        }
        let n = js::ceil((end - t) / 2.1);
        for k in js::range_to(0., n) {
            let u = t + (end - t) * k / n;
            block(Mat::BASE, [u - 0.045, u + 0.045], [WALL + 0.7, WALL + 0.83], [low, low + BAND], FRAME);
        }
    };
    // Tall slits between the bands, one storey high.
    let slit = |t: f64, low: f64| block(Mat::BASE, [t - 0.42, t + 0.42], [WALL, WALL + 0.14], [low, low + 2.9], 0x4c6268);
    for i in js::range(0., 5.) {
        let low = FIRST + i * STEP;
        if i < 4. {
            band([LEFT + 0.6, LEFT + 27.], low);
        }
        band([SLOT[1] + 1.2, RIGHT - 19.], low);
        let odd = i % 2.;
        for k in js::range(0., 4.) {
            if low + 2.9 < TOPS[0] {
                slit(LEFT + 30.5 + k * 5.2 + odd * 2.4, low - 1.4);
            }
        }
        for t in [RIGHT - 16., RIGHT - 12.4 + odd * 1.4] {
            slit(t, low - 1.4);
        }
    }
    // The band of the top floor of the left block runs on to the slot.
    band([SLOT[0] - 16., SLOT[0] - 0.4], FIRST + 3. * STEP);
    // A window round the corner under the roof.
    for k in js::range(3., 9.) {
        let ([t, q], [u, r]) = (bend(k, 0.04), bend(k + 1., 0.04));
        let low = FIRST + 4. * STEP - 0.4;
        b.quad(glass, p(t, q, low), p(u, r, low), p(u, r, low + 3.1), p(t, q, low + 3.1), PANE, 4.);
    }

    // A screen of metal mesh with a blank picture before the right block.
    let (t, y) = ([SLOT[1] + 3.6, SLOT[1] + 19.], [FIRST + 7., FIRST + 22.4]);
    block(Mat::BASE, t, [WALL + 0.9, WALL + 1.25], y, 0x8d8b84);
    block(Mat::PAINT, [t[0] + 3., t[1] - 3.], [WALL + 1.25, WALL + 1.4], [y[0] + 2.2, y[1] - 2.2], 0xdfe3e2);

    // Glass over the whole Singil end, and a slot in the far one.
    block(glass, [LEFT - 0.5, LEFT], [BACK + 2., WALL - 1.5], [FOOT, TOPS[0] - 1.], PANE);
    block(glass, [RIGHT, RIGHT + 0.3], [BACK + 6., BACK + 14.], [FOOT, TOPS[1] - 1.], PANE);
    for q in js::through(BACK + 2., WALL - 1.5, 2.45) {
        block(Mat::BASE, [LEFT - 0.62, LEFT - 0.5], [q - 0.05, q + 0.05], [FOOT, TOPS[0] - 1.], FRAME);
    }
    for y in js::upto(FOOT, TOPS[0] - 1., 2.) {
        block(Mat::BASE, [LEFT - 0.62, LEFT - 0.5], [BACK + 2., WALL - 1.5], [y - 0.05, y + 0.05], FRAME);
        block(Mat::BASE, [RIGHT + 0.3, RIGHT + 0.4], [BACK + 6., BACK + 14.], [y - 0.05, y + 0.05], FRAME);
    }

    // Blue letters over the topmost band.
    let name = cut_letters(b, "yeongdeungpo-front-name", [900., 220.], &[("영등포역", 0.36, 0.52, 0.18, 0x24468f), ("Yeongdeungpo Station", 0.82, 0.2, 0.02, 0x24468f)]);
    b.face(name, at(SLOT[1] + 16.), x(WALL + 0.06), TOPS[1] - 2.05, 15., 3.6, dir * HALF, WHITE, 0.);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_end_under_the_roofs() {
        assert!(FIRST + 3. * STEP + BAND < TOPS[0]);
        // The letters are 3.6 m high around 2.05 m under the edge.
        assert!(FIRST + 4. * STEP + BAND < TOPS[1] - 2.05 - 1.8);
        assert!(LEFT + 27. < SLOT[0] - 16.);
        assert!(SLOT[1] + 19. < RIGHT - ROUND);
    }
}
