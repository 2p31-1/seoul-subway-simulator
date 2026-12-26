//! Parts every escalator is put together from. Steel sides with a flat cap under
//! a black handrail that bends level at the foot and turns back round a newel:
//! 25268, 24059, 28783, 2197, 7795 and 23961. Clear or green panes between slim
//! trims: 25822, 26202 and 19295. Grooved steps have yellow edges, and the plate
//! at the foot ends in a yellow comb. Sizes are read off the photographs against
//! steps 0.4 m deep and a handrail about 0.95 m above them.
use crate::canvas::{Pen, canvas_map, css};
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Steel(u32),
    Glass(u32),
    /// Deep green panes that hide most of what lies behind (19295).
    Tint(u32),
}
pub const BRUSHED: Side = Side::Steel(0x9a9ea0);

/// Middle of the handrail above the line through the steps.
const RAIL: f64 = 0.95;
/// Foot of the sides above the same line.
const SILL: f64 = 0.17;
const NEWEL: f64 = (RAIL - SILL) / 2.;
/// Middle of the newel, before the first riser.
const REACH: f64 = -0.56;
/// Half the thickness of steel sides.
const HALF_SIDE: f64 = 0.07;
/// Where the handrail passes from level to sloping, to both sides of the foot.
const BEND: f64 = 0.5;

/// Steps from the first riser at `d`, climbing along `way`. The lane drifts
/// `drift` metres sideways for every metre along it.
#[derive(Clone, Copy)]
pub struct Climb<'a> {
    pub b: &'a Batch,
    pub d: f64,
    pub way: f64,
    pub f: f64,
    pub steps: f64,
    pub run: f64,
    pub rise: f64,
    pub drift: f64,
    /// The upper end is in sight, so the handrails turn back there as well.
    pub crest: bool,
}

/// Height over the floor of a line that bends from level into `slope`.
fn bent(t: f64, slope: f64) -> f64 {
    slope
        * if t < -BEND {
            0.
        } else if t < BEND {
            (t + BEND) * (t + BEND) / (4. * BEND)
        } else {
            t
        }
}
/// Height of the line through the steps `t` metres along a flight of `end`.
fn line(t: f64, slope: f64, end: f64, crest: bool) -> f64 {
    bent(t, slope) - if crest { bent(t - end, slope) } else { 0. }
}
/// Outline of a side from the foot of the newel round to the head, `inset` from
/// the handrail, as distances along the steps and heights over the floor.
fn outline(slope: f64, end: f64, crest: bool, inset: f64) -> Vec<[f64; 2]> {
    let r = NEWEL - inset;
    let middle = SILL + NEWEL;
    let round: Vec<[f64; 2]> = (0..=8)
        .map(|i| js::PI * (i as f64 / 8. - 0.5))
        .map(|a| [REACH - r * js::cos(a), middle + r * js::sin(a)])
        .collect();
    let mut path = vec![[REACH + 0.16, middle - r]];
    path.extend(&round);
    path.extend(bends(end, crest).into_iter().filter(|t| *t > REACH && *t < end - REACH).map(|t| [t, RAIL - inset + line(t, slope, end, crest)]));
    if crest {
        let top = line(end - REACH, slope, end, true);
        path.extend(round.iter().rev().map(|[t, h]| [end - t, h + top]));
        path.push([end - REACH - 0.16, middle - r + top]);
    }
    path
}
/// Places along the steps between which the sides are straight.
fn bends(end: f64, crest: bool) -> Vec<f64> {
    let bow = |at: f64| (0..=5).map(move |i| at + BEND * (i as f64 / 2.5 - 1.));
    let mut list = vec![REACH];
    list.extend(bow(0.));
    if crest {
        list.extend(bow(end));
        list.push(end - REACH);
    } else {
        list.push(end);
    }
    list
}

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn sheet(b: &Batch, name: &str, size: [f64; 2], lit: bool, draw: impl FnOnce(&Pen, f64, f64)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        let map = Arc::new(canvas_map(size[0], size[1], draw));
        let base = if lit { Material::basic() } else { Material { roughness: 0.46, metalness: 0.3, ..Material::standard() } };
        b.kit.set(name, Material { map: Some(map), ..base });
    }
    b.own_sign(key);
    key
}
fn tinted(b: &Batch) -> Mat {
    let name = "escalator-tint";
    if !b.kit.has(mat(name)) {
        b.kit.set(name, Material { transparent: true, opacity: 0.78, roughness: 0.12, metalness: 0.1, ..Material::standard() });
    }
    mat(name)
}
/// Share of the picture of a step that shows the riser, at its top.
const RISER: f64 = 0.375;
/// One step a metre wide: cleats run along the tread and down the riser.
fn step_print(b: &Batch) -> Mat {
    sheet(b, "Escalator step", [512., 256.], false, |p, w, h| {
        let riser = h * RISER;
        rect(p, "#55595b", 0., 0., w, riser);
        rect(p, "#83888a", 0., riser, w, h - riser);
        for i in 0..64 {
            let x = i as f64 * 8.;
            rect(p, "#2c2f31", x, 0., 4., riser);
            rect(p, "#4a4e50", x, riser, 3., h - riser);
            rect(p, "#a3a8a9", x + 5., riser, 1., h - riser);
        }
        // The nose is rubbed bright, the edges are painted.
        rect(p, "#a9adad", 0., h - 5., w, 5.);
        rect(p, "#17191a", 0., 0., w, 7.);
        for x in [0., w - 13.] {
            rect(p, "#d9b22c", x, riser, 13., h - riser);
        }
        rect(p, "#d9b22c", 0., riser, w, 8.);
    })
}
/// A square metre of the plate, with rows of short raised bars.
fn plate_print(b: &Batch) -> Mat {
    sheet(b, "Escalator plate", [512., 512.], false, |p, w, h| {
        rect(p, "#8e9393", 0., 0., w, h);
        for i in 0..32 {
            for j in 0..16 {
                let x = i as f64 * 16. + 4.;
                let y = j as f64 * 32. + if i % 2 == 0 { 3. } else { 19. };
                rect(p, "#5f6465", x + 1., y + 1., 7., 20.);
                rect(p, "#b4b8b8", x, y, 6., 19.);
            }
        }
    })
}
/// Green arrow of a lane one may enter, or the red cross of one that comes
/// towards the viewer (24059, 28783).
fn signal_print(b: &Batch, enter: bool) -> Mat {
    sheet(b, if enter { "Escalator enter" } else { "Escalator closed" }, [64., 64.], true, |p, w, h| {
        rect(p, "#0b0d0e", 0., 0., w, h);
        p.set_stroke_style(css(if enter { "#35f58c" } else { "#ff4432" }));
        p.set_line_width(9.);
        let lines: &[[f64; 4]] = if enter {
            &[[32., 54., 32., 12.], [32., 12., 14., 32.], [32., 12., 50., 32.]]
        } else {
            &[[14., 14., 50., 50.], [50., 14., 14., 50.]]
        };
        for l in lines {
            p.begin_path();
            p.move_to(l[0], l[1]);
            p.line_to(l[2], l[3]);
            p.stroke();
        }
    })
}

impl Climb<'_> {
    fn slope(&self) -> f64 {
        self.rise / self.run
    }
    fn end(&self) -> f64 {
        self.steps * self.run
    }
    /// `t` along the steps, `q` across, `h` over the floor at the foot.
    fn at(&self, t: f64, q: f64, h: f64) -> Vector3 {
        self.b.coord(self.d + self.way * t, q + self.drift * t, self.f + h)
    }
    /// A quad that is seen from the side of `eye`.
    fn quad_to(&self, key: Mat, corners: [Vector3; 4], eye: Vector3, color: u32) {
        let [p, q, r, s] = self.facing(corners.map(|c| (c, [0.; 2])), eye).map(|c| c.0);
        self.b.quad(key, p, q, r, s, color, 1.);
    }
    fn facing(&self, c: [(Vector3, [f64; 2]); 4], eye: Vector3) -> [(Vector3, [f64; 2]); 4] {
        let from = |a: Vector3, p: Vector3| [p.x - a.x, p.y - a.y, p.z - a.z];
        // Across the corners, so that a quad may end in a point.
        let ([ax, ay, az], [bx, by, bz], [ex, ey, ez]) = (from(c[0].0, c[2].0), from(c[1].0, c[3].0), from(c[0].0, eye));
        let to = (ay * bz - az * by) * ex + (az * bx - ax * bz) * ey + (ax * by - ay * bx) * ez;
        if to < 0. { [c[0], c[3], c[2], c[1]] } else { c }
    }
    /// A flat bar along `path`, `wide` and `thick` metres, mitred at the bends.
    fn bar(&self, key: Mat, path: &[[f64; 2]], q: f64, wide: f64, thick: f64, color: u32) {
        let n = path.len();
        let normal = |i: usize| {
            let (a, z) = (path[i.saturating_sub(1)], path[(i + 1).min(n - 1)]);
            let (x, y) = (z[0] - a[0], z[1] - a[1]);
            let l = js::hypot(&[x, y]);
            [-y / l, x / l]
        };
        let edge = |i: usize, side: f64, up: f64| {
            let ([t, h], [x, y]) = (path[i], normal(i));
            self.at(t + x * up * thick / 2., q + side * wide / 2., h + y * up * thick / 2.)
        };
        for i in 1..n {
            let ([t, h], [x, y]) = ([(path[i - 1][0] + path[i][0]) / 2., (path[i - 1][1] + path[i][1]) / 2.], normal(i));
            for k in [-1., 1.] {
                let flat = [edge(i - 1, -1., k), edge(i, -1., k), edge(i, 1., k), edge(i - 1, 1., k)];
                self.quad_to(key, flat, self.at(t + x * k, q, h + y * k), color);
                let flank = [edge(i - 1, k, -1.), edge(i, k, -1.), edge(i, k, 1.), edge(i - 1, k, 1.)];
                self.quad_to(key, flank, self.at(t, q + k, h), color);
            }
        }
    }
    /// Upright faces to both sides of `q`, between a lower and an upper line.
    fn faces(&self, key: Mat, line: &[[f64; 3]], q: f64, half: f64, color: u32) {
        for pair in line.windows(2) {
            let [[a, al, ah], [z, zl, zh]] = [pair[0], pair[1]];
            let sides: &[f64] = if half > 0. { &[-1., 1.] } else { &[1.] };
            for k in sides {
                let u = q + k * half;
                let corners = [self.at(a, u, al), self.at(z, u, zl), self.at(z, u, zh), self.at(a, u, ah)];
                self.quad_to(key, corners, self.at(a, u + k, al), color);
            }
        }
    }
    /// A whole lane without its sides: the dark body, the steps and the plates.
    /// `wide` is the room between the skirts.
    pub fn lane(&self, q: f64, wide: f64) {
        for j in js::range(0., self.steps) {
            let t = (j + 0.5) * self.run;
            let top = self.f + (j + 1.) * self.rise;
            self.b.box_(Mat::RUBBER, self.d + self.way * t, q + self.drift * t, top - 0.13, wide, 0.24, self.run + 0.006, 0x1b1c1e);
        }
        self.treads(q, wide);
        self.plate(q, wide);
    }
    /// Grooved steps `wide` metres across on the body that the caller builds.
    pub fn treads(&self, q: f64, wide: f64) {
        let key = step_print(self.b);
        let up = self.at(0., q, 1000.);
        for j in js::range(0., self.steps) {
            let (a, z) = (j * self.run, (j + 1.) * self.run);
            let (low, top) = (j * self.rise, (j + 1.) * self.rise + 0.004);
            let quad = |c: [[f64; 4]; 4]| c.map(|[t, k, h, v]| (self.at(t, q + k * wide / 2., h), [(k + 1.) / 2., v]));
            let tread = quad([[a, -1., top, 0.], [a, 1., top, 0.], [z, 1., top, 1. - RISER], [z, -1., top, 1. - RISER]]);
            self.b.quad_uv(key, self.facing(tread, up), WHITE);
            let a = a - 0.004;
            let riser = quad([[a, -1., low, 1. - RISER], [a, 1., low, 1. - RISER], [a, 1., top, 1.], [a, -1., top, 1.]]);
            self.b.quad_uv(key, self.facing(riser, self.at(a - 1000., q, low)), WHITE);
        }
    }
    /// Plate in the floor with the comb at its end.
    pub fn plate(&self, q: f64, wide: f64) {
        self.comb(q, wide);
        if self.crest {
            let head = Climb { d: self.d + self.way * self.end(), way: -self.way, f: self.f + self.steps * self.rise, ..*self };
            head.comb(q + self.drift * self.end(), wide);
        }
    }
    fn comb(&self, q: f64, wide: f64) {
        let b = self.b;
        let (a, z) = (REACH - NEWEL - 0.12, -0.01);
        let key = plate_print(b);
        let (l, r) = (q - wide / 2., q + wide / 2.);
        let corners = [(a, l), (a, r), (z, r), (z, l)].map(|(t, u)| (self.at(t, u, 0.022), [u - l, t - a]));
        b.quad_uv(key, self.facing(corners, self.at(0., q, 1000.)), WHITE);
        let along = |t: f64| self.d + self.way * t;
        b.box_(Mat::STEEL, along((a + z) / 2.), q, self.f + 0.01, wide + 0.03, 0.02, z - a + 0.03, 0x85898a);
        b.box_(Mat::STEEL, along(-0.1), q, self.f + 0.02, wide, 0.012, 0.16, 0x3f4345);
        b.box_(Mat::PAINT, along(-0.03), q, self.f + 0.024, wide, 0.014, 0.045, 0xe0b62e);
    }
    /// One side with its handrail over the line `q`.
    pub fn side(&self, q: f64, side: Side) {
        let (end, crest) = (self.end(), self.crest);
        let level = |t: f64| line(t, self.slope(), end, crest);
        let steel = matches!(side, Side::Steel(_));
        let half = if steel { HALF_SIDE } else { 0. };
        // The round end and the long face behind it.
        let mut face: Vec<[f64; 3]> = (0..=6)
            .map(|i| {
                let a = js::PI / 2. * i as f64 / 6.;
                let (x, y) = (NEWEL * js::cos(a), NEWEL * js::sin(a));
                [REACH - x, SILL + NEWEL - y, SILL + NEWEL + y]
            })
            .collect();
        let head: Vec<[f64; 3]> = face.iter().rev().map(|[t, low, high]| [end - t, low + level(end - REACH), high + level(end - REACH)]).collect();
        let bends = bends(end, crest);
        face.extend(bends[1..].iter().filter(|t| **t < end - REACH).map(|&t| [t, SILL + level(t), RAIL + level(t)]));
        if crest {
            face.extend(head);
        }
        for p in face.iter_mut() {
            // Under the handrail, whose lower face is hollow.
            p[2] -= 0.02;
            p[2] = js::max(p[1], p[2]);
        }
        let last = if crest { end - REACH - 0.14 } else { end };
        let skirt: Vec<[f64; 3]> = [REACH + 0.14]
            .into_iter()
            .chain(bends[1..].iter().copied().filter(|t| *t < last))
            .chain([last])
            .map(|t| [t, js::max(0., level(t) - 0.24), SILL + level(t) + 0.01])
            .collect();
        let sill: Vec<[f64; 2]> = skirt.iter().map(|p| [p[0], p[2]]).collect();
        let trim = outline(self.slope(), end, crest, 0.036);
        match side {
            Side::Steel(color) => {
                self.faces(Mat::STEEL, &face, q, half, color);
                self.bar(Mat::STEEL, &trim, q, 0.18, 0.022, 0xc3c7c8);
                self.bar(Mat::STEEL, &sill, q, 0.155, 0.02, 0xb4b8b9);
                // Joints of the sheets.
                for t in js::upto(0.75, end - 0.1, 1.5) {
                    let h = level(t);
                    let seam = [[t - 0.004, SILL + h, RAIL + h - 0.05], [t + 0.004, SILL + h, RAIL + h - 0.05]];
                    self.faces(Mat::RUBBER, &seam, q, half + 0.003, 0x34383a);
                }
            }
            Side::Glass(color) | Side::Tint(color) => {
                let key = if matches!(side, Side::Tint(_)) { tinted(self.b) } else { Mat::GLASS };
                self.faces(key, &face, q, 0., color);
                self.bar(Mat::STEEL, &trim, q, 0.05, 0.026, 0xbfc3c4);
                self.bar(Mat::STEEL, &sill, q, 0.17, 0.024, 0xaaaeaf);
            }
        }
        self.faces(Mat::STEEL, &skirt, q, HALF_SIDE, 0x8a8e90);
        // The ends of the skirt under the newels.
        for (t, out) in [(REACH + 0.14, -1.), (last, 1.)].into_iter().take(if crest { 2 } else { 1 }) {
            let h = level(t);
            let corners = [(-1., 0.), (1., 0.), (1., SILL), (-1., SILL)].map(|(k, up)| self.at(t, q + k * HALF_SIDE, h + up));
            self.quad_to(Mat::STEEL, corners, self.at(t + out, q, h), 0x7d8183);
        }
        self.bar(Mat::RUBBER, &outline(self.slope(), end, crest, 0.), q, 0.082, 0.05, 0x17181a);
    }
    /// Yellow notices on the steel cap between two lanes (25268, 23961).
    pub fn notice(&self, q: f64) {
        let slope = self.slope();
        let t = 1.3;
        let corners = [(t, -1.), (t, 1.), (t + 0.24, 1.), (t + 0.24, -1.)].map(|(t, k)| self.at(t, q + k * 0.05, RAIL - 0.018 + bent(t, slope)));
        self.quad_to(Mat::PAINT, corners, self.at(t, q, 1000.), 0xe5bf2c);
    }
    /// A slim post before the lane with the lit sign for those at the foot.
    pub fn post(&self, q: f64, enter: bool) {
        let b = self.b;
        let t = REACH - NEWEL - 0.42;
        let along = |t: f64| self.d + self.way * t;
        b.box_(Mat::STEEL, along(t), q + self.drift * t, self.f + 0.5, 0.12, 1., 0.1, 0xbfc3c3);
        b.box_(Mat::RUBBER, along(t - 0.052), q + self.drift * t, self.f + 0.76, 0.1, 0.42, 0.006, 0x0e1011);
        let yaw = if self.way > 0. { 0. } else { PI };
        b.face(signal_print(b, enter), along(t - 0.057), q + self.drift * t, self.f + 0.88, 0.085, 0.085, yaw, WHITE, 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_handrail_runs_on_without_a_jump() {
        for crest in [false, true] {
            let path = outline(0.54, 9., crest, 0.);
            for p in path.windows(3) {
                let turn = |a: [f64; 2], z: [f64; 2]| (z[1] - a[1]).atan2(z[0] - a[0]);
                let mut by = (turn(p[1], p[2]) - turn(p[0], p[1])).abs();
                if by > js::PI {
                    by = 2. * js::PI - by;
                }
                assert!(by < 0.45, "{p:?}: {by}");
            }
            let end = path.last().unwrap()[1];
            let whole = if crest { SILL } else { RAIL } + 9. * 0.54;
            assert!((end - whole).abs() < 1e-9, "{end} {whole}");
            assert!(path.iter().all(|p| p[1] >= SILL - 1e-9));
        }
    }
}
