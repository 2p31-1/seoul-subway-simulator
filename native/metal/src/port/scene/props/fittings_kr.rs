//! Fittings of squares and pavements that three stations or more have and the other
//! files lack: a timber bench with a back, a flat topped street bin, a pavilion, a
//! fire hydrant and a stand of boxes for free papers. Drawn after photographs. Metres. Sizes were scaled from doors,
//! steps and people in the pictures, so they are estimates. No board has lettering.
//! p is on the ground and +Z is the front.
use super::form::{Form, GLOSSY, MATTE, Made};
use super::square_kr::FOOT;
use super::street_kr::mesh_of;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fitting {
    /// A bench of timber slats with a back, on dark legs.
    Bench,
    /// This many flat topped bins side by side, each with a slot in its dark front.
    Case(u32),
    /// A square pavilion: four posts, a hipped roof and a seat on two sides.
    Arbor,
    /// A red fire hydrant.
    Hydrant,
    /// A dark stand with two boxes for free papers, one above the other, on this many
    /// of its sides. The first are on the front.
    Papers(u32),
}
use Fitting::*;

/// Width of one bin.
const UNIT: f64 = 0.5;

impl Fitting {
    pub const ALL: [Self; 7] = [Bench, Case(1), Case(2), Arbor, Hydrant, Papers(1), Papers(2)];
    /// Half the width and half the depth on the ground.
    pub fn half(self) -> [f64; 2] {
        match self {
            Bench => [0.9, 0.34],
            Case(n) => [f64::from(n) * UNIT / 2. + 0.02, 0.29],
            Arbor => [1.96, 1.96],
            Hydrant => [0.17, 0.17],
            Papers(sides) => [0.33, if sides > 1 { 0.3 } else { 0.2 }],
        }
    }
    pub fn draw(self, b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
        mesh(self, lod).put(b, p, yaw);
        if self == Arbor {
            seats(lod).sheltered(b, p, yaw, 0xffffff);
        }
    }
}

pub fn mesh(fitting: Fitting, lod: Lod) -> Arc<Made> {
    match fitting {
        Bench => mesh_of("timber bench with a back", lod, bench),
        Case(n) => mesh_of(&format!("flat topped bin {n}"), lod, |f, near| case(f, near, n)),
        Arbor => mesh_of("square pavilion", lod, arbor),
        Hydrant => mesh_of("fire hydrant", lod, hydrant),
        Papers(sides) => mesh_of(&format!("stand of paper boxes {sides}"), lod, |f, near| papers(f, near, sides)),
    }
}

/// The seats of `Arbor`, which its roof keeps dry.
fn seats(lod: Lod) -> Arc<Made> {
    mesh_of("seats of the square pavilion", lod, |f, near| {
        for s in [-1.4, 1.4] {
            // They run between the posts of the two sides.
            f.block(MATTE, 0x7b5638, [s * 0.86, 0.43, 0.], [0.4, 0.05, 2.5], if near { 0.01 } else { 0. });
            for z in [-1., 1.] {
                f.block(MATTE, 0x5e432e, [s * 0.86, (0.41 - FOOT) / 2., z], [0.3, 0.41 + FOOT, 0.08], 0.);
            }
        }
    })
}

/// 1.7 m long, its seat 0.45 m and its back 0.9 m high, est. (#2302, #27603,
/// #40469, #34329).
fn bench(f: &mut Form, near: bool) {
    let (wood, iron, long) = (0x94684a, 0x2f3133, 1.7);
    if near {
        for i in 0..4 {
            let t = f64::from(i);
            f.block(MATTE, wood, [0., 0.44, 0.22 - 0.105 * t], [long, 0.03, 0.09], 0.006);
            f.block(MATTE, wood, [0., 0.56 + 0.1 * t, -0.2 - 0.025 * t], [long, 0.08, 0.03], 0.006);
        }
    } else {
        f.block(MATTE, wood, [0., 0.44, 0.06], [long, 0.03, 0.41], 0.);
        f.block(MATTE, wood, [0., 0.71, -0.238], [long, 0.38, 0.03], 0.);
    }
    let sides = if near { 8 } else { 4 };
    for x in [-0.7, 0.7] {
        f.tube(MATTE, iron, &[[x, 0.01 - FOOT, 0.24], [x, 0.42, 0.2]], [0.026; 2], sides);
        f.tube(MATTE, iron, &[[x, 0.01 - FOOT, -0.24], [x, 0.42, -0.18]], [0.026; 2], sides);
        f.tube(MATTE, iron, &[[x, 0.41, -0.18], [x, 0.9, -0.305]], [0.022; 2], sides);
        f.block(MATTE, iron, [x, 0.41, 0.01], [0.04, 0.03, 0.42], 0.);
    }
}

/// 1.05 m high and 0.54 m deep, est. One at Ahyeon (#28349) and Ssangmun (#1119), two
/// in one at Dolgoji (#20743). Its pictograms and letters are left out.
fn case(f: &mut Form, near: bool, n: u32) {
    let (steel, dark) = (0x878c8f, 0x3d4043);
    let edge = if near { 0.012 } else { 0. };
    for i in 0..n {
        let x = (f64::from(i) - f64::from(n - 1) / 2.) * UNIT;
        f.block(MATTE, dark, [x, 0.03 - FOOT / 2., 0.], [UNIT - 0.06, 0.06 + FOOT, 0.46], 0.);
        f.block(GLOSSY, steel, [x, 0.52, 0.], [UNIT - 0.01, 0.92, 0.54], edge);
        // The lid is a little round from front to back.
        f.tapered(GLOSSY, steel, [x, 1.015, 0.], [UNIT, 0.07, 0.56], [UNIT, 0.36], 0.);
        f.block(MATTE, dark, [x, 0.51, 0.272], [UNIT - 0.08, 0.84, 0.012], 0.);
        f.block(MATTE, 0x0e0f10, [x, 0.84, 0.279], [UNIT - 0.16, 0.13, 0.008], 0.);
        if near {
            // The lip of the slot and the lock of the door.
            f.block(GLOSSY, steel, [x, 0.765, 0.281], [UNIT - 0.14, 0.02, 0.012], 0.);
            f.block(GLOSSY, steel, [x + 0.16, 0.5, 0.28], [0.03, 0.05, 0.01], 0.);
        }
    }
}

/// 3.9 m wide under the eaves and 3.1 m high, est. The roof is that of #36598 and
/// #35746, the four posts are those of #36598 and #34324.
fn arbor(f: &mut Form, near: bool) {
    let (wood, dark, roof) = (0x7b5638, 0x5e432e, 0x565c55);
    let edge = if near { 0.01 } else { 0. };
    for (x, z) in [(-1.4, -1.4), (-1.4, 1.4), (1.4, -1.4), (1.4, 1.4)] {
        f.block(MATTE, wood, [x, (2.3 - FOOT) / 2., z], [0.16, 2.3 + FOOT, 0.16], edge);
    }
    for s in [-1.4, 1.4] {
        f.block(MATTE, dark, [0., 2.2, s], [2.96, 0.16, 0.1], 0.);
        f.block(MATTE, dark, [s, 2.2, 0.], [0.1, 0.16, 2.96], 0.);
    }
    f.block(MATTE, dark, [0., 2.35, 0.], [3.9, 0.1, 3.9], 0.);
    f.tapered(MATTE, roof, [0., 2.74, 0.], [3.9, 0.68, 3.9], [0.24, 0.24], 0.);
    if near {
        // The cap and the rafters below the eaves.
        f.block(MATTE, dark, [0., 3.09, 0.], [0.28, 0.06, 0.28], 0.);
        for i in 0..7 {
            let t = (f64::from(i) - 3.) * 0.55;
            for s in [-1.7, 1.7] {
                f.block(MATTE, wood, [t, 2.27, s], [0.05, 0.06, 0.4], 0.);
                f.block(MATTE, wood, [s, 2.27, t], [0.4, 0.06, 0.05], 0.);
            }
        }
    }
}

/// 0.75 m high, est. (#20732, #1196, #28349).
fn hydrant(f: &mut Form, near: bool) {
    let (red, cap) = (0xb3262a, 0x5a5552);
    let sides = if near { 18 } else { 7 };
    let body = [
        (0.14, -FOOT),
        (0.14, 0.03),
        (0.1, 0.04),
        (0.1, 0.4),
        (0.13, 0.42),
        (0.13, 0.46),
        (0.105, 0.47),
        (0.105, 0.53),
        (0.125, 0.54),
        (0.125, 0.57),
        (0.06, 0.67),
        (0.05, 0.68),
    ];
    f.turned(GLOSSY, red, [0.; 3], &body, sides);
    f.turned(MATTE, cap, [0.; 3], &[(0.032, 0.67), (0.032, 0.74), (0.024, 0.75)], if near { 6 } else { 4 });
    // A cap to either side and the large one to the front.
    f.rod(GLOSSY, red, [-0.155, 0.5, 0.], [0.155, 0.5, 0.], 0.04, sides);
    f.rod(GLOSSY, red, [0., 0.5, 0.], [0., 0.5, 0.13], 0.05, sides);
    f.rod(MATTE, cap, [0., 0.5, 0.125], [0., 0.5, 0.165], 0.062, sides);
}

/// 1.05 m high and 0.65 m wide, est. The boxes are on one side in #1141, #1139, #1135
/// and #20754 and on both in #28347. Their yellow labels are left out.
fn papers(f: &mut Form, near: bool, sides: u32) {
    let (iron, shell, lid) = (0x3b3633, 0x59524a, 0x6e6759);
    let edge = if near { 0.008 } else { 0. };
    // With boxes on one side only, the stand is behind the middle.
    let back = if sides > 1 { 0. } else { -0.1 };
    for x in [-0.26, 0.26] {
        f.block(MATTE, iron, [x, (0.72 - FOOT) / 2., back], [0.12, 0.72 + FOOT, 0.12], edge);
    }
    f.block(MATTE, iron, [0., 0.875, back], [0.65, 0.35, 0.13], edge);
    for s in [1., -1.].into_iter().take(sides as usize) {
        for y in [0.755, 0.93] {
            f.block(MATTE, shell, [0., y, back + 0.14 * s], [0.58, 0.165, 0.16], edge);
            // The ribbed lid leans out to its lower edge.
            let ribs = if near { 4 } else { 1 };
            for i in 0..ribs {
                let t = (f64::from(i) + 0.5) / f64::from(ribs);
                let (high, out) = (0.145 / f64::from(ribs), 0.02 + 0.045 * t);
                f.block(GLOSSY, lid, [0., y + 0.0725 - 0.145 * t, back + (0.219 + out / 2.) * s], [0.56, high, out], 0.);
            }
            if near {
                f.block(MATTE, iron, [0., y - 0.05, back + 0.284 * s], [0.05, 0.03, 0.01], 0.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::WEB_LOOK;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    /// Snow lies on the roof of the pavilion and on a bench in the open, not on the seats below.
    #[test]
    fn the_seats_of_a_pavilion_stay_dry() {
        for lod in [Lod::Near, Lod::Mid] {
            let b = batch();
            Arbor.draw(&b, Vector3::default(), 0.0_f64, lod);
            Bench.draw(&b, v3(9.0_f64, 0.0_f64, 0.0_f64), 0.0_f64, lod);
            let draws = b.finish().draws;
            let finishes = |made: &Made| -> Vec<Mat> {
                let own = draws.iter().filter(|d| matches!(&d.shape, Shape::Standard(shape) if made.has(shape)));
                own.map(|d| d.material).collect()
            };
            assert_eq!(finishes(&mesh(Arbor, lod)), [MATTE], "{lod:?}");
            assert!(finishes(&mesh(Bench, lod)).iter().all(|key| *key == MATTE), "{lod:?}");
            let under = finishes(&seats(lod));
            assert!(under.len() == 1_usize && (under[0] == MATTE) == WEB_LOOK, "{lod:?} {under:?}");
            let ([low, high], [a, z]) = (mesh(Arbor, lod).bounds(), seats(lod).bounds());
            assert!([0_usize, 2_usize].iter().all(|i| a[*i] > low[*i] && z[*i] < high[*i]) && z[1] < 0.5_f64, "{lod:?} {a:?} {z:?}");
        }
    }

    #[test]
    fn fittings_keep_to_their_room_and_cost() {
        for fitting in Fitting::ALL {
            let [half, deep] = fitting.half();
            for (lod, most) in [(Lod::Near, 1200), (Lod::Mid, 300)] {
                let made = mesh(fitting, lod);
                let [low, high] = made.bounds();
                assert!(low[0] >= -half && high[0] <= half && low[2] >= -deep && high[2] <= deep, "{fitting:?} {low:?} {high:?}");
                assert!(low[1] >= -FOOT - 1e-6 && low[1] <= 0. && (0.7..3.2).contains(&high[1]), "{fitting:?} {low:?} {high:?}");
                assert!(made.triangles() <= most, "{fitting:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{fitting:?} {lod:?}");
            }
        }
    }
}
