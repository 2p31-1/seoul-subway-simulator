//! src/scene/stations/houses-mangu.ts
use super::house_parts::*;
use super::houses_plaza::doors;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::signs::Signs;

/// Mangu: a long white panelled block with a glass stair tower at its right.
/// Length and depth follow OSM; storeys and openings are read off photographs
/// in docs/seoul-station-survey.md.
pub fn mangu(s: &Site, labels: &Signs) {
    let front = 11.4;
    let wall = 0xe2e5e4;
    let glass = 0x5a7f86;
    let louvre = 0xb4babc;
    let blue = 0x2357a5;
    // The block, its left corner rounded off in five flat strips.
    s.box_(Mat::BASE, -7., 0., 6.1, 82., 2. * front, 13.4, wall);
    let r = 6.;
    let n = 5.;
    for i in js::range(0., n) {
        let at = |k: f64| [-48. - r * js::sin(k * PI / 2. / n), front - r + r * js::cos(k * PI / 2. / n)];
        let [a, b] = at(i + 1.);
        let [c, d] = at(i);
        s.quad(if i % 2. != 0. { 0xd9dddc } else { wall }, &[[a, b, -0.8], [c, d, -0.8], [c, d, 12.8], [a, b, 12.8]]);
    }
    s.box_(Mat::BASE, -51., -r / 2., 6.1, 6., 2. * front - r, 13.4, wall);
    joints(s, -7., front + 0.02, 82., 4.8, 12.6, 0.95);
    for u in js::upto(-46., 34., 4.) {
        s.box_(Mat::PAINT, u, front + 0.02, 8.7, 0.04, 0.04, 8., 0xb9bfbf);
    }
    s.box_(Mat::BASE, -10., 0., 12.95, 89., 2. * front + 0.5, 0.35, 0xc3c8c8);
    // Ribbon windows of the offices on the left half, one above the other.
    for y in [6.6, 10.2] {
        glazed(s, -29., front + 0.05, 26., y - 0.75, y + 0.75, 2.2, glass);
        s.box_(Mat::BASE, -29., front + 0.35, y - 0.95, 26.8, 0.7, 0.16, 0xcfd4d3);
    }
    // Louvred bays and small square windows towards the tower.
    for [u, w, y, h] in [[6., 8., 8.6, 5.], [21., 8., 9.8, 2.4], [21., 8., 6.4, 2.4]] {
        s.box_(Mat::BASE, u, front + 0.04, y, w, 0.1, h, louvre);
        for k in js::upto(y - h / 2. + 0.2, y + h / 2., 0.4) {
            s.box_(Mat::STEEL, u, front + 0.12, k, w, 0.08, 0.07, 0x8d9598);
        }
    }
    for i in js::range(0., 4.) {
        s.box_(Mat::PAINT, -10. + i * 2.6, front + 0.05, 10.3, 1.1, 0.1, 1.1, glass);
    }
    // Shops under a thin canopy along the whole front.
    s.box_(Mat::RUBBER, -7., front + 0.04, 1.6, 80., 0.1, 3.6, 0x3a4648);
    for i in js::range_to(0., 16.) {
        s.box_(Mat::BASE, -47. + 5. * i, front + 0.1, 1.6, 0.7, 0.24, 3.6, 0xc9cdcc);
    }
    s.box_(Mat::BASE, -7., front + 1.7, 3.9, 83., 3.5, 0.34, 0x6d8490);
    s.box_(Mat::PAINT, -7., front + 3.47, 3.9, 83., 0.06, 0.42, 0x3c6272);
    // Glass tower under a flat lid that oversails it.
    s.box_(Mat::BASE, 42.5, -1., 7.6, 16.4, 2. * front, 16.4, wall);
    glazed(s, 42.5, front + 0.05, 14.6, 4.6, 14.6, 1.8, 0x4f8791);
    s.box_(Mat::BASE, 42.5, 0.8, 16.1, 19., 2. * front + 3.4, 0.55, 0xcdd2d2);
    for u in [35., 50.] {
        s.box_(Mat::BASE, u, front + 1., 8., 0.5, 0.5, 16., 0xd4d8d8);
    }
    doors(s, 42.5, front + 0.1, 8., 3., 4.);
    s.box_(Mat::BASE, 42.5, front + 2.6, 4.1, 17.4, 5.2, 0.8, 0x31586b);
    s.box_(Mat::PAINT, 42.5, front + 5.24, 4.1, 17.4, 0.1, 0.9, blue);
    s.sign(labels.exit, 42.5, front + 5.31, 4.1, 3.6, 0.84);
    // Blue name board on the roof, over the middle.
    for u in [-7., 3.] {
        s.box_(Mat::STEEL, u, front - 2.2, 13.6, 0.2, 0.2, 1.4, 0x7f878a);
    }
    s.box_(Mat::PAINT, -2., front - 2., 15.2, 11., 0.7, 2.7, 0x2f6cb8);
    s.sign(labels.exterior, -2., front - 1.62, 15.2, 10.4, 2.08);
}
