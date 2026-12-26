//! Finish the existing shoe panels before posing. The shoe dye and
//! roughness still come from the wardrobe. Only the contrast between
//! materials and the recessed parts of the sewn panels changes.
use super::*;

fn fade(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// In wardrobe::shoe the toes point out by 0.09 radians. Undo that yaw
// around the rest ankle so the same masks fit both feet, even when seated.
fn local(side: usize, x: f32, z: f32) -> [f32; 2] {
    let ankle = rig::REST[rig::leg(side, rig::FOOT)][0] as f32;
    let dx = if side == 0 { x - ankle } else { ankle - x };
    let (s, c) = (0.08987855, 0.9959527);
    [dx * c - z * s, dx * s + z * c]
}

fn upper(i: usize, z: f32, y: f32, up: f32, g: f32) -> f32 {
    // The bottom of the upper starts at 26 mm and follows the spring
    // of the toe. Avoid a horizontal dark stripe across the raised toe.
    let spring = 0.0045 * fade(0.45, 1., (z - 0.050) / 0.1255);
    let welt = 1. - fade(0.026, 0.041, y - spring);
    // Edges of the overlays are folded down and baked at 62 percent.
    // Use that existing distinction instead of tracing new seams.
    let seam = 1. - fade(0.62, 0.68, g);
    let heel = 1. - fade(-0.030, 0.002, z);
    let toe = fade(0.105, 0.14, z) * up;
    match i {
        1..=3 => 0.965 - 0.155 * welt - 0.08 * seam - 0.035 * heel + 0.025 * toe,
        4 => {
            // The loafer has a raised apron and an instep strap, no laces.
            let strap = fade(0.049, 0.056, z) * (1. - fade(0.074, 0.081, z)) * up;
            0.99 - 0.125 * welt - 0.11 * seam - 0.03 * heel + 0.055 * toe + 0.06 * strap
        }
        _ => 1. - 0.115 * welt - 0.105 * seam - 0.025 * heel + 0.065 * toe,
    }
}

fn fixed(i: usize, [x, z]: [f32; 2], y: f32, ny: f32, g: f32) -> f32 {
    let trainer = matches!(i, 1..=3);
    if y <= 0.035 {
        // Linear green is 0.039–0.065 in the dark running sole,
        // 0.370–0.672 in its foam and 0.0066–0.0165 in the leather sole.
        // Side-facing edges stand out from the underside and the turned lip.
        let side = 1. - ny.abs();
        if trainer && (0.035..0.075).contains(&g) {
            return 0.81 + 0.11 * side;
        }
        if trainer && (0.35..0.70).contains(&g) {
            return 0.99 + 0.08 * side - 0.13 * (1. - fade(0.40, 0.56, g));
        }
        if !trainer && (0.006..0.018).contains(&g) {
            return 0.80 + 0.11 * side + 0.15 * fade(0.011, 0.016, g);
        }
    }
    // Only the short spans on the tongue. The outer two rows of each
    // lace already turn down into the upper and are baked darker.
    if i != 4 && (0.055..0.112).contains(&y) && (0.037..0.120).contains(&z) && x.abs() < 0.030 {
        if trainer && (0.44..0.77).contains(&g) {
            return 0.84 + 0.24 * fade(0.46, 0.74, g);
        }
        if !trainer && (0.005..0.010).contains(&g) {
            return 0.82 + 0.26 * fade(0.0056, 0.009, g);
        }
    }
    1.
}

pub(super) fn tone(i: usize, p: Point) -> [f32; 3] {
    let [x, y, z] = p.pos;
    if i >= 6 || !(0.0..=0.112).contains(&y) {
        return [1.; 3];
    }
    let side = usize::from(x < 0.);
    let [across, along] = local(side, x, z);
    let ny = p.n[1].clamp(-1., 1.);
    let g = p.rgb[1];
    let gain = if p.zone == Zone::Shoes as usize {
        upper(i, along, y, ny.max(0.), g)
    } else if p.zone == Zone::Fixed as usize {
        // The stocking and socks are also Fixed and can share a lace
        // colour. Grip::Shank gives them no ankle or toe weight.
        let foot = rig::leg(side, rig::FOOT);
        let toes = rig::leg(side, rig::TOES);
        if !(0_usize..3).any(|j| p.weights[j] > 0.4 && (p.bones[j] == foot || p.bones[j] == toes)) {
            return [1.; 3];
        }
        fixed(i, [across, along], y, ny, g)
    } else {
        1.
    };
    [gain; 3]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(zone: Zone, y: f32, g: f32) -> Point {
        Point {
            pos: [0.100, y, 0.07],
            n: [1., 0., 0.],
            rgb: [g; 3],
            zone: zone as usize,
            bones: [rig::leg(0, rig::FOOT), 0, 0],
            weights: [1., 0., 0.],
            ..Point::default()
        }
    }

    #[test]
    fn contrasting_materials_survive_the_join_on_both_feet() {
        let rubber = sample(Zone::Fixed, 0.006, 0.0648);
        let foam = sample(Zone::Fixed, 0.006, 0.484);
        let raised = sample(Zone::Fixed, 0.024, 0.672);
        assert!(tone(1, rubber)[0] < tone(1, foam)[0]);
        assert!(tone(1, foam)[0] < tone(1, raised)[0]);
        for i in 0..6 {
            let lower = sample(Zone::Shoes, 0.026, 0.86);
            let upper = sample(Zone::Shoes, 0.052, 0.86);
            let seam = Point { rgb: [0.56; 3], ..upper };
            let other = Point {
                pos: [-upper.pos[0], upper.pos[1], upper.pos[2]],
                bones: [rig::leg(1, rig::FOOT), 0, 0],
                ..upper
            };
            assert!(tone(i, lower)[0] < tone(i, upper)[0]);
            assert!(tone(i, seam)[0] < tone(i, upper)[0]);
            assert_eq!(tone(i, upper), tone(i, other));
        }
    }

    #[test]
    fn similar_sock_and_lace_colours_do_not_select_the_sock() {
        let mut p = sample(Zone::Fixed, 0.09, 0.00913);
        assert!(tone(0, p)[0] > 1.);
        assert_eq!(tone(4, p), [1.; 3]); // loafers have no laces
        assert_eq!(tone(6, p), [1.; 3]);
        p.bones[0] = rig::leg(0, rig::SHIN);
        assert_eq!(tone(0, p), [1.; 3]);
        p.rgb = [0.45; 3];
        assert_eq!(tone(1, p), [1.; 3]);
        p.zone = Zone::Bottom as usize;
        assert_eq!(tone(1, p), [1.; 3]);
    }

    #[test]
    fn six_bottom_meshes_keep_shanks_clear_of_the_footwear_finish() {
        for i in 0..6 {
            let mesh = Piece::Bottom(i).whole();
            let bones = attribute::<4>(&mesh, "riderBones").unwrap();
            let weights = attribute::<3>(&mesh, "riderWeights").unwrap();
            let mut sole = [0_usize; 2];
            let mut lace = [0_usize; 2];
            let mut upper = [0_usize; 2];
            for (index, v) in mesh.vertices.iter().enumerate() {
                let [a, b, c, zone] = bones[index];
                let p = Point {
                    index,
                    pos: v.position,
                    n: v.normal,
                    rgb: v.color,
                    bones: [a, b, c].map(|id| id as usize),
                    weights: weights[index],
                    zone: zone as usize,
                    ..Point::default()
                };
                let scale = tone(i, p);
                assert!(scale.into_iter().all(|s| (0.65..=1.30).contains(&s)));
                if scale == [1.; 3] {
                    continue;
                }
                let side = usize::from(p.pos[0] < 0.);
                if p.zone == Zone::Shoes as usize {
                    upper[side] += 1;
                } else {
                    assert_eq!(p.zone, Zone::Fixed as usize);
                    let grip: f32 = (0_usize..3)
                        .filter(|&j| [rig::FOOT, rig::TOES].iter().any(|&b| p.bones[j] == rig::leg(side, b)))
                        .map(|j| p.weights[j])
                        .sum();
                    assert!(grip > 0.9);
                    if p.pos[1] <= 0.035 {
                        sole[side] += 1;
                    } else {
                        lace[side] += 1;
                    }
                }
            }
            assert!(upper.into_iter().all(|n| n > 500));
            let trainer = matches!(i, 1..=3);
            // 36 samples on each sole ring; four by seven on each lace.
            let rings = if trainer { 8 } else { 7 };
            let ties = if trainer {
                6
            } else if i == 4 {
                0
            } else {
                4
            };
            assert!(sole.into_iter().all(|n| n >= 6 * 36 && n <= rings * 36));
            assert_eq!(lace, [ties * 4 * 7; 2]);
        }
    }
}
