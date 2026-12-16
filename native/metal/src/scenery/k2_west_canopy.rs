//! Side canopies at Daerim and Dangsan. Keep the two lamp runs and separate
//! platform roofs of openStation.ts. Window heads, braces and roof lights
//! follow these platform views (dimensions and bay spacing are estimates):
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-233-Daerim-station-platform-20181121-112312.jpg
//! https://commons.wikimedia.org/wiki/File:20260730_2호선_당산역_승강장.jpg
use super::{Frame, LIT, Mesh, TILE, block, strip};
use crate::mesh::GLASS;

pub(super) fn pitch(roof: f32, inset: f32) -> f32 {
    roof - 0.24 * inset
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
    _post: bool,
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
    wall(m, 0.025, floor, 1., TILE | 0xddd9c6);
    wall(m, 0., sill, head - sill, GLASS | 0xc4dadd);
    run(m, deck - 0.06, sill, 0.2, 0.07, sash);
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
        m.beam(point(deck, sill), point(deck, head), 0.065, 0.07, sash);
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
