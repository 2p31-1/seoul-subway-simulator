//! src/scene/stations/oksu-rooms.ts
use super::canopies::vendors;
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, WHITE};

// Rooms on the outer side of the two Gyeongui–Jungang platforms at Oksu,
// photographs 39939, 640, 47537, 47555 and 26566. The order is from the
// photographs, the distances from the middle of the station are estimates.
const ROOM: f64 = 46.;
const DRINKS: f64 = 51.2;
const SHOP: f64 = -43.;
/// True where a bench or board of the regular bays has to give way.
pub fn oksu_taken(o: f64) -> bool {
    (o > ROOM - 4.4 && o < DRINKS + 3.2) || js::abs(o - SHOP) < 8.4
}
/// s points from the track to the outer wall.
pub fn oksu_rooms(b: &Batch, st: &Platform, wall: f64, s: f64, f: f64) {
    let dir = b.course.dir;
    glass_room(b, st.d + dir * ROOM, wall - s * 1.75, f);
    vendors(b, st.d + dir * DRINKS, wall - s * 0.72, f, -s, &[0x5d646d, 0xe2dcb4], false);
    // Orange stripes frame the end of the grey machine.
    b.box_(
        Mat::PAINT,
        st.d + dir * DRINKS - 1.2,
        wall - s * 0.72,
        f + 0.93,
        0.36,
        1.8,
        0.02,
        0xe58a25,
    );
    store(b, st.d + dir * SHOP, wall - s * 1.32, s, f);
}
// Clear panes on a kerb rail under a deep band of grey slats.
fn glass_room(b: &Batch, d: f64, x: f64, f: f64) {
    let w = 2.7;
    let l = 5.6;
    let h = 2.36;
    for k in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + k * w / 2., f + h / 2., 0.03, h, l, 0xb4c6cb);
        b.box_(Mat::GLASS, d + k * l / 2., x - w / 4., f + h / 2., w / 2., h, 0.03, 0xb4c6cb);
        for i in js::range_to(0., 5.) {
            b.box_(Mat::STEEL, d + (i / 5. - 0.5) * l, x + k * w / 2., f + h / 2., 0.05, h, 0.05, 0xb7bcbd);
        }
        for i in js::range_to(0., 2.) {
            b.box_(Mat::STEEL, d + k * l / 2., x + (i / 2. - 0.5) * w, f + h / 2., 0.05, h, 0.05, 0xb7bcbd);
        }
        b.pipe(
            Mat::STEEL,
            d - l / 2. - 0.12,
            d + l / 2. + 0.12,
            x + k * (w / 2. + 0.12),
            f + 0.17,
            0.035,
            0xc3c7c7,
        );
    }
    b.box_(Mat::BASE, d, x, f + h + 0.31, w + 0.1, 0.62, l + 0.1, 0x6d7274);
    for j in js::range(0., 5.) {
        b.box_(Mat::STEEL, d, x, f + h + 0.06 + j * 0.13, w + 0.22, 0.07, l + 0.22, 0xa3a8aa);
    }
    b.box_(Mat::LAMP, d, x, f + h - 0.03, 0.2, 0.03, l - 1., 0xdce8f9);
    for k in [-1., 1.] {
        b.box_(Mat::PAINT, d + k * 1.1, x + 0.75, f + 0.44, 0.42, 0.07, 1.7, 0xa8703f);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 3.4, 6.6, 0., WHITE, -HALF);
}
// The shop front faces the train across the whole length.
fn store(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let w = 2.3;
    let l = 12.6;
    let h = 2.5;
    let front = x - s * w / 2.;
    b.box_(Mat::BASE, d, x + s * 0.04, f + (h + 0.62) / 2., w - 0.1, h + 0.62, l - 0.06, 0xd8d7d2);
    b.box_(Mat::LIGHT, d, front - s * 0.01, f + 1.62, 0.02, 1.56, l - 3.3, 0xb9a98f);
    let bays = 8.;
    let step = (l - 2.4) / bays;
    for i in js::range_to(0., bays) {
        b.box_(
            Mat::PAINT,
            d - l / 2. + 2.3 + i * step,
            front - s * 0.05,
            f + h / 2.,
            0.12,
            h,
            0.1,
            0xe07a28,
        );
    }
    for y in [0.06, 0.84, h - 0.05] {
        b.box_(Mat::PAINT, d + 1.15, front - s * 0.045, f + y, 0.1, 0.1, l - 2.4, 0xe07a28);
    }
    for i in js::range(0., bays) {
        let u = d - l / 2. + 2.3 + (i + 0.5) * step;
        b.box_(Mat::GLASS, u, front - s * 0.03, f + 1.67, 0.02, 1.56, step - 0.1, 0xa9bcb9);
        // Plain colour panels stand in for the food pictures under the glass.
        b.box_(
            Mat::PAINT,
            u,
            front - s * 0.03,
            f + 0.45,
            0.02,
            0.68,
            step - 0.12,
            [0xb5502c, 0xd48a3c, 0x8f3a28, 0xcf6a30][i as usize % 4],
        );
        for j in js::range(0., 3.) {
            b.box_(
                Mat::BASE,
                u,
                front - s * 0.018,
                f + 1.12 + 0.34 * j,
                0.012,
                0.17,
                step - 0.34,
                [0x8c4a35, 0x56774b, 0xb39a4a][(i + j) as usize % 3],
            );
        }
    }
    b.box_(Mat::PAINT, d - l / 2. + 1.12, front - s * 0.04, f + h / 2., 0.08, h, 2.1, 0xe4732a);
    b.box_(Mat::PAINT, d - l / 2. + 1.12, front - s * 0.085, f + 0.45, 0.012, 0.8, 1.95, 0x8dae52);
    b.box_(Mat::PAINT, d - l / 4., front - s * 0.09, f + h + 0.31, 0.2, 0.6, l / 2., 0xc63427);
    b.box_(Mat::LIGHT, d + l / 4., front - s * 0.09, f + h + 0.31, 0.2, 0.6, l / 2., 0xc4c6cf);
    b.box_(Mat::PAINT, d - l / 4., front - s * 0.2, f + h + 0.2, 0.02, 0.07, l / 2., 0xf0d9a4);
    b.face(Mat::SHADOW, d, x, f + 0.03, 3., 13.6, 0., WHITE, -HALF);
}
