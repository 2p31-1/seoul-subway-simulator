//! src/scene/stations/houses-gates.ts
//!
//! Street stairs in front of the halls of Deokso and Gangmae, from the
//! photographs in docs/seoul-station-survey.md. The halls behind them come from
//! over-halls.ts. Sizes are read off steps and doors, and the side of the
//! tracks is an estimate.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::signs::Signs;
use crate::scene::stations::house_parts::{Plan, Site, Spot, glazed, joints};

const BLUE: u32 = 0x2f68b4;
const SILVER: u32 = 0xc9cccc;
/// Steps and a pair of escalators climbing away from the street.
fn flight(s: &impl Plan, u: f64, front: f64, back: f64, top: f64, along: f64, lifts: &[f64]) {
    let n = 16.;
    let run = (front - back) / n;
    for i in js::range(0., n) {
        s.box_(
            Mat::BASE,
            u,
            front - run * (i + 0.5),
            top * (i + 1.) / n / 2. - 0.3,
            along,
            run,
            top * (i + 1.) / n + 0.6,
            if i % 2. != 0. { 0x9c9b97 } else { 0xa9a8a3 },
        );
    }
    for &x in lifts {
        s.quad(
            0x4b5052,
            &[[x - 0.5, front + 0.6, 0.1], [x + 0.5, front + 0.6, 0.1], [x + 0.5, back, top + 0.1], [x - 0.5, back, top + 0.1]],
        );
        for o in [-0.62, 0.62] {
            s.quad(0x33383a, &[[x + o, front + 1., 0.], [x + o, front + 1., 1.], [x + o, back, top + 1.], [x + o, back, top]]);
            s.rod([x + o, front + 1., 1.], [x + o, back, top + 1.], 0.06, 0x1f2223);
        }
    }
}
const fn spot([u, v]: [f64; 2], y: f64) -> Spot {
    [u, v, y]
}
/// Deokso: two silver roofs and a dark green louvre over the stair, beside a
///  round tower of green glass (19112, 31433).
pub fn deokso(s: &Site, labels: &Signs) {
    let front = 6.;
    let glass = 0x2c6a66;
    let rail = 0x57918b;
    let cu = 16.;
    let r = 11.5;
    // Tower: seven facets towards the street, closed at the back.
    let n = 14.;
    let p = |k: f64, q: f64| [cu - q * js::cos(PI * k / n), -4. + q * js::sin(PI * k / n)];
    for k in js::range(0., n) {
        let [a, b] = p(k, r);
        let [c, d] = p(k + 1., r);
        s.quad(if k % 2. != 0. { glass } else { 0x33736e }, &[[a, b, -0.6], [c, d, -0.6], [c, d, 12.6], [a, b, 12.6]]);
        s.quad(0xaeb3b2, &[[a, b, 12.6], [c, d, 12.6], [cu, -4., 12.9], [cu, -4., 12.9]]);
        s.rod([a, b, -0.6], [a, b, 12.6], 0.06, rail);
        for y in js::upto(1.6, 13., 1.83) {
            s.rod(spot(p(k, r + 0.03), y), spot(p(k + 1., r + 0.03), y), 0.05, rail);
        }
        s.rod([a, b, 12.7], [c, d, 12.7], 0.22, SILVER);
    }
    // Stair house between grey piers.
    flight(s, 0.7, front - 1., -7., 5., 4.6, &[-3.6, -2.1]);
    s.quad(0x787b7a, &[[-5., -7., 0.], [4., -7., 0.], [4., -7., 8.4], [-5., -7., 8.4]]);
    for u in [-5., 4.] {
        s.box_(Mat::BASE, u, -1., 2.4, 0.5, 13., 5.8, 0xa7a8a4);
    }
    for [y, v, w] in [[4.9, front + 1.2, 11.4], [8.7, front + 0.2, 10.6]] {
        s.box_(Mat::BASE, -0.5, (v - 7.) / 2., y, w, v + 7., 0.5, SILVER);
        for o in [-0.12, 0.12] {
            s.box_(Mat::STEEL, -0.5, v + 0.03, y + o, w, 0.06, 0.05, 0x8e9292);
        }
        s.box_(Mat::BASE, -0.5, (v - 7.) / 2., y - 0.28, w - 0.5, v + 6.6, 0.08, 0x7c807f);
    }
    s.box_(Mat::BASE, -1.5, -1.5, 9.2, 7., 9., 0.4, 0xb7bab9);
    for y in js::upto(5.5, 8.3, 0.23) {
        s.box_(Mat::STEEL, -0.5, front - 1.2, y, 8.4, 0.1, 0.16, if y % 0.46 < 0.23 { 0x2f6d70 } else { 0x377a7c });
    }
    for u in [-5., 4.] {
        s.box_(Mat::BASE, u, front - 1.2, 6.8, 0.45, 0.45, 3.4, SILVER);
    }
    for u in [-5., 4.2] {
        s.rod([u, front - 1., 8.4], [u + 0.5, front + 1., 5.2], 0.1, 0xdfe2e2);
    }
    s.box_(Mat::PAINT, -0.5, front + 1.3, 3.95, 8.8, 0.16, 0.85, BLUE);
    for u in [-4., -0.5, 3.] {
        s.rod([u, front + 1.2, 4.3], [u, front + 1.2, 4.75], 0.05, 0xdfe2e2);
    }
    s.sign(labels.exterior, -1.4, front + 1.4, 3.95, 3.7, 0.74);
}
/// Same plan with left and right exchanged.
struct Mirrored<'a>(&'a Site<'a>);
#[allow(clippy::too_many_arguments)]
impl Plan for Mirrored<'_> {
    fn box_(&self, key: Mat, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32) {
        self.0.box_(key, -u, v, y, along, deep, high, color);
    }
    fn quad(&self, color: u32, p: &[Spot]) {
        let p: Vec<_> = p.iter().map(|&[u, v, y]| [-u, v, y]).collect();
        self.0.quad(color, &p);
    }
    fn rod(&self, [u, v, y]: Spot, [w, x, z]: Spot, r: f64, color: u32) {
        self.0.rod([-u, v, y], [-w, x, z], r, color);
    }
}
/// Gangmae: a folded white canopy on slanting posts over a broad stair, with
///  the gabled white hall next to it (19027).
pub fn gangmae(site: &Site, labels: &Signs) {
    let s = &Mirrored(site);
    let front = 5.;
    let white = 0xdfe1e0;
    let glass = 0x7fa79c;
    flight(s, 0., front - 1.4, -8., 5.2, 4.8, &[-3.4, 3.4]);
    s.quad(0x84898a, &[[-5.4, -8., 0.], [5.4, -8., 0.], [5.4, -8., 8.], [-5.4, -8., 8.]]);
    // Canopy: high at the street end, and higher over the right-hand corner.
    let lo = [[-7., front + 3.4, 5.], [7., front + 3.4, 6.7], [6.6, -8., 7.4], [-6.2, -8., 6.2]];
    let hi = [[-7.3, front + 3.8, 6.], [7.4, front + 3.8, 8.2], [6.8, -8., 8.6], [-6.4, -8., 7.]];
    s.quad(0xb9bcbc, &lo);
    s.quad(0xeceeed, &hi);
    for i in js::range(0., 4.) {
        let j = (i + 1.) % 4.;
        s.quad(if i == 0. { white } else { 0xcfd2d2 }, &[lo[(i) as usize], lo[(j) as usize], hi[(j) as usize], hi[(i) as usize]]);
    }
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 5.7, -1.4, 0.6, 0.6, 11.6, 2.4, white);
        s.quad(
            glass,
            &[
                [o * 5.7, front - 0.8, 1.8],
                [o * 5.7, -7.4, 1.8],
                [o * 5.7, -7.4, 6.6],
                [o * 5.7, front - 0.8, if o < 0. { 5.3 } else { 6.9 }],
            ],
        );
        for i in js::range(0., 5.) {
            s.rod([o * 5.76, front - 1. - 2.9 * i, 1.8], [o * 5.76, front - 1. - 2.9 * i, if o < 0. { 5.6 } else { 7. }], 0.06, 0xd3d8d6);
        }
        for v in [front - 0.6, front - 4.4] {
            s.rod([o * 5.7, v, 1.8], [o * (5.7 + 0.7), v + 1.1, if o < 0. { 5.4 } else { 7. }], 0.17, 0xeceeed);
        }
    }
    s.box_(Mat::PAINT, 0., front - 3.2, 5.1, 8.6, 0.2, 0.75, BLUE);
    // Gabled wing with a glazed slope along the inner stair.
    let v = front - 2.;
    s.box_(Mat::BASE, 14.5, -3., 2.7, 16., 2. * v, 6.6, white);
    joints(s, 14.5, v - 2.98, 16., 0.3, 5.8, 1.2);
    s.quad(white, &[[6.5, v - 3., 6.], [22.5, v - 3., 6.], [22.5, v - 3., 7.], [10.5, v - 3., 10.]]);
    s.quad(glass, &[[8.3, v - 2.95, 6.2], [14., v - 2.95, 3.2], [14., v - 2.95, 8.6], [10.5, v - 2.95, 9.4]]);
    for i in js::range(1., 5.) {
        s.rod([8.3 + 1.14 * i, v - 2.9, 6.2 - 0.6 * i], [8.3 + 1.14 * i, v - 2.9, 8.9 - 0.05 * i], 0.05, 0xd3d8d6);
    }
    s.quad(0xc9cccb, &[[10.5, v - 3., 10.], [22.5, v - 3., 7.], [22.5, -9., 7.], [10.5, -9., 10.]]);
    s.quad(0xbfc3c2, &[[6.5, v - 3., 6.], [10.5, v - 3., 10.], [10.5, -9., 10.], [6.5, -9., 6.]]);
    glazed(s, 18., v - 2.94, 5., 0.2, 2.8, 1.2, 0x46565b);
    site.sign(labels.exterior, 0.6, front - 3.06, 5.1, 3.3, 0.66);
}
