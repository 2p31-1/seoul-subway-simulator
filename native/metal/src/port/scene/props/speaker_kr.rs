//! Loudspeakers of the Korail surface platforms: a box with a dark grille, a
//! tall pale one and a round horn. Drawn after photographs of Gwanak (#280),
//! Dangjeong (#31892), Darwol (#216), Jemulpo (#2041), Pungsan (#5998), Asin
//! (#33548) and Ungilsan (#6003). Sizes are estimates against the columns
//! they hang on. Metres, the middle of the back at the origin, +Z the front.
use super::form::{Form, GLOSSY, MATTE, Made};
use super::*;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Speaker {
    /// With the paint of its case.
    Case(u32),
    Tall,
    Horn,
}
use Speaker::*;

pub const BLACK: u32 = 0x25272a;
pub const GREY: u32 = 0x74787b;
pub const BEIGE: u32 = 0xb9a98a;

impl Speaker {
    /// Width, height and depth.
    pub fn size(self) -> [f64; 3] {
        match self {
            Case(_) => [0.18, 0.28, 0.15],
            Tall => [0.16, 0.5, 0.13],
            Horn => [0.26, 0.26, 0.28],
        }
    }
}

const GRILLE: u32 = 0x1b1c1e;
const PALE: u32 = 0xe4e4e0;
const ZINC: u32 = 0x8b8f90;

pub fn mesh(kind: Speaker, lod: Lod) -> Arc<Made> {
    static CACHE: LazyLock<Mutex<HashMap<(Speaker, bool), Arc<Made>>>> = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, near))
        .or_insert_with(|| {
            let mut f = Form::default();
            match kind {
                Case(paint) => case(&mut f, kind.size(), paint, near),
                Tall => case(&mut f, kind.size(), PALE, near),
                Horn => horn(&mut f, near),
            }
            Arc::new(f.done())
        })
        .clone()
}

fn case(f: &mut Form, [w, h, d]: [f64; 3], paint: u32, near: bool) {
    const PROUD: f64 = 0.004;
    let shell = d - PROUD;
    f.block(GLOSSY, paint, [0., 0., shell / 2.], [w, h, shell], if near { 0.012 } else { 0. });
    // The grille leaves a narrow rim of the case around it.
    f.block(MATTE, GRILLE, [0., 0., d - 0.01], [w - 0.036, h - 0.036, 0.02], 0.);
}

/// Turned from the back to the lip and back inside to the throat.
fn horn(f: &mut Form, near: bool) {
    // Upright bodies of revolution laid down, their foot at the back.
    let lay = |[x, y, z]: [f64; 3]| [x, -z, y];
    let sides = if near { 16 } else { 8 };
    f.moved(lay, |f| {
        let turned = |f: &mut Form, finish: Mat, tint: u32, profile: &[(f64, f64)]| f.turned(finish, tint, [0.; 3], profile, sides);
        if !near {
            turned(f, GLOSSY, ZINC, &[(0.05, 0.), (0.045, 0.13), (0.13, 0.28), (0.122, 0.28), (0.03, 0.15), (0., 0.15)]);
            turned(f, MATTE, GRILLE, &[(0., 0.17), (0.07, 0.215), (0., 0.216)]);
            return;
        }
        turned(
            f,
            GLOSSY,
            ZINC,
            &[
                (0.05, 0.),
                (0.05, 0.07),
                (0.035, 0.09),
                (0.045, 0.13),
                (0.075, 0.2),
                (0.13, 0.28),
                (0.122, 0.28),
                (0.066, 0.2),
                (0.03, 0.13),
                (0., 0.13),
            ],
        );
        // A dark lining and the plug in the throat.
        let lining = [(0., 0.132), (0.03, 0.134), (0.068, 0.201), (0.118, 0.272), (0.112, 0.274), (0.058, 0.205), (0.022, 0.142), (0., 0.142)];
        turned(f, MATTE, 0x34373a, &lining);
        turned(f, MATTE, GRILLE, &[(0., 0.14), (0.03, 0.16), (0.034, 0.205), (0.02, 0.225), (0., 0.228)]);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Speaker; 5] = [Case(BLACK), Case(GREY), Case(BEIGE), Tall, Horn];

    #[test]
    fn costs_and_volumes() {
        for kind in ALL {
            for (lod, most) in [(Lod::Near, 700), (Lod::Mid, 150)] {
                let made = mesh(kind, lod);
                println!("{kind:?} {lod:?} {:.3?} {}", made.bounds(), made.triangles());
                assert!(made.triangles() <= most, "{kind:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{kind:?} {lod:?}");
            }
        }
    }
    /// The placing asks for no more room than `size`.
    #[test]
    fn they_have_the_size_they_say() {
        for kind in ALL {
            let [w, h, d] = kind.size();
            for lod in [Lod::Near, Lod::Mid] {
                let [low, high] = mesh(kind, lod).bounds();
                for (at, want) in [(low, [-w / 2., -h / 2., 0.]), (high, [w / 2., h / 2., d])] {
                    for i in 0..3 {
                        assert!((at[i] - want[i]).abs() < 0.002, "{kind:?} {lod:?} {low:?} {high:?}");
                    }
                }
            }
        }
    }
}
