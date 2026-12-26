//! Line 7 from Gunja to Nonhyeon: parts found by comparing the stations with
//! their photographs. Numbers are photographs in the ledger. Pieces along the
//! walls of a hall are placed by `Room` in k7_survey.rs. Places and sizes are
//! estimates, words and pictures are our own.
use super::hall_fittings::print;
use super::k7_east::{bulletin, cash_machine, library, snack_machine};
use super::k7_survey::{Face::*, Room, Spot, both};
use super::line2_halls::Upper;
use crate::canvas::css;
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::{Hall, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{TILE_WIDTH, Wall, finish_materials, tile_shaft};
use crate::scene::seoul_facades::potted;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "K7" || upper.hall.windows.is_some() {
        return;
    }
    if matches!(id, "720" | "721" | "722" | "729" | "731" | "732") {
        booth_pillar(b, upper.hall);
    }
    match id {
        "725" => {
            // 24367.
            if let Some(s) = Room::new(b, upper).slot(Right, -8.5, 1.) {
                snack_machine(&s);
            }
        }
        "729" => cheongdam(&mut Room::new(b, upper)),
        "731" => hakdong(&mut Room::new(b, upper)),
        "732" => nonhyeon(&mut Room::new(b, upper)),
        _ => {}
    }
}

/// Cheongdam.
fn cheongdam(room: &mut Room) {
    // 34311.
    if let Some(s) = room.slot(Left, 14.4, 4.2) {
        green_wall(&s);
    }
    // 37184.
    if let Some(s) = room.slot(Right, -8.5, 1.7) {
        s.photo_booth(0xe9ebec, "#2566b4");
    }
    if let Some(s) = room.slot(Right, -10.2, 1.4) {
        white_lockers(&s);
    }
    // 37188.
    if let Some(s) = room.slot(Left, -8.5, 1.5) {
        bulletin(&s);
    }
    // 37193.
    if let Some(s) = room.slot(Left, -11., 2.5) {
        library(&s);
    }
}
/// Hakdong.
fn hakdong(room: &mut Room) {
    // 37179.
    if let Some(s) = room.slot(End, 0., 0.5) {
        s.phone(0.);
    }
    // 37171.
    if let Some(s) = room.slot(Right, -8.5, 1.7) {
        s.photo_booth(0xe9ebec, "#2d3a63");
    }
    // 37175.
    if let Some(s) = room.slot(Right, -10., 0.9) {
        cash_machine(&s);
    }
    // 37172.
    if let Some(s) = room.slot(Left, -8.5, 1.5) {
        bulletin(&s);
    }
    // 37178.
    if let Some(s) = room.slot(Left, -10., 1.) {
        snack_machine(&s);
    }
}
/// Nonhyeon.
fn nonhyeon(room: &mut Room) {
    // 37713.
    if let Some(s) = room.slot(End, 0., 0.5) {
        s.phone(0.);
    }
    // 37714.
    if let Some(s) = room.slot(Right, -8.5, 1.7) {
        s.photo_booth(0xe9ebec, "#2d3a63");
    }
    // 37715.
    if let Some(s) = room.slot(Right, -10., 0.9) {
        cash_machine(&s);
    }
    // 37716.
    if let Some(s) = room.slot(Left, -8.5, 1.5) {
        bulletin(&s);
    }
    // 37721.
    if let Some(s) = room.slot(Left, -10.7, 2.5) {
        wooden_way(&s);
    }
}

/// The white panel with a loudspeaker and a red disc on the round desk beside
/// the gates (36098, 39723, 39733, 37187, 37717). The desk is `booth` of
/// concourse.rs, 2.15 m from the wall and 1.36 m in radius.
pub(super) fn booth_pillar(b: &Batch, hall: &Hall) {
    let &Hall { y, gate, right, .. } = hall;
    const TURN: f64 = -PI / 4.;
    let (sine, cosine) = (js::sin(TURN), js::cos(TURN));
    let at = |u: f64, out: f64, h: f64| {
        let r = 1.36 + out;
        b.coord(gate + cosine * r - sine * u, right - 2.15 + sine * r + cosine * u, y + h)
    };
    const WHITE_BOARD: u32 = 0xf0f0ec;
    let (low, high) = (1.04, 2.41);
    for u in [-0.2, 0.2] {
        both(b, Mat::PAINT, [at(u, -0.1, low), at(u, 0.1, low), at(u, 0.1, high), at(u, -0.1, high)], WHITE_BOARD);
    }
    both(b, Mat::PAINT, [at(-0.2, 0.1, low), at(0.2, 0.1, low), at(0.2, 0.1, high), at(-0.2, 0.1, high)], WHITE_BOARD);
    let key = print(b, "Line 7 desk panel", 128., 432., 1., |p| {
        rect(p, "#f0f0ec", 0., 0., 128., 432.);
        rect(p, "#8f9598", 26., 40., 76., 92.);
        p.set_fill_style(css("#a5262c"));
        p.begin_path();
        p.arc(64., 206., 38., 0., PI * 2.);
        p.fill();
        write(p, "i", 64., 208., 58., 60., "#fff", 700);
    });
    let r = 1.36 + 0.106;
    b.face(key, gate + cosine * r, right - 2.15 + sine * r, y + (low + high) / 2., 0.39, 1.35, -0.75 * PI, WHITE, 0.);
}

/// Cheongdam: climbing plants on a frame over a white trough, under a line of
/// light (34311).
fn green_wall(s: &Spot) {
    let b = s.b;
    s.block(Mat::PAINT, [0., 1.4, 0.], [4.1, 1.9, 0.05], 0x4a4d33);
    s.block(Mat::PAINT, [0., 0.24, 0.], [4.1, 0.48, 0.42], 0xe6e6e2);
    s.block(Mat::PAINT, [0., 0.482, 0.03], [4., 0.012, 0.34], 0x4b4136);
    s.block(Mat::PAINT, [0., 2.44, 0.], [4.1, 0.1, 0.2], 0x5a4a34);
    s.block(Mat::LAMP, [0., 2.38, 0.06], [3.9, 0.02, 0.08], 0xfff0c8);
    let rng = random(729.);
    for row in 0..4 {
        for i in 0..11 {
            let u = (f64::from(i) - 5.) * 0.36 + (rng.next() - 0.5) * 0.12;
            let [d, x] = s.place(u, 0.16);
            potted(b, b.coord(d, x, s.y + 0.56 + f64::from(row) * 0.43), 0.56, &rng, 0.46);
        }
    }
}
/// White doors in a dark case, a screen in the middle (37184).
pub(super) fn white_lockers(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.95, 0.], [1.3, 1.9, 0.56], 0x2b2d30);
    for col in 0..3 {
        for row in 0..4 {
            let (u, h) = ((f64::from(col) - 1.) * 0.42, 0.34 + f64::from(row) * 0.45);
            if col == 1 && row == 3 {
                s.block(Mat::PAINT, [u, h, 0.56], [0.4, 0.43, 0.02], 0x2c5fa8);
                s.block(Mat::LIGHT, [u, h + 0.04, 0.58], [0.26, 0.2, 0.006], 0xcfdde2);
                continue;
            }
            s.block(Mat::PAINT, [u, h, 0.56], [0.4, 0.43, 0.02], 0xecebe4);
            s.block(Mat::RUBBER, [u + 0.15, h, 0.58], [0.04, 0.08, 0.01], 0x3a3d40);
        }
    }
}
/// Nonhyeon: the way to the toilets in a frame of dark red wood (37721).
fn wooden_way(s: &Spot) {
    const WOOD: u32 = 0x5a2a22;
    let title = print(s.b, "Nonhyeon toilets", 512., 96., 1., |p| {
        rect(p, "#5a2a22", 0., 0., 512., 96.);
        write(p, "화장실 TOILET", 256., 50., 52., 480., "#e9e2d8", 700);
    });
    s.block(Mat::BASE, [0., 1.08, 0.], [1.9, 2.16, 0.012], 0xb9bbb9);
    s.block(Mat::PAINT, [0.5, 1.1, 0.012], [0.3, 1.7, 0.008], 0xc43a34);
    s.block(Mat::PAINT, [-0.5, 1.1, 0.012], [0.3, 1.7, 0.008], 0x3f7fc0);
    for u in [-1.06, 1.06] {
        s.block(Mat::PAINT, [u, 1.12, 0.], [0.22, 2.24, 0.14], WOOD);
    }
    s.block(Mat::PAINT, [0., 2.4, 0.], [2.34, 0.4, 0.18], WOOD);
    s.block(Mat::PAINT, [0., 2.63, 0.], [2.44, 0.06, 0.24], 0x6d362c);
    s.face(title, [0., 2.38, 0.186], [1.5, 0.28]);
}

/// Tiles of the stairs: pale blue at Gunja (23995), pale green at Children's
/// Grand Park (1034, 19394, 28453), cream at Cheongdam (1154, 31499), pink at
/// Hakdong (31496), cream at Nonhyeon (20811, 28550, 41852).
pub fn lining(station: &str, exit: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    match (station, exit) {
        ("군자", "7") => Some(0xbfd0d6),
        ("어린이대공원", "2" | "4" | "6") => Some(0xced0ae),
        ("청담", "11" | "12") => Some(0xcfc6b8),
        ("학동", "2" | "5") => Some(0xd3c5bb),
        ("논현", "4" | "5" | "10") => Some(0xd0c5b0),
        _ => None,
    }
}

/// What Jayang has beyond the frame of jayang.rs. `t` runs along the line and
/// `u` across it as there; `floor` is the level of the halls under the tracks.
pub fn jayang(b: &Batch, st: &Platform, f: f64, gap: f64, floor: f64) {
    if WEB_LOOK {
        return;
    }
    finish_materials(&b.kit);
    let dir = b.course.dir;
    let place = Place { b, d: st.d, dir, gap };
    waiting_room(&place, f);
    vending(&place, f);
    // The halls stand on the same lines as in jayang.rs.
    under_hall(&place, floor, [-st.half, -21.], [-14., 14.73], [-29.3, -23.5]);
    under_hall(&place, floor, [24., st.half], [-14., 10.87], [51., 39.5]);
    gates(&place, floor, -42.);
}

struct Place<'a> {
    b: &'a Batch,
    d: f64,
    dir: f64,
    gap: f64,
}
impl Place<'_> {
    fn at(&self, t: f64) -> f64 {
        self.d + self.dir * t
    }
    fn q(&self, u: f64) -> f64 {
        self.gap / 2. + self.dir * u
    }
    /// `size` is across the line, up and along it.
    fn block(&self, key: Mat, [t, u, y]: [f64; 3], [wide, high, long]: [f64; 3], color: u32) {
        self.b.box_(key, self.at(t), self.q(u), y, wide, high, long, color);
    }
    /// A strip along the line, seen from either side.
    fn strip(&self, key: Mat, [a, z]: [f64; 2], line: [[f64; 2]; 2], color: u32, tile: f64) {
        let (from, to) = (js::min(self.at(a), self.at(z)), js::max(self.at(a), self.at(z)));
        let [p, q] = line.map(|[u, y]| P(self.q(u), y));
        self.b.sweep(key, from, to, &[p, q], color, tile, 4.);
        self.b.sweep(key, from, to, &[q, p], color, tile, 4.);
    }
}

/// The glass waiting room beside a column of the western platform (36483).
fn waiting_room(p: &Place, f: f64) {
    const FRAME: u32 = 0xb9aca2;
    let [a, z] = [11.3, 17.7];
    let [near, far] = [-10.3, -13.55];
    let mid = (near + far) / 2.;
    let t = (a + z) / 2.;
    let high = 2.62;
    // Glass in front and at both ends, with a gap for the door.
    let door = [15.2, 16.4];
    for [u, v] in [[a, door[0]], [door[1], z]] {
        p.block(Mat::GLASS, [(u + v) / 2., near, f + 1.2], [0.03, 2.3, v - u], 0xc6dcdc);
        p.block(Mat::PAINT, [(u + v) / 2., near + 0.02, f + 1.08], [0.012, 0.07, v - u], 0x24479a);
    }
    for t in [a, z] {
        p.block(Mat::GLASS, [t, mid, f + 1.2], [near - far, 2.3, 0.03], 0xc6dcdc);
        p.block(Mat::STEEL, [t, far, f + high / 2.], [0.08, high, 0.08], FRAME);
    }
    for t in [a, 13.2, door[0], door[1], z] {
        p.block(Mat::STEEL, [t, near, f + high / 2.], [0.08, high, 0.08], FRAME);
    }
    for u in [near, far] {
        p.block(Mat::STEEL, [t, u, f + 2.4], [0.08, 0.1, z - a], FRAME);
    }
    p.block(Mat::PAINT, [t, mid, f + high], [near - far + 0.12, 0.08, z - a + 0.12], 0xe4e6e4);
    for t in [13., 16.] {
        p.block(Mat::LAMP, [t, mid, f + high - 0.05], [0.5, 0.02, 1.1], 0xfff8ea);
    }
    // The navy head runs round the front.
    p.block(Mat::PAINT, [t, near + 0.06, f + 2.68], [0.05, 0.36, z - a + 0.16], 0x24386e);
    let title = print(p.b, "Jayang waiting room", 1024., 96., 1.05, |c| {
        rect(c, "#24386e", 0., 0., 1024., 96.);
        write(c, "고객 대기실", 380., 50., 56., 480., "#fff", 700);
        write(c, "Waiting Room", 760., 52., 34., 300., "#fff", 500);
    });
    p.b.face(title, p.at(t), p.q(near + 0.092), f + 2.68, 3.4, 0.32, p.dir * HALF, WHITE, 0.);
    // Grey seats along the windows.
    p.block(Mat::PAINT, [t, far + 0.36, f + 0.24], [0.48, 0.42, z - a - 0.6], 0x5d6468);
    for i in 0..6 {
        p.block(Mat::PAINT, [a + 0.75 + f64::from(i) * 0.98, far + 0.36, f + 0.46], [0.5, 0.02, 0.9], 0x868c8f);
    }
}
/// White, navy and yellow machines on the eastern platform (36484).
fn vending(p: &Place, f: f64) {
    const BACK: f64 = 10.26;
    let front = BACK - 0.76;
    p.block(Mat::PAINT, [12.2, BACK - 0.38, f + 0.96], [0.74, 1.92, 1.06], 0xe6e6e0);
    p.block(Mat::LIGHT, [12.2, front, f + 1.34], [0.01, 0.86, 0.86], 0xe9f2f4);
    for h in [1.08, 1.36, 1.64] {
        p.block(Mat::PAINT, [12.2, front - 0.008, f + h], [0.01, 0.05, 0.86], 0x2f63a4);
    }
    p.block(Mat::LIGHT, [12.36, front, f + 0.62], [0.01, 0.4, 0.46], 0xeef3f6);
    p.block(Mat::RUBBER, [12.2, front, f + 0.24], [0.012, 0.18, 0.7], 0x24282b);
    p.block(Mat::PAINT, [13.17, BACK - 0.36, f + 0.92], [0.7, 1.84, 0.8], 0x1c2f72);
    p.block(Mat::PAINT, [13.98, BACK - 0.34, f + 0.9], [0.66, 1.8, 0.72], 0xe0a52a);
    p.block(Mat::RUBBER, [13.98, BACK - 0.68, f + 1.3], [0.012, 0.8, 0.56], 0x4a3024);
    p.block(Mat::RUBBER, [13.98, BACK - 0.68, f + 0.7], [0.012, 0.24, 0.24], 0x1c1f22);
}

/// Inside of one hall: pink white tiles below the windows, tiled columns, a
/// long vault with two lines of light between them (29358, 31162, 31163, 25020,
/// 36476) and level panels beside it, which stay out where the stairs come
/// down. `doors` are the ways out in the right and the left wall.
fn under_hall(p: &Place, floor: f64, [a, z]: [f64; 2], [left, right]: [f64; 2], doors: [f64; 2]) {
    const TILES: u32 = 0xe3d6cf;
    const PANEL: u32 = 0xcdc2b2;
    const STAIRS: [[f64; 2]; 2] = [[-65., -50.], [48., 63.]];
    let square = Wall::Square;
    // Below the slab of the tracks and its platforms.
    let top = js::min(floor + 3.9, -1.72);
    let spring = top - 0.72;
    let clear = spring - floor > 2.4;
    let head = if clear { spring } else { floor + 2.5 };
    for (wall, inward, door) in [(right, -1., doors[0]), (left, 1., doors[1])] {
        let face = |out: f64| wall + inward * (0.2 + out);
        for [u, v] in [[a, js::max(a, door - 2.2)], [js::min(z, door + 2.2), z]] {
            if v - u < 0.3 {
                continue;
            }
            let run = [u, v];
            p.strip(square.material(), run, [[face(0.), floor + 0.02], [face(0.), floor + 1.]], TILES, square.pitch());
            p.strip(Mat::RUBBER, run, [[face(0.012), floor + 0.01], [face(0.012), floor + 0.12]], 0x2a2c2e, 1.);
            p.strip(Mat::PAINT, run, [[face(0.), floor + 1.], [face(0.), floor + 2.34]], 0xc3d8de, 1.);
            p.strip(Mat::PAINT, run, [[face(0.), floor + 2.34], [face(0.), head]], PANEL, 1.);
            for h in [1.02, 1.44, 2.32] {
                p.strip(Mat::PAINT, run, [[face(0.02), floor + h - 0.035], [face(0.02), floor + h + 0.035]], 0x2f8f8c, 1.);
            }
            for t in js::upto(u + 0.05, v, 1.9) {
                p.block(Mat::PAINT, [t, face(0.02), floor + 1.68], [0.05, 1.3, 0.07], 0x2f8f8c);
            }
        }
    }
    // Tiles on the inner side of both end walls, and a turquoise double door.
    let point = |t: f64, u: f64, y: f64| p.b.coord(p.at(t), p.q(u), y);
    for (t, s) in [(a, 1.), (z, -1.)] {
        let t = t + s * 0.17;
        let (l, r) = (left + 0.2, right - 0.2);
        both(p.b, square.material(), [point(t, l, floor), point(t, r, floor), point(t, r, head), point(t, l, head)], TILES);
        p.block(Mat::PAINT, [t + s * 0.02, 1.5, floor + 1.05], [1.7, 2.1, 0.04], 0x2fa9b8);
        p.block(Mat::RUBBER, [t + s * 0.045, 1.5, floor + 1.05], [0.02, 2.06, 0.012], 0x1f6f7c);
        p.block(Mat::STEEL, [t + s * 0.05, 1.42, floor + 1.05], [0.04, 0.2, 0.05], 0xc3c8c9);
    }
    // Tiles round the columns of jayang.rs.
    let shaft = head - floor;
    for t in [-79., -35., -21., 24., 47., 82.].into_iter().filter(|t| *t >= a && *t <= z) {
        for u in [-9.24, 7.92] {
            let tile = tile_shaft(0.64, shaft, true, TILE_WIDTH);
            p.b.place(&tile, mat("post-tile"), p.at(t), p.q(u), floor + shaft / 2., 1.28, shaft, 1.28, 0xe4e6e2);
            p.b.pole(Mat::STEEL, p.at(t), p.q(u), floor + 0.07, 0.65, 0.14, 0xa9adaf);
        }
    }
    if !clear {
        return;
    }
    const PARTS: usize = 10;
    let (l, r) = (-7.9, 6.7);
    let arch = |i: usize| {
        let k = i as f64 / PARTS as f64;
        [l + (r - l) * k, spring + (top - spring) * js::sin(PI * k)]
    };
    for i in 0..PARTS {
        p.strip(Mat::PAINT, [a, z], [arch(i), arch(i + 1)], PANEL, 1.);
    }
    // Joints of the panels.
    for t in js::upto(a + 1.2, z, 2.4) {
        for i in 0..PARTS {
            let [[u, y], [v, w]] = [arch(i), arch(i + 1)];
            both(p.b, Mat::PAINT, [point(t, u, y - 0.008), point(t, v, w - 0.008), point(t + 0.03, v, w - 0.008), point(t + 0.03, u, y - 0.008)], 0x9d9384);
        }
    }
    for i in [2, 8] {
        let [u, y] = arch(i);
        for t in js::upto(a + 1.6, z - 1.4, 3.) {
            p.block(Mat::LAMP, [t, u, y - 0.05], [0.16, 0.05, 2.6], 0xf6f8f2);
        }
    }
    // Level panels from the vault to both walls.
    let mut parts = vec![[a, z]];
    for [u, v] in STAIRS {
        if u > a && v < z {
            parts = vec![[a, u - 0.6], [v + 0.6, z]];
        }
    }
    for run in parts {
        for [u, v] in [[left + 0.2, l], [r, right - 0.2]] {
            p.strip(Mat::PAINT, run, [[u, spring], [v, spring]], PANEL, 1.);
        }
    }
    for u in [l, r] {
        p.strip(Mat::PAINT, [a, z], [[u, spring - 0.2], [u, spring + 0.02]], 0xbdb2a2, 1.);
    }
}
/// Grey gates across the northern hall and glass beside them (25020, 31162),
/// two ticket machines outside (36477).
fn gates(p: &Place, floor: f64, t: f64) {
    const STEEL: u32 = 0x8f9496;
    const PITCH: f64 = 0.9;
    let first = -3.6;
    for i in 0..7 {
        let u = first + f64::from(i) * PITCH;
        p.block(Mat::STEEL, [t, u, floor + 0.5], [0.28, 1., 1.3], STEEL);
        p.block(Mat::RUBBER, [t, u, floor + 1.01], [0.2, 0.03, 1.1], 0x2c5fa8);
        for s in [-1., 1.] {
            p.block(Mat::RUBBER, [t + s * 0.655, u, floor + 0.72], [0.16, 0.3, 0.012], 0x15191b);
            let pass = (i % 2 == 0) == (s > 0.);
            let (lamp, color) = if pass { (Mat::LIGHT, 0x35e070) } else { (Mat::RED, 0xffffff) };
            p.block(lamp, [t + s * 0.664, u, floor + 0.74], [0.08, 0.08, 0.008], color);
        }
    }
    let last = first + 6. * PITCH;
    // Stops short of the walls, where the tiled ledge begins.
    for [l, r] in [[-13.6, first - 0.3], [last + 0.3, 14.3]] {
        p.block(Mat::GLASS, [t, (l + r) / 2., floor + 0.58], [r - l, 0.8, 0.02], 0x9fc4ba);
        p.block(Mat::STEEL, [t, (l + r) / 2., floor + 1.02], [r - l, 0.05, 0.05], 0xb9bec0);
        let n = js::ceil((r - l) / 1.5);
        for i in js::range(0., n + 1.) {
            p.block(Mat::STEEL, [t, l + (r - l) * i / n, floor + 0.51], [0.05, 1.02, 0.05], 0xb9bec0);
        }
    }
    let title = print(p.b, "Jayang ticket machines", 512., 96., 1.05, |c| {
        rect(c, "#24479a", 0., 0., 512., 96.);
        write(c, "1회용 발매 · 충전", 256., 50., 48., 480., "#fff", 700);
    });
    for u in [4., 4.96] {
        let t = t + 5.;
        p.block(Mat::STEEL, [t, u, floor + 0.95], [0.86, 1.9, 0.7], 0xa9aeb0);
        // They look towards the ways out.
        let front = t + 0.356;
        p.block(Mat::RUBBER, [front, u, floor + 1.36], [0.62, 0.5, 0.01], 0x22262a);
        p.block(Mat::LIGHT, [front + 0.008, u, floor + 1.38], [0.46, 0.34, 0.006], 0x8fd0d6);
        p.block(Mat::PAINT, [front, u + 0.32, floor + 0.62], [0.14, 0.9, 0.01], 0x3f9e4a);
        p.block(Mat::PAINT, [front, u - 0.1, floor + 0.9], [0.5, 0.16, 0.01], 0xe2b43a);
        let yaw = if p.dir > 0. { PI } else { 0. };
        p.b.face(title, p.at(front + 0.004), p.q(u), floor + 1.76, 0.8, 0.15, yaw, WHITE, 0.);
    }
}
