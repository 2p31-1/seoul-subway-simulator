//! The finish of the ticket hall over the Gyeongui-Jungang platforms of
//! Wangsimni, on the common hall that `wangsimni_hall` of gyeongwon_station.rs
//! plans: bands and a star in the floor, lit panels over the gates, dark
//! lattice in the ceiling and a few things beside the gates. Kinds and colours
//! are read off photographs 24924, 26263 and 26840. Places and sizes are
//! estimates that fit the room, which is lower and shorter than the real one.
//! Walls, paving, lamps and the number of gates are in concourse.json.
use super::line2_halls::Upper;
use super::nine_desk::sign;
use crate::course::Course;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, arrow, gate_span, rect, write};
use crate::scene::floor_mirror::mirror_lamp;
use crate::scene::geometry::*;
use crate::scene::platform_finish::GLOSS_PAVING;

const RED_STONE: u32 = 0x7a463d;
const DARK_STONE: u32 = 0x5d6064;
/// Middle of the star: metres outside the gates, and from the right wall. It
/// keeps clear of the tactile path and of the ways out.
const STAR: [f64; 2] = [8.9, 5.9];

/// Called when the common hall stands. Seen from outside the gates +x lies on
/// the left.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || id != "K116" || !b.course.line.code.starts_with("Kc") {
        return;
    }
    let hall = upper.hall;
    let c: &Course = &b.course;
    let row = gate_span(c, c.nearest(hall.track_d(hall.gate)), hall);
    ground(b, hall, row[1]);
    star(b, hall);
    gate_light(b, hall, upper.top);
    lattice(b, hall, upper.top);
    machine(b, hall, row[0]);
    // Lit cases in blue frames on the wall beside the gates (26263), without
    // their posters.
    for d in [hall.gate + 2.3, hall.gate + 3.7] {
        if (upper.bare)(d, 0.6, 1) {
            b.box_(Mat::PAINT, d, hall.right - 0.05, hall.y + 1.3, 0.1, 1.8, 1.1, 0x2d5fa8);
            b.box_(Mat::LIGHT, d, hall.right - 0.056, hall.y + 1.3, 0.112, 1.6, 0.94, 0xd9e4ea);
        }
    }
}

/// Another stone let into the floor.
fn inlay(b: &Batch, hall: &Hall, [u, v]: [f64; 2], [l, r]: [f64; 2], color: u32) {
    let h = hall.y + 0.005;
    b.sweep(GLOSS_PAVING, u, v, &[P(l, h), P(r, h)], color, 2.4, 3.2);
}

/// A dark red band before the gates (24924, 26263), and a blue sheet on the
/// floor that points at the wide lane (24924).
fn ground(b: &Batch, hall: &Hall, wide: f64) {
    let &Hall { y, gate, left, right, .. } = hall;
    inlay(b, hall, [gate + 4.1, gate + 4.6], [left, right], RED_STONE);
    let sheet = sign(b, "Wangsimni room floor", 512., 352., 0.6, |p| {
        rect(p, "#23479b", 0., 0., 512., 352.);
        arrow(p, 256., 96., 66., 0., "#ffffff");
        write(p, "타는 곳", 256., 230., 88., 460., "#ffffff", 700);
        write(p, "To Trains", 256., 308., 42., 460., "#ffffff", 500);
    });
    b.face(sheet, gate + 2.9, wide + 1., y + 0.008, 1.3, 0.9, PI, WHITE, -HALF);
}

/// A compass star in white and dark red inside a dark grey frame (26840).
fn star(b: &Batch, hall: &Hall) {
    let (d, x) = (hall.gate + STAR[0], hall.right - STAR[1]);
    let (long, wide, band) = (3.8, 5.1, 0.4);
    for s in [-1., 1.] {
        let e = d + s * (long - band / 2.);
        inlay(b, hall, [e - band / 2., e + band / 2.], [x - wide, x + wide], DARK_STONE);
        let e = x + s * (wide - band / 2.);
        inlay(b, hall, [d - long + band, d + long - band], [e - band / 2., e + band / 2.], DARK_STONE);
    }
    let polar = |turn: f64, r: f64| [d + js::cos(turn) * r, x + js::sin(turn) * r];
    let middle = [d, x];
    for i in 0..8 {
        let turn = f64::from(i) * PI / 4.;
        let tip = polar(turn, if i % 2 == 0 { 3.2 } else { 2.1 });
        let half = [(middle[0] + tip[0]) / 2., (middle[1] + tip[1]) / 2.];
        for (o, color) in [(-1., 0xeeebe4), (1., 0x6e2f2b)] {
            let mut ring = [middle, polar(turn + o * PI / 8., 0.7), tip, half];
            let place = |[d, x]: [f64; 2]| b.coord(d, x, hall.y + 0.006);
            let [e, f, g] = [ring[0], ring[1], ring[2]].map(place);
            let mut normal = f - e;
            normal.cross(g - e);
            // Quads show their front only.
            if normal.y < 0. {
                ring.reverse();
            }
            b.quad_uv(GLOSS_PAVING, ring.map(|[d, x]| (place([d, x]), [x / 2.4, d / 2.4])), color);
        }
    }
}

/// Lit panels between dark bars from wall to wall over the gates (24924,
/// 26263). Three to every row of the common lamps, so that those over the
/// gates lie behind the middle of a panel. The floor shows them as a pale
/// patch, not as crisply as the small lamps.
fn gate_light(b: &Batch, hall: &Hall, top: f64) {
    let &Hall { gate, left, right, .. } = hall;
    let n = 3. * js::max(3., js::round((right - left) / 3.4));
    let w = (right - left) / n;
    b.box_(Mat::BASE, gate, (left + right) / 2., top - 0.026, right - left, 0.048, 3.8, 0x3a3530);
    let before = b.lamps.borrow().as_ref().map(Vec::len);
    for i in js::range(0., n) {
        for o in [-1.24, 0., 1.24] {
            b.box_(Mat::LAMP, gate + o, left + (i + 0.5) * w, top - 0.056, w - 0.07, 0.016, 1.16, 0xfff0d6);
        }
    }
    if let Some(before) = before {
        // Joined from wall to wall and mirrored at full strength they whitened the
        // stone. One weak image takes their place.
        if let Some(lamps) = b.lamps.borrow_mut().as_mut() {
            lamps.truncate(before);
        }
        let back = gate - hall.well[1];
        mirror_lamp(b, gate, (left + right) / 2., hall.y, right - left - 0.4, 3.64, top - 0.064 - hall.y, left, right, 1., back, hall.z - gate);
    }
}

/// Fields of dark lattice one inside the other over the star (26840). The real
/// ceiling rises there. This one is flat, and the small lamps hang below it.
fn lattice(b: &Batch, hall: &Hall, top: f64) {
    const CELL: f64 = 0.6;
    let (d, x) = (hall.gate + 8., hall.right - STAR[1]);
    let field = |[u, v]: [f64; 2], [l, r]: [f64; 2]| {
        let (long, wide) = (v - u, r - l);
        let (at, mid) = (d + (u + v) / 2., x + (l + r) / 2.);
        b.box_(Mat::BASE, at, mid, top - 0.012, wide, 0.012, long, 0x6c7074);
        for i in js::range(1., js::round(long / CELL)) {
            b.box_(Mat::BASE, d + u + i * CELL, mid, top - 0.021, wide, 0.008, 0.05, 0xb9bbb9);
        }
        for i in js::range(1., js::round(wide / CELL)) {
            b.box_(Mat::BASE, at, x + l + i * CELL, top - 0.021, 0.05, 0.008, long, 0xb9bbb9);
        }
    };
    // A ring, and the square in the middle.
    let (long, wide, deep) = (4.2, 5.4, 1.2);
    for [u, v] in [[-long, deep - long], [long - deep, long]] {
        field([u, v], [-wide, wide]);
    }
    for [l, r] in [[-wide, deep - wide], [wide - deep, wide]] {
        field([deep - long, long - deep], [l, r]);
    }
    field([-0.6, 0.6], [-1.2, 1.2]);
}

/// A tall grey machine ends the row of gates (24924, 26263). It stands in the
/// line of the barrier, `first` is the gate next to it.
fn machine(b: &Batch, hall: &Hall, first: f64) {
    let &Hall { y, gate: g, .. } = hall;
    let x = first - 0.78;
    b.box_(Mat::STEEL, g, x, y + 0.92, 1., 1.84, 0.8, 0x6f7477);
    b.box_(Mat::RUBBER, g + 0.406, x, y + 1.4, 0.8, 0.42, 0.014, 0x1b1f22);
    b.box_(Mat::LIGHT, g + 0.414, x - 0.12, y + 1.4, 0.42, 0.28, 0.01, 0x8fb8d8);
    b.box_(Mat::STEEL, g + 0.42, x, y + 1.02, 0.8, 0.04, 0.1, 0xa3a8aa);
    b.box_(Mat::RUBBER, g + 0.406, x, y + 0.62, 0.36, 0.14, 0.014, 0x1b1f22);
}
