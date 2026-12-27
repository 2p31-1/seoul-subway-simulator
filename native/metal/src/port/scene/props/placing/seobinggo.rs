//! Beside the yard at Seobinggo, on the side of the trains for Munsan (59666 and 59674
//! from the window, 19663 from above the platforms): rough bushes in a row between the
//! running track and the refuge track past either end of the platforms, and five plain
//! blue covered wagons on the outermost siding. The wagons are in photographs of two
//! different days, so they stand here at all times. Their number is counted; the
//! metres along the track are estimates to 20 m. Heaps under blue sheets lie beyond
//! that siding (59666 and 59675); how many there are is read, their size is an estimate.
use super::super::form::{Form, MATTE, Made};
use super::clipped::{CLEAR, past, room};
use super::*;
use crate::course::Course;
use crate::scene::geometry::random;
use crate::scene::gyeongwon_yard::gyeongwon_extra;
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::way::gap_at;
use std::sync::{Arc, LazyLock};

/// Metres from the middle of the platforms towards Wangsimni.
const BUSHES: [[f64; 2]; 2] = [[-146., -116.], [130., 160.]];
/// The middle of the first wagon, and from one to the next.
const FIRST: f64 = 112.;
const PITCH: f64 = 14.4;
const WAGONS: usize = 5;
/// The middle of each heap, and its length.
const HEAPS: [[f64; 2]; 8] = [[-162., 6.], [-136., 6.6], [-128., 6.4], [-115., 6.], [196., 6.4], [204., 6.8], [211.5, 6.2], [223., 6.6]];
/// From the outermost siding to the middle of a heap, behind the masts, whose concrete ends
/// 2.97 m from it. The shoulder of the yard falls away there, so the heap reaches down.
const ASIDE: f64 = 3.9;
/// From the bed of the yard to the foot of a heap.
const DOWN: f64 = -2.;
/// Between the bank of the running tracks and the bed of the yard.
const BED: f64 = -0.53;
/// Half the width of the widest bush, and what `tree` takes for it.
const HALF: f64 = 1.16;
const WIDTH: f64 = 1.9;

const BLUE: u32 = 0x2f4d78;
const DARK: u32 = 0x35322f;
const SHEET: u32 = 0x3a86c4;

fn wagon() -> Made {
    let mut f = Form::default();
    // Floor to the ridge of the roof.
    let end = [[-1.4, 1.15], [1.4, 1.15], [1.4, 3.2], [1.15, 3.52], [0.6, 3.7], [-0.6, 3.7], [-1.15, 3.52], [-1.4, 3.2]];
    f.slab(MATTE, BLUE, &end, 6.7, 13.4);
    f.block(MATTE, DARK, [0., 1.02, 0.], [2.5, 0.26, 13.6], 0.);
    for s in [-1., 1.] {
        // The sliding door in the middle, and the ribs beside it.
        f.block(MATTE, 0x37578a, [s * 1.43, 2.2, 0.], [0.08, 2., 2.5], 0.);
        for k in [-1., 1.] {
            for i in 0..5 {
                f.block(MATTE, 0x29456d, [s * 1.42, 2.18, k * (1.7 + 1.2 * i as f64)], [0.07, 2.04, 0.09], 0.);
            }
        }
        f.block(MATTE, DARK, [0., 0.88, s * 6.9], [0.3, 0.3, 0.5], 0.);
        let bogie = s * 4.6;
        f.block(MATTE, DARK, [0., 0.62, bogie], [2.1, 0.36, 2.3], 0.);
        for axle in [-0.85, 0.85] {
            for side in [-1., 1.] {
                let wheel = |x: f64| [side * x, 0.43, bogie + axle];
                f.rod(MATTE, 0x4a3c32, wheel(0.69), wheel(0.83), 0.43, 12);
            }
        }
    }
    f.done()
}
/// Goods under a sheet, one metre long along z and uneven in height.
fn heap() -> Made {
    let mut f = Form::default();
    let ring = |z: f64, high: f64, lean: f64| {
        let top = |x: f64, y: f64| [x + lean, y * high, z];
        let edge = [[-0.85, DOWN], [0.85, DOWN]].map(|[x, y]| [x, y, z]);
        [edge.to_vec(), vec![top(0.82, 0.5), top(0.62, 1.02), top(0.1, 1.2), top(-0.5, 1.08), top(-0.82, 0.52)]].concat()
    };
    let humps = [(-0.42, 0.95, 0.02), (-0.2, 1.05, -0.03), (0.02, 0.86, 0.02), (0.22, 1.08, 0.03), (0.41, 0.98, -0.02)];
    let mut rings = vec![ring(-0.5, 0.62, 0.)];
    rings.extend(humps.map(|(z, high, lean)| ring(z, high, lean)));
    rings.push(ring(0.5, 0.6, 0.));
    f.loft(MATTE, SHEET, &rings, [true; 2]);
    f.done()
}
fn heaped() -> &'static Arc<Made> {
    static MADE: LazyLock<Arc<Made>> = LazyLock::new(|| Arc::new(heap()));
    &MADE
}
fn model() -> &'static Arc<Made> {
    static MADE: LazyLock<Arc<Made>> = LazyLock::new(|| Arc::new(wagon()));
    &MADE
}

struct Plan {
    /// Place along and across the track, and a seed.
    bushes: Vec<[f64; 3]>,
    wagons: Vec<[f64; 2]>,
    /// The same, and the length.
    heaps: Vec<[f64; 3]>,
}
/// Across the track from the running track for Yongmun towards the yard, and back.
fn outward(c: &Course, d: f64, x: f64) -> f64 {
    if c.dir > 0. { x } else { gap_at(c, d) - x }
}
fn plan(c: &Course) -> Plan {
    let mut out = Plan { bushes: vec![], wagons: vec![], heaps: vec![] };
    let Some(st) = c.stations.iter().find(|s| c.line.code == "Kc" && s.stop.code == "K112" && !s.absent) else { return out };
    for [from, to] in BUSHES {
        for t in js::upto(from, to, 1.5) {
            let rng = random(t * 311. + 7919.);
            let d = past(c, st, t + rng.next() * 0.7);
            // Beyond the running track for Munsan.
            let x = outward(c, d, gap_at(c, d) + CLEAR + HALF + 0.1 + rng.next() * 0.5);
            if room(c, d, x, HALF) {
                out.bushes.push([d, x, t]);
            }
        }
    }
    for i in 0..WAGONS {
        let d = past(c, st, FIRST + PITCH * i as f64);
        let q = js::max_of(gyeongwon_extra(c, d).into_iter().map(|x| outward(c, d, x)));
        if q > 30. {
            out.wagons.push([d, outward(c, d, q)]);
        }
    }
    for [t, long] in HEAPS {
        let d = past(c, st, t);
        // The siding turns, so clear of it at both ends.
        let q = js::max_of([-0.5, 0., 0.5].into_iter().flat_map(|o| {
            let at = d + o * long;
            gyeongwon_extra(c, at).into_iter().map(move |x| outward(c, at, x))
        }));
        if q > gap_at(c, d) + 4. {
            out.heaps.push([d, outward(c, d, q + ASIDE), long]);
        }
    }
    out
}

/// Middle of the parked wagons that reach over `d`, across the track.
pub(crate) fn parked(c: &Course, d: f64) -> Vec<f64> {
    /// Half a wagon with its couplings.
    const LONG: f64 = 7.2;
    let plan = c.memo.get(|| plan(c));
    plan.wagons.iter().filter(|[at, _]| js::abs(at - d) < LONG).map(|p| p[1]).collect()
}
pub(super) fn beside_yard(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if c.line.code != "Kc" {
        return;
    }
    let plan = c.memo.get(|| plan(c));
    let here = |d: f64| d >= a && d < z;
    if b.kit.has(FOLIAGE) {
        for &[d, x, seed] in plan.bushes.iter().filter(|p| here(p[0])) {
            let rng = random(seed * 127. + 13.);
            let p = b.coord(d, x, BED);
            // About a quarter of it is under the ground.
            tree(b, p.x, p.y, p.z, 1.75 + rng.next() * 0.6, &rng, WIDTH, true);
        }
    }
    for &[d, x] in plan.wagons.iter().filter(|p| here(p[0])) {
        model().put(b, b.coord(d, x, 0.), b.frame(d).yaw);
    }
    for &[d, x, long] in plan.heaps.iter().filter(|p| here(p[0])) {
        // The same end first for the trains of both directions.
        let yaw = b.frame(d).yaw + if c.dir > 0. { 0. } else { js::PI };
        heaped().scaled(b, b.coord(d, x, BED), yaw, v3(1., 1., long), 0xffffff);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::form::volume;
    use super::super::clipped::tests::ground;
    use super::super::shared_ground::courses;
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::way::track_section;
    use crate::seoul::city;
    use crate::seoul::network::Database;

    #[test]
    fn wagons_and_bushes_stand_in_the_yard() {
        let [low, high] = model().bounds();
        println!("wagon {low:.2?} {high:.2?}, {} triangles", model().triangles());
        assert!(volume(model()) > 0. && model().triangles() < 900 && low[1].abs() < 0.02 && high[0] < 1.5 && high[2] < PITCH / 2.);
        let [low, high] = heaped().bounds();
        assert!(volume(heaped()) > 0. && low[1] < -0.99 && (1.2..1.35).contains(&high[1]) && high[0] < 0.9);
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let [there, back] = [1., -1.].map(|dir| courses(&data, "Kc", dir));
        for both in there.iter().zip(&back) {
            let shared = both.0.line.shared;
            let rows = [both.0, both.1].map(|c| {
                let plan = plan(c);
                println!("{} shared {shared}: {} bushes, {} wagons", c.dir, plan.bushes.len(), plan.wagons.len());
                assert!(plan.bushes.len() >= 24 && plan.wagons.len() == WAGONS);
                let at = |[d, x]: [f64; 2], y: f64| Batch::new(c, &kit, "").coord(d, x, y);
                for &[d, x, _] in &plan.bushes {
                    let near = rails(c, d).into_iter().map(|q| (q - x).abs() - HALF).fold(f64::INFINITY, f64::min);
                    assert!(near > 2.35, "{} {d}: {near}", c.dir);
                }
                // One bush of either row, on the ground of the yard.
                for &[d, x, _] in [plan.bushes.first(), plan.bushes.last()].into_iter().flatten() {
                    let p = at([d, x], BED);
                    let air = p.y - ground(&[track_section(c, &kit, d - 5., d + 5.).model], [p.x, p.z], p.y + 0.3);
                    assert!((-0.15..0.08).contains(&air), "{} {d}: {air}", c.dir);
                }
                for &[d, x] in &plan.wagons {
                    // Both bogies are over the rails, and no other track is in the way.
                    for o in [-4.6, 4.6] {
                        let mut off: Vec<f64> = rails(c, d + o).into_iter().map(|q| (q - x).abs()).collect();
                        off.sort_by(f64::total_cmp);
                        assert!(off[0] < 0.12 && off.iter().all(|v| *v < 0.5 || *v > 2.35 + 1.5), "{} {d}: {off:?}", c.dir);
                    }
                }
                assert_eq!(plan.heaps.len(), HEAPS.len(), "{}", c.dir);
                for &[d, x, long] in &plan.heaps {
                    for o in [-0.5, 0., 0.5] {
                        let near = rails(c, d + o * long).into_iter().map(|q| (q - x).abs() - 0.88).fold(f64::INFINITY, f64::min);
                        assert!(near > 2.35, "{} {d}: {near} from a heap", c.dir);
                    }
                    // Its foot is under the ground, and most of it above.
                    let p = at([d, x], BED);
                    let air = p.y - ground(&[track_section(c, &kit, d - 5., d + 5.).model], [p.x, p.z], p.y + 0.3);
                    assert!((-0.15..0.95).contains(&air), "{} {d}: {air} under a heap", c.dir);
                }
                let heaps = plan.heaps.iter().map(|p| [p[0], p[1]]);
                let bushes = plan.bushes.iter().map(|p| [p[0], p[1]]);
                plan.wagons.iter().copied().chain(heaps).chain(bushes).map(|p| at(p, 0.)).collect::<Vec<_>>()
            });
            if !shared {
                continue;
            }
            assert!(rows[0].len() == rows[1].len());
            for p in &rows[0] {
                let far = rows[1].iter().map(|q| (p.x - q.x).hypot(p.z - q.z)).fold(f64::INFINITY, f64::min);
                assert!(far < 1.5, "{:.1} {:.1}: {far:.2} m from the one of the other direction", p.x, p.z);
            }
        }
    }
}
