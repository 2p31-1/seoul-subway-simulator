//! Rooms over the tracks where the stairs of the platforms come up, without
//! ticket gates: the passages of Yamok, Hanyang University at Ansan, Mangu and
//! Cheonmasan, and the bridges of Guro and Noryangjin. The outside of each
//! belongs to its own station. Sizes inside are estimates.
use crate::course::Course;
use crate::geom::Vector3;
use crate::js;
use crate::lines::smoothstep;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P};
use crate::scene::platform_finish::{CEILING, CEILING_PITCH, GLOSS_PAVING};
use std::sync::RwLock;

/// Height of the last tread of the usual stairs.
pub const FLOOR: f64 = 7.62;
/// From the floor to the ceiling.
pub const HEAD: f64 = 2.8;
/// Pale stone of the floors.
pub const STONE: u32 = 0xc9c8c3;

/// Polished slabs, as in the halls of `concourse`.
pub fn paving(b: &Batch, [a, z]: [f64; 2], [left, right]: [f64; 2], y: f64, color: u32) {
    b.sweep(GLOSS_PAVING, a, z, &[P(left, y), P(right, y)], color, 2.4, 3.2);
}
/// White panels just under a ceiling.
pub fn ceiling(b: &Batch, [a, z]: [f64; 2], [left, right]: [f64; 2], y: f64) {
    b.sweep(CEILING, a, z, &[P(left, y - 0.01), P(right, y - 0.01)], 0xe9e9e6, CEILING_PITCH, 3.2);
}

/// Where the rooms built so far lie on the map.
#[derive(Default)]
struct Rooms(RwLock<Vec<Room>>);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Room {
    /// Middle of the floor.
    middle: Vector3,
    /// Direction of the line on the map.
    along: [f64; 2],
    /// Half the length and half the width.
    half: [f64; 2],
}
impl Room {
    fn share(&self, eye: Vector3) -> f64 {
        let [u, v] = [eye.x - self.middle.x, eye.z - self.middle.z];
        let up = eye.y - self.middle.y;
        if up > HEAD + 0.1 {
            return 0.;
        }
        let [p, q] = self.along;
        let inside = js::min(self.half[0] - (u * p + v * q).abs(), self.half[1] - (v * p - u * q).abs());
        smoothstep(0., 0.8, inside) * smoothstep(-0.6, 1., up)
    }
}
/// Lets the light in a room follow its lamps instead of the sky.
pub fn keep_room(b: &Batch, [a, z]: [f64; 2], [left, right]: [f64; 2], floor: f64) {
    let (d, x) = ((a + z) / 2., (left + right) / 2.);
    let (middle, end) = (b.coord(d, x, floor), b.coord(z, x, floor));
    let [u, v] = [end.x - middle.x, end.z - middle.z];
    let long = js::hypot(&[u, v]);
    let room = Room { middle, along: [u / long, v / long], half: [long, (right - left) / 2.] };
    let mut rooms = b.course.memo.peek(Rooms::default).0.write().unwrap();
    // A station that comes back into sight is built again.
    if !rooms.contains(&room) {
        rooms.push(room);
    }
}
/// 1 for an eye well inside one of these rooms, 0 outside them. A train on a
/// lane may see the rooms of its reference course.
pub fn within_room(c: &Course, eye: Vector3) -> f64 {
    let share = |c: &Course| c.memo.peek(Rooms::default).0.read().unwrap().iter().map(|room| room.share(eye)).fold(0., js::max);
    js::max(share(c), c.track.lane.as_ref().map_or(0., |lane| share(&lane.course)))
}

pub struct Landing {
    /// Both ends along the line, inside the walls.
    pub d: [f64; 2],
    /// Both sides, inside the walls.
    pub x: [f64; 2],
    /// Underside of the slab.
    pub under: f64,
    /// Top of the floor.
    pub floor: f64,
    /// Middles of the stairs.
    pub stairs: Vec<f64>,
    /// The floor is open between these distances.
    pub open: [f64; 2],
}
impl Landing {
    /// Sides of the openings, in order.
    pub fn holes(&self) -> Vec<[f64; 2]> {
        let mut holes: Vec<_> = self.stairs.iter().map(|x| [x - 1.23, x + 1.23]).collect();
        js::sort_by(&mut holes, |p, q| p[0] - q[0]);
        holes
    }
    /// Pieces of a storey between `x`, open over the stairs.
    fn pieces(&self, [a, z]: [f64; 2], [left, right]: [f64; 2], mut lay: impl FnMut([f64; 2], [f64; 2])) {
        let [from, to] = self.open.map(|d| js::min(d, z));
        let mut piece = |u: f64, v: f64, l: f64, r: f64| {
            if v - u > 0.01 && r - l > 0.01 {
                lay([u, v], [l, r]);
            }
        };
        piece(a, from, left, right);
        piece(to, z, left, right);
        let mut edge = left;
        for [l, r] in self.holes().into_iter().chain([[right; 2]]) {
            piece(js::max(a, from), js::min(z, to), edge, l);
            edge = r;
        }
    }
    /// The slab, stone on top of it, the ceiling and two rows of lamps. `out` is
    /// how far the slab reaches past the room along and across the line.
    pub fn build(&self, b: &Batch, slab: u32, out: [f64; 2]) {
        self.build_with(b, slab, out, |room| room.finish(b));
    }
    /// The slab with another finish over it.
    pub fn build_with(&self, b: &Batch, slab: u32, out: [f64; 2], finish: impl FnOnce(&Self)) {
        let &Self { d: [a, z], x: [left, right], under, floor, .. } = self;
        let top = floor - 0.02;
        self.pieces([a - out[0], z + out[0]], [left - out[1], right + out[1]], |[u, v], [l, r]| {
            b.box_(Mat::CEMENT, (u + v) / 2., (l + r) / 2., (under + top) / 2., r - l, top - under, v - u, slab);
        });
        finish(self);
    }
    /// The same without the slab.
    pub fn finish(&self, b: &Batch) {
        self.shell(b, HEAD);
        let &Self { d: [a, z], x: [left, right], floor, .. } = self;
        for t in [0.27, 0.73] {
            for x in js::upto(left + 1.6, right - 0.8, 3.) {
                b.box_(Mat::LAMP, a + (z - a) * t, x, floor + HEAD - 0.02, 1.3, 0.05, 0.22, 0xf4f8ff);
            }
        }
    }
    /// The floor, its rails and a ceiling `head` above it, without lamps.
    pub fn shell(&self, b: &Batch, head: f64) {
        let &Self { d: [a, z], x: [left, right], floor, .. } = self;
        self.pieces([a, z], [left, right], |[u, v], [l, r]| {
            paving(b, [u, v], [l, r], floor, STONE);
        });
        let (mid, wide) = ((left + right) / 2., right - left);
        b.box_(Mat::BASE, (a + z) / 2., mid, floor + head + 0.05, wide, 0.1, z - a, 0xe4e4e0);
        ceiling(b, self.d, self.x, floor + head);
        self.rails(b);
        keep_room(b, self.d, self.x, self.floor);
    }
    /// Rails round the openings, but for the side where the treads end.
    fn rails(&self, b: &Batch) {
        let ([from, to], floor) = (self.open, self.floor);
        let from = js::max(from, self.d[0]);
        let rail = |p: [f64; 2], q: [f64; 2]| {
            for h in [0.5, 1.02] {
                b.rod(Mat::STEEL, b.coord(p[0], p[1], floor + h), b.coord(q[0], q[1], floor + h), 0.034, 0xc7c9c5, 0.);
            }
            let n = js::ceil(js::hypot(&[q[0] - p[0], q[1] - p[1]]) / 1.3);
            for i in js::range_to(0., n) {
                let t = i / n;
                b.pole(Mat::STEEL, p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, floor + 0.5, 0.026, 1., 0x818787);
            }
        };
        for [l, r] in self.holes() {
            let (l, r) = (l - 0.05, r + 0.05);
            rail([from, l], [to, l]);
            rail([from, r], [to, r]);
            if from > self.d[0] + 0.3 {
                rail([from - 0.05, l], [from - 0.05, r]);
            }
        }
    }
}
/// A room in a solid block, with doors where stairs climb outside.
pub struct Hollow {
    pub room: Landing,
    /// Shafts and doorways that the block and its trim leave free.
    voids: Vec<Block>,
}
impl Hollow {
    pub fn new(d: [f64; 2], x: [f64; 2], floor: f64) -> Self {
        let sorted = |[p, q]: [f64; 2]| [js::min(p, q), js::max(p, q)];
        let (d, x) = (sorted(d), sorted(x));
        let room = Landing { d, x, under: floor, floor, stairs: vec![], open: [f64::INFINITY; 2] };
        Self { room, voids: vec![[d, x, [floor - 0.05, floor + HEAD + 0.1]]] }
    }
    /// A further room beside the first, on the same floor.
    pub fn beside(&mut self, d: [f64; 2], x: [f64; 2], head: f64) -> Landing {
        let room = Self::new(d, x, self.room.floor).room;
        self.voids.push([room.d, room.x, [room.floor - 0.05, room.floor + head + 0.1]]);
        room
    }
    /// A doorway `w` wide through a wall around `d`.
    pub fn door(mut self, d: f64, x: f64, w: f64) -> Self {
        let y = self.room.floor;
        self.voids.push([[d - 0.8, d + 0.8], [x - w / 2., x + w / 2.], [y - 0.05, y + 2.4]]);
        self
    }
    /// As `Batch::box_`, around the room and its doors.
    #[allow(clippy::too_many_arguments)]
    pub fn box_(&self, b: &Batch, key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, color: u32) {
        let block = [[d - l / 2., d + l / 2.], [x - w / 2., x + w / 2.], [y - h / 2., y + h / 2.]];
        for [[a, z], [p, q], [low, high]] in carve(block, &self.voids) {
            b.box_(key, (a + z) / 2., (p + q) / 2., (low + high) / 2., q - p, high - low, z - a, color);
        }
    }
}
/// Four walls instead of a solid block `w` wide and `l` long. `windows` are the
/// ends across the line and upwards of openings in the walls across the line.
/// `across` is the colour of those walls and `color` that of the others.
#[allow(clippy::too_many_arguments)]
pub fn walls(b: &Batch, key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, [across, color]: [u32; 2], windows: &[[[f64; 2]; 2]]) {
    const THICK: f64 = 0.2;
    let through: Vec<Block> = windows.iter().map(|&[x, y]| [[d - l, d + l], x, y]).collect();
    for s in [-1., 1.] {
        let q = d + s * (l - THICK) / 2.;
        let block = [[q - THICK / 2., q + THICK / 2.], [x - w / 2., x + w / 2.], [y - h / 2., y + h / 2.]];
        for [[a, z], [p, r], [low, high]] in carve(block, &through) {
            b.box_(key, (a + z) / 2., (p + r) / 2., (low + high) / 2., r - p, high - low, z - a, across);
        }
        b.box_(key, d, x + s * (w - THICK) / 2., y, THICK, h, l - 2. * THICK, color);
    }
}
/// The ends of a box along the line, across it and upwards.
pub type Block = [[f64; 2]; 3];
/// What is left of a box around rooms and shafts, as smaller boxes.
pub fn carve(block: Block, voids: &[Block]) -> Vec<Block> {
    let mut parts = vec![block];
    for void in voids {
        parts = parts.into_iter().flat_map(|part| around(part, void)).collect();
    }
    parts
}
fn around(mut part: Block, void: &Block) -> Vec<Block> {
    if part.iter().zip(void).any(|(p, v)| v[1] <= p[0] + 0.001 || v[0] >= p[1] - 0.001) {
        return vec![part];
    }
    let mut out = vec![];
    for (i, &[from, to]) in void.iter().enumerate() {
        let [a, z] = part[i];
        for [u, v] in [[a, from], [to, z]] {
            if v - u > 0.001 {
                let mut piece = part;
                piece[i] = [u, v];
                out.push(piece);
            }
        }
        part[i] = [js::max(a, from), js::min(z, to)];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_eye_in_a_room_is_indoors() {
        let half = std::f64::consts::FRAC_1_SQRT_2;
        let room = Room { middle: Vector3 { x: 10., y: 5., z: -4. }, along: [half, half], half: [6., 2.] };
        let share = |d: f64, x: f64, up: f64| room.share(Vector3 { x: 10. + (d - x) * half, y: 5. + up, z: -4. + (d + x) * half });
        assert_eq!(share(5., 0., 1.6), 1.);
        assert_eq!(share(0., 1., 1.6), 1.);
        assert_eq!(share(0., 2.5, 1.6), 0., "beside it");
        assert_eq!(share(7., 0., 1.6), 0., "beyond its end");
        assert_eq!(share(0., 0., -3.), 0., "on the platform below");
        assert_eq!(share(0., 0., 4.), 0., "on its roof");
    }

    fn volume(b: &Block) -> f64 {
        b.iter().map(|[a, z]| z - a).product()
    }

    #[test]
    fn a_room_and_a_shaft_are_left_out_of_a_box() {
        let block = [[0., 10.], [0., 8.], [0., 4.]];
        let voids = [[[2., 5.], [1., 3.], [-1., 5.]], [[4., 6.], [2., 9.], [1., 2.]], [[20., 30.], [0., 8.], [0., 4.]]];
        let parts = carve(block, &voids);
        // 3 x 2 x 4 for the shaft, 2 x 6 x 1 for the room and 1 x 1 x 1 in both.
        assert!((parts.iter().map(volume).sum::<f64>() - (320. - 24. - 12. + 1.)).abs() < 1e-9);
        for (i, p) in parts.iter().enumerate() {
            let apart = |q: &Block| p.iter().zip(q).any(|(a, b)| a[1] <= b[0] + 1e-9 || b[1] <= a[0] + 1e-9);
            assert!(voids.iter().all(apart));
            assert!(parts[i + 1..].iter().all(apart));
        }
    }
}
