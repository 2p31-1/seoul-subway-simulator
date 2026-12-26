//! Fittings of the round steel masts that carry the wires: the ribbed foot on
//! its anchor bolts and the upright number plate, drawn after photographs of
//! Hanyang University at Ansan, Chuncheon, Susaek, Sinchang and Yeoju. Metres.
//! Sizes were scaled from the width of the masts, so they are estimates. p is
//! on the axis of the mast at the rail head and +Z looks at the track.
use super::form::{Form, MATTE, METAL, Made};
use super::*;
use crate::canvas::{Align, Baseline, Font, Stack, canvas_map, css};
use crate::geom::{Has, Vertex};
use crate::material::{Material, mat};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mast {
    /// Leg of a portal, 0.32 m thick.
    Portal,
    /// Single mast with a cantilever, 0.287 m thick.
    Single,
}
use Mast::*;

impl Mast {
    pub fn radius(self) -> f64 {
        match self {
            Portal => 0.16,
            Single => 0.1435,
        }
    }
    /// The photographs have 1.8 to 2.3 times the mast. The low end stays on
    /// the concrete drawn by `catenary.rs`.
    pub fn foot(self) -> f64 {
        self.radius() * 1.75
    }
    /// Front of the number plate from the axis.
    pub fn front(self) -> f64 {
        self.radius() + 0.018
    }
}

/// Top of the concrete, and the underside of the foot held off it by nuts.
const CONCRETE: f64 = 0.445;
const FOOT: f64 = 0.470;
const THICK: f64 = 0.022;
/// Height of the ribs, 0.6 to 0.75 of the mast.
const RIB: f64 = 0.20;
/// Ribs right round. Five or six show at a time.
const RIBS: usize = 12;

/// Middle of the number plate above the rail head.
pub const PLATE: f64 = 3.0;
/// Width and height of the plate with its red mark.
pub const SIZE: [f64; 2] = [0.11, 0.44];
/// Radius of the red mark, and its middle below the top of the plate.
const MARK: f64 = 0.040;
const DROP: f64 = 0.055;
/// Side of the square of one figure, and the most figures of a plate.
pub const FIGURE: f64 = 0.08;
pub const FIGURES: usize = 4;
/// Middle of the figure `i` from the top, above the rail head.
pub fn figure_at(i: usize) -> f64 {
    PLATE + 0.075 - i as f64 * FIGURE
}

const STEEL: u32 = 0xa9b0b1;
const DARK: u32 = 0x7f8788;

pub fn mesh(kind: Mast, lod: Lod) -> Arc<Made> {
    static CACHE: LazyLock<Mutex<HashMap<(Mast, bool), Arc<Made>>>> = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, near))
        .or_insert_with(|| {
            let mut f = Form::default();
            foot(&mut f, kind, near);
            plate(&mut f, kind, near);
            Arc::new(f.done())
        })
        .clone()
}

fn foot(f: &mut Form, kind: Mast, near: bool) {
    let (r, out) = (kind.radius(), kind.foot());
    let top = FOOT + THICK;
    if !near {
        // In the finish of the plate, so that a mast far off is one draw.
        f.turned(MATTE, STEEL, [0., FOOT, 0.], &[(out, 0.), (out, THICK), (r, THICK + RIB)], 10);
        return;
    }
    f.turned(METAL, STEEL, [0., FOOT, 0.], &[(out, 0.), (out, THICK), (r - 0.01, THICK)], 20);
    let rib = [[r - 0.01, 0.], [out - 0.008, 0.], [out - 0.008, 0.03], [r - 0.01, RIB]];
    for i in 0..RIBS {
        let turn = i as f64 / RIBS as f64 * 2. * js::PI;
        f.at([0., top, 0.], turn, |f| f.slab(MATTE, STEEL, &rib, 0.006, 0.012));
        // An anchor bolt between two ribs, down into the concrete. A rib
        // turned by `turn` runs along +X, so the bolts share its angles.
        let (s, c) = js::sin_cos(turn + js::PI / RIBS as f64);
        let (x, z) = (s * (out - 0.035), c * (out - 0.035));
        f.rod(METAL, DARK, [x, CONCRETE - 0.01, z], [x, top + 0.045, z], 0.014, 6);
    }
}

fn plate(f: &mut Form, kind: Mast, near: bool) {
    const BACK: f64 = 0.006;
    let front = kind.front();
    let [w, h] = SIZE;
    f.block(MATTE, 0xe4e0c4, [0., PLATE, front - BACK / 2.], [w, h, BACK], 0.);
    let n = if near { 12 } else { 8 };
    let disc: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let (s, c) = js::sin_cos(i as f64 / n as f64 * 2. * js::PI);
            [MARK * c, PLATE + h / 2. - DROP + MARK * s]
        })
        .collect();
    f.slab(MATTE, 0xb8352c, &disc, front + 0.002, 0.004);
    if near {
        let r = kind.radius() + 0.010;
        for y in [-0.15, 0.15] {
            f.turned(METAL, DARK, [0., PLATE + y - 0.012, 0.], &[(r, 0.), (r, 0.024)], 16);
        }
        return;
    }
    // The figures themselves are only drawn near the viewer.
    for i in 0..FIGURES - 1 {
        f.block(MATTE, 0x3b3b38, [0., figure_at(i), front + 0.001], [0.036, 0.05, 0.004], 0.);
    }
}

const FACE: Stack = &["Arial", "Rail", "Apple SD Gothic Neo", "sans-serif"];
/// Pixels of the square of one figure in the picture.
const CELL: f64 = 64.;

/// Black figures from 0 to 9 side by side on nothing, one picture for all masts.
pub fn lettering(b: &Batch) -> Mat {
    const NAME: &str = "kr-mast-figures";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(10. * CELL, CELL, |p, _, h| {
            p.set_fill_style(css("#1d1d1c"));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.set_font(Font::new(FACE, 700, h * 0.96));
            for digit in 0..10 {
                p.fill_text(&digit.to_string(), (digit as f64 + 0.5) * CELL, h * 0.53, CELL * 0.9);
            }
        });
        b.kit.set(NAME, Material { map: Some(Arc::new(map)), alpha_test: 0.48, roughness: 0.86, ..Material::standard() });
    }
    b.own_sign(key);
    key
}

/// The figures of the number `n` from the top down, just before the plate and
/// in the frame of `mesh`. One shape for a number, so a plate is one draw and
/// both legs of a portal share it.
pub fn figures(kind: Mast, n: usize) -> Arc<Geometry> {
    static CACHE: LazyLock<Mutex<HashMap<(Mast, usize), Arc<Geometry>>>> = LazyLock::new(Default::default);
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, n))
        .or_insert_with(|| {
            let (half, z) = (FIGURE / 2., kind.front() + 0.003);
            let mut g = Geometry { has: Has { normal: true, uv: true, color: false }, ..Geometry::default() };
            for (i, digit) in n.to_string().bytes().enumerate() {
                let (y, cell) = (figure_at(i), f64::from(digit - b'0'));
                let first = g.vertices.len() as u32;
                // Counter-clockwise from the front, v upwards.
                for [u, v] in [[0., 0.], [1., 0.], [1., 1.], [0., 1.]] {
                    let at = [(2. * u - 1.) * half, y + (2. * v - 1.) * half, z];
                    g.vertices.push(Vertex::at(at, [(cell + u) / 10., v]).with_normal([0., 0., 1.]));
                }
                g.indices.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
            }
            Arc::new(g.bound())
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;
    use crate::texture::Image;

    #[test]
    fn costs_and_volumes() {
        for kind in [Portal, Single] {
            for (lod, most) in [(Lod::Near, 700), (Lod::Mid, 150)] {
                let made = mesh(kind, lod);
                println!("{kind:?} {lod:?} {:.3?} {}", made.bounds(), made.triangles());
                assert!(made.triangles() <= most, "{kind:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{kind:?}");
            }
        }
    }
    /// Nothing reaches past the concrete, 0.62 and 0.596 m wide.
    #[test]
    fn stays_over_the_concrete() {
        for (kind, half) in [(Portal, 0.31), (Single, 0.298)] {
            for lod in [Lod::Near, Lod::Mid] {
                let [low, high] = mesh(kind, lod).bounds();
                for k in [0, 2] {
                    assert!(low[k] > -half && high[k] < half, "{kind:?} {low:?} {high:?}");
                }
                assert!(low[1] > 0.43 && low[1] < 0.48, "{kind:?} {low:?}");
            }
        }
    }
    /// The figures lie on the plate, below the red mark.
    #[test]
    fn figures_fit_the_plate() {
        let half = SIZE[1] / 2.;
        assert!(figure_at(0) + FIGURE / 2. <= PLATE + half - DROP - MARK);
        assert!(figure_at(FIGURES - 1) - FIGURE / 2. >= PLATE - half);
        assert!(FIGURE < SIZE[0]);
    }
    #[test]
    fn figures_are_painted_once() {
        let b = batch();
        let key = lettering(&b);
        assert!(b.kit.has(key) && lettering(&b) == key);
    }
    /// Every square has its figure, clear of the squares beside it.
    #[test]
    fn figures_keep_to_their_squares() {
        let b = batch();
        let material = b.kit.material(lettering(&b));
        let Image::Canvas(c) = &material.map.as_ref().unwrap().image else { panic!("no picture") };
        let (pixels, cell) = (c.pixels().unwrap(), CELL as usize);
        assert_eq!((c.width, c.height), (10 * cell, cell));
        let ink = |x: usize| (0..c.height).any(|y| pixels[(y * c.width + x) * 4 + 3] > 0);
        for digit in 0..10 {
            let from = digit * cell;
            assert!((from..from + cell).any(ink), "{digit}");
            assert!(!(0..4).any(|i| ink(from + i) || ink(from + cell - 1 - i)), "{digit}");
        }
    }
    /// Read from the top down, upright and not mirrored from the front.
    #[test]
    fn figures_stand_in_order() {
        for kind in [Portal, Single] {
            let g = figures(kind, 1907);
            assert_eq!((g.vertices.len(), g.triangles()), (16, 8));
            for (i, (quad, digit)) in g.vertices.chunks_exact(4).zip([1., 9., 0., 7.]).enumerate() {
                let [low, right, high, left] = [0, 1, 2, 3].map(|k| (quad[k].position.map(f64::from), quad[k].uv.map(f64::from)));
                assert!((low.1[0] * 10. - digit).abs() < 1e-5, "{i} {low:?}");
                assert!((right.1[0] - low.1[0] - 0.1).abs() < 1e-6 && right.0[0] > low.0[0]);
                assert!(high.1[1] > low.1[1] && high.0[1] > low.0[1] && left.0[0] == low.0[0]);
                assert!(((low.0[1] + high.0[1]) / 2. - figure_at(i)).abs() < 1e-6);
                assert!(quad.iter().all(|v| f64::from(v.position[2]) > kind.front() && v.normal == [0., 0., 1.]));
            }
            // The first triangle turns counter-clockwise, so its front is +Z.
            let [a, b, c] = [0, 1, 2].map(|k| g.vertices[g.indices[k] as usize].position);
            assert!((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0.);
            assert!(Arc::ptr_eq(&g, &figures(kind, 1907)));
        }
    }
}
