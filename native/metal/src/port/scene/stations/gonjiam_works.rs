//! src/scene/stations/gonjiam-works.ts
//!
//! 곤지암역과 첫 굴 사이 왼쪽의 공장들. 지도에는 없고 운전실 영상
//! y1SC3C0GhiI 1440–1461초에만 보인다. 자리는 지도에 있는 다리의 앞뒤 끝과
//! 굴 입구를 지나는 시각에서, 크기는 화각에서 어림했다. from과 to는 곤지암
//! 정차 위치에서 여주 쪽으로, near와 far는 왼쪽 선로에서 바깥으로 잰 거리다.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::rail_ground::rail_foot;
use crate::scene::way::gap_at;

struct Shed {
    from: f64,
    to: f64,
    near: f64,
    far: f64,
    eave: f64,
    ridge: f64,
    roof: u32,
    wall: u32,
    along: bool,
}
#[rustfmt::skip]
const SHEDS: [Shed; 5] = [
    Shed { from: 868., to: 900., near: 18., far: 52., eave: 2.6, ridge: 6.4, roof: 0x4f9a7c, wall: 0xc8cbb8, along: true },
    Shed { from: 962., to: 990., near: 12.5, far: 46., eave: 0.6, ridge: 3.2, roof: 0x8db4c8, wall: 0xddd8b8, along: false },
    Shed { from: 1006., to: 1034., near: 50., far: 98., eave: 7.6, ridge: 9.6, roof: 0x8a3b3a, wall: 0x5d626c, along: false },
    Shed { from: 1040., to: 1060., near: 33., far: 46., eave: 4.6, ridge: 6.6, roof: 0xb8bdb8, wall: 0xe0e2dc, along: true },
    Shed { from: 998., to: 1084., near: 11., far: 30., eave: 0.5, ridge: 3.4, roof: 0x9fabb0, wall: 0x9fb0b8, along: true },
];
/// The factory: from, to, near, far, top of the cream band and of the walls.
const FACTORY: [f64; 6] = [1416., 1472., 12.5, 36., 6., 12.];

pub fn gonjiam_works(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if c.line.code != "Kh" {
        return;
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "K415") else { return };
    let at = |t: f64| st.d + c.dir * t;
    let x = |d: f64, out: f64| if c.dir > 0. { -out } else { gap_at(c, d) + out };
    let p = |t: f64, out: f64, y: f64| b.coord(at(t), x(at(t), out), y);
    let foot = |t: f64, out: f64| js::min(-2., rail_foot(c, at(t), x(at(t), out), -5., 4., 4.)) - 0.5;
    let mine = |from: f64, to: f64| {
        let d = at((from + to) / 2.);
        d >= a && d < z
    };
    for &Shed { from, to, near, far, eave, ridge, roof, wall, along } in &SHEDS {
        if !mine(from, to) {
            continue;
        }
        let low = foot((from + to) / 2., near);
        let mt = (from + to) / 2.;
        let mo = (near + far) / 2.;
        for (t, o, u, v) in [(from, near, to, near), (from, far, to, far), (from, near, from, far), (to, near, to, far)] {
            b.quad(Mat::BASE, p(t, o, low), p(u, v, low), p(u, v, eave), p(t, o, eave), wall, 1.);
        }
        // Ridge along the track or across it, with the gables closed.
        if along {
            for o in [near, far] {
                let edge = o + if o < mo { -0.6 } else { 0.6 };
                b.quad(
                    Mat::STEEL,
                    p(from - 0.5, edge, eave - 0.1),
                    p(to + 0.5, edge, eave - 0.1),
                    p(to + 0.5, mo, ridge),
                    p(from - 0.5, mo, ridge),
                    roof,
                    1.,
                );
            }
            for t in [from, to] {
                b.quad(Mat::BASE, p(t, near, eave), p(t, far, eave), p(t, mo, ridge), p(t, mo, ridge), wall, 1.);
            }
            for t in js::upto(from + 4., to - 2., 7.) {
                b.box_(Mat::STEEL, at(t), x(at(t), near - 0.03), eave - 1.5, 0.05, 1., 1.9, 0x39454c);
                b.box_(Mat::PAINT, at(t), x(at(t), near - 0.06), eave - 1.5, 0.05, 1.1, 0.08, 0xe4e6e4);
            }
        } else {
            for t in [from, to] {
                let edge = t + if t < mt { -0.6 } else { 0.6 };
                b.quad(
                    Mat::STEEL,
                    p(edge, near - 0.5, eave - 0.1),
                    p(edge, far + 0.5, eave - 0.1),
                    p(mt, far + 0.5, ridge),
                    p(mt, near - 0.5, ridge),
                    roof,
                    1.,
                );
            }
            for o in [near, far] {
                b.quad(Mat::BASE, p(from, o, eave), p(to, o, eave), p(mt, o, ridge), p(mt, o, ridge), wall, 1.);
            }
            for q in [0.25, 0.55, 0.8] {
                let o = near + (far - near) * q;
                let d = at(mt);
                b.pole(Mat::STEEL, d, x(d, o), ridge + 0.35, 0.45, 0.9, 0x5f93b4);
            }
            for o in js::upto(near + 4., far - 2., 6.) {
                b.box_(Mat::STEEL, at(from - 0.04), x(at(from), o), eave - 2., 2., 0.8, 0.05, 0x39454c);
            }
        }
    }
    let [from, to, near, far, band, top] = FACTORY;
    if !mine(from, to) {
        return;
    }
    let d = at((from + to) / 2.);
    let low = foot((from + to) / 2., near);
    let (cream, orange, lime, blue, grey) = (0xefe3bd, 0xd98a45, 0xb7dca0, 0x3f78b4, 0x8f989d);
    // Plain walls: cream below, orange above, and a white corner at the far end.
    let face = |[t, o, u, v]: [f64; 4], y: f64, h: f64, color: u32, lift: f64| {
        b.quad(Mat::BASE, p(t, o - lift, y), p(u, v - lift, y), p(u, v - lift, h), p(t, o - lift, h), color, 1.);
    };
    for side in [[from, near, to, near], [from, near, from, far], [to, near, to, far], [from, far, to, far]] {
        face(side, low, band, cream, 0.);
        face(side, band, top, orange, 0.);
    }
    b.quad(Mat::BASE, p(from, near, top), p(to, near, top), p(to, far, top), p(from, far, top), 0xb9b4a8, 1.);
    face([to - 9., near, to, near], band, top - 1., 0xeeeee6, 0.04);
    // Lime stair tower on the far side of the front.
    let td = at(from + 3.);
    let tx = x(td, far + 4.);
    b.box_(Mat::BASE, td, tx, (low + 14.6) / 2., 8., 14.6 - low, 9., lime);
    // Two framed windows look towards the station.
    for o in [near + 5., near + 12.] {
        let e = at(from - 0.08);
        let q = x(e, o);
        b.box_(Mat::PAINT, e, q, 8.6, 3.4, 3.8, 0.12, 0x2f4a63);
        b.box_(Mat::STEEL, at(from - 0.16), q, 8.6, 2.5, 2.9, 0.08, 0x9fc0d2);
    }
    // Loading bays under a long canopy with blue signs, and fans above them.
    for t in js::upto(from + 5., to - 6., 8.5) {
        let e = at(t);
        let q = |o: f64| x(e, near - o);
        b.box_(Mat::STEEL, e, q(0.05), 1., 0.08, 5.4, 4.6, grey);
        b.box_(Mat::PAINT, e, q(0.1), 5., 0.1, 1.1, 2.6, blue);
        b.box_(Mat::STEEL, at(t + 3.), q(0.5), 8.4, 1., 1.4, 1.1, 0xaebfc9);
    }
    b.box_(Mat::STEEL, d, x(d, near - 1.1), 4.1, 2.2, 0.3, to - from - 6., 0x5c7790);
    b.box_(Mat::CEMENT, d, x(d, near - 0.9), (low - 1.6) / 2., 1.8, -1.6 - low, to - from - 6., 0xc9c7bf);
    for t in [from + 2., (from + to) / 2., to - 10.] {
        b.pole(Mat::STEEL, at(t), x(at(t), near - 0.12), (low + top) / 2., 0.09, top - low, 0xe6e6e0);
    }
}
