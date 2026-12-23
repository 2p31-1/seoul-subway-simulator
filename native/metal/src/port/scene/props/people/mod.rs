//! Additional forms built into the shared rider mesh. Dimensions are visual
//! estimates in metres. Only silhouettes, garments and posture were studied.
//! Wikimedia Commons references, not input textures:
//! 20250906_9호선_고속터미널역_승강장.jpg (sleeves, phone grip, earphones, bags)
//! 20260707_수인분당선_수원역_승강장.jpg (walking, shirt hems, compact backpacks)
//! 20201017_수인분당선_청량리역_승강장.jpg (resting on a bench, shoes).

use super::{Figure, Point, Sample, TAU};
use seoul_math::{cos, sin};

mod face;
mod tailoring;
pub(super) use face::{ear, fringe, lower_lid};
pub(super) use tailoring::{backpack, closure, sleeves, trainers};

/// A relaxed palm tapers at the wrist and broadens at the knuckles. Keep
/// the number of sections fixed in every pose for the seated morph.
pub(super) fn hand(parts: &mut Figure, skin: u32, wrist: Point, s: f64, grip: bool, resting: bool) {
    let [x, y, z] = wrist;
    let palm = if grip {
        [x, y + 0.028, z + 0.006]
    } else if resting {
        [x, y - 0.006, z + 0.058]
    } else {
        [x, y - 0.06, z + 0.018]
    };
    let [px, py, pz] = palm;
    parts.limb(skin, wrist, palm, 0.022, 0.02);
    let (width, height, depth) = if grip {
        (0.034, 0.076, 0.042)
    } else if resting {
        (0.071, 0.033, 0.079)
    } else {
        (0.036, 0.079, 0.072)
    };
    parts.oval(skin, palm, width, height, depth, if resting && !grip { 0.08 } else { -0.12 });
    // Index through little finger, two phalange segments plus the fingertip.
    for (i, len) in [0.055, 0.061, 0.056, 0.043].into_iter().enumerate() {
        let across = (1.5 - i as f64) * 0.016;
        let (base, joint, tip) = if grip {
            // Hold the sides of a tilted phone. Fingertips curl across the back.
            let d = pz + 0.014 + across * 0.48;
            (
                [px, py + across, pz + across * 0.3],
                [px - s * len * 0.35, py + across, d],
                [px - s * len * 0.85, py + across - 0.006, d - 0.002],
            )
        } else if resting {
            let a = px - s * across;
            (
                [a, py, pz + 0.019],
                [a, py - 0.003, pz + 0.019 + len * 0.52],
                [a + s * 0.002, py - 0.017, pz + 0.016 + len],
            )
        } else {
            let d = pz + across;
            (
                [px, py - 0.019, d],
                [px - s * 0.006, py - 0.019 - len * 0.52, d + 0.004],
                [px - s * 0.023, py - 0.015 - len, d + 0.003],
            )
        };
        parts.limb(skin, base, joint, 0.0086, 0.0076);
        parts.limb(skin, joint, tip, 0.0076, 0.0062);
        parts.oval(skin, tip, 0.0125, 0.0125, 0.0125, 0.);
    }
    let thumb = if grip {
        [px - s * 0.033, py + 0.027, pz - 0.014]
    } else if resting {
        [px - s * 0.04, py, pz + 0.034]
    } else {
        [px - s * 0.017, py - 0.011, pz + 0.047]
    };
    parts.limb(skin, palm, thumb, 0.015, 0.009);
    parts.oval(skin, thumb, 0.018, 0.018, 0.018, 0.);
}
