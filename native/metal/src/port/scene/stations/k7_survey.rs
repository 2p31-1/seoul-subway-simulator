//! Line 7 from Jangam to Seongnam: parts found by comparing the stations with
//! their photographs. Numbers are photographs in the ledger. The plan of the
//! halls is the shared one of concourse.rs, their finish that of concourse.json.
//! Places and sizes are estimates, words and pictures are our own.
use super::exit_form::{Site, TINTED};
use super::hall_fittings::print;
use super::line2_halls::Upper;
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, MOUTH_WIDTH, rect, write};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

/// Every piece keeps to one of these walls: left and right as seen from the
/// stairs, and the one between both ways out.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Face {
    Left,
    Right,
    End,
}
use Face::*;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "K7"
}

/// Dark stone in a square round the foot of every column of Madeul (20162,
/// 41201, 41205).
pub fn island(b: &Batch, id: &str, [d, x, f]: [f64; 3]) {
    if ours(b) && id == "712" {
        b.face(Mat::BASE, d, x, f + 0.004, 1.7, 1.7, 0., 0x3b3d40, -HALF);
    }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let mut room = Room::new(b, upper);
    match id {
        "714" => junggye(&mut room),
        "715" => hagye(&mut room),
        _ => {}
    }
}

/// Junggye: white frames in steps along the upper walls over a thin purple line
/// (32050, 38543, 38545, 41941, 41942) and a truss over the stairs (32050, 32051,
/// 41942).
fn junggye(room: &mut Room) {
    // Telephones 38539, photograph booth 38540, blank notice board 38543.
    if let Some(s) = room.slot(End, 0., 0.9) {
        s.phone(-0.22);
        s.phone(0.22);
    }
    if let Some(s) = room.slot(Left, -9., 1.7) {
        s.photo_booth(0xd9dcdd, "#c43b40");
    }
    if let Some(s) = room.hang(Right, -8.5, 1.9) {
        s.notice([1.8, 1.2]);
    }
    for (face, x, s) in [(Left, room.left, 1.), (Right, room.right, -1.)] {
        room.band(face, x, s, [1.235, 1.265], 0.006, Mat::PAINT, 0x7d5a68);
        // One in every bay of 2.5 m that nothing else fills.
        let (from, to) = (room.a + 1.2, room.z - 1.2);
        for d in js::upto(from, to, 2.5) {
            if room.free(face, d, 0.8) {
                room.frame(face, d);
            }
        }
    }
    room.truss();
}

/// Hagye: ribbed steel bands along the tiles at both heights (38528, 38529,
/// 38531, 32047), a round seat (35065) and a few machines.
fn hagye(room: &mut Room) {
    for (face, x, s) in [(Left, room.left, 1.), (Right, room.right, -1.)] {
        for h in [1., 2.1] {
            room.band(face, x, s, [h - 0.1, h + 0.1], 0.006, Mat::STEEL, 0x9ea3a5);
            for k in [-0.075, 0., 0.075] {
                room.band(face, x, s, [h + k - 0.022, h + k + 0.022], 0.018, Mat::STEEL, 0xb9bec0);
            }
        }
    }
    // 38528.
    if let Some(s) = room.slot(Right, -8., 0.5) {
        s.phone(0.);
    }
    // 38534.
    if let Some(s) = room.slot(Left, -1.65, 0.8) {
        s.adjuster();
    }
    // 38532.
    if let Some(s) = room.slot(Left, -9., 1.7) {
        s.photo_booth(0xb5322f, "#f3efe8");
    }
    // 38531.
    if let Some(s) = room.slot(Right, -10.5, 1.24) {
        s.nursery();
    }
    room.round_seat();
}

/// The hall and what is still free along its walls.
pub(super) struct Room<'a> {
    b: &'a Batch,
    y: f64,
    top: f64,
    a: f64,
    z: f64,
    gate: f64,
    left: f64,
    right: f64,
    well: [f64; 2],
    bare: &'a dyn Fn(f64, f64, usize) -> bool,
    hall: &'a Hall,
    posts: &'a [[f64; 4]],
    /// Ends of each wall, and what has a place on it.
    span: [[f64; 2]; 3],
    taken: [Vec<[f64; 2]>; 3],
}
impl<'a> Room<'a> {
    pub(super) fn new(b: &'a Batch, upper: &Upper<'a>) -> Self {
        let &Hall { y, a, z, gate, left, right, well, mouths: [p, q], .. } = upper.hall;
        let at = |d: f64, half: f64| [gate + d - half, gate + d + half];
        // As concourse.rs hangs them: gates, ticket machines, extinguishers, the
        // network map and advertisements, on the right also the staff room.
        let near = vec![at(0., 0.72), at(4.45, 1.95), at(7.6, 0.2), at(9.6, 2.3), at(-3.4, 0.85), at(-5.5, 0.85), at(-6.6, 0.2)];
        let far = vec![at(0., 0.72), at(-4.4, 2.3), at(5.6, 0.85), at(7.7, 0.85), at(9.8, 0.85), at(11.9, 0.85), [z - 4.95, z]];
        let edge = MOUTH_WIDTH / 2. + 0.12;
        Room {
            b,
            y,
            top: upper.top,
            a,
            z,
            gate,
            left,
            right,
            well,
            bare: upper.bare,
            hall: upper.hall,
            posts: upper.posts,
            span: [[a + 0.12, z - 0.3], [a + 0.12, z - 0.3], [p + edge, q - edge]],
            taken: [near, far, vec![]],
        }
    }
    fn free(&self, face: Face, c: f64, half: f64) -> bool {
        let i = face as usize;
        let [lo, hi] = self.span[i];
        c - half >= lo && c + half <= hi && self.taken[i].iter().all(|&[u, v]| c + half <= u || c - half >= v) && (face == End || (self.bare)(c, half, i))
    }
    /// The free place next to `near`, which counts from the gates, or on the
    /// end wall from its middle. 바닥에 서는 물건의 자리라 계단의 구멍을 비킨다.
    pub(super) fn slot(&mut self, face: Face, near: f64, wide: f64) -> Option<Spot<'a>> {
        self.find(face, near, wide, true)
    }
    /// 벽에 거는 얇은 판의 자리. 계단 위의 벽에도 걸린다.
    pub(super) fn hang(&mut self, face: Face, near: f64, wide: f64) -> Option<Spot<'a>> {
        self.find(face, near, wide, false)
    }
    fn find(&mut self, face: Face, near: f64, wide: f64, stands: bool) -> Option<Spot<'a>> {
        let i = face as usize;
        let half = wide / 2. + 0.04;
        let [lo, hi] = self.span[i];
        let near = near + if face == End { (lo + hi) / 2. } else { self.gate };
        let mut best: Option<f64> = None;
        for c in js::upto(lo + half, hi - half, 0.05) {
            let over = || stands && face != End && self.hall.over_stairs(c, half, i);
            if best.is_none_or(|o| js::abs(c - near) < js::abs(o - near)) && self.free(face, c, half) && !over() {
                best = Some(c);
            }
        }
        let at = best?;
        self.taken[i].push([at - half, at + half]);
        let line = match face {
            Left => self.left,
            Right => self.right,
            End => self.z,
        };
        Some(Spot { b: self.b, y: self.y, face, at, line })
    }
    /// A strip along a wall, `thick` proud of it, open where a shop opens.
    #[allow(clippy::too_many_arguments)]
    fn band(&self, face: Face, x: f64, s: f64, [low, high]: [f64; 2], thick: f64, key: Mat, color: u32) {
        let &Room { b, y, a, z, .. } = self;
        let line = [P(x, y + low), P(x + s * thick, y + low), P(x + s * thick, y + high), P(x, y + high)];
        const STEP: f64 = 0.25;
        let mut from: Option<f64> = None;
        for d in js::upto(a, z - STEP, STEP) {
            let open = !(self.bare)(d + STEP / 2., STEP / 2., face as usize);
            match (open, from) {
                (false, None) => from = Some(d),
                (true, Some(u)) => {
                    b.sweep(key, u, d, &line, color, 1., 3.2);
                    from = None;
                }
                _ => {}
            }
        }
        if let Some(u) = from {
            b.sweep(key, u, z, &line, color, 1., 3.2);
        }
    }
    /// Three white panels, each smaller than the one behind it, with a
    /// loudspeaker in the middle.
    fn frame(&self, face: Face, d: f64) {
        let spot = Spot { b: self.b, y: self.y, face, at: d, line: if face == Left { self.left } else { self.right } };
        let (low, high) = (1.5, self.top - self.y - 0.08);
        let (mid, tall) = ((low + high) / 2., high - low);
        for (k, color) in [(1., 0xeeeeea), (0.76, 0xf3f3f0), (0.52, 0xf7f7f4)] {
            let out = 0.05 * js::round((1. - k) / 0.24);
            spot.block(Mat::PAINT, [0., mid, out], [1.5 * k, tall * k, 0.05], color);
        }
        spot.block(Mat::PAINT, [0., mid, 0.15], [0.2, 0.2, 0.06], 0x9b9ea0);
    }
    /// Pale rods under a dark ceiling, over the opening of the stairs.
    fn truss(&self) {
        let &Room { b, y, top, left, right, well: [w0, w1], .. } = self;
        let (low, high) = (top - 0.34, top - 0.07);
        if low < y + 2.55 {
            return;
        }
        let (u, v, l, r) = (w0 + 0.3, w1 - 0.2, left + 1.2, right - 1.2);
        if v - u < 2.4 || r - l < 2.4 {
            return;
        }
        b.sweep(Mat::PAINT, u, v, &[P(l, top - 0.004), P(r, top - 0.004)], 0x35322f, 1., 3.2);
        let (n, m) = (js::round((v - u) / 1.3), js::round((r - l) / 1.3));
        let (long, wide) = ((v - u) / n, (r - l) / m);
        let bar = |p: Vector3, q: Vector3, thick: f64| b.rod(Mat::PAINT, p, q, thick, 0xa9a39a, 0.);
        let foot = |i: f64, j: f64| b.coord(u + i * long, l + j * wide, low);
        for i in js::range(0., n + 1.) {
            for j in js::range(0., m + 1.) {
                if i < n {
                    bar(foot(i, j), foot(i + 1., j), 0.02);
                }
                if j < m {
                    bar(foot(i, j), foot(i, j + 1.), 0.02);
                }
                if i < n && j < m {
                    let head = b.coord(u + (i + 0.5) * long, l + (j + 0.5) * wide, high);
                    for (p, q) in [(i, j), (i + 1., j), (i, j + 1.), (i + 1., j + 1.)] {
                        bar(foot(p, q), head, 0.014);
                    }
                }
            }
        }
    }
    /// Eight-sided seat with a white top round a box of brown boards. It stands
    /// clear of the columns and the ways out.
    pub(super) fn round_seat(&mut self) {
        const OUT: f64 = 0.8;
        let Some(s) = self.slot(Left, 14., 1.9) else { return };
        let (b, y) = (self.b, self.y);
        let (d, x) = (s.at, self.left + 1.25);
        let clear = self.posts.iter().all(|p| (p[0] - d).hypot(p[1] - x) > p[2] + OUT + 0.3);
        if !clear || d < self.gate + 2.5 || d + 3. > self.z {
            return;
        }
        b.octagon(Mat::STEEL, d, x, y + 0.08, 0.5, 0.16, 0x8f9496);
        b.octagon(Mat::PAINT, d, x, y + 0.28, OUT, 0.24, 0x5a2620);
        b.octagon(Mat::PAINT, d, x, y + 0.415, OUT - 0.02, 0.03, 0xf1f2f0);
        b.octagon(Mat::PAINT, d, x, y + 0.6, 0.36, 0.36, 0x5a2620);
        b.octagon(Mat::PAINT, d, x, y + 0.79, 0.34, 0.02, 0xe6e7e5);
    }
}

/// A place on a wall. `u` runs to the right of somebody who looks at it, `out`
/// into the room.
pub(super) struct Spot<'a> {
    pub(super) b: &'a Batch,
    pub(super) y: f64,
    face: Face,
    at: f64,
    line: f64,
}
impl Spot<'_> {
    /// Distance along the hall and place across it. On tracks that run on the
    /// right the layout is turned over, and `u` with it: the tree of S411 has its
    /// black boughs on the left (38440, 41418, 45260).
    pub(super) fn place(&self, u: f64, out: f64) -> [f64; 2] {
        let u = u * self.b.layout_sign(if matches!(self.face, Left | Right) { self.at } else { self.line });
        match self.face {
            Left => [self.at + u, self.line + out],
            Right => [self.at - u, self.line - out],
            End => [self.line - out, self.at + u],
        }
    }
    /// A box whose back is `out` before the wall. `size` is width, height and depth.
    pub(super) fn block(&self, key: Mat, [u, h, out]: [f64; 3], [wide, high, deep]: [f64; 3], color: u32) {
        let [d, x] = self.place(u, out + deep / 2.);
        let (w, l) = if self.face == End { (wide, deep) } else { (deep, wide) };
        self.b.box_(key, d, x, self.y + h, w, high, l, color);
    }
    pub(super) fn face(&self, key: Mat, [u, h, out]: [f64; 3], [wide, high]: [f64; 2]) {
        let [d, x] = self.place(u, out);
        let yaw = match self.face {
            Left => HALF,
            Right => -HALF,
            End => 0.,
        };
        self.b.face(key, d, x, self.y + h, wide, high, yaw, WHITE, 0.);
    }
    /// A grey telephone on the wall.
    pub(super) fn phone(&self, u: f64) {
        self.block(Mat::PAINT, [u, 1.38, 0.02], [0.3, 0.5, 0.12], 0x8d9498);
        self.block(Mat::RUBBER, [u - 0.08, 1.4, 0.14], [0.07, 0.26, 0.05], 0x22262a);
        self.block(Mat::PAINT, [u - 0.02, 1.2, 0.14], [0.12, 0.08, 0.012], 0xe08a2a);
    }
    /// The steel machine that settles fares.
    pub(super) fn adjuster(&self) {
        let key = print(self.b, "Line 7 fare adjuster", 336., 768., 1., |p| {
            rect(p, "#b1b6b8", 0., 0., 336., 768.);
            rect(p, "#24509a", 0., 0., 336., 66.);
            write(p, "교통카드 정산 · 충전", 168., 35., 30., 312., "#fff", 700);
            rect(p, "#22272b", 40., 100., 256., 200.);
            rect(p, "#dfe7ea", 58., 118., 220., 164.);
            rect(p, "#c22f35", 44., 336., 92., 62.);
            rect(p, "#e2b43a", 176., 336., 112., 62.);
            rect(p, "#24282b", 60., 460., 216., 44.);
        });
        self.block(Mat::STEEL, [0., 0.97, 0.02], [0.78, 1.94, 0.5], 0xaeb3b5);
        self.face(key, [0., 0.97, 0.526], [0.76, 1.88]);
    }
    /// A booth for passport photographs with a curtain on one side.
    pub(super) fn photo_booth(&self, color: u32, head: &str) {
        let ink = if head == "#f3efe8" { "#b5322f" } else { "#fff" };
        let title = print(self.b, &format!("Line 7 photo booth {head}"), 768., 128., 1.1, |p| {
            rect(p, head, 0., 0., 768., 128.);
            write(p, "즉석 증명사진", 384., 66., 74., 700., ink, 700);
        });
        self.block(Mat::PAINT, [0., 0.98, 0.02], [1.6, 1.96, 0.72], color);
        self.face(title, [0., 1.8, 0.746], [1.5, 0.25]);
        // The curtain is on the right (38540, 36099, 37184, 39720).
        self.block(Mat::PAINT, [0.36, 0.98, 0.74], [0.7, 1.3, 0.02], 0x3a3f46);
        self.block(Mat::RUBBER, [-0.42, 1.3, 0.74], [0.46, 0.4, 0.012], 0x1b1f22);
        self.block(Mat::LIGHT, [-0.42, 1.3, 0.752], [0.4, 0.34, 0.004], 0xcfdde2);
        self.block(Mat::RUBBER, [-0.42, 0.72, 0.74], [0.3, 0.14, 0.012], 0x24282b);
    }
    /// An empty pale green board in a steel frame.
    fn notice(&self, [wide, high]: [f64; 2]) {
        self.block(Mat::STEEL, [0., 1.6, 0.], [wide, high, 0.05], 0x7d8385);
        self.block(Mat::PAINT, [0., 1.6, 0.05], [wide - 0.12, high - 0.12, 0.006], 0xc3d6cb);
    }
    /// The brown door of the nursing room.
    fn nursery(&self) {
        let title = print(self.b, "Line 7 nursing room", 512., 128., 1.05, |p| {
            rect(p, "#6b4a38", 0., 0., 512., 128.);
            write(p, "수유실", 256., 66., 72., 470., "#fff", 700);
        });
        self.block(Mat::PAINT, [0., 1.07, 0.], [1.16, 2.14, 0.05], 0x6b4a38);
        self.block(Mat::PAINT, [0., 1.02, 0.05], [0.9, 2.02, 0.03], 0x8a6550);
        self.block(Mat::STEEL, [0.36, 1.02, 0.08], [0.03, 0.3, 0.04], 0xb4b9bb);
        self.block(Mat::RUBBER, [0., 2.32, 0.02], [0.9, 0.24, 0.06], 0x24282b);
        self.face(title, [0., 2.32, 0.086], [0.86, 0.215]);
    }
}

/// A flat piece seen from either side.
pub(super) fn both(b: &Batch, key: Mat, [p, q, r, s]: [Vector3; 4], color: u32) {
    b.quad(key, p, q, r, s, color, 1.);
    b.quad(key, s, r, q, p, color, 1.);
}

/// Exits that share the name of the underpass below Dongil-ro.
pub fn underpass_exit(station: &str, exit: &str) -> bool {
    !WEB_LOOK && station == "마들" && matches!(exit, "7" | "8")
}
/// Exits with a roof of this file.
pub fn own_roof(station: &str, exit: &str) -> bool {
    underpass_exit(station, exit) || !WEB_LOOK && station == "노원" && exit == "3"
}
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    if e.station == "노원" { bent_glass(b, e, s) } else { underpass(b, e, s) }
}

/// Exit 3 of Nowon: green glass on dark ribs, level behind a grey lip and then
/// bent down to the far end, between two granite posts (19917). 41236 shows
/// the same roof close by without its number. The street has no room here for
/// the black pillar of 19917, so the number hangs under the lip.
fn bent_glass(b: &Batch, e: &Entrance, s: &Site) {
    const ROWS: f64 = 8.;
    const TOP: f64 = 2.95;
    const GLASS: u32 = 0x3fae9c;
    const RIB: u32 = 0x33474a;
    let point = s.point;
    let (w, l) = (e.width, e.length);
    let front = -l / 2.;
    let edge = w / 2. - 0.13;
    let height = |t: f64| {
        let k = js::max(0., (t - 0.25) / 0.75);
        1.07 + (TOP - 1.07) * js::sqrt(js::max(0., 1. - k * k))
    };
    let at = |u: f64, i: f64| point(u, height(i / ROWS), front + l * i / ROWS);
    let foot = |u: f64, i: f64| point(u, 1.07, front + l * i / ROWS);
    for i in js::range(0., ROWS) {
        both(b, TINTED, [at(-edge, i), at(edge, i), at(edge, i + 1.), at(-edge, i + 1.)], GLASS);
        for u in [-edge, edge] {
            both(b, TINTED, [foot(u, i), foot(u, i + 1.), at(u, i + 1.), at(u, i)], GLASS);
            b.rod(Mat::PAINT, at(u, i), at(u, i + 1.), 0.06, RIB, 0.);
            b.rod(Mat::PAINT, foot(u, i), at(u, i), 0.03, RIB, 0.);
        }
        for u in [-edge / 3., edge / 3.] {
            b.rod(Mat::PAINT, at(u, i), at(u, i + 1.), 0.03, RIB, 0.);
        }
        b.rod(Mat::PAINT, at(-edge, i), at(edge, i), 0.03, RIB, 0.);
    }
    let out = js::max(0.35, js::min(1., e.apron[2] - 0.2));
    (s.block)(Mat::PAINT, 0., TOP + 0.07, front - out / 2. + 0.1, w + 0.1, 0.12, out + 0.2, 0x8e9594);
    let post = print(b, "Line 7 granite post", 128., 512., 0.95, |p| {
        rect(p, "#b7b5ae", 0., 0., 128., 512.);
        for (i, letter) in ["지", "하", "철", "입", "구"].into_iter().enumerate() {
            write(p, letter, 64., 76. + i as f64 * 90., 72., 100., "#26282a", 700);
        }
    });
    for side in [-1., 1.] {
        (s.block)(Mat::BASE, side * (edge + 0.1), 0.62, front + 0.1, 0.32, 1.24, 0.4, 0xb7b5ae);
        (s.block)(post, side * (edge + 0.1), 0.72, front - 0.106, 0.22, 0.88, 0.012, 0xffffff);
    }
    let sign = print(b, "Nowon exit 3 board", 512., 128., 0.95, |p| {
        rect(p, "#2b2c2f", 0., 0., 512., 128.);
        write(p, "노원", 200., 66., 78., 240., "#f8f7ee", 700);
        write(p, "3", 410., 66., 92., 80., "#ffca34", 700);
    });
    (s.block)(sign, 0., TOP - 0.17, front + 0.02, 1.1, 0.275, 0.03, 0xffffff);
}

/// The roof of Madeul: a dark rim with gilt letters far out over the mouth, boards that
/// slope up to it, a low green vault on top and four dark green posts on
/// granite (1136, 20749, 41198).
fn underpass(b: &Batch, e: &Entrance, s: &Site) {
    const LOW: f64 = 2.5;
    const RIM: f64 = 2.74;
    const TOP: f64 = 3.1;
    const RISE: f64 = 0.42;
    const FASCIA: u32 = 0x5d5a56;
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    let out = js::max(0.1, js::min(0.36, js::min(e.apron[0], e.apron[1]) - 0.1));
    let wide = w / 2. + out;
    let tip = front - js::max(0.2, js::min(1.2, e.apron[2] - 0.3));
    let end = back + js::min(0.3, js::max(0.05, e.apron[3]));
    for side in [-1., 1.] {
        // Solid granite in place of the low panes, with a pier at the mouth.
        (s.block)(Mat::BASE, side * edge, 0.52, 0., 0.24, 1.04, l - 0.04, 0x9d9a93);
        (s.block)(Mat::BASE, side * edge, 0.56, front + 0.21, 0.42, 1.12, 0.42, 0xb3b0a8);
        for v in [front + 0.24, back - 0.8] {
            (s.block)(Mat::PAINT, side * edge, (1.04 + LOW) / 2., v, 0.36, LOW - 1.04 + 0.06, 0.36, 0x17302a);
        }
        (s.block)(Mat::PAINT, side * (wide - 0.04), (RIM + TOP) / 2., (tip + end) / 2., 0.08, TOP - RIM, end - tip, FASCIA);
    }
    for v in [tip + 0.04, end - 0.04] {
        (s.block)(Mat::PAINT, 0., (RIM + TOP) / 2., v, wide * 2. - 0.16, TOP - RIM, 0.08, FASCIA);
    }
    // Boards underneath: level over the stairs, rising to the rim all round.
    let point = s.point;
    let (inner, near, far) = (w / 2. - 0.02, front + 0.05, back - 0.05);
    let low = [(-inner, near), (inner, near), (inner, far), (-inner, far)].map(|(u, v)| point(u, LOW, v));
    let high = [(-wide, tip), (wide, tip), (wide, end), (-wide, end)].map(|(u, v)| point(u, RIM, v));
    both(b, Mat::PAINT, low, 0x9b958c);
    for i in 0..4 {
        let j = (i + 1) % 4;
        both(b, Mat::PAINT, [low[i], low[j], high[j], high[i]], 0x8f897f);
    }
    for v in [front + 1.6, 0.6] {
        (s.block)(Mat::LAMP, 0., LOW - 0.02, v, 0.5, 0.04, 0.2, 0xf3f4e6);
    }
    // The vault.
    const PARTS: f64 = 8.;
    let arch = |i: f64| {
        let k = 2. * i / PARTS - 1.;
        (k * wide, TOP + RISE * (1. - k * k))
    };
    for i in js::range(0., PARTS) {
        let ((u0, h0), (u1, h1)) = (arch(i), arch(i + 1.));
        both(b, TINTED, [point(u0, h0, tip), point(u1, h1, tip), point(u1, h1, end), point(u0, h0, end)], 0x1f9a78);
        for v in [tip, end] {
            both(b, TINTED, [point(u0, TOP, v), point(u1, TOP, v), point(u1, h1, v), point(u0, h0, v)], 0x1f9a78);
        }
        for v in [tip, (tip + end) / 2., end] {
            b.rod(Mat::STEEL, point(u0, h0, v), point(u1, h1, v), 0.03, 0xa7aba9, 0.);
        }
    }
    let name = print(b, "Dongil-ro underpass", 1024., 128., 0.95, |p| {
        rect(p, "#5d5a56", 0., 0., 1024., 128.);
        write(p, "동일로지하보도", 512., 66., 104., 980., "#d9b65a", 700);
    });
    (s.block)(name, 0., (RIM + TOP) / 2., tip - 0.008, 2.24, 0.28, 0.014, 0xffffff);
}
