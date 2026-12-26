//! Broad cloth relief on the rest mesh. `wardrobe::cloth` and `sleeve`
//! already give each fold a height and a neutral grey. Preserve the dye,
//! thread, checks and sheen selected later per passenger in the rider shader.
use super::*;

const PLAIN: [f32; 3] = [1.; 3];
const RING: usize = 40;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn around(distance: f32, radius: f32) -> f32 {
    ease(1. - distance.abs() / radius)
}

// The thresholds below are estimates in metres on the 1.72 m resting
// figure. The top's first surface has 40 vertices per row. Ignore its
// turned hem, the join over the shoulders, and the opening at the front.
fn body(i: usize, p: Point, hem: f32) -> f32 {
    let [x, y, z] = p.pos;
    let side = x.abs();
    let lapel = if matches!(i, 0 | 1 | 4) { 0.54 * (y - 1.10).max(0.) } else { 0. };
    let edge = 1. - ease(z / 0.05) * (1. - ease((side - 0.022 - lapel) / 0.048));
    let panel = edge * ease((y - hem) / 0.082);

    // The part of the side facing into the sleeve receives less ambient
    // light. Fall off towards the waist and round onto the chest and back.
    let overlap = around(z + 0.006, 0.113) * ease((side - 0.067) / 0.100) * ease((y - 0.977) / 0.226);
    if matches!(i, 3 | 9) {
        // The quilting is already raised in the mesh and stitched in the
        // shader. Only deepen the broad compression under the arms.
        return -panel * overlap * if i == 3 { 0.112 } else { 0.128 };
    }

    // Approximate the smooth grey envelope of wardrobe::TRUNK, including
    // the darker flank. The residual follows the actual folds on the mesh.
    let breadth = match i {
        1 => 0.181,
        4 => 0.160,
        8 => 0.173,
        _ => 0.165,
    };
    let across = (side / breadth).min(1.);
    let base = 0.86 + 0.052 * ease((y - 0.80) / 0.12) + 0.088 * ease((y - 1.08) / 0.14);
    let relief = p.rgb[1] - base * (1. - 0.20 * across * across);
    let slack = match i {
        // A long wool coat falls in vertical folds below the hips.
        1 => 0.39 * around(y - 1.032, 0.147) + 0.58 * ease((0.951 - y) / 0.18),
        // A nylon blouson gathers immediately above the waistband.
        8 => 0.64 * around(y - 0.976, 0.112),
        // Cloth pulls diagonally from the waist towards the armhole.
        _ => 0.52 * around(y - 1.021 - 0.43 * (side - 0.09), 0.146),
    };
    panel * (relief * slack - overlap * 0.084)
}

fn sleeve(i: usize, p: Point) -> f32 {
    let [x, y, _] = p.pos;
    let side = usize::from(x < 0.);
    let bone = p.bones[0];
    // In the rest pose the sleeves below the shoulder are carried by
    // the upper arm or forearm. Exclude the facings, pockets and cuffs.
    if y <= 0.937 || x.abs() < 0.118 || (bone != rig::arm(side, rig::UPPER) && bone != rig::arm(side, rig::FORE)) {
        return 0.;
    }
    let elbow = rig::REST[rig::arm(side, rig::FORE)][1] as f32;
    let inner = ease((-p.n[0] * x.signum() - 0.05) / 0.87);
    let pit = inner * ease((y - elbow + 0.036) / 0.157);
    let bend = around(y - elbow, 0.106) * ease((p.n[2] + 0.24) / 1.12);
    let compression = match i {
        3 | 9 => -0.102 * pit - 0.040 * bend,
        // The inner elbow of the wool and nylon sleeves already creases
        // in the tube. Keep the exposed outside of the arm unchanged.
        _ => {
            let gain = if i == 8 { 0.51 } else { 0.39 };
            let base = 0.93 * (1. - 0.12 * inner);
            bend * (gain * (p.rgb[1] - base) - 0.032) - 0.083 * pit
        }
    };
    ease((y - 0.937) / 0.065) * ease((x.abs() - 0.118) / 0.030) * compression
}

pub(super) fn tone(i: usize, p: Point) -> [f32; 3] {
    // The ribbed band of the blouson ends 50 mm above the actual hem.
    let (rows, hem) = match i {
        0 => (44, 0.815),
        1 => (44, 0.560),
        3 => (72, 0.880),
        4 => (44, 0.760),
        8 => (44, 0.930),
        9 => (72, 0.530),
        _ => return PLAIN,
    };
    let y = p.pos[1];
    if p.zone != Zone::Outer as usize || p.mark.is_some() || p.index < 2 * RING || !(hem..1.265).contains(&y) {
        return PLAIN;
    }
    let change = if p.index < rows * RING { body(i, p, hem) } else { sleeve(i, p) };
    if !change.is_finite() {
        return PLAIN;
    }
    // Fade before Armhole::join starts mixing the sleeve and torso.
    let ratio = 1. + change * ease((1.265 - y) / 0.058);
    [ratio.clamp(0.860, 1.064); 3]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(pos: [f32; 3]) -> Point {
        Point {
            pos,
            index: 28 * RING,
            rgb: [0.91; 3],
            zone: Zone::Outer as usize,
            ..Point::default()
        }
    }

    #[test]
    fn closure_collar_turned_hem_and_other_knits_keep_their_colour() {
        let side = panel([0.18, 1.20, -0.006]);
        for i in [2, 5, 6, 7, 10] {
            assert_eq!(tone(i, side), PLAIN);
        }
        for i in [0, 1, 3, 4, 8, 9] {
            assert!(tone(i, side)[0] < 0.94);
            for p in [
                panel([0.012, 1.03, 0.12]),
                panel([0.165, 1.29, -0.012]),
                Point { index: RING + 10, ..side },
                Point {
                    zone: Zone::Inner as usize,
                    ..side
                },
                Point {
                    zone: Zone::Fixed as usize,
                    ..side
                },
                Point { mark: Some([0.; 4]), ..side },
            ] {
                assert_eq!(tone(i, p), PLAIN);
            }
        }
    }

    #[test]
    fn wool_follows_the_fold_but_padded_cloth_keeps_its_existing_rolls() {
        for (i, pos) in [
            (0, [0.11, 1.03, -0.10]),
            (4, [0.11, 1.03, -0.10]),
            (1, [0.1, 0.70, -0.124]),
            (8, [0.108, 0.988, 0.095]),
        ] {
            let p = panel(pos);
            let trough = Point { rgb: [0.70; 3], ..p };
            let ridge = Point { rgb: [0.94; 3], ..p };
            assert!(tone(i, trough)[0] < 1. && tone(i, ridge)[0] > 1.);
            for q in [3, 9] {
                assert_eq!(tone(q, trough), tone(q, ridge));
            }
        }
    }

    #[test]
    fn actual_coats_change_only_the_outer_body_and_inside_of_sleeves() {
        for i in [0, 1, 3, 4, 8, 9] {
            let mesh = Piece::Top(i).whole();
            let bones = attribute::<4>(&mesh, "riderBones").unwrap();
            let weights = attribute::<3>(&mesh, "riderWeights").unwrap();
            let quilted = matches!(i, 3 | 9);
            let body_end = (if quilted { 72 } else { 44 }) * RING;
            let sleeve_len = (if quilted { 64 } else { 40 }) * 20;
            let sleeves = mesh.vertices.len() - 2 * sleeve_len;
            let mut affected = [0; 3];
            for (index, v) in mesh.vertices.iter().enumerate() {
                let p = Point {
                    index,
                    pos: v.position,
                    n: v.normal,
                    rgb: v.color,
                    zone: bones[index][3] as usize,
                    bones: std::array::from_fn(|j| bones[index][j] as usize),
                    weights: weights[index],
                    ..Point::default()
                };
                let ratio = tone(i, p);
                assert_eq!(ratio, [ratio[0]; 3]);
                assert!((0.860..=1.064).contains(&ratio[0]));
                if ratio != PLAIN {
                    assert_eq!(p.zone, Zone::Outer as usize);
                    assert!(p.pos[1] < 1.265 && index >= 2 * RING);
                    assert!(index < body_end || index >= sleeves, "Top({i}) accessory {index}");
                    let part = if index < body_end { 0 } else { 1 + (index - sleeves) / sleeve_len };
                    affected[part] += 1;
                }
            }
            assert!(affected.into_iter().all(|n| n > 0), "Top({i}) {affected:?}");
        }
    }
}
