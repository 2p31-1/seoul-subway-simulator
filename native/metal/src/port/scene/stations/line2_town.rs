//! Large buildings beside the elevated Line 2 stations. The common data give
//! a rectangle and one height, which makes a single block of Techno Mart.
//! Plans are set out along the station from the photographs named below and
//! are estimates, like all heights but that of the tower (189 m).
use super::town_parts::{Bands, Block, Form, Pen, Spot, length, round, sides, turn};
use crate::js;
use crate::material::Mat;
use std::sync::LazyLock;

/// Map position `t` metres outbound of a station and `x` to its right.
fn beside([x0, z0, dx, dz]: [f64; 4]) -> impl Fn(f64, f64) -> Spot {
    move |t, x| [x0 + dx * t - dz * x, z0 + dz * t + dx * x]
}
/// 62 m inbound of the middle of the platforms, so that the round column
/// stands beside their inbound end (#23589).
const GANGBYEON: [f64; 4] = [10288.4, 3369.8, 0.452, 0.892];
/// The inbound end of the platforms.
const JAMSILLARU: [f64; 4] = [11083.2, 4943.7, 0.407, 0.913];

const STONE: u32 = 0xb5a893;
const JOINT: u32 = 0x9c907d;
const BLUE: u32 = 0x2c4a66;
const RED: u32 = 0xa8483c;

fn rect(at: &dyn Fn(f64, f64) -> Spot, [t0, t1]: [f64; 2], [x0, x1]: [f64; 2]) -> Vec<Spot> {
    turn(vec![at(t0, x0), at(t1, x0), at(t1, x1), at(t0, x1)])
}

/// Techno Mart (#23589, #21732 and #28670): ten broad storeys in beige stone
/// round a corner column, a dark glass storey with a roof garden, and the
/// tower with a blank slab towards the city and blue glass on the others.
fn techno_mart(d: &Pen, _: &[Spot]) {
    // The ground falls from the middle of the plot to its edges.
    const FOOT: f64 = -12.;
    let at = &beside(GANGBYEON);
    let (near, far) = (-42., -112.);
    let (a, z) = (-28., 100.);
    let top = 45.;
    let body =
        turn(vec![at(a + 5., near), at(44., near), at(44., near - 24.), at(z, near - 24.), at(z, far), at(a, far), at(a, near - 5.)]);
    d.prism(&body, FOOT, top, STONE, 0x8d908f);
    for (i, p, q) in sides(&body) {
        let l = length(p, q);
        if l < 9. {
            continue;
        }
        for h in js::upto(6., top, 2.6) {
            d.wall(p, q, h, h + 0.14, JOINT, 0.06);
        }
        // Shops at the street and one row of dark windows under the parapet.
        let n = js::max(1., js::round(l / 8.));
        for j in js::range(0., n) {
            d.pane([p, q], [(j + 0.08) / n, (j + 0.92) / n], [0.4, 4.6], 0x3b4a50, i * 17. + j);
        }
        // Garage storeys show below the shops where the ground is lower.
        for h in [-2.6, -5.8, -9.] {
            d.wall(p, q, h, h + 0.3, JOINT, 0.12);
        }
        d.wall(p, q, 5., 5.7, RED, 0.2);
        d.wall(p, q, top - 1., top + 0.9, 0xc4b9a5, 0.25);
        // Tall blue slits.
        let slits = js::max(1., js::floor(l / 17.));
        for j in js::range(0., slits) {
            let c = (j + 0.5) / slits;
            d.pane_out([p, q], [c - 1.1 / l, c + 1.1 / l], [7., top - 4.], BLUE, i * 5. + j, 0.16);
            for h in js::upto(8., top - 4., 2.6) {
                let on = |u: f64| [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u];
                d.wall(on(c - 1.1 / l), on(c + 1.1 / l), h, h + 0.2, 0x6f7f8c, 0.2);
            }
        }
    }
    // Round column at the crossing with its long blue banner.
    let [cx, cz] = at(a + 4., near - 4.);
    d.prism(&round(cx, cz, 5.2, 20), FOOT, top - 2., 0xbcb3a2, 0x9b9d99);
    let shell = round(cx, cz, 5.32, 20);
    let [bx, bz] = at(a - 4., near + 4.);
    for (_, p, q) in sides(&shell) {
        let m = [(p[0] + q[0]) / 2. - cx, (p[1] + q[1]) / 2. - cz];
        if m[0] * (bx - cx) + m[1] * (bz - cz) > 5.2 * length([cx, cz], [bx, bz]) * 0.86 {
            d.wall(p, q, 12., top - 6., 0x3fa9c4, 0.05);
        }
    }
    // Red beams tie the block to the tower along the station side.
    for h in [9., 17., 25., 33.] {
        d.prism(&rect(at, [10., 50.], [near - 1., near + 1.5]), h, h + 1.1, RED, RED);
    }
    for t in [14., 26., 38.] {
        d.prism(&rect(at, [t, t + 1.4], [near - 0.6, near + 1.7]), FOOT, 34., 0xb9ae9a, 0xb9ae9a);
    }
    // Set back glass storey, its thin round roof, and the garden on top.
    let [gx, gz] = at(18., -76.);
    let ring = |r: f64| round(gx, gz, r, 36);
    d.prism(&ring(27.), top, top + 6.5, 0x33454f, 0x7e8784);
    for (i, p, q) in sides(&ring(27.1)) {
        d.pane_out([p, q], [0.04, 0.96], [top + 1.2, top + 5.8], 0x3f5a68, i, 0.05);
    }
    d.prism(&ring(30.), top + 6.5, top + 7.3, 0xd5d6d1, 0xbfc2bd);
    d.prism(&ring(13.), top + 7.3, top + 10., 0x2f8f82, 0x3aa192);
    d.prism(&rect(at, [60., 92.], [-72., -106.]), top, top + 9., 0xbab09d, 0x8d908f);

    // Tower.
    let (t0, t1, x0, x1) = (44., 100., near, near - 24.);
    let roof = 180.;
    d.prism(&rect(at, [t0, t0 + 7.], [x0 + 0.6, x1 - 0.6]), FOOT, 189., 0xc9bfac, 0x9b9d99);
    let slab = rect(at, [t0, t0 + 7.], [x0 + 0.6, x1 - 0.6]);
    for (_, p, q) in sides(&slab) {
        for h in js::upto(9., 188., 4.5) {
            d.wall(p, q, h, h + 0.12, 0xb2a894, 0.05);
        }
        if length(p, q) > 15. {
            // Louvres below the crown on both sides of a middle strip.
            for c in [0.3, 0.7] {
                let on = |u: f64| [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u];
                d.wall(on(c - 0.11), on(c + 0.11), 166., 175., 0x7d7568, 0.08);
            }
        }
    }
    let shaft = rect(at, [t0 + 7., t1], [x0, x1]);
    d.prism(&shaft, FOOT, roof, 0x3b4c5c, 0x8d908f);
    let floors = 39.;
    let storey = (roof - 8.) / floors;
    for (i, p, q) in sides(&shaft) {
        let l = length(p, q);
        let n = js::round(l / 7.);
        let on = |u: f64| [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u];
        for j in js::range(0., n) {
            for k in js::range(0., floors) {
                let low = 8. + k * storey;
                d.pane_out(
                    [p, q],
                    [(j + 0.1) / n, (j + 0.9) / n],
                    [low + 1.1, low + storey],
                    if k % 3. == 0. { 0x34526d } else { 0x3f6382 },
                    i * 41. + j,
                    0.1,
                );
            }
        }
        for k in js::range(0., floors) {
            d.wall(p, q, 8. + k * storey, 8.35 + k * storey, 0xa79f90, 0.22);
        }
        for j in js::range_to(0., n) {
            // Piers run past the roof as fins.
            let u = js::max(0.4 / l, js::min(1. - 0.4 / l, j / n));
            let (e, g) = (on(u - 0.4 / l), on(u + 0.4 / l));
            let out = |[x, y]: Spot, o: f64| [x - (q[1] - p[1]) / l * o, y + (q[0] - p[0]) / l * o];
            d.prism(&turn(vec![out(e, -0.2), out(g, -0.2), out(g, 0.9), out(e, 0.9)]), FOOT, roof + 6., 0xb9b0a0, 0xb9b0a0);
        }
    }
    d.prism(&rect(at, [t0 + 7., t1 - 8.], [x0 - 4., x1 + 4.]), roof, roof + 4., 0x8f8a80, 0x9b9d99);
}

/// Shopping building on the forecourt of Jamsillaru (#28309, #52245): white
/// storeys with long windows follow a curve above two brown brick ones.
static ARCADE: LazyLock<Vec<Spot>> = LazyLock::new(|| {
    let at = beside(JAMSILLARU);
    let mut plan: Vec<Spot> = js::range_to(0., 14.)
        .map(|i| {
            let k = i / 14.;
            at(54. + 86. * k, -58. + 22. * js::sin(k * js::PI * 0.82))
        })
        .collect();
    plan.extend([at(142., -100.), at(54., -100.)]);
    turn(plan)
});
fn arcade(d: &Pen, plan: &[Spot]) {
    for (i, p, q) in sides(plan) {
        let l = length(p, q);
        d.wall(p, q, -1., 7.2, 0x7a4b3a, 0.1);
        d.wall(p, q, 3.7, 4.9, 0x5c3a30, 0.24);
        let n = js::max(1., js::round(l / 6.));
        for j in js::range(0., n) {
            let span = [(j + 0.06) / n, (j + 0.94) / n];
            d.pane_out([p, q], span, [0.3, 3.5], 0x4b585a, i * 13. + j, 0.16);
            // Boards over the shops, without real names.
            let color = [0xa8483c, 0xd8d3c4, 0x3f6f8f, 0xc9a24c, 0x4e7a5a][((i * 3. + j) % 5.) as usize];
            d.pane_out([p, q], [(j + 0.1) / n, (j + 0.9) / n], [3.8, 4.8], color, 90. + i, 0.3);
            d.pane_out([p, q], span, [5.1, 6.9], 0x4b585a, i * 29. + j, 0.16);
        }
        d.wall(p, q, 20.4, 21.4, 0xe3e4e0, 0.35);
    }
}
/// Exit 2 of Hanyang University on the campus: a glass cube under a glass
/// pyramid, and a small lantern of the same form (#25116 and #24838).
fn lantern(d: &Pen, [cx, cz]: Spot, yaw: f64, w: f64, high: f64, rise: f64) {
    const FRAME: u32 = 0x4b5f5a;
    const PANE: u32 = 0x5b9484;
    let (c, s) = (js::cos(yaw), js::sin(yaw));
    let at = |u: f64, v: f64| [cx + c * u + s * v, cz - s * u + c * v];
    let half = w / 2.;
    let plan = turn(vec![at(-half, -half), at(half, -half), at(half, half), at(-half, half)]);
    let n = js::round(w / 1.55);
    let m = js::round(high / 1.55);
    let b = d.b;
    d.prism(
        &turn(vec![at(-half - 0.4, -half - 0.4), at(half + 0.4, -half - 0.4), at(half + 0.4, half + 0.4), at(-half - 0.4, half + 0.4)]),
        -2.,
        0.5,
        0xb9b3a6,
        0xa9a59b,
    );
    let apex = d.at([cx, cz], high + rise);
    for (_, p, q) in sides(&plan) {
        let on = |u: f64, y: f64| d.at([p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u], y);
        // From outside the panes mirror the sky and hide the stairs, so
        // each one is a sheet of its own slightly different tone.
        let tone = |i: f64, j: f64| [PANE, 0x568c7d, 0x609989, 0x588f80][((i * 5. + j * 3.) % 4.) as usize];
        for i in js::range(0., n) {
            for j in js::range(0., m) {
                let y = |j: f64| 0.5 + (high - 0.5) * j / m;
                b.quad(
                    Mat::PAINT,
                    on(i / n, y(j)),
                    on((i + 1.) / n, y(j)),
                    on((i + 1.) / n, y(j + 1.)),
                    on(i / n, y(j + 1.)),
                    tone(i, j),
                    1.6,
                );
            }
        }
        b.quad(Mat::PAINT, on(0., high), on(1., high), apex, apex, 0x8fc0b6, 1.6);
        for i in js::range_to(0., n) {
            let u = i / n;
            b.rod(Mat::STEEL, on(u, 0.5), on(u, high), if i % n == 0. { 0.13 } else { 0.05 }, FRAME, 0.);
            // Rafters run parallel up to the hip.
            let k = 1. - js::abs(2. * u - 1.);
            let foot = on(u, high);
            let mid = on(0.5, high);
            let slope = |t: f64| {
                let mut v = foot;
                v.x = foot.x + (apex.x - mid.x) * t;
                v.y = foot.y + rise * t;
                v.z = foot.z + (apex.z - mid.z) * t;
                v
            };
            b.rod(Mat::STEEL, foot, slope(k), 0.045, FRAME, 0.);
        }
        for j in js::range_to(0., m) {
            let y = 0.5 + (high - 0.5) * j / m;
            b.rod(Mat::STEEL, on(0., y), on(1., y), 0.05, FRAME, 0.);
        }
        for t in [0.25, 0.5, 0.75] {
            let lift = |u: f64| {
                let mut v = on(u, high);
                v.x += (apex.x - on(0.5, high).x) * t;
                v.y += rise * t;
                v.z += (apex.z - on(0.5, high).z) * t;
                v
            };
            b.rod(Mat::STEEL, lift(t / 2.), lift(1. - t / 2.), 0.045, FRAME, 0.);
        }
        b.rod(Mat::STEEL, on(0., high), apex, 0.09, FRAME, 0.);
        // Braces in the outer bays and under the roof.
        for (u, v) in [(0., 2. / n), (1., 1. - 2. / n)] {
            for (lo, hi) in [(0.5, high * 0.5), (high * 0.5, high)] {
                b.rod(Mat::STEEL, on(u, lo), on(v, hi), 0.07, FRAME, 0.);
                b.rod(Mat::STEEL, on(v, lo), on(u, hi), 0.07, FRAME, 0.);
            }
        }
    }
}
fn campus_exit(d: &Pen, _: &[Spot]) {
    let yaw = 0.13;
    lantern(d, [5823., 1107.], yaw, 13.5, 11.5, 4.6);
    lantern(d, [5822., 1088.], yaw, 5., 5.6, 2.2);
}
/// East Seoul bus terminal, set along the road between it and the station.
/// The rectangle in the common data lies across that road (#28670).
static TERMINAL: LazyLock<Vec<Spot>> = LazyLock::new(|| rect(&beside(GANGBYEON), [44., 152.], [38., 78.]));

/// Sides of a smaller box where the common one reaches over the tracks and
/// the building would be left out.
pub fn line2_size(x: f64, z: f64) -> Option<[f64; 2]> {
    ((x, z) == (11176., 5009.)).then_some([56., 56.])
}
pub fn line2_block(x: f64, z: f64) -> Option<Block> {
    Some(match (x, z) {
        (5823., 1107.) => Block { height: 16., draw: Some(campus_exit), ..Block::default() },
        (10410., 3366.) => Block { height: 189., draw: Some(techno_mart), ..Block::default() },
        (10276., 3484.) => Block {
            height: 26.,
            plan: Some(&TERMINAL),
            form: Some(Form::Bands(Bands { h: 26., floors: 6., base: 5., wall: 0xd9d8d2, pane: 0x46575f, share: 0.42 })),
            ..Block::default()
        },
        (11176., 5009.) => Block {
            height: 21.,
            plan: Some(&ARCADE),
            form: Some(Form::Bands(Bands { h: 21., floors: 3., base: 7.2, wall: 0xe3e4e0, pane: 0x5c7276, share: 0.55 })),
            draw: Some(arcade),
        },
        _ => return None,
    })
}
