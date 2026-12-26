//! Gocheok Sky Dome beside the bridge of Guil, photographs 21167, 21202, 22024
//! to 22031: a silver shell that bulges over a colonnade towards the square in
//! the north-east and comes down to the ground on the other sides around low
//! glazed arches, dark seams that wind up to a white pleated roof, and the blue
//! lattice of lights on the square.
//!
//! The outline is OSM 258637347 with its height of 62 m, the lattice is node
//! 7856043707. The section, the arches, the seams and the height of the lattice
//! (46 m) are read from the photographs.
use super::street_face::{cut_letters, street_glass};
use crate::canvas::{canvas_map, css};
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::{Batch, PI, WHITE};
use crate::scene::land::Land;
use crate::scene::seoul_landmarks::pavement;
use std::sync::Arc;

const SKIN: Mat = mat("sky-dome-skin");
const PANEL: Mat = mat("sky-dome-plain");
const CENTRE: [f64; 2] = [-9806., 7530.];
const LATTICE: [f64; 2] = [-9705.2, 7447.5];
#[rustfmt::skip]
const PLAN: [[f64; 2]; 34] = [
    [-9826.8, 7425.], [-9806.8, 7421.7], [-9789.1, 7423.4], [-9772., 7428.4], [-9756.5, 7439.5], [-9745.6, 7459.4], [-9739., 7474.2],
    [-9733.6, 7492.2], [-9731.6, 7502.6], [-9731.3, 7518.8], [-9732.6, 7532.8], [-9736.2, 7544.5], [-9740.5, 7558.1], [-9753.5, 7584.3],
    [-9769.7, 7610.5], [-9775.4, 7618.5], [-9783.9, 7624.], [-9793.6, 7629.], [-9807.3, 7634.5], [-9817.7, 7636.2], [-9831.9, 7633.7],
    [-9843.5, 7629.6], [-9851.9, 7624.8], [-9857., 7618.5], [-9864.4, 7603.1], [-9869.4, 7585.2], [-9873.8, 7568.1], [-9878.3, 7544.8],
    [-9880.8, 7515.3], [-9879.4, 7496.8], [-9875.2, 7478.3], [-9868.2, 7460.3], [-9859.3, 7447.1], [-9845.8, 7433.8],
];
/// Parts of the ring, clockwise from the north.
const RING: usize = 120;
/// Widest level of the shell, its upper rim and the part of the plan inside it.
const BELLY: f64 = 23.;
const RIM: f64 = 54.;
const MOUTH: f64 = 0.5;
const TOP: f64 = 62.;

/// The dome and the lattice are drawn together, with the tile of the dome.
pub fn dome_tile(tile: (i32, i32)) -> bool {
    tile == ((CENTRE[0] / 176.).floor() as i32, (CENTRE[1] / 176.).floor() as i32)
}
/// Ground of the dome and the lattice, where nothing is planted.
pub fn dome_ground(x: f64, z: f64, width: f64) -> bool {
    let (dx, dz) = (x - CENTRE[0], z - CENTRE[1]);
    if js::max(js::abs(dx), js::abs(dz)) > 130. {
        return false;
    }
    let near = js::hypot(&[x - LATTICE[0], z - LATTICE[1]]) < 5. + width / 2.;
    near || js::hypot(&[dx, dz]) < reach(js::atan2(dx, -dz)) + 2. + width / 2.
}
/// Distance of the outline from the centre in the direction `t`.
fn reach(t: f64) -> f64 {
    let (s, c) = js::sin_cos(t);
    let (dx, dz) = (s, -c);
    let mut far = 0.;
    for (i, p) in PLAN.iter().enumerate() {
        let q = PLAN[(i + 1) % PLAN.len()];
        let (px, pz) = (p[0] - CENTRE[0], p[1] - CENTRE[1]);
        let (ex, ez) = (q[0] - p[0], q[1] - p[1]);
        let det = ex * dz - ez * dx;
        if js::abs(det) < 1e-9 {
            continue;
        }
        let along = (ex * pz - ez * px) / det;
        let part = (dx * pz - dz * px) / det;
        if along > 0. && (-1e-9..=1. + 1e-9).contains(&part) {
            far = js::max(far, along);
        }
    }
    far
}

struct Dome<'a> {
    b: &'a Batch,
    /// Outline by the parts of the ring, evened out.
    ring: Vec<f64>,
    y: f64,
}
/// Lower edge of the shell: high over the colonnade, then two arches between
/// legs on either side.
fn edge(t: f64) -> f64 {
    let middle = PI / 6.;
    let turn = (t - middle) / (2. * PI);
    let a = js::abs(turn - js::round(turn)) * 360.;
    if a < 70. {
        10.5
    } else if a < 85. {
        let u = (a - 70.) / 15.;
        10.5 - 9.5 * u * u * (3. - 2. * u)
    } else {
        1. + 8. * js::abs(js::sin(PI * (a - 85.) / 47.5))
    }
}
/// Part of the plan the shell takes at a height.
fn section(h: f64) -> f64 {
    if h < BELLY {
        let u = (BELLY - h) / BELLY;
        return 1. - 0.055 * u * u;
    }
    let u = js::min(1., (h - BELLY) / (RIM - BELLY));
    MOUTH + (1. - MOUTH) * js::sqrt(js::max(0., 1. - u * u))
}
impl Dome<'_> {
    fn angle(i: f64) -> f64 {
        2. * PI * i / RING as f64
    }
    fn radius(&self, i: f64) -> f64 {
        let n = RING as f64;
        let i = i - js::floor(i / n) * n;
        let (k, f) = (js::floor(i), i - js::floor(i));
        let at = |k: f64| self.ring[k as usize % RING];
        at(k) * (1. - f) + at(k + 1.) * f
    }
    /// Point at the part `k` of the plan, `h` above the square.
    fn at(&self, i: f64, k: f64, h: f64) -> Vector3 {
        let (s, c) = js::sin_cos(Self::angle(i));
        let r = self.radius(i) * k;
        v3(CENTRE[0] + s * r, self.y + h, CENTRE[1] - c * r)
    }
    /// Point of the shell, `out` metres in front of it.
    fn shell(&self, i: f64, h: f64, out: f64) -> Vector3 {
        self.at(i, section(h) + out / self.radius(i), h)
    }
    /// Heights of the shell from its edge to the rim, closer where it bends.
    fn level(i: f64, j: f64, n: f64) -> f64 {
        let low = edge(Self::angle(i));
        low + (RIM - low) * js::sin(PI / 2. * j / n)
    }
    fn skin(&self) {
        let n = 16.;
        for i in 0..RING {
            let (p, q) = (i as f64, i as f64 + 1.);
            for j in js::range(0., n) {
                let point = |i: f64, j: f64| {
                    let h = Self::level(i, j, n);
                    (self.shell(i, h, 0.), [i * 0.5, h / 9.])
                };
                self.b.quad_uv(SKIN, [point(p, j), point(q, j), point(q, j + 1.), point(p, j + 1.)], WHITE);
            }
            // Thick lower edge, and the ceiling behind it.
            let (g, h) = (edge(Self::angle(p)), edge(Self::angle(q)));
            let inner = |i: f64, h: f64| self.at(i, 0.88, h + 0.4);
            self.b.quad(PANEL, self.shell(p, g, 0.), self.shell(q, h, 0.), inner(q, h), inner(p, g), 0x8f9395, 2.4);
            self.b.rod(PANEL, self.shell(p, g, 0.05), self.shell(q, h, 0.05), 0.22, 0xb9bdbf, 0.);
        }
    }
    /// Dark glass behind the edge, white columns under it and the base.
    fn below(&self) {
        let glass = street_glass(self.b);
        for i in 0..RING {
            let (p, q) = (i as f64, i as f64 + 1.);
            let (g, h) = (edge(Self::angle(p)), edge(Self::angle(q)));
            if js::max(g, h) < 1.6 {
                continue;
            }
            let k = 0.885;
            let wall = |low: [f64; 2], up: [f64; 2], k: f64, key: Mat, color: u32| {
                self.b.quad(key, self.at(p, k, low[0]), self.at(q, k, low[1]), self.at(q, k, up[1]), self.at(p, k, up[0]), color, 2.4);
            };
            wall([-1.; 2], [g + 0.6, h + 0.6], k, glass, 0x27343a);
            for y in [2.6, 5.2, 7.8] {
                if y < js::min(g, h) {
                    self.b.rod(PANEL, self.at(p, k + 0.002, y), self.at(q, k + 0.002, y), 0.09, 0x59656b, 0.);
                }
            }
            for f in [0., 0.5] {
                let (i, y) = (p + f, g + (h - g) * f);
                self.b.rod(PANEL, self.at(i, k + 0.002, 0.), self.at(i, k + 0.002, y + 0.4), 0.07, 0x59656b, 0.);
            }
            if i % 2 == 0 && g > 6. {
                self.b.rod(PANEL, self.at(p, 0.935, -2.), self.at(p, 0.925, g + 0.3), 0.55, 0xe4e4e0, 0.);
            }
            // Base of pale stone below the colonnade, with wide steps.
            let front = js::min(g, h) > 10.;
            let steps = (4..=26).contains(&i);
            if front {
                let shelf = |k: f64, y: f64, low: f64, color: u32| {
                    self.b.quad(PANEL, self.at(p, 0.88, y), self.at(q, 0.88, y), self.at(q, k, y), self.at(p, k, y), color, 2.4);
                    self.b.quad(PANEL, self.at(p, k, low), self.at(q, k, low), self.at(q, k, y), self.at(p, k, y), color, 2.4);
                };
                shelf(0.95, 2.4, -4., 0xcfcdc6);
                if steps {
                    for s in js::range(1., 14.) {
                        shelf(0.95 + s * 0.0042, 2.4 - s * 0.17, -4., if s % 2. == 0. { 0xbab8b1 } else { 0xaeaca5 });
                    }
                } else {
                    self.b.rod(PANEL, self.at(p, 0.948, 3.4), self.at(q, 0.948, 3.4), 0.05, 0xb9bdbf, 0.);
                    self.b.rod(PANEL, self.at(p, 0.948, 2.4), self.at(p, 0.948, 3.4), 0.04, 0xb9bdbf, 0.);
                }
            }
        }
    }
    /// Seams that start low on one side and climb around the shell.
    fn seams(&self) {
        let n = 72.;
        let part = RING as f64;
        for (from, long, low, high) in [(6., 0.62, 20., 45.), (34., 0.7, 17., 50.), (66., 0.66, 15., 44.), (96., 0.7, 19., 51.), (18., 0.5, 34., 53.)] {
            let at = |u: f64| {
                let ease = u * u * (3. - 2. * u);
                self.shell(from + u * long * part, low + (high - low) * ease, 0.12)
            };
            for j in js::range(0., n) {
                self.b.rod(PANEL, at(j / n), at((j + 1.) / n), 0.16, 0x5f666b, 0.34);
            }
        }
    }
    /// White sheets in pleats from side to side, inside a raised rim.
    fn roof(&self) {
        let rim = |i: f64, k: f64, h: f64| self.at(i, k, h);
        for i in 0..RING {
            let (p, q) = (i as f64, i as f64 + 1.);
            let band = |k: f64, g: f64, m: f64, h: f64, color: u32| {
                self.b.quad(PANEL, rim(p, k, g), rim(q, k, g), rim(q, m, h), rim(p, m, h), color, 2.4);
            };
            band(MOUTH, RIM - 0.2, MOUTH - 0.004, RIM + 1.6, 0xdfe2e2);
            band(MOUTH - 0.004, RIM + 1.6, MOUTH - 0.03, RIM + 1.6, 0xeceeed);
            band(MOUTH - 0.03, RIM + 1.6, MOUTH - 0.034, RIM - 0.6, 0xb7bbbc);
        }
        // Width of the opening at every pleat, from the ring itself.
        let k = MOUTH - 0.03;
        let points: Vec<Vector3> = (0..RING).map(|i| rim(i as f64, k, RIM)).collect();
        let (north, south) = (js::min_of(points.iter().map(|p| p.z)), js::max_of(points.iter().map(|p| p.z)));
        let across = |z: f64| {
            let (mut a, mut b) = (f64::INFINITY, f64::NEG_INFINITY);
            for (i, p) in points.iter().enumerate() {
                let q = &points[(i + 1) % RING];
                if (p.z - z) * (q.z - z) <= 0. && js::abs(q.z - p.z) > 1e-9 {
                    let x = p.x + (q.x - p.x) * (z - p.z) / (q.z - p.z);
                    (a, b) = (js::min(a, x), js::max(b, x));
                }
            }
            [a, b]
        };
        let pleats = 18.;
        let half = (south - north) / 2.;
        let line = |j: f64| {
            let z = north + 0.05 + (south - north - 0.1) * j / (2. * pleats);
            (z, across(z), if j % 2. == 1. { 1.1 } else { 0. })
        };
        let cells = 10.;
        for j in js::range(0., 2. * pleats) {
            let (one, two) = (line(j), line(j + 1.));
            let point = |(z, [a, b], up): (f64, [f64; 2], f64), i: f64| {
                let u = i / cells;
                let v = (z - north) / half - 1.;
                // A shallow vault, the pleats end flat at the rim.
                let lift = js::max(0., 1. - v * v) * 4. * u * (1. - u);
                v3(a + (b - a) * u, self.y + RIM + 0.5 + (TOP - RIM - 1.6) * lift + up * js::min(1., 6. * u * (1. - u)), z)
            };
            let color = if j % 2. == 0. { 0xf3f4f2 } else { 0xdde1e2 };
            for i in js::range(0., cells) {
                self.b.quad(PANEL, point(one, i), point(one, i + 1.), point(two, i + 1.), point(two, i), color, 2.4);
            }
        }
    }
    /// Name on the northern face, bent with the shell.
    fn name(&self) {
        let key = cut_letters(self.b, "sky-dome-name", [2048., 640.], &[
            ("GOCHEOK", 0.16, 0.17, 0.02, 0xdfe6d8),
            ("SKY DOME", 0.47, 0.36, 0.02, 0xe6ecdf),
            ("고척스카이돔", 0.84, 0.2, 0.04, 0xdfe6d8),
        ]);
        let n = 14.;
        let (middle, half, low, high) = (3.5, 3., 12.6, 22.);
        for i in js::range(0., n) {
            // Somebody in the north reads from east to west.
            let point = |u: f64, v: f64| {
                let h = low + (high - low) * v;
                let k = js::max(section(low), section(high));
                let place = middle + half * (1. - 2. * u);
                (self.at(place, k + 0.5 / self.radius(place), h), [u, v])
            };
            let (p, q) = (i / n, (i + 1.) / n);
            self.b.quad_uv(key, [point(p, 0.), point(q, 0.), point(q, 1.), point(p, 1.)], WHITE);
        }
    }
}
/// Square lattice of blue steel that opens a little at the top.
fn lattice(b: &Batch, y: f64) {
    let (blue, pale) = (0x2458a6, 0xc3ccd2);
    let high = 46.;
    let bays = 15.;
    let corner = |k: usize, h: f64| {
        let r = 2.3 + 0.9 * (h / high) * (h / high);
        let [s, t] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]][k % 4];
        v3(LATTICE[0] + s * r, y + h, LATTICE[1] + t * r)
    };
    for i in js::range(0., bays) {
        let (g, h) = (high * i / bays, high * (i + 1.) / bays);
        for k in 0..4 {
            b.rod(PANEL, corner(k, g), corner(k, h), 0.24, blue, 0.);
            b.rod(PANEL, corner(k, h), corner(k + 1, h), 0.12, blue, 0.);
            b.rod(PANEL, corner(k, g), corner(k + 1, h), 0.09, blue, 0.);
            b.rod(PANEL, corner(k + 1, g), corner(k, h), 0.09, blue, 0.);
        }
        // Boxes of lights inside, one above the other.
        b.block(PANEL, LATTICE[0], y + (g + h) / 2., LATTICE[1], 1.7, 0.9, 1.7, pale, PI / 4.);
    }
    b.block(PANEL, LATTICE[0], y + 0.3, LATTICE[1], 6.4, 1.4, 6.4, 0xb5b5b0, 0.);
}
fn finish(b: &Batch) {
    if !b.kit.has(PANEL) {
        b.kit.set("sky-dome-plain", Material { roughness: 0.55, metalness: 0.08, ..Material::standard() });
        // Narrow upright sheets with a soft joint, a few of them darker.
        let map = canvas_map(256., 256., |p, w, h| {
            p.set_fill_style(css("#c3c8cc"));
            p.fill_rect(0., 0., w, h);
            for i in 0..16 {
                let x = i as f64 * 16.;
                p.set_fill_style(css(["#ffffff24", "#00000008", "#ffffff10", "#00000012"][i * 7 % 4]));
                p.fill_rect(x, 0., 16., h);
                p.set_fill_style(css("#50585e60"));
                p.fill_rect(x, 0., 1.5, h);
            }
            p.set_fill_style(css("#50585e50"));
            p.fill_rect(0., 0., w, 2.);
        });
        b.kit.set("sky-dome-skin", Material { map: Some(Arc::new(map.repeating())), roughness: 0.38, metalness: 0.45, ..Material::standard() });
    }
}
pub fn sky_dome(b: &Batch, land: &dyn Land) {
    finish(b);
    let raw: Vec<f64> = (0..RING).map(|i| reach(Dome::angle(i as f64))).collect();
    let ring = (0..RING).map(|i| (raw[(i + RING - 1) % RING] + 2. * raw[i] + raw[(i + 1) % RING]) / 4.).collect();
    // The square in the north-east gives the level.
    let y = pavement(land, CENTRE[0] + 60., CENTRE[1] - 70.);
    let dome = Dome { b, ring, y };
    dome.skin();
    dome.below();
    dome.seams();
    dome.roof();
    dome.name();
    lattice(b, pavement(land, LATTICE[0], LATTICE[1]));
}
