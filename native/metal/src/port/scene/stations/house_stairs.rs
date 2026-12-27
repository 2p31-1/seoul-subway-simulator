//! 행신역과 양수역의 1번 출구: 역사 안으로 오르는 계단과 에스컬레이터.
//!
//! 행신은 사진 32053(차양 밑에서 올려다봄)과 19026, 양수는 31783(계단 밑), 23748(위에서 내려다봄), 26613(정면)에서
//! 읽었다. 계단이 놓인 쪽은 사진으로 정했다. 폭, 길이, 높이는 모두 어림이다.
use super::house_parts::*;
use super::houses_gates::flight;
use super::name_band::name_print;
use super::street_face::{board, write};
use crate::canvas::css;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry;

const BLUE: u32 = 0x2357a5;
const RAIL: u32 = 0xc9cdce;

/// Haengsin, seen from the square with u to the right: the block at the left end, open
/// under the glass where the stairs go up, and the coffered canopy before it.
pub fn haengsin(site: &Site, front: f64) {
    const MID: f64 = -25.;
    const HALF: f64 = 3.6;
    const SOFFIT: f64 = 3.95;
    let s = &FromSquare(site);
    let (stone, inside) = (0xc9c3b6, 0xd6cbb8);
    // Walls on both sides of the stairs, the storey above and the end behind.
    for o in [-1., 1.] {
        s.box_(Mat::BASE, MID + o * (HALF + 6.) / 2., -2., 6., 6. - HALF, 10., 12., stone);
        s.box_(Mat::BASE, MID + o * (HALF + 0.1), front - 3., 3.2, 0.2, 4., 7.2, inside);
        for y in [1.1, 2.2, 3.3] {
            s.box_(Mat::BASE, MID + o * (HALF - 0.005), front - 7., y, 0.01, 12., 0.03, 0xa39a89);
        }
    }
    s.box_(Mat::BASE, MID, -2., 11., 2. * HALF, 10., 2., stone);
    s.box_(Mat::BASE, MID, -6.5, 5., 2. * HALF, 1., 10., 0x8d877b);
    flight(s, MID, front - 1.6, -5.9, 6.2, 3.4, &[MID - 2.65, MID + 2.65]);
    // Rails between the steps and the moving stairs.
    for o in [-1.62, 1.62] {
        for lift in [0.6, 0.95] {
            s.rod([MID + o, front - 1.6, 0.3 + lift], [MID + o, -5.9, 6.2 + lift], 0.03, RAIL);
        }
    }
    // Leaning glass over the way in and on both sides of it.
    let glass = 0x6b8e8b;
    let left = |y: f64| -31. - y / 8.2;
    let pane = |[a, b]: [f64; 2], [c, d]: [f64; 2], lo: f64, hi: [f64; 2]| {
        s.quad(glass, &[[b, front - 1., lo], [a, front - 1., lo], [c, front - 1., hi[0]], [d, front - 1., hi[1]]]);
    };
    pane([left(4.3), -19.], [-33., -19.], 4.3, [16.4, 12.6]);
    pane([-31., MID - HALF], [left(4.3), MID - HALF], 0., [4.3, 4.3]);
    pane([MID + HALF, -19.], [MID + HALF, -19.], 0., [4.3, 4.3]);
    for i in js::range_to(0., 5.) {
        let (a, b, top) = (-19. - 2.4 * i, -19. - 2.8 * i, 12.6 + 0.76 * i);
        let lo = if js::abs(a - MID) < HALF - 0.1 { 4.3 } else { 0. };
        s.rod([a + (b - a) * lo / top, front - 0.9, lo], [b, front - 0.9, top], 0.09, 0xe3e6e2);
    }
    for y in [4.3, 8., 12.] {
        s.rod([-19., front - 0.88, y], [-31. - y / 8.2, front - 0.88, y + 0.4], 0.08, 0xe3e6e2);
    }
    // Square coffers of white plaster under the canopy, with round lamps.
    let (near, far) = (front - 1.3, front + 6.5);
    s.box_(Mat::BASE, MID, (near + far) / 2., SOFFIT - 0.01, 14.8, far - near, 0.03, 0xe9e7e0);
    for u in js::through(MID - 7.35, MID + 7.35, 1.05) {
        s.box_(Mat::BASE, u, (near + far) / 2., SOFFIT - 0.06, 0.2, far - near, 0.09, 0xf3f1ea);
    }
    for v in js::through(near + 0.1, far, 1.05) {
        s.box_(Mat::BASE, MID, v, SOFFIT - 0.06, 14.8, 0.2, 0.09, 0xf3f1ea);
    }
    for u in [-3.675, 0.525, 4.725] {
        for v in [near + 1.675, near + 4.825] {
            s.box_(Mat::PAINT, MID + u, v, SOFFIT - 0.045, 0.3, 0.3, 0.03, 0xfaf6ea);
        }
    }
    // The board on two rods. It carries no name.
    let key = board(site.b, "haengsin-way-in", [1536., 176.], 0.8, |p, w, h| {
        p.set_fill_style(css("#3a78cf"));
        p.fill_rect(0., 0., w, h);
        write(p, "1", [90., h * 0.54], h * 0.72, "#fff", 90.);
        write(p, "들어가는 곳", [1010., h * 0.37], h * 0.42, "#fff", 420.);
        write(p, "Entrance  入口", [1140., h * 0.76], h * 0.24, "#fff", 290.);
    });
    let (v, y, wide, high) = (front + 3.6, 3.05, 5.2, 0.596);
    s.box_(Mat::PAINT, MID, v, y, wide + 0.06, 0.16, high + 0.06, 0x3a78cf);
    site.sign(key, -MID, v + 0.092, y, wide, high);
    for o in [-2., 2.] {
        s.rod([MID + o, v, y + high / 2.], [MID + o, v, SOFFIT], 0.02, 0xd4d8d9);
    }
}

/// Yangsu, u to the right as seen from the square: the left end of the house. Wide
/// stairs climb to the right behind a sloping white wall, with moving stairs along the
/// glass towards the tracks, under three roofs that step down to the foot. `front` is
/// the wall of the house and `end` where the whole of it begins.
pub fn yangsu(s: &Site, front: f64, end: f64) {
    const TOP: f64 = 7.6;
    let foot = -28.;
    let back = -4.4;
    let run = end - foot;
    let y = |u: f64| TOP * (u - foot) / run;
    let both = |key: Mat, p: [Spot; 4], color: u32| {
        let [e, f, g, h] = p.map(|p| s.at(p));
        s.b.quad(key, e, f, g, h, color, 1.2);
        s.b.quad(key, h, g, f, e, color, 1.2);
    };
    // The steps, in three flights between two landings.
    let n = 48.;
    let (near, far) = (front - 0.4, -1.3);
    for i in js::range(0., n) {
        let high = TOP * (i + 1.) / n;
        s.box_(Mat::GRANITE, foot + run * (i + 0.5) / n, (near + far) / 2., high / 2. - 0.3, run / n + 0.005, near - far, high + 0.6, if i % 2. != 0. { 0x9f9e99 } else { 0xaaa9a4 });
    }
    // The sloping wall towards the square with a coping.
    let lift = 0.95;
    let wall = |v: f64, color: u32| both(Mat::BASE, [[foot, v, -1.], [end, v, -1.], [end, v, TOP + lift], [foot, v, lift]], color);
    wall(front, WHITE);
    wall(front - 0.4, PALE);
    both(Mat::BASE, [[foot, front - 0.4, lift], [end, front - 0.4, TOP + lift], [end, front, TOP + lift], [foot, front, lift]], WHITE);
    s.box_(Mat::BASE, foot, front - 0.2, (lift - 1.) / 2., 0.04, 0.4, lift + 1., WHITE);
    for h in js::upto(0.6, TOP + lift - 0.3, 1.2) {
        let from = js::max(foot, foot + run * (h - lift) / TOP);
        s.box_(Mat::BASE, (from + end) / 2., front + 0.02, h, end - from, 0.03, 0.035, 0xa9adad);
    }
    // A pair of moving stairs behind a grey wall of panels.
    let steel = 0x8f999e;
    for v in [-1.45, -3.95] {
        both(Mat::BASE, [[foot + 0.6, v, 0.], [end, v, 0.], [end, v, TOP + 0.95], [foot + 0.6, v, y(foot + 0.6) + 0.95]], steel);
        s.rod([foot + 0.6, v, y(foot + 0.6) + 1.], [end, v, TOP + 1.], 0.05, 0x1f2223);
    }
    for [a, z] in [[-3.8, -2.78], [-2.62, -1.6]] {
        both(Mat::RUBBER, [[foot + 0.6, a, 0.12], [foot + 0.6, z, 0.12], [end, z, TOP], [end, a, TOP]], 0x4b5052);
    }
    s.rod([foot + 0.6, -2.7, y(foot + 0.6) + 0.95], [end, -2.7, TOP + 0.95], 0.07, 0x1f2223);
    // Rails along the wall, down the middle of the steps and along the panels.
    for v in [near - 0.15, (near + far) / 2., far + 0.1] {
        for up in [0.35, 0.6, 0.9] {
            s.rod([foot, v, up], [end, v, TOP + up], if up == 0.9 { 0.03 } else { 0.016 }, RAIL);
        }
        for i in js::range_to(0., 8.) {
            let u = foot + run * i / 8.;
            s.rod([u, v, y(u) - 0.1], [u, v, y(u) + 0.9], 0.025, RAIL);
        }
    }
    // Three glazed bays under flat roofs that step down towards the foot.
    let part = run / 3.;
    for i in js::range(0., 3.) {
        let (a, z) = (foot + part * i, foot + part * (i + 1.));
        let eave = 5.4 + 2.9 * i;
        s.box_(Mat::BASE, (a + z) / 2. - 0.3, (front + back) / 2., eave + 0.18, part + 0.6, front - back + 1.2, 0.36, WHITE);
        s.box_(Mat::BASE, (a + z) / 2., (front + back) / 2., eave - 0.02, part, front - back, 0.05, 0xc3c8c8);
        // Towards the tracks from the foot of the wall, towards the square above the slope.
        for (v, from) in [(back, [0.9, 0.9]), (front - 0.2, [y(a) + lift, y(z) + lift])] {
            both(Mat::GLASS, [[a, v, from[0]], [z, v, from[1]], [z, v, eave], [a, v, eave]], 0x9fc3c9);
            for k in js::range_to(0., 3.) {
                let u = a + part * k / 3.;
                let lo = from[0] + (from[1] - from[0]) * k / 3.;
                s.box_(Mat::STEEL, u, v, (lo + eave) / 2., 0.12, 0.12, eave - lo, 0xe9ecec);
            }
            for h in js::upto(js::max(from[0], from[1]) + 1.2, eave - 0.3, 1.5) {
                s.box_(Mat::STEEL, (a + z) / 2., v, h, part, 0.1, 0.09, 0xe9ecec);
            }
        }
        s.box_(Mat::BASE, (a + z) / 2., back, 0.4, part, 0.3, 1.8, WHITE);
        // The round white beam along the glass.
        let beam = js::min(eave - 0.4, y(z) + 3.);
        s.rod([a, back + 0.3, beam], [z, back + 0.3, beam], 0.16, 0xf0ebe2);
        // The step up to the next roof is closed with glass.
        if i < 2. {
            both(Mat::GLASS, [[z, back, eave], [z, front - 0.2, eave], [z, front - 0.2, eave + 2.9], [z, back, eave + 2.9]], 0x9fc3c9);
        }
    }
    // The house behind the head of the stairs.
    s.box_(Mat::BASE, end - 0.02, (front + back) / 2., TOP / 2. - 0.5, 0.04, front - back, TOP + 1., PALE);
    s.box_(Mat::BASE, end - 0.03, (front + back) / 2., (TOP + 11.2) / 2., 0.04, front - back - 0.4, 11.2 - TOP, 0x4d585c);
    // The board at the foot, between two bright posts with a lamp on each.
    let (u, v, high) = (foot - 0.3, (near + far) / 2., 3.1);
    let (wide, tall) = (4.2, 0.6);
    s.box_(Mat::PAINT, u, v, high, 0.16, wide + 0.06, tall + 0.06, BLUE);
    let ahead = s.b.course.dir;
    let key = name_print(s, wide, tall, BLUE);
    // It faces somebody who comes to the stairs along the house.
    s.b.face(key, s.d + ahead * (u - 0.095), s.q + s.s * v, s.base - s.rail + high, wide, tall, if ahead > 0. { 0. } else { PI }, geometry::WHITE, 0.);
    for o in [-1.2, 1.2] {
        for w in [-0.1, 0.1] {
            s.box_(Mat::STEEL, u + 0.2, v + o + w, 1.7, 0.09, 0.09, 4., 0xd9dddd);
        }
        s.box_(Mat::BASE, u + 0.05, v + o, 3.75, 0.75, 0.32, 0.12, 0xd8dad8);
    }
}
