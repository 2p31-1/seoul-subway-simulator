//! src/scene/floor-mirror.ts
//!
//! Ceiling lights mirrored in polished stone. A lamp shows in the floor where
//! the line from the eye to its mirror image, as far below the floor as the
//! lamp hangs above it, crosses the floor. The vertex shader moves one plate
//! per lamp to that place, so nothing is drawn twice and no picture is needed.
//!
//! One instance carries: its matrix, the lamp's outline laid on the floor below
//! it (the unused length of the normal holds the free lengths ahead and back,
//! ten times the one plus a hundredth of the other); its colour, ten times the strength plus the height of the lamp, and the width of
//! the floor on both sides of the lamp. The shader is the one of the web, in
//! programs.json.
use crate::geom::rgb;
use crate::js;
use crate::material::{Blending, Mat, Material, Program, Side, Surfaces, mat};
use crate::scene::geometry::{Batch, HALF, Lamp, UNITS};
use std::collections::HashMap;

pub const FLOOR_MIRROR: Mat = mat("Floor mirror");
/// A stretch of floor across the track, and from `a` to `z` along it.
#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub left: f64,
    pub right: f64,
    pub a: f64,
    pub z: f64,
}
/// A hole in the floor, where no image hangs.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub from: f64,
    pub to: f64,
    pub left: f64,
    pub right: f64,
}
/// Strength 3 suits stone with crisp images, 1 a floor with a dull sheen.
/// `lo` and `hi` bound the floor across the track, `back` and
/// `ahead` along it.
#[allow(clippy::too_many_arguments)]
pub fn mirror_lamp(b: &Batch, d: f64, x: f64, f: f64, w: f64, l: f64, height: f64, lo: f64, hi: f64, strength: f64, back: f64, ahead: f64) {
    let side = b.course.layout_sign(d);
    let low = x - js::min(lo, hi);
    let high = js::max(lo, hi) - x;
    if low < 0. || high < 0. || height <= 0. || height >= 10. {
        return;
    }
    mirror_material(&b.kit);
    // `Color` only carries three numbers here.
    let (g, h) = if side > 0. { (low, high) } else { (high, low) };
    b.place_r(&UNITS.plane, FLOOR_MIRROR, d, x, f + 0.021, w, l, mirror_reach(back, ahead), rgb(strength * 10. + height, g, h), 0., -HALF, 0.);
}
/// Both free lengths in one number, for the shader to take apart.
pub fn mirror_reach(back: f64, ahead: f64) -> f64 {
    js::max(1., js::round(js::min(ahead, 60.) * 10.)) + js::max(0.0001, js::min(back, 60.)) / 100.
}
/// Lamps that make one image: a lamp inside its ring, tubes side by side, and
/// tubes one behind the other.
pub fn mirror_fittings(lamps: impl IntoIterator<Item = Lamp>) -> Vec<Lamp> {
    let cell = |v: f64| (v / 2.).floor() as i64;
    let mut cells: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
    let mut fittings: Vec<Lamp> = vec![];
    for p in lamps {
        let [row, column] = [cell(p.d), cell(p.x)];
        let one = |q: &Lamp| {
            if js::abs(q.y - p.y) >= 0.2 {
                return false;
            }
            let (dx, dd) = (js::abs(q.x - p.x), js::abs(q.d - p.d));
            let inside = dx <= js::abs(q.w - p.w) / 2. + 0.01 && dd <= js::abs(q.l - p.l) / 2. + 0.01 && (q.w - p.w) * (q.l - p.l) >= 0.;
            inside
                || dd < 0.05 && js::abs(q.l - p.l) < 0.1 && dx - (q.w + p.w) / 2. < 0.2
                || dx < 0.05 && js::abs(q.w - p.w) < 0.1 && dd - (q.l + p.l) / 2. < 0.2 && q.l + p.l < 1.
        };
        let near = (-1..=1)
            .flat_map(|i| (-1..=1).map(move |j| [row + i, column + j]))
            .find_map(|key| cells.get(&key)?.iter().copied().find(|&i| one(&fittings[i])));
        if let Some(i) = near {
            let q = &mut fittings[i];
            let l = js::min(q.x - q.w / 2., p.x - p.w / 2.);
            let r = js::max(q.x + q.w / 2., p.x + p.w / 2.);
            let a = js::min(q.d - q.l / 2., p.d - p.l / 2.);
            let z = js::max(q.d + q.l / 2., p.d + p.l / 2.);
            *q = Lamp { d: (a + z) / 2., x: (l + r) / 2., y: js::min(q.y, p.y), w: r - l, l: z - a };
        } else {
            cells.entry([row, column]).or_default().push(fittings.len());
            fittings.push(p);
        }
    }
    fittings
}
/// Mirrors the lights a batch has placed over the given stretches of floor. An
/// unbroken row is cut into pieces short enough for a curve. No
/// image hangs in the holes, nor beyond the end walls of a hall.
pub fn mirror_lamps(b: &Batch, lamps: &[Lamp], floors: &[Floor], f: f64, strength: f64, holes: &[Hole]) {
    let seen = lamps.iter().copied().filter(|p| p.y - f >= 2.1 && p.y - f <= 9.5 && js::min(p.w, p.l) >= 0.03);
    for Lamp { d, x, y, w, l } in mirror_fittings(seen) {
        let Some(p) = floors.iter().find(|p| x > p.left && x < p.right) else { continue };
        // The blur of neighbouring pieces adds up to that of the whole.
        let n = js::ceil(l / 9.);
        for i in js::range(0., n) {
            let at = d + ((i + 0.5) / n - 0.5) * l;
            let (mut back, mut ahead) = (at - p.a, p.z - at);
            for h in holes {
                if x > h.left - 0.6 && x < h.right + 0.6 {
                    if at < h.from {
                        ahead = js::min(ahead, h.from - at);
                    } else if at > h.to {
                        back = js::min(back, at - h.to);
                    } else {
                        back = 0.;
                    }
                }
            }
            if js::min(back, ahead) > 0.05 {
                mirror_lamp(b, at, x, f, w, l / n, y - f, p.left, p.right, strength, back, ahead);
            }
        }
    }
}
pub fn mirror_material(kit: &Surfaces) {
    if kit.has(FLOOR_MIRROR) {
        return;
    }
    let plain = Material {
        transparent: true,
        depth_write: false,
        blending: Blending::Additive,
        fog: false,
        side: Side::Double,
        ..Material::basic()
    };
    kit.set("Floor mirror", plain.with_program(Program("floor-mirror-v2"), vec![]));
}
