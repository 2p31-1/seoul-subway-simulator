//! Outer windows and train sheds, looking along the platform with the doors on the left.
//! https://commons.wikimedia.org/wiki/File:20260730_신대방역_승강장.jpg
//! https://commons.wikimedia.org/wiki/File:20250730_구로디지털단지역_승강장.jpg
use super::{Frame, GRANITE, LIT, Mesh, TILE, block, circle_column, strip};
use crate::mesh::GLASS;

pub(super) fn pitch(roof: f32, deck: f32, d: f32) -> f32 {
    roof - 0.84 + 0.31 * (deck - d)
}

// Approximate access locations on the two alignments. Use a single empty
// bay between the shared benches, with the boarding aisle clear to 3 m.
fn access_bay<const GURO: bool>(a: Frame, post: bool) -> bool {
    !post
        && if GURO {
            (a.p.x + 6711.).abs() < 4.5
        } else {
            (a.p.z - 8675.).abs() < 3.
        }
}

fn lift(m: &mut Mesh, a: Frame, x: f32, floor: f32) {
    // Glass lift enclosure, stainless corner guards and paired door leaves.
    let metal = 0x939491;
    let glass = GLASS | 0x93b5b4;
    for side in [-1., 1.] {
        let z = 2.5 + side * 1.24;
        for dx in [-1.05, 1.05] {
            block(m, a, [x + dx, floor + 1.46, z], [0.14, 2.92, 0.14], metal);
        }
        block(m, a, [x, floor + 1.44, z], [1.96, 2.48, 0.04], glass);
        let face = x + side * 1.05;
        for dz in [-0.58, 0.58] {
            block(
                m,
                a,
                [face, floor + 1.44, 2.5 + dz],
                [0.04, 2.48, 1.12],
                glass,
            );
        }
        block(m, a, [face, floor + 1.44, 2.5], [0.08, 2.48, 0.06], metal);
    }
    block(m, a, [x, floor + 0.1, 2.5], [2.22, 0.2, 2.62], metal);
    block(m, a, [x, floor + 2.8, 2.5], [2.28, 0.24, 2.68], 0x686964);
}

fn stair_rail(m: &mut Mesh, a: Frame, x: f32, floor: f32) {
    // Only the above-deck stone parapet and handrail here. The shared
    // platform slab has no cut-out for the descending flight.
    let end = if a.f.x < 0. { 4.54 } else { 0.46 };
    block(
        m,
        a,
        [x, floor + 0.44, end],
        [1.86, 0.88, 0.22],
        GRANITE | 0xb4aca1,
    );
    block(
        m,
        a,
        [x, floor + 0.92, end],
        [1.82, 0.08, 0.26],
        GRANITE | 0xe2dad0,
    );
    for dx in [-1.04, 1.04] {
        block(
            m,
            a,
            [x + dx, floor + 0.44, 2.5],
            [0.22, 0.88, 4.3],
            GRANITE | 0xb4aca1,
        );
        block(
            m,
            a,
            [x + dx, floor + 0.92, 2.5],
            [0.26, 0.08, 4.34],
            GRANITE | 0xe2dad0,
        );
        for z in [0.52, 2.5, 4.48] {
            block(
                m,
                a,
                [x + dx, floor + 1.03, z],
                [0.045, 0.14, 0.045],
                0x898c89,
            );
        }
        block(
            m,
            a,
            [x + dx, floor + 1.12, 2.5],
            [0.07, 0.06, 4.2],
            0xbec1bf,
        );
    }
}

pub(super) fn bay<const GURO: bool>(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    post: bool,
) {
    let x = |d| edge + s * d;
    let top = |d| pitch(roof, deck, d);
    let run = |m: &mut Mesh, d, y, w, h, color| {
        m.beam(a.at(x(d), y, 0.), b.at(x(d), y, 0.), w, h, color);
    };
    let wall = x(deck);
    let sill = floor + 1.;
    let eave = top(deck);
    let head = eave - if GURO { 1.23 } else { 0.76 };
    let steel = if GURO { 0x397459 } else { 0xbab6a5 };
    let sash = if GURO { 0x725f55 } else { 0xc8c1b9 };
    let panel = if GURO { 0x98a19b } else { 0xd7bfb6 };
    let face = wall - s * 0.035;
    strip(m, a, b, face, face, floor, floor, 0., 1., TILE | panel);
    strip(
        m,
        a,
        b,
        wall,
        wall,
        sill,
        sill,
        0.,
        head - sill,
        GLASS | 0xd4e6eb,
    );
    run(m, deck - 0.06, sill, 0.24, 0.09, sash);
    run(m, deck, sill + 0.64, 0.1, 0.06, sash);
    for i in 0..4 {
        let at = |y| a.at(wall, y, 0.).lerp(b.at(wall, y, 0.), i as f32 / 4.);
        m.beam(at(sill), at(head), 0.075, 0.075, sash);
    }
    strip(
        m,
        a,
        b,
        wall,
        wall,
        head,
        head,
        0.,
        eave - head,
        if GURO { 0x423b38 } else { panel },
    );
    if GURO {
        // Deep brown ventilation blades over the smaller window lights.
        for i in 0..10 {
            run(
                m,
                deck - 0.045,
                head + 0.065 + i as f32 * 0.12,
                0.1,
                0.075,
                sash,
            );
        }
    }
    run(m, deck, head, 0.16, 0.1, sash);

    // Split at the track centre; both halves follow the same ridge on curves.
    let ridge = -1.61 - a.gap * 0.5;
    let light = if GURO { (0.8, 2.96) } else { (1.7, 4.48) };
    let sheet = if GURO { 0x43454a } else { 0x998f82 };
    for (l, r, color) in [
        (ridge, light.0, sheet),
        (light.0, light.1, GLASS | 0xf5edcd),
        (light.1, deck, sheet),
    ] {
        strip(
            m,
            a,
            b,
            x(l),
            x(l),
            top(l),
            top(l),
            s * (r - l),
            top(r) - top(l),
            color,
        );
    }
    // Only one half owns the shared longitudinal ridge beam.
    if s > 0. {
        run(m, ridge, top(ridge) - 0.065, 0.13, 0.14, steel);
    }
    for d in [-1.4, light.0, light.1, deck] {
        run(m, d, top(d) - 0.065, 0.13, 0.14, steel);
    }
    let joint = |d, drop| a.at(x(d), top(d) - drop, 0.);
    m.beam(joint(ridge, 0.16), joint(deck, 0.16), 0.2, 0.32, steel);
    if !GURO {
        // Sindaebang's open triangular web under the pale rafters.
        let node = |i| {
            let d = ridge + (deck - ridge) * i as f32 / 10.;
            joint(d, if i % 2 == 0 { 0.78 } else { 0.23 })
        };
        m.beam(node(0), node(10), 0.11, 0.11, steel);
        for i in 0..10 {
            m.beam(node(i), node(i + 1), 0.075, 0.075, steel);
        }
    }
    // Keep the aisle clear: support the rafters at the window line.
    let pier = deck - 0.28;
    if access_bay::<GURO>(a, post) {
        let centre = x(deck - 1.73);
        if GURO {
            stair_rail(m, a, centre, floor);
        } else {
            lift(m, a, centre, floor);
        }
    }
    if post {
        circle_column(m, a, x(pier), floor, 0.26, eave - floor, panel);
        m.beam(
            a.at(x(pier), eave - 1.16, 0.),
            joint(pier - 1.23, 0.23),
            0.16,
            0.19,
            steel,
        );
    }
    for d in [0.38, 3.74] {
        let y = top(d) - 1.03;
        m.beam(joint(d, 0.2), joint(d, 1.03), 0.04, 0.04, steel);
        run(m, d, y, 0.19, 0.12, 0x58595a);
        run(m, d, y - 0.08, 0.13, 0.05, LIT | 0xfff9eb);
    }
}

#[test]
fn access_avoids_benches_and_suspended_signs() {
    for route in super::Route::catalog().iter().filter(|r| r.code == "K2") {
        for code in ["231", "232"] {
            let stop = route.stops.iter().find(|s| s.code == code).unwrap();
            let first = ((stop.d - stop.length * 0.5) / 5.).round() * 5.;
            let mut count = 0;
            for i in 0..(stop.length / 5.) as i32 {
                let a = route.sample(first + i as f32 * 5.);
                let post = i % 2 == 0;
                let access = if code == "232" {
                    access_bay::<true>(a, post)
                } else {
                    access_bay::<false>(a, post)
                };
                if access {
                    assert!(!matches!(i % 8, 2 | 3));
                    count += 1;
                }
            }
            assert_eq!(count, 1, "{code} {}", route.dir);
        }
    }
}
