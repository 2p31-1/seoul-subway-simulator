//! U119 (44754, 44740). Platform end seen from the guideway. The raised
//! cap, ribbed covers, grille and inspection ladder break up the standard
//! blue arch. Datum is the guideway centre at the end of the shed.
use super::{Batch, Frame, Lod, Vector3, ribbon, sheet};

// The mapped pair at Saemal spreads wider than the nominal 3.86 m.
// Place the inner face relative to the midpoint of the two tracks.
const INNER: f64 = 3.90;
const WIDTH: f64 = 1.10;
const BAY: f64 = INNER + WIDTH * 0.5;
const FIN: f64 = INNER + WIDTH + 0.15;

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let blue = 0x6fb3cf;
    let light = 0xa3cfdf;
    let crown = |x: f64| 7.03 - 2.05 * (x / 8.).powi(2);
    // The shallow second hump sits on the rooflight, outside the soffit.
    for i in 0..6 {
        let x = -1.18 + 2.36 * i as f64 / 6.;
        let u = x + 2.36 / 6.;
        let high = |q: f64| 7.58 - 0.21 * (q / 1.18).powi(2);
        sheet(&f, [[x, 6.94, 0.16], [u, 6.94, 0.16], [u, high(u), 0.16], [x, high(x), 0.16]], 0x72b1cc);
        sheet(&f, [[x, high(x), 0.16], [u, high(u), 0.16], [u, high(u), -0.68], [x, high(x), -0.68]], 0x879ca5);
        ribbon(&f, [x, high(x)], [u, high(u)], 0.167, 0.048, 0.074, light);
    }
    // Preserve the open running envelope. The vertical fins stop well
    // outside the train paths, and the lower end of each is recessed.
    for s in [-1., 1.] {
        for i in 0..7 {
            let x = 8. * i as f64 / 7.;
            let u = x + 8. / 7.;
            let (y, v) = (crown(x), crown(u));
            ribbon(&f, [s * x, y - 0.24], [s * u, v - 0.24], 0., 0.69, 0.28, blue);
            if lod == Lod::Near {
                ribbon(&f, [s * u, v - 0.58], [s * u, v + 0.08], 0.152, 0.023, 0.038, 0x487d94);
            }
        }
        f.block(s * FIN, 3.07, 0.046, 0.31, 6.14, 0.62, blue);
        let x = FIN + 0.155;
        let u = 7.325;
        f.block(s * (x + u) * 0.5, 2.15, -0.13, u - x, 4.3, 0.26, 0xbdc3c6);
        sheet(&f, [[s * x, 4.3, 0.], [s * u, 4.3, 0.], [s * u, crown(u) - 0.37, 0.], [s * x, crown(x) - 0.37, 0.]], 0xb5bdc1);
        f.block(s * BAY, 4.58, -0.09, WIDTH, 3.20, 0.35, 0xb3b7b8);
        f.block(s * BAY, 1.5, -0.54, WIDTH, 3., 0.21, 0x3a4145);
        f.block(s * BAY, 1.05, -0.39, 0.87, 1.82, 0.12, 0x465565);
        // A soffit and a return close the step back to the lower grille.
        f.block(s * BAY, 2.965, -0.373, WIDTH - 0.014, 0.10, 0.36, 0x87949a);
        f.block(s * FIN, 1.495, -0.414, 0.32, 2.99, 0.354, 0x758a97);
        for i in 0..3 {
            f.face(s * (x + u) * 0.5, 1.22 + 1.27 * i as f64, 0.011, u - x - 0.01, 0.031, 0x717d86);
        }
        if lod == Lod::Near {
            for i in 0..7 {
                f.face(s * BAY, 3.12 + 0.46 * i as f64, 0.10, WIDTH, 0.027, 0x848b8f);
            }
            f.face(s * FIN, 3.07, 0.37, 0.069, 6.12, light);
        }
    }
    // Ladder on the left and a recessed utility panel on the right.
    f.block(BAY, 2.62, -0.397, 1.04, 0.65, 0.13, 0xad945c);
    let ladder = -BAY - 0.20;
    for x in [ladder - 0.29, ladder + 0.29] {
        f.block(x, 3.64, 0.429, 0.049, 7.28, 0.062, 0xc4c7bf);
        for y in [0.55, 3.79, 6.05] {
            f.block(x, y, -0.034, 0.047, 0.05, 0.964, 0x9ca3a4);
        }
    }
    let n = if lod == Lod::Near { 23 } else { 10 };
    for i in 0..n {
        f.block(ladder, 0.31 + i as f64 * 6.78 / n as f64, 0.43, 0.58, 0.037, 0.037, 0xa0a9a9);
    }
}

#[test]
fn both_tracks_clear_the_grilles_and_ladder() {
    use crate::geom::{Matrix4, v3};
    use crate::model::Shape;
    // Local straight-section estimate. The widest sampled section within
    // 20 m of the station centre measures 5.23 m. Include the 3 mm trim.
    const TRAIN_EDGE: f64 = (5.23 + 2.076) * 0.5 + 0.003;
    let fixture = crate::scene::storefronts::testing::batch();
    for lod in [Lod::Near, Lod::Mid] {
        let b = Batch::new(&fixture.course, &fixture.kit, "Saemal");
        front(&b, v3(0., 0., 0.), 0., lod);
        let mut nearest = [f64::INFINITY; 2];
        for draw in &b.finish().draws {
            let Shape::Standard(g) = &draw.shape else { panic!("unexpected station geometry") };
            let count = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() };
            for i in 0..draw.instances.len().max(1) {
                let m = draw.instances.get(i).map_or_else(Matrix4::new, |ins| ins.matrix());
                for j in (0..count).step_by(3) {
                    let tri = [j, j + 1, j + 2].map(|k| {
                        let idx = g.indices.get(k).map_or(k, |&index| index as usize);
                        *g.vertices[idx].p().apply_matrix4(m)
                    });
                    if tri.iter().all(|q| q.y > 3.483) {
                        continue;
                    }
                    // A triangle joining opposite cheeks also blocks the opening.
                    let side = usize::from(tri[0].x > 0.);
                    let sign = if side == 0 { -1. } else { 1. };
                    for q in tri {
                        nearest[side] = nearest[side].min(sign * q.x);
                    }
                }
            }
        }
        for x in nearest {
            assert!((x - INNER).abs() < 1e-4 && x - TRAIN_EDGE >= 0.243, "{lod:?} {x}");
        }
    }
}
