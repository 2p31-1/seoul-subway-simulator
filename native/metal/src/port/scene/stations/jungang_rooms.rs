//! Ticket halls of the Gyeongui-Jungang Line that the common plan does not fit:
//! the rooms in the footbridges of Seobinggo and Eungbong, the gates of Mangu
//! and what sets the hall under Hannam apart. Kinds of things and colours are
//! read off the photographs named at each piece. Where a piece stands and how
//! large it is are estimates.
use super::canopies::vendors;
use super::gate_room::{GateRoom, column, panels};
use super::landing::{FLOOR, Landing, carve, paving};
use super::line2_halls::Upper;
use super::nine_desk::sign;
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::{Hall, gate_line, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{TACTILE_TINT, Wall};
use crate::scene::signs::Signs;
use crate::scene::turnout::platform_access;
use crate::scene::way::gap_at;

const SKIRTING: u32 = 0x2a2829;

/// A box in metres along the line past the stop, across it and above the rail.
type Part = [[f64; 2]; 3];

/// The room in the footbridge of Seobinggo or, over the river, Eungbong. `u`
/// runs along the line in the direction of travel and `q` away from the city,
/// as in `footbridge` of gyeongwon_station.rs, whose solid block it replaces.
struct Bridge<'a> {
    b: &'a Batch,
    st: &'a Platform,
}
impl Bridge<'_> {
    fn d(&self, u: f64) -> f64 {
        self.st.d + self.b.course.dir * u
    }
    fn x(&self, q: f64) -> f64 {
        gap_at(&self.b.course, self.st.d) / 2. + self.b.course.dir * q
    }
    /// The same two ends in the order of the line and of the layout.
    fn span(&self, [p, q]: [f64; 2], at: impl Fn(f64) -> f64) -> [f64; 2] {
        let (p, q) = (at(p), at(q));
        [js::min(p, q), js::max(p, q)]
    }
    fn solid(&self, key: Mat, part: Part, voids: &[Part], color: u32) {
        for [[u, v], [p, q], [low, high]] in carve(part, voids) {
            self.b.box_(key, self.d((u + v) / 2.), self.x((p + q) / 2.), (low + high) / 2., q - p, high - low, v - u, color);
        }
    }
    /// A sheet across the line, seen from both sides.
    fn sheet(&self, key: Mat, u: f64, across: [f64; 2], up: [f64; 2], voids: &[Part], color: u32, tile: f64) {
        for [_, [p, q], [low, high]] in carve([[u - 0.001, u + 0.001], across, up], voids) {
            let at = |q: f64, h: f64| self.b.coord(self.d(u), self.x(q), h);
            let [e, f, g, h] = [at(p, low), at(q, low), at(q, high), at(p, high)];
            self.b.quad(key, e, f, g, h, color, tile);
            self.b.quad(key, f, e, h, g, color, tile);
        }
    }
    /// A strip of the tactile path.
    fn guide(&self, [u, v]: [f64; 2], [p, q]: [f64; 2], y: f64) {
        self.solid(Mat::RIBS, [[u, v], [p, q], [y, y + 0.012]], &[], TACTILE_TINT);
    }
}

/// `footbridge` leaves out its block and the panes in its long walls.
pub fn river_hall(b: &Batch, st: &Platform, labels: &Signs, river: bool) {
    const Y: f64 = 7.21;
    const HIGH: f64 = 3.2;
    const TOP: f64 = 11.11;
    const DOOR: f64 = 2.5;
    let bridge = Bridge { b, st };
    let s = b.course.dir;
    // The outside is that of `footbridge`.
    let (t, l) = if river { (99., 14.) } else { (118., 18.) };
    let (lo, hi) = if river { (-14., 11.) } else { (-27.4, 9.) };
    let (near, far) = (t - l / 2. + 0.19, t + l / 2. - 0.19);
    let (left, right) = (lo + 0.16, hi - 0.16);
    let stairs = if river { 6.34 } else { 7.2 };
    // White walls over dark stone at Seobinggo (19030, 26885), pale brick and
    // light stone at Eungbong (19672, 39924).
    let (wall, floor) = if river { (0xe9e6dc, 0xc3b8a3) } else { (0xe8e7e2, 0x86868a) };

    let mut doors: Vec<Part> = [-1., 1.].iter().map(|k| [[near - 1., near + 1.], [k * stairs - DOOR / 2., k * stairs + DOOR / 2.], [Y - 0.1, Y + 2.45]]).collect();
    // On to the covered stairs over the yard, or down to the street.
    doors.push(if river { [[far - 1., far + 1.], [-12.6, -9.4], [Y - 0.1, Y + 2.45]] } else { [[121.3, 124.7], [hi - 1., hi + 1.], [Y - 0.1, Y + 2.45]] });

    let room = Landing {
        d: bridge.span([near + 0.2, far - 0.2], |u| bridge.d(u)),
        x: bridge.span([left + 0.2, right - 0.2], |q| bridge.x(q)),
        under: Y,
        floor: Y,
        stairs: vec![],
        open: [f64::INFINITY; 2],
    };
    room.shell(b, HIGH);
    paving(b, room.d, room.x, Y + 0.003, floor);
    panels(b, &room, Y + HIGH);

    // Both long walls with a row of windows.
    let window: Part = [[near - 1., far + 1.], [left + 0.5, right - 0.5], [8.3, 10.3]];
    let mut open = doors.clone();
    open.push(window);
    for u in [near, far - 0.2] {
        bridge.solid(Mat::BASE, [[u, u + 0.2], [left, right], [7.15, TOP]], &open, wall);
    }
    for q in [left, right - 0.2] {
        bridge.solid(Mat::BASE, [[near + 0.2, far - 0.2], [q, q + 0.2], [7.15, TOP]], &doors, wall);
    }
    let brick = if river { 0xa98a5c } else { 0xb5643a };
    for (u, side) in [(near, 1.), (far, -1.)] {
        let out = u - side * 0.1;
        bridge.solid(Mat::GLASS, [[out - 0.03, out + 0.03], window[1], window[2]], &doors, 0x9db4ba);
        for i in js::range(1., (hi - lo) / 1.25) {
            let q = lo + i * 1.25;
            bridge.solid(Mat::BASE, [[out - 0.11, out + 0.11], [q - 0.044, q + 0.044], [8.18, 10.38]], &doors, 0xd9dad6);
        }
        for y in [8.21, 9.8, 10.38] {
            bridge.solid(Mat::PAINT, [[out - 0.08, out + 0.08], [lo, hi], [y - 0.05, y + 0.05]], &doors, 0xd9dad6);
        }
        // Bricks below the sills: orange (396, 32696) and tan (39924, 39925).
        let face = u + side * 0.206;
        bridge.sheet(mat("wall-brick"), face, [left + 0.2, right - 0.2], [Y + 0.13, 8.3], &doors, brick, Wall::Brick.pitch());
        bridge.sheet(Mat::BASE, face, [left + 0.2, right - 0.2], [Y, Y + 0.13], &doors, SKIRTING, 1.);
    }

    // The office with the ticket window stands beside the gates.
    let gate = if river { 99. } else { 116. };
    let (office, end) = if river { ([96.5, 101.5], -7.8) } else { ([113.5, 120.], -12.5) };
    let cream = if river { 0xe3dcc6 } else { 0xeceae5 };
    bridge.solid(Mat::BASE, [office, [left + 0.2, end], [Y, Y + HIGH]], &[], cream);
    bridge.solid(Mat::RUBBER, [[office[0] - 0.012, office[1] + 0.012], [left + 0.2, end + 0.012], [Y, Y + 0.13]], &[], SKIRTING);
    front(&bridge, labels, office[1], end, Y, river);

    // Silver gates with arms: five at Seobinggo (19661), four at Eungbong (19672).
    GateRoom {
        gate: bridge.d(gate),
        out: s,
        x: bridge.span([end, right - 0.2], |q| bridge.x(q)),
        floor: Y,
        lanes: if river { 4. } else { 5. },
        blue: false,
    }
    .build(b, st, labels);
    // From the stairs to the path of the gates, and from there to the way out.
    for k in [-1., 1.] {
        let q = k * stairs;
        bridge.guide([near + 0.4, gate - 3.3], [q - 0.15, q + 0.15], Y + 0.003);
    }
    if river {
        bridge.guide([gate + 3.3, 103.9], [-6.55, -6.25], Y + 0.003);
        bridge.guide([103.9, 104.2], [-11.15, -6.25], Y + 0.003);
        bridge.guide([104.2, far - 0.4], [-11.15, -10.85], Y + 0.003);
        // White square columns on black feet (19672, 32681).
        for (u, q) in [(95., 0.), (104., 0.), (104., 6.5)] {
            column(b, bridge.d(u), bridge.x(q), Y, HIGH, false);
        }
    } else {
        bridge.guide([gate + 3.3, 123.15], [7.2, 7.5], Y + 0.003);
        bridge.guide([122.85, 123.15], [7.5, hi - 0.4], Y + 0.003);
        // A red runner in the open part (39949, 39950).
        let [a, z] = bridge.span([120.4, 126.], |u| bridge.d(u));
        let [p, q] = bridge.span([-3., -1.4], |q| bridge.x(q));
        b.sweep(Mat::BASE, a, z, &[P(p, Y + 0.012), P(q, Y + 0.012)], 0xa52a26, 1., 3.2);
    }
}
/// Three ticket machines let into the wall (19735, 19748), a shut window and
/// the map of the network. `u` is the face of the wall and `end` its corner.
fn front(bridge: &Bridge, labels: &Signs, u: f64, end: f64, y: f64, river: bool) {
    let b = bridge.b;
    let yaw = if b.course.dir > 0. { PI } else { 0. };
    let head = sign(b, "Jungang rooms tickets", 768., 128., 1.05, |p| {
        rect(p, "#24519c", 0., 0., 768., 128.);
        write(p, "승차권 자동발매기", 384., 52., 58., 680., "#fff", 700);
        write(p, "Ticketing Machine", 384., 100., 30., 500., "#fff", 500);
    });
    let block = |key: Mat, q: f64, h: f64, [wide, tall, deep]: [f64; 3], color: u32| {
        bridge.solid(key, [[u, u + deep], [q - wide / 2., q + wide / 2.], [y + h - tall / 2., y + h + tall / 2.]], &[], color);
    };
    let print = |key: Mat, q: f64, h: f64, w: f64, tall: f64, out: f64| {
        b.face(key, bridge.d(u + out), bridge.x(q), y + h, w, tall, yaw, WHITE, 0.);
    };
    // The street door of Eungbong opens opposite, so its front is shorter.
    let first = end - if river { 0.7 } else { 1.1 };
    for i in 0..3 {
        let q = first - f64::from(i) * 0.92;
        block(Mat::RUBBER, q, 1.22, [0.86, 1.16, 0.12], 0x1b1d20);
        block(Mat::LIGHT, q, 1.5, [0.44, 0.3, 0.128], 0xd8d4c4);
        block(Mat::PAINT, q - 0.18, 1.08, [0.2, 0.14, 0.135], 0xb8322a);
        block(Mat::PAINT, q + 0.18, 1.08, [0.2, 0.14, 0.135], 0xd9a62c);
    }
    let mid = first - 0.92;
    block(Mat::PAINT, mid, 2.04, [2.72, 0.4, 0.1], 0x24519c);
    print(head, mid, 2.04, 2.2, 0.366, 0.104);
    // Eungbong has the map over the machines (19748, 26888), Seobinggo beside them.
    let (at, high) = if river { (mid, 2.72) } else { (first - 5., 1.65) };
    let wide = if river { 2.6 } else { 3.4 };
    block(Mat::RUBBER, at, high, [wide + 0.08, wide / 4. + 0.08, 0.04], 0x2f4a3c);
    print(labels.map, at, high, wide, wide / 4., 0.045);
    if !river {
        // 19735, 39953: a window with a sill, covered by a print of our own.
        let shut = first - 8.4;
        block(Mat::STEEL, shut, 1.6, [1.9, 1.3, 0.05], 0x5d6468);
        block(Mat::PAINT, shut, 1.6, [1.74, 1.14, 0.056], 0x9fc0dc);
        block(Mat::GRANITE, shut, 0.92, [2., 0.06, 0.3], 0x8d8c88);
    }
}

/// Mangu: a row of blue gates between the stairs and the windows (31444) in
/// the room that crossings.rs builds. `hall` is its middle.
pub fn mangu(b: &Batch, st: &Platform, labels: &Signs, [lo, hi]: [f64; 2], hall: f64) {
    if WEB_LOOK || st.stop.code != "K121" {
        return;
    }
    let (left, right) = (lo - 0.8, hi + 0.8);
    // The stairs end 6.62 m past the stop and the room 11.65 m past it.
    let (gate, end) = (st.d + 9.5, hall + 6.65);
    let lane = gate_line(b, st, labels, [gate, 1.], FLOOR, [left, right], 7., true);
    let guide = |u: f64, v: f64, l: f64, r: f64| {
        b.box_(Mat::RIBS, (u + v) / 2., (l + r) / 2., FLOOR + 0.006, r - l, 0.012, v - u, TACTILE_TINT);
    };
    guide(st.d + 7.6, st.d + 7.9, left + 1.4, right - 1.4);
    guide(st.d + 7.9, gate - 0.9, lane - 0.15, lane + 0.15);
    guide(gate + 0.9, end - 0.75, lane - 0.15, lane + 0.15);
    // Steel cabinets at the side wall: one settles fares before the gates
    // (37043), one sells tickets beyond them (37040).
    for d in [st.d + 8.3, gate + 1.1] {
        b.box_(Mat::STEEL, d, left + 0.2, FLOOR + 0.95, 0.4, 1.9, 0.72, 0xb4b9bb);
        b.box_(Mat::PAINT, d, left + 0.205, FLOOR + 1.8, 0.4, 0.18, 0.7, 0x24519c);
        b.box_(Mat::RUBBER, d, left + 0.205, FLOOR + 1.4, 0.4, 0.4, 0.5, 0x17191b);
        b.box_(Mat::LIGHT, d, left + 0.21, FLOOR + 1.42, 0.4, 0.26, 0.38, 0xd9d3cc);
        b.box_(Mat::PAINT, d + 0.16, left + 0.205, FLOOR + 1.04, 0.4, 0.13, 0.2, 0xb8322a);
        b.box_(Mat::PAINT, d - 0.16, left + 0.205, FLOOR + 1.04, 0.4, 0.13, 0.2, 0x2c5fa8);
    }
}

/// The retaining wall at Hannam and the bank behind it leave out the hall under
/// the platforms: `lay` draws what is left of the stretch on either side. False
/// where they run on as they are.
pub fn bank_beside_hall(c: &Course, wall: Option<&Platform>, [a, z]: [f64; 2], lay: &dyn Fn(f64, f64) -> bool) -> bool {
    let Some(st) = wall.filter(|_| !WEB_LOOK) else { return false };
    let [from, to] = [6.5, 34.3].map(|u| platform_access(c, st) + u);
    if from >= z - 0.01 || to <= a + 0.01 {
        return false;
    }
    for (u, v) in [(a, from), (to, z)] {
        if v - u > 0.01 {
            lay(u, v);
        }
    }
    true
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("Kc") || id != "K113" {
        return;
    }
    let &Hall { y, a, gate, z, left, right, .. } = upper.hall;
    // White panels line the passage behind the gates, stone the hall before them
    // (32691, 32692, 39943).
    for (x, s) in [(left, 1.), (right, -1.)] {
        let line = [P(x + s * 0.007, y + 0.13), P(x + s * 0.007, upper.top - 0.42)];
        b.sweep(Wall::Sheet.material(), a, gate - 0.8, &line, 0xe6e6e3, Wall::Sheet.pitch(), 3.2);
    }
    // Wooden benches with backs (39945).
    for d in [gate - 5.4, gate - 3.2] {
        let part = |x: f64, h: f64, w: f64, tall: f64, long: f64| b.box_(Mat::PAINT, d, left + x, y + h, w, tall, long, 0x8a4f2a);
        part(0.36, 0.43, 0.44, 0.05, 1.7);
        part(0.13, 0.66, 0.05, 0.5, 1.7);
        for o in [-0.83, 0.83] {
            b.box_(Mat::PAINT, d + o, left + 0.34, y + 0.31, 0.5, 0.62, 0.05, 0x7a4424);
        }
    }
    // Two machines beside a yellow charger for wheelchairs (39942).
    if z - gate > 15. {
        // Past the map of the network.
        let d = gate + 14.1;
        vendors(b, d, left + 0.41, y, 1., &[0x8f9599, 0xb4b9bc], false);
        b.box_(Mat::PAINT, d - 1.62, left + 0.27, y + 0.5, 0.5, 1., 0.6, 0xe8a91c);
        b.box_(Mat::PAINT, d - 1.62, left + 0.08, y + 1.28, 0.08, 0.56, 0.5, 0xe8a91c);
        b.box_(Mat::RUBBER, d - 1.62, left + 0.124, y + 1.3, 0.01, 0.44, 0.4, 0x2b2622);
    }
}
