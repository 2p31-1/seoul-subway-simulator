//! 회기역 역사를 경의중앙선과 경춘선의 장면에 짓는다. 1호선의 장면에서는 gyeongin.rs가 같은 자리에
//! 같은 크기로 짓는다. 세 노선의 선로 위에 얹힌 회색 판 건물이고, 북쪽에는 역명이 선 탑과 옥상
//! 화단, 남북 양쪽에는 지붕 덮인 계단이 있다.
//!
//! 자리는 seoul-buildings.bin의 윤곽(122 x 56 m), 모양은 27013·28508·19864(북쪽 길), 1175(남쪽),
//! 1439(동쪽 상공)에서 읽었다. 높이는 1호선 모형의 값을 그대로 쓴다.
use super::bridge_hall::deck_reach;
use super::cheongnyangni_house::Plan;
use super::gyeongin_halls::SLAB;
use super::hoegi_stair::hoegi_stair;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, random};
use crate::scene::seoul_facades::potted;
use crate::scene::signs::Signs;
use crate::scene::turnout::platform_access;
use crate::scene::wayside::cross_section;

const PANEL: Mat = mat("front-panel");
/// Centre of the footprint and the unit vector of its long side, eastwards.
const CENTRE: [f64; 2] = [7081., -2648.];
const EAST: [f64; 2] = [0.838_105, -0.545_509];
/// Half the length, and the faces to the north and the south.
const HALF: f64 = 61.;
const NORTH: f64 = -20.6;
const SOUTH: f64 = 29.2;
/// The tower before the north face: its ends along the building and its front.
const TOWER: [f64; 2] = [-37., -28.7];
const TOWER_FRONT: f64 = -29.2;
const TOP: f64 = 14.6;
/// The streets on both sides, below the rail.
const STREET: f64 = -1.7;
const WALL: u32 = 0xd3d5d1;
const TRIM: u32 = 0xbfc1bc;
const GLASS: u32 = 0x587d88;
const PIER: u32 = 0xc6c5bd;

/// The part of a line of the national railway that runs below the building.
struct Below(Option<[f64; 2]>);
pub fn below_hoegi(c: &Course, d: f64) -> bool {
    let below = c.memo.peek(|| {
        let own = matches!(&*c.line.code, "Kc" | "Kf") && c.line.shared;
        let st = c.stations.iter().find(|st| own && st.stop.code == "K118");
        Below(st.map(|st| {
            let ends = [-1., 1.].map(|s| {
                let [x, z] = [0, 1].map(|i| CENTRE[i] + s * HALF * EAST[i]);
                cross_section(c, x, z, st.d).0
            });
            [js::min(ends[0], ends[1]), js::max(ends[0], ends[1])]
        }))
    });
    below.0.is_some_and(|[a, z]| d > a - 0.6 && d < z + 0.6)
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    North,
    South,
    East,
    West,
}
struct House<'a> {
    s: Plan<'a>,
}
impl House<'_> {
    /// A sheet on a face, seen from outside only. `span` runs east or south.
    fn sheet(&self, key: Mat, side: Side, face: f64, [p, q]: [f64; 2], [low, high]: [f64; 2], color: u32, out: f64) {
        let ends = match side {
            Side::South => [[p, face + out], [q, face + out]],
            Side::North => [[q, face - out], [p, face - out]],
            Side::East => [[face + out, q], [face + out, p]],
            Side::West => [[face - out, p], [face - out, q]],
        };
        let at = |i: usize, y: f64| self.s.at([ends[i][0], ends[i][1], y]);
        self.s.b.quad(key, at(0, low), at(1, low), at(1, high), at(0, high), color, 2.4);
    }
    /// Panels with a row of windows between dark fins (28508).
    fn storey(&self, side: Side, face: f64, span: [f64; 2], [low, high]: [f64; 2]) {
        let n = js::max(1., js::floor((span[1] - span[0]) / 4.6));
        let bay = (span[1] - span[0]) / n;
        for i in js::range(0., n) {
            let p = span[0] + bay * i;
            // Every sixth bay is a blind panel.
            if i % 6. != 4. {
                self.sheet(Mat::STEEL, side, face, [p + 0.55, p + bay - 0.55], [low, high], GLASS, 0.05);
                let mid = p + bay / 2.;
                self.sheet(Mat::BASE, side, face, [mid - 0.04, mid + 0.04], [low, high], 0xc9cecd, 0.08);
            }
            let fin = [p - 0.13, p + 0.13];
            let y = [low - 0.7, high + 0.9];
            match side {
                Side::North => self.s.block(Mat::BASE, fin, [face - 0.35, face], y, 0x6c6a63),
                Side::South => self.s.block(Mat::BASE, fin, [face, face + 0.35], y, 0x6c6a63),
                Side::East => self.s.block(Mat::BASE, [face, face + 0.35], fin, y, 0x6c6a63),
                Side::West => self.s.block(Mat::BASE, [face - 0.35, face], fin, y, 0x6c6a63),
            }
        }
    }
}

/// `deck` holds the edges of the hall of this line, which has a floor of its own.
pub fn hoegi_house(b: &Batch, st: &Platform, labels: &Signs, deck: (f64, f64)) {
    let c = &*b.course;
    if st.stop.code != "K118" || !matches!(&*c.line.code, "Kc" | "Kf") || !c.line.shared || b.part {
        return;
    }
    let h = House { s: Plan::new(b, c.frame(st.d).y, CENTRE, EAST) };
    let s = &h.s;
    // Along and across the building for a place on the line.
    let plan = |d: f64, x: f64| {
        let p = b.coord(d, x, 0.);
        let (u, v) = (p.x - CENTRE[0], p.z - CENTRE[1]);
        [u * EAST[0] + v * EAST[1], v * EAST[0] - u * EAST[1]]
    };

    // The slab, left open over the stairs of the hall of this line.
    let (y, tone) = ([SLAB + 0.04, SLAB + 1.1], 0x8b8984);
    let long = [-HALF, HALF];
    let across = [NORTH, SOUTH];
    if let Some([from, to]) = deck_reach(c, st) {
        let o = platform_access(c, st);
        let corners = [(from, deck.0 - 1.3), (from, deck.1 + 1.3), (to, deck.0 - 1.3), (to, deck.1 + 1.3)].map(|(d, x)| plan(o + d, x));
        let [t, w] = [0, 1].map(|i| {
            let row = corners.map(|p| p[i]);
            [js::min_of(row), js::max_of(row)]
        });
        let t = t.map(|v| js::max(-HALF, js::min(HALF, v)));
        let w = w.map(|v| js::max(NORTH, js::min(SOUTH, v)));
        for (p, q) in [([-HALF, t[0]], across), ([t[1], HALF], across), (t, [NORTH, w[0]]), (t, [w[1], SOUTH])] {
            if p[1] - p[0] > 0.1 && q[1] - q[0] > 0.1 {
                s.block(Mat::CEMENT, p, q, y, tone);
            }
        }
    }

    // Walls over the tracks, and down to the street in the north.
    for (side, face, span) in [(Side::North, NORTH, long), (Side::South, SOUTH, long), (Side::East, HALF, across), (Side::West, -HALF, across)] {
        // The street falls by two metres towards the east.
        let foot = if side == Side::North { STREET - 2.4 } else { SLAB };
        h.sheet(PANEL, side, face, span, [foot, TOP], WALL, 0.);
        h.sheet(Mat::BASE, side, face, span, [SLAB + 0.2, SLAB + 0.55], TRIM, 0.04);
        let row = [10.2, 12.4];
        match side {
            // Covered stairs and the tower stand before parts of the north face.
            Side::North => {
                h.storey(side, face, [-59., TOWER[0] - 7.], row);
                h.storey(side, face, [TOWER[1] + 1., 59.], row);
            }
            _ => h.storey(side, face, [span[0] + 2., span[1] - 2.], row),
        }
    }
    // Rooms behind the shops of the street give the wall its depth where it ends.
    s.block(PANEL, [20., HALF - 0.02], [NORTH + 0.02, NORTH + 5.], [STREET - 2.4, SLAB + 0.04], WALL);
    s.block(Mat::BASE, [-HALF - 0.15, HALF + 0.15], [NORTH - 0.15, SOUTH + 0.15], [TOP, TOP + 0.3], 0xa9aca6);
    // Parapet with a rail, and the frame along the southern edge (1175).
    for w in [NORTH, SOUTH] {
        s.block(Mat::BASE, long, [w - 0.14, w + 0.14], [TOP + 0.3, TOP + 0.85], WALL);
        s.block(Mat::STEEL, long, [w - 0.03, w + 0.03], [TOP + 1.3, TOP + 1.36], 0x8f9698);
        for t in js::through(-HALF + 1., HALF - 1., 3.) {
            s.block(Mat::STEEL, [t - 0.03, t + 0.03], [w - 0.03, w + 0.03], [TOP + 0.85, TOP + 1.3], 0x8f9698);
        }
    }
    for t in js::through(-HALF + 2., HALF - 2., 9.) {
        s.block(Mat::BASE, [t - 0.2, t + 0.2], [SOUTH - 4.6, SOUTH - 4.2], [TOP + 0.3, TOP + 2.7], TRIM);
        s.block(Mat::BASE, [t - 0.2, t + 0.2], [SOUTH - 4.6, SOUTH + 0.5], [TOP + 2.7, TOP + 3.05], TRIM);
    }
    for w in [SOUTH - 4.4, SOUTH + 0.3] {
        s.block(Mat::BASE, [-HALF + 1.6, HALF - 1.6], [w - 0.2, w + 0.2], [TOP + 3.05, TOP + 3.4], TRIM);
    }
    for [t, w, u, v, y] in [[-20., 6., 10., 7., 2.6], [14., 10., 14., 6., 2.], [40., -4., 8., 8., 2.9], [34., 16., 6., 5., 1.7]] {
        s.block(Mat::BASE, [t - u / 2., t + u / 2.], [w - v / 2., w + v / 2.], [TOP + 0.3, TOP + 0.3 + y], 0xbec0bb);
    }

    // The tower with the name, and the glazed shaft behind it (27013).
    let [a, z] = TOWER;
    let high = TOP + 2.;
    s.block(PANEL, TOWER, [TOWER_FRONT, NORTH + 3.], [STREET, high], WALL);
    s.block(Mat::BASE, [a - 0.1, z + 0.1], [TOWER_FRONT - 0.1, NORTH + 3.1], [high, high + 0.3], TRIM);
    h.sheet(Mat::STEEL, Side::North, TOWER_FRONT, [a + 0.8, z - 0.8], [9.4, 11.4], GLASS, 0.05);
    for t in js::through(a + 0.8, z - 0.8, 1.675) {
        h.sheet(Mat::BASE, Side::North, TOWER_FRONT, [t - 0.05, t + 0.05], [9.4, 11.4], 0xb9bfbe, 0.08);
    }
    // Buses turn below the eastern foot of the tower.
    h.sheet(Mat::RUBBER, Side::North, TOWER_FRONT, [z - 3.6, z - 0.4], [STREET, STREET + 4.4], 0x2f3231, 0.04);
    h.sheet(PANEL, Side::North, NORTH, [-27., 58.], [STREET, STREET + 0.9], 0xa9aaa5, 0.05);
    for t in js::upto(-24., 54., 9.) {
        h.sheet(Mat::RUBBER, Side::North, NORTH, [t, t + 6.4], [STREET, STREET + 3.6], 0x3b4142, 0.07);
        h.sheet(Mat::BASE, Side::North, NORTH, [t, t + 6.4], [STREET + 3.6, STREET + 4.3], 0x8a8d88, 0.09);
    }
    s.block(Mat::STEEL, [a - 5.4, a - 0.4], [NORTH - 0.6, NORTH + 4.], [11.2, high + 0.4], GLASS);
    for y in js::through(11.2, high + 0.4, 1.9) {
        s.block(Mat::BASE, [a - 5.46, a - 0.4], [NORTH - 0.66, NORTH + 4.06], [y - 0.05, y + 0.05], 0x5f6d70);
    }
    for t in [-37.4, -39.9, -42.4] {
        s.block(Mat::BASE, [t - 0.06, t + 0.06], [NORTH - 0.68, NORTH + 4.08], [11.2, high + 0.4], 0x5f6d70);
    }
    // Blue board on the roof of the tower, square to its front.
    let (t, w, y) = ((a + z) / 2., TOWER_FRONT + 1.4, high + 0.6);
    s.block(Mat::PAINT, [t - 3.6, t + 3.6], [w - 0.3, w + 0.3], [y, y + 2.5], 0x2f6fa6);
    for k in [-2.6, 2.6] {
        s.block(Mat::STEEL, [t + k - 0.08, t + k + 0.08], [w - 0.1, w + 0.1], [high + 0.2, y], 0x7d8486);
    }
    let name = |side: Side, face: f64, t: f64| h.sheet_whole(labels.exterior, side, face, [t - 3.4, t + 3.4], y + 1.25);
    name(Side::North, w - 0.3, t);
    name(Side::South, w + 0.3, t);
    // The same over the southern front (1175).
    s.block(Mat::PAINT, [-31.6, -24.4], [SOUTH - 0.3, SOUTH + 0.3], [TOP + 0.6, TOP + 3.1], 0x24544f);
    h.sheet_whole(labels.exterior, Side::South, SOUTH + 0.3, [-31.4, -24.6], TOP + 1.85);

    // Planting along the northern edge of the roof, west of the shaft.
    let rng = random(118.);
    s.block(Mat::BASE, [-59., -44.], [NORTH + 0.4, NORTH + 2.6], [TOP + 0.3, TOP + 0.8], 0x7c7a72);
    for t in js::upto(-58., -44.5, 1.5) {
        let p = s.at([t + rng.next() * 0.6, NORTH + 1.1 + rng.next() * 0.9, TOP + 0.75]);
        potted(b, p, 1.5 + rng.next() * 1.7, &rng, 1.5 + rng.next() * 0.7);
    }

    // Stone piers and a low wall below the south side, beside the tracks (1175).
    h.sheet(PANEL, Side::South, SOUTH, long, [STREET, STREET + 2.2], WALL, 0.);
    for t in js::through(-HALF + 0.9, HALF - 0.9, 8.6) {
        if !(-56. ..-27.).contains(&t) {
            s.block(PANEL, [t - 0.85, t + 0.85], [SOUTH - 0.7, SOUTH + 0.4], [STREET, SLAB], PIER);
        }
    }
    // Covered stairs: they go down to the right of somebody who faces the building.
    for (t, w) in [(-38.4, NORTH), (-53.6, SOUTH)] {
        let o = s.at([t, w, 0.]);
        let (d, x) = cross_section(c, o.x, o.z, st.d);
        let gap = plan(d, x)[1] - plan(d, x - 1.)[1];
        // The side of the line on which the street lies.
        let out = if (gap > 0.) == (w > 0.) { 1. } else { -1. };
        // The wall is straight while the line may bend.
        let edge = |d: f64| {
            let [_, near] = plan(d, x);
            x + (w - near) * js::sign(gap)
        };
        hoegi_stair(b, d, 0., out, SLAB + 1.16, &edge, None);
    }
}
impl House<'_> {
    /// A whole picture five times as wide as high, upright on a face.
    fn sheet_whole(&self, key: Mat, side: Side, face: f64, [p, q]: [f64; 2], y: f64) {
        let (half, out) = ((q - p) / 10., 0.03);
        let (e, f, w) = if side == Side::South { (p, q, face + out) } else { (q, p, face - out) };
        let at = |t: f64, y: f64| self.s.at([t, w, y]);
        let ring = [(at(e, y - half), [0., 0.]), (at(f, y - half), [1., 0.]), (at(f, y + half), [1., 1.]), (at(e, y + half), [0., 1.])];
        self.s.b.quad_uv(key, ring, crate::scene::geometry::WHITE);
    }
}
