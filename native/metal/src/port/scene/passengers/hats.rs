//! Hats. Each is cut for one head of `faces`, over its own skull, and that
//! head is there a second time with its hair pressed down under it, so that
//! no hair comes through the cloth.
//!
//! The shapes are ordinary ones without any mark on them. Sizes are estimates.
use super::figure::{Figure, Grip, Point};
use super::portrait::{Head, Layer, meet};
use super::rig::{self, V3, Zone, ease};
use super::faces;
use crate::geom::{Geometry, lerp as mix};
use seoul_math::{atan2, cos, pow, sin};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// With a stiff front and a curved peak.
    Cap,
    /// Knitted, with the edge turned up.
    Beanie,
    /// A soft crown and a brim all around.
    Bucket,
    /// A band with a wide peak, open above.
    Visor,
}
/// Whose head each is cut for. Tails do not go under any of them.
pub const HATS: [(usize, Kind); 16] = [
    (1, Kind::Cap),
    (3, Kind::Cap),
    (9, Kind::Cap),
    (13, Kind::Beanie),
    (17, Kind::Cap),
    (25, Kind::Beanie),
    (29, Kind::Cap),
    (12, Kind::Cap),
    (16, Kind::Beanie),
    (20, Kind::Bucket),
    (4, Kind::Visor),
    (7, Kind::Cap),
    (15, Kind::Cap),
    (23, Kind::Bucket),
    (6, Kind::Visor),
    (34, Kind::Bucket),
];
/// The head without the hat on it.
pub fn bare(head: usize) -> usize {
    head.checked_sub(faces::BARE).map_or(head, |i| HATS[i].0)
}
/// The hat somebody with this head could wear.
pub fn of(head: usize) -> Option<usize> {
    HATS.iter().position(|h| h.0 == head)
}

const COLS: usize = 48;
const ROWS: usize = 15;
/// How far the inside of the cloth is from its outside.
const THICK: f64 = 0.003;

/// The outside of the crown, by the way one looks from the middle of the head:
/// around it from the front, and up from the band to the top.
struct Shell {
    middle: V3,
    kind: Kind,
    eye: f64,
    /// How far up the band is seen from the middle.
    low: [f64; COLS],
    far: [[f64; COLS]; ROWS],
}
impl Shell {
    /// Height of the lower edge, over the forehead, the ears and the nape.
    fn band(kind: Kind, eye: f64, a: f64) -> f64 {
        let [front, side, back] = match kind {
            Kind::Cap => [0.046, 0.024, 0.000],
            Kind::Beanie => [0.050, 0.016, -0.010],
            Kind::Bucket => [0.044, 0.022, 0.002],
            Kind::Visor => [0.046, 0.026, 0.012],
        };
        let c = cos(a);
        eye + mix(side, if c > 0. { front } else { back }, c * c)
    }
    fn new(head: &Head, kind: Kind) -> Self {
        let get = |layer: Layer| head.sheets.iter().find(|s| s.layer == layer).map(|s| &s.mesh).expect("every head has skin and eyes");
        let point = |v: &crate::geom::Vertex| v.position.map(f64::from);
        let eyes = &get(Layer::Eyes).vertices;
        let eye = eyes.iter().map(|v| point(v)[1]).sum::<f64>() / eyes.len() as f64;
        let skin = get(Layer::Skin);
        let skull: Vec<[V3; 3]> = skin.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| point(&skin.vertices[i as usize]))).filter(|t| t.iter().any(|p| p[1] > eye - 0.04)).collect();
        let middle = [0., eye + 0.036, -0.010];
        let turn = |c: usize| c as f64 / COLS as f64 * 2. * PI;
        // Every ray of a column lies in the upright plane through the middle that faces its way, and
        // most of the skull is to one side of that. `NEAR` is far more than `meet` rounds by.
        const NEAR: f64 = 0.004;
        let slices: [Vec<&[V3; 3]>; COLS] = std::array::from_fn(|c| {
            let (s, k) = (sin(turn(c)), cos(turn(c)));
            let off = |p: &V3| p[0] * k - (p[2] - middle[2]) * s;
            skull.iter().filter(|t| !t.iter().all(|p| off(p) > NEAR) && !t.iter().all(|p| off(p) < -NEAR)).collect()
        });
        let reach = |c: usize, from: V3, ray: V3| slices[c].iter().filter_map(|t| meet(from, ray, t)).fold(0., f64::max);
        // Over the hair that is left under it.
        let room = match kind {
            Kind::Cap | Kind::Visor => 0.009,
            Kind::Beanie => 0.008,
            Kind::Bucket => 0.011,
        };
        let low = std::array::from_fn(|c| {
            let a = turn(c);
            let y = Self::band(kind, eye, a);
            // The ears stand out beside it.
            let wide = reach(c, [0., y.max(eye + 0.018), middle[2]], [sin(a), 0., cos(a)]).clamp(0.05, 0.12) + room;
            atan2(y - middle[1], wide)
        });
        let mut out = Self { middle, kind, eye, low, far: [[0.; COLS]; ROWS] };
        for r in 0..ROWS {
            for c in 0..COLS {
                out.far[r][c] = reach(c, middle, out.way(turn(c), r as f64 / (ROWS - 1) as f64)).max(0.05) + room;
            }
        }
        // Cloth is stretched over the bumps of a skull, not into its hollows.
        for _ in 0..4 {
            let old = out.far;
            for r in 0..ROWS {
                for c in 0..COLS {
                    let beside = old[r][(c + 1) % COLS] + old[r][(c + COLS - 1) % COLS];
                    let along = old[r.saturating_sub(1)][c] + old[(r + 1).min(ROWS - 1)][c];
                    out.far[r][c] = old[r][c].max((beside + along) / 4.);
                }
            }
        }
        // All directions are one at the top.
        out.far[ROWS - 1] = [out.far[ROWS - 1].iter().copied().fold(0., f64::max); COLS];
        for r in 0..ROWS {
            let t = r as f64 / (ROWS - 1) as f64;
            let arch = sin(PI * t);
            for c in 0..COLS {
                let front = cos(turn(c)).max(0.);
                out.far[r][c] += match kind {
                    // The front panels stand up before they go over the head.
                    Kind::Cap => 0.012 * ease(t / 0.6) + 0.012 * pow(front, 1.5) * ease(t / 0.40) * (1. - ease((t - 0.40) / 0.60)),
                    // Loose above, more so behind.
                    Kind::Beanie => 0.007 * ease((t - 0.2) / 0.4) + 0.007 * arch * (1. - front),
                    Kind::Bucket => 0.004 * ease(t / 0.4) + 0.013 * sin(PI * pow(t, 1.25)),
                    Kind::Visor => 0.,
                };
            }
        }
        out
    }
    /// The unit vector so far around, and up from the band.
    fn way(&self, a: f64, t: f64) -> V3 {
        let c = a.rem_euclid(2. * PI) / (2. * PI) * COLS as f64;
        let i = c.floor() as usize % COLS;
        let low = mix(self.low[i], self.low[(i + 1) % COLS], c - c.floor());
        let up = mix(low, PI / 2., t);
        [cos(up) * sin(a), sin(up), cos(up) * cos(a)]
    }
    fn at(&self, a: f64, t: f64) -> f64 {
        let c = a.rem_euclid(2. * PI) / (2. * PI) * COLS as f64;
        let (i, u) = (c.floor() as usize % COLS, c - c.floor());
        let r = t.clamp(0., 1.) * (ROWS - 1) as f64;
        let (j, v) = ((r.floor() as usize).min(ROWS - 2), r - (r.floor()).min((ROWS - 2) as f64));
        let row = |j: usize| mix(self.far[j][i], self.far[j][(i + 1) % COLS], u);
        mix(row(j), row(j + 1), v)
    }
    /// On the outside, so much further out.
    fn point(&self, a: f64, t: f64, out: f64) -> Point {
        rig::add(self.middle, rig::scale(self.way(a, t), self.at(a, t) + out))
    }
    /// Where hair at `p` goes under the hat.
    fn press(&self, p: V3) -> V3 {
        let v = rig::sub(p, self.middle);
        let far = rig::length(v).max(1e-6);
        let a = atan2(v[0], v[2]);
        let up = atan2(v[1], (v[0] * v[0] + v[2] * v[2]).sqrt());
        let low = {
            let w = self.way(a, 0.);
            atan2(w[1], (w[0] * w[0] + w[2] * w[2]).sqrt())
        };
        let t = (up - low) / (PI / 2. - low);
        let inside = self.at(a, t) - THICK - 0.001;
        // How far from the cloth along the head it is, in metres.
        let past = if t < 0. {
            // Not at once, for a lock runs straight from here to under the band.
            Self::band(self.kind, self.eye, a) - p[1] - 0.010
        } else if self.kind == Kind::Visor {
            (t * (PI / 2. - low) * far - STRAP).max(0.)
        } else {
            0.
        };
        // It swells out again, and its locks stay in the same order.
        let free = inside + 0.85 * past.max(0.);
        let over = far - free;
        if over <= 0. {
            return p;
        }
        let kept = free + over * 0.35 * ease(past / 0.03);
        rig::add(self.middle, rig::scale(v, kept / far))
    }
}
/// How high the band of a visor is.
const STRAP: f64 = 0.034;

impl Head {
    /// Presses the hair down as the hat of this number does.
    pub(super) fn cover(&mut self, hat: usize) {
        let shell = Shell::new(self, HATS[hat].1);
        for s in self.sheets.iter_mut().filter(|s| s.layer == Layer::Hair) {
            for v in &mut s.mesh.vertices {
                v.position = shell.press(v.position.map(f64::from)).map(|x| x as f32);
            }
        }
        self.hat = Some(hat);
    }
}

/// The hat of this number, as the head it is for wears it.
pub fn build(parts: &mut Figure, hat: usize) {
    let (head, kind) = HATS[hat];
    let shell = Shell::new(&faces::head(head), kind);
    parts.next(Zone::Outer, Grip::Bone(rig::HEAD));
    match kind {
        Kind::Cap => {
            crown(parts, &shell);
            peak(parts, &shell, 1.02, 0.074, 0.020, 0.18);
            // The button where the panels meet.
            let [x, y, z] = shell.point(0., 1., 0.);
            parts.oval(0xffffff, [x, y + 0.0005, z], 0.013, 0.006, 0.013, 0.);
        }
        Kind::Beanie => {
            crown(parts, &shell);
            // The edge, turned up over itself.
            ring(parts, &shell, 0.40, |t| 0.0045 * pow(sin(PI * mix(0.10, 0.90, t)), 0.35), rib);
        }
        Kind::Bucket => {
            crown(parts, &shell);
            brim(parts, &shell);
        }
        Kind::Visor => {
            ring(parts, &shell, STRAP / 0.14, |t| 0.0015 * pow(sin(PI * mix(0.05, 0.95, t)), 0.35), |_| [0., 1.]);
            peak(parts, &shell, 1.30, 0.088, 0.010, 0.24);
        }
    }
}
/// How far a rib of a knitted hat stands out and how light it is.
fn rib(c: usize) -> [f64; 2] {
    if c % 2 == 0 { [0.0011, 1.] } else { [-0.0007, 0.72] }
}
fn crown(parts: &mut Figure, shell: &Shell) {
    let knit = shell.kind == Kind::Beanie;
    // Two to each rib, or a narrow one where two panels are sewn together.
    let cols = if knit { 112 } else { 96 };
    let rows = 20;
    parts.surface(0xffffff, rows, cols, true, |r, c| {
        let a = c as f64 / cols as f64 * 2. * PI;
        let t = r as f64 / (rows - 1) as f64;

        let gone = 1. - ease((t - 0.80) / 0.20);
        let [out, k] = if knit {
            let [out, k] = rib(c);
            [out * gone, mix(0.85, k, gone)]
        } else {
            // Six panels, one seam over the middle of the face.
            let seam = c % (cols / 6) == 0;
            let beside = c % (cols / 6) == 1 || c % (cols / 6) == cols / 6 - 1;
            // Eyelets are too small to be seen, the stitches beside a seam are not.
            if seam { [-0.0008, 0.62] } else if beside { [0.0004, 0.94] } else { [0., 1.] }
        };
        let [x, y, z] = shell.point(a, t, out);
        [x, y, z, k]
    });
    // The hem goes back inside, so that no gap shows from below.
    parts.surface(0xffffff, 3, cols, true, |r, c| {
        let a = c as f64 / cols as f64 * 2. * PI;
        let [x, y, z] = shell.point(a, 0., [-0.012, -THICK, 0.][r]);
        [x, y + [0.010, 0., 0.][r], z, [0.35, 0.55, 0.85][r]]
    });
}
/// A band around the lower part of the crown, `high` of the way up, and what
/// it stands out by.
fn ring(parts: &mut Figure, shell: &Shell, high: f64, out: impl Fn(f64) -> f64, knit: impl Fn(usize) -> [f64; 2]) {
    let (rows, cols) = (9, 112);
    parts.surface(0xffffff, rows + 2, cols, true, |r, c| {
        let a = c as f64 / cols as f64 * 2. * PI;
        let t = (r as f64 - 1.).clamp(0., (rows - 1) as f64) / (rows - 1) as f64;
        let [rib, k] = knit(c);
        // Its first and last rows go in to what is under it.
        let edge = r == 0 || r == rows + 1;
        let off = if edge { -0.006 } else { out(t) + rib };
        let [x, y, z] = shell.point(a, t * high, off);
        [x, y, z, if edge { 0.4 } else { k }]
    });
}
/// The peak: `long` in the middle, as wide as `half` radians to each side,
/// bent down by `bend` at its sides and pointing down by `slope`.
fn peak(parts: &mut Figure, shell: &Shell, half: f64, long: f64, bend: f64, slope: f64) {
    const COLS: usize = 33;
    const ROWS: usize = 9;
    let place = |s: f64, c: usize, up: f64| -> Point {
        let u = c as f64 / (COLS - 1) as f64 * 2. - 1.;
        // From inside the crown.
        let [x, y, z] = shell.point(u * half, 0.02, -0.003);
        let out = long * s * pow(cos(u * PI / 2.).max(0.), 0.55);
        // Drawn in a little towards its edge.
        let x = x * (1. - 0.10 * s * u.abs());
        // It bends across, all of it from the root on.
        let side = pow(x.abs() / 0.075, 2.);
        [x, y - slope * out - bend * side * ease(out / 0.05) + up, z + out]
    };
    let seam = |s: f64| if s > 0.94 { 0.86 } else { 1. };
    let stitched = |r: usize| r as f64 / (ROWS - 1) as f64;
    // Above, below, and the edge between.
    parts.surface(0xffffff, ROWS, COLS, false, |r, c| {
        let s = 1. - stitched(r);
        let [x, y, z] = place(s, c, 0.0012);
        [x, y, z, seam(s)]
    });
    parts.surface(0xffffff, ROWS, COLS, false, |r, c| {
        let s = stitched(r);
        let [x, y, z] = place(s, c, -0.0012);
        [x, y, z, 0.62]
    });
    parts.surface(0xffffff, 2, COLS, false, |r, c| {
        let [x, y, z] = place(1., c, [-0.0012, 0.0012][r]);
        [x, y, z, 0.9]
    });
}
/// All around, sloping down.
fn brim(parts: &mut Figure, shell: &Shell) {
    const COLS: usize = 72;
    const ROWS: usize = 8;
    let place = |s: f64, c: usize, up: f64| -> Point {
        let a = c as f64 / COLS as f64 * 2. * PI;
        let [x, y, z] = shell.point(a, 0.03, -0.005);
        let wave = 0.003 * s * sin(3. * a + 0.7) + 0.002 * s * sin(5. * a);
        let out = 0.050 * s;
        [x + sin(a) * out, y - 0.027 * pow(s, 1.15) + wave + up, z + cos(a) * out]
    };
    let share = |r: usize| r as f64 / (ROWS - 1) as f64;
    // Rows of stitches run around it.
    let stitch = |r: usize| if r % 2 == 1 { 0.90 } else { 1. };
    parts.surface(0xffffff, ROWS, COLS, true, |r, c| {
        let [x, y, z] = place(1. - share(r), c, 0.0012);
        [x, y, z, stitch(r)]
    });
    parts.surface(0xffffff, ROWS, COLS, true, |r, c| {
        let [x, y, z] = place(share(r), c, -0.0012);
        [x, y, z, 0.62]
    });
    parts.surface(0xffffff, 2, COLS, true, |r, c| {
        let [x, y, z] = place(1., c, [-0.0012, 0.0012][r]);
        [x, y, z, 0.9]
    });
}
/// Of a hat by itself, for the shade it throws on the face.
#[cfg(test)]
pub fn mesh(hat: usize) -> Geometry {
    let mut parts = Figure::default();
    build(&mut parts, hat);
    parts.build()
}

#[cfg(test)]
mod tests {
    use super::super::portrait::{Layer, heads, modelled, whole};
    use super::*;

    /// From in front, the sides, behind and above, what one sees where the
    /// crown is, is the crown.
    #[test]
    fn no_hair_comes_through_a_hat() {
        let mut worst = vec![];
        for (i, (_, kind)) in HATS.into_iter().enumerate() {
            if kind == Kind::Visor {
                continue;
            }
            let shell = Shell::new(&faces::head(bare(faces::BARE + i)), kind);
            let of = |g: &Geometry| -> Vec<[V3; 3]> { g.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| g.vertices[i as usize].position.map(f64::from))).collect() };
            let head: Vec<[V3; 3]> = [Layer::Skin, Layer::Hair].iter().flat_map(|l| of(whole(faces::BARE + i, *l).unwrap())).collect();
            let mut deep = f64::MIN;
            for c in 0..36 {
                for r in 0..12 {
                    let (a, t) = (c as f64 / 36. * 2. * PI, 0.03 + r as f64 / 12.);
                    let out = head.iter().filter_map(|t3| meet(shell.middle, shell.way(a, t), t3)).fold(0., f64::max);
                    deep = deep.max(out - shell.at(a, t));
                }
            }
            worst.push((i, kind, (deep * 1e4).round() / 10.));
        }
        println!("{worst:?} mm");
        assert!(worst.iter().all(|w| w.2 < 0.), "{worst:?}");
    }
    #[test]
    fn hats_fit_their_heads() {
        assert_eq!(heads().len(), faces::HEADS);
        for (i, (head, _)) in HATS.into_iter().enumerate() {
            assert_eq!((of(head), bare(faces::BARE + i)), (Some(i), head), "one hat for a head");
            let (a, b) = (&heads()[head], &heads()[faces::BARE + i]);
            assert_eq!((a.woman, a.senior), (b.woman, b.senior));
            let g = mesh(i);
            let eye = Shell::new(&modelled()[faces::BARE + i], HATS[i].1).eye as f32;
            assert!(g.vertices.iter().all(|v| v.position.iter().all(|x| x.is_finite())));
            // It leaves the eyes free and is no higher than hats are.
            let low = g.vertices.iter().filter(|v| v.position[2] > 0.09).map(|v| v.position[1]).fold(9., f32::min);
            let top = g.vertices.iter().map(|v| v.position[1]).fold(0., f32::max);
            assert!(low > eye + 0.004 && top < 1.745, "{i}: {low} {top} over eyes at {eye}");
        }
    }
}
