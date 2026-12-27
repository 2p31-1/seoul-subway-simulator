//! 김포공항역 1번과 3번 출구 북동쪽의 둥근 복합몰, 그 뒤를 두른 굽은 호텔, 동쪽의 상영관 건물.
//! 1번 출구 뒤의 소나무와 낮은 담, 산울타리도 여기서 세운다.
//!
//! 자리는 OSM의 세 윤곽이다. 원통은 지름 107 m. 모양은 20008(남쪽 잔디밭)과 28665(1번 출구)에서
//! 읽었다. 유리창과 벽 틈의 방위, 벽의 높이는 두 사진에서 원통의 폭을 자로 삼아 잰 값이라 2~3 m는
//! 틀릴 수 있다. 사진에 없는 북쪽과 창의 자리는 추정이다. 상호, 로고, 광고는 그리지 않는다.
use super::super::geometry::{Batch, random};
use super::super::seoul_facades::{BARK, FOLIAGE};
use super::lot::Lot;
use super::town_parts::{Block, Pen, Spot, hash, length, sides, turn};
use crate::js;
use crate::material::{Mat, WEB_LOOK};

/// Centres of the three footprints in seoul-buildings.bin.
const DRUM: Spot = [-15460., 307.];
const HOTEL: Spot = [-15505., 256.];
const CINEMA: Spot = [-15405., 262.];

/// The drum as mapped: its middle and radius.
const MID: Spot = [-15460.5, 306.6];
const R: f64 = 53.4;
const TOP: f64 = 38.;
const CROWN: f64 = 41.;
/// Doors below the canopy and the great window above it.
const DOORS: f64 = 7.2;
const WINDOW: [f64; 2] = [8.4, 28.5];
/// Bearings in degrees: north 0, east 90.
const OPENING: [f64; 2] = [160., 212.];
const SHOPS: [f64; 2] = [140., 240.];
const SLIT: [f64; 2] = [230., 240.];
const GLAZED: [f64; 2] = [40., 176.];
const STEP: f64 = 4.;

const STONE: u32 = 0xd6cdbf;
const JOINT: u32 = 0xb9b0a2;
const GLASS: u32 = 0x2f7191;
const FRAME: u32 = 0x8fa9b3;
const ROOF: u32 = 0x9b9a95;
const DARK: u32 = 0x4a4642;

fn on(bearing: f64, r: f64) -> Spot {
    let (s, c) = js::sin_cos(bearing * js::PI / 180.);
    [MID[0] + r * s, MID[1] - r * c]
}
/// The stone wall sinks by three metres towards the east.
fn rim(bearing: f64) -> f64 {
    let far = if bearing > 180. { bearing - 300. } else { 175. - bearing };
    TOP - 3. * js::max(0., js::min(1., far / 60.))
}
/// Pieces of an arc, with the outside on the right hand.
fn arc([from, to]: [f64; 2], step: f64) -> impl Iterator<Item = (f64, f64)> {
    let n = js::max(1., js::round((to - from) / step));
    js::range(0., n).map(move |i| (from + (to - from) * (i + 1.) / n, from + (to - from) * i / n))
}
fn within([from, to]: [f64; 2], bearing: f64) -> bool {
    bearing > from && bearing < to
}
/// A wall whose top is not level.
fn sloped(d: &Pen, [a, z]: [Spot; 2], low: f64, [ya, yz]: [f64; 2], color: u32) {
    d.b.quad(Mat::BASE, d.at(a, low), d.at(z, low), d.at(z, yz), d.at(a, ya), color, 6.);
}
fn curved(d: &Pen, key: Mat, [a, z]: [f64; 2], r: f64, tall: [f64; 2], color: u32) {
    d.sheet(key, [on(a, r), on(z, r)], tall, color, 0.);
}
/// Glass between slim uprights, a line at every floor.
fn curtain(d: &Pen, [a, z]: [f64; 2], r: f64, [low, high]: [f64; 2], storey: f64, seed: f64) {
    let side = [on(a, r), on(z, r)];
    let n = js::max(1., js::round((high - low) / storey));
    let tall = (high - low) / n;
    for f in js::range(0., n) {
        let y = low + f * tall;
        d.pane_out(side, [0., 1.], [y, y + tall], GLASS, seed + f * 13., 0.);
        d.sheet(Mat::BASE, side, [y, y + 0.12], FRAME, 0.05);
    }
    d.sheet(Mat::BASE, [on(a, r), on(a - 0.12, r)], [low, high], FRAME, 0.07);
}
/// A flat ring seen from above, or from below.
fn ledge(d: &Pen, [a, z]: [f64; 2], [near, far]: [f64; 2], y: f64, color: u32, down: bool) {
    let [p, q, s, t] = [on(a, near), on(z, near), on(z, far), on(a, far)].map(|p| d.at(p, y));
    if down {
        d.b.quad(Mat::BASE, p, q, s, t, color, 6.);
    } else {
        d.b.quad(Mat::BASE, p, t, s, q, color, 6.);
    }
}
/// The side of a recess, facing up or down the bearings.
fn reveal(d: &Pen, bearing: f64, [near, far]: [f64; 2], tall: [f64; 2], up: bool) {
    let (p, q) = (on(bearing, near), on(bearing, far));
    d.sheet(Mat::BASE, if up { [p, q] } else { [q, p] }, tall, JOINT, 0.);
}

fn drum(d: &Pen, _: &[Spot]) {
    let deep = R - 2.4;
    // Stone all round, left out before the window, the shops and the slit.
    let mut cuts = vec![0., 360.];
    for part in [OPENING, SHOPS, SLIT] {
        cuts.extend(part);
    }
    cuts.sort_by(f64::total_cmp);
    for part in cuts.windows(2).filter(|p| p[1] - p[0] > 0.1) {
        let mid = (part[0] + part[1]) / 2.;
        if within(SLIT, mid) {
            continue;
        }
        let low = if within(OPENING, mid) {
            WINDOW[1]
        } else if within(SHOPS, mid) {
            DOORS
        } else {
            -3.
        };
        for (a, z) in arc([part[0], part[1]], STEP) {
            let side = [on(a, R), on(z, R)];
            sloped(d, side, low, [rim(a), rim(z)], STONE);
            // The slabs show as thin upright joints.
            let l = length(side[0], side[1]);
            let share = 0.05 / l;
            for k in [0., 0.5] {
                let at = |t: f64| [0, 1].map(|i| side[0][i] + (side[1][i] - side[0][i]) * t);
                d.sheet(Mat::BASE, [at(k), at(k + share)], [js::max(low, 0.), js::min(rim(a), rim(z))], JOINT, 0.02);
            }
        }
    }
    // The top of the wall and the roof behind it.
    for (a, z) in arc([0., 360.], STEP) {
        let edge = [on(a, R), on(z, R), on(z, R - 1.2), on(a, R - 1.2)];
        let y = [rim(a), rim(z), rim(z), rim(a)];
        let [p, q, s, t] = [0, 1, 2, 3].map(|i| d.at(edge[i], y[i]));
        d.b.quad(Mat::BASE, p, q, s, t, STONE, 6.);
        sloped(d, [on(z, R - 1.2), on(a, R - 1.2)], 32., [rim(z), rim(a)], JOINT);
    }
    let ring: Vec<_> = js::upto(0., 359., STEP).map(|a| on(a, R - 1.2)).collect();
    d.lid(&turn(ring), ROOF, false, |_| 33.);

    // The great window lies back in the wall.
    for (a, z) in arc(OPENING, 1.8) {
        curtain(d, [a, z], deep, WINDOW, 4., a);
        ledge(d, [a, z], [deep, R], WINDOW[1], JOINT, true);
        ledge(d, [a, z], [deep, R], WINDOW[0], JOINT, false);
    }
    reveal(d, OPENING[0], [deep, R], WINDOW, true);
    reveal(d, OPENING[1], [deep, R], WINDOW, false);
    for (a, z) in arc(SLIT, 2.5) {
        curved(d, Mat::BASE, [a, z], deep, [-3., 0.], JOINT);
        curtain(d, [a, z], deep, [0., 34.], 4.25, a);
    }
    reveal(d, SLIT[0], [deep, R], [-3., TOP], true);
    reveal(d, SLIT[1], [deep, R], [-3., TOP], false);
    // Glass at the ground, brown doors in the middle.
    for (a, z) in arc([SHOPS[0], SLIT[0]], 2.) {
        curved(d, Mat::BASE, [a, z], deep, [-3., 0.3], 0xb7b0a4);
        if within([176., 204.], a) {
            curved(d, Mat::PAINT, [a, z], deep, [0.1, DOORS], 0x3d342b);
            curved(d, Mat::BASE, [a, z], deep + 0.04, [3.2, 3.7], 0x86694a);
            curved(d, Mat::BASE, [a, a - 0.35], deep + 0.06, [0.1, DOORS], 0x86694a);
        } else {
            d.pane_out([on(a, deep), on(z, deep)], [0., 1.], [0.3, DOORS], 0x7f9d97, a * 3., 0.);
            curved(d, Mat::BASE, [a, a - 0.12], deep + 0.05, [0.3, DOORS], FRAME);
        }
        ledge(d, [a, z], [deep, R], DOORS, JOINT, true);
    }
    reveal(d, SHOPS[0], [deep, R], [-3., DOORS], true);
    // The canopy runs over them from one end to the other.
    let eave = R + 3.6;
    for (a, z) in arc([138., 232.], STEP) {
        curved(d, Mat::BASE, [a, z], eave, [DOORS, WINDOW[0]], 0x8a8177);
        ledge(d, [a, z], [R - 0.1, eave], WINDOW[0], 0xa39b90, false);
        ledge(d, [a, z], [R - 0.1, eave], DOORS, DARK, true);
    }
    reveal(d, 138., [R, eave], [DOORS, WINDOW[0]], false);
    reveal(d, 232., [R, eave], [DOORS, WINDOW[0]], true);

    // A white frame before the window. The picture in it is left plain.
    let frame = [192.5, 176.].map(|a| on(a, R));
    let [a, z] = frame;
    let tall = [13.4, 27.];
    d.wall(a, z, tall[0], tall[1], 0xe4e6e6, 0.);
    d.wall(z, a, tall[0], tall[1], 0xaeb1b1, 0.3);
    let part = |t: f64| [0, 1].map(|i| a[i] + (z[i] - a[i]) * t);
    d.sheet(Mat::PAINT, [part(0.08), part(0.92)], [tall[0] + 1.6, tall[1] - 1.], 0x52625c, 0.05);

    // The upper floor of glass shows over the lower, eastern half of the wall.
    let inner = R - 4.4;
    for (a, z) in arc(GLAZED, 2.4) {
        curtain(d, [a, z], inner, [33., CROWN], 4., a + 500.);
    }
    let mut plan: Vec<_> = js::upto(GLAZED[0], GLAZED[1], 4.).map(|a| on(a, inner)).collect();
    plan.push(on(GLAZED[1], inner));
    let ends = [plan[0], plan[plan.len() - 1]];
    // It is flat at the back, over the roof.
    d.wall(ends[0], ends[1], 33., CROWN, 0xb6b2aa, 0.);
    d.lid(&turn(plan), 0x77797a, false, |_| CROWN);
    // An open roof on posts at its western end.
    for (a, z) in arc([176., 192.], 4.) {
        ledge(d, [a, z], [R - 11., R - 1.], CROWN + 0.5, 0x8d8983, false);
        ledge(d, [a, z], [R - 11., R - 1.], CROWN, DARK, true);
        curved(d, Mat::BASE, [a, z], R - 1., [CROWN, CROWN + 0.5], 0x8d8983);
        d.wall(on(z, R - 11.), on(a, R - 11.), CROWN, CROWN + 0.5, 0x8d8983, 0.);
        for r in [R - 10.6, R - 1.6] {
            let [x, z] = on(a, r);
            d.b.block(Mat::BASE, x, d.y + 37., z, 0.4, 8., 0.4, 0x7d7a75, -a * js::PI / 180.);
        }
    }
}

/// Stone slabs, with windows in every storey where a throw of the dice says so (20008).
fn scattered(d: &Pen, side: [Spot; 2], floors: f64, [low, high]: [f64; 2], seed: f64) {
    let l = length(side[0], side[1]);
    let storey = (high - low) / floors;
    for f in js::range(0., floors) {
        let y = low + storey * f;
        d.sheet(Mat::BASE, side, [y, y + 0.06], JOINT, 0.03);
        let n = js::max(1., js::floor(l / 6.5));
        for j in js::range(0., n) {
            if l > 4. && hash([seed, f, j]) < 0.62 {
                let from = (j + 0.1 + 0.25 * hash([j, seed, f])) / n;
                d.pane_out(side, [from, from + 0.6 / n], [y + storey * 0.35, y + storey * 0.72], GLASS, seed + f * 7. + j, 0.05);
            }
        }
    }
}
/// The hotel: a tall western end, and a wing that sinks along the bend behind the drum (28665).
fn hotel(d: &Pen, _: &[Spot]) {
    const HIGH: f64 = 48.;
    let end = turn(vec![[-15532., 259.2], [-15539.8, 272.9], [-15545.1, 288.6], [-15535.4, 291.6], [-15531.1, 275.7], [-15525.3, 265.4]]);
    d.prism(&end, -3., HIGH, STONE, ROOF);
    for (i, p, q) in sides(&end) {
        scattered(d, [p, q], 8., [5., HIGH - 2.], i);
    }
    let wing = turn(vec![
        [-15525.3, 265.4], [-15519.1, 270.3], [-15514.9, 264.6], [-15502.5, 252.1], [-15494.2, 246.5], [-15482.4, 241.2], [-15476.1, 239.],
        [-15462.8, 237.], [-15463.4, 228.5], [-15466.1, 220.9], [-15481.1, 224.3], [-15497.4, 229.4], [-15512.6, 238.8], [-15532., 259.2],
    ]);
    let high = |p: Spot| {
        let t = js::min(1., length(p, [-15528.6, 262.3]) / 45.);
        34. + 10. * (1. - t) * (1. - t)
    };
    for (i, p, q) in sides(&wing) {
        sloped(d, [p, q], -3., [high(p), high(q)], STONE);
        scattered(d, [p, q], 6., [5., js::min(high(p), high(q)) - 1.5], i + 40.);
    }
    d.lid(&wing, ROOF, false, |i| high(wing[i]));
}
/// The eastern block: a low front with a band of glass, higher behind (20008).
fn cinema(d: &Pen, _: &[Spot]) {
    let low = turn(vec![[-15408.6, 279.2], [-15403.5, 294.], [-15402.8, 308.], [-15366.4, 310.5], [-15364.6, 297.5], [-15366.9, 280.6]]);
    d.prism(&low, -3., 24., STONE, 0x7d8a6c);
    for (_, p, q) in sides(&low).filter(|(_, p, q)| js::min(p[1], q[1]) > 305.) {
        let west = if p[0] < q[0] { [0.06, 0.62] } else { [0.38, 0.94] };
        for f in js::range(0., 3.) {
            for k in js::range(0., 8.) {
                let w = (west[1] - west[0]) / 8.;
                let from = west[0] + w * k;
                d.pane_out([p, q], [from, from + w * 0.96], [6. + f * 4.4, 10.3 + f * 4.4], GLASS, f * 9. + k, 0.05);
            }
        }
    }
    let high = turn(vec![
        [-15408.6, 279.2], [-15366.9, 280.6], [-15373.8, 266.3], [-15386.5, 248.6], [-15400.8, 233.3], [-15419.6, 221.3], [-15439.2, 213.2],
        [-15446.4, 248.1], [-15437.4, 251.8], [-15428.6, 256.3], [-15421.7, 261.2], [-15414.2, 270.9],
    ]);
    d.prism(&high, -3., 37., STONE, ROOF);
    for (_, p, q) in sides(&high) {
        for y in js::upto(5., 34., 5.8) {
            d.sheet(Mat::BASE, [p, q], [y, y + 0.06], JOINT, 0.03);
        }
    }
}
pub fn airport_block(x: f64, z: f64) -> Option<Block> {
    let (height, draw): (f64, fn(&Pen, &[Spot])) = match [x, z] {
        DRUM => (CROWN, drum),
        HOTEL => (48., hotel),
        CINEMA => (37., cinema),
        _ => return None,
    };
    Some(Block { height, draw: Some(draw), ..Block::default() })
}

/// The tile with exit 1, and the exit: its middle and the way in from the doors.
pub const CORNER: (i32, i32) = (-89, 2);
const EXIT: Spot = [-15656.2, 493.93];
const YAW: f64 = 2.634035;
/// `u` metres to the left of one who goes in, `w` metres further in than the middle of the exit.
fn beside([u, w]: Spot) -> Spot {
    let (s, c) = js::sin_cos(YAW);
    [EXIT[0] + c * u + s * w, EXIT[1] - s * u + c * w]
}
/// 28665에서 화각과 눈높이로 어림한 자리(`u`, `w`)와 키.
const PINES: [([f64; 2], f64); 4] = [([3.4, 25.5], 7.2), ([12.6, 25.], 7.), ([19.5, 31.], 6.), ([25.5, 34.], 5.6)];
const HEDGE: [f64; 2] = [11.5, 27.];
const WALL: [f64; 2] = [3.6, 15.];

/// Pines behind exit 1 of Gimpo Airport, a low wall before them and a clipped hedge (28665).
pub fn airport_corner(b: &Batch) {
    if WEB_LOOK {
        return;
    }
    let Some(lot) = Lot::new(b) else { return };
    for (i, (p, h)) in PINES.into_iter().enumerate() {
        if b.kit.has(FOLIAGE) && b.kit.has(BARK) {
            lot.red_pine(beside(p), h, &random(28665. + i as f64));
        }
    }
    for u in js::range(0., 6.) {
        let w = (WALL[1] - WALL[0]) / 6.;
        let p = beside([WALL[0] + (u + 0.5) * w, 20.5]);
        lot.block(Mat::CEMENT, p, -0.4, 1.5, w - 0.02, 0.3, 0xb9b6ae, YAW);
        lot.block(Mat::CEMENT, p, 1.5, 1.62, w, 0.42, 0xcac7bf, YAW);
    }
    let [from, to] = HEDGE;
    let bed = [[from, 9.6], [to, 9.6], [to, 10.8], [from, 10.8]].map(beside);
    lot.shrubs(&bed, 0.55, 0.95, 0x55703d, &random(28666.));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_faces_the_south_and_the_slit_exit_1() {
        // Bearing of exit 1 from the middle of the drum.
        let [x, z] = [EXIT[0] - MID[0], EXIT[1] - MID[1]];
        let exit = 180. - js::atan2(x, z) * 180. / js::PI;
        assert!((225. ..228.).contains(&exit), "{exit}");
        // 28665 shows the slit left of the middle and the window on the right.
        assert!(SLIT[0] > exit && OPENING[1] < exit);
        let [x, z] = on(180., R);
        assert!((x - MID[0]).abs() < 1e-6 && z > MID[1] + R - 0.01);
    }
    #[test]
    fn the_pines_stand_behind_the_stairs() {
        // The road past the exit, its middle line and half its width.
        let ([a, b], [u, v], half) = ([-15641., 493.], [-15621., 474.], 3.5);
        let l = length([a, b], [u, v]);
        for (p, _) in PINES {
            let [x, z] = beside(p);
            let off = ((z - b) * (u - a) - (x - a) * (v - b)) / l;
            assert!(off.abs() > half + 2., "{x} {z} {off}");
            assert_eq!(((x / 176.).floor() as i32, (z / 176.).floor() as i32), CORNER);
            assert!(p[1] > 5.);
        }
    }
}
