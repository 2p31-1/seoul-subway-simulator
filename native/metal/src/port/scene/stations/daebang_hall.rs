//! Daebang (137): the low glass hall south of the tracks, shared with the
//! Sillim Line, from photographs of its ways in of 2022 and 2024 on Commons.
//!
//! Glass from floor to ceiling stands under a deep fascia of silver plates.
//! The plan is OSM 1491725843 and way in 6 its node 9776619422, in map
//! coordinates. Heights are scaled by the doors. On the map a passage joins the
//! wing in the north to the rest. The main tracks of the Gyeongbu Line lie on
//! the ground there in the scenes of the local trains, so it is left open and
//! the wing keeps 3.4 m from them. Way in 7 is on no map and is not built.
use super::street_face::{StreetFace, board, chord, write};
use crate::canvas::css;
use crate::course::Frame;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;
use crate::scene::verge::verge_land;

const PANEL: Mat = mat("front-panel");
const SILVER: u32 = 0xb9bfc3;
const SEAM: u32 = 0x878e93;
const PANE: u32 = 0x587d8f;
const STEEL: u32 = 0xaab0b3;
/// Head of the glass, edge of the canopy and the higher edge behind it.
const HEAD: f64 = 3.1;
const EAVE: f64 = 4.3;
const TOP: f64 = 5.4;
/// Corners in the order in which each side runs from the left hand to the
/// right of somebody who faces it from outside.
const PLAN: [[f64; 2]; 22] = [
    [-4584.2, 5882.4],
    [-4592.8, 5882.2],
    [-4647.3, 5880.2],
    [-4654.4, 5877.],
    [-4662.1, 5893.7],
    [-4666.8, 5891.1],
    [-4668.9, 5896.6],
    [-4650., 5904.6],
    [-4639.4, 5904.3],
    [-4637.8, 5901.7],
    [-4632.3, 5903.9],
    [-4630.7, 5900.1],
    [-4629., 5895.9],
    [-4634.5, 5893.5],
    [-4634.4, 5892.1],
    [-4584.3, 5892.5],
    // The northern wing.
    [-4583.7, 5864.9],
    [-4550.5, 5863.6],
    [-4542.5, 5862.9],
    [-4542.3, 5859.3],
    [-4591.9, 5860.6],
    [-4591.9, 5865.2],
];
/// First corner of the wing.
const WING: usize = 16;
/// Side with way in 6.
const SIX: usize = 7;
const fn next(i: usize) -> usize {
    match i + 1 {
        WING => 0,
        22 => WING,
        n => n,
    }
}

fn side<const I: usize>(t: f64) -> Frame {
    chord(PLAN[I], PLAN[next(I)], t)
}
const SIDES: [fn(f64) -> Frame; 22] = [
    side::<0>,
    side::<1>,
    side::<2>,
    side::<3>,
    side::<4>,
    side::<5>,
    side::<6>,
    side::<7>,
    side::<8>,
    side::<9>,
    side::<10>,
    side::<11>,
    side::<12>,
    side::<13>,
    side::<14>,
    side::<15>,
    side::<16>,
    side::<17>,
    side::<18>,
    side::<19>,
    side::<20>,
    side::<21>,
];

pub fn daebang_hall(b: &Batch) {
    let Some(land) = verge_land(&b.course) else { return };
    let Some(ground) = land.ground.as_ref() else { return };
    // Four risers above the pavement in front of way in 6.
    let floor = ground(-4644.5, 5908.5) + 0.1 + 0.6;
    for (i, axis) in SIDES.into_iter().enumerate() {
        let ([px, pz], [qx, qz]) = (PLAN[i], PLAN[next(i)]);
        let half = js::hypot(&[qx - px, qz - pz]) / 2.;
        b.on_axis(axis, || {
            if let Some(mut f) = StreetFace::on_map(b) {
                f.level = floor;
                wall(&f, half, i == SIX);
                if i == SIX {
                    way_in(&f, half, [-0.4, 2.9], "6");
                }
            }
        });
    }
    // Flat roof a little below its edge.
    for part in [&PLAN[..WING], &PLAN[WING..]] {
        let mut plan: Vec<_> = part.iter().map(|&[x, z]| v2(x, z)).collect();
        for corners in triangulate_shape(&mut plan, &mut []) {
            let [p, q, r] = corners.map(|i| v3(plan[i].x, floor + TOP - 0.35, plan[i].y));
            b.quad(ROOF_DECK, p, q, r, r, 0x9aa0a2, 2.4);
        }
    }
}
fn wall(f: &StreetFace, half: f64, open: bool) {
    let span = [-half, half];
    if !open {
        f.glazing(span, 0., [0.1, HEAD], [1.5, 1.5], PANE, STEEL);
    }
    f.slab(PANEL, span, [-0.2, 0.02], [-2.2, 0.1], 0x8f9192);
    // Canopy edge, and the higher edge standing back from it.
    f.slab(PANEL, [-half - 0.5, half + 0.5], [-0.3, 0.55], [HEAD, EAVE], SILVER);
    f.slab(PANEL, span, [-0.4, -0.1], [EAVE, TOP], SILVER);
    for a in js::upto(-half + 1.35, half - 0.3, 1.35) {
        f.slab(Mat::BASE, [a - 0.012, a + 0.012], [0.55, 0.56], [HEAD, EAVE], SEAM);
        f.slab(Mat::BASE, [a - 0.012, a + 0.012], [-0.1, -0.09], [EAVE, TOP], SEAM);
    }
    f.slab(Mat::BASE, [-half, half], [0.55, 0.56], [HEAD + 0.6, HEAD + 0.615], SEAM);
    f.slab(Mat::DIM, span, [0.1, 0.2], [HEAD - 0.02, HEAD], 0xf0eee2);
}
/// Two pairs of glass doors between silver piers, with steps down to the
/// pavement, on a side that ends at `end`. `mid` and `half` along it.
fn way_in(f: &StreetFace, end: f64, [mid, half]: [f64; 2], number: &str) {
    let b = f.b;
    let (p, q) = (mid - half, mid + half);
    for bay in [[p, mid], [mid, q]] {
        let [l, r] = [bay[0] + 0.1, bay[1] - 0.1];
        f.doorway([l, r], 0., 2.45, STEEL);
        // Blue band seen across the glass at entrance 6 (#23767).
        let leaf = (r - l) / 2.;
        for x in [l, l + leaf] {
            f.slab(Mat::PAINT, [x + 0.07, x + leaf - 0.07], [0.074, 0.084], [1.32, 1.4], 0x386d9e);
        }
        f.glazing(bay, 0., [2.5, HEAD], [1.5, 0.7], PANE, STEEL);
    }
    for a in [p - 0.35, q + 0.35] {
        f.slab(PANEL, [a - 0.35, a + 0.35], [-0.1, 0.5], [-0.8, HEAD], SILVER);
    }
    // Glass to both ends of the side.
    for bay in [[-end, p - 0.7], [q + 0.7, end]] {
        if bay[1] - bay[0] > 0.3 {
            f.glazing(bay, 0., [0.1, HEAD], [1.5, 1.5], PANE, STEEL);
        }
    }
    let name = board(b, "daebang-way-in-6", [1280., 112.], 0.8, |pen, w, h| {
        pen.set_fill_style(css("#33383b"));
        pen.fill_rect(0., 0., w, h);
        for (x, color, text) in [(26., "#2a62b8", "137"), (112., "#5b7fc0", "S402")] {
            pen.set_fill_style(css(color));
            pen.fill_rect(x, h * 0.2, 76., h * 0.6);
            write(pen, text, [x + 8., h * 0.52], h * 0.32, "#ffffff", 60.);
        }
        write(pen, "대방", [w * 0.42, h * 0.52], h * 0.56, "#ffffff", w * 0.12);
        write(pen, "Daebang  大方", [w * 0.53, h * 0.54], h * 0.28, "#ffffff", w * 0.25);
        write(pen, number, [w * 0.95, h * 0.52], h * 0.64, "#f2b632", w * 0.05);
    });
    f.box_(Mat::PAINT, mid, 0.6, HEAD + 0.62, 4.7, 0.46, 0.1, 0x33383b);
    f.sign(name, mid, 0.66, HEAD + 0.62, 4.6, 0.4025);
    // Landing of 2 m, then granite steps as far as the ground lies lower.
    let deep = 2.;
    let foot = f.ground(mid, deep + 1.2);
    let n = js::max(0., js::min(6., js::round(-foot / 0.15)));
    f.slab(Mat::TILE, [p - 1., q + 1.], [0., deep], [foot - 0.3, 0.], 0xa7a39c);
    for i in js::range(1., n) {
        let y = -0.15 * i;
        f.slab(Mat::TILE, [p - 1., q + 1.], [deep + 0.33 * (i - 1.), deep + 0.33 * i], [foot - 0.3, y], 0x9d9992);
    }
    if n > 1. {
        let (a, far) = (mid + 0.3, deep + 0.33 * (n - 1.));
        f.rod([a, deep, 0.9], [a, far + 0.2, foot + 0.9], 0.025, 0xc7cbcc);
        f.pole(Mat::STEEL, a, deep, [0., 0.9], 0.025, 0xc7cbcc);
        f.pole(Mat::STEEL, a, far + 0.2, [foot, foot + 0.9], 0.025, 0xc7cbcc);
        for (key, [l, r], [u, v]) in landing_tiles(mid, half, deep, a) {
            let at = |x, z| f.at(x, z, 0.012);
            b.floor_quad(key, [at(l, u), at(r, u), at(r, v), at(l, v)], 0xffffff, 0.3);
        }
    }
}

/// Upper landing only. The right-hand approach and warning strip are
/// visible in #23767. Allow one tile per 0.3 m, clear of the centre rail.
fn landing_tiles(mid: f64, half: f64, deep: f64, rail: f64) -> [(Mat, [f64; 2], [f64; 2]); 3] {
    let warning = [deep - 0.45, deep - 0.15];
    let lane = mid + 0.1 + (half - 0.2) * 0.75;
    [
        (Mat::BUMPS, [mid - half - 0.55, rail - 0.15], warning),
        (Mat::BUMPS, [rail + 0.15, mid + half + 0.55], warning),
        (Mat::RIBS, [lane - 0.15, lane + 0.15], [0.14, warning[0]]),
    ]
}

#[cfg(test)]
#[test]
fn daebang_six_keeps_the_warning_row_clear_of_the_handrail() {
    let (mid, half, deep) = (-0.4, 2.9, 2.);
    let rail = mid + 0.3;
    let [(left, [a, b], row), (right, [c, d], other), (key, [l, r], [u, v])] = landing_tiles(mid, half, deep, rail);
    assert!(left == Mat::BUMPS && right == left && key == Mat::RIBS);
    assert!(a > mid - half - 1. && b < rail - 0.025 && c > rail + 0.025 && d < mid + half + 1.);
    assert!(row == other && v == row[0] && row[1] < deep && u > 0.11);
    assert!(c < l && r < d && (r - l - 0.3).abs() < 1e-8);
    assert!(l > mid + half / 2. + 0.045 && r < mid + half - 0.145);
}
