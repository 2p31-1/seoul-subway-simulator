//! Jamsillaru (K2 215), platform interior, 2018-11-21.
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-215-Jamsillaru-station-platform-20181121-162414.jpg
use super::{Frame, LIT, Mesh, REFLECT, TILE, block, circle_column, strip};
use crate::mesh::GLASS;

const STEEL: u32 = 0xb9bcae;
const SASH: u32 = 0x484848;
const SILVER: u32 = REFLECT | 0xb4b4ae;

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

    // Face the shared parapet with buff tile, a dark kick and a deep sill.
    let sill = floor + 1.18;
    let head = floor + 3.12;
    let eave = roof - 0.78;
    let wall = |m: &mut Mesh, t, lo, hi, color| {
        strip(m, a, b, x(t), x(t), lo, lo, 0., hi - lo, color);
    };
    wall(m, deck - 0.045, floor, floor + 0.14, 0x514940);
    wall(m, deck - 0.045, floor + 0.14, sill, TILE | 0xd5be93);
    run(m, deck - 0.05, sill, 0.18, 0.065, SASH);
    wall(m, deck, sill, head, GLASS | 0xdbe5e5);
    run(m, deck, head, 0.11, 0.075, SASH);
    for i in 0..6 {
        let point = |y| {
            a.at(x(deck), y, 0.)
                .lerp(b.at(x(deck), y, 0.), i as f32 / 6.)
        };
        m.beam(point(sill), point(head), 0.055, 0.055, SASH);
    }
    wall(m, deck, head, eave, 0xe1dfcf);
    wall(m, deck - 0.02, eave - 0.62, eave - 0.22, 0x393636);
    for i in 0..4 {
        let y = eave - 0.57 + i as f32 * 0.1;
        run(m, deck - 0.05, y, 0.08, 0.025, SASH);
    }

    // Shallow pitch up towards the tracks. Exposed transverse rafters and
    // diagonal ties sit below the dark sheet roof and longitudinal purlins.
    let height = |t| roof - (roof - eave) * t / deck;
    let point = |f: Frame, t, drop| f.at(x(t), height(t) - drop, 0.);
    let lip = -0.4;
    strip(
        m,
        a,
        b,
        x(lip),
        x(lip),
        height(lip),
        height(lip),
        x(deck) - x(lip),
        eave - height(lip),
        0x49474a,
    );
    for i in 0..=6 {
        let t = lip + (deck - lip) * i as f32 / 6.;
        run(m, t, height(t) - 0.065, 0.095, 0.13, 0x969589);
    }
    m.beam(point(a, lip, 0.23), point(a, deck, 0.23), 0.16, 0.22, STEEL);
    for (u, v) in [(lip, deck), (deck, lip)] {
        m.beam(point(a, u, 0.16), point(b, v, 0.16), 0.036, 0.036, 0x8d8b82);
    }

    // The near window post in the 16:24 view has two exposed flanges
    // above a round metal boot. Keep the boot clear of the projecting sill.
    let pier = deck - 0.35;
    let boot = 0.32;
    let h = height(pier) - 0.32 - floor - boot;
    let y = floor + boot + h * 0.5;
    circle_column(m, a, x(pier), floor, 0.23, boot, SILVER);
    block(
        m,
        a,
        [x(pier), floor + boot - 0.01, 0.],
        [0.46, 0.02, 0.46],
        SILVER,
    );
    block(m, a, [x(pier), y, 0.], [0.27, h, 0.03], STEEL);
    for dx in [-0.15, 0.15] {
        block(m, a, [x(pier) + dx, y, 0.], [0.03, h, 0.27], STEEL);
    }
    m.beam(
        point(a, pier, 0.91),
        point(a, pier - 0.68, 0.31),
        0.11,
        0.13,
        STEEL,
    );
    if post {
        // Shared nameplate anchor, not a measured position in the photograph.
        let h = height(3.37) - 0.32 - floor;
        block(m, a, [x(3.37), floor + h * 0.5, 0.], [0.42, h, 0.42], STEEL);
        circle_column(m, a, x(3.37), floor, 0.31, boot, SILVER);
    }

    // Parallel suspended service runs and the bright twin strip at the PSD side.
    for t in [deck * 0.47, deck * 0.66, deck * 0.82] {
        run(m, t, height(t) - 0.39, 0.16, 0.1, 0x686664);
        run(m, t, height(t) - 0.45, 0.085, 0.025, SILVER);
    }
    let lamp = 0.92;
    let y = height(lamp) - 0.73;
    block(m, a, [x(lamp), y + 0.21, 0.], [0.05, 0.42, 0.05], STEEL);
    run(m, lamp, y, 0.26, 0.09, SILVER);
    for t in [lamp - 0.06, lamp + 0.06] {
        run(m, t, y - 0.07, 0.085, 0.06, LIT | 0xfff7fa);
    }
}
