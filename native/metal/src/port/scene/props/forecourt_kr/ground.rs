//! Finishes beside station exits. The caller keeps the landing, tactile route and
//! connections to the street free. Metres estimated against steps and block courses.
//! +Z is out of the door. Heights are above grade. Pavement skirts turn down
//! 15 mm. Upright objects have deeper foundations for sloping terrain.
use super::*;
use crate::scene::props::form::{self, MATTE};
use crate::scene::props::street_kr::mesh_of;
use crate::scene::props::street_more_kr;
use crate::scene::props::trees_kr::Species;
use crate::scene::street_finish::{SIDEWALK, street_materials};
use crate::scene::{avenue_trees, clipped_leaves, flora};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ground {
    /// Three stones along X.
    Kerb,
    /// Low kerbed bed of uneven shrubs.
    Bed,
    /// Narrow clipped evergreen strip along a wall.
    Hedge,
    /// Young tree with its three leaning stakes and collar, directly in the ground.
    TreeGuard,
    /// Established tree in a square lawn opening with no stakes.
    TreePit,
    /// Running bond with narrow pale edges, long way along Z.
    Brick,
    /// Salmon double line inset in grey-brown paving, long way along Z.
    Twin,
    /// Alternating red and grey runs parallel to Z.
    Band,
    /// Two charcoal arcs crossing the square, convex toward +Z.
    Arcs,
}

use self::Ground::*;

const TOE: f64 = 0.18;
const SKIRT: f64 = 0.015;
const PAVING: f64 = 0.018;

pub(super) fn size(kind: Ground) -> Vector3 {
    match kind {
        Kerb => v3(3., 0.15, 0.18),
        Bed => v3(3., 0.60, 1.20),
        Hedge => v3(3., 0.42, 0.50),
        TreeGuard => v3(2.4, 4.8, 2.4),
        TreePit => v3(3.6, 5.4, 3.6),
        Brick => v3(2., PAVING, 3.),
        Twin => v3(1.2, PAVING, 3.),
        Band => v3(3., PAVING, 3.),
        Arcs => v3(6., PAVING, 4.),
    }
}

pub(super) fn model(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Ground) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let bounds = size(kind);
    match kind {
        Kerb => kerb(&f, seed, lod),
        Bed => bed(&f, seed, lod),
        Hedge => hedge(&f, seed, lod),
        TreeGuard | TreePit => tree(&f, seed, lod, bounds, kind == TreeGuard),
        Brick | Twin | Band | Arcs => return paving(b, p, yaw, seed, lod, kind, [0.; 2]),
    }
    bounds
}

/// Top of one region between two cross sections, in increasing order of X.
/// UVs stay in metres across joints so that a change in colour does not
/// interrupt the block courses. A sheet of SIDEWALK has 16 by 8 blocks.
pub(super) fn paving(b: &Batch, p: Vector3, yaw: f64, _seed: u32, lod: Lod, kind: Ground, rise: [f64; 2]) -> Vector3 {
    street_materials(&b.kit);
    let f = Frame::new(b, p, yaw);
    let bounds = size(kind);
    let (w, d) = (bounds.x / 2., bounds.z / 2.);
    let at = |x: f64, z: f64, y: f64| f.at(x, y + x * rise[0] + z * rise[1], z);
    let skirt = |(x, z), (u, v)| {
        b.quad(Mat::BASE, at(x, z, -SKIRT), at(u, v, -SKIRT), at(u, v, PAVING), at(x, z, PAVING), 0x77746e, 1.);
    };
    let panel = |a: f64, b: f64, left: [f64; 2], right: [f64; 2], stagger: f64, tint| {
        let corners = [(a, left[0]), (a, left[1]), (b, right[1]), (b, right[0])];
        f.batch.quad_uv(
            SIDEWALK,
            corners.map(|(x, z)| {
                let uv = match kind {
                    Brick => [(z + d) / 1.6, (x + w + stagger) / 1.6],
                    Twin => [(x + w) / 1.6, (z + d) / 1.6],
                    Band => [(x + w) / 2., (z + d) / 2.],
                    _ => [(z + d) / 4., (x + w) / 4.],
                };
                (at(x, z, PAVING), uv)
            }),
            tint,
        );
    };
    match kind {
        Brick => {
            // Sinhyeon (#4443, #31302), between the glass stair enclosures.
            // The two edges belong to the strip. No further kerbs here.
            for (a, b) in [(-w, -0.9), (0.9, w)] {
                let z = [-d, d];
                panel(a, b, z, z, 0., 0xe3e0d7);
            }
            for i in 0..30 {
                let z = [i, i + 1].map(|j| f64::from(j) * 0.10 - d);
                let tone = [0xf4a187, 0xe99879, 0xf39b7e][i as usize % 3];
                panel(-0.9, 0.9, z, z, f64::from(i % 2) * 0.10, tone);
            }
        }
        Twin => {
            // Siheung Daeya 1 (#4447, #29473). Three coloured rows on
            // either side of a four-block gap.
            let cuts = [-w, -0.5, -0.2, 0.2, 0.5, w];
            for (i, pair) in cuts.windows(2).enumerate() {
                let tone = [0xe6dccd, 0xffb696, 0xcccfd0, 0xffb696, 0xe6dccd][i];
                panel(pair[0], pair[1], [-d, d], [-d, d], 0., tone);
            }
        }
        Band => {
            // Goksan exit 2 (#52884, Commons Goksan_Station_4.JPG).
            // The red course is about 3.5 times the width of the tactile
            // line alongside it. Leave that line to the existing approach.
            for i in 0..3 {
                let x = |j| f64::from(j) - w;
                let tone = if i == 1 { 0xeb979e } else { 0xe5edf7 };
                panel(x(i), x(i + 1), [-d, d], [-d, d], 0., tone);
            }
        }
        Arcs => {
            // Seonbu exit 4 (#42737, #36728), OSM way 1583864107.
            // The centre of the walk is about 15.4 m behind the panel.
            // Draw only the 0.70 m bands. The open spaces show the host walk.
            let cuts = if lod == Lod::Near { 16 } else { 8 };
            let section = |i| {
                let x = bounds.x * f64::from(i) / f64::from(cuts) - w;
                let z = |r: f64| (r * r - x * x).sqrt() - 15.4;
                (x, [[z(14.15), z(14.85)], [z(15.95), z(16.65)]])
            };
            for i in 0..cuts {
                let (a, left) = section(i);
                let (b, right) = section(i + 1);
                for (l, r) in left.into_iter().zip(right) {
                    panel(a, b, l, r, 0., 0x85888f);
                    skirt((b, r[0]), (a, l[0]));
                    skirt((a, l[1]), (b, r[1]));
                    if i == 0 {
                        skirt((a, l[0]), (a, l[1]));
                    }
                    if i + 1 == cuts {
                        skirt((b, r[1]), (b, r[0]));
                    }
                }
            }
            return bounds;
        }
        _ => unreachable!(),
    }
    // Turn the four thin edges down to the existing surface.
    for pair in [(-w, -d), (-w, d), (w, d), (w, -d), (-w, -d)].windows(2) {
        skirt(pair[0], pair[1]);
    }
    bounds
}

/// Pale granite bordering planting and a roadway (#27271, #44678).
fn kerb(f: &Frame<'_>, seed: u32, lod: Lod) {
    let block = mesh_of("forecourt three granite stones", lod, |m, near| {
        let h = 0.15 + TOE;
        let base = (0.15 - TOE) / 2.;
        if near {
            m.block(MATTE, 0x676561, [0., base - 0.003, 0.], [2.99, h - 0.006, 0.174], 0.);
            for (i, tone) in [0xb4b1aa, 0xbcb8b1, 0xb7b5ad].into_iter().enumerate() {
                m.block(MATTE, tone, [i as f64 - 1., base, 0.], [0.996, h, 0.18], 0.008);
            }
        } else {
            m.block(MATTE, 0xb8b5ae, [0., base, 0.], [3., h, 0.18], 0.);
        }
    });
    block.put(f.batch, f.p, f.yaw + f64::from(seed & 1) * js::PI);
}

/// A stone surround to a low bed (#19328, #52884). Keep the clipped
/// vegetation on the earth, between the ends, even with the winter mesh.
fn bed(f: &Frame<'_>, seed: u32, lod: Lod) {
    const SOIL: f64 = 0.120;
    f.block(0., (SOIL - TOE) * 0.5, 0., 2.76, SOIL + TOE, 0.96, 0x625244);
    for sign in [-1., 1.] {
        f.block(1.44 * sign, (0.154 - TOE) / 2., 0., 0.12, 0.154 + TOE, 0.96, 0xa5a299);
        f.block(0., (0.156 - TOE) / 2., 0.54 * sign, 3., 0.156 + TOE, 0.12, 0xb3aea3);
        if lod == Lod::Near {
            for x in [-0.5, 0.5] {
                f.floor(x, 0.158, 0.54 * sign, 0.009, 0.12, 0x746c5e);
            }
        }
    }
    // Reuse the low plants from the tub, with their original pot removed.
    let plants = street_more_kr::plants(lod);
    let finish = if f.batch.kit.has(clipped_leaves::LEAVES) { clipped_leaves::LEAVES } else { MATTE };
    let [lower, upper] = plants.bounds();
    for (i, x) in [-1.02, -0.34, 0.34, 1.02].into_iter().enumerate() {
        let fraction = [0.78, 1., 0.88, 0.96][(i + seed as usize % 4) % 4];
        let scale = (size(Bed).y - SOIL) * fraction / (upper[1] - lower[1]);
        let p = f.at(x, SOIL - lower[1] * scale, 0.);
        plants.clad_as(f.batch, p, f.yaw + i as f64 * 1.7, finish, scale, 0xf5ffeb);
    }
}

/// Sincheon 4 (#45629, #45631). The narrow hedge sits against the wall
/// without a tall planter, and a line of small mounds breaks up its crown.
fn hedge(f: &Frame<'_>, seed: u32, lod: Lod) {
    f.block(0., (0.065 - TOE) / 2., 0., 3., 0.065 + TOE, 0.50, 0x524439);
    let foliage = mesh_of("forecourt clipped hedge", lod, |m, near| {
        let contour = [(0.167, 0.058), (0.230, 0.19), (0.218, 0.32), (0.130, if near { 0.382 } else { 0.42 })];
        for i in 0..7 {
            let x = (f64::from(i) - 3.) * 0.415;
            let tone = [0x517037, 0x496734, 0x5c753a][i as usize % 3];
            m.oval(MATTE, tone, [x, 0., 0.], &contour, if near { 8 } else { 4 }, 1.);
            if near {
                for j in 0..5 {
                    let a = f64::from(i + 2 * j) * 2.4;
                    let (s, c) = js::sin_cos(a);
                    let bud = [(0.073, 0.307), (0.058, 0.381), (0., 0.42)];
                    m.turned(MATTE, if j % 2 == 0 { 0x657e3c } else { 0x557335 }, [x + 0.132 * c, 0., 0.13 * s], &bud, 4);
                }
            }
        }
    });
    let finish = if f.batch.kit.has(clipped_leaves::NEEDLES) { clipped_leaves::NEEDLES } else { MATTE };
    foliage.clad(f.batch, f.p, f.yaw + f64::from(seed & 1) * js::PI, finish);
    flora::hedge(f.batch, flora::Shrub::Boxwood, f.p, f.yaw, [2.92, 0.42, 0.46], lod != Lod::Near);
}

/// Young trees with timber stakes (#3290, #34278, #27271, #44672).
/// The upright crown is an approximation. Both LODs share the trunk foot,
/// the three contacts with the soil and the collar under the first fork.
fn tree(f: &Frame<'_>, seed: u32, lod: Lod, bounds: Vector3, staked: bool) {
    let b = f.batch;
    let near = lod == Lod::Near;
    let root = if staked { -TOE } else { 0.021 };
    form::finishes(&b.kit);
    let species = if staked { Species::Ginkgo } else { Species::Zelkova };
    let turn = f.yaw + f64::from(seed % 32) * js::PI / 16.;
    let wood = if b.kit.has(avenue_trees::WOOD) { avenue_trees::WOOD } else { MATTE };
    let leaves = if b.kit.has(clipped_leaves::LEAVES) { clipped_leaves::LEAVES } else { MATTE };
    let foot = v3(f.p.x, f.p.y + root, f.p.z);
    avenue_trees::alone(b, species, usize::from(!near), foot, [bounds.x, bounds.y - root, bounds.z], turn, seed as usize);
    if !staked {
        // Goksan exit 1 (#34287, #31314), grass in the square cuts.
        f.block(0., (root - 0.004 - TOE) / 2., 0., 1.2, root - 0.004 + TOE, 1.2, 0x594f3c);
        f.pad(crate::scene::season::turf(b, Mat::BASE), 0., root, 0., 1.2, 1.2, 0x788449);
        for sign in [-1., 1.] {
            f.block(0., (0.03 - TOE) / 2., sign * 0.63, 1.32, 0.03 + TOE, 0.06, 0x837c6c);
            f.block(sign * 0.63, (0.03 - TOE) / 2., 0., 0.06, 0.03 + TOE, 1.2, 0x837c6c);
        }
        if near {
            let tufts = mesh_of("forecourt tree pit grass", lod, |m, _| {
                for i in 0..32 {
                    let (s, c) = js::sin_cos(f64::from(i) * 2.4);
                    let r = 0.16 + 0.39 * f64::from(i) / 31.;
                    let h = 0.04 + 0.017 * f64::from(i % 4);
                    let tint = [0x749047, 0x636e31, 0x88934d][i as usize % 3];
                    m.turned(MATTE, tint, [s * r, root, c * r], &[(0.041, 0.), (0., h)], 4);
                }
            });
            tufts.clad(b, f.p, turn, leaves);
        }
        return;
    }
    // Hide the stakes with the trunk if the user switches off the trees.
    let stakes = mesh_of("forecourt three tree stakes", lod, |m, near| {
        for (i, tint) in [0x756048, 0x867259, 0x665441].into_iter().enumerate() {
            let (s, c) = js::sin_cos(2. * js::PI * i as f64 / 3.);
            // On the bank beside Dalmi the grass slopes under the tripod.
            // The shallowest point of each foot is still >150 mm below p.
            let a = [0.503 * s, -0.167, 0.503 * c];
            let tip = [0.091 * s, 1.414, 0.091 * c];
            m.rod(MATTE, tint, a, tip, 0.031, if near { 8 } else { 4 });
        }
        m.turned(MATTE, 0x43382e, [0.; 3], &[(0.151, 1.299), (0.151, 1.397)], if near { 10 } else { 6 });
        if near {
            for y in [1.306, 1.367] {
                m.turned(MATTE, 0x292822, [0.; 3], &[(0.156, y), (0.156, y + 0.022)], 10);
            }
        }
    });
    stakes.clad(b, f.p, f.yaw, wood);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn beds_and_stakes_keep_their_footprints_and_both_bands_of_paving_follow_the_grade() {
        let fixture = batch();
        let p = v3(-7.8, 3.12, 9.);
        let yaw = 1.27;
        let (s, c) = js::sin_cos(yaw);
        for kind in [Kerb, Bed, Hedge, TreeGuard, TreePit, Brick, Twin, Band, Arcs] {
            let flat = matches!(kind, Brick | Twin | Band | Arcs);
            for lod in [Lod::Near, Lod::Mid] {
                for seed in [0, 17, u32::MAX] {
                    let b = Batch::new(&fixture.course, &fixture.kit, "forecourt ground");
                    let rise = if flat && seed != 0 { [0.06, -0.04] } else { [0.; 2] };
                    let bounds =
                        if seed == 0 || !flat { model(&b, p, yaw, seed, lod, kind) } else { paving(&b, p, yaw, seed, lod, kind, rise) };
                    let foot = if flat { SKIRT } else { TOE };
                    let mut lowest = f64::INFINITY;
                    let mut highest = f64::NEG_INFINITY;
                    let mut feet = [false; 3];
                    let mut count = 0;
                    for draw in b.finish().draws {
                        let Shape::Standard(g) = &draw.shape else { panic!("expected static geometry") };
                        let g = g.whole();
                        let crown = [avenue_trees::LEAVES, avenue_trees::TWIGS].contains(&draw.material) || draw.material == avenue_trees::WOOD && g.triangles() > 200;
                        if !crown {
                            count += g.triangles() * draw.instances.len().max(1);
                        }
                        let mut check = |q: Vector3| {
                            let x = (q.x - p.x) * c - (q.z - p.z) * s;
                            let z = (q.x - p.x) * s + (q.z - p.z) * c;
                            let y = q.y - p.y - rise[0] * x - rise[1] * z;
                            // 나무의 수관은 잎가지마다 조금씩 넘친다. 그 삼각형 수는 `flora.rs`가 본다.
                            if crown {
                                assert!(x.abs() <= bounds.x * 0.75 && z.abs() <= bounds.z * 0.75 && (-TOE - 0.1..=bounds.y * 1.2).contains(&y), "{kind:?}: {x} {y} {z}");
                                return;
                            }
                            assert!(x.abs() <= bounds.x / 2. + 1e-5 && z.abs() <= bounds.z / 2. + 1e-5, "{kind:?}: {x}, {z}");
                            assert!((-foot - 1e-5..=bounds.y + 1e-5).contains(&y), "{kind:?}: {y}");
                            if flat && draw.material == SIDEWALK {
                                assert!((y - PAVING).abs() < 1e-5);
                                if kind == Arcs {
                                    let radius = x.hypot(z + 15.4);
                                    assert!(((radius - 15.4).abs() - 0.90).abs() <= 0.351);
                                }
                            }
                            if kind == TreeGuard && y < -0.1 && x.hypot(z) > 0.3 {
                                assert!(y < -0.15 && x.hypot(z) < 0.55);
                                let leg = if z > 0. {
                                    0
                                } else if x < 0. {
                                    1
                                } else {
                                    2
                                };
                                feet[leg] = true;
                            }
                            lowest = lowest.min(y);
                            highest = highest.max(y);
                        };
                        if draw.instances.is_empty() {
                            for v in &g.vertices {
                                check(v.p());
                            }
                        }
                        for instance in &draw.instances {
                            let matrix = instance.matrix();
                            for v in &g.vertices {
                                check(*v.p().apply_matrix4(matrix));
                            }
                        }
                    }
                    let tree = matches!(kind, TreeGuard | TreePit);
                    // 나무는 모형마다 땅속의 끝이 몇 mm씩 다르다. 묻히는 깊이라 1 cm까지는 본 것으로 친다.
                    assert!((lowest + foot).abs() < if tree { 0.01 } else { 1e-5 } && (tree || (highest - bounds.y).abs() < 1e-5), "{kind:?}: {lowest}..{highest}");
                    if kind == TreeGuard {
                        assert_eq!(feet, [true; 3]);
                    }
                    let budget = if lod == Lod::Near { 1800 } else { 260 };
                    assert!((1..=budget).contains(&count), "{kind:?} {lod:?}: {count}");
                }
            }
        }
    }
}
