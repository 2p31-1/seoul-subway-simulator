//! Ground and crossarm hardware at the six identified roadside supports.
//! The host in powerlines.rs owns the pole, conductors, crossarm, brackets,
//! porcelain cores, two pots or telecom cabinet. Add only relief here.
use super::{Frame, Lod, cable, drum};
use crate::js;

const STEEL: u32 = 0x7d817d;
const DULL: u32 = 0x535650;
const LEAD: u32 = 0x282928;
const PORCELAIN: u32 = 0x594b3f;
const H: f64 = 11.7; // All six hosts are type 0, height field 117 dm.

/// KfG, DRWXtPhUCZU at 321 and 345 s. Both are inferred road supports
/// beside the right window. Actual pole identity and rating are unknown.
pub(super) fn pot_site(x: f64, z: f64) -> bool {
    matches!((x, z), (8419.4, -3585.4) | (8599., -3451.4))
}

pub(super) fn fittings(f: &Frame<'_>, seed: u32, lod: Lod, pots: bool) {
    // The caller's yaw faces the original plate, whose outward side flips
    // with the parity of the site seed. Enclosures and phases do not flip.
    steps(f, lod);
    let arm = Frame::new(f.batch, f.p, f.yaw + if seed & 1 == 0 { js::PI } else { 0. });
    insulators(&arm, lod);
    if seed % 4 == 1 {
        telecom(&arm, lod);
    }
    if pots && seed % 5 == 1 {
        for side in [-1., 1.] {
            let at = arm.at(0., H * 0.749, 0.485 * side);
            pot(&Frame::new(f.batch, at, arm.yaw), lod, side);
        }
    }
}

// Seoul archive 07I01207Da80000, Singil O2w-twbAeRQ 600–615 s.
// M16 × 150 catalogue step bolt. Exposed length and spacing estimated.
pub(super) fn steps(f: &Frame<'_>, lod: Lod) {
    if lod == Lod::Mid {
        return;
    }
    for i in 0..12 {
        let y = 2.97 + i as f64 * 0.44;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let r = 0.198 - 0.086 * ((y / H + 0.08) / 1.08);
        f.block(side * (r + 0.052), y, 0., 0.15, 0.016, 0.016, STEEL);
        f.block(side * (r + 0.127), y, 0., 0.012, 0.033, 0.031, DULL);
        f.block(side * (r - 0.005), y, 0., 0.027, 0.044, 0.037, 0x78766b);
    }
    // Embossed edges, screws and short abstract bars, no real pole number.
    for s in [-1., 1.] {
        // The decagon's apothem clears all nine sides of the tapered pole.
        drum(f, 0., 2.55 + 0.122 * s, 0., 0.372, 0.021, STEEL);
        f.block(0.103, 2.55 + 0.122 * s, 0.142, 0.04, 0.03, 0.028, DULL);
        f.face(0.067 * s, 2.43, 0.198, 0.011, 0.011, DULL);
    }
    for (i, width) in [0.105, 0.079, 0.094].into_iter().enumerate() {
        f.face(0., 2.567 - 0.028 * i as f64, 0.198, width, 0.009, 0x4b504f);
    }
}

pub(super) fn insulators(f: &Frame<'_>, lod: Lod) {
    for z in [-1., -0.25, 1.] {
        drum(f, 0., H * 0.975 - 0.048, z, 0.196, 0.029, PORCELAIN);
        if lod == Lod::Near {
            for h in [0.001, 0.052] {
                drum(f, 0., H * 0.975 + h, z, 0.179, 0.022, 0x74624d);
            }
            f.block(0., H * 0.96 - 0.059, z, 0.125, 0.033, 0.119, DULL);
            f.block(0., H * 0.992, z, 0.071, 0.078, 0.076, STEEL);
        }
    }
    if lod == Lod::Near {
        for s in [-1., 1.] {
            f.block(0.064 * s, H * 0.96, 0., 0.019, 0.162, 0.36, STEEL);
            for z in [-0.15, 0.15] {
                f.block(0.078 * s, H * 0.96, z, 0.019, 0.034, 0.035, DULL);
            }
        }
    }
}

// One existing 554 × 798 mm body. The cap reaches the existing bushing.
// Reference range: amcore.co.kr, pole_transformer.asp, 33/50 kVA outline.
pub(super) fn pot(f: &Frame<'_>, lod: Lod, side: f64) {
    drum(f, 0., 0.403, 0., 0.594, 0.038, 0x91978e);
    if lod == Lod::Mid {
        return;
    }
    drum(f, 0., 0.452, 0., 0.115, 0.074, STEEL);
    for y in [0.52, 0.58, 0.64] {
        drum(f, 0., y, 0., 0.151, 0.023, PORCELAIN);
    }
    for s in [-1., 1.] {
        f.block(s * 0.28, 0.366, 0., 0.04, 0.137, 0.039, STEEL);
        f.block(s * 0.28, 0.436, 0., 0.026, 0.025, 0.036, 0x574e3e);
    }
    let z = 0.17 * side;
    drum(f, 0.103, 0.463, z, 0.069, 0.093, PORCELAIN);
    cable(
        f,
        &[
            [0.103, 0.505, z],
            [0.225, 0.565, z],
            [0.336, 0.44, z],
            [0.345, -0.162, z],
            [0.299, -0.464, 0.11 * side],
            [0.157, -0.601, -0.079 * side],
            [0., -0.661, -0.485 * side],
        ],
        0.022,
        LEAD,
    );
    for y in [-0.348, 0.257] {
        f.block(0.267, y, z, 0.154, 0.033, 0.025, DULL);
    }
}

pub(super) fn telecom(f: &Frame<'_>, lod: Lod) {
    let y = H * 0.533;
    f.block(0., y, 0.406, 0.334, 0.392, 0.018, 0x949b92);
    if lod == Lod::Mid {
        return;
    }
    f.block(0., y, 0.417, 0.315, 0.371, 0.01, 0xc8ccc2);
    for s in [-1., 1.] {
        f.block(-0.154, y + s * 0.118, 0.425, 0.02, 0.055, 0.023, STEEL);
    }
    f.block(0.118, y, 0.429, 0.027, 0.077, 0.022, DULL);
    for i in 0..4 {
        f.face(-0.045, y - 0.07 - 0.02 * i as f64, 0.424, 0.121, 0.009, STEEL);
    }
    // The old loop has radius 304 mm. Bind a second turn behind it.
    let center = 0.552 * H;
    let mut ring = [[0.; 3]; 17];
    for (i, p) in ring.iter_mut().enumerate() {
        let (s, c) = js::sin_cos(i as f64 * js::PI / 8.);
        *p = [0.42 + 0.302 * s, center + 0.302 * c, 0.284];
    }
    cable(f, &ring, 0.022, LEAD);
    for x in [0.118, 0.722] {
        f.block(x, center, 0.304, 0.039, 0.052, 0.08, 0x797b71);
    }
    cable(
        f,
        &[
            [0.42, center - 0.302, 0.284],
            [0.39, y - 0.31, 0.258],
            [0.327, y - 0.383, 0.249],
            [0.217, y - 0.382, 0.27],
            [0.13, y - 0.21, 0.287],
        ],
        0.023,
        LEAD,
    );
}
