//! What sets the ticket halls of Line 1 between Hoegi and Changdong apart, and
//! the brick beside two exits of Nokcheon. The plan of the halls is the shared
//! one of concourse.rs, their finish that of concourse.json. Colours and kinds
//! of things are read off the photographs named at each piece. Where a piece
//! stands and how large it is are estimates. The words and pictures are our own.
use super::arex_parts::skylight;
use super::canopies::vendors;
use super::exit_form::Site;
use super::hall_fittings::print;
use super::line2_halls::Upper;
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, MOUTH_WIDTH, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};
use crate::scene::subway_entrances::Entrance;

/// Every piece keeps to one of these walls: left and right as seen from the
/// stairs, and the one between both ways out.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Face {
    Left,
    Right,
    End,
    /// Opposite the last, only for a `Spot` set by hand.
    Start,
}
use Face::*;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K1") {
        return;
    }
    // Windows of the common hall would lie behind these pieces.
    if upper.hall.windows.is_some() || !matches!(id, "116" | "117" | "118" | "119" | "120" | "121" | "122" | "123") {
        return;
    }
    finish_materials(&b.kit);
    let mut room = Room::new(b, upper);
    match id {
        "123" => hoegi(&mut room),
        "122" => hufs(&mut room),
        "121" => sinimun(&mut room),
        "120" => seokgye(&mut room),
        "119" => kwangwoon(&mut room),
        "118" => wolgye(&mut room),
        "117" => nokcheon(&mut room),
        _ => changdong(&mut room),
    }
}

/// Hoegi. A band of windows (39886, 39887, 32659), the desk behind glass beside
/// the gates (39892) and what stands along the walls.
fn hoegi(room: &mut Room) {
    room.windows([2.3, 2.82], 0xe4e6e5);
    // 39893.
    room.adjuster(Left, -1.65);
    if let Some(s) = room.slot(Right, 2.7, 2.6) {
        s.booth(2.6);
    }
    // A cash machine and the yellow cabinet beside it (39886), a dark red photograph booth (39887).
    for (near, color, head, text) in
        [(12.4, 0xe3e6ea, "#22386e", "현금 인출기"), (13.3, 0xe2b63a, "#2c3034", "충전 보관함"), (14.2, 0x6e2027, "#f2ece6", "무인 발급기")]
    {
        if let Some(s) = room.slot(Left, near, 0.84) {
            s.cabinet(color, head, text);
        }
    }
    // Books and toys behind an orange board (20207).
    if let Some(s) = room.slot(Left, 16., 2.2) {
        s.shop(2.2, "#e07b2c", "책 · 장난감", 0x9a9d9c);
    }
    // 39890.
    if let Some(s) = room.slot(Left, -8., 1.2) {
        s.doorway(0x4fae4a, "화장실");
    }
    // The looking glass in a wooden frame (32659), two telephones (39888).
    if let Some(s) = room.slot(End, -1.1, 1.1) {
        s.block(Mat::PAINT, [0., 1.12, 0.], [1.06, 1.9, 0.05], 0x7c5334);
        s.block(Mat::CHROME, [0., 1.12, 0.05], [0.9, 1.74, 0.008], 0xdfe6e8);
    }
    if let Some(s) = room.slot(End, 0.9, 0.9) {
        s.phone(-0.22, 0xb9bfc2);
        s.phone(0.22, 0xb9bfc2);
    }
}
/// Hankuk University of Foreign Studies.
fn hufs(room: &mut Room) {
    // Amber panels cross between the white ones (25866, 26890, 28732, 33360,
    // 37005). How they are laid out is an estimate.
    const CELL: f64 = 1.2;
    let &mut Room { b, y, top, a, z, gate, left, right, .. } = room;
    let strip = |u: f64, v: f64, l: f64, r: f64, drop: f64| {
        b.sweep(Mat::PAINT, u, v, &[P(l, top - drop), P(r, top - drop)], 0xd3a244, 1., 3.2);
    };
    for x in js::upto(left + 0.6, right - CELL, 3. * CELL) {
        strip(a, z, x, x + CELL, 0.006);
    }
    for d in js::upto(a + 0.9, z - CELL, 3. * CELL) {
        strip(d, d + CELL, left, right, 0.008);
    }
    // Orange brick low on the walls by the gates (28732, 31430, 29562).
    let (key, pitch) = (Wall::Brick.material(), Wall::Brick.pitch());
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(key, a, gate + 0.7, &[P(x + s * 0.008, y + 0.13), P(x + s * 0.008, y + 1.05)], 0xc8743a, pitch, 3.2);
    }
    // 29562, 31429, 33360.
    room.windows([2.3, 2.82], 0x3c4246);
    // 37008.
    room.adjuster(Left, -1.65);
    // 37010.
    room.vending(Left, 12.9, &[0xdc7a2c, 0xc9cdce]);
    // The shop without a keeper, in grey boards (37007).
    if let Some(s) = room.slot(Left, 15.6, 2.4) {
        s.shop(2.4, "#5a6065", "무인 매점", 0x5a6065);
    }
    // 37006, 25866.
    if let Some(s) = room.slot(Right, 1.6, 0.84) {
        s.cabinet(0xd9718f, "#fbf6f7", "현금 인출기");
    }
    // 37005.
    if let Some(s) = room.slot(End, 0., 1.9) {
        s.bench(1.8);
    }
}
/// Sinimun. The ceiling is in concourse.json.
fn sinimun(room: &mut Room) {
    // Its orange edge runs along the walls (26891, 36697, 31280).
    let &mut Room { b, top, a, z, left, right, .. } = room;
    for (l, r) in [(left, left + 0.45), (right - 0.45, right)] {
        b.sweep(Mat::PAINT, a, z, &[P(l, top - 0.008), P(r, top - 0.008)], 0xb9503f, 1., 3.2);
    }
    // 36700.
    room.adjuster(Left, -1.65);
    // 34790, 36695, 29426.
    if let Some(s) = room.slot(Left, 14.1, 3.6) {
        s.shop(3.6, "#a85a2c", "편의점", 0x8f9698);
    }
    // 36695.
    if let Some(s) = room.slot(Left, 16.6, 0.84) {
        s.cabinet(0xe3b931, "#2c3034", "무인 발급기");
    }
    // The lit advertisement under the timetable (36697), a plan with a blue head (33300, 36698).
    if let Some(s) = room.slot(Right, 1.5, 0.9) {
        s.timetable("#4fb84a");
    }
    if let Some(s) = room.slot(Right, 3.4, 1.7) {
        s.plan(1.6);
    }
    // 29426.
    if let Some(s) = room.slot(Left, -8., 0.5) {
        s.phone(0., 0xc2352b);
    }
    // Four green seats (34791) and the plan for the fingers (36696).
    if let Some(s) = room.slot(End, -0.7, 2.1) {
        s.seats(0x3f9a58);
    }
    if let Some(s) = room.slot(End, 1.4, 0.7) {
        s.touch_plan();
    }
}
/// Seokgye. Single salmon tiles between the cream ones (24513, 41830, 18966).
/// Which ones is an estimate.
fn seokgye(room: &mut Room) {
    const TILE: f64 = 0.2;
    let &mut Room { b, y, a, z, left, right, .. } = room;
    for (x, s) in [(left, 1.), (right, -1.)] {
        for (i, d) in js::upto(a + TILE, z - 2. * TILE, TILE).enumerate() {
            let low = (i * 7 + i / 5 * 3) % 9;
            if low < 6 {
                let h = y + 0.2 + low as f64 * TILE;
                b.sweep(Mat::BASE, d + 0.005, d + TILE - 0.005, &[P(x + s * 0.006, h + 0.005), P(x + s * 0.006, h + TILE - 0.005)], 0xd39a7c, 1., 3.2);
            }
        }
    }
    // The white desk with a plan for the fingers (28298, 41832).
    if let Some(s) = room.slot(End, 0., 0.7) {
        s.touch_plan();
    }
}
/// Kwangwoon University.
fn kwangwoon(room: &mut Room) {
    // An orange board where the walls meet the ceiling (41258, 21433).
    let &mut Room { b, top, a, z, left, right, .. } = room;
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.01, top - 0.24), P(x + s * 0.01, top - 0.01)], 0xd2783a, 1., 3.2);
    }
    // 36930.
    room.adjuster(Left, -1.65);
    // Shops behind teal glass (21433, 26892, 50439).
    if let Some(s) = room.slot(Left, 13.6, 2.8) {
        s.shop(2.8, "#3c4448", "갓 구운 빵", 0x6fb3a8);
    }
    // Yellow lockers and a machine for hot drinks (21433).
    if let Some(s) = room.slot(Right, 1.8, 1.8) {
        s.lockers(0xe5bd35);
    }
    room.vending(Right, 3.6, &[0x4a4d50]);
    // A wide picture map in yellow and green (50431, 36928).
    if let Some(s) = room.slot(End, 0., 3.) {
        let key = print(room.b, "Kwangwoon hall map", 1024., 410., 0.95, |p| {
            rect(p, "#e8dc8e", 0., 0., 1024., 410.);
            for i in 0..16 {
                let (col, row) = (f64::from(i % 6), f64::from(i / 6));
                let color = ["#a9c46a", "#8fb457", "#d9cf6a", "#c7d68a"][i as usize % 4];
                rect(p, color, 20. + col * 168., 24. + row * 128., 120. + f64::from(i % 3) * 20., 96.);
            }
            rect(p, "#7fb4cc", 0., 262., 1024., 26.);
            rect(p, "#5a6168", 640., 0., 12., 410.);
            write(p, "우리 동네 안내도", 200., 60., 40., 340., "#3f4a2c", 700);
        });
        s.block(Mat::PAINT, [0., 1.55, 0.], [2.96, 1.24, 0.04], 0x8a7a4a);
        s.face(key, [0., 1.55, 0.046], [2.88, 1.15]);
    }
}
/// Wolgye.
fn wolgye(room: &mut Room) {
    // High windows in dark frames (29597, 37144).
    room.windows([2.25, 2.85], 0x33383c);
    // 37147.
    room.adjuster(Left, -1.65);
    // Four machines in a row under them (37144).
    room.vending(Left, 14.5, &[0xddd2a6, 0xe09a2b, 0xb9bfc0, 0x3a3d40]);
    if let Some(s) = room.slot(Right, 2.7, 3.7) {
        s.mosaic();
    }
    // 37146.
    if let Some(s) = room.slot(End, 0.8, 0.8) {
        s.plant();
    }
}
/// Nokcheon.
fn nokcheon(room: &mut Room) {
    // 31491, 37153.
    room.windows([2.25, 2.85], 0x3f5f54);
    // The machines and the one that settles fares stand in one row (37153).
    room.vending(Left, 13.9, &[0x8d9396, 0x3a3d40, 0xc3c8ca]);
    room.adjuster(Left, 16.6);
    // The timetable over a lit picture, a pale green door to the office (33390, 37152).
    if let Some(s) = room.slot(Right, 1.5, 0.9) {
        s.timetable("#3f8fd0");
    }
    if let Some(s) = room.slot(Right, 3.2, 1.2) {
        s.doorway(0xa5c9b4, "고객지원실");
    }
    // 37151.
    if let Some(s) = room.slot(End, 0., 0.5) {
        s.phone(0., 0xb9bfc2);
    }
}
/// Changdong, the building of 2025. The low hall of photograph 26895 is an older one.
fn changdong(room: &mut Room) {
    // Shops behind glass in dark frames on both sides (34536, 34538, 34190, 35535).
    if let Some(s) = room.slot(Left, 14.5, 4.6) {
        s.shop(4.6, "#2a5a3c", "편의점", 0x24282a);
    }
    if let Some(s) = room.slot(Right, 2.7, 3.6) {
        s.shop(3.6, "#2b2320", "커피 · 빵", 0x24282a);
    }
    // 35540, 35541.
    if let Some(s) = room.slot(Left, -8., 1.2) {
        s.doorway(0x3f5148, "수유방");
    }
    // A pillar with the way to the trains on blue and the way out on yellow (30754).
    if let Some(s) = room.slot(End, 0., 0.7) {
        let key = print(room.b, "Changdong guide pillar", 256., 1024., 1., |p| {
            rect(p, "#24357e", 0., 0., 256., 1024.);
            rect(p, "#d2392d", 0., 0., 256., 90.);
            rect(p, "#f2c62e", 0., 600., 256., 424.);
            write(p, "안전하게 천천히", 128., 46., 32., 236., "#fff", 700);
            write(p, "1 · 2", 128., 300., 96., 220., "#fff", 700);
            write(p, "타는 곳", 128., 410., 56., 220., "#fff", 700);
            write(p, "나가는 곳", 128., 800., 52., 230., "#22262a", 700);
        });
        s.block(Mat::PAINT, [0., 1.15, 0.], [0.6, 2.3, 0.3], 0xe2e4e3);
        s.face(key, [0., 1.15, 0.306], [0.56, 2.26]);
    }
}

/// The hall and what is still free along its walls.
pub(super) struct Room<'a> {
    pub(super) b: &'a Batch,
    pub(super) y: f64,
    pub(super) top: f64,
    pub(super) a: f64,
    pub(super) z: f64,
    pub(super) gate: f64,
    pub(super) left: f64,
    pub(super) right: f64,
    bare: &'a dyn Fn(f64, f64, usize) -> bool,
    hall: &'a Hall,
    /// Ends of each wall, and what has a place on it.
    span: [[f64; 2]; 3],
    taken: [Vec<[f64; 2]>; 3],
}
impl<'a> Room<'a> {
    pub(super) fn new(b: &'a Batch, upper: &Upper<'a>) -> Self {
        let &Hall { y, a, z, gate, left, right, mouths: [p, q], .. } = upper.hall;
        let at = |d: f64, half: f64| [gate + d - half, gate + d + half];
        // As concourse.rs hangs them: gates, ticket machines, extinguishers, the
        // network map and advertisements, on the right also the staff room.
        let mut near = vec![at(0., 0.72), at(4.45, 1.95), at(7.6, 0.2), at(9.6, 2.3), at(-3.4, 0.85), at(-5.5, 0.85), at(-6.6, 0.2)];
        let mut far = vec![at(0., 0.72), at(-4.4, 2.3), at(5.6, 0.85), at(7.7, 0.85), at(9.8, 0.85), at(11.9, 0.85), [z - 4.95, z]];
        let edge = MOUTH_WIDTH / 2. + 0.12;
        // 반대쪽 개찰구까지 이어지는 대합실은 옆벽이 끝까지 가고, 어귀 사이에 벽이 없다.
        let last = upper.hall.end() - 0.3;
        let mut between = [p + edge, q - edge];
        if let Some([row, _]) = upper.hall.back {
            for wall in [&mut near, &mut far] {
                wall.extend([[z - 0.3, upper.hall.behind() + 0.1], [row - 0.72, row + 0.72]]);
            }
            between[1] = between[0];
        }
        Room {
            b,
            y,
            top: upper.top,
            a,
            z,
            gate,
            left,
            right,
            bare: upper.bare,
            hall: upper.hall,
            span: [[a + 0.12, last], [a + 0.12, last], between],
            taken: [near, far, vec![]],
        }
    }
    /// Keeps a stretch of a wall clear, in metres from the gates.
    pub(super) fn reserve(&mut self, face: Face, [from, to]: [f64; 2]) {
        self.taken[face as usize].push([self.gate + from, self.gate + to]);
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
            let free = self.taken[i].iter().all(|&[u, v]| c + half <= u || c - half >= v);
            let closer = best.is_none_or(|o| js::abs(c - near) < js::abs(o - near));
            let over = || stands && matches!(face, Left | Right) && self.hall.over_stairs(c, half, i);
            if free && closer && (face == End || (self.bare)(c, half, i)) && !over() {
                best = Some(c);
            }
        }
        let at = best?;
        self.taken[i].push([at - half, at + half]);
        let line = match face {
            Left => self.left,
            Right => self.right,
            End => self.z,
            Start => self.a,
        };
        Some(Spot { b: self.b, y: self.y, face, at, line })
    }
    pub(super) fn adjuster(&mut self, face: Face, near: f64) {
        if let Some(s) = self.slot(face, near, 0.8) {
            s.adjuster();
        }
    }
    pub(super) fn vending(&mut self, face: Face, near: f64, colors: &[u32]) {
        let count = colors.len() as f64;
        if let Some(s) = self.slot(face, near, 1.24 * count) {
            let side = if face == Left { 1. } else { -1. };
            // One alone stands half a step before the place it is given.
            let shift = if colors.len() == 1 { 0.62 } else { 0. };
            vendors(self.b, s.at + shift, s.line + side * 0.41, self.y, side, colors, false);
        }
    }
    /// A band of bright panes under the ceiling, clear of the boards below it.
    pub(super) fn windows(&self, [low, high]: [f64; 2], frame: u32) {
        let &Room { b, y, a, z, left, right, .. } = self;
        // The name of the staff room hangs near the end of the right wall.
        for (x, s, to) in [(left, 1., z - 0.5), (right, -1., z - 3.6)] {
            let from = a + 0.4;
            let n = js::max(1., js::round((to - from) / 1.5));
            let at = x + s * 0.022;
            skylight(b, from, to, [at, y + low], [at, y + high], n);
            for h in [low, high] {
                b.box_(Mat::PAINT, (from + to) / 2., x + s * 0.03, y + h, 0.06, 0.06, to - from + 0.06, frame);
            }
            for i in js::range(0., n + 1.) {
                b.box_(Mat::PAINT, from + (to - from) * i / n, x + s * 0.03, y + (low + high) / 2., 0.06, high - low, 0.07, frame);
            }
        }
    }
}

/// A place on a wall. `u` runs to the right of somebody who looks at it, `out`
/// into the room.
pub(super) struct Spot<'a> {
    pub(super) b: &'a Batch,
    pub(super) y: f64,
    pub(super) face: Face,
    pub(super) at: f64,
    pub(super) line: f64,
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
            Start => [self.line + out, self.at - u],
        }
    }
    pub(super) fn point(&self, u: f64, h: f64, out: f64) -> Vector3 {
        let [d, x] = self.place(u, out);
        self.b.coord(d, x, self.y + h)
    }
    /// A box whose back is `out` before the wall. `size` is width, height and depth.
    pub(super) fn block(&self, key: Mat, [u, h, out]: [f64; 3], [wide, high, deep]: [f64; 3], color: u32) {
        let [d, x] = self.place(u, out + deep / 2.);
        let (w, l) = if matches!(self.face, End | Start) { (wide, deep) } else { (deep, wide) };
        self.b.box_(key, d, x, self.y + h, w, high, l, color);
    }
    pub(super) fn face(&self, key: Mat, [u, h, out]: [f64; 3], [wide, high]: [f64; 2]) {
        let [d, x] = self.place(u, out);
        let yaw = match self.face {
            Left => HALF,
            Right => -HALF,
            End => 0.,
            Start => PI,
        };
        self.b.face(key, d, x, self.y + h, wide, high, yaw, WHITE, 0.);
    }
    /// The steel machine that settles fares, with a blue head.
    pub(super) fn adjuster(&self) {
        let key = print(self.b, "Line 1 fare adjuster", 336., 768., 1., |p| {
            rect(p, "#b1b6b8", 0., 0., 336., 768.);
            rect(p, "#24509a", 0., 0., 336., 66.);
            write(p, "교통카드 정산 · 충전", 168., 35., 30., 312., "#fff", 700);
            rect(p, "#22272b", 40., 100., 256., 200.);
            rect(p, "#dfe7ea", 58., 118., 220., 164.);
            rect(p, "#3a74b8", 58., 118., 220., 32.);
            rect(p, "#c22f35", 44., 336., 92., 62.);
            rect(p, "#24282b", 58., 356., 64., 20.);
            rect(p, "#e2b43a", 176., 336., 112., 62.);
            rect(p, "#24282b", 60., 460., 216., 44.);
        });
        self.block(Mat::STEEL, [0., 0.97, 0.], [0.78, 1.94, 0.5], 0xaeb3b5);
        self.face(key, [0., 0.97, 0.506], [0.76, 1.88]);
    }
    /// A machine as high as a man: colour of its case, of its head and its name.
    pub(super) fn cabinet(&self, color: u32, head: &str, text: &str) {
        let ink = if matches!(head, "#fbf6f7" | "#f2ece6") { "#2a2d30" } else { "#fff" };
        let title = print(self.b, &format!("Line 1 cabinet {text} {head}"), 512., 128., 1.05, |p| {
            rect(p, head, 0., 0., 512., 128.);
            write(p, text, 256., 66., 62., 470., ink, 700);
        });
        self.block(Mat::PAINT, [0., 0.95, 0.], [0.78, 1.9, 0.56], color);
        self.face(title, [0., 1.77, 0.566], [0.74, 0.185]);
        self.block(Mat::RUBBER, [0., 1.36, 0.56], [0.5, 0.4, 0.012], 0x1b1f22);
        self.block(Mat::LIGHT, [0., 1.36, 0.572], [0.42, 0.32, 0.004], 0xcfdde2);
        self.block(Mat::STEEL, [0., 1.02, 0.56], [0.52, 0.05, 0.14], 0xb4b9bb);
        self.block(Mat::RUBBER, [0., 0.5, 0.56], [0.36, 0.14, 0.01], 0x24282b);
    }
    /// A telephone on the wall.
    pub(super) fn phone(&self, u: f64, color: u32) {
        self.block(Mat::PAINT, [u, 1.38, 0.], [0.3, 0.5, 0.12], color);
        self.block(Mat::RUBBER, [u - 0.08, 1.4, 0.12], [0.07, 0.26, 0.05], 0x22262a);
        self.block(Mat::STEEL, [u + 0.06, 1.42, 0.12], [0.12, 0.16, 0.01], 0xc3c8ca);
    }
    /// A thick plank on steel feet.
    pub(super) fn bench(&self, wide: f64) {
        self.block(Mat::PAINT, [0., 0.43, 0.1], [wide, 0.07, 0.42], 0xa3703f);
        for k in [-1., 1.] {
            self.block(Mat::STEEL, [k * (wide / 2. - 0.24), 0.2, 0.16], [0.07, 0.4, 0.3], 0x9da3a5);
        }
    }
    /// Four moulded seats on one beam.
    fn seats(&self, color: u32) {
        self.block(Mat::STEEL, [0., 0.34, 0.3], [2., 0.06, 0.06], 0x6f7578);
        for k in [-0.8, 0.8] {
            self.block(Mat::STEEL, [k, 0.17, 0.18], [0.06, 0.34, 0.34], 0x6f7578);
        }
        for i in 0..4 {
            let u = (f64::from(i) - 1.5) * 0.5;
            self.block(Mat::PAINT, [u, 0.42, 0.14], [0.45, 0.05, 0.42], color);
            self.block(Mat::PAINT, [u, 0.64, 0.1], [0.45, 0.4, 0.05], color);
        }
    }
    /// A door in a coloured frame under a small sign.
    pub(super) fn doorway(&self, color: u32, text: &str) {
        let title = print(self.b, &format!("Line 1 door {text}"), 512., 128., 1.05, |p| {
            rect(p, "#24428c", 0., 0., 512., 128.);
            write(p, text, 256., 66., 66., 470., "#fff", 700);
        });
        self.block(Mat::PAINT, [0., 1.07, 0.], [1.16, 2.14, 0.05], color);
        self.block(Mat::PAINT, [0., 1.02, 0.05], [0.9, 2.02, 0.03], 0xdfe2e0);
        self.block(Mat::GLASS, [0., 1.45, 0.08], [0.5, 0.7, 0.008], 0xb9cccf);
        self.block(Mat::STEEL, [0.36, 1.02, 0.08], [0.03, 0.3, 0.04], 0xb4b9bb);
        self.block(Mat::RUBBER, [0., 2.32, 0.02], [0.9, 0.24, 0.06], 0x24282b);
        self.face(title, [0., 2.32, 0.086], [0.86, 0.215]);
    }
    /// The front of a shop before the wall: shelves behind glass under a board.
    pub(super) fn shop(&self, wide: f64, board: &str, text: &str, frame: u32) {
        let title = print(self.b, &format!("Line 1 shop {text} {board}"), 1024., 160., 1.08, |p| {
            rect(p, board, 0., 0., 1024., 160.);
            write(p, text, 512., 82., 92., 900., "#fbf7ef", 700);
        });
        let goods = print(self.b, "Line 1 shop shelves", 1024., 512., 0.95, |p| {
            rect(p, "#ece7dc", 0., 0., 1024., 512.);
            for row in 0..4 {
                let base = 118. + f64::from(row) * 124.;
                // Bottles, packets and tins, some of each side by side. Narrow bars
                // alone look like the backs of books (35043, 43656, 35421).
                let (mut x, mut k) = (10., row as usize * 3);
                while x < 990. {
                    let (wide, high, count) = [(18., 78., 5), (46., 60., 3), (26., 38., 4), (62., 72., 2), (34., 50., 3)][k % 5];
                    let color = ["#c94b3f", "#e2b13c", "#4a83b8", "#5c9a63", "#d8d2c0", "#8a5a3a", "#d9823a"][k * 3 % 7];
                    for _ in 0..count {
                        if x + wide > 1016. {
                            break;
                        }
                        rect(p, color, x, base - high, wide, high);
                        rect(p, "#f7f4ea", x + 3., base - high * 0.55, wide - 6., high * 0.25);
                        if wide < 20. {
                            // The neck of a bottle.
                            rect(p, "#ece7dc", x, base - high, 5., 22.);
                            rect(p, "#ece7dc", x + wide - 5., base - high, 5., 22.);
                        }
                        x += wide + 3.;
                    }
                    x += 9.;
                    k += 1;
                }
                rect(p, "#a9a49a", 0., base, 1024., 8.);
            }
        });
        self.face(goods, [0., 1.12, 0.02], [wide - 0.06, 2.1]);
        // The board is as long as its print, the fascia as the shop.
        self.block(Mat::PAINT, [0., 2.38, 0.], [wide, 0.42, 0.36], frame);
        let long = js::min(wide - 0.1, 2.3);
        self.face(title, [0., 2.38, 0.366], [long, long * 0.156]);
        self.block(Mat::LAMP, [0., 2.155, 0.1], [wide - 0.3, 0.02, 0.12], 0xf6f1e6);
        self.block(Mat::PAINT, [0., 0.06, 0.28], [wide, 0.12, 0.06], frame);
        self.block(Mat::GLASS, [0., 1.14, 0.3], [wide - 0.06, 2.04, 0.012], 0xdfeaec);
        let n = js::max(2., js::round(wide / 1.1));
        for i in js::range(0., n + 1.) {
            let u = (i / n - 0.5) * (wide - 0.06);
            self.block(Mat::PAINT, [u, 1.09, 0.28], [0.06, 2.17, 0.06], frame);
        }
    }
    /// The desk of the staff: brown boards, glass above them, a white roof.
    fn booth(&self, wide: f64) {
        const DEEP: f64 = 1.5;
        let title = print(self.b, "Line 1 desk", 1024., 128., 1.05, |p| {
            rect(p, "#24509a", 0., 0., 1024., 128.);
            write(p, "안내 Information", 512., 66., 76., 900., "#fff", 700);
        });
        self.block(Mat::BASE, [0., 0.52, 0.], [wide, 1.04, DEEP], 0x7a5a44);
        self.block(Mat::PAINT, [0., 1.06, 0.], [wide + 0.04, 0.04, DEEP + 0.1], 0xe9ebea);
        self.block(Mat::GLASS, [0., 1.6, DEEP - 0.05], [wide - 0.1, 1.04, 0.012], 0xdfeaec);
        for k in [-1., 1.] {
            self.block(Mat::GLASS, [k * (wide / 2. - 0.05), 1.6, 0.05], [0.012, 1.04, DEEP - 0.1], 0xdfeaec);
            self.block(Mat::PAINT, [k * (wide / 2. - 0.04), 1.6, DEEP - 0.08], [0.08, 1.04, 0.08], 0xe9ebea);
        }
        self.block(Mat::PAINT, [0., 2.24, 0.], [wide, 0.24, DEEP], 0xe9ebea);
        self.face(title, [0., 2.24, DEEP + 0.006], [1.68, 0.21]);
    }
    /// Six doors in two rows.
    pub(super) fn lockers(&self, color: u32) {
        self.block(Mat::PAINT, [0., 0.95, 0.], [1.76, 1.9, 0.5], 0x4a4d50);
        for i in 0..6 {
            let (u, h) = ((f64::from(i % 3) - 1.) * 0.57, 0.5 + f64::from(i / 3) * 0.9);
            self.block(Mat::PAINT, [u, h, 0.5], [0.53, 0.84, 0.02], color);
            self.block(Mat::STEEL, [u + 0.18, h, 0.52], [0.06, 0.12, 0.01], 0xb4b9bb);
        }
    }
    /// A case with the timetable over a lit picture.
    pub(super) fn timetable(&self, picture: &str) {
        let key = print(self.b, &format!("Line 1 timetable {picture}"), 384., 896., 1.1, |p| {
            rect(p, "#15191d", 0., 0., 384., 896.);
            write(p, "전동열차 시각표", 192., 40., 34., 340., "#fff", 700);
            for i in 0..36 {
                rect(p, "#9fb4c2", 28. + f64::from(i % 6) * 56., 84. + f64::from(i / 6) * 34., 42., 14.);
            }
            rect(p, picture, 14., 310., 356., 572.);
            rect(p, "#fbfbf6", 48., 350., 288., 492.);
            write(p, "광고 문의", 192., 500., 62., 260., "#c23a86", 700);
            write(p, "이 자리를 빌려 드립니다", 192., 620., 32., 270., "#30353a", 700);
        });
        self.block(Mat::PAINT, [0., 1.08, 0.], [0.88, 2.06, 0.16], 0x202427);
        self.face(key, [0., 1.08, 0.166], [0.84, 1.96]);
    }
    /// White boards under a blue head on two feet.
    pub(super) fn plan(&self, wide: f64) {
        let key = print(self.b, "Line 1 station plan", 800., 900., 1., |p| {
            rect(p, "#f3f5f4", 0., 0., 800., 900.);
            rect(p, "#2456a6", 0., 0., 800., 130.);
            write(p, "종합안내도", 400., 68., 74., 700., "#fff", 700);
            rect(p, "#dfe6da", 40., 170., 720., 480.);
            for (x, y, w, h) in [(40., 360., 720., 30.), (250., 170., 26., 480.), (560., 170., 26., 480.)] {
                rect(p, "#fff", x, y, w, h);
            }
            rect(p, "#8a949c", 300., 395., 230., 70.);
            for i in 0..5 {
                rect(p, "#7f8a92", 60., 700. + f64::from(i) * 34., 420. - f64::from(i % 3) * 60., 12.);
            }
        });
        self.block(Mat::PAINT, [0., 1.15, 0.06], [wide, 1.78, 0.08], 0xe6e9e8);
        self.face(key, [0., 1.15, 0.146], [wide - 0.06, 1.72]);
        for k in [-1., 1.] {
            self.block(Mat::STEEL, [k * (wide / 2. - 0.2), 0.13, 0.04], [0.06, 0.26, 0.3], 0xaeb3b5);
        }
    }
    /// A white desk with a sloping blue plan for the fingers.
    pub(super) fn touch_plan(&self) {
        self.block(Mat::PAINT, [0., 0.46, 0.12], [0.44, 0.92, 0.3], 0xe9ebe9);
        let sheet = |half: f64, near: f64, far: f64, up: f64, color: u32| {
            let at = |u: f64, out: f64| self.point(u, 1.22 - out * 0.5 + up, out);
            both(self.b, Mat::PAINT, [at(-half, far), at(half, far), at(half, near), at(-half, near)], color, 1.);
        };
        sheet(0.32, 0.02, 0.6, 0., 0xe9ebe9);
        sheet(0.28, 0.06, 0.56, 0.006, 0x24508f);
        for (half, out) in [(0.2, 0.16), (0.12, 0.26), (0.2, 0.36), (0.16, 0.46)] {
            sheet(half, out, out + 0.014, 0.011, 0xdfe6ea);
        }
    }
    /// The curved wall by the toilets: tilted squares left of the door, rings
    /// on the right (37145). It is flat here. Which piece lies where is an estimate.
    fn mosaic(&self) {
        self.block(Mat::PAINT, [0., 1.48, 0.], [3.66, 2.7, 0.02], 0xeceeeb);
        for (i, [u, h, half, turn]) in [
            [-1.4, 0.55, 0.32, 0.3],
            [-0.85, 0.62, 0.17, 0.5],
            [-1.45, 1.35, 0.24, 0.42],
            [-0.88, 1.2, 0.2, 0.2],
            [-1.05, 1.85, 0.19, 0.6],
            [-1.55, 2.05, 0.15, 0.35],
            [-0.9, 2.42, 0.16, 0.5],
            [-1.4, 2.5, 0.13, 0.2],
        ]
        .into_iter()
        .enumerate()
        {
            let ink = [0x8a5638, 0x4f7f45, 0x6d4a35, 0x3f5f7c][i % 4];
            for (r, out, color) in [(half, 0.024, ink), (half * 0.66, 0.027, 0xeceeeb), (half * 0.44, 0.03, [0xd9912f, 0x7fae4a][i % 2])] {
                let at = |k: f64| {
                    let t = turn + (k + 0.5) * HALF;
                    self.point(u + js::cos(t) * r, h + js::sin(t) * r, out)
                };
                both(self.b, Mat::PAINT, [at(0.), at(1.), at(2.), at(3.)], color, 1.);
            }
        }
        const PARTS: f64 = 16.;
        for (i, [u, h, r]) in
            [[1.35, 0.6, 0.3], [0.9, 1.1, 0.2], [1.45, 1.4, 0.24], [1., 1.75, 0.22], [1.5, 2.05, 0.18], [1.05, 2.4, 0.2]].into_iter().enumerate()
        {
            let color = [0x86b13f, 0xd9b53a, 0x4f96b0][i % 3];
            let at = |k: f64, r: f64| {
                let t = k * 2. * PI / PARTS;
                self.point(u + js::cos(t) * r, h + js::sin(t) * r, 0.024)
            };
            for k in js::range(0., PARTS) {
                both(self.b, Mat::PAINT, [at(k, r * 0.62), at(k + 1., r * 0.62), at(k + 1., r), at(k, r)], color, 1.);
            }
        }
        self.doorway(0xb9bec0, "화장실");
    }
    /// A leafy plant in a pale pot (37146).
    pub(super) fn plant(&self) {
        let [d, x] = self.place(0., 0.4);
        let rng = random(37146.);
        self.b.pole(Mat::BASE, d, x, self.y + 0.24, 0.17, 0.48, 0xdcd6c8);
        self.b.pole(Mat::BASE, d, x, self.y + 0.75, 0.02, 0.6, 0x6b5138);
        for i in 0..42 {
            let t = f64::from(i) * 2.4;
            let r = 0.12 + rng.next() * 0.22;
            let h = 0.85 + rng.next() * 0.65;
            let color = [0x3f6b34, 0x55823f, 0x2f5529][i as usize % 3];
            let tip = self.point(js::cos(t) * r, h, 0.4 + js::sin(t) * r);
            let root = self.point(js::cos(t) * 0.04, h - 0.14, 0.4 + js::sin(t) * 0.04);
            self.b.rod(Mat::BASE, root, tip, 0.022, color, 0.07);
        }
    }
}
/// A flat piece seen from either side.
fn both(b: &Batch, key: Mat, [p, q, r, s]: [Vector3; 4], color: u32, tile: f64) {
    b.quad(key, p, q, r, s, color, tile);
    b.quad(key, s, r, q, p, color, tile);
}

/// How thick the brick walls beside the exits are.
const THICK: f64 = 0.24;
/// Red brick across an entrance from `l` to `r`, under a stone coping.
pub(super) fn brick(b: &Batch, s: &Site, [l, r]: [f64; 2], [foot, high]: [f64; 2], front: f64) {
    finish_materials(&b.kit);
    let (key, pitch) = (Wall::Brick.material(), Wall::Brick.pitch());
    for v in [front, front + THICK] {
        both(b, key, [(l, foot), (r, foot), (r, high), (l, high)].map(|(u, h)| (s.point)(u, h, v)), 0xa1493a, pitch);
    }
    for u in [l, r] {
        both(b, key, [(front, foot), (front + THICK, foot), (front + THICK, high), (front, high)].map(|(v, h)| (s.point)(u, h, v)), 0xa1493a, pitch);
    }
    (s.block)(Mat::BASE, (l + r) / 2., high + 0.03, front + THICK / 2., r - l + 0.04, 0.06, THICK + 0.06, 0xb9b5ac);
}
/// Exits 1 and 2 of Nokcheon open between walls of red brick over a white foot,
/// with a tall blue plate on one of them (2527, 2528, 12612). The walls reach
/// only as far as the paving of the entrance.
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK || e.station != "녹천" || !matches!(e.exit, "1" | "2") {
        return;
    }
    const HIGH: f64 = 2.1;
    let wide = js::min(js::min(e.apron[0], e.apron[1]), 0.8);
    let front = -e.length / 2. + 0.1;
    for side in [-1., 1.] {
        let (near, far) = (side * (e.width / 2. + 0.02), side * (e.width / 2. + 0.02 + wide));
        let mid = (near + far) / 2.;
        let low = js::min((s.ground)(near, front), (s.ground)(far, front));
        if !low.is_finite() || low < -1.5 {
            continue;
        }
        let foot = low + 0.4;
        (s.block)(Mat::BASE, mid, low + 0.1, front + THICK / 2., wide, 0.7, THICK + 0.04, 0xd8d6d0);
        brick(b, s, [js::min(near, far), js::max(near, far)], [foot, HIGH], front);
    }
    if wide > 0.5 {
        (s.block)(Mat::PAINT, e.width / 2. + 0.02 + wide / 2., 1.3, front - 0.02, 0.26, 1., 0.03, 0x2b5ea8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_are_numbered_as_the_hall_numbers_them() {
        assert_eq!([Left, Right, End].map(|f| f as usize), [0, 1, 2]);
    }
}
