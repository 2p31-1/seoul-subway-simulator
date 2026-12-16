//! Yongdap (K2S 211-1), platform looking towards Sindap.
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-211-1-Yongdap-station-platform-20181122-101700.jpg
use super::{Frame, LIT, Mesh, REFLECT, block, level, strip};
use crate::mesh::GLASS;

const CREAM: u32 = 0xd9d5bf;
const SASH: u32 = REFLECT | 0x9f988a;

pub(super) fn bay(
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
    let x = |t| edge + s * t;
    let run = |m: &mut Mesh, t, y, w, h, color| {
        m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, color);
    };

    // Tall windows above the shared low wall, with a deep silver sill.
    let sill = floor + 1.;
    let head = roof - 1.08;
    let wall = x(deck);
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
        GLASS | 0xc6d3d4,
    );
    run(m, deck, sill + 0.065, 0.24, 0.13, SASH);
    run(m, deck, sill + 0.82, 0.09, 0.065, SASH);
    for i in 0..4 {
        let t = i as f32 / 4.;
        let point = |y| a.at(wall, y, 0.).lerp(b.at(wall, y, 0.), t);
        m.beam(point(sill), point(head), 0.075, 0.075, SASH);
    }

    // Open zigzag web above the window heads, below the brown roof lining.
    let girder = deck - 0.13;
    let top = roof - 0.19;
    for y in [head, top] {
        run(m, girder, y, 0.29, 0.15, CREAM);
    }
    let node = |i: i32| {
        let y = if i % 2 == 0 { head } else { top };
        a.at(x(girder), y, 0.)
            .lerp(b.at(x(girder), y, 0.), i as f32 / 10.)
    };
    for i in 0..10 {
        m.beam(node(i), node(i + 1), 0.065, 0.065, CREAM);
    }
    level(m, a, b, x(-0.4), x(deck + 0.3), roof, 0x735646);
    for i in 0..=8 {
        run(
            m,
            -0.32 + (deck + 0.54) * i as f32 / 8.,
            roof - 0.055,
            0.09,
            0.11,
            0x50433b,
        );
    }
    let column = 3.37;
    run(m, column, top, 0.32, 0.2, CREAM);
    run(m, 1.76, roof - 0.39, 0.21, 0.13, 0x414040);
    block(
        m,
        a,
        [x(1.76), roof - 0.47, 2.5],
        [0.16, 0.04, 4.52],
        LIT | 0xfff8e5,
    );

    if post {
        // Black foot, cream flanged steel upright and paired knee braces.
        let height = top - floor;
        let centre = x(column);
        block(m, a, [centre, floor + 0.1, 0.], [0.35, 0.2, 0.34], 0x242225);
        block(
            m,
            a,
            [centre, floor + height * 0.5, 0.],
            [0.08, height, 0.27],
            CREAM,
        );
        for side in [-1., 1.] {
            block(
                m,
                a,
                [centre, floor + height * 0.5, side * 0.14],
                [0.31, height, 0.03],
                CREAM,
            );
            m.beam(
                a.at(centre, top - 1.45, 0.),
                a.at(x(column + side * 1.57), top, 0.),
                0.15,
                0.16,
                CREAM,
            );
        }
        m.beam(
            a.at(x(-0.4), top, 0.),
            a.at(x(girder), top, 0.),
            0.23,
            0.23,
            CREAM,
        );
    }
}
