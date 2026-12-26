//! Cases between the rails of the national railway, drawn after photographs.
//! Metres. p is on the rail head level over the middle of the case, +Z faces
//! the arriving train, so +X is to the right of its driver. Widths and lengths
//! were measured against the gauge and the sleepers, to about a fifth. "Est."
//! marks what no photograph shows.
use super::form::{Form, MATTE, Made, P};
use super::*;

/// Highest point of anything here, below the rail head. Est.: in the
/// photographs the cases do not rise over the rails.
pub const TOP: f64 = -0.026;
/// Half the width of the coil with its straps.
pub const COIL: f64 = 0.18;
/// Half the width of the balise with its plate.
pub const BALISE: f64 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gear {
    /// White ATS coil with cut corners and a dark mark at either end, on a dark
    /// foot. Seen at Onyangoncheon, Susaek, Paldang, Incheon, Noryangjin,
    /// Onsu, Sindorim, Yongsan and Oido.
    Coil,
    /// Its cable, which leaves under the nearer rail. Seen at Onyangoncheon and
    /// Susaek.
    Lead,
    /// Yellow balise across the track. Seen in pairs at Susaek, Paldang, Bubal,
    /// Yeoju and Daeseong-ri.
    Balise,
}
use Gear::*;

impl Gear {
    pub const ALL: [Self; 3] = [Coil, Lead, Balise];
}

/// There is one form for any distance, of few triangles.
pub fn mesh(kind: Gear) -> Arc<Made> {
    static MADE: LazyLock<[Arc<Made>; 3]> = LazyLock::new(|| {
        Gear::ALL.map(|kind| {
            let mut f = Form::default();
            match kind {
                Coil => coil(&mut f),
                Lead => lead(&mut f),
                Balise => balise(&mut f),
            }
            Arc::new(f.done())
        })
    });
    MADE[kind as usize].clone()
}

const WHITE: u32 = 0xe9e8e3;
const DARK: u32 = 0x2a2b2c;
const STEEL: u32 = 0x737774;
const YELLOW: u32 = 0xf0b32a;

/// An outline seen from above, its second coordinate away from the train.
fn lid(f: &mut Form, tint: u32, outline: &[[f64; 2]], top: f64, depth: f64) {
    f.moved(|[x, y, z]| [x, z, -y], |f| f.slab(MATTE, tint, outline, top, depth));
}

fn coil(f: &mut Form) {
    /// Half the width and length of the case, and the cut at its corners.
    const CASE: [f64; 3] = [0.16, 0.31, 0.05];
    let case = |less: f64| {
        let [w, l, cut] = [CASE[0] - less, CASE[1] - less, CASE[2]];
        [[w - cut, -l], [w, cut - l], [w, l - cut], [w - cut, l], [cut - w, l], [-w, l - cut], [-w, cut - l], [cut - w, -l]]
    };
    let face = TOP - 0.002;
    lid(f, WHITE, &case(0.), face - 0.008, 0.037);
    lid(f, WHITE, &case(0.012), face, 0.009);
    for s in [-1., 1.] {
        let l = s * (CASE[1] - 0.012);
        lid(f, DARK, &[[-s * 0.045, -l], [s * 0.045, -l], [0., -l + s * 0.038]], TOP, 0.004);
        // The straps lie on the sleepers, 0.15 m below the rail head.
        f.block(MATTE, STEEL, [0., -0.137, s * 0.20], [2. * COIL, 0.030, 0.06], 0.);
    }
    f.block(MATTE, DARK, [0., -0.098, 0.], [0.24, 0.052, 0.50], 0.);
}

fn lead(f: &mut Form) {
    // The way under the rail and how far it shows beyond are est.
    let path: [P; 4] = [[0.08, -0.115, 0.22], [0.20, -0.160, 0.24], [0.52, -0.175, 0.25], [0.95, -0.215, 0.27]];
    f.tube(MATTE, DARK, &path, [0.013; 2], 6);
}

fn balise(f: &mut Form) {
    f.block(MATTE, YELLOW, [0., -0.112, 0.], [0.44, 0.045, 0.21], 0.012);
    // The plate below it is est., the four bolts were seen at Yongsan.
    f.block(MATTE, STEEL, [0., -0.1435, 0.], [2. * BALISE, 0.020, 0.10], 0.);
    for (x, z) in [(-0.17, -0.07), (-0.17, 0.07), (0.17, -0.07), (0.17, 0.07)] {
        f.block(MATTE, DARK, [x, -0.089, z], [0.022, 0.006, 0.022], 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_and_volumes() {
        for (kind, most) in Gear::ALL.into_iter().zip([170, 60, 140]) {
            let made = mesh(kind);
            println!("{kind:?} {:.3?} {}", made.bounds(), made.triangles());
            assert!(made.triangles() <= most, "{kind:?} {}", made.triangles());
            assert!(form::volume(&made) > 0., "{kind:?}");
        }
    }
    #[test]
    fn everything_lies_below_the_rail() {
        for kind in Gear::ALL {
            let [low, high] = mesh(kind).bounds();
            assert!(high[1] <= TOP + 1e-6 && low[1] > -0.25, "{kind:?} {low:?} {high:?}");
        }
        for (kind, half) in [(Coil, COIL), (Balise, BALISE)] {
            let [low, high] = mesh(kind).bounds();
            assert!(-low[0] <= half + 1e-6 && high[0] <= half + 1e-6, "{kind:?} {low:?} {high:?}");
        }
        // The cable passes under the rail, far below the flanges.
        assert!(mesh(Lead).bounds()[1][1] < -0.09);
    }
}
