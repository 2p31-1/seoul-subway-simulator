//! What sets the five underground stations of Line 1 from Dongdaemun to
//! Cheongnyangni apart: the displays, doors and pictures of their ticket halls
//! and the machines and flowers on three of the platforms. Colours and kinds of
//! things are read off the photographs named at each piece. Places and sizes
//! are estimates, and the pictures are our own.
use super::hall_fittings::print;
use super::line2_halls::{Bone, Picture, Side, Upper, figure};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, rect, write};
use crate::scene::geometry::*;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && matches!(&*b.course.line.code, "K1" | "K1S" | "K1D")
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    let hall = upper.hall;
    if !ours(b) || hall.doors || hall.windows.is_some() {
        return;
    }
    // Things on the back wall need the five metres of floor behind the stairs.
    let back = (hall.rear.is_none() && hall.right - hall.left > 8.).then(|| Back::new(b, upper));
    match id {
        "124" => {
            if let Some(w) = &back {
                blue_doors(w);
            }
        }
        "125" => {
            if let Some(w) = &back {
                specimens(w);
                jars(w);
                drawers(w);
            }
        }
        "126" => {
            if let Some(w) = &back {
                collage(w);
            }
            light_box(b, upper);
        }
        "127" => {
            if let Some(w) = &back {
                street_window(w);
            }
        }
        "128" => {
            if let Some(w) = &back {
                history(w, upper.posts);
            }
            slats(b, upper);
        }
        _ => {}
    }
}

/// The wall behind the stairs, seen from the gates.
struct Back<'a> {
    b: &'a Batch,
    a: f64,
    y: f64,
    mid: f64,
    /// Half of its width, clear of the corners.
    half: f64,
    /// Height of the ceiling above the floor.
    tall: f64,
}
impl<'a> Back<'a> {
    fn new(b: &'a Batch, upper: &Upper) -> Self {
        let &Hall { a, y, left, right, .. } = upper.hall;
        Back { b, a, y, mid: (left + right) / 2., half: (right - left) / 2. - 0.3, tall: upper.top - y }
    }
    fn fits(&self, u: f64, wide: f64) -> bool {
        js::abs(u) + wide / 2. <= self.half
    }
    /// A box whose back is `out` in front of the wall. `u` runs along the wall
    /// and `size` is width, height and depth.
    fn block(&self, key: Mat, [u, h, out]: [f64; 3], [wide, high, deep]: [f64; 3], color: u32) {
        self.b.box_(key, self.a + out + deep / 2., self.mid + u, self.y + h, wide, high, deep, color);
    }
    fn face(&self, key: Mat, [u, h, out]: [f64; 3], [wide, high]: [f64; 2]) {
        self.b.face(key, self.a + out, self.mid + u, self.y + h, wide, high, PI, WHITE, 0.);
    }
    fn draw(&self, out: f64, paint: impl FnOnce(&Picture)) {
        let at = |u: f64, h: f64| self.b.coord(self.a + out, self.mid + u, self.y + h);
        paint(&Picture { b: self.b, at: &at });
    }
}
/// A round field of `n` upright strips.
fn disc(p: &Picture, [u, h]: [f64; 2], r: f64, n: f64, color: u32) {
    for i in js::range(0., n) {
        let on = |i: f64| [u + r * js::cos(i * PI / n), r * js::sin(i * PI / n)];
        let ([c, k], [d, m]) = (on(i), on(i + 1.));
        p.quad([[c, h - k], [d, h - m], [d, h + m], [c, h + k]], color, 1.);
    }
}

/// Cheongnyangni: bright blue doors in the white panels and a frosted glass
/// one between them (40104, 30498).
fn blue_doors(w: &Back) {
    const BLUE: u32 = 0x1f86cf;
    for (u, wide, glass) in [(-2.7, 1.7, false), (0.2, 1.9, true), (2.9, 0.95, false)] {
        if !w.fits(u, wide + 0.12) {
            continue;
        }
        let leaves = if wide > 1.2 { 2. } else { 1. };
        w.block(Mat::PAINT, [u, 1.1, 0.], [wide + 0.12, 2.2, 0.05], if glass { 0x9fa6a8 } else { 0x1a6fb0 });
        for i in js::range(0., leaves) {
            let one = wide / leaves;
            let at = u + (i + 0.5) * one - wide / 2.;
            let color = if glass { 0x9dbdb6 } else { BLUE };
            w.block(Mat::PAINT, [at, 1.07, 0.05], [one - 0.025, 2.1, 0.015], color);
            // The handles of a pair meet in the middle.
            let grip = at + one * if i == 0. && leaves > 1. { 0.36 } else { -0.36 };
            w.block(Mat::STEEL, [grip, 1.02, 0.065], [0.035, if glass { 0.7 } else { 0.22 }, 0.04], if glass { 0xc9cdce } else { 0x25282b });
        }
        if glass {
            w.block(Mat::PAINT, [u, 2.36, 0.], [wide, 0.24, 0.05], 0x7f9ea6);
        }
    }
}

/// Jegidong: a long glass case in the stone with a warm line of light under
/// each shelf (40136). Its label is left off.
fn specimens(w: &Back) {
    const WIDE: f64 = 3.6;
    if !w.fits(0., WIDE + 0.5) {
        return;
    }
    w.block(Mat::BASE, [0., 0.36, 0.], [WIDE + 0.5, 0.72, 0.52], 0xa8967f);
    w.block(Mat::BASE, [0., 2.38, 0.], [WIDE + 0.5, 0.52, 0.52], 0xb09f89);
    for s in [-1., 1.] {
        w.block(Mat::BASE, [s * (WIDE / 2. + 0.125), 1.42, 0.], [0.25, 1.4, 0.52], 0xb09f89);
    }
    w.block(Mat::BASE, [0., 1.42, 0.], [WIDE, 1.4, 0.03], 0xb9c1c0);
    // Bundles of dried herbs on both shelves.
    let rng = random(125.);
    for h in [0.72, 1.44] {
        w.block(Mat::STEEL, [0., h + 0.012, 0.03], [WIDE, 0.024, 0.45], 0xd3d6d4);
        w.block(Mat::LAMP, [0., h - 0.012, 0.485], [WIDE, 0.03, 0.03], 0xffe2a0);
        for i in js::range(0., 9.) {
            let u = (i - 4.) * 0.39;
            let (tall, turn) = (0.22 + rng.next() * 0.26, (rng.next() * 4.) as usize);
            let color = [0x7b6a3f, 0x8d5f38, 0x66733f, 0xa98a55][turn % 4];
            w.block(Mat::BASE, [u, h + 0.05, 0.16], [0.24, 0.05, 0.18], 0xe7e3d6);
            for k in [-1., 0., 1.] {
                let foot = w.b.coord(w.a + 0.25, w.mid + u, w.y + h + 0.07);
                let tip = w.b.coord(w.a + 0.25 + k * 0.04, w.mid + u + k * 0.09, w.y + h + 0.07 + tall);
                w.b.rod(Mat::BASE, foot, tip, 0.022, color, 0.);
            }
        }
    }
    for i in js::range(0., 4.) {
        w.block(Mat::GLASS, [(i - 1.5) * WIDE / 4., 1.42, 0.49], [WIDE / 4. - 0.015, 1.36, 0.01], 0xc4d2d0);
    }
}
/// Rows of glass jars in a pale timber case over a brown step (40135).
fn jars(w: &Back) {
    const WIDE: f64 = 2.6;
    let u = -3.65;
    if !w.fits(u, WIDE) {
        return;
    }
    const WOOD: u32 = 0xc99a5c;
    w.block(Mat::BASE, [u, 0.09, 0.], [WIDE, 0.18, 0.7], 0x6d4331);
    w.block(Mat::BASE, [u, 1.32, 0.], [WIDE, 2.28, 0.04], 0xb98d5c);
    for s in [-1., 1.] {
        w.block(Mat::BASE, [u + s * (WIDE / 2. - 0.04), 1.32, 0.04], [0.08, 2.28, 0.3], WOOD);
        w.block(Mat::BASE, [u, 1.32 + s * 1.1, 0.04], [WIDE - 0.16, 0.08, 0.3], WOOD);
    }
    let rng = random(40135.);
    for row in js::range(0., 6.) {
        let h = 0.26 + row * 0.35;
        w.block(Mat::GLASS, [u, h, 0.04], [WIDE - 0.16, 0.014, 0.26], 0xa9c0bd);
        for i in js::range(0., 10.) {
            let color = [0xcdb58c, 0x9b6a42, 0x5d4433, 0xd8cfb4, 0x7d7a4c][(rng.next() * 5.) as usize % 5];
            let (d, x) = (w.a + 0.17, w.mid + u + (i - 4.5) * 0.24);
            w.b.pole(Mat::PAINT, d, x, w.y + h + 0.095, 0.062, 0.17, color);
            w.b.pole(Mat::STEEL, d, x, w.y + h + 0.195, 0.056, 0.03, 0xb9bcba);
        }
    }
    w.block(Mat::GLASS, [u, 1.32, 0.33], [WIDE - 0.16, 2.12, 0.01], 0xc4d2d0);
}
/// A chest of small brown drawers as in a herb shop, up to the ceiling
/// (40134). The strokes on them are not writing.
fn drawers(w: &Back) {
    const WIDE: f64 = 2.1;
    let u = 3.45;
    if !w.fits(u, WIDE) {
        return;
    }
    let key = print(w.b, "Jegidong drawers", 480., 480., 0.82, |p| {
        rect(p, "#5f3218", 0., 0., 480., 480.);
        for i in 0..12 {
            for j in 0..12 {
                let (x, y) = (f64::from(i) * 40., f64::from(j) * 40.);
                rect(p, ["#a8622f", "#9d5a2b", "#b06a35"][(i * 5 + j * 3) as usize % 3], x + 2., y + 2., 36., 36.);
                rect(p, "#4a2712", x + 11., y + 11., 4., 12.);
                rect(p, "#4a2712", x + 20., y + 9. + f64::from((i + j) % 3), 9., 3.);
                rect(p, "#4a2712", x + 23., y + 9., 3., 14.);
                rect(p, "#d0a24e", x + 17., y + 29., 6., 4.);
            }
        }
    });
    w.block(Mat::BASE, [u, 1.2, 0.], [WIDE, 2.4, 0.4], 0x7a4522);
    w.face(key, [u, 1.24, 0.404], [WIDE - 0.08, 2.24]);
}

/// Somebody at a run, and somebody who reaches up for a ball.
const SPRINT: [Bone; 9] = [
    ([0.2, 1.6], [0.21, 1.64], 0.12),
    ([0.13, 1.38], [0., 0.94], 0.15),
    ([0.15, 1.38], [0.46, 1.3], 0.055),
    ([0.46, 1.3], [0.7, 1.42], 0.045),
    ([0.08, 1.38], [-0.24, 1.22], 0.055),
    ([-0.24, 1.22], [-0.5, 1.3], 0.045),
    ([0.02, 0.92], [0.3, 0.62], 0.1),
    ([0.3, 0.62], [0.12, 0.3], 0.07),
    ([-0.03, 0.92], [-0.32, 0.08], 0.085),
];
const REACH: [Bone; 7] = [
    ([0., 1.6], [0., 1.64], 0.12),
    ([0., 1.38], [0.02, 0.94], 0.15),
    ([-0.08, 1.4], [-0.16, 1.94], 0.05),
    ([0.08, 1.4], [0.12, 1.94], 0.05),
    ([-0.03, 0.92], [-0.12, 0.08], 0.085),
    ([0.05, 0.92], [0.26, 0.6], 0.09),
    ([0.26, 0.6], [0.12, 0.3], 0.07),
];
/// Sinseol-dong: cut-out figures in grey before a moon, on flat fields of
/// magenta, orange and blue (23555, 21096).
fn collage(w: &Back) {
    let foot = 0.32;
    let top = js::min(2.75, w.tall - 0.12);
    if w.half < 4.6 {
        return;
    }
    w.draw(0.01, |p| disc(p, [-2.6, 1.25], 0.8, 14., 0xa9abab));
    w.draw(0.016, |p| {
        for [u, h, r] in [[-2.92, 1.49, 0.16], [-2.4, 1.61, 0.1], [-2.36, 1.09, 0.19], [-2.76, 0.97, 0.1]] {
            disc(p, [u, h], r, 10., 0x8c8f90);
        }
    });
    w.draw(0.022, |p| {
        p.quad([[-4.3, foot], [-0.6, foot], [-0.6, foot + 0.02], [-4.3, 1.15]], 0xc4176b, 1.);
        // A tent held by its poles.
        p.quad([[0.35, foot + 0.1], [1.75, foot + 0.1], [1.6, 1.85], [0.6, 1.85]], 0x2374d6, 1.);
        for (u, v) in [(0.6, 0.), (1.6, 2.1)] {
            p.limb([u, 1.8], [v, foot + 0.1], 0.03, 0.03, 0x2374d6);
        }
        p.quad([[3., foot], [4.4, foot], [4.4, top], [4.38, top]], 0xee7a1c, 1.);
    });
    w.draw(0.03, |p| {
        figure(p, &SPRINT, [-3.1, foot + 0.1], 1., [0.05, 0.05], 0x55585a);
        figure(p, &SPRINT, [-1.7, foot + 0.22], 1., [0.05, 0.05], 0x6d7072);
        figure(p, &REACH, [3.85, foot + 0.1], 1., [0.05, 0.05], 0x4d5052);
        figure(p, &REACH, [1.0, foot + 0.05], -1., [0.05, 0.05], 0x606365);
        disc(p, [3.83, js::min(top - 0.16, foot + 2.2)], 0.14, 10., 0x808384);
    });
}
/// A large lit picture in a black frame: the edge of the Earth from orbit
/// (23556).
fn light_box(b: &Batch, upper: &Upper) {
    let &Hall { y, gate, z, left, .. } = upper.hall;
    let d = gate + 14.3;
    if d + 1.5 > z - 0.4 || !(upper.bare)(d, 1.45, 0) {
        return;
    }
    let key = print(b, "Sinseol-dong orbit", 640., 384., 1., |p| {
        rect(p, "#04070f", 0., 0., 640., 384.);
        let rng = random(23556.);
        for _ in 0..70 {
            let (x, y) = (rng.next() * 640., rng.next() * 230.);
            rect(p, "#dfe8f4", x, y, 1.6, 1.6);
        }
        // The curve falls away to both sides, under a thin bright rim.
        for i in 0..160 {
            let x = f64::from(i) * 4.;
            let t = (x - 380.) / 640.;
            let h = 150. + 190. * t * t;
            for (from, color) in [(-7., "#2c5f9e"), (-3., "#bfe4f6"), (3., "#3f8fce"), (60., "#2a6fb4")] {
                rect(p, color, x, h + from, 4., 384. - h - from);
            }
        }
        for _ in 0..90 {
            let (x, y) = (rng.next() * 640., 220. + rng.next() * 164.);
            rect(p, "#e9f3f8", x, y, 20. + rng.next() * 60., 3. + rng.next() * 6.);
        }
    });
    b.box_(Mat::PAINT, d, left + 0.04, y + 1.5, 0.08, 1.76, 2.84, 0x17191b);
    b.face(key, d, left + 0.084, y + 1.5, 2.7, 1.62, HALF, WHITE, 0.);
}

/// Dongmyo: black window frames over a low white wall. The ticket hall there
/// stands at the street and looks out on it (32796, 32797). Ours is below
/// ground, so the panes are only pale.
fn street_window(w: &Back) {
    let half = js::min(w.half, 4.2);
    let (low, high) = (0.95, js::min(2.7, w.tall - 0.1));
    let key = print(w.b, "Dongmyo panes", 256., 128., 0.96, |p| {
        for i in 0..32 {
            let t = i * 3;
            rect(p, &format!("#{:02x}{:02x}{:02x}", 176 + t / 2, 200 + t / 3, 216 + t / 4), 0., f64::from(i) * 4., 256., 4.);
        }
    });
    w.face(key, [0., (low + high) / 2., 0.02], [half * 2., high - low]);
    let n = js::round(half * 2. / 1.4);
    for i in js::range_to(0., n) {
        w.block(Mat::PAINT, [-half + i * 2. * half / n, (low + high) / 2., 0.], [0.07, high - low, 0.09], 0x1d1f21);
    }
    for i in js::range_to(0., 4.) {
        w.block(Mat::PAINT, [0., low + i * (high - low) / 4., 0.], [half * 2. + 0.07, 0.055, 0.08], 0x1d1f21);
    }
    w.block(Mat::PAINT, [0., low - 0.05, 0.], [half * 2. + 0.1, 0.06, 0.16], 0xe9e9e5);
}

/// Dongdaemun: the old things of the station behind glass. Two columns in
/// washed grit with their pale heads and feet, plastic seats, a granite marker
/// and the round name board among pebbles and grasses (21083, 21101, 23548).
fn history(w: &Back, posts: &[[f64; 4]]) {
    const DEEP: f64 = 2.;
    // Between the columns of the hall that stand this near to the wall.
    let near = posts.iter().filter(|p| p[0] - p[2] < w.a + DEEP + 0.3);
    let half = near.fold(js::min(w.half, 3.6), |half, p| js::min(half, js::abs(p[1] - w.mid) - p[2] - 0.2));
    if half < 2.6 {
        return;
    }
    let (b, y) = (w.b, w.y);
    let tall = w.tall - 0.06;
    w.block(Mat::CEMENT, [0., 0.03, 0.], [half * 2., 0.06, DEEP], 0xb3a88f);
    for (u, wide) in [(-half + 0.75, 0.62), (half - 0.85, 0.74)] {
        w.block(Mat::BASE, [u, 0.09, 0.75 - wide / 2.], [wide + 0.34, 0.07, wide + 0.34], 0xe9e8e3);
        w.block(Mat::PAINT, [u, 0.35, 0.79 - wide / 2.], [wide - 0.08, 0.5, wide - 0.08], 0xe6e6e2);
        w.block(Mat::BASE, [u, 1.38, 0.75 - wide / 2.], [wide, 1.56, wide], 0x927355);
        w.block(Mat::BASE, [u, (2.16 + tall) / 2., 0.8 - wide / 2.], [wide - 0.1, tall - 2.16, wide - 0.1], 0xdcc09a);
    }
    // The board hangs on the broader column.
    let u = half - 0.85;
    w.draw(1.15, |p| disc(p, [u, 1.62], 0.4, 16., 0x1c2550));
    w.draw(1.158, |p| disc(p, [u, 1.62], 0.31, 16., 0xf3f4f3));
    let name = print(b, "Dongdaemun old board", 256., 192., 0.95, |p| {
        rect(p, "#f3f4f3", 0., 0., 256., 192.);
        write(p, "동대문", 128., 78., 74., 240., "#16181c", 700);
        write(p, "Dongdaemun", 128., 144., 34., 220., "#16181c", 500);
    });
    w.face(name, [u, 1.62, 1.166], [0.46, 0.345]);
    // Two pairs of seats, back to back on a grey plinth.
    w.block(Mat::BASE, [-0.2, 0.2, 0.6], [1.05, 0.28, 0.9], 0x8d9092);
    for (u, out, s, color) in [(-0.45, 1.08, 1., 0xe2b21f), (0.05, 1.08, 1., 0xb3202b), (-0.45, 0.6, -1., 0x3f86c6), (0.05, 0.6, -1., 0x1f8a4c)] {
        w.block(Mat::PAINT, [u, 0.46, out], [0.42, 0.05, 0.4], color);
        // The backs stand towards the middle of the plinth.
        w.block(Mat::PAINT, [u, 0.68, out + if s > 0. { 0. } else { 0.35 }], [0.42, 0.42, 0.05], color);
    }
    // The marker of an old exit.
    w.block(Mat::BASE, [half - 1.95, 0.62, 0.7], [0.4, 1.12, 0.32], 0xaaa294);
    // Grasses along the glass, white pebbles between them.
    let rng = random(128.);
    for i in js::range(0., 12.) {
        let t = -half + 0.3 + (i + 0.5) * (half * 2. - 0.6) / 12.;
        let (d, x) = (w.a + 1.62 + rng.next() * 0.14, w.mid + t);
        for k in js::range(0., 3.) {
            b.box_(Mat::BASE, d - 0.1 + k * 0.1, x + 0.12 * (rng.next() - 0.5), y + 0.085, 0.14, 0.05, 0.08, 0xefeee9);
        }
        if i % 3. == 1. {
            continue;
        }
        let long = 0.24 + rng.next() * 0.26;
        for k in js::range(0., 5.) {
            let lean = (k - 2.) * 0.07;
            let foot = b.coord(d, x, y + 0.08);
            let tip = b.coord(d + 0.05 * (rng.next() - 0.5), x + lean, y + 0.08 + long * (1. - js::abs(lean)));
            b.rod(Mat::PAINT, foot, tip, 0.008, [0x4f7a35, 0x6c8f45][k as usize % 2], 0.);
        }
    }
    // Glass on three sides under a line of light.
    let n = js::round(half * 2. / 1.1);
    for i in js::range(0., n) {
        let one = half * 2. / n;
        w.block(Mat::GLASS, [-half + (i + 0.5) * one, tall / 2., DEEP], [one - 0.012, tall, 0.014], 0xc9d8d6);
    }
    for s in [-1., 1.] {
        w.block(Mat::GLASS, [s * half, tall / 2., 0.], [0.014, tall, DEEP], 0xc9d8d6);
    }
    w.block(Mat::STEEL, [0., 0.05, DEEP - 0.01], [half * 2. + 0.02, 0.1, 0.05], 0x9da1a2);
    w.block(Mat::LAMP, [0., w.tall - 0.03, DEEP - 0.02], [half * 2., 0.05, 0.08], 0xf3f4f0);
}
/// Dark uprights before pale timber, with a dark counter between them (21106,
/// 21087, 23549).
fn slats(b: &Batch, upper: &Upper) {
    let &Hall { y, gate, z, left, .. } = upper.hall;
    let (from, to) = (gate + 12.5, js::min(z - 1.2, gate + 16.3));
    let (d, l) = ((from + to) / 2., to - from);
    if l < 2. || !(upper.bare)(d, l / 2., 0) || upper.posts.iter().any(|p| p[1] - p[2] < left + 0.8 && js::abs(p[0] - d) < l / 2. + p[2]) {
        return;
    }
    let top = upper.top - 0.02;
    let mid = (y + top) / 2.;
    b.box_(Mat::BASE, d, left + 0.02, mid, 0.04, top - y, l, 0xc7a67c);
    b.box_(Mat::PAINT, d, left + 0.3, top - 0.12, 0.52, 0.24, l, 0x2c3034);
    b.box_(Mat::PAINT, d, left + 0.28, y + 1.02, 0.44, 0.07, l - 0.1, 0x33373b);
    let n = js::round(l / 0.34);
    for i in js::range_to(0., n) {
        let at = from + 0.05 + i * (l - 0.1) / n;
        b.box_(Mat::PAINT, at, left + 0.49, (y + top - 0.24) / 2., 0.1, top - 0.24 - y, 0.08, 0x2c3034);
        b.box_(Mat::BASE, at, left + 0.41, (y + top - 0.24) / 2., 0.06, top - 0.24 - y, 0.07, 0xc7a67c);
    }
}

/// Joint between two bays of posters next to `near` from the stopping place, as
/// `locker_bay` in station.rs finds it.
fn joint(half: f64, near: f64) -> Option<f64> {
    let end = js::floor((half - 3.) / 4.7) as i32;
    let poster = |n: i32| n != 0 && (n + end) % 3 != 1 && (n + end) % 5 != 2;
    let all = (-end..end).filter(|&n| poster(n) && poster(n + 1)).map(|n| (f64::from(n) + 0.5) * 4.7);
    all.min_by(|p, q| js::abs(p - near).total_cmp(&js::abs(q - near)))
}
/// Machines along the walls of two platforms, past the benches.
pub fn platform(b: &Batch, id: &str, side: &Side) {
    if !ours(b) || !matches!(id, "126" | "128") {
        return;
    }
    let mut taken = Vec::<f64>::new();
    // Drinks (40147, 40168), coffee (40147) and the cleaners of the air (23552).
    let things: &[(f64, fn(&Batch, f64, &Side))] = if id == "126" { &[(47., drinks), (60., coffee)] } else { &[(47., drinks), (-47., cleaner), (-60., monitor)] };
    for &(near, thing) in things {
        let Some(o) = joint(side.half, near) else { continue };
        let d = side.centre + o;
        // Clear of the benches at 37.6 m and the lockers nearer the middle.
        let free = js::abs(o) > 40.5 && js::abs(o) + 2. < side.half && d > side.a + 1. && d < side.z - 1.;
        if free && taken.iter().all(|p| js::abs(p - o) > 2.) {
            thing(b, d, side);
            taken.push(o);
        }
    }
}
/// `[out, h]` from the wall and the floor, `[deep, high, long]`.
fn part(b: &Batch, key: Mat, side: &Side, d: f64, [out, h]: [f64; 2], [deep, high, long]: [f64; 3], color: u32) {
    b.box_(key, d, side.x + side.sign * out, side.floor + h, deep, high, long, color);
}
fn drinks(b: &Batch, d: f64, side: &Side) {
    part(b, Mat::PAINT, side, d, [0.42, 0.95], [0.7, 1.82, 1.1], 0xe9ebec);
    part(b, Mat::RUBBER, side, d, [0.42, 0.03], [0.66, 0.06, 1.04], 0x24272a);
    part(b, Mat::LIGHT, side, d, [0.775, 1.38], [0.012, 0.86, 0.98], 0xcfdbe6);
    for j in 0..3 {
        let h = 1. + f64::from(j) * 0.28;
        part(b, Mat::PAINT, side, d, [0.79, h], [0.02, 0.05, 0.98], 0x3f86b4);
        for i in 0..8 {
            let color = [0x3f8f4a, 0xb23a2a, 0x3a5f96, 0xe0b250, 0x7d5136, 0xc6d2e2][(i * 2 + j) as usize % 6];
            part(b, Mat::LIGHT, side, d + (f64::from(i) - 3.5) * 0.115, [0.79, h + 0.1], [0.02, 0.14, 0.06], color);
        }
    }
    part(b, Mat::RUBBER, side, d, [0.775, 0.32], [0.012, 0.2, 0.7], 0x202326);
    part(b, Mat::BASE, side, d + 0.36, [0.78, 0.76], [0.02, 0.2, 0.16], 0x33373b);
}
fn coffee(b: &Batch, d: f64, side: &Side) {
    part(b, Mat::PAINT, side, d, [0.4, 0.95], [0.66, 1.82, 0.92], 0xc02a1c);
    part(b, Mat::RUBBER, side, d, [0.4, 0.03], [0.62, 0.06, 0.86], 0x24272a);
    part(b, Mat::RUBBER, side, d, [0.735, 1.42], [0.012, 0.62, 0.7], 0x3a1a16);
    for j in 0..3 {
        for i in 0..4 {
            part(b, Mat::LIGHT, side, d + (f64::from(i) - 1.5) * 0.16, [0.745, 1.24 + f64::from(j) * 0.19], [0.012, 0.1, 0.08], 0xe6d3b8);
        }
    }
    part(b, Mat::RUBBER, side, d - 0.1, [0.735, 0.82], [0.012, 0.26, 0.22], 0x1d1c1c);
}
/// A white cabinet with a grille.
fn cleaner(b: &Batch, d: f64, side: &Side) {
    part(b, Mat::PAINT, side, d, [0.31, 0.93], [0.5, 1.8, 0.76], 0xe3e5e6);
    part(b, Mat::BASE, side, d, [0.565, 1.52], [0.01, 0.012, 0.74], 0x4b4f52);
    part(b, Mat::BASE, side, d, [0.565, 1.02], [0.01, 0.012, 0.74], 0x4b4f52);
    for i in js::range(0., 12.) {
        part(b, Mat::BASE, side, d, [0.565, 0.14 + i * 0.07], [0.01, 0.03, 0.62], 0x5b5f62);
    }
    part(b, Mat::BASE, side, d + 0.28, [0.565, 1.27], [0.01, 0.26, 0.05], 0x3c4043);
}
/// A dark cabinet with a screen and a round inlet on its head. The bars on the
/// screen are our own.
fn monitor(b: &Batch, d: f64, side: &Side) {
    part(b, Mat::PAINT, side, d, [0.33, 0.83], [0.54, 1.6, 0.86], 0x4a4d51);
    part(b, Mat::RUBBER, side, d, [0.605, 1.28], [0.012, 0.36, 0.56], 0x15171a);
    part(b, Mat::LIGHT, side, d, [0.614, 1.28], [0.008, 0.28, 0.48], 0xe4ecf4);
    for (i, h) in [0.1, 0.17, 0.08, 0.13, 0.2, 0.09].into_iter().enumerate() {
        part(b, Mat::LIGHT, side, d + (i as f64 - 2.5) * 0.07, [0.621, 1.15 + h / 2.], [0.008, h, 0.03], 0x3f9fc4);
    }
    part(b, Mat::BASE, side, d, [0.603, 0.7], [0.008, 0.012, 0.84], 0x25282a);
    let x = side.x + side.sign * 0.33;
    b.pole(Mat::STEEL, d + 0.12, x, side.floor + 1.7, 0.05, 0.14, 0xb4b8ba);
    b.pole(Mat::STEEL, d + 0.12, x, side.floor + 1.79, 0.13, 0.07, 0xc6cacc);
}

/// Red roses at the foot of the round white columns of Dongmyo (26574). `to` is
/// the side of the track.
pub fn roses(b: &Batch, id: &str, [d, x, f]: [f64; 3], radius: f64, to: f64) {
    if !ours(b) || id != "127" {
        return;
    }
    const RED: u32 = 0xb3172a;
    const LEAF: u32 = 0x23302a;
    // The drawing bends round the shaft. Two sides carry one.
    for turn in [to * HALF, -to * HALF] {
        let at = |u: f64, h: f64| {
            let t = turn + 0.5 + u / radius;
            let r = radius + 0.012;
            b.coord(d + r * js::cos(t), x + r * js::sin(t), f + 0.2 + h)
        };
        let p = Picture { b, at: &at };
        for (u, h, size) in [(0., 0.42, 0.075), (0.24, 0.32, 0.05)] {
            p.limb([u, h - size * 0.6], [u + 0.03, h - 0.3], 0.012, 0.01, LEAF);
            p.quad([[u + 0.02, h - 0.2], [u + 0.07, h - 0.19], [u + 0.1, h - 0.13], [u + 0.05, h - 0.14]], LEAF, 1.);
            for (o, q) in [(-0.42, 0.25), (0.42, 0.25), (0., -0.35)] {
                disc(&p, [u + o * size, h + q * size], 0.62 * size, 5., RED);
            }
        }
    }
}
