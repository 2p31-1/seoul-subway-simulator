//! src/scene/dongho-truss.ts
use crate::js;

// Dongho Bridge. Distances in projected metres from the north abutment
// used by han-crossings. The six long river spans and five high points
// are estimated from Esri World Imagery and Donghodaegyo_1/2.jpg on
// Wikimedia Commons. For the Warren profile see AKS article E0016893.
pub const DONGHO_PIERS: [f64; 20] = [
    25., 108., 180., 241., 301., 350., 415., 495., 575., 655., 728., 795., 843., 903., 963., 1023., 1084., 1165., 1204., 1264.,
];

/// `(d, x, y, end, endX, endY, w, h, colour)`.
pub type Beam<'a> = dyn FnMut(f64, f64, f64, f64, f64, f64, f64, f64, u32) + 'a;

/// Both the active Line 3 model and the distant silhouette use the same
/// centreline, crown locations and railhead clearance. Panel count,
/// joint detail and overhead bracing change with viewing distance.
pub fn dongho_truss(beam: &mut Beam, coarse: bool) {
    let (orange, shade) = (0xe27e33, 0xbd5622);
    let (half, base) = (4.95, 0.33);
    let sides = [-half, half];
    let intervals = if coarse { 4 } else { 10 };
    for i in 5..11 {
        let (a, b) = (DONGHO_PIERS[i], DONGHO_PIERS[i + 1]);
        let at = |j: i32| a + (b - a) * j as f64 / intervals as f64;
        let top = |j: i32| {
            let t = j as f64 / intervals as f64;
            8.9 + 6.2 * ((if i == 5 { 0. } else { js::pow(1. - t, 4.) }) + (if i == 10 { 0. } else { js::pow(t, 4.) }))
        };
        let (web, chord) = if coarse { (0.92, 1.27) } else { (0.44, 0.64) };
        for x in sides {
            beam(a, x, base, b, x, base, 0.65, 0.49, shade);
            for j in 0..intervals {
                let (d, next) = (at(j), at(j + 1));
                let odd = j % 2 != 0;
                // The end frames lean in towards the first overhead tie.
                let entry = i == 5 && j == 0;
                let exit = i == 10 && j == intervals - 1;
                if !entry && !exit {
                    beam(d, x, top(j), next, x, top(j + 1), chord, chord, orange);
                }
                let width = if entry || exit { chord } else { web };
                beam(d, x, if odd { top(j) } else { base }, next, x, if odd { base } else { top(j + 1) }, width, width, orange);
                if !coarse && !entry && !odd {
                    beam(d, x, base, d, x, top(j), 0.36, 0.39, shade);
                    // Gussets at the lower Warren nodes stay within the chord width.
                    beam(d - 0.78, x, base + 0.38, d + 0.78, x, base + 0.38, 0.64, 0.82, orange);
                }
            }
        }
        if coarse {
            continue;
        }
        for j in if i == 5 { 1 } else { 0 }..intervals {
            beam(at(j), -half, top(j), at(j), half, top(j), 0.45, 0.48, orange);
            if i == 10 && j == intervals - 1 {
                continue;
            }
            for x in sides {
                beam(at(j), x, top(j), at(j + 1), -x, top(j + 1), 0.19, 0.21, shade);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::check;

    #[test]
    fn same_as_web() {
        check("scene/dongho-truss", |case, input| {
            if case == "piers" {
                return DONGHO_PIERS.into();
            }
            let mut out = vec![];
            dongho_truss(&mut |a, x, y, b, u, v, w, h, color| out.push([a, x, y, b, u, v, w, h, color as f64]), input.bool());
            out.into()
        });
    }
}
