//! The light that the wall lamps of the tunnels throw on the lining.
//!
//! The scene has only a few real lights, which stay near the camera. Cab footage
//! (eQgkIcObkxY 57 s, WzyIQzoJ_NM 243 s, gPu-4oOsXZc 756 s) shows a tall pool of
//! light below every lamp, and the row of pools is what makes the tunnel readable
//! far ahead. They are drawn as a thin additive skin just inside the wall. Size
//! and strength are estimates.
use super::geometry::{Batch, P3, ProfilePoint, Sweep};
use crate::js;
use crate::material::{Blending, Mat, Material, Program, WEB_LOOK, mat};

const POOL: Mat = mat("tunnel-lamp-pool");
const LAMP: Mat = mat("tunnel-lamp");
/// The material of a wall lamp that stays a bright dot however far it is.
pub fn far_lamp(b: &Batch) -> Mat {
    if WEB_LOOK {
        return Mat::LAMP;
    }
    if !b.kit.has(LAMP) {
        let lamp = (*b.kit.material(Mat::LAMP)).clone().with_program(Program("seoul-tunnel-lamp"), vec![]);
        b.kit.set("tunnel-lamp", lamp);
    }
    LAMP
}
/// The first lamp stands this far behind each multiple of the pitch.
const FIRST: f64 = 1.25;
/// Heights over and under the lamp at which the skin has a vertex.
const STEPS: [f64; 8] = [-2.1, -1.5, -1., -0.55, -0.15, 0.25, 0.7, 1.2];

/// How far the lining lies from the middle at height `y` on the side `s`.
pub fn reach(profile: &[ProfilePoint], s: f64, y: f64) -> f64 {
    let mut far = 0.;
    for pair in profile.windows(2) {
        let ([a, b, _], [u, v, _]) = (pair[0], pair[1]);
        if js::min(b, v) > y || js::max(b, v) < y || b == v {
            continue;
        }
        far = js::max(far, s * (a + (u - a) * (y - b) / (v - b)));
    }
    far
}

/// `lamp` is the height of the lamps and `sides` the walls that carry them, for
/// the lining `profile` swept with `shift` and `stretch`.
#[allow(clippy::too_many_arguments)]
pub fn lamp_pools(
    b: &Batch, a: f64, z: f64, profile: &[ProfilePoint], lamp: f64, pitch: f64, sides: &[f64], shift: &dyn Fn(f64) -> f64, stretch: &dyn Fn(f64) -> f64,
) {
    if WEB_LOOK {
        return;
    }
    if !b.kit.has(POOL) {
        let map = b.kit.material(Mat::LINER).map.clone();
        let skin = Material { map, transparent: true, depth_write: false, blending: Blending::Additive, ..Material::basic() };
        b.kit.set("tunnel-lamp-pool", skin);
    }
    let along = |d: f64, _: f64, _: f64| {
        let off = (d - FIRST) - js::round((d - FIRST) / pitch) * pitch;
        // Half of the tube's length, then the falloff.
        let past = js::max(0., js::abs(off) - 0.5) / 1.5;
        js::exp(-past * past)
    };
    for &s in sides {
        let strip: Vec<_> = STEPS
            .iter()
            .map(|h| {
                let fade = h / if *h < 0. { 1.05 } else { 0.55 };
                P3(s * (reach(profile, s, lamp + h) - 0.03), lamp + h, js::exp(-fade * fade))
            })
            .collect();
        let o = Sweep { shift: Some(shift), stretch: Some(stretch), lum: Some(&along), ..Sweep::default() };
        b.sweep_with(POOL, a, z, &strip, 0x7f898e, 4.8, 0.75, o);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_skin_follows_the_lining() {
        let room = [P3(-4., -0.4, 1.), P3(-4., 5., 1.), P3(4., 5., 1.), P3(4., -0.4, 1.)];
        assert_eq!(reach(&room, 1., 2.8), 4.);
        assert_eq!(reach(&room, -1., 2.8), 4.);
        let lean = [P3(-3., 0., 1.), P3(-2., 4., 1.), P3(2., 4., 1.), P3(3., 0., 1.)];
        assert_eq!(reach(&lean, -1., 2.), 2.5);
    }
}
