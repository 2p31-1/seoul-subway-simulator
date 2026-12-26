//! Small things of a Korean station yard that `trackside_kr` and
//! `yard_detail` do not have. Metres, +Z faces the train. Shapes and colours
//! were seen in photographs. Sizes were measured there against the gauge of
//! the rails, to about a third, and "est." marks what no photograph shows.
//! The mark and the mast stand with p at the centre of their foot on the
//! ground. The heap has p on the track centre at the height of the rail head,
//! and nothing of it is ahead (+Z) of p, as with the stops in `trackside_kr`.
use super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made, P};
use super::*;
use crate::material::WEB_LOOK;
use crate::scene::street_finish::AFTER_DARK;
use std::collections::HashMap;
use std::sync::Mutex;

/// Half the width of the clearance mark.
pub const MARK: f64 = 0.15;
/// From the ground to the top of the clearance mark.
pub const MARK_TOP: f64 = 0.22;
/// Half the width of the foot of the mast, est.
pub const FOOT: f64 = 0.70;
/// Half the width of the heap at its foot. A track 4 m away keeps 2.35 m.
pub const HEAP: f64 = 1.65;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Yard {
    /// White drum with a red cap between two roads that meet. Vehicles stop
    /// short of it. Seen at Cheonan, Daegok, Bubal
    /// and Yeoju.
    ClearanceMark,
    /// Tapered pole with a ring of floodlights. Seen at Oryu-dong, Digital
    /// Media City, Dorasan and Cheonan. The ring is 0.10 to 0.15 of the height;
    /// the height itself and the number of lamps are est.
    RingMast,
    /// Heap of ballast over the ends of the rails with a striped bar above.
    /// Seen at Yeoju and Incheon.
    BallastStop,
}
use Yard::*;

impl Yard {
    pub const ALL: [Self; 3] = [ClearanceMark, RingMast, BallastStop];
}

pub fn mesh(kind: Yard, lod: Lod) -> Arc<Made> {
    static CACHE: LazyLock<Mutex<HashMap<(Yard, bool), Arc<Made>>>> = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, near))
        .or_insert_with(|| {
            let mut f = Form::default();
            match kind {
                ClearanceMark => clearance_mark(&mut f, near),
                RingMast => ring_mast(&mut f, near),
                BallastStop => ballast_stop(&mut f, near),
            }
            Arc::new(f.done())
        })
        .clone()
}

/// Puts it up. The lamps of the mast burn with the street lamps, est. after the
/// pair on a mast beside the line at Gangbyeon (#8037).
pub fn put(b: &Batch, kind: Yard, lod: Lod, p: Vector3, yaw: f64) {
    let made = mesh(kind, lod);
    if WEB_LOOK || !AFTER_DARK { made.put(b, p, yaw) } else { made.lit(b, p, yaw, 0xfff1d6) }
}

const CONCRETE: u32 = 0xa39f96;
const ZINC: u32 = 0xa4a9aa;
const BALLAST: u32 = 0xb9b2a4;

fn clearance_mark(f: &mut Form, near: bool) {
    let n = if near { 20 } else { 8 };
    // It goes on below the stones, whose level is not quite even.
    f.turned(MATTE, 0xe6e4dc, [0., 0., 0.], &[(MARK, -0.12), (MARK, 0.13), (0.135, 0.15), (0.095, 0.155)], n);
    f.turned(GLOSSY, 0xc8322b, [0., 0., 0.], &[(0.095, 0.155), (0.085, 0.185), (0.05, 0.21), (0., MARK_TOP)], n);
}

/// Height of the ring of the mast, est.
const RING: f64 = 23.6;

fn ring_mast(f: &mut Form, near: bool) {
    f.block(MATTE, CONCRETE, [0., -0.20, 0.], [2. * FOOT, 1.20, 2. * FOOT], if near { 0.03 } else { 0. });
    f.turned(METAL, ZINC, [0., 0.4, 0.], &[(0.26, 0.), (0.11, RING - 0.1)], if near { 16 } else { 8 });
    if near {
        f.turned(METAL, 0x92989a, [0., 0.4, 0.], &[(0.40, 0.), (0.40, 0.03)], 16);
        f.turned(METAL, 0x92989a, [0., RING - 0.25, 0.], &[(0.20, 0.), (0.24, 0.10), (0.24, 0.42), (0.12, 0.50)], 14);
    }
    let around = |k: usize, n: usize, r: f64| -> P {
        let (s, c) = js::sin_cos(k as f64 / n as f64 * 2. * js::PI);
        [s * r, RING, c * r]
    };
    let n = if near { 24 } else { 8 };
    let ring: Vec<P> = (0..=n).map(|k| around(k, n, 1.3)).collect();
    f.tube(METAL, ZINC, &ring, [0.045; 2], if near { 6 } else { 4 });
    for k in 0..4 {
        f.rod(METAL, ZINC, [0., RING, 0.], around(k, 4, 1.3), 0.035, if near { 6 } else { 3 });
    }
    // Eight lamps, est. They look out and down.
    for k in 0..8 {
        let [x, y, z] = around(k, 8, 1.36);
        f.at([x, y, z], k as f64 / 8. * 2. * js::PI, |f| {
            f.moved(
                |[x, y, z]| [x, y - 0.5 * z, z],
                |f| {
                    f.block(GLOSSY, 0x8d9394, [0., 0.02, 0.02], [0.44, 0.34, 0.36], if near { 0.02 } else { 0. });
                    f.block(if WEB_LOOK || !AFTER_DARK { GLOSSY } else { LENS }, 0xe4e7e2, [0., 0.02, 0.205], [0.38, 0.28, 0.012], 0.);
                },
            );
        });
    }
}

/// Foot and crest of the heap, from the rail head.
const LOW: f64 = -0.55;
const CREST: f64 = 0.35;

fn ballast_stop(f: &mut Form, near: bool) {
    const BACK: f64 = -3.9;
    // The slopes at both ends are 0.9 m long and the crest lies between.
    let level = |z: f64| {
        let t = js::min(js::min(-z, z - BACK) / 0.9, 1.);
        LOW + 0.1 + (CREST - LOW - 0.1) * t
    };
    let n = if near { 13 } else { 4 };
    let rings: Vec<Vec<P>> = (0..=n)
        .map(|i| {
            let z = if near { BACK * (1. - i as f64 / n as f64) } else { [BACK, BACK + 0.9, -2., -0.9, 0.][i] };
            let y = level(z);
            let top = HEAP - (y - LOW) * 0.78;
            // Stones never lie flat, but they do not rise over the crest.
            let dip = |k: f64| if near && i > 0 && i < n { 0.035 * (1. + js::sin(i as f64 * 2.3 + k * 1.9)) } else { 0. };
            vec![
                [-HEAP, LOW, z],
                [HEAP, LOW, z],
                [top, y - dip(0.), z],
                [top / 2., y - dip(1.), z],
                [0., y - dip(2.), z],
                [-top / 2., y - dip(3.), z],
                [-top, y - dip(4.), z],
            ]
        })
        .collect();
    f.loft(MATTE, BALLAST, &rings, [true; 2]);
    // The bar is 2.7 × 0.3 m. Its two posts are est.: a ladder hides them.
    const BAR: P = [0., 1.0, -2.];
    const HALF: f64 = 1.35;
    for s in [-1., 1.] {
        f.rod(METAL, ZINC, [s * 0.9, 0., BAR[2] - 0.055], [s * 0.9, 1.12, BAR[2] - 0.055], 0.03, if near { 10 } else { 5 });
    }
    f.block(GLOSSY, 0xe9a21f, BAR, [2. * HALF, 0.30, 0.05], 0.);
    // Black fields lean to the right, as read by the driver.
    for i in -1..4 {
        let a = -HALF + 0.25 + i as f64 * 0.72;
        let clip = |x: f64| x.clamp(-HALF, HALF);
        let (low, high) = (BAR[1] - 0.15, BAR[1] + 0.15);
        let field = [[clip(a), low], [clip(a + 0.34), low], [clip(a + 0.64), high], [clip(a + 0.30), high]];
        if field[1][0] - field[0][0] > 0.02 || field[2][0] - field[3][0] > 0.02 {
            f.slab(MATTE, 0x232425, &field, BAR[2] + 0.027, 0.001);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Most triangles near and far.
    const COSTS: [(Yard, usize, usize); 3] = [(ClearanceMark, 320, 130), (RingMast, 1700, 420), (BallastStop, 420, 220)];

    #[test]
    fn costs_and_volumes() {
        for (kind, near, far) in COSTS {
            for (lod, most) in [(Lod::Near, near), (Lod::Mid, far)] {
                let made = mesh(kind, lod);
                println!("{kind:?} {lod:?} {:.3?} {}", made.bounds(), made.triangles());
                assert!(made.triangles() <= most, "{kind:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{kind:?}");
            }
        }
        assert_eq!(COSTS.map(|c| c.0), Yard::ALL);
    }
    #[test]
    fn the_lamps_of_a_mast_burn_with_the_street_lamps() {
        use crate::scene::storefronts::testing::batch;
        use crate::scene::street_finish::{LED, street_materials};
        for lod in [Lod::Near, Lod::Mid] {
            let b = batch();
            street_materials(&b.kit);
            put(&b, RingMast, lod, v3(0_f64, 0_f64, 0_f64), 0.3_f64);
            assert_eq!(b.uses(LED), !WEB_LOOK);
            assert!(!b.uses(LENS));
        }
        // The others have no lamp.
        for kind in [ClearanceMark, BallastStop] {
            let b = batch();
            street_materials(&b.kit);
            put(&b, kind, Lod::Near, v3(0_f64, 0_f64, 0_f64), 0_f64);
            assert!(!b.uses(LED));
        }
    }
    #[test]
    fn sizes_that_the_rules_rely_on() {
        for lod in [Lod::Near, Lod::Mid] {
            let [low, high] = mesh(ClearanceMark, lod).bounds();
            assert!(high[1] <= MARK_TOP + 1e-6);
            for k in [0, 2] {
                assert!(-low[k] <= MARK + 1e-6 && high[k] <= MARK + 1e-6, "{lod:?} {low:?} {high:?}");
            }
            let [low, high] = mesh(RingMast, lod).bounds();
            // 0.10 to 0.15 of the height in the photographs.
            for k in [0, 2] {
                let share = (high[k] - low[k]) / high[1];
                assert!((0.125..0.155).contains(&share), "{lod:?} {low:?} {high:?}");
            }
        }
    }
    /// The train meets the toe of the heap first, and a road beside it is clear.
    #[test]
    fn the_heap_stays_behind_its_origin() {
        for lod in [Lod::Near, Lod::Mid] {
            let [low, high] = mesh(BallastStop, lod).bounds();
            assert!(high[2] <= 1e-6 && low[2] < -3., "{low:?} {high:?}");
            assert!(high[0] <= HEAP + 1e-6 && -low[0] <= HEAP + 1e-6);
        }
    }
}
