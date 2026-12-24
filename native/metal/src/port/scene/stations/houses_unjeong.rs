//! src/scene/stations/houses-unjeong.ts
use super::house_parts::*;
use super::houses_plaza::{doors, drum};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::signs::Signs;

// Fronts of the Gyeongui stations between Haengsin and Geumchon: Haengsin,
// Tanhyeon, Yadang, Unjeong, Geumneung and Geumchon. Forms follow the
// photographs in docs/seoul-station-survey.md. Widths, heights and depths are
// estimates read off doors and storeys.
const BLUE: u32 = 0x2357a5;
const GREEN: u32 = 0x2f7f73;
const MULLION: u32 = 0xd9dfdd;
// Glass band with upright bars.
fn ribbon(s: &impl Plan, u: f64, v: f64, along: f64, lo: f64, hi: f64, pitch: f64, color: u32) {
    s.box_(Mat::PAINT, u, v, (lo + hi) / 2., along, 0.1, hi - lo, color);
    let n = js::round(along / pitch);
    for i in js::range_to(0., n) {
        s.box_(Mat::STEEL, u - along / 2. + along * i / n, v + 0.08, (lo + hi) / 2., 0.08, 0.08, hi - lo, MULLION);
    }
}
// Covered escalator that drops from `top` at u=a to the ground at u=b.
fn chute(s: &Site, a: f64, b: f64, v: f64, deep: f64, top: f64, glass: u32, roof: u32) {
    let high = 3.6;
    let lo = v - deep / 2.;
    let hi = v + deep / 2.;
    for q in [lo, hi] {
        s.quad(glass, &[[a, q, top], [b, q, -0.3], [b, q, high - 0.6], [a, q, top + high]]);
        for i in js::range_to(0., 6.) {
            let u = a + (b - a) * i / 6.;
            let y = top * (1. - i / 6.);
            s.rod([u, q, y - 0.2], [u, q, y + high - 0.6 * i / 6.], 0.06, MULLION);
        }
    }
    s.quad(roof, &[[a, lo - 0.3, top + high], [b, lo - 0.3, high - 0.6], [b, hi + 0.3, high - 0.6], [a, hi + 0.3, top + high]]);
    s.quad(roof, &[[a, lo, top], [b, lo, -0.2], [b, hi, -0.2], [a, hi, top]]);
}
fn flight(s: &Site, u: f64, v: f64, along: f64, top: f64, run: f64) {
    let n = js::round(top / 0.32);
    for i in js::range(0., n) {
        let y = top * (1. - i / n);
        s.box_(
            Mat::BASE,
            u,
            v + run * (i + 0.5) / n,
            y / 2. - 0.4,
            along,
            run / n + 0.02,
            y + 0.8,
            if i % 2. != 0. { 0xaea48f } else { 0xbdb39d },
        );
    }
}
/// Unjeong: a white arched shell above broad steps, a thick hoop beside it.
pub fn unjeong(s: &Site, labels: &Signs) {
    let front = 7.;
    let floor = 6.6;
    let half = 19.;
    let crown = 15.4;
    let n = 16.;
    let arc = |k: f64| {
        let t = 2. * k / n - 1.;
        [half * t, floor + 1.6 + (crown - floor - 1.6) * (1. - t * t)]
    };
    for [o, along] in [[-1., 30.], [1., 26.]] {
        let u = o * (half + along / 2. - 1.);
        s.box_(Mat::BASE, u, -1., floor + 2.4, along, 11., 6., WHITE);
        ribbon(s, u, front - 2.44, along - 1., floor + 1.2, floor + 3.7, 1.9, GREEN);
        s.box_(Mat::BASE, u, -1., floor + 5.5, along + 0.4, 11.6, 0.3, PALE);
        for i in js::range(0., 4.) {
            s.box_(Mat::BASE, u + along * ((i + 0.5) / 4. - 0.5), front - 3.4, floor / 2. - 0.3, 1., 1., floor + 1., 0xc9ccca);
        }
        s.box_(Mat::BASE, u, -3.4, floor / 2. - 0.6, along, 5., floor, 0x767c7b);
    }
    for k in js::range(0., n) {
        let [u, y] = arc(k);
        let [w, h] = arc(k + 1.);
        s.quad(if k % 2. != 0. { 0xe6e9e8 } else { 0xdde2e2 }, &[[u, -6., y], [w, -6., h], [w, front + 3.6, h], [u, front + 3.6, y]]);
        s.quad(0xc9cecd, &[[u, -6., y - 0.5], [w, -6., h - 0.5], [w, front + 3.6, h - 0.5], [u, front + 3.6, y - 0.5]]);
        s.quad(0xf0f2f1, &[[u, front + 3.6, y - 0.5], [w, front + 3.6, h - 0.5], [w, front + 3.6, h], [u, front + 3.6, y]]);
        // Glass behind the deep eaves.
        s.quad(0x4c8a7c, &[[u, front, floor], [w, front, floor], [w, front, h - 0.5], [u, front, y - 0.5]]);
        s.rod([u, front + 0.08, floor], [u, front + 0.08, y - 0.5], 0.05, MULLION);
        s.rod([u, front + 0.2, y - 0.7], [u, front + 3.5, y - 0.6], 0.06, 0x8f9a92);
    }
    for y in [floor + 3., floor + 5.4] {
        s.box_(Mat::STEEL, 0., front + 0.08, y, 2. * half * js::sqrt(1. - (y - floor - 1.) / (crown - floor)), 0.08, 0.09, MULLION);
    }
    // The hoop comes down to the ground on the left.
    let hoop = [[-half - 3.4, -0.4], [-half - 3.6, floor + 3.], [-half - 1., floor + 7.], [-half + 6., floor + 9.4], [-3., crown + 0.5]];
    for i in js::range(1., hoop.len() as f64) {
        let [u, y] = hoop[(i - 1.) as usize];
        let [w, h] = hoop[(i) as usize];
        s.quad(0xeff1f0, &[[u, -5., y], [u, front + 2.4, y], [w, front + 2.4, h], [w, -5., h]]);
        s.quad(0xd5d9d8, &[[u + 1.6, front + 2.4, y - 0.8], [u, front + 2.4, y], [w, front + 2.4, h], [w + 1.2, front + 2.4, h - 1.6]]);
    }
    s.box_(Mat::RUBBER, 0., front + 0.1, floor + 1.5, 11., 0.12, 3., 0x26343a);
    s.box_(Mat::PAINT, 0., front + 0.9, floor + 3.3, 12., 0.14, 0.6, BLUE);
    s.box_(Mat::BASE, 0., front + 2.6, floor / 2. - 0.4, 30., 5.6, floor + 0.8, 0xb0a78f);
    flight(s, -4., front + 5.4, 15., floor, 12.5);
    for u in [-11.7, 3.7] {
        s.quad(0xd6d2c4, &[[u, front + 5.4, floor + 1.], [u, front + 18., 1.], [u, front + 18., -0.5], [u, front + 5.4, -0.5]]);
    }
    // Escalators under a sloping white roof beside the steps.
    let a = front + 4.;
    let b = front + 17.;
    for u in [4.6, 10.4] {
        s.quad(0x9fc2b8, &[[u, a, floor], [u, b, -0.2], [u, b, 3.3], [u, a, floor + 3.7]]);
        for i in js::range_to(0., 6.) {
            s.rod([u, a + (b - a) * i / 6., floor * (1. - i / 6.)], [u, a + (b - a) * i / 6., floor * (1. - i / 6.) + 3.5], 0.06, MULLION);
        }
    }
    s.quad(0xe9ecea, &[[4.2, a, floor + 3.8], [4.2, b, 3.4], [10.8, b, 3.4], [10.8, a, floor + 3.8]]);
    s.box_(Mat::BASE, 7.5, b + 1.6, 3.4, 6.8, 3.4, 0.4, WHITE);
    s.box_(Mat::PAINT, 7.5, b + 3.34, 3.4, 6.6, 0.08, 0.7, BLUE);
    for u in [4.6, 10.4] {
        s.box_(Mat::BASE, u, b + 2.9, 1.5, 0.4, 0.4, 3.8, WHITE);
    }
    s.sign(labels.exterior, 0., front + 2.4, crown + 1.35, 13., 2.6);
}
/// Yadang: a long white upper storey over open columns, stairs at one end.
pub fn yadang(s: &Site, labels: &Signs) {
    let front = 6.;
    s.box_(Mat::BASE, 6., 0., 8.9, 46., 2. * front, 6.6, 0xe4e8e8);
    joints(s, 6., front + 0.02, 46., 5.6, 12.2, 1.1);
    s.box_(Mat::BASE, -19.5, 0.8, 8.2, 7., 2. * front + 1.6, 5.4, 0xdde2e3);
    ribbon(s, 1., front + 0.05, 22., 7.7, 10.5, 1.6, GREEN);
    ribbon(s, 24., front + 0.05, 9., 7.7, 10.8, 1.5, GREEN);
    s.box_(Mat::BASE, 24., 0., 12.6, 10., 2. * front + 0.6, 0.8, WHITE);
    // Deck roof over the platform side, on grey columns.
    s.box_(Mat::BASE, 4., front + 1.6, 5.4, 50., 4., 0.35, 0x8b9292);
    ribbon(s, 5., front - 0.4, 34., 4., 5.2, 2.2, GREEN);
    for u in js::through(-17., 28., 5.) {
        s.box_(Mat::BASE, u, front - 0.8, 2.4, 0.9, 0.9, 6., 0x9ea4a4);
    }
    s.box_(Mat::BASE, 4., -2., 2.4, 48., 7., 5.6, 0x5d6769);
    for u in js::upto(-18., 30., 1.1) {
        s.box_(Mat::BASE, u, front + 4.4, 0.7, 0.95, 0.12, 1.4, if u % 2. != 0. { 0x8a6b45 } else { 0x967650 });
    }
    chute(s, -21., -33., front - 1., 6., 5.6, 0x79aea4, 0xdfe5e6);
    s.box_(Mat::BASE, -35., front - 1., 3.1, 4., 7.4, 0.4, WHITE);
    s.box_(Mat::PAINT, -35., front + 2.76, 3.1, 3.9, 0.08, 0.6, BLUE);
    // Towards the platform: panels, a band of glass, and a lift tower of teal
    // glass in a blue grid beside the end block (#18935).
    let back = -front;
    joints(s, 6., back - 0.02, 46., 5.6, 12.2, 1.1);
    joints(s, -19.5, back - 0.02, 7., 5.5, 10.9, 1.1);
    for i in js::range(0., 16.) {
        s.box_(Mat::BASE, -15.5 + i * 2.9, back - 0.015, 8.9, 0.035, 0.03, 6.6, 0xa9adad);
    }
    ribbon(s, 6., back - 0.05, 38., 8.2, 10.6, 1.6, GREEN);
    for i in js::range_to(0., 24.) {
        s.box_(Mat::STEEL, 6. + (i / 24. - 0.5) * 38., back - 0.13, 9.4, 0.08, 0.08, 2.4, MULLION);
    }
    let (tower, glass) = (-20.5, 0x2f9c94);
    s.box_(Mat::PAINT, tower, back - 0.6, 7., 4.4, 3.4, 14.6, glass);
    s.box_(Mat::BASE, tower, back - 0.6, 14.45, 4.7, 3.7, 0.3, 0xdde2e3);
    for v in [back - 2.32, back + 1.12] {
        for u in js::range_to(0., 4.) {
            s.box_(Mat::STEEL, tower + (u / 4. - 0.5) * 4.4, v, 7., 0.09, 0.09, 14.6, 0x2f6f96);
        }
        for y in js::upto(1.2, 14.2, 1.3) {
            s.box_(Mat::STEEL, tower, v, y, 4.4, 0.08, 0.08, 0x2f6f96);
        }
    }
    for u in [tower - 2.22, tower + 2.22] {
        for y in js::upto(1.2, 14.2, 1.3) {
            s.box_(Mat::STEEL, u, back - 0.6, y, 0.08, 3.4, 0.08, 0x2f6f96);
        }
    }
    for u in [-3., 0., 3.] {
        s.box_(Mat::STEEL, u, front - 0.4, 12.6, 0.08, 0.08, 0.9, 0x7e8486);
    }
    s.sign(labels.exterior, 0., front - 0.2, 13.8, 15., 3.);
}
/// Tanhyeon: grey angular volumes and slanting stairs above a stone wall. The
/// tower stands at the north end, where the footbridge leaves (#20631).
pub fn tanhyeon(site: &Site, labels: &Signs) {
    let s = &FromSquare(site);
    let front = 6.;
    let grey = 0xb3b8ba;
    s.box_(Mat::BASE, 2., -0.4, 8., 26., 2. * front - 0.8, 7.4, grey);
    joints(s, 2., front - 0.38, 26., 4.6, 11.4, 1.1);
    s.box_(Mat::BASE, 2., -0.4, 1.8, 26., 2. * front - 3., 5.2, 0x6f7678);
    for i in js::range(0., 4.) {
        s.box_(Mat::PAINT, -5. + 4.6 * i, front - 0.36, 9., 3., 0.1, 1.5, 0x3d4f55);
    }
    s.box_(Mat::PAINT, -8., front - 0.36, 8.4, 1.2, 0.1, 5., 0x33464c);
    // Left block tapers towards its end under a leaning roof.
    s.quad(0xc3c8c9, &[[-11., front, 4.6], [-31., front, 5.8], [-31., front, 9.], [-11., front, 11.7]]);
    s.quad(0x4a8078, &[[-12., front + 0.05, 6.4], [-30., front + 0.05, 6.9], [-30., front + 0.05, 8.3], [-12., front + 0.05, 9.2]]);
    for i in js::range_to(0., 11.) {
        s.rod(
            [-12. - 18. * i / 11., front + 0.1, 6.4 + 0.5 * i / 11.],
            [-12. - 18. * i / 11., front + 0.1, 9.2 - 0.9 * i / 11.],
            0.05,
            MULLION,
        );
    }
    s.quad(0xa4aaac, &[[-11., front + 0.4, 11.8], [-32., front + 0.4, 9.1], [-32., -front, 9.1], [-11., -front, 11.8]]);
    s.quad(0x868d8f, &[[-31., front, 5.8], [-31., -front, 5.8], [-31., -front, 9.], [-31., front, 9.]]);
    s.box_(Mat::BASE, -21., -1., 2.6, 20., 8., 5.2, 0x7d8486);
    // Pale tower beside the flight up to the footbridge.
    s.box_(Mat::BASE, 18.5, 0., 7., 8., 2. * front, 15., 0xd6dadb);
    joints(s, 18.5, front + 0.02, 8., 0.8, 14.2, 1.2);
    for u in [16.6, 19.4] {
        s.box_(Mat::PAINT, u, front + 0.04, 11.4, 1.3, 0.08, 1.6, 0x3d4f55);
    }
    s.quad(0xd2d6d6, &[[15., front + 2.6, 10.4], [2., front + 2.6, 4.4], [2., front + 2.6, 5.6], [15., front + 2.6, 11.8]]);
    s.quad(0x9da4a5, &[[15., front, 10.4], [2., front, 4.4], [2., front + 2.6, 4.4], [15., front + 2.6, 10.4]]);
    s.quad(0xc6cbcc, &[[15., front, 13.6], [2., front, 7.6], [2., front + 2.8, 7.6], [15., front + 2.8, 13.6]]);
    for i in js::range(0., 5.) {
        s.rod([3. + 2.8 * i, front + 2.6, 5.9 + 1.25 * i], [3. + 2.8 * i, front + 2.6, 8. + 1.25 * i], 0.07, 0x8f9698);
    }
    // Turquoise lattice cube over the tower.
    for i in js::range_to(0., 4.) {
        for v in [-5., 1.] {
            s.rod([14. + 4. * i, v, 13.8], [14. + 4. * i, v, 19.5], 0.08, 0x86cfcf);
            if i != 0. {
                s.rod([10. + 4. * i, v, 14. + (i % 2.) * 5.4], [14. + 4. * i, v, 19.4 - (i % 2.) * 5.4], 0.05, 0x86cfcf);
            }
        }
    }
    for y in [14., 16.7, 19.5] {
        for v in [-5., 1.] {
            s.rod([14., v, y], [30., v, y], 0.07, 0x86cfcf);
        }
    }
    for i in js::range_to(0., 4.) {
        s.rod([14. + 4. * i, -5., 19.5], [14. + 4. * i, 1., 19.5], 0.06, 0x86cfcf);
    }
    s.box_(Mat::RUBBER, 4., front + 0.3, 1.6, 7., 0.4, 3.2, 0x2f3a3d);
    s.box_(Mat::PAINT, 4., front + 0.9, 3.6, 8., 0.9, 0.6, BLUE);
    site.sign(labels.exterior, -18.5, front + 0.3, 15., 10., 2.);
}
/// Geumneung: leaning white struts either side of a raised glass hall.
pub fn geumneung(s: &Site, labels: &Signs) {
    let front = 6.;
    let frame = 0xd9dbd8;
    s.box_(Mat::BASE, 0., -1., 8.4, 64., 2. * front - 2., 5.4, 0xbfc4c3);
    ribbon(s, -4., front - 0.94, 38., 6.8, 10.4, 2.1, 0x5d777b);
    s.box_(Mat::BASE, 0., -2., 2.6, 52., 7., 6.4, 0x6e7675);
    s.box_(Mat::BASE, 22., front - 1., 9.6, 20., 1.6, 4., 0xb9bab4);
    // Roof with a raised beak on the left.
    s.quad(frame, &[[-34., front + 1.6, 13.4], [-10., front + 1.6, 11.6], [-10., -front, 11.6], [-34., -front, 13.4]]);
    s.quad(0xb8bcba, &[[-34., front + 1.6, 12.7], [-10., front + 1.6, 10.9], [-10., front + 1.6, 11.6], [-34., front + 1.6, 13.4]]);
    s.quad(0xb3b9b8, &[[-24., front, 13.6], [-9., front, 11.8], [-9., -3., 14.], [-24., -3., 15.2]]);
    s.box_(Mat::BASE, 11., 0., 11.4, 43., 2. * front + 1., 0.5, frame);
    // Stair boxes run down outwards as broad diagonals.
    for [a, b] in [[-14., -36.], [16., 34.]] {
        s.quad(frame, &[[a, front + 3., 9.6], [b, front + 3., 1.4], [b, front + 3., -0.3], [a, front + 3., 8.]]);
        s.quad(0xa9aeac, &[[a, front, 9.6], [b, front, 1.4], [b, front + 3., 1.4], [a, front + 3., 9.6]]);
        s.quad(0x8b9190, &[[a, front, 8.], [b, front, -0.3], [b, front + 3., -0.3], [a, front + 3., 8.]]);
        s.quad(0x77918f, &[[a, front + 2.9, 9.6], [b, front + 2.9, 1.4], [b, front + 2.9, 4.], [a, front + 2.9, 12.]]);
        s.quad(frame, &[[a, front - 0.4, 12.4], [b, front - 0.4, 4.4], [b, front + 3.4, 4.4], [a, front + 3.4, 12.4]]);
    }
    for u in [-20., -7., 7., 20.] {
        s.quad(frame, &[[u - 1., front + 0.5, -0.4], [u + 0.6, front + 0.5, -0.4], [u + 2.2, front + 0.5, 6.], [u, front + 0.5, 6.]]);
        s.box_(Mat::BASE, u, front - 1., 2.8, 1.3, 1.3, 6.4, 0xc6c9c6);
    }
    s.box_(Mat::RUBBER, 0., front + 0.1, 1.7, 9., 0.12, 3.4, 0x2f3a3d);
    s.box_(Mat::BASE, 0., front + 1.7, 3.8, 11., 3.6, 0.35, frame);
    s.box_(Mat::PAINT, 0., front + 3.54, 3.8, 9., 0.08, 0.6, BLUE);
    s.sign(labels.exterior, 4., front + 0.7, 13.2, 12.6, 2.52);
}
/// Haengsin: stone blocks round a glazed drum, two signs on the roof
/// (#19026, #38550). The places along the front follow the outline of the
/// building on the map: the way in at the east end, the drum near the middle.
pub fn haengsin(site: &Site, labels: &Signs) {
    let s = &FromSquare(site);
    let front = 8.;
    let stone = 0xd8cdbd;
    let glass = 0x4f676a;
    // The stone block between the way in and the drum.
    s.box_(Mat::BASE, -6.5, 0., 6.6, 25., 2. * front, 14.6, stone);
    joints(s, -6.5, front + 0.02, 25., 0.4, 13.6, 1.1);
    s.box_(Mat::BASE, -6.5, 0., 13.95, 25.6, 2. * front + 0.6, 0.4, 0xe6dfd2);
    for [u, w, y, h] in [[-13.5, 8., 9.4, 3.], [-3., 4., 10.4, 1.], [-3., 4., 8.4, 0.8], [-13.5, 7., 3.6, 2.4], [-3., 6., 3.2, 1.6]] {
        ribbon(s, u, front + 0.05, w, y - h / 2., y + h / 2., 1.4, glass);
    }
    // The drum stands out from the front, with an open ring above.
    let (axis, out) = (6., front + 0.6);
    let round = |r: f64, lo: f64, hi: f64, color: u32| drum(s, axis, out, r, -PI * 0.62, PI * 0.62, lo, hi, 14., &|_| color, r);
    round(4.2, -0.4, 3., stone);
    round(4., 3., 11.8, 0x56787a);
    round(4.3, 11.8, 12.8, stone);
    round(4.6, 14.4, 15.2, 0xe6dfd2);
    for i in js::range(0., 7.) {
        let t = -PI * 0.55 + i * PI * 1.1 / 6.;
        let p = [axis + 4.05 * js::sin(t), out + 4.05 * js::cos(t), 3.];
        s.rod(p, [p[0], p[1], 14.4], 0.08, MULLION);
    }
    // A dark louvred shaft, then a lower block with a window on each floor.
    s.box_(Mat::BASE, 11.5, 0., 6.7, 5., 2. * front + 0.4, 14.8, 0x6f7472);
    for y in js::upto(1.2, 13.6, 0.8) {
        s.box_(Mat::BASE, 11.5, front + 0.24, y, 5., 0.08, 0.12, 0x5a5f5e);
    }
    s.box_(Mat::BASE, 22., 0., 5.4, 16., 2. * front, 12.2, stone);
    joints(s, 22., front + 0.02, 16., 0.4, 11.2, 1.1);
    s.box_(Mat::BASE, 22., 0., 11.6, 16.5, 2. * front + 0.5, 0.35, 0xe6dfd2);
    for y in [3.4, 8.2] {
        ribbon(s, 21., front + 0.05, 10., y - 1.2, y + 1.2, 1.4, glass);
    }
    // Leaning glass hall and low entrance on the left.
    s.quad(0x6b8e8b, &[[-19., front - 1., 0.], [-31., front - 1., 0.], [-33., front - 1., 16.4], [-19., front - 1., 12.6]]);
    for i in js::range_to(0., 5.) {
        s.rod([-19. - 2.4 * i, front - 0.9, 0.], [-19. - 2.8 * i, front - 0.9, 12.6 + 0.76 * i], 0.09, 0xe3e6e2);
    }
    for y in [4., 8., 12.] {
        s.rod([-19., front - 0.88, y], [-31. - y / 8.2, front - 0.88, y + 0.4], 0.08, 0xe3e6e2);
    }
    s.quad(0xbec3c1, &[[-18., front + 3., 12.8], [-34.5, front + 3., 17.2], [-34.5, -front, 17.2], [-18., -front, 12.8]]);
    s.box_(Mat::BASE, -25., -2., 6., 12., 10., 12., 0xc9c3b6);
    s.box_(Mat::BASE, -25., front + 2.6, 4.4, 15., 8., 0.9, 0x9a8f80);
    for u in [-31.5, -25., -18.5] {
        s.box_(Mat::BASE, u, front + 6., 1.8, 0.9, 0.9, 4.6, stone);
    }
    s.box_(Mat::RUBBER, -25., front - 0.8, 1.9, 10., 0.14, 3.8, 0x2e3a3d);
    s.box_(Mat::PAINT, -25., front + 6.64, 4.4, 9., 0.08, 0.62, BLUE);
    for [u, v] in [[-14.5, front - 1.], [-1.5, front - 1.]] {
        s.box_(Mat::PAINT, u, v, 15.7, 6.8, 0.5, 2.4, 0x2f6cb8);
        site.sign(labels.exterior, -u, v + 0.27, 15.7, 12.2, 2.44);
    }
}
/// Geumchon: a white louvred hood against the viaduct over a wavy canopy.
pub fn geumchon(s: &Site, labels: &Signs) {
    let front = 4.;
    let cover = 0xdfe2e4;
    // The hood leans back and narrows towards its top.
    let foot = 8.4;
    let top = 20.6;
    let u = |y: f64| 26. - 7. * (y - foot) / (top - foot);
    let v = |y: f64| front + 1.6 - 3.4 * (y - foot) / (top - foot);
    let rows = 9.;
    for i in js::range(0., rows) {
        let y = foot + (top - foot) * i / rows;
        let h = foot + (top - foot) * (i + 1.) / rows;
        s.quad(if i % 2. != 0. { cover } else { 0xd5d9dc }, &[[-u(y), v(y), y], [u(y), v(y), y], [u(h), v(h), h], [-u(h), v(h), h]]);
        for o in [-1., 1.] {
            s.quad(0xc6cbce, &[[o * u(y), v(y), y], [o * u(y), -front, y], [o * u(h), -front, h], [o * u(h), v(h), h]]);
        }
    }
    for i in js::range(1., 11.) {
        let k = i / 11. * 2. - 1.;
        s.rod([k * u(foot), v(foot) + 0.05, foot], [k * u(top), v(top) + 0.05, top], 0.05, 0xaab0b4);
    }
    s.quad(0xb9bfc2, &[[-19., v(top), top], [19., v(top), top], [19., -front, top], [-19., -front, top]]);
    for i in js::range_to(0., 12.) {
        s.rod([-18. + 3. * i, v(top) + 0.2, top], [-18. + 3. * i, v(top) - 0.6, top + 1.3], 0.07, 0xd4d8da);
    }
    s.rod([-18., v(top) - 0.6, top + 1.3], [18., v(top) - 0.6, top + 1.3], 0.08, 0xd4d8da);
    // Canopy that rises and falls four times along the front.
    let n = 32.;
    let wave = |k: f64| 6.9 + 0.75 * js::sin(k / n * 8. * PI);
    for k in js::range(0., n) {
        let a = -28. + 56. * k / n;
        let b = -28. + 56. * (k + 1.) / n;
        let y = wave(k);
        let h = wave(k + 1.);
        s.quad(0xb8bdc0, &[[a, front, y + 0.4], [b, front, h + 0.4], [b, front + 3.6, h], [a, front + 3.6, y]]);
        s.quad(0x8d9497, &[[a, front, y + 0.1], [b, front, h + 0.1], [b, front + 3.6, h - 0.3], [a, front + 3.6, y - 0.3]]);
        s.quad(0xe2e5e6, &[[a, front + 3.6, y - 0.3], [b, front + 3.6, h - 0.3], [b, front + 3.6, h], [a, front + 3.6, y]]);
    }
    s.box_(Mat::BASE, 0., 0., 7.9, 54., 2. * front, 1.2, 0xc4c9cb);
    for k in [-24., -12., -3., 8.] {
        s.box_(Mat::BASE, k, front - 1.2, 3.4, 3., 2.4, 8., 0xcfd3d4);
        s.box_(Mat::BASE, k, front - 1.2, -0.1, 3.1, 2.5, 0.9, 0x8b8f90);
    }
    glazed(s, 16., front - 0.4, 12.6, 0., 7.2, 1.6, 0x4b5e64);
    s.box_(Mat::BASE, 24., front - 1.2, 3.4, 3.4, 2.4, 8., 0xcfd3d4);
    doors(s, 16., front - 0.2, 7., 2.8, 4.);
    s.box_(Mat::PAINT, 16., front + 0.1, 3.2, 9., 0.14, 0.6, BLUE);
    let y = 14.4;
    s.box_(Mat::PAINT, 0., v(y) + 0.4, y, 9.6, 0.9, 3.2, 0x2f6cb8);
    s.sign(labels.exterior, 0., v(y) + 0.87, y, 16.4, 3.28);
}
