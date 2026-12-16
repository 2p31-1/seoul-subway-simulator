//! K3 / 316. Wikimedia Commons, Category:Wondang Station:
//! Wondang_Station.JPG: white panels, two window rows, orange bands and open road.
//! Wondang_Station_Platform.JPG and 20210807_원당역_역명판.jpg: steel gable,
//! transoms and tiled sill. Wondang_Station_1.JPG: glazed inclined stair hood.
//! Web dist/game-BfvS61Vg: separate canopies and open railings, not a reference
//! for the shell. Keep the shared current doors and code, not historic 317.
//! Heights, bay spacing, roof finish and mirrored entrance locations are inferred.
use super::{
    Frame, LIT, Land, Mesh, REFLECT, Route, Stop, TILE, block, inscription, level, offset, strip,
};
use crate::mesh::GLASS;

const WHITE: u32 = 0xe2e4df;
const ORANGE: u32 = 0xc45a37;
const STEEL: u32 = 0x454b4e;
const EAVE: f32 = 5.05;
const RIDGE: f32 = 8.76;

pub(super) fn matches(route: &Route, stop: &Stop) -> bool {
    route.code == "K3" && stop.code == "316"
}

pub(super) fn mounts(deck: f32, gap: f32) -> [f32; 2] {
    [0.85, 2.93].map(|d| EAVE + (RIDGE - EAVE) * (deck - d) / (deck + 1.61 + gap * 0.5))
}

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    post: bool,
    last: bool,
) {
    let x = edge + s * deck;
    let sill = floor + 1.04;
    let head = EAVE - 0.65;
    let wall = |m: &mut Mesh, lo, hi, color| strip(m, a, b, x, x, lo, lo, 0., hi - lo, color);
    // Use the shared floor slab as the divider between concourse and platform.
    level(m, a, b, edge, x, -1.45, 0x898984);
    wall(m, -1.45, -0.97, WHITE);
    wall(m, -0.97, 0.24, REFLECT | 0x384b52);
    wall(m, 0.24, 0.68, WHITE);
    wall(m, 0.68, 0.96, ORANGE);
    wall(m, 0.96, sill, WHITE);
    strip(
        m,
        a,
        b,
        x - s * 0.04,
        x - s * 0.04,
        floor,
        floor,
        0.,
        sill - floor,
        TILE | 0xd7d5c8,
    );
    wall(m, sill, head, GLASS | 0x71949d);
    wall(m, head, EAVE - 0.14, ORANGE);
    wall(m, EAVE - 0.14, EAVE, WHITE);
    let rail = |m: &mut Mesh, y, w, h, color| {
        m.beam(a.at(x, y, 0.), b.at(x, y, 0.), w, h, color);
    };
    for y in [sill, head - 0.48, head, -0.97, 0.24] {
        rail(m, y, 0.14, 0.085, STEEL);
    }
    rail(m, 1.12, 0.42, 0.17, WHITE);
    for j in 0..4 {
        let t = j as f32 * 0.25;
        for (lo, hi) in [(-0.97, 0.24), (sill, head)] {
            let p = |y| a.at(x, y, 0.).lerp(b.at(x, y, 0.), t);
            m.beam(p(lo), p(hi), 0.086, 0.09, STEEL);
        }
    }
    // Both halves share the exact centreline at each sampled frame.
    let crown = |f: Frame| f.at(offset(f) * 0.5, RIDGE, 0.);
    let eave = |f: Frame| f.at(x, EAVE, 0.);
    m.quad(eave(a), crown(a), crown(b), eave(b), 0xc3c8c5);
    for j in 0..5 {
        let p = |f| eave(f).lerp(crown(f), j as f32 / 5.);
        m.beam(p(a), p(b), 0.085, 0.13, 0x939d9e);
    }
    let lamp = |f: Frame| eave(f).lerp(crown(f), 0.46) - f.up * 0.24;
    m.beam(lamp(a), lamp(b), 0.14, 0.08, LIT | 0xfff8e3);
    for f in [Some(a), last.then_some(b)].into_iter().flatten() {
        block(m, f, [x, -0.36, 0.], [0.2, 1.26, 0.78], WHITE);
        m.beam(f.at(x, floor, 0.), eave(f), 0.22, 0.23, STEEL);
        m.beam(
            eave(f) - f.up * 0.1,
            crown(f) - f.up * 0.1,
            0.18,
            0.24,
            STEEL,
        );
    }
    if post {
        // Retain the common nameplate and bench position.
        let column = edge + s * 3.37;
        let top = eave(a).lerp(crown(a), (deck - 3.37) / (deck + 1.61 + a.gap * 0.5));
        m.beam(a.at(column, floor, 0.), top, 0.51, 0.51, 0x8c9191);
    }
}

pub(super) fn entrances(m: &mut Mesh, route: &Route, stop: &Stop, land: &Land) {
    // The 14 m street crosses at about -11 m in the Ogeum direction.
    // Keep it open: the stairs run parallel to the viaduct on the far bank.
    let f = route.sample(stop.d + route.dir as f32 * 14.);
    let mid = offset(f) * 0.5;
    let dir = route.dir as f32;
    let sign = route.sample(stop.d - dir * 11.);
    for s in [-1., 1.] {
        let post = offset(sign) * 0.5 + s * (sign.gap * 0.5 + 7.62);
        for z in [-2., 2.] {
            block(m, sign, [post, EAVE + 0.5, z], [0.15, 1.2, 0.15], STEEL);
        }
        block(m, sign, [post, EAVE + 1.85, 0.], [0.25, 1.9, 6.4], 0x154b71);
        inscription(
            m,
            "원 당 역",
            sign.at(post + s * 0.14, EAVE + 2.13, 0.),
            sign.f * s,
            sign.up,
            5.,
            0.85,
            LIT | WHITE,
        );
        inscription(
            m,
            "Wondang Station",
            sign.at(post + s * 0.14, EAVE + 1.41, 0.),
            sign.f * s,
            sign.up,
            5.2,
            0.38,
            LIT | WHITE,
        );
        let x = mid + s * (f.gap * 0.5 + 1.61 + 6.01 + 2.2);
        let foot = f.at(x, 0., -dir * 6.);
        let ground = land.ground(foot.x, foot.z) - foot.y;
        let rise = (-1.45 - ground) / 28.;
        for i in 0..28 {
            let z = (i as f32 + 0.5) * 0.35 - 6.;
            block(
                m,
                f,
                [x, ground + (i as f32 + 0.5) * rise, dir * z],
                [4.4, rise, 0.35],
                0xa4a299,
            );
        }
        block(m, f, [x, -1.57, dir * 5.], [4.5, 0.24, 2.4], 0x96948d);
        for side in [-1., 1.] {
            let u = x + side * 2.15;
            let low = f.at(u, ground, -dir * 6.);
            let high = f.at(u, -1.45, dir * 3.8);
            m.beam(low, high, 0.24, 0.55, WHITE);
            for t in [0., 0.5, 1.] {
                let p = low.lerp(high, t);
                m.beam(p, p + f.up * 2.95, 0.15, 0.15, STEEL);
            }
            m.beam(low + f.up, high + f.up, 0.08, 0.08, STEEL);
        }
        let low = f.at(x, ground + 2.95, -dir * 6.);
        let high = f.at(x, 1.5, dir * 3.8);
        m.beam(low, high, 4.6, 0.16, WHITE);
        m.beam(
            low + f.up * 0.1,
            high + f.up * 0.1,
            2.55,
            0.07,
            REFLECT | 0x89afb9,
        );
        for j in 0..=6 {
            let p = low.lerp(high, j as f32 / 6.) + f.up * 0.11;
            m.beam(p - f.r * 2.3, p + f.r * 2.3, 0.11, 0.12, WHITE);
        }
        block(m, f, [x, 1.5, dir * 5.], [4.6, 0.25, 2.4], WHITE);
        let base = ground - 0.6;
        block(
            m,
            f,
            [x, (base - 1.69) * 0.5, dir * 5.],
            [4.4, -1.69 - base, 2.4],
            0xb6b7ad,
        );
        // Side-facing doorway at the upper landing, not a stair ending in mid-air.
        block(
            m,
            f,
            [x - s * 2.16, 0., dir * 5.],
            [0.2, 2.92, 2.4],
            REFLECT | 0x253844,
        );
        for z in [3.85, 5., 6.15] {
            block(m, f, [x - s * 2., 0., dir * z], [0.14, 2.96, 0.1], WHITE);
        }
        block(m, f, [x, 0., dir * 6.15], [4.4, 2.96, 0.16], WHITE);
        block(
            m,
            f,
            [x + s * 2.14, 0., dir * 5.],
            [0.12, 2.96, 2.4],
            GLASS | 0x71949d,
        );
        let board = low - f.f * dir * 0.1;
        m.cuboid(board, f.r, f.up, f.f, [4.6, 0.53, 0.2].into(), 0x154b71);
        inscription(
            m,
            "원당역  Wondang",
            board - f.f * dir * 0.11,
            f.r * dir,
            f.up,
            3.7,
            0.3,
            LIT | WHITE,
        );
    }
}

#[test]
fn wondang_roof_joins_above_both_tracks() {
    let mut directions = 0;
    for route in Route::catalog().iter().filter(|r| r.code == "K3") {
        let stop = route.stops.iter().find(|s| matches(route, s)).unwrap();
        directions += 1;
        let a = route.sample(stop.d);
        let b = route.sample(stop.d + 5.);
        let mut mesh = Mesh::default();
        for s in [-1., 1.] {
            let edge = offset(a) * 0.5 + s * (a.gap * 0.5 + 1.61);
            bay(&mut mesh, a, b, edge, s, 6.01, 1.13, true, false);
        }
        for f in [a, b] {
            let peak = f.at(offset(f) * 0.5, RIDGE, 0.);
            assert_eq!(
                mesh.vertices
                    .iter()
                    .filter(|v| v.position == peak.to_array())
                    .count(),
                2
            );
        }
        // Bottom of the transverse rib at the tip of the overhead crossbar.
        let half = a.gap * 0.5 + 7.62;
        assert!(RIDGE - (RIDGE - EAVE) * super::width(a) / half - 0.22 > 6.695);
    }
    assert_eq!(directions, 2);
}
