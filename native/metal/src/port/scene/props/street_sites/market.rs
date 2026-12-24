//! Noryangjin cup rice street, Seoul Landscape Record photos
//! 06L04207Dd70000 (looking back across the lane) and 06L04208Dd30000
//! (single striped bollard and green round cover at a stall end).
//! The exact row, dimensions and fastener pattern are estimates.
use super::super::{Frame, Lod, Mat, UNITS, Vector3, js, v3};

/// One dark flexible post with three amber bands. The foot sits on the
/// paving beside the end of the counter, well short of the circulation lane.
pub(super) fn bollard(f: &Frame<'_>, lod: Lod) -> Vector3 {
    let near = lod == Lod::Near;
    let shaft = if near { &UNITS.pillar } else { &UNITS.tube };
    let cylinder = |y, diameter, height, color: u32| {
        let p = f.at(0., y, 0.);
        f.batch
            .solid(shaft, Mat::BASE, p.x, p.y, p.z, diameter, height, diameter, color, f.yaw);
    };
    cylinder(0.421, 0.131, 0.842, 0x393d43);
    if near {
        cylinder(0.016, 0.206, 0.032, 0x292b2e);
        let collar = f.at(0., 0.048, 0.);
        f.batch.solid(
            &UNITS.hoop,
            Mat::BASE,
            collar.x,
            collar.y,
            collar.z,
            0.155,
            0.038,
            0.155,
            0x474949,
            f.yaw,
        );
        cylinder(0.843, 0.137, 0.021, 0x4c5154);
        for y in [0.634, 0.694, 0.754] {
            let p = f.at(0., y, 0.);
            f.batch
                .solid(&UNITS.hoop, Mat::BASE, p.x, p.y, p.z, 0.134, 0.031, 0.134, 0xf1b524, f.yaw);
        }
    } else {
        cylinder(0.694, 0.134, 0.115, 0xe4ac31);
    }
    v3(0.208, 0.856, 0.208)
}

/// Fitted cast-iron access lid. Raised tread and two lifting slots replace
/// the illegible text and insignia. The original footway remains underneath.
pub(super) fn cover(f: &Frame<'_>, lod: Lod) -> Vector3 {
    if lod == Lod::Near {
        for (y, d, color) in [(-0.004, 0.53, 0x44484a_u32), (-0.002, 0.484, 0x202828), (0., 0.451, 0x476b62)] {
            let p = f.at(0., y, 0.);
            f.batch.solid(&UNITS.pillar, Mat::BASE, p.x, p.y, p.z, d, 0.012, d, color, f.yaw);
        }
        for k in 0..20 {
            let a = f.yaw + k as f64 * js::PI / 10.;
            let face = Frame::new(f.batch, f.p, a);
            face.floor(0., 0.007, 0.195, 0.032, 0.047, 0x273c37);
            face.floor(0., 0.007, 0.116, 0.014, 0.073, 0x618877);
        }
        for x in [-0.148, 0.148] {
            f.floor(x, 0.008, 0., 0.023, 0.052, 0x14221f);
        }
    }
    v3(0.531, 0.019, 0.531)
}
