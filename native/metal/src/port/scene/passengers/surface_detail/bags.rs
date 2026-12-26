//! Rest-space contrast for the dyed cloth of worn bags. The original
//! vertices of wardrobe::bag start with complete wrapped surfaces.
//! Hardware, handles and webbing follow them, even when dyed alike.
use super::super::wardrobe::{BACKPACKS, BARE, PADDED};
use super::*;

const RINGS: usize = 40;
const AROUND: usize = 60;
const SHELL: usize = RINGS * AROUND;

fn fade(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// The two tapes in wardrobe::bag, folded about the outward centre.
// Horizontal units are columns of the 60-point ring, heights fractions
// of the panel. The estimated soft shadow extends just beyond the tape.
const MAIN: [[f32; 2]; 7] = [
    [0., 0.945],
    [5.4, 0.94],
    [9.6, 0.915],
    [12., 0.85],
    [13.2, 0.74],
    [14.1, 0.60],
    [15., 0.44],
];
const POCKET: [[f32; 2]; 4] = [[0., 0.85], [6., 0.84], [9.6, 0.80], [11.4, 0.70]];

fn tape(path: &[[f32; 2]], col: f32, t: f32, pitch: f32, height: f32, radius: f32) -> f32 {
    let mut nearest = radius * radius;
    for segment in path.windows(2) {
        let [x, y] = segment[0];
        let dx = (segment[1][0] - x) * pitch;
        let dy = (segment[1][1] - y) * height;
        let u = (col - x) * pitch;
        let v = (t - y) * height;
        let k = ((u * dx + v * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
        let (u, v) = (u - k * dx, v - k * dy);
        nearest = nearest.min(u * u + v * v);
    }
    1. - fade(0., radius * radius, nearest)
}

// The rows of wardrobe::leaning bunch up near both ends. Check the
// actual height against that profile, allowing for cloth sag. Neither
// the old nor the new shoulder straps have this surface parameterisation.
fn on_panel(p: Point, bottom: f32, height: f32) -> Option<f32> {
    let row = (p.index % SHELL) / AROUND;
    let t = (p.pos[1] - bottom) / height;
    let expected = fade(0., (RINGS - 1) as f32, row as f32);
    ((0.005..0.995).contains(&t) && (expected - t).abs() < 0.03).then_some(t)
}

fn pack(p: Point, height: f32) -> f32 {
    let [x, _, z] = p.pos;
    if p.bones[0] != rig::CHEST || x.abs() > 0.18 || !(-0.35..-0.06).contains(&z) {
        return 1.;
    }
    let col = (p.index % AROUND).abs_diff(AROUND / 2) as f32;
    let panel = p.index / SHELL;
    let (bottom, h) = match panel {
        0 => (0.985, height),
        1 => (1.010, height * 0.48),
        2 if x < -0.09 => (0.992, height * 0.36),
        3 if x > 0.09 => (0.992, height * 0.36),
        _ => return 1.,
    };
    let Some(t) = on_panel(p, bottom, h) else { return 1. };
    let side = p.n[0].abs().min(1.);
    match panel {
        0 => {
            let zip = if col <= 17. && t > 0.37 {
                tape(&MAIN, col, t, 0.014, h, 0.020)
            } else {
                0.
            };
            // The small front compartment stands proud of the shell.
            let under = fade(0.03, 0.11, t) * (1. - fade(0.46, 0.57, t)) * (-p.n[2]).clamp(0., 1.);
            1.02 - 0.082 * side - 0.15 * zip - 0.10 * under
        }
        1 => {
            let zip = if col <= 14. && t > 0.59 {
                tape(&POCKET, col, t, 0.010, h, 0.016)
            } else {
                0.
            };
            1.065 - 0.11 * side - 0.18 * zip - 0.10 * (1. - fade(0.03, 0.16, t))
        }
        // Darker bottle sleeves start at 62% in the source mesh.
        // A narrow turned edge takes the light above their side panel.
        _ => 0.94 + 0.12 * fade(0.82, 0.94, t) - 0.045 * (1. - side),
    }
}

fn satchel(p: Point) -> f32 {
    let [x, y, z] = p.pos;
    if !(-0.30..0.06).contains(&x) || !(0.01..0.28).contains(&z) {
        return 1.;
    }
    // The flap lies on the local +Z side before the bag turns onto
    // the hip. Use ring distance so the shadow turns with it.
    let col = (p.index % AROUND).abs_diff(AROUND / 2) as f32;
    let front = fade(13., 20., col);
    match p.index / SHELL {
        0 if on_panel(p, 0.865, 0.165).is_some() => {
            let under = 1. - fade(0.003, 0.018, (y - 0.925).abs());
            0.99 - 0.17 * front * under
        }
        1 if on_panel(p, 0.925, 0.108).is_some() => {
            let turn = 1. - fade(0.003, 0.012, y - 0.925);
            0.975 + front * (0.095 - 0.14 * turn)
        }
        _ => 1.,
    }
}

fn canvas(p: Point) -> f32 {
    // wardrobe::hanging closes the foot in row 0 and turns the mouth
    // inside at row 41. Leave both and the separate handles intact.
    let row = p.index / 72;
    let [x, y, z] = p.pos;
    if !(1..=40).contains(&row) || !(0.18..0.35).contains(&x) || !(0.79..1.11).contains(&y) || (z + 0.0225).abs() > 0.17 {
        return 1.;
    }
    // The side folds meet at columns 0 and 36. Deepen existing creases
    // and pick up the turned lip above the sewn hem without flattening it.
    let col = p.index % 36;
    let folded = 1. - fade(0., 2.5, col.min(36 - col) as f32);
    let crease = (0.98 - p.rgb[0]).clamp(0., 0.4);
    let lip = fade(37., 40., row as f32);
    1.025 - 0.105 * folded - 0.18 * crease + 0.043 * lip
}

pub(super) fn tone(i: usize, p: Point) -> [f32; 3] {
    // All lap variants, including the small bag laid flat while typing,
    // have their own mesh starting at BARE. A shared dye is not enough
    // to identify cloth. Keep coloured hardware and mixed grips intact.
    let [r, g, b] = p.rgb;
    if i >= BARE || p.zone != Zone::Bag as usize || p.weights != [1., 0., 0.] || !(0.24..1.25).contains(&g) || r != g || b != g {
        return [1.; 3];
    }
    let id = i % PADDED;
    let gain = if id < BACKPACKS {
        pack(p, [0.43, 0.45, 0.40][id])
    } else if p.bones[0] != rig::PELVIS {
        1.
    } else if id == BACKPACKS {
        satchel(p)
    } else {
        canvas(p)
    };
    [gain; 3]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloth(index: usize, pos: [f32; 3], bone: usize) -> Point {
        Point {
            index,
            pos,
            n: [0., 0., -1.],
            rgb: [0.9; 3],
            weights: [1., 0., 0.],
            bones: [bone, 0, 0],
            zone: Zone::Bag as usize,
            ..Point::default()
        }
    }

    #[test]
    fn bag_tape_shadows_and_turned_edges_follow_the_cloth() {
        let back = cloth(33 * AROUND + 30, [0., 0.985 + 0.43 * 0.945, -0.246], rig::CHEST);
        let face = cloth(20 * AROUND + 30 + SHELL, [0., 1.116, -0.278], rig::CHEST);
        let flap = cloth(16 * AROUND, [-0.135, 0.925, 0.161], rig::PELVIS);
        let fold = cloth(20 * 72, [0.262, 0.94, 0.134], rig::PELVIS);
        for layer in 0..BARE / PADDED {
            let i = layer * PADDED;
            assert!(tone(i, back)[0] < 0.9);
            assert!(tone(i, face)[0] > 1.);
            assert!(tone(i + 3, flap)[0] < 0.9);
            assert!(
                tone(i + 4, fold)[0]
                    < tone(
                        i + 4,
                        Point {
                            index: fold.index + 18,
                            ..fold
                        }
                    )[0]
            );
        }
    }

    #[test]
    fn bag_hardware_webbing_and_lap_variants_are_unchanged() {
        let p = cloth(20 * AROUND + 30 + SHELL, [0., 1.116, -0.278], rig::CHEST);
        assert_ne!(tone(0, p), [1.; 3]);
        for q in [
            Point {
                zone: Zone::Fixed as usize,
                ..p
            },
            Point {
                weights: [0.95, 0.05, 0.],
                ..p
            },
            Point {
                rgb: [0.90, 0.90, 0.87],
                ..p
            },
            Point {
                index: 4 * SHELL + p.index,
                ..p
            },
            Point {
                pos: [0., 1.409, -0.172],
                ..p
            },
        ] {
            assert_eq!(tone(0, q), [1.; 3]);
        }
        for i in BARE..BARE + PADDED {
            assert_eq!(tone(i, p), [1.; 3]);
        }
        let hip = cloth(2 * SHELL + 16 * AROUND, [-0.135, 0.925, 0.161], rig::PELVIS);
        assert_eq!(tone(3, hip), [1.; 3]);
        let handle = cloth(42 * 72, [0.262, 1.075, -0.085], rig::PELVIS);
        assert_eq!(tone(4, handle), [1.; 3]);
    }

    #[test]
    fn bag_rack_copy_preserves_every_vertex_after_the_panels() {
        for (i, end) in [(0, 4 * SHELL), (3, 2 * SHELL), (4, 42 * 72)] {
            let piece = Piece::Bag(i);
            let source = piece.whole();
            assert!(source.vertices.len() > end);
            let mut copy = source.vertices.clone();
            super::super::apply(piece.index(), &source, &mut copy);
            let mut changed = 0;
            for (j, (a, b)) in source.vertices.iter().zip(&copy).enumerate() {
                assert_eq!(a.position, b.position);
                assert_eq!(a.normal, b.normal);
                if a.color != b.color {
                    assert!(j < end, "bag {i} reached a strap or hardware at vertex {j}");
                    let scale = b.color[0] / a.color[0];
                    assert!((0.67..=1.08).contains(&scale));
                    assert_eq!(b.color, [b.color[0]; 3]);
                    changed += 1;
                }
            }
            assert!(changed > end / 2, "bag {i} lost its cloth surface");
        }
    }
}
