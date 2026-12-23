//! src/scene/stations/houses-jungang.ts
//!
//! Station buildings of the Gyeongui-Jungang Line between Munsan and Yangpyeong,
//! and Maseok on the Gyeongchun Line. Fronts follow the photographs in
//! docs/seoul-station-survey.md. Depths and the ends are estimates.
use super::house_parts::*;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::signs::Signs;

const BLUE: u32 = 0x2357a5;
/// Part of a drum in `n` flat faces. Angles run from the forecourt axis towards +u.
struct Drum<'a> {
    s: &'a Site<'a>,
    cu: f64,
    cv: f64,
    from: f64,
    to: f64,
    n: f64,
}
impl Drum<'_> {
    /// Corner `k`, `q` from the axis.
    fn at(&self, k: f64, q: f64, y: f64) -> Spot {
        let t = self.from + (self.to - self.from) * k / self.n;
        [self.cu + q * js::sin(t), self.cv + q * js::cos(t), y]
    }
    /// Faces from radius `r` at height `lo` to radius `w` at height `hi`.
    fn ring(&self, color: &dyn Fn(f64) -> u32, r: f64, lo: f64, w: f64, hi: f64) {
        for k in js::range(0., self.n) {
            self.s.quad(
                color(k),
                &[self.at(k, r, lo), self.at(k + 1., r, lo), self.at(k + 1., w, hi), self.at(k, w, hi)],
            );
        }
    }
}
/// Vertical joints of square metal panels.
fn seams(s: &Site, u: f64, v: f64, along: f64, lo: f64, hi: f64, pitch: f64) {
    let n = js::round(along / pitch);
    for i in js::range(1., n) {
        s.box_(
            Mat::BASE,
            u - along / 2. + along * i / n,
            v,
            (lo + hi) / 2.,
            0.035,
            0.03,
            hi - lo,
            0xa9adad,
        );
    }
}

/// Wollong: pale blue panels, with a curved porch beside the two-storey block.
pub fn wollong(s: &Site, labels: &Signs) {
    let panel = 0xc3cddb;
    let (cu, cv) = (-5., -4.);
    let drum = Drum {
        s,
        cu,
        cv,
        from: -PI * 0.62,
        to: PI * 0.42,
        n: 18.,
    };
    s.box_(Mat::BASE, 7., -5.5, 3.3, 24., 15., 7.8, panel);
    s.box_(Mat::BASE, 7., -5.5, 7.3, 24.2, 15.2, 0.22, 0xaab3bf);
    for v in [2.02, -13.02] {
        joints(s, 7., v, 24., 0.2, 7.1, 1.05);
        seams(s, 7., v, 24., -0.4, 7.1, 1.5);
        for (u, y) in [(1.5, 1.7), (6., 1.7), (12.4, 1.7), (16.4, 1.7), (4., 5.), (9.8, 5.), (15.4, 5.)] {
            s.box_(Mat::PAINT, u, v, y, 1.3, 0.08, 1.4, 0x39444c);
            for i in js::range_to(-2., 2.) {
                s.box_(Mat::STEEL, u + 0.24 * i, v + js::sign(v) * 0.08, y, 0.035, 0.05, 1.5, 0x23292d);
            }
        }
    }
    // Drum behind the visor, then the visor and its dark entrance.
    drum.ring(&|_| panel, 8.6, -0.6, 8.6, 6.);
    drum.ring(&|_| 0xa8aeb4, 0., 6., 8.6, 6.);
    for y in [4.9, 5.5] {
        drum.ring(&|_| 0xa9adad, 8.63, y, 8.63, y + 0.035);
    }
    drum.ring(&|k| if k % 3. != 0. { 0x2a3439 } else { 0x64747b }, 8.7, -0.1, 8.7, 2.95);
    drum.ring(&|_| 0xced6e2, 12., 3., 12.1, 4.5);
    drum.ring(&|_| 0xb9c0ca, 8.6, 4.62, 12.1, 4.5);
    drum.ring(&|_| 0x7f868c, 8.6, 3.05, 12., 3.);
    for t in [-1.5, -0.8, -0.1, 0.6] {
        s.box_(Mat::BASE, cu + 10.8 * js::sin(t), cv + 10.8 * js::cos(t), 1.2, 0.75, 0.75, 3.7, 0xd5dbe4);
    }
    s.box_(Mat::PAINT, cu + 1., cv + 11.2, 2.7, 5.4, 0.12, 0.62, BLUE);
    s.sign(labels.exterior, 13., 2.2, 5.9, 8., 1.6);
    // The panel read from passing trains.
    s.box_(Mat::BASE, 2., -13.16, 5.6, 5.6, 0.24, 2.1, 0x8f989f);
    s.sign_back(labels.exterior, 2., -13.32, 5.7, 8., 1.6);
}
/// Sinwon: a long stone wall under two flat roofs, with a balcony sign.
pub fn sinwon(s: &Site, labels: &Signs) {
    let stone = 0xcfccc4;
    let front = 6.4;
    let half = 26.;
    s.box_(Mat::BASE, 0., 0., 3.3, 2. * half, 12.8, 7.8, stone);
    for o in [-1., 1.] {
        joints(s, o * 15.5, front + 0.02, 21., 0.2, 7., 1.2);
        seams(s, o * 15.5, front + 0.02, 21., -0.4, 7.1, 1.8);
        s.box_(Mat::BASE, o * 16.5, 0.6, 7.75, 19.8, 15.6, 0.28, 0x8b8780);
        s.box_(Mat::PAINT, o * 16.5, 0.4, 7.4, 18., 11.6, 0.5, 0x59625f);
        s.box_(Mat::PAINT, o * 11.6, front + 0.04, 2.35, 9.4, 0.08, 2., 0xe8ece9);
        for i in js::range(0., 8.) {
            for (y, h) in [(2.95, 0.62), (2.3, 0.42), (1.7, 0.52)] {
                s.box_(
                    Mat::PAINT,
                    o * 11.6 - 4.06 + 1.16 * i,
                    front + 0.1,
                    y,
                    0.98,
                    0.06,
                    h,
                    if y == 2.3 { 0xbfc9c6 } else { 0x4d6a68 },
                );
            }
        }
    }
    s.box_(Mat::BASE, 0., 0.8, 8.5, 14.4, 16., 0.32, 0x8b8780);
    s.box_(Mat::PAINT, 0., 0.4, 8., 12.8, 11.8, 0.7, 0x59625f);
    // Balcony with the blue strip, and the slatted name frame above it.
    s.box_(Mat::BASE, 0., front + 1.1, 4.75, 11.4, 2.4, 0.32, 0xb9b7b1);
    s.box_(Mat::BASE, 0., front + 2.2, 5.2, 11.4, 0.2, 0.95, 0xd9d8d3);
    s.box_(Mat::PAINT, 0., front + 2.34, 5.3, 10., 0.1, 0.72, BLUE);
    for i in js::range(0., 9.) {
        s.box_(Mat::STEEL, 0., front + 1.9, 6. + 0.24 * i, 7.6, 0.05, 0.1, 0xf1f2f0);
    }
    s.box_(Mat::RUBBER, 0., front + 0.05, 1.4, 8.2, 0.1, 3., 0x1f2729);
    s.box_(Mat::PAINT, 0., front + 0.14, 2.66, 8., 0.1, 0.5, BLUE);
    for u in [-4.1, -1.6, 1.1, 4.1] {
        s.box_(Mat::STEEL, u, front + 0.13, 1.3, 0.1, 0.12, 2.8, 0x9aa19f);
    }
    // Hand rails of the ramp.
    for y in [0.45, 0.95] {
        s.rod([-13., front + 3.6, y], [13., front + 3.6, y - 0.1], 0.035, 0xc9ccca);
    }
    for u in js::through(-13., 13., 2.6) {
        s.rod([u, front + 3.6, -0.3], [u, front + 3.6, 0.95], 0.035, 0xc9ccca);
    }
    s.sign(labels.exterior, 0., front + 2., 7.05, 8.6, 1.72);
}
/// Guksu: a brown slatted panel in a white gate, between mint glass wings.
pub fn guksu(s: &Site, labels: &Signs) {
    let stone = 0xd6d4cd;
    let front = 8.;
    let mint = 0xa7cfca;
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 19.5, -0.6, 3.1, 23., 15.2, 7.4, WHITE);
        joints(s, o * 19.5, front - 0.98, 23., 0.2, 3.4, 1.1);
        glazed(s, o * 19.5, front - 0.94, 22.4, 3.5, 6.5, 1.5, mint);
        s.box_(Mat::PAINT, o * 19.5, front - 0.94, 1.4, 18., 0.1, 0.9, 0x9fb6b6);
        for i in js::range_to(0., 12.) {
            s.box_(Mat::STEEL, o * 19.5 - 9. + 1.5 * i, front - 0.86, 1.4, 0.07, 0.08, 0.9, 0xeef1f0);
        }
        s.box_(Mat::BASE, o * 19.5, -0.6, 6.95, 23.4, 15.8, 0.32, 0xe3e4e1);
        s.rod([o * 8.2, front - 1.2, 7.75], [o * 31., front - 1.2, 7.75], 0.03, 0xc9cdcc);
        for u in js::upto(8.6, 31., 2.4) {
            s.rod([o * u, front - 1.2, 7.1], [o * u, front - 1.2, 7.75], 0.03, 0xc9cdcc);
        }
        s.box_(Mat::BASE, o * 7.1, 0.1, 4.1, 1.5, 15.9, 9.4, stone);
    }
    s.box_(Mat::BASE, 0., -0.3, 4.2, 12.8, 15., 9.6, stone);
    s.box_(Mat::PAINT, 0., front - 0.72, 6.3, 12.7, 0.2, 5., 0x8b513b);
    s.box_(Mat::PAINT, 0., -7.86, 6.3, 12.7, 0.2, 4.4, 0x8b513b);
    for y in js::upto(4.2, 8.7, 0.36) {
        s.box_(Mat::PAINT, 0., front - 0.6, y, 12.7, 0.08, 0.07, 0x6e3c2c);
    }
    for u in [-3., 0., 3.] {
        s.box_(Mat::STEEL, u, front - 0.5, 6.4, 0.1, 0.12, 4.8, 0xdfe2e0);
    }
    s.box_(Mat::BASE, 0., 0.6, 9.1, 17.6, 18.6, 0.75, 0xe9eae8);
    // Rounded canopy over two pairs of doors.
    s.box_(Mat::BASE, 0., front + 1., 3.7, 19., 4., 0.34, 0xe9eae8);
    s.rod([-9.5, front + 3., 3.7], [9.5, front + 3., 3.7], 0.24, 0xf0f1ef);
    s.box_(Mat::PAINT, 0., front - 0.2, 4.4, 8.6, 0.2, 0.6, BLUE);
    s.box_(Mat::RUBBER, 0., front - 0.5, 1.4, 11.6, 0.2, 2.9, 0x212c30);
    for i in js::range_to(0., 6.) {
        s.box_(Mat::STEEL, -5.8 + 11.6 * i / 6., front - 0.36, 1.4, 0.09, 0.12, 2.9, 0xb9bfbe);
    }
    for o in [-1., 1.] {
        s.box_(Mat::PAINT, o * 2.9, front - 0.3, 2.6, 4.6, 0.1, 0.42, BLUE);
    }
    // Dull wall, small windows and a wavy eave on the side of the tracks.
    joints(s, 0., -8.22, 62., 0.2, 6.6, 1.2);
    for u in js::through(-28., 28., 4.5) {
        if js::abs(u) > 7.5 {
            s.box_(Mat::PAINT, u, -8.24, 2.5, 0.9, 0.08, 1.9, 0x3f8079);
        }
    }
    let wave = |u: f64| 7.6 + 0.7 * js::sin(u / 3.2);
    for u in js::upto(8., 30., 1.6) {
        s.quad(
            0xd4d8da,
            &[
                [u, -8.5, wave(u) - 0.6],
                [u + 1.6, -8.5, wave(u + 1.6) - 0.6],
                [u + 1.6, -8.5, wave(u + 1.6)],
                [u, -8.5, wave(u)],
            ],
        );
    }
    s.sign(labels.exterior, 0., front - 0.4, 6.9, 8.6, 1.72);
    s.sign_back(labels.exterior, 0., -8.3, 6.4, 6.6, 1.32);
}
/// Asin: blue glass and grey panels carried over an open ground floor.
pub fn asin(s: &Site, labels: &Signs) {
    let half = 27.;
    let front = 6.6;
    let panel = 0xc6c8ca;
    s.box_(Mat::BASE, -3., -2.6, 2., 43., 7.6, 5.2, 0xa39c96);
    joints(s, -3., 1.22, 43., 0.2, 4.4, 0.9);
    s.box_(Mat::BASE, 0., 0., 5.6, 2. * half, 2. * front, 2., panel);
    s.box_(Mat::BASE, 0., 0., 4.55, 2. * half - 0.2, 2. * front - 0.2, 0.12, 0x8d9092);
    joints(s, 0., front + 0.02, 2. * half, 4.6, 6.6, 1.);
    seams(s, 0., front + 0.02, 2. * half, 4.6, 6.6, 1.1);
    // The glass leans outwards.
    for o in [-1., 1.] {
        let v = o * front;
        let w = o * (front + 0.7);
        s.quad(
            0x2f82a8,
            &[[-half, v, 6.6], [half, v, 6.6], [half + 0.3, w, 10.7], [-half - 0.3, w, 10.7]],
        );
        for i in js::range_to(0., 40.) {
            s.rod(
                [half * (i / 20. - 1.), v + o * 0.04, 6.6],
                [(half + 0.3) * (i / 20. - 1.), w + o * 0.04, 10.7],
                0.035,
                0x1d5573,
            );
        }
        for t in [0.33, 0.66] {
            s.rod(
                [-half, v + o * (0.7 * t + 0.04), 6.6 + 4.1 * t],
                [half, v + o * (0.7 * t + 0.04), 6.6 + 4.1 * t],
                0.03,
                0x1d5573,
            );
        }
        for u in [-15., -12.6, -3., 4.8, 11.] {
            s.box_(Mat::PAINT, u, v + o * 0.42, 8.3, 1.1, 0.1, 1.5, 0x1b3f57);
        }
        s.quad(
            0x2b789c,
            &[
                [o * half, -front, 6.6],
                [o * half, front, 6.6],
                [o * (half + 0.3), front + 0.7, 10.7],
                [o * (half + 0.3), -front - 0.7, 10.7],
            ],
        );
    }
    s.box_(Mat::BASE, 0., 0., 10.85, 2. * half + 1., 2. * front + 1.9, 0.3, 0x3b4247);
    for u in js::upto(-half + 1.6, half, 7.3) {
        for v in [front - 0.8, -front + 0.8] {
            s.rod([u, v, -0.8], [u, v, 4.6], 0.42, 0xb7babd);
        }
    }
    s.box_(Mat::PAINT, 14.5, front - 2.6, 3.9, 7.4, 0.14, 0.62, BLUE);
    s.box_(Mat::GLASS, 12., 1.3, 1.7, 9., 0.1, 3.4, 0x33474c);
    for u in [-20., -11., -2.] {
        s.box_(Mat::PAINT, u, 1.25, 1.2, 1.9, 0.08, 2.5, if u == -11. { 0x2b3032 } else { 0xc5c6c4 });
    }
    // Yellow slatted screen at one end.
    for i in js::range(0., 9.) {
        s.box_(Mat::PAINT, half - 2.6, front + 0.3, 0.6 + 0.46 * i, 5.6, 0.3, 0.08, 0xc9b767);
    }
    for u in [half - 5.2, half - 0.2] {
        s.box_(Mat::PAINT, u, front + 0.3, 2.2, 0.12, 0.3, 4.6, 0xc9b767);
    }
    for i in js::range(0., 8.) {
        s.box_(Mat::STEEL, -1., front - 2., 11.4 + 0.3 * i, 8.4, 0.04, 0.04, 0x5c666c);
    }
    for u in [-5., -2.4, 0.4, 3.] {
        s.rod([u, front - 2., 11.], [u, front - 2., 13.7], 0.05, 0x5c666c);
    }
    s.sign(labels.exterior, -1., front - 1.94, 12.6, 9., 1.8);
}
/// Obin: a brown glass box between low beige wings.
pub fn obin(s: &Site, labels: &Signs) {
    let front = 6.4;
    let brown = 0x5a4038;
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 14.4, -1.4, 1.9, 16.4, 12.4, 5., 0xb8aea0);
        s.box_(Mat::BASE, o * 14.4, -1.2, 4.5, 16.8, 13.2, 0.24, 0xcfcac0);
        for u in js::upto(6.8, 22.4, 0.5) {
            s.box_(Mat::BASE, o * u, 4.84, 1.9, 0.08, 0.06, 4.8, 0xa1968a);
        }
        for u in [9.2, 14.4, 19.6] {
            glazed(s, o * u, 4.9, 2.6, 0.7, 3.6, 1.3, 0x6b8f96);
        }
    }
    s.box_(Mat::PAINT, 0., -0.6, 4., 13., 14., 9.2, brown);
    for v in [front + 0.02, -7.62] {
        s.box_(Mat::PAINT, 0., v, 6.2, 12.2, 0.1, 3.6, 0x7d8078);
        s.box_(Mat::PAINT, 0., v, 3.9, 12.2, 0.1, 0.9, 0x3f2b27);
        for i in js::range_to(0., 12.) {
            s.box_(Mat::STEEL, -6.1 + 12.2 * i / 12., v + js::sign(v) * 0.08, 5.6, 0.07, 0.1, 4.6, 0x8a7468);
        }
    }
    // Clusters of light fins at both corners and right of the centre.
    for u in [-6.2, -5.8, -5.4, 2.5, 2.9, 3.3, 5.4, 5.8, 6.2] {
        s.box_(Mat::BASE, u, front + 0.24, 4.2, 0.13, 0.34, 8.4, 0xc6a78e);
    }
    s.box_(Mat::BASE, 0., -0.6, 8.8, 14.6, 16., 0.75, 0xc3b6a7);
    s.box_(Mat::BASE, 0., -0.6, 8.35, 13.8, 15.2, 0.2, 0x8c7d71);
    s.box_(Mat::GLASS, 0., front + 1.4, 3.7, 13., 2.6, 0.08, 0xa9c0c4);
    for i in js::range_to(0., 6.) {
        s.box_(Mat::BASE, -6. + 2. * i, front + 1.3, 3.55, 0.12, 2.7, 0.2, 0xdad7d1);
    }
    s.box_(Mat::PAINT, 0., front + 2.7, 3.4, 12.4, 0.12, 0.62, BLUE);
    s.box_(Mat::PAINT, 0.8, front + 1.3, 2.75, 7.6, 0.1, 0.5, BLUE);
    s.box_(Mat::RUBBER, 0.8, front + 0.08, 1.25, 7.6, 0.12, 2.6, 0x242b2e);
    for u in [-3., -1.1, 0.8, 2.7, 4.6] {
        s.box_(Mat::STEEL, u, front + 0.18, 1.25, 0.09, 0.1, 2.6, 0xb5b9b8);
    }
    for i in js::range(0., 8.) {
        s.box_(Mat::STEEL, 0., front - 1.2, 9.4 + 0.28 * i, 8.4, 0.04, 0.05, 0xe3e6e4);
    }
    for u in [-4., -1.4, 1.4, 4.] {
        s.rod([u, front - 1.2, 9.1], [u, front - 1.2, 11.5], 0.04, 0xd5d9d7);
    }
    s.sign(labels.exterior, 0., front - 1.12, 10.4, 9., 1.8);
}
/// Maseok: a glass drum with a louvred crown between two panelled wings.
pub fn maseok(s: &Site, labels: &Signs) {
    let front = 9.;
    let cu = 7.;
    let cv = 6.;
    let r = 8.4;
    let n = 28.;
    let drum = Drum {
        s,
        cu,
        cv,
        from: -PI * 0.64,
        to: PI * 0.64,
        n,
    };
    for (u, along, high) in [(-23., 44., 10.2), (31., 33., 7.6)] {
        s.box_(Mat::BASE, u, -2.5, high / 2. - 0.4, along, 23., high + 0.8, PALE);
        joints(s, u, front + 0.02, along, 0.2, high, 1.05);
        seams(s, u, front + 0.02, along, -0.4, high, 2.1);
        s.box_(Mat::BASE, u, -2.5, high + 0.12, along + 0.6, 23.6, 0.3, 0xaeb3b5);
        s.box_(Mat::PAINT, u, front + 0.03, 1.9, along - 5., 0.08, 1.9, 0x5b6d72);
        let m = js::round((along - 5.) / 1.5);
        for i in js::range_to(0., m) {
            s.box_(
                Mat::STEEL,
                u - (along - 5.) / 2. + (along - 5.) * i / m,
                front + 0.1,
                1.9,
                0.09,
                0.1,
                1.9,
                0xdfe3e2,
            );
        }
        s.box_(Mat::BASE, u, front + 0.5, high - 0.9, along, 0.9, 0.12, 0xc4c9ca);
    }
    glazed(s, -10., front + 0.05, 14., 4.6, 8.4, 1.5, 0x6f8f8f);
    glazed(s, -33., front + 0.05, 20., 4.6, 8.4, 1.5, 0x6f8f8f);
    glazed(s, 31., front + 0.05, 25., 4.4, 6.2, 1.5, 0x6f8f8f);
    // White parapet ring, then the clear drum above it.
    drum.ring(&|k| if k % 4. != 0. { 0x33434a } else { 0xd3d8d8 }, r, -0.6, r, 3.5);
    drum.ring(&|_| WHITE, r + 0.7, 3.5, r + 0.7, 5.);
    drum.ring(&|_| 0xb9bfc0, r, 3.5, r + 0.7, 3.5);
    drum.ring(&|_| 0xcfd3d3, r + 0.7, 5., r, 5.);
    drum.ring(&|k| if k % 3. != 0. { 0x6a8088 } else { 0x7d939a }, r, 5., r, 14.);
    for k in js::range_to(0., n) {
        s.rod(drum.at(k, r + 0.05, 5.), drum.at(k, r + 0.05, 14.), 0.055, 0xd3dbdc);
    }
    for y in [6.8, 8.6, 10.4, 12.2, 14.] {
        for k in js::range(0., n) {
            s.rod(drum.at(k, r + 0.05, y), drum.at(k + 1., r + 0.05, y), 0.05, 0xd3dbdc);
        }
    }
    for j in js::range(0., 5.) {
        drum.ring(
            &|_| if j % 2. != 0. { 0x7f8789 } else { 0x8f9799 },
            r + 0.3 + 0.5 * j,
            13.1 + 0.3 * j,
            r + 0.65 + 0.5 * j,
            13.1 + 0.3 * j,
        );
    }
    for k in js::through(0., n, 4.) {
        s.rod(drum.at(k, r + 0.1, 12.4), drum.at(k, r + 2.7, 14.4), 0.07, 0xaab0b1);
        if k % 8. == 0. {
            s.rod(drum.at(k, r + 1.3, -0.6), drum.at(k, r + 1.3, 13.4), 0.13, 0xc7cccd);
        }
    }
    drum.ring(&|_| 0xa1a7a8, 0., 14.3, r + 0.3, 14.05);
    s.box_(Mat::BASE, cu, -1., 7., 14., 10., 14.4, PALE);
    // White fin that carries the name over the roof.
    s.box_(Mat::BASE, cu + 4., 1., 16.1, 9.4, 0.9, 4., WHITE);
    s.box_(Mat::PAINT, cu, cv + r + 2.4, 3.05, 6., 0.14, 0.62, BLUE);
    s.sign(labels.exterior, cu + 4., 1.5, 16.4, 9., 1.8);
}
/// Paju: a dark drum over an ochre canopy, with long wings of glass strips.
pub fn paju(s: &Site, labels: &Signs) {
    let front = 8.;
    let dark = 0x55575b;
    let drum = Drum {
        s,
        cu: 0.,
        cv: 2.,
        from: -PI * 0.62,
        to: PI * 0.62,
        n: 16.,
    };
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 13.6, -3., 2.6, 17.4, 18., 6.6, 0xc9cccb);
        s.box_(Mat::BASE, o * 13.6, -3., 0.3, 17.6, 18.2, 1.6, 0x9a5f3f);
        s.box_(Mat::BASE, o * 13.6, -3., 6., 17.8, 18.6, 0.3, 0xdfe1df);
        // Clear, white and dark panes alternate without a pattern.
        for i in js::range(0., 22.) {
            let u = o * (5.4 + 0.77 * i);
            let k = (i * 7. + (if o > 0. { 3. } else { 0. })) % 5.;
            s.box_(
                Mat::PAINT,
                u,
                6.05,
                3.4,
                0.7,
                0.1,
                4.3,
                if k < 2. {
                    0x7f9da3
                } else if k == 2. {
                    0xe7eae8
                } else if k == 3. {
                    0x5c777e
                } else {
                    0xaebfc1
                },
            );
        }
        s.box_(Mat::BASE, o * 15., 4.4, 7.3, 12., 0.5, 0.4, 0xdfe1df);
        for u in [10., 15., 20.] {
            s.box_(Mat::BASE, o * u, 4.4, 6.6, 0.3, 0.3, 1.2, 0xdfe1df);
        }
    }
    drum.ring(&|k| if k % 2. != 0. { dark } else { 0x5d5f63 }, 5.6, -0.6, 5.2, 8.6);
    drum.ring(&|_| 0x77797c, 0., 8.5, 5.2, 8.6);
    for y in js::upto(1.6, 8.4, 1.1) {
        drum.ring(&|_| 0x46484c, 5.62 - 0.043 * y, y, 5.62 - 0.043 * y, y + 0.04);
    }
    s.box_(Mat::RUBBER, 0., front + 0.1, 1.5, 5.4, 0.4, 3.2, 0x20282b);
    for u in [-2.6, -0.9, 0.9, 2.6] {
        s.box_(Mat::STEEL, u, front + 0.34, 1.5, 0.1, 0.1, 3.2, 0xbfc4c4);
    }
    s.box_(Mat::PAINT, 0., front + 1.2, 4., 15., 4.6, 0.42, 0xc08a35);
    s.box_(Mat::BASE, 0., front + 1.2, 3.74, 14.6, 4.3, 0.1, 0xd9d4c6);
    s.box_(Mat::PAINT, 0., front + 0.6, 3.3, 4.6, 0.1, 0.5, BLUE);
    for i in js::range(0., 8.) {
        s.box_(Mat::STEEL, 0., front - 1.6, 9. + 0.3 * i, 7.6, 0.05, 0.05, 0x6d7479);
    }
    for u in [-3.4, -1.1, 1.1, 3.4] {
        s.rod([u, front - 1.6, 8.4], [u, front - 1.6, 11.2], 0.05, 0x6d7479);
    }
    s.sign(labels.exterior, 0., front - 1.5, 10.1, 8.4, 1.68);
}
