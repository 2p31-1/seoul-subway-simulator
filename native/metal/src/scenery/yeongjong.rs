use super::{ASPHALT, Frame, Mesh, Route, block, offset, strip};
use std::ops::Range;

const SPLIT: f32 = 3280.;

// Local metres from the Cheongna portal towards the island, as in
// src/scene/yeongjong.ts. The north road climbs over AREX on the approach.
fn road(t: f32, side: f32) -> (f32, f32) {
    let ease = |a: f32, b: f32| {
        let u = ((t - a) / (b - a)).clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    if side < 0. {
        (-11.2 - 65. * ease(SPLIT, 4110.), 0.)
    } else {
        (
            11.2 + 29. * ease(SPLIT, 3640.) - 74. * ease(3640., 4320.),
            9.65 * ease(3500., 3930.),
        )
    }
}

// Return the shared double-deck stretch in route metres. Water tiles alone
// leave holes in the upper road above shoals and reclaimed ground.
pub(super) fn lower_decks(m: &mut Mesh, route: &Route, start: f32, end: f32) -> Range<f32> {
    if route.code != "Ke" {
        return 0.0..0.;
    }
    let Some(stop) = route.stops.iter().find(|s| s.code == "A071") else {
        return 0.0..0.;
    };
    let dir = route.dir as f32;
    let origin = stop.d + dir * 1670.;
    let local = |d: f32| ((d - origin) * dir).clamp(0., 4420.);
    let (p, q) = (local(start), local(end));
    let (lo, hi) = (p.min(q), p.max(q));
    if lo >= hi {
        return 0.0..0.;
    }

    // Anchor posts and paint to the bridge, not the moving window.
    let frame = |t| route.sample(origin + dir * t);
    for i in (lo / 4.).floor() as i32..(hi / 4.).ceil() as i32 {
        let t = i as f32 * 4.;
        let (u, v) = (t.max(lo), (t + 4.).min(hi));
        let (a, b) = (frame(u), frame(v));
        for side in [-1., 1.] {
            let centre = |f: Frame, d| {
                let (x, y) = road(d, side);
                (offset(f) * 0.5 + dir * x, y)
            };
            let (x, y) = centre(a, u);
            let (r, z) = centre(b, v);
            let mut face = |dx, dy, w, h, color| {
                strip(
                    m,
                    a,
                    b,
                    x + dir * dx,
                    r + dir * dx,
                    y + dy,
                    z + dy,
                    dir * w,
                    h,
                    color,
                )
            };
            face(5.15, -0.04, -10.3, 0., ASPHALT | 0x555658);
            face(-5.15, -1.625, 10.3, 0., 0x4d667f);
            if i % 3 == 1 {
                face(0.075, -0.026, -0.15, 0., 0xd6dcd8);
            }
            // Open rails leave the train visible from both lanes:
            // commons.wikimedia.org/wiki/File:Yeongjong_Grand_Bridge_AREX.jpg
            for edge in [-1., 1.] {
                let s = edge * side;
                face(s * 5.15, -1.625, 0., 1.585, 0x4d667f);
                let line = if edge < 0. { 0xe9ac37 } else { 0xd6dcd8 };
                face(s * 4.15 + 0.07, -0.026, -0.14, 0., line);
                for level in [0.39, 0.83] {
                    face(s * 4.82, level - 0.065, 0., 0.13, 0x9ba7ac);
                }
            }
            if u == t {
                for s in [-1., 1.] {
                    block(
                        m,
                        a,
                        [x + s * 4.82, y + 0.42, 0.],
                        [0.12, 1.03, 0.12],
                        0x9ba7ac,
                    );
                }
            }
        }
    }
    let split = origin + dir * SPLIT;
    origin.min(split)..origin.max(split)
}

#[test]
fn roads_clear_both_tracks_and_the_wire_at_the_flyover() {
    let routes = Route::catalog();
    let runs: Vec<_> = routes.iter().filter(|r| r.code == "Ke").collect();
    assert_eq!(runs.len(), 2);
    for route in runs {
        let stop = route.stops.iter().find(|s| s.code == "A071").unwrap();
        let at = |t| stop.d + route.dir as f32 * (1670. + t);
        let span = lower_decks(&mut Mesh::default(), route, 0., route.length);
        assert_eq!(span.end - span.start, SPLIT);
        for t in 0..=4420 {
            let f = route.sample(at(t as f32));
            for side in [-1., 1.] {
                let (x, y) = road(t as f32, side);
                assert!(
                    x.abs() - 5.15 >= super::width(f) || y - 1.625 > f.wire + 1.,
                    "t={t}"
                );
            }
        }
    }
}
