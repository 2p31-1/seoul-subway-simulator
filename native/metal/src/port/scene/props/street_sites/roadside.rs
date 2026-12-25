//! Surface fittings for the existing kerb, grates, rail and street trees.
//! Distances in metres. Sizes not provided by the host are visual estimates.
use super::super::{Batch, Frame, Lod, Mat, Matrix4, Quaternion, UNITS, Vector3, add_detail, js, v3};
use super::{on_surface, survey};
use crate::scene::road_network::Road;
use crate::scene::street_trees::Verge;

/// Incheon-bound side at the plaza and the opposite, station-side approach.
/// OSM crossing nodes 436685958 and 11147351241. Match the directed edges,
/// not a radius around the intersection (which includes a different street).
#[derive(PartialEq, Eq, Copy, Clone)]
pub(super) enum Approach {
    Plaza,
    Station,
}
fn approach(x: f64, z: f64) -> Option<Approach> {
    match (x, z) {
        (-7863., 6253.) => Some(Approach::Plaza),
        (-7901., 6311.) => Some(Approach::Station),
        _ => None,
    }
}
pub(super) fn crossing(road: &Road) -> Option<Approach> {
    if road.width != 17. || road.bridge || road.freeway || road.crossing <= 0. {
        return None;
    }
    let which = approach(road.x, road.z)?;
    match (which, road.u, road.v) {
        (Approach::Plaza, -7891., 6270.) | (Approach::Station, -7877., 6291.) => Some(which),
        _ => None,
    }
}

/// The continuous kerb face is 198 mm across, 188 mm above the road.
/// Add stone joints and edge wear only. There is no change to the profile.
pub(super) fn kerb(f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    if lod == Lod::Near {
        let shift = (seed % 9) as f64 * 0.022 - 0.088;
        for x in [-1. + shift, shift, 1. + shift] {
            f.floor(x, 0.002, 0., 0.010, 0.197, 0x787974);
            f.face(x, -0.084, 0.101, 0.010, 0.168, 0x656761);
            f.floor(x + 0.016, 0.002, 0.088, 0.020, 0.021, 0x999992);
            f.face(x + 0.019, -0.008, 0.101, 0.028, 0.016, 0xa7a69f);
        }
        for (i, x) in [-0.86, -0.51, -0.26, 0.30, 0.54, 0.91].into_iter().enumerate() {
            let w = 0.031 + 0.013 * ((seed as usize + i * 3) % 7) as f64;
            f.floor(x + shift, 0.002, 0.092, w, 0.011, 0xd5d1c8);
            f.face(x + shift, -0.030, 0.101, w * 0.35, 0.045, 0xb2afa7);
        }
    }
    v3(2.4, 0.19, 0.205)
}

/// Seat on the dark 205 × 672 mm gutter mark. The existing paint filter
/// rejects stripes shorter than 115 mm, including its 56 mm crossbars.
/// Position, pitch and weathering of the finer steel bars are estimates.
pub(super) fn grate(f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    let iron = if seed & 1 == 0 { 0x616361 } else { 0x6e6861 };
    if lod == Lod::Near {
        for sign in [-1., 1.] {
            f.block(sign * 0.092, 0.003, 0., 0.014, 0.008, 0.668, iron);
            f.block(0., 0.003, sign * 0.325, 0.170, 0.008, 0.018, iron);
            f.floor(sign * 0.092, 0.009, 0.284, 0.007, 0.022, 0x353333);
            f.floor(sign * 0.092, 0.009, -0.284, 0.007, 0.022, 0x353333);
        }
        for i in -2..=2 {
            f.floor(i as f64 * 0.031, 0.004, 0., 0.009, 0.63, 0x717575);
        }
        for i in -7..=7 {
            f.floor(0., 0.006, i as f64 * 0.04, 0.168, 0.008, iron);
        }
    } else {
        for z in [-0.24, -0.079, 0.079, 0.24] {
            f.floor(0., 0.005, z, 0.196, 0.047, iron);
        }
    }
    v3(0.205, 0.012, 0.672)
}

// Shallow cast-concrete gutter and grit at a metal grate, as in
// https://youtu.be/4iArfOvhRs4?t=21 and https://youtu.be/540SyAKXUAQ?t=294.
// Surface wear and joint positions are estimates. Positive X faces traffic.
// Stop 0.95 m either way: the shortest host end clearance is 1.25 m.
pub(super) fn gutter(f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    if lod == Lod::Near {
        for s in [-1., 1.] {
            f.floor(-0.012, 0.001, s * 0.64, 0.184, 0.612, 0x797973);
            f.floor(-0.096, 0.003, s * 0.64, 0.016, 0.612, 0x4a4b45);
            f.floor(0.073, 0.003, s * 0.64, 0.012, 0.612, 0x989790);
            f.floor(-0.012, 0.004, s * 0.932, 0.184, 0.008, 0x545650);
            for j in 0..5 {
                let n = ((seed + j * 13) % 9) as f64;
                f.floor(
                    -0.084 + n * 0.003,
                    0.004,
                    s * (0.36 + 0.087 * j as f64),
                    0.006 + n * 0.002,
                    0.017,
                    0x575349,
                );
            }
        }
    }
    v3(0.19, 0.006, 1.90)
}

pub(crate) fn at_grate(b: &Batch, road: &Road, sign: f64, d: f64, at: &dyn Fn(f64, f64, f64) -> Vector3, rot: Quaternion) {
    if sign < 0. || road.width != 17. || road.bridge || road.freeway {
        return;
    }
    if survey(road.x, road.z).is_none() && crossing(road).is_none() {
        return;
    }
    let centre = at(d, 0.5 * road.width - 0.168, 0.031);
    let pose = *Matrix4::new().compose(centre, rot, v3(1., 1., 1.));
    on_surface(b, pose, |local, lod| {
        let seed = (d * 10.) as u32;
        grate(&Frame::new(local, v3(0., 0., 0.), 0.), seed, lod);
        // The painted grate lies 31 mm above the asphalt. Return to the
        // pavement surface before applying the narrow strips either side.
        gutter(&Frame::new(local, v3(0., -0.026, 0.), 0.), seed, lod);
    });
}

// Sindorim by the hedge, https://youtu.be/540SyAKXUAQ?t=234. Two short
// bays with a rounded shoulder and a lower rail fit the existing lamp gap.
pub(super) fn railing(f: &Frame<'_>, lod: Lod) -> Vector3 {
    let iron = 0x414546;
    for x in [-1.04, 0., 1.04] {
        f.block(x, 0.432, 0., 0.053, 0.864, 0.053, iron);
        if lod == Lod::Near {
            f.block(x, 0.027, 0., 0.116, 0.05, 0.106, 0x393938);
            f.block(x, 0.837, 0., 0.061, 0.032, 0.061, 0x9b9d96);
        }
    }
    for x in [-0.52, 0.52] {
        f.block(x, 0.581, 0., 1.00, 0.025, 0.025, iron);
        if lod == Lod::Mid {
            f.block(x, 0.85, 0., 1.00, 0.033, 0.033, iron);
            continue;
        }
        f.block(x, 0.911, 0., 0.868, 0.037, 0.037, iron);
        for s in [-1., 1.] {
            let point = |u: f64, y| f.at(x + u * s, y, 0.);
            f.batch.rod(Mat::BASE, point(0.428, 0.911), point(0.512, 0.835), 0.018, iron, 0.036);
        }
    }
    v3(2.20, 0.94, 0.12)
}

// Sindorim 288–291 and 318 s. Inclined stakes and a padded trunk collar.
// The existing pit is 0.93 across × 1.13 along the sloping pavement. The
// foot of each stake stays inside it. Keep the actual trunk radius.
pub(super) fn brace(f: &Frame<'_>, radius: f64, grade: f64, lod: Lod) -> Vector3 {
    let h = 1.26;
    for (i, (x, z)) in [(0., 0.465), (-0.366, -0.265), (0.366, -0.265)].into_iter().enumerate() {
        let a = f.at(x, z * grade - 0.018, z);
        let scale = (radius + 0.023) / js::hypot(&[x, z]);
        let tip = f.at(x * scale, h + 0.075, z * scale);
        let tone = [0x766049, 0x896c50, 0x715941][i];
        f.batch
            .rod(Mat::BASE, a, tip, 0.028, tone, if lod == Lod::Near { 0. } else { 0.05 });
    }
    if lod == Lod::Near {
        for (y, height, extra, color) in [
            (h, 0.144, 0.014, 0x514a40),
            (h - 0.023, 0.044, 0.066, 0x373633),
            (h + 0.036, 0.023, 0.059, 0x464845),
        ] {
            let p = f.at(0., y, 0.);
            let size = 2. * (radius + extra);
            let m = *Matrix4::new().make_scale(size, height, size).set_position(p.x, p.y, p.z);
            f.batch.add(&UNITS.hoop, Mat::BASE, &m, color);
        }
    }
    v3(0.85, 1.52, 1.03)
}

pub(crate) fn at_tree(b: &Batch, p: Vector3, verge: &Verge<'_>, radius: f64) {
    tree_stakes(b, p, radius, verge.sign, verge.width, verge.yaw, verge.at);
}

// Read only the geometry of the already accepted tree. The host owns the
// street generator's random stream and its clearance callbacks.
pub(super) fn tree_stakes(b: &Batch, p: Vector3, radius: f64, sign: f64, width: f64, yaw: f64, at: &dyn Fn(f64, f64, f64) -> Vector3) {
    if sign < 0. || width != 17. || radius > 0.18 {
        return;
    }
    let origin = at(0., 0., 0.);
    if approach(origin.x, origin.z).is_none() {
        return;
    }
    let grade = at(1., 0., 0.).y - origin.y;
    add_detail(b, p, "Sindorim tree stakes", |detail, lod| {
        brace(&Frame::new(detail, p, yaw), radius, grade, lod);
    });
}
