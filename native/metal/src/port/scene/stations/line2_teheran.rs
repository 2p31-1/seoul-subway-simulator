//! Fittings of the underground stations of Line 2 from Jamsil to Seoul Nat'l Univ. of Education, on the platforms
//! and in the ticket halls. Places and sizes are estimates unless a photograph
//! is named for them.
use super::hall_fittings::print;
use super::line2_halls::{Picture, Side, Upper, striped};
use super::metro_kit::{extinguisher, hydrant, notice_board, sos_pillar};
use super::tower_cooler::tower_cooler;
use crate::canvas::{Align, Baseline, Font, css};
use crate::geom::{Color, Vector3};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::concourse::{Hall, MOUTH_WIDTH, RISER};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::platform_finish::Wall;

/// Bays of the platform walls in station.rs.
const BAY: f64 = 4.7;
/// Benches stand in the middle of these bays.
const BENCHES: [i32; 2] = [4, 8];
/// What stands against a platform wall, in the gap between two bays of posters.
#[derive(Clone, Copy)]
enum Thing {
    Hydrant,
    Phone,
    Cooler,
    /// A folded ramp for wheelchairs.
    Ramp,
    Extinguisher,
}
/// Seen on the platforms, in our order: coolers 764, 765, 33795, 33399 and
/// 38327, red telephones 33535, 2736 and 3304, hydrants 3534, 26249 and 33621,
/// ramps 26697, 28207, 2723, 3146 and 26699, an extinguisher 3562.
fn things(id: &str) -> &'static [Thing] {
    use Thing::*;
    match id {
        "216" => &[Cooler, Ramp],
        "217" => &[Phone, Cooler],
        "218" => &[Phone, Cooler, Ramp],
        "220" => &[Hydrant, Ramp, Cooler],
        "221" => &[Ramp, Extinguisher],
        "222" => &[Extinguisher],
        "223" => &[Hydrant, Phone, Cooler],
        _ => &[],
    }
}
/// Number of the last bay on either side of the middle.
fn last_bay(half: f64) -> i32 {
    js::floor((half - 3.) / BAY) as i32
}
/// Bays with posters, as station.rs hangs them: neither a name board nor a map.
fn posters(n: i32, end: i32) -> bool {
    n != 0 && n.abs() <= end && (n + end) % 3 != 1 && (n + end) % 5 != 2
}
/// Clear of the stairs in the middle of the platform.
fn beside_stairs(o: f64) -> bool {
    !(-15. ..5.).contains(&o)
}
/// Gaps between two bays of posters, from the middle of the platform, without
/// those of the blue lockers. The nearest come first.
fn gaps(half: f64) -> Vec<f64> {
    let end = last_bay(half);
    let all: Vec<f64> = (-end..end).filter(|&n| posters(n, end) && posters(n + 1, end)).map(|n| (f64::from(n) + 0.5) * BAY).collect();
    let locker = |near: f64| all.iter().copied().min_by(|p, q| js::abs(p - near).total_cmp(&js::abs(q - near)));
    let taken = [locker(-25.85), locker(30.55)];
    let mut free: Vec<f64> = all.iter().copied().filter(|&o| beside_stairs(o) && js::abs(o) + 2. < half && !taken.contains(&Some(o))).collect();
    free.sort_by(|p, q| js::abs(*p).total_cmp(&js::abs(*q)));
    free
}
/// Bays of posters nearest to the stairs that a portal can take up.
fn portals(half: f64) -> Vec<f64> {
    let end = last_bay(half);
    let fits = |n: &i32| posters(*n, end) && !BENCHES.contains(&n.abs()) && beside_stairs(f64::from(*n) * BAY);
    [(2..=end).find(fits), (4..=end).map(|n| -n).find(fits)].into_iter().flatten().map(|n| f64::from(n) * BAY).collect()
}

pub fn platform(b: &Batch, id: &str, side: &Side) {
    let &Side { a, z, x, sign, floor, ceiling, centre, half, boards } = side;
    let within = |d: f64, room: f64| d - room > a && d + room < z;
    let mut doors = vec![];
    if id == "216" {
        doors = portals(half);
        for d in doors.iter().map(|o| centre + o).filter(|d| within(*d, 2.2)) {
            portal(b, d, x, sign, floor, ceiling);
        }
    }
    let kinds = things(id);
    let places = gaps(half).into_iter().filter(|o| doors.iter().all(|p| js::abs(p - o) > 2.9)).map(|o| centre + o).filter(|d| within(*d, 1.5));
    for (d, thing) in places.zip(kinds.iter().cycle()) {
        match thing {
            Thing::Hydrant => hydrant(b, d - 0.12, x, sign, floor),
            Thing::Phone => sos_pillar(b, d, x, sign, floor),
            Thing::Cooler => tower_cooler(b, d, x + sign * 0.24, sign, floor, 0xe2e4e1),
            Thing::Ramp => folded_ramp(b, d, x, sign, floor),
            Thing::Extinguisher => extinguisher(b, d, x + sign * 0.17, floor),
        }
    }
    for (i, &d) in boards.iter().enumerate().filter(|(_, d)| beside_stairs(**d - centre) && within(**d, 2.2)) {
        // Sheets under the plaque (28026, 7747).
        let bench = BENCHES.iter().any(|n| js::abs(js::abs(d - centre) - f64::from(*n) * BAY) < 2.8);
        if id == "222" && i % 2 == 0 && !bench {
            notice_board(b, d, x, floor + 0.6, sign);
        } else if matches!(id, "216" | "218" | "220" | "222") && i % 2 == 1 {
            // Below the green band (3337, 28639, 3632, 2723, 3562).
            let low = matches!(id, "216" | "220");
            hand_lamps(b, d + 1.55 * b.course.dir, x, sign, floor + if low { 0.9 } else { 1.03 });
        }
    }
}
/// Red case with emergency lamps.
fn hand_lamps(b: &Batch, d: f64, x: f64, s: f64, y: f64) {
    b.box_(Mat::PAINT, d, x + s * 0.05, y, 0.1, 0.4, 0.46, 0xa9262a);
    b.box_(Mat::BASE, d, x + s * 0.102, y - 0.02, 0.004, 0.22, 0.4, 0x2a1b1b);
    for o in [-0.13, 0., 0.13] {
        b.box_(Mat::PAINT, d + o, x + s * 0.112, y - 0.02, 0.02, 0.18, 0.07, 0xc23a38);
    }
}
/// Two rails with treads between them, folded and leant on the wall.
fn folded_ramp(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    const TUBE: u32 = 0xb7bcbe;
    let at = |u: f64, h: f64, out: f64| b.coord(d + u, x + s * out, f + h);
    for (h, out) in [(0.08, 0.34), (0.82, 0.12)] {
        b.rod(Mat::STEEL, at(-0.62, h, out), at(0.62, h, out), 0.024, TUBE, 0.);
    }
    for i in js::range_to(-3., 3.) {
        b.rod(Mat::STEEL, at(i * 0.2, 0.08, 0.34), at(i * 0.2, 0.82, 0.12), 0.012, 0x9da3a6, 0.);
    }
    for u in [-0.62, 0.62] {
        b.rod(Mat::STEEL, at(u, 0.08, 0.34), at(u, 0.82, 0.12), 0.024, TUBE, 0.);
        b.rod(Mat::STEEL, at(u, 0.82, 0.12), at(u * 0.8, 0.98, 0.1), 0.018, TUBE, 0.);
    }
}

fn both(b: &Batch, p: [Vector3; 4], color: u32, light: f64) {
    let [q, r, s, t] = p;
    let tone = *Color::of(color).multiply_scalar(light);
    b.quad(Mat::BASE, q, r, s, t, tone, 1.);
    b.quad(Mat::BASE, t, s, r, q, tone, 1.);
}
/// Turquoise panels round a flat arch, closed by three more of them (27544,
/// 4182). It stands far enough off the wall to take the place of a pair of
/// posters. The real ones open to the stairs and to the other platform.
fn portal(b: &Batch, d: f64, x: f64, sign: f64, floor: f64, top: f64) {
    const TEAL: u32 = 0x5fb0b2;
    const JOINT: u32 = 0x24494b;
    const BASE: u32 = 0x262328;
    const BACK: f64 = 0.16;
    const FRONT: f64 = 0.44;
    let (half, wide, spring, crown) = (1.3, 1.88, 2.05, 2.5);
    let at = |u: f64, h: f64, out: f64| b.coord(d + u, x + sign * out, floor + h);
    let front = |[l, r]: [f64; 2], [low, high]: [f64; 2], out: f64, color: u32, light: f64| {
        both(b, [at(l, low, out), at(r, low, out), at(r, high, out), at(l, high, out)], color, light);
    };
    front([-half, half], [0., crown], BACK, TEAL, 0.78);
    front([-half, half], [0., 0.14], BACK + 0.008, BASE, 1.);
    for u in [-0.44, 0.44] {
        front([u - 0.012, u + 0.012], [0.14, crown], BACK + 0.006, JOINT, 1.);
    }
    front([-half, half], [1.19, 1.21], BACK + 0.006, JOINT, 1.);
    for s in [-1., 1.] {
        let [l, r] = if s < 0. { [-wide, -half] } else { [half, wide] };
        front([l, r], [0., top], FRONT, TEAL, 1.);
        front([l, r], [0., 0.14], FRONT + 0.008, BASE, 1.);
        front([l, r], [1.19, 1.21], FRONT + 0.006, JOINT, 1.);
        for (u, high, light) in [(s * wide, top, 0.9), (s * half, spring, 0.7)] {
            both(b, [at(u, 0., 0.), at(u, 0., FRONT), at(u, high, FRONT), at(u, high, 0.)], TEAL, light);
        }
    }
    let bend = |k: f64| {
        let t = PI * k / 12.;
        [-half * js::cos(t), spring + (crown - spring) * js::sin(t)]
    };
    for k in js::range(0., 12.) {
        let ([u, h], [v, i]) = (bend(k), bend(k + 1.));
        both(b, [at(u, h, FRONT), at(v, i, FRONT), at(v, top, FRONT), at(u, top, FRONT)], TEAL, 1.);
        both(b, [at(u, h, BACK), at(v, i, BACK), at(v, i, FRONT), at(u, h, FRONT)], TEAL, 0.62);
    }
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    let &Upper { hall, posts, .. } = upper;
    let y = hall.y;
    match id {
        // A wood of bare trees on the right of the stairs, grey courses that
        // climb with them on the left (23561).
        "217" => {
            for (cheek, right) in cheeks(b, hall) {
                if right {
                    cheek.line(Wall::Panel, 0x9fa04a);
                    cheek.trees();
                } else {
                    cheek.line(Wall::Panel, 0xd8cbb6);
                    for course in [[0., 0.42], [0.95, 2.]] {
                        cheek.course(course, 0.014, 0x9a9da3);
                    }
                }
                cheek.skirting();
            }
        }
        "218" => {
            // One more column in yellow (4647, 32326, 52275).
            if let Some(&[d, x, r, h]) = posts.get(5) {
                striped(b, [d, x, y], r, [0.14, h - 0.1], 24., &|_| 0xdba62c);
            }
            exit_graphics(b, hall);
        }
        // Lanterns on the columns (25964) and pale green tiles on the walls of
        // the stairs to the street (32179).
        "221" => {
            for &[d, x, r, _] in posts.iter().filter(|p| p[0] > hall.gate + 3. && p[0] < hall.gate + 10.) {
                lanterns(b, d, x, y, r);
            }
            for (cheek, _) in cheeks(b, hall) {
                cheek.line(Wall::Brick, 0xc1cdbd);
                cheek.skirting();
            }
        }
        // Navy stripes with a sharp bend on white hexagons (31951).
        "222" => {
            for (cheek, _) in cheeks(b, hall) {
                cheek.line(Wall::Hex, 0xdddbd3);
                cheek.chevrons();
                cheek.skirting();
            }
        }
        // Polished pale slabs with brown strips over the joints (31935, 38315).
        "223" => {
            for (cheek, _) in cheeks(b, hall) {
                cheek.line(Wall::Panel, 0xe9e4da);
                for u in js::upto(0.9, cheek.long - 0.3, 1.8) {
                    cheek.upright([u - 0.045, u + 0.045], [0.3, 2.1], 0xa08468);
                    cheek.upright([u - 0.045, u + 0.045], [1.16, 1.24], 0x3a3634);
                }
                cheek.skirting();
            }
        }
        _ => {}
    }
}

/// One wall beside the stairs from a hall to the street. Heights count from the
/// line of the treads, distances from the back wall of the hall.
struct Cheek<'a> {
    b: &'a Batch,
    z: f64,
    /// Face of the wall, and the way from it to the stairs.
    x: f64,
    sign: f64,
    y: f64,
    rise: f64,
    run: f64,
    long: f64,
}
/// Where the treads start, as in `exits` of concourse.rs.
const FOOT: f64 = 0.6;
const CLEAR: f64 = 2.46;
/// All four of them, and whether they lie on the right for somebody going up.
fn cheeks<'a>(b: &'a Batch, hall: &Hall) -> Vec<(Cheek<'a>, bool)> {
    let half = MOUTH_WIDTH / 2.;
    let n = hall.climb();
    let wall = |x: f64, sign: f64| Cheek { b, z: hall.z, x, sign, y: hall.y, rise: n * RISER, run: n * 0.3, long: hall.mouth_run() };
    hall.mouths.into_iter().flat_map(|x| [(wall(x - half, 1.), false), (wall(x + half, -1.), true)]).collect()
}
impl Cheek<'_> {
    fn at(&self, u: f64, h: f64, out: f64) -> Vector3 {
        let up = if self.run > 0. { js::min(1., js::max(0., (u - FOOT) / self.run)) } else { 0. };
        self.b.coord(self.z + u, self.x + self.sign * out, self.y + self.rise * up + h)
    }
    /// Another finish over the whole wall. The treads and the ceiling hide the rest.
    fn line(&self, wall: Wall, color: u32) {
        let x = self.x + self.sign * 0.007;
        self.b.sweep(wall.material(), self.z, self.z + self.long, &[P(x, self.y), P(x, self.y + self.rise + CLEAR + 0.02)], color, wall.pitch(), 3.2);
    }
    /// A band that climbs with the stairs.
    fn course(&self, [low, high]: [f64; 2], out: f64, color: u32) {
        let ends = [0., FOOT, FOOT + self.run / 2., FOOT + self.run, self.long];
        for part in ends.windows(2).filter(|p| p[1] - p[0] > 0.01) {
            let (u, v) = (part[0], part[1]);
            both(self.b, [self.at(u, low, out), self.at(v, low, out), self.at(v, high, out), self.at(u, high, out)], color, 1.);
        }
    }
    fn skirting(&self) {
        self.course([0., 0.28], 0.024, 0x2a2829);
    }
    fn upright(&self, [u, v]: [f64; 2], [low, high]: [f64; 2], color: u32) {
        let out = if high - low < 0.2 { 0.019 } else { 0.015 };
        both(self.b, [self.at(u, low, out), self.at(v, low, out), self.at(v, high, out), self.at(u, high, out)], color, 1.);
    }
    fn chevrons(&self) {
        const WIDE: f64 = 0.5;
        const BEND: f64 = 0.55;
        const TURN: f64 = 1.3;
        let (key, pitch) = (Wall::Hex.material(), Wall::Hex.pitch());
        for u in js::upto(0.1, self.long - WIDE - BEND, 1.2) {
            for ([p, low], [q, high]) in [([u, 0.], [u + BEND, TURN]), ([u + BEND, TURN], [u, CLEAR])] {
                let at = |v: f64, h: f64| self.at(v, h, 0.015);
                let c = [at(p, low), at(p + WIDE, low), at(q + WIDE, high), at(q, high)];
                self.b.quad(key, c[0], c[1], c[2], c[3], 0x2d3357, pitch);
                self.b.quad(key, c[3], c[2], c[1], c[0], 0x2d3357, pitch);
            }
        }
    }
    /// Trunks and boughs of our own.
    fn trees(&self) {
        let picture = Picture { b: self.b, at: &|u, h| self.at(u, h, 0.015) };
        let count = js::floor((self.long - 1.) / 0.85);
        for i in js::range(0., count) {
            let u = 0.55 + i * 0.85;
            let color = [0x4b4c3a, 0xb7baa2, 0x5a5b45][i as usize % 3];
            let lean = [0.07, -0.05, 0.03, -0.08][i as usize % 4];
            let fork = [1.1, 0.75, 1.35][i as usize % 3];
            picture.limb([u, 0.], [u + lean, fork], 0.13, 0.09, color);
            for (k, o) in [-0.3, -0.08, 0.26].into_iter().enumerate() {
                let bend = [u + lean + o * 0.6, fork + 0.4 + 0.12 * k as f64];
                picture.limb([u + lean, fork - 0.04], bend, 0.07, 0.05, color);
                picture.limb(bend, [u + lean + o, CLEAR - 0.02], 0.05, 0.025, color);
            }
        }
    }
}

/// A pair of glass lanterns on short arms, one on each side of the column.
fn lanterns(b: &Batch, d: f64, x: f64, y: f64, r: f64) {
    for s in [-1., 1.] {
        let at = x + s * (r + 0.17);
        b.box_(Mat::STEEL, d, x + s * (r + 0.07), y + 2.04, 0.2, 0.04, 0.05, 0xaeb3b5);
        b.pole(Mat::STEEL, d, at, y + 2.05, 0.07, 0.03, 0xaeb3b5);
        b.pole(Mat::LAMP, d, at, y + 2.17, 0.055, 0.2, 0xfff6e6);
        b.pole(Mat::STEEL, d, at, y + 2.285, 0.1, 0.03, 0xaeb3b5);
    }
}

/// Large boards beside the ways out: a yellow field with two pictures over a
/// pale blue one with the words (39186). The number of the exit is left out.
fn exit_graphics(b: &Batch, hall: &Hall) {
    let &Hall { y, z, left, right, mouths, .. } = hall;
    let half = MOUTH_WIDTH / 2.;
    let key = print(b, "Sports Complex exit board", 680., 800., 0.9, |p| {
        let rect = |color: &str, x: f64, y: f64, w: f64, h: f64| {
            p.set_fill_style(css(color));
            p.fill_rect(x, y, w, h);
        };
        rect("#eef0f0", 0., 0., 680., 800.);
        rect("#c9b53a", 0., 0., 680., 270.);
        for x in [90., 370.] {
            rect("#f4f5f3", x, 120., 220., 130.);
            rect("#8fb4d0", x + 8., 128., 204., 114.);
            rect("#5d6f63", x + 8., 200., 204., 42.);
        }
        rect("#b4c6d0", 0., 320., 680., 480.);
        p.set_fill_style(css("#26282b"));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        for (text, size, at) in [("EXIT", 170., 500.), ("나가는 곳", 84., 650.)] {
            p.set_font(Font::new(station_font(false, text), 700, size));
            p.fill_text(text, 340., at, 560.);
        }
    });
    for [l, r] in [[left, mouths[0] - half], [mouths[1] + half, right]] {
        if r - l > 2. {
            b.face(key, z - 0.02, (l + r) / 2., y + 1.25, 1.7, 2., 0., WHITE, 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_on_the_walls_stands_in_the_way_of_another() {
        for half in [100., 105., 108., 112., 116.] {
            let (free, doors) = (gaps(half), portals(half));
            assert!(free.len() > 2, "{half}");
            assert_eq!(doors.len(), 2, "{half}");
            for o in free.iter().chain(&doors) {
                assert!(beside_stairs(*o) && js::abs(*o) < half);
            }
            for o in &free {
                assert!(BENCHES.iter().all(|n| js::abs(js::abs(*o) - f64::from(*n) * BAY) > 2.3));
            }
        }
    }
}
