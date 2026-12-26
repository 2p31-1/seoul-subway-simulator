//! 청량리역 선로 위의 역사: 인공 지반과 정원, 초록 유리 역사, 상업동, 주차동, 서쪽 기단과 계단.
//!
//! 윤곽과 자리는 OSM 330258689(역사와 지반), 1225865665(주차동), 1025050717(동쪽 차도),
//! 925780061(광장)에서 가져왔다. 모양과 색은 20290(남쪽 상공), 21490·21603(서쪽), 21553·21554
//! (남동쪽), 19905·19348(북서쪽), 53596(북쪽)에서 읽었다. 건물 사이의 경계와 높이는 사진 속
//! 비율로 어림했다. 상점의 이름과 광고는 그리지 않는다.
use crate::course::Platform;
use crate::geom::{Vector3, v3};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, WHITE, random};
use crate::scene::gyeongwon_station::park_car;
use crate::scene::road_models::RoadVehicle;
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::verge::verge_land;

/// South-east corner of the deck and the unit vector of its long side, northwards.
const CORNER: [f64; 2] = [6224.7, -1503.1];
const NORTH: [f64; 2] = [0.537_198, -0.843_456];
/// Top of the deck above the rail, just over the slab that the platforms look up to.
const DECK: f64 = 13.3;
const UNDER: f64 = 12.42;
const PANEL: u32 = 0xc6c5c0;
const TRIM: u32 = 0xdcdcd7;
const GREEN: u32 = 0x1f6f56;
const MESH: u32 = 0x5f9b80;
const STONE: u32 = 0x75604f;
const PAVING: u32 = 0xb5aea2;
const LAWN: u32 = 0x77883f;
const TRELLIS: u32 = 0xdedfdb;

/// `t` runs north along the deck, `w` east across it (the deck lies at `w` < 0), and `y`
/// is the height above the rail.
pub(super) struct Plan<'a> {
    pub b: &'a Batch,
    pub corner: [f64; 2],
    pub north: [f64; 2],
    pub rail: f64,
    pub yaw: f64,
}
pub(super) type Spot = [f64; 3];
#[allow(clippy::too_many_arguments)]
impl Plan<'_> {
    pub fn new(b: &Batch, rail: f64, corner: [f64; 2], north: [f64; 2]) -> Plan<'_> {
        Plan { b, corner, north, rail, yaw: js::atan2(north[0], north[1]) }
    }
    pub fn at(&self, [t, w, y]: Spot) -> Vector3 {
        let ([nx, nz], [x, z]) = (self.north, self.corner);
        v3(x + nx * t - nz * w, self.rail + y, z + nz * t + nx * w)
    }
    /// A block from corner to corner.
    pub fn block(&self, key: Mat, [t, u]: [f64; 2], [w, x]: [f64; 2], [y, h]: [f64; 2], color: u32) {
        let o = self.at([(t + u) / 2., (w + x) / 2., (y + h) / 2.]);
        self.b.block(key, o.x, o.y, o.z, js::abs(x - w), js::abs(h - y), js::abs(u - t), color, self.yaw);
    }
    /// Seen from either side.
    pub fn sheet(&self, key: Mat, p: [Spot; 4], color: u32) {
        let [a, b, c, d] = p.map(|p| self.at(p));
        self.b.quad(key, a, b, c, d, color, 2.);
        self.b.quad(key, d, c, b, a, color, 2.);
    }
    pub fn rod(&self, p: Spot, q: Spot, r: f64, color: u32) {
        self.b.rod(Mat::PAINT, self.at(p), self.at(q), r, color, 2. * r);
    }
    /// A convex slab with the given outline.
    pub fn slab(&self, key: Mat, outline: &[[f64; 2]], [low, high]: [f64; 2], top: u32, side: u32) {
        let n = outline.len();
        for i in 1..n - 1 {
            let fan = |y: f64| [outline[0], outline[i], outline[i + 1], outline[i + 1]].map(|[t, w]| [t, w, y]);
            self.sheet(key, fan(high), top);
            self.sheet(key, fan(low), side);
        }
        self.wall(key, outline, [low, high], side, true);
    }
    /// Upright walls along a line, or right round.
    pub fn wall(&self, key: Mat, line: &[[f64; 2]], [low, high]: [f64; 2], color: u32, round: bool) {
        let n = line.len();
        for i in 0..if round { n } else { n - 1 } {
            let ([t, w], [u, x]) = (line[i], line[(i + 1) % n]);
            self.sheet(key, [[t, w, low], [u, x, low], [u, x, high], [t, w, high]], color);
        }
    }
    /// A curtain wall on a face across (`true`) or along the deck: bars over a pane.
    pub fn curtain(&self, across: bool, face: f64, [a, z]: [f64; 2], [low, high]: [f64; 2], pane: u32, [pitch, storey]: [f64; 2]) {
        let put = |key: Mat, [p, q]: [f64; 2], [y, h]: [f64; 2], out: f64, color: u32| {
            let deep = [face - out, face + out];
            if across { self.block(key, deep, [p, q], [y, h], color) } else { self.block(key, [p, q], deep, [y, h], color) }
        };
        put(Mat::PAINT, [a, z], [low, high], 0.08, pane);
        let n = js::max(1., js::round((z - a) / pitch));
        for i in js::range_to(0., n) {
            let p = a + (z - a) * i / n;
            put(Mat::STEEL, [p - 0.04, p + 0.04], [low, high], 0.16, 0x9fb3aa);
        }
        let n = js::max(1., js::round((high - low) / storey));
        for i in js::range_to(0., n) {
            let y = low + (high - low) * i / n;
            put(Mat::STEEL, [a, z], [y - 0.05, y + 0.05], 0.16, 0x9fb3aa);
        }
    }
}

/// `sign` is the name of the station for the glass front.
pub fn cheongnyangni_house(b: &Batch, st: &Platform, sign: Mat) {
    if !b.course.line.shared {
        return;
    }
    let s = &Plan::new(b, b.course.frame(st.d).y, CORNER, NORTH);
    deck(s);
    garden(s);
    station(s, sign);
    mall(s);
    parking(s);
    podium(s, sign);
}

fn deck(s: &Plan) {
    let south = [[-45.2, -98.3], [-43.5, -9.4], [-31., -2.2], [0., 0.], [0., -128.3], [-45., -127.]];
    let north = [[205., 0.], [249.6, 0.1], [248.8, -85.5], [241.2, -97.4], [224.7, -117.3], [205., -125.1]];
    s.slab(Mat::CEMENT, &south, [UNDER, DECK], PAVING, 0xa7a49d);
    s.slab(Mat::CEMENT, &[[0., 0.], [205., 0.], [205., -125.1], [127., -126.5], [0., -128.3]], [UNDER, DECK], PAVING, 0xa7a49d);
    s.slab(Mat::CEMENT, &north, [UNDER, DECK], PAVING, 0xa7a49d);
    // The road for taxis along the east side, full of parked cars (20290, 21553).
    s.slab(Mat::CEMENT, &[[-44., 0.3], [-31.5, 14.9], [25.8, 20.], [163.5, 17.1], [241.5, 17.], [241.2, 0.3]], [UNDER, DECK], 0x5c5d5e, 0xa7a49d);
    s.wall(Mat::CEMENT, &[[-31.5, 14.9], [25.8, 20.], [163.5, 17.1], [241.5, 17.]], [DECK, DECK + 1.], 0xa9a69f, false);
    let rng = random(117.);
    for t in js::upto(-20., 150., 2.7) {
        if rng.next() < 0.25 {
            continue;
        }
        let paint = [0xe8e7e3, 0xd9dad8, 0x2d2f32, 0x8f9396, 0x55585c][js::floor(rng.next() * 5.) as usize];
        let kind = if rng.next() < 0.3 { RoadVehicle::Suv } else { RoadVehicle::Sedan };
        park_car(s.b, s.at([t, 14.2, DECK + 0.02]), s.yaw + PI / 2. - 0.25, kind, paint);
    }
    // Piers where neither rails nor streets run below (21553, 21554).
    let land = verge_land(&s.b.course);
    let free = land.as_ref().and_then(|l| l.rail_pier_clear.as_ref());
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    for w in [15.5, 1., -16., -31., -46., -60., -124.] {
        for t in js::upto(-38., 240., 15.5) {
            let p = s.at([t, w, 0.]);
            let house = w < -120. && t > -6.;
            if house || !free.is_none_or(|free| free(p.x, p.z, 2.)) {
                continue;
            }
            let foot = js::min(ground.map_or(p.y - 1., |g| g(p.x, p.z)) - s.rail, 0.) - 0.6;
            s.block(Mat::CEMENT, [t - 0.75, t + 0.75], [w - 0.75, w + 0.75], [foot, UNDER], 0xa19e97);
            s.block(Mat::CEMENT, [t - 1., t + 1.], [w - 3., w + 3.], [UNDER - 1.1, UNDER], 0x9a978f);
        }
    }
}

/// Lawns either side of a brick walk, with a round path between them (20290).
fn garden(s: &Plan) {
    let (y, middle) = (DECK, -62.);
    let bed = |t: [f64; 2], w: [f64; 2], h: f64, color: u32| {
        s.block(Mat::CEMENT, [t[0] - 0.15, t[1] + 0.15], [w[0] - 0.15, w[1] + 0.15], [y, y + 0.28], 0xc9c5bb);
        s.block(Mat::BASE, t, w, [y, y + h], color);
    };
    s.block(Mat::BASE, [-39., -10.], [middle - 6.2, middle + 6.2], [y, y + 0.03], 0xb98a72);
    for i in js::range(0., 6.) {
        for k in [-3.1, 3.1] {
            let t = -37. + i * 4.8;
            s.block(Mat::BASE, [t - 1.7, t + 1.7], [middle + k - 2.3, middle + k + 2.3], [y, y + 0.05], if i % 2. == 0. { 0xb5563c } else { 0xc4704e });
        }
    }
    let green = s.b.kit.has(FOLIAGE);
    let rng = random(330.);
    let plant = |t: f64, w: f64, h: f64| {
        if green {
            let p = s.at([t, w, y + 0.2]);
            tree(s.b, p.x, p.y, p.z, h, &rng, 1., true);
        }
    };
    for k in [-1., 1.] {
        // Birches in the two beds inside the round path.
        for (i, wide) in [11., 14., 12., 8.].into_iter().enumerate() {
            let t = -16. - 4. * i as f64;
            let near = middle + k * 7.6;
            let far = near + k * wide;
            bed([t - 4., t], [js::min(near, far), js::max(near, far)], 0.4, 0x6f7f3a);
            for j in js::range(0., 3.) {
                plant(t - 2., near + k * wide * (j + 0.5) / 3., 4.2 + 1.8 * rng.next());
            }
        }
        // Square beds beyond it, with clipped trees along the walks.
        for (i, t) in [-15., -22.5, -31., -38.].into_iter().enumerate() {
            for (j, o) in [28., 40., 52.].into_iter().enumerate() {
                let w = middle + k * (o + 4.5);
                if i > 1 && j == 0 || w > -8. {
                    continue;
                }
                let color = [LAWN, 0x86903f, 0x6c7d3c][(i + 2 * j) % 3];
                bed([t - 5.2, t], [w - 4.3, w + 4.3], 0.45, color);
                // Past the last row the deck ends.
                if i < 3 {
                    plant(t - 6.3, w + k * 5., 2.2);
                }
            }
        }
    }
    // White pickets along the open edges.
    for line in [[[-45., -98.], [-43.5, -9.4]], [[-43.5, -9.4], [-31., -2.2]], [[-31., -2.2], [-9., -0.6]], [[-45., -98.], [-45., -127.]], [[-45., -127.], [-9., -128.]]] {
        let [[t, w], [u, x]] = line;
        for h in [0.15, 0.62, 1.1] {
            s.rod([t, w, y + h], [u, x, y + h], 0.03, 0xe4e5e1);
        }
        let n = js::ceil(js::hypot(&[u - t, x - w]) / 2.);
        for i in js::range_to(0., n) {
            let q = |a: f64, b: f64| a + (b - a) * i / n;
            s.rod([q(t, u), q(w, x), y], [q(t, u), q(w, x), y + 1.1], 0.035, 0xe4e5e1);
        }
    }
}

/// The green glass ticket hall under a white trellis (20290, 21490, 21603).
fn station(s: &Plan, sign: Mat) {
    let (y, front, rear, east, west) = (DECK, -8., 22., -4., -121.);
    let top = y + 16.;
    s.block(Mat::BASE, [front + 0.4, rear], [west + 0.4, east - 0.4], [y, top], 0x35584b);
    // The storeys above overhang the ground floor.
    s.curtain(true, front - 0.2, [west, east], [y + 4.6, top], GREEN, [1.9, 1.9]);
    s.curtain(true, front + 0.2, [west + 9., east - 7.], [y, y + 4.6], 0x274f44, [1.9, 2.3]);
    for (face, to) in [(west - 0.1, rear), (east + 0.1, rear)] {
        s.curtain(false, face, [front, to], [y + 4.6, top], GREEN, [1.9, 1.9]);
        s.curtain(false, face, [front + 3., to], [y, y + 4.6], 0x274f44, [1.9, 2.3]);
    }
    // White louvres before the lower storeys of both wings.
    for [a, z] in [[west + 7.5, -79.], [-47., east - 6.]] {
        for i in js::range(0., 5.) {
            let h = y + 3.4 + 1.25 * i;
            s.block(Mat::PAINT, [front - 0.95, front - 0.3], [a, z], [h, h + 0.5], 0xe7e8e4);
        }
    }
    s.block(Mat::PAINT, [front - 0.4, front + 0.1], [west + 7.5, -90.], [y, y + 3.1], 0xdedfda);
    // Two stair towers of green mesh either side of the tall middle.
    for [a, z] in [[-78., -70.4], [-55.6, -48.]] {
        s.block(Mat::BASE, [front - 4.6, front], [a, z], [y, top + 0.6], 0x2f5f4e);
        s.curtain(true, front - 4.7, [a, z], [y, top + 0.6], 0x3b7a62, [0.95, 1.]);
        for w in [a, z] {
            s.curtain(false, w, [front - 4.6, front], [y, top + 0.6], 0x3b7a62, [0.95, 1.]);
        }
        s.block(Mat::BASE, [front - 4.8, front + 0.2], [a - 0.1, z + 0.1], [top + 0.6, top + 0.85], 0xc9c4b6);
    }
    s.block(Mat::PAINT, [front - 3.4, front], [-70.2, -55.8], [y + 3.4, y + 3.7], 0xcfd8d2);
    s.block(Mat::LAMP, [front - 3., front - 0.4], [-69.6, -56.4], [y + 3.3, y + 3.39], 0xfff2d8);
    // Roof: paving, two lawns, plant and a raised panel for the sun.
    s.block(Mat::CEMENT, [front, rear], [west, east], [top, top + 0.3], 0xa8a294);
    for [a, z] in [[-109., -84.], [-39., -17.]] {
        s.block(Mat::CEMENT, [front + 5.6, rear - 5.6], [a - 0.5, z + 0.5], [top, top + 0.8], 0xbdb9ae);
        s.block(Mat::BASE, [front + 6., rear - 6.], [a, z], [top, top + 0.9], 0x3f7d33);
    }
    s.block(Mat::BASE, [2., 14.], [-78., -72.], [top, top + 2.3], 0xc3c5c1);
    s.block(Mat::BASE, [0., 12.], [-69., -61.], [top, top + 0.4], 0x4f8a37);
    s.sheet(Mat::PAINT, [[0., -54., top + 0.8], [0., -43., top + 0.8], [11., -43., top + 4.4], [11., -54., top + 4.4]], 0x31496b);
    // The trellis leans outwards on struts: three rows of tube tied by a zigzag.
    let sides: [([f64; 2], [f64; 2], [f64; 2]); 3] =
        [([front, west], [front, east], [-1., 0.]), ([front, west], [rear, west], [0., -1.]), ([front, east], [rear, east], [0., 1.])];
    for ([t, w], [u, x], [dt, dw]) in sides {
        let long = js::hypot(&[u - t, x - w]);
        let (lt, lw) = ((u - t) / long, (x - w) / long);
        let p = |along: f64, out: f64| {
            let k = out / 3.2;
            [t + lt * along + dt * out, w + lw * along + dw * out, top + 2.3 + 0.62 * k]
        };
        let ends = |out: f64| if dt == 0. { [-out, long] } else { [-out, long + out] };
        for out in [-5.6, -2.8, 0., 3.2] {
            let [a, z] = ends(out);
            s.rod(p(a, out), p(z, out), 0.11, TRELLIS);
        }
        let n = js::round(long / 2.4);
        for i in js::range_to(0., n) {
            let along = long * i / n;
            s.rod(p(along, -5.6), p(along, 3.2), 0.08, TRELLIS);
            if i < n {
                let next = long * (i + 1.) / n;
                for [a, z] in [[-5.6, -2.8], [0., -2.8], [0., 3.2]] {
                    s.rod(p(along, a), p(next, z), 0.045, TRELLIS);
                }
            }
            if i % 3. == 0. {
                let [a, c, _] = p(along, -0.4);
                s.rod([a, c, top], p(along, 2.6), 0.09, TRELLIS);
                s.rod([a, c, top], p(along, -4.4), 0.09, TRELLIS);
            }
        }
    }
    // Name over the west entrance and over the garden.
    board(s, sign, [[-2., west - 0.32], [16., west - 0.32]], top - 2.4, 0);
    board(s, sign, [[front - 0.5, -106.], [front - 0.5, -88.]], top - 2.4, 1);
}
/// A sign between two points of a face, 5 to 1. The first point lies left as one reads.
fn board(s: &Plan, sign: Mat, [left, right]: [[f64; 2]; 2], y: f64, turn: usize) {
    let [l, r] = if turn == 0 { [right, left] } else { [left, right] };
    let h = js::hypot(&[r[0] - l[0], r[1] - l[1]]) / 10.;
    let p = |[t, w]: [f64; 2], y: f64| s.at([t, w, y]);
    s.b.quad_uv(sign, [(p(l, y - h), [0., 0.]), (p(r, y - h), [1., 0.]), (p(r, y + h), [1., 1.]), (p(l, y + h), [0., 1.])], WHITE);
}

/// The silver department store (19905, 20290, 21553).
fn mall(s: &Plan) {
    let (y, front, rear, east, west) = (DECK, 34., 166., -3., -118.);
    let top = y + 30.;
    let end = 16.;
    // Lawns lie behind a parapet two storeys deep.
    let roof = top - 3.5;
    s.block(Mat::BASE, [front + 1., rear - 1.], [west + 4., east - 1.], [y, roof], PANEL);
    for t in [[front, front + 1.2], [rear - 1.2, rear]] {
        s.block(Mat::BASE, t, [west, east], [y, top], PANEL);
    }
    for t in [[front, front + end], [rear - end, rear]] {
        for w in [[west, west + end], [east - end, east]] {
            s.block(Mat::BASE, t, w, [y, top], PANEL);
            // Plant behind green mesh on every corner.
            s.block(Mat::BASE, [t[0] + 0.5, t[1] - 0.5], [w[0] + 0.5, w[1] - 0.5], [top, top + 4.8], MESH);
            for i in js::range_to(0., 4.) {
                let h = top + 0.1 + 1.15 * i;
                s.block(Mat::PAINT, [t[0] + 0.4, t[1] - 0.4], [w[0] + 0.4, w[1] - 0.4], [h, h + 0.12], 0x89b9a2);
            }
        }
    }
    // Joints of the panels.
    let seam = 0xa9a9a5;
    for h in js::upto(y + 2.4, top, 2.4) {
        for t in [front, rear] {
            s.block(Mat::BASE, [t - 0.02, t + 0.02], [west, east], [h, h + 0.05], seam);
        }
        for w in [west, east] {
            for t in [[front, front + end], [rear - end, rear]] {
                s.block(Mat::BASE, t, [w - 0.02, w + 0.02], [h, h + 0.05], seam);
            }
        }
    }
    for w in js::upto(west + 3.2, east, 3.2) {
        for t in [front, rear] {
            s.block(Mat::BASE, [t - 0.02, t + 0.02], [w, w + 0.05], [y, top], seam);
        }
    }
    // Groups of small panes on the south side, some of them green.
    for (row, h) in [21.4, 16.6].into_iter().enumerate() {
        for (i, w) in js::upto(west + end + 8., east - end - 4., 10.4).enumerate() {
            let green = row == 1 && matches!(i, 3 | 5) || row == 0 && i == 5;
            let color = if green { 0x4f8f5a } else { TRIM };
            s.block(Mat::PAINT, [front - 0.09, front], [w, w + 6.4], [y + h, y + h + 2.1], color);
            for k in js::range(1., 5.) {
                let at = w + 6.4 * k / 5.;
                s.block(Mat::PAINT, [front - 0.12, front], [at - 0.05, at + 0.05], [y + h, y + h + 2.1], PANEL);
            }
        }
    }
    for w in js::upto(west + end + 6., east - end, 12.) {
        s.block(Mat::PAINT, [rear, rear + 0.09], [w, w + 5.], [y + 23., y + 25.4], 0x5f7f80);
    }
    let long = [front + end, rear - end];
    // West: a loggia under the roof, then a curtain of pale slats (19905, 19348).
    let (w, inner) = (west, west + 4.);
    s.block(Mat::BASE, long, [w, inner + 0.5], [top - 3.4, top], PANEL);
    s.curtain(false, inner - 0.1, long, [y + 19.5, top - 3.4], 0x4f9a7d, [2.2, 2.4]);
    s.block(Mat::BASE, long, [w + 0.6, inner], [y, y + 19.5], 0xa9b09f);
    for h in js::upto(y + 5., y + 19.4, 0.72) {
        s.block(Mat::PAINT, long, [w + 0.3, w + 0.62], [h, h + 0.3], 0xc5c7b4);
    }
    let n = js::round((long[1] - long[0]) / 8.4);
    for i in js::range_to(0., n) {
        let t = long[0] + (long[1] - long[0]) * i / n;
        s.block(Mat::BASE, [t - 0.35, t + 0.35], [w + 0.1, w + 0.8], [y, top - 3.4], TRIM);
    }
    // East: green glass from the first floor to just under the parapet (21553).
    s.block(Mat::PAINT, long, [east - 1.2, east - 0.5], [y, top], PANEL);
    s.curtain(false, east - 0.4, [long[0] + 1., long[1] - 1.], [y + 5., top - 5.], 0x8fae9f, [2.6, 2.5]);
    for h in js::upto(top - 4.8, top - 1.4, 0.6) {
        s.block(Mat::PAINT, [long[0] + 1., long[1] - 1.], [east - 0.6, east - 0.3], [h, h + 0.3], 0xa5a59f);
    }
    for t in js::upto(long[0] + 6., long[1] - 4., 9.) {
        s.block(Mat::PAINT, [t, t + 4.4], [east - 0.5, east - 0.35], [y + 0.2, y + 3.2], 0x3f5a55);
    }
    // The garden on the roof, its long grey hall, the round roof and the plant.
    s.block(Mat::CEMENT, [front + 1.2, rear - 1.2], [west + 4.5, east - 1.2], [roof, roof + 0.12], 0xa7a08f);
    for (t, w, color) in [
        ([38., 47.], [-98., -22.], 0x5f7337),
        ([52., 112.], [-50., -22.], 0x8a9446),
        ([52., 74.], [-82., -68.], 0x8a9446),
        ([116., 146.], [-50., -30.], 0x7f8c42),
    ] {
        s.block(Mat::BASE, t, w, [roof, roof + 0.4], color);
    }
    s.block(Mat::BASE, [54., 118.], [-66., -52.], [roof, roof + 5.2], 0x47705f);
    s.block(Mat::PAINT, [53., 119.], [-67., -51.], [roof + 5.2, roof + 5.7], 0x6f7376);
    for t in js::upto(57., 118., 4.) {
        s.block(Mat::PAINT, [t, t + 0.12], [-67., -51.], [roof + 5.7, roof + 5.76], 0x85898b);
    }
    let disc = |k: f64, y: f64| [88. + 8.5 * js::cos(k * PI / 12.), -84. + 8.5 * js::sin(k * PI / 12.), y];
    for k in js::range(0., 24.) {
        s.sheet(Mat::PAINT, [[88., -84., roof + 5.4], [88., -84., roof + 5.4], disc(k, roof + 5.4), disc(k + 1., roof + 5.4)], 0x7b7f81);
        s.sheet(Mat::PAINT, [disc(k, roof + 4.7), disc(k + 1., roof + 4.7), disc(k + 1., roof + 5.4), disc(k, roof + 5.4)], 0xcfd1ce);
        if k % 4. == 0. {
            let [t, w, _] = disc(k, 0.);
            s.rod([t, w, roof], [t, w, roof + 4.8], 0.16, 0xb9bcb9);
        }
    }
    s.block(Mat::BASE, [54., 72.], [-98., -84.], [roof, roof + 4.4], 0xbdbbb4);
    s.block(Mat::BASE, [55., 71.], [-97., -85.], [roof + 4.4, roof + 4.5], 0xb7a48b);
    for t in js::upto(108., 146., 6.4) {
        for w in [-98., -90., -82., -74.] {
            s.block(Mat::BASE, [t, t + 5.], [w, w + 5.6], [roof, roof + 3.], 0xc2c4c1);
            s.block(Mat::PAINT, [t + 0.4, t + 4.6], [w + 0.4, w + 5.2], [roof + 3., roof + 3.1], 0x6f7577);
        }
    }
    let green = s.b.kit.has(FOLIAGE);
    let rng = random(208.);
    for _ in 0..34 {
        let (t, w) = (54. + 56. * rng.next(), -48. + 24. * rng.next());
        if green {
            let p = s.at([t, w, roof + 0.3]);
            tree(s.b, p.x, p.y, p.z, 1.6 + 2.6 * rng.next(), &rng, 1.1, true);
        }
    }
}

/// Six parking levels between pale bands, rounded towards the street (53596).
fn parking(s: &Plan) {
    let outline: [[f64; 2]; 10] = [
        [238.7, -16.1], [170.9, -9.8], [168.1, -128.1], [190.7, -131.1], [200.7, -128.4], [215.8, -122.6], [224.7, -115.7],
        [235.2, -100.8], [237.4, -70.], [238.2, -40.2],
    ];
    let inner = outline.map(|[t, w]| [203. + (t - 203.) * 0.965, -70. + (w + 70.) * 0.98]);
    let (low, storey) = (DECK, 3.);
    s.slab(Mat::BASE, &inner, [low, low + 6. * storey + 1.], 0x7f8182, 0x3b3f41);
    s.slab(Mat::CEMENT, &inner, [low + 6. * storey + 1., low + 6. * storey + 1.2], 0xb3b2ad, 0xb3b2ad);
    for i in js::range(0., 7.) {
        let y = low + 1. + storey * i;
        s.wall(Mat::BASE, &outline, [y, y + 1.55], 0xd3d4cf, true);
    }
    // Piers behind the bands, and the pale blue lift shaft on the north face.
    for i in 0..outline.len() {
        let ([t, w], [u, x]) = (outline[i], outline[(i + 1) % outline.len()]);
        let n = js::ceil(js::hypot(&[u - t, x - w]) / 8.);
        for j in js::range(0., n) {
            let (p, q) = (t + (u - t) * j / n, w + (x - w) * j / n);
            s.block(Mat::BASE, [p - 0.3, p + 0.3], [q - 0.3, q + 0.3], [low, low + 6. * storey + 2.5], 0xc4c5c0);
        }
    }
    s.block(Mat::BASE, [236., 239.4], [-66., -59.], [low, low + 22.5], 0xa9c6d3);
    // Cars on the top level.
    let rng = random(1225.);
    let top = low + 6. * storey + 1.22;
    for t in [178., 194., 210.] {
        for w in js::upto(-110., -24., 2.7) {
            if rng.next() < 0.4 {
                let paint = [0xe8e7e3, 0xd9dad8, 0x2d2f32, 0x8f9396, 0x3d4f6a][js::floor(rng.next() * 5.) as usize];
                park_car(s.b, s.at([t, w, top]), s.yaw, RoadVehicle::Sedan, paint);
            }
        }
    }
}

/// The brown stone terrace towards the square, the great stair and the lift (21490, 21603).
fn podium(s: &Plan, sign: Mat) {
    let land = verge_land(&s.b.course);
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    let foot = |t: f64, w: f64| {
        let p = s.at([t, w, 0.]);
        ground.map_or(-1., |g| g(p.x, p.z) - s.rail)
    };
    let square = foot(5., -165.);
    let base = square - 1.5;
    let outline = [
        [16., -128.2], [16., -164.1], [70.6, -166.6], [87.2, -162.6], [104.1, -152.1], [117.6, -139.1], [127.1, -126.6],
    ];
    s.slab(Mat::BASE, &outline, [base, DECK], PAVING, STONE);
    s.wall(Mat::BASE, &outline[1..], [DECK, DECK + 1.], STONE, false);
    for h in js::upto(square + 1.2, DECK, 1.2) {
        for pair in outline[1..].windows(2) {
            let ([t, w], [u, x]) = (pair[0], pair[1]);
            s.sheet(Mat::BASE, [[t, w - 0.03, h], [u, x - 0.03, h], [u, x - 0.03, h + 0.05], [t, w - 0.03, h + 0.05]], 0x54443a);
        }
    }
    // Glazed shop fronts at the level of the square, without names.
    for t in js::upto(20., 66., 9.) {
        s.block(Mat::PAINT, [t, t + 6.6], [-166.7, -164.], [square + 0.2, square + 4.2], 0x40524f);
        s.block(Mat::STEEL, [t, t + 6.6], [-166.8, -164.], [square + 4.2, square + 4.5], 0xb89a5c);
    }
    let green = s.b.kit.has(FOLIAGE);
    let rng = random(405.);
    for [t, w] in [[30., -156.], [44., -157.], [58., -158.], [72., -156.], [86., -152.], [98., -144.], [110., -135.]] {
        s.block(Mat::BASE, [t - 5., t + 5.], [w - 2., w + 2.], [DECK, DECK + 0.6], STONE);
        if green {
            for j in [-3., 0., 3.] {
                let p = s.at([t + j, w, DECK + 0.5]);
                tree(s.b, p.x, p.y, p.z, 2. + rng.next(), &rng, 1.1, true);
            }
        }
    }
    // The stair climbs east from the square to the deck.
    let (a, z, n) = (-163., -129., 34.);
    let rise = (DECK - square) / n;
    for i in js::range(0., n) {
        let w = a + (z - a) * i / n;
        // The last step reaches in under the paving.
        let h = js::min(square + rise * (i + 1.), DECK - 0.02);
        s.block(Mat::CEMENT, [-1.5, 15.5], [w, z + 1.5], [h - rise - 0.3, h], if i % 12. == 11. { 0x8f9290 } else { 0x7e8482 });
    }
    s.wall(Mat::CEMENT, &[[15.6, a], [15.6, z]], [base, DECK], 0x9b988f, false);
    s.wall(Mat::CEMENT, &[[-1.6, a + 12.], [-1.6, z]], [base, DECK], 0xc3c0b8, false);
    for t in [-1.3, 4.4, 9.8] {
        s.rod([t, a, square + 0.95], [t, z, DECK + 0.95], 0.035, 0xc9cdcd);
    }
    // Glass roofs step down over the escalators along the north side.
    for i in js::range(0., 5.) {
        let w = z - 3.6 - 6.7 * i;
        let h = DECK + 3.6 - (DECK - square) * (i + 0.4) / 5.2;
        s.sheet(Mat::GLASS, [[9.6, w - 3.9, h], [9.6, w + 3.3, h + 0.5], [15.4, w + 3.3, h + 0.5], [15.4, w - 3.9, h]], 0x5f9f8c);
        for t in [9.6, 12.5, 15.4] {
            s.rod([t, w - 3.9, h], [t, w + 3.3, h + 0.5], 0.07, 0x8b9793);
        }
        for t in [10., 15.] {
            s.rod([t, w, h - 4.4], [t, w, h + 0.2], 0.09, 0x8b9793);
        }
    }
    // The lift tower: green glass over a pale stone door.
    let (t, w) = ([-9.5, -2.], [-154., -146.]);
    s.block(Mat::CEMENT, t, w, [base, square + 5.6], 0xc9c7c0);
    s.block(Mat::PAINT, [t[0] + 1.2, t[1] - 1.2], [w[0] - 0.08, w[0]], [square + 0.1, square + 3.3], 0x34504a);
    s.block(Mat::BASE, [t[0] + 0.3, t[1] - 0.3], [w[0] + 0.3, w[1] - 0.3], [square + 5.6, DECK + 4.4], 0x2f5f4e);
    for face in [w[0] + 0.2, w[1] - 0.2] {
        s.curtain(false, face, [t[0] + 0.2, t[1] - 0.2], [square + 5.6, DECK + 4.4], 0x3b7a62, [1.1, 1.4]);
    }
    for face in [t[0] + 0.2, t[1] - 0.2] {
        s.curtain(true, face, [w[0] + 0.2, w[1] - 0.2], [square + 5.6, DECK + 4.4], 0x3b7a62, [1.1, 1.4]);
    }
    s.block(Mat::BASE, t, w, [DECK + 4.4, DECK + 4.7], TRIM);
    s.block(Mat::CEMENT, [-8.5, -3.], [-146., -128.], [DECK - 0.6, DECK - 0.02], 0xb5b2aa);
    board(s, sign, [[-8.9, w[0] + 0.02], [-2.6, w[0] + 0.02]], DECK + 2.6, 0);
}
