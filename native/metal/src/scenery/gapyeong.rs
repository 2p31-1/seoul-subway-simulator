//! P134–P135, Bukhangang. Source pins at 6b6dd1e: docs/photo-audit/northeast.md:8
//! (Commons north 48669552487, south 48902273341), docs/images/seoul/gapyeong.jpg
//! (+1670 m), src/scene/seoul-bridges.ts (edge beams, ribs and bearings).
//! Esri World Imagery z18 x223931..223935 y101279..101281: arch seats near
//! Seoul (48367,-28419) and (48478,-28467), projected onto the P134 leg.
//! Rounded chainages and proportions from the south view, not surveyed dimensions.
use super::{Frame, Land, Mesh, Route, axis, block, offset};
use std::ops::Range;

const WEST: f32 = 1532.;
const EAST: f32 = 1652.;
const TEAL: u32 = 0x167e79;
const FLANGE: u32 = 0x399e94;

// In the same tiles the narrow deck crosses uninterrupted water. The cover
// raster otherwise produces a chain of dry 32 m cells under the piers.
pub(super) fn channel(x: f32, z: f32) -> bool {
    (48135.0..48705.).contains(&x) && (z + 28443. + (x - 48422.) * 0.435).abs() < 38.
}

fn crossing(route: &Route) -> Option<(f32, Range<f32>)> {
    if !matches!(route.code.as_str(), "Kf" | "KfG") {
        return None;
    }
    let stop = |code| route.stops.iter().find(|s| s.code == code).map(|s| s.d);
    let origin = stop("P134")?;
    let leg = stop("P135")? - origin;
    // network.ts crossing fractions + spans() extensions include the dry viaduct.
    let a = origin + leg * 0.083;
    let b = origin + leg * 0.424;
    Some((origin, a.min(b) - 20.4..a.max(b) + 20.4))
}

pub(super) fn draw(m: &mut Mesh, route: &Route, land: &Land, start: f32, end: f32) -> Range<f32> {
    let Some((origin, range)) = crossing(route) else {
        return 0.0..0.0;
    };
    if range.end <= start || end <= range.start {
        return range;
    }
    let at = |s| origin + route.dir as f32 * s;
    let frame = |s| route.sample(at(s));
    let visible = |d| (start..end).contains(&d);
    let overlaps = |a: f32, b: f32| a.min(b) < end && a.max(b) > start;
    // The photographed approaches have roughly half the main span's pier pitch.
    // Work outwards from each arch seat, never placing a pier under the crown.
    let (west, east) = if route.dir > 0 {
        (range.start - origin, range.end - origin)
    } else {
        (origin - range.end, origin - range.start)
    };
    for (seat, limit) in [(WEST, west), (EAST, east)] {
        let bays = ((limit - seat).abs() / 56.).round() as i32;
        let panel = (limit - seat) / (bays * 8) as f32;
        for i in 0..=bays * 8 {
            let s = seat + panel * i as f32;
            if i % 8 == 0 && visible(at(s)) {
                pier(m, land, frame(s), i == 0);
            }
            if i < bays * 8 && overlaps(at(s), at(s + panel)) {
                let a = frame(s);
                let b = frame(s + panel);
                girder(m, a, b);
                for side in [-1., 1.] {
                    let p = |y| a.at(edge(a, side), y, 0.);
                    let q = |y| b.at(edge(b, side), y, 0.);
                    if i < 8 {
                        // Open slot between the deck and the rising lower chord.
                        let bottom = |n: i32| -5.2 + 2.65 * n as f32 / 8.;
                        m.beam(p(bottom(i)), q(bottom(i + 1)), 0.82, 1.2, TEAL);
                    } else {
                        m.beam(p(-2.33), q(-2.33), 0.54, 1.52, 0x286e69);
                        m.beam(p(-3.08), q(-3.08), 0.81, 0.14, TEAL);
                    }
                }
            }
        }
    }
    for i in 0..24 {
        let s = WEST + 5. * i as f32;
        if overlaps(at(s), at(s + 5.)) {
            arch(m, frame(s), frame(s + 5.), i);
        }
    }
    range
}

fn edge(f: Frame, side: f32) -> f32 {
    offset(f) * 0.5 + side * (f.gap * 0.5 + 2.93)
}

fn girder(m: &mut Mesh, a: Frame, b: Frame) {
    for side in [-1., 1.] {
        let (x, u) = (edge(a, side), edge(b, side));
        let p = |y| a.at(x, y, 0.);
        let q = |y| b.at(u, y, 0.);
        m.beam(p(-0.7), q(-0.7), 0.36, 1.95, TEAL);
        m.beam(p(0.32), q(0.32), 0.64, 0.11, FLANGE);
        let mid = (b.p - a.p).dot(a.f) * 0.5;
        block(m, a, [x, -0.68, mid], [0.56, 1.9, 0.1], 0x185c59);
    }
}

fn arch(m: &mut Mesh, a: Frame, b: Frame, i: i32) {
    girder(m, a, b);
    let height = |n: i32| 13.6 - 18.5 * ((n - 12) as f32 / 12.).powi(2);
    let (h, k) = (height(i), height(i + 1));
    for side in [-1., 1.] {
        let (x, u) = (edge(a, side), edge(b, side));
        m.beam(a.at(x, h, 0.), b.at(u, k, 0.), 1.05, 1.86, TEAL);
        m.beam(
            a.at(x, h + 0.91, 0.),
            b.at(u, k + 0.91, 0.),
            1.17,
            0.13,
            FLANGE,
        );
        if i % 2 == 0 && (4..=20).contains(&i) {
            block(m, a, [x, h * 0.5, 0.], [0.61, h, 0.84], TEAL);
            for y in [0.56, h - 0.97] {
                block(m, a, [x, y, 0.], [0.81, 0.72, 1.2], FLANGE);
            }
        }
    }
    if i % 2 == 0 && h > 8.5 {
        m.beam(
            a.at(edge(a, -1.), h, 0.),
            a.at(edge(a, 1.), h, 0.),
            0.68,
            0.73,
            TEAL,
        );
    }
}

fn pier(m: &mut Mesh, land: &Land, f: Frame, seat: bool) {
    let mid = offset(f) * 0.5;
    let p = axis(f);
    let top = if seat { -6.1 } else { -3.45 };
    let foot = (land.ground(p.x, p.z) - p.y - 1.).min(top - 2.);
    block(
        m,
        f,
        [mid, (foot + top - 1.) * 0.5, 0.],
        [7.7, top - 1. - foot, 3.6],
        0xb0ada2,
    );
    block(m, f, [mid, top - 0.5, 0.], [12., 1., 4.3], 0xbab7ac);
    block(m, f, [mid, foot + 0.65, 0.], [9., 1.5, 5.], 0x716e64);
    for side in [-1., 1.] {
        let x = edge(f, side);
        block(m, f, [x, top + 0.19, 0.], [1.38, 0.4, 1.68], 0x495352);
        if seat {
            block(m, f, [x, -3.68, 0.], [1.37, 4.23, 2.8], TEAL);
        }
    }
}

#[test]
fn both_services_share_one_open_air_arch_before_the_web_view() {
    let mut count = 0;
    for route in Route::catalog() {
        let Some((origin, range)) = crossing(&route) else {
            continue;
        };
        count += 1;
        let at = |s| origin + route.dir as f32 * s;
        for s in [WEST, EAST, 1670.] {
            assert!(range.contains(&at(s)));
            assert!(!route.sample(at(s)).tunnel);
        }
        let centre = axis(route.sample(at((WEST + EAST) * 0.5)));
        assert!(channel(centre.x, centre.z));
        assert!((centre.x - 48422.).abs() < 6. && (centre.z + 28443.).abs() < 6.);
        assert!(!route.sample(range.start).tunnel && !route.sample(range.end).tunnel);
    }
    assert_eq!(count, 4);
}
