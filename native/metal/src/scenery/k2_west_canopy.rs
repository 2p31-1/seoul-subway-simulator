//! Side canopies at Daerim and Dangsan. Keep the two lamp runs and separate
//! platform roofs of openStation.ts. Window heads, braces and roof lights
//! follow these platform views (dimensions and bay spacing are estimates):
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-233-Daerim-station-platform-20181121-112312.jpg
//! https://commons.wikimedia.org/wiki/File:20260730_2호선_당산역_승강장.jpg
use super::{Frame, GRANITE, LIT, Mesh, TILE, block, level, strip};
use crate::mesh::GLASS;

pub(super) fn pitch(roof: f32, inset: f32) -> f32 {
    roof - 0.24 * inset
}

// The photographed transfer opening is below the louvres, not a break in
// the canopy. Approximate the southern access by the nearest non-bench bay
// on either alignment (station centre z ≈ 3455, north is negative z).
fn transfer_bay(a: Frame, post: bool) -> bool {
    !post && (a.p.z - 3488.).abs() < 4.2
}

fn transfer(m: &mut Mesh, a: Frame, b: Frame, wall: f32, s: f32, floor: f32, head: f32) {
    // Recess the landing behind the mint columns; don't leave an open edge
    // looking down onto the street. The landing depth is not surveyed.
    let rear = wall + s * 2.8;
    level(m, a, b, wall, rear, floor, GRANITE | 0xc8c6bc);
    level(m, a, b, wall, rear, head, 0x716d64);
    strip(
        m,
        a,
        b,
        rear,
        rear,
        floor,
        floor,
        0.,
        head - floor,
        TILE | 0x86847b,
    );
    for f in [a, b] {
        m.quad(
            f.at(wall, floor, 0.),
            f.at(rear, floor, 0.),
            f.at(rear, head, 0.),
            f.at(wall, head, 0.),
            TILE | 0xb9b8ad,
        );
    }
    let point = |t: f32, y| a.at(wall, y, 0.).lerp(b.at(wall, y, 0.), t);
    for t in [0.28, 0.72] {
        m.beam(
            point(t, head - 0.04),
            point(t, head - 0.04) + a.r * s * 2.5,
            0.13,
            0.06,
            LIT | 0xfff5de,
        );
    }
    // The black fascia continues under the yellow exit field. Lettering
    // faces the aisle on both platforms, including on the return journey.
    let right = -a.f * s;
    let centre = point(0.5, head + 0.16) - a.r * s * 0.16;
    m.cuboid(centre, right, a.up, a.r, [4.4, 0.51, 0.24].into(), 0x191b1c);
    let face = centre - a.r * s * 0.13;
    m.cuboid(
        face + right * 1.28,
        right,
        a.up,
        a.r,
        [1.65, 0.41, 0.025].into(),
        LIT | 0xffbe26,
    );
    for (t, text, w, ink) in [
        (-1.46, "9호선", 0.85, LIT | 0xdaba77),
        (-0.33, "갈아타는 곳", 1.16, LIT | 0xf2f1ed),
        (1.28, "나가는 곳", 1.14, 0x17191c),
    ] {
        crate::fonts::lettering(
            m,
            crate::fonts::seoul(),
            text,
            face + right * t - a.r * s * 0.023,
            right,
            a.up,
            w,
            0.23,
            ink,
            22.,
        );
    }
}

// Daerim's pale paving grid surrounds groups of dark squares. Use crossing
// bands rather than a separate mesh for every tile. Stay below tactile pads.
fn paving(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, deck: f32, floor: f32) {
    let x = |t| edge + s * t;
    let y = floor + 0.005;
    level(m, a, b, x(0.85), x(deck), y, GRANITE | 0x908987);
    for i in 0..13 {
        let t = 0.85 + i as f32 * 0.4;
        level(m, a, b, x(t), x(t + 0.08), y + 0.002, GRANITE | 0xe8dfce);
    }
    let p = |t, u| a.at(x(t), y + 0.004, 0.).lerp(b.at(x(t), y + 0.004, 0.), u);
    for i in 0..12 {
        let u = i as f32 / 12.;
        m.quad(
            p(0.85, u),
            p(0.85, u + 0.016),
            p(deck, u + 0.016),
            p(deck, u),
            GRANITE | 0xe8dfce,
        );
    }
}

pub(super) fn bay<const DANGSAN: bool>(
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
    let x = |t: f32| edge + s * t;
    let run = |m: &mut Mesh, t, y, w, h, color| {
        m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, color);
    };
    let wall = |m: &mut Mesh, inset, y, h, color| {
        let u = x(deck - inset);
        strip(m, a, b, u, u, y, y, 0., h, color);
    };
    let sill = floor + 1.;
    let head = floor + if DANGSAN { 2.56 } else { 2.41 };
    let eave = pitch(roof, deck);
    let sash = if DANGSAN { 0x686e70 } else { 0x463f3d };
    if !DANGSAN {
        paving(m, a, b, edge, s, deck, floor);
    }
    let opening = DANGSAN && transfer_bay(a, post);
    if opening {
        transfer(m, a, b, x(deck), s, floor, head);
    } else {
        wall(m, 0.025, floor, 1., TILE | 0xddd9c6);
        wall(m, 0., sill, head - sill, GLASS | 0xc4dadd);
        run(m, deck - 0.06, sill, 0.2, 0.07, sash);
    }
    run(m, deck, head, 0.12, 0.09, sash);
    // The louvres tilt inwards above the windows and meet the rafters.
    let jamb = deck - 0.24;
    strip(
        m,
        a,
        b,
        x(deck),
        x(deck),
        head,
        head,
        -s * 0.24,
        eave - head,
        0x68655e,
    );
    for i in 1..11 {
        let u = i as f32 / 11.;
        run(
            m,
            deck - 0.24 * u,
            head + (eave - head) * u,
            0.14,
            0.055,
            0xd3ceba,
        );
    }
    for i in 1..6 {
        let point = |t, y| a.at(x(t), y, 0.).lerp(b.at(x(t), y, 0.), i as f32 / 6.);
        if !opening {
            m.beam(point(deck, sill), point(deck, head), 0.065, 0.07, sash);
        }
        m.beam(point(deck, head), point(jamb, eave), 0.055, 0.09, 0xb2ad9c);
    }

    // Track-side translucent strip between two dark sheet sections.
    let steel = if DANGSAN { 0x90989a } else { 0xc3c6b5 };
    let lip = -0.34;
    let light_end = if DANGSAN { 2.45 } else { 2.12 };
    for (l, r, color) in [
        (lip, 0.44, 0x484a4e),
        (0.44, light_end, GLASS | 0xfff5da),
        (light_end, deck, 0x57585c),
    ] {
        let y = pitch(roof, l);
        strip(
            m,
            a,
            b,
            x(l),
            x(l),
            y,
            y,
            x(r) - x(l),
            pitch(roof, r) - y,
            color,
        );
        if l != lip {
            run(m, l, y - 0.08, 0.12, 0.17, steel);
        }
    }
    run(m, lip, pitch(roof, lip) - 0.14, 0.15, 0.31, 0x337867);
    for t in [3.45, 4.68, jamb] {
        run(m, t, pitch(roof, t) - 0.05, 0.09, 0.11, steel);
    }
    let joint = |t, drop| a.at(x(t), pitch(roof, t) - drop, 0.);
    m.beam(joint(lip, 0.18), joint(jamb, 0.18), 0.17, 0.27, steel);
    m.beam(joint(lip, 0.31), joint(jamb, 0.31), 0.26, 0.035, steel);

    // Wall posts leave the aisle clear. Dangsan has a mint lower jacket
    // and a deeper knee; Daerim has pale flanges and a short diagonal.
    let h = eave - floor;
    block(m, a, [x(jamb), floor + h * 0.5, 0.], [0.4, h, 0.32], steel);
    if DANGSAN {
        block(
            m,
            a,
            [x(jamb), floor + 1.19, 0.],
            [0.46, 2.38, 0.39],
            0xa1c5b6,
        );
        m.beam(
            joint(jamb, 1.04),
            joint(jamb - 1.23, 0.26),
            0.21,
            0.21,
            steel,
        );
    } else {
        block(
            m,
            a,
            [x(jamb - 0.21), floor + h * 0.5, 0.],
            [0.05, h, 0.46],
            0xd9d9ca,
        );
        m.beam(
            joint(jamb, 0.88),
            joint(jamb - 0.81, 0.26),
            0.14,
            0.15,
            steel,
        );
    }
    for t in [1.08, deck - 1.08] {
        let y = pitch(roof, t) - 0.43;
        run(m, t, y, 0.2, 0.1, 0x83878b);
        run(m, t, y - 0.075, 0.15, 0.05, LIT | 0xdce8f9);
        block(m, a, [x(t), y + 0.08, 0.], [0.045, 0.17, 0.045], steel);
    }
}

#[test]
fn transfer_replaces_one_window_bay_per_face() {
    for route in super::Route::catalog().iter().filter(|r| r.code == "K2") {
        let stop = route.stops.iter().find(|s| s.code == "237").unwrap();
        let first = ((stop.d - stop.length * 0.5) / 5.).round() * 5.;
        let openings = (0..42)
            .filter(|&i| transfer_bay(route.sample(first + i as f32 * 5.), i % 2 == 0))
            .count();
        assert_eq!(openings, 1);
    }
}

#[test]
fn glass_closes_the_outer_wall_and_lights_the_boarding_edge() {
    use super::{OUTDOOR_ROOF, Route, canopy_sign, platform_bay};
    use glam::Vec3;

    let deck = 6.01;
    for route in Route::catalog().iter().filter(|r| r.code == "K2") {
        for code in ["233", "237"] {
            let stop = route.stops.iter().find(|s| s.code == code).unwrap();
            let a = route.sample(stop.d);
            let b = route.sample(stop.d + 5.);
            let draw = platform_bay("K2", code).unwrap();
            let (y, rods) = canopy_sign(code, deck, OUTDOOR_ROOF, a.gap);
            for (t, mount) in rods {
                assert_eq!(mount, pitch(OUTDOOR_ROOF, t));
                assert!(mount > y + 0.39);
            }
            for s in [-1., 1.] {
                let mut m = Mesh::default();
                draw(&mut m, a, b, 0., s, deck, 1.13, OUTDOOR_ROOF, false);
                let glazed = |t, y| {
                    m.glazing.iter().any(|&i| {
                        let v = &m.vertices[i as usize];
                        let p = Vec3::from_slice(bytemuck::cast_slice(std::slice::from_ref(v)));
                        p.distance(a.at(s * t, y, 0.)) < 0.01
                    })
                };
                assert!(glazed(deck, 2.13));
                assert!(glazed(0.44, pitch(OUTDOOR_ROOF, 0.44)));
            }
        }
    }
}
