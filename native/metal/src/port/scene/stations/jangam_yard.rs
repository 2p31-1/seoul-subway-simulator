//! Interchange in front of Jangam: the bus loop off Dongil-ro, the paved
//! space before the gabled building and the public car park beyond it. Lines
//! and outlines are those of the map (ways 382002934, 1565599624, 1565599623,
//! 1254763713, 1382524495 and the aisles 455955631 to 455955637). Finishes
//! follow photographs 45004 to 45009, 44948 to 44954 and 18475. The hoardings of the
//! works of autumn 2026 are left out; sizes are estimates.
use super::lot::*;
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

const LOOP: [Point; 17] = [
    [6757., -14874.2],
    [6742.3, -14877.2],
    [6727.5, -14881.7],
    [6720.4, -14880.6],
    [6708.3, -14867.],
    [6688., -14845.6],
    [6683.4, -14843.4],
    [6679., -14844.4],
    [6674.6, -14848.8],
    [6673.6, -14852.7],
    [6674.6, -14856.6],
    [6688.2, -14874.6],
    [6702.5, -14893.6],
    [6707., -14897.6],
    [6712.6, -14898.4],
    [6744.4, -14886.],
    [6757.4, -14879.8],
];
const PARK: [Point; 6] = [[6694.6, -14918.6], [6749.2, -14887.8], [6773.7, -14946.5], [6780., -14950.], [6791.4, -14979.], [6742.9, -14999.6]];
pub const GROUND: [Point; 13] = [
    [6758., -14868.],
    [6722., -14872.],
    [6694., -14838.],
    [6675., -14838.],
    [6664., -14850.],
    [6680., -14874.],
    [6692., -14895.],
    [6680., -14903.],
    [6683., -14924.],
    [6703., -14950.],
    [6741., -15003.],
    [6794., -14980.],
    [6764., -14884.],
];
const HALF: f64 = 2.9;

pub fn jangam_yard(b: &Batch, st: &Platform) {
    let Some(lot) = Lot::new(b) else { return };
    let rng = random(70905.);
    let path = Path::new(&LOOP);
    let end = path.length();
    lot.strip(WORN, &path, [0., end], &|_| -HALF, &|_| HALF, &|_| ROAD);
    // Island inside the loop, planted, and the red footway round the outside.
    let island: [Point; 6] = [[6721., -14886.6], [6706.4, -14872.], [6686.6, -14850.6], [6679.4, -14850.8], [6678.4, -14853.8], [6706., -14891.4]];
    lot.patch((Mat::STONE, 0x74694d), &island, WALK - 0.02);
    lot.rim(&island);
    for (k, r) in [(0.15, 0.4), (0.32, 0.55), (0.5, 0.45), (0.68, 0.6), (0.84, 0.5)] {
        let mix = |i: usize| (island[0][i] + island[5][i]) / 2. * (1. - k) + (island[2][i] + island[4][i]) / 2. * k;
        let p = lot.on([mix(0) + r, mix(1) - r], 0.);
        crate::scene::seoul_facades::tree(b, p.x, p.y, p.z, 6.4 + rng.next() * 2.2, &rng, 5., false);
    }
    lot.shrubs(&island, 2.1, 0.8, 0x6b7d47, &rng);
    let outside = |t: f64| t > 24. && t < 74.;
    let walk = Path::new(&[[6741., -14872.], [6731.9, -14876.4], [6725.4, -14876.6], [6714.6, -14866.6], [6703.6, -14853.4], [6692.8, -14840.], [6683., -14838.4], [6673.6, -14841.6], [6668., -14848.8], [6668., -14856.], [6672.4, -14864.]]);
    lot.strip(RED_BLOCK, &walk, [0., walk.length()], &|_| -1.2, &|_| 1.2, &|_| WALK);
    lot.kerb(&walk, [0., walk.length()], &|_| 1.2, -1.);
    // Low black fence between the footway and the loop.
    for t in js::through(1., walk.length() - 1., 2.) {
        let post = walk.at(t, -1.);
        lot.block(Mat::PAINT, post, 0.2, 1.15, 0.1, 0.1, 0x25282a, walk.yaw(t));
        if t + 2. < walk.length() - 1. {
            for h in [0.62, 1.] {
                b.rod(Mat::PAINT, lot.on(post, h), lot.on(walk.at(t + 2., -1.), h), 0.035, 0x25282a, 0.);
            }
        }
    }
    for t in js::through(4., end - 4., 9.) {
        let q = if outside(t) { HALF - 0.3 } else { -HALF + 0.3 };
        lot.stripe(&path, [t, js::min(end, t + 9.)], &|_| q, 0.12, AMBER);
    }
    for t in [34., 86., 112.] {
        lot.line(path.at(t, 0.), path.at(t + 2.4, 0.), 0.16, LINE);
        for i in 0..5 {
            let at = t + 2.4 + 0.28 * (i as f64 + 0.5);
            lot.paint(path.at(at, 0.), path.yaw(at), 1.1 - 0.22 * i as f64, 0.29, LINE);
        }
    }
    // Paved space between the building, the loop and the car park.
    // Since October 2026 the covered walk to the platform takes the strip along the tracks.
    let moved = st.side * b.course.dir < 0.;
    let inner = if moved { [[6682.1, -14904.1], [6693.3, -14918.]] } else { [[6677.8, -14904.6], [6689.6, -14920.6]] };
    let front: [Point; 5] = [inner[0], [6694.4, -14895.4], [6702.6, -14899.4], [6700., -14914.6], inner[1]];
    lot.patch(RED_BLOCK, &front, WALK);
    let side: [Point; 4] = [[6694.2, -14894.8], [6678.8, -14871.4], [6681., -14870.], [6699.2, -14893.6]];
    lot.patch(RED_BLOCK, &side, WALK);
    let guide = if moved {
        Path::new(&[[6690., -14900.9], [6694.2, -14905.6], [6699.4, -14907.4]])
    } else {
        Path::new(&[[6682., -14907.4], [6689.4, -14911.6], [6699.4, -14907.4]])
    };
    lot.strip((Mat::RIBS, 0xffffff), &guide, [0., guide.length()], &|_| -0.3, &|_| 0.3, &|_| WALK + 0.015);
    for i in 0..9 {
        let k = i as f64 / 8.;
        lot.stub([6702.2 - 2.4 * k, -14900.4 - 13.6 * k]);
    }
    for (a, z) in [([6693.6, -14895.9], [6701.6, -14899.4]), ([6699.4, -14915.2], if moved { [6694.4, -14918.] } else { [6690.4, -14920.2] }), ([6712.6, -14902.8], [6722.6, -14898.9])] {
        lot.hoops(a, z);
    }
    // The entrance of today has its own post (41920).
    if !moved {
        lot.pillar([6684.6, -14911.], 0.98, &st.stop.name, &st.stop.en, "1", [0.46, 5.]);
    }
    lot.bus_roof([6727.4, -14897.4], -1.17 + js::PI, 5.2);
    let stop: [Point; 4] = [[6712.4, -14902.4], [6742.4, -14890.6], [6743.6, -14893.2], [6713.6, -14905.]];
    lot.patch(RED_BLOCK, &stop, WALK);
    lot.rim(&stop);
    car_park(&lot, &rng, if moved { 36. } else { 2. });
    toll(&lot);
}

/// Rows of bays along the long side, two and two back to back.
/// `from` is where the footway along the tracks begins, past the red stair since 2026.
fn car_park(lot: &Lot, rng: &Random, from: f64) {
    let middle = [6751., -14941.];
    lot.patch(WORN, &[PARK[0], PARK[1], PARK[2], middle], ROAD);
    lot.patch(WORN, &[PARK[2], PARK[3], PARK[4], PARK[5], middle], ROAD);
    lot.patch(WORN, &[PARK[5], PARK[0], middle], ROAD);
    let long = js::hypot(&[PARK[5][0] - PARK[0][0], PARK[5][1] - PARK[0][1]]);
    let (dx, dz) = ((PARK[5][0] - PARK[0][0]) / long, (PARK[5][1] - PARK[0][1]) / long);
    // To the right of the way from the station to the far end.
    let at = |t: f64, q: f64| [PARK[0][0] + dx * t - dz * q, PARK[0][1] + dz * t + dx * q];
    let yaw = js::atan2(dx, dz);
    let fits = |p: Point| within(&PARK, p[0], p[1]);
    // Middle of each row and the side its aisle is on.
    for (q, open) in [(3.1, 1.), (14.7, -1.), (19.8, 1.), (31.4, -1.), (36.5, 1.), (48.1, -1.), (53.2, 1.)] {
        let mut t = 13.;
        while t < long + 40. {
            let corners = [at(t, q - 2.6), at(t + 2.5, q - 2.6), at(t, q + 2.6), at(t + 2.5, q + 2.6)];
            if corners.into_iter().all(fits) {
                lot.line(at(t, q - 2.4), at(t, q + 2.4), 0.11, LINE);
                lot.line(at(t + 2.5, q - 2.4), at(t + 2.5, q + 2.4), 0.11, LINE);
                lot.block(Mat::CEMENT, at(t + 1.25, q - open * 1.9), ROAD, ROAD + 0.12, 0.16, 1.7, 0xc9b84a, yaw);
                if rng.next() < 0.8 {
                    lot.car(at(t + 1.25, q), yaw + if rng.next() < 0.75 { -open } else { open } * js::PI / 2., rng);
                }
            }
            t += 2.5;
        }
    }
    // Red footway along the tracks with lamps, and a hedge behind it.
    let walk = Path::new(&[[6689.4, -14918.4], [6712.5, -14954.6], [6736.4, -14992.6]]);
    lot.strip(RED_BLOCK, &walk, [from, walk.length()], &|_| -1.3, &|_| 1.3, &|_| WALK);
    lot.kerb(&walk, [from, walk.length()], &|_| 1.3, 1.);
    for t in js::through(12., walk.length(), 24.) {
        if t > from {
            lot.lamp(walk.at(t, -0.8), walk.yaw(t) + js::PI / 2., 7.4, 0xb4b9ba);
        }
        lot.lamp(at(t + 4., 17.25), yaw + js::PI / 2., 7.4, 0xb4b9ba);
    }
    for t in js::through(from + 2., walk.length() - 2., 1.6) {
        let p = walk.at(t, -2.2 - rng.next() * 0.6);
        lot.shrubs(&[p, [p[0] + 1., p[1]], [p[0] + 1., p[1] + 1.], [p[0], p[1] + 1.]], 0.8, 1.7, 0x5f7a48, rng);
    }
}

/// Booth, barriers and the arched green canopy at the entrance.
fn toll(lot: &Lot) {
    let b = lot.b;
    let yaw = 2.62;
    let (s, c) = js::sin_cos(yaw);
    let o = [6704.6, -14921.2];
    let at = |along: f64, out: f64| [o[0] + s * along + c * out, o[1] + c * along - s * out];
    lot.block(Mat::CEMENT, at(0., 0.), 0., WALK + 0.03, 1.5, 6.4, KERBSTONE, yaw);
    lot.block(Mat::PAINT, at(0.6, 0.), WALK, 1.15, 1.25, 2., 0xa9b0a4, yaw);
    lot.block(Mat::GLASS, at(0.6, 0.), 1.15, 2.2, 1.22, 1.96, 0xb9d2cd, yaw);
    lot.block(Mat::PAINT, at(0.6, 0.), 2.2, 2.55, 1.4, 2.2, 0x2f7d52, yaw);
    for (k, side) in [(-1.9, -1.), (2.6, 1.)] {
        lot.block(Mat::PAINT, at(k, 0.), WALK, 1.35, 0.36, 0.36, 0xe9b41d, yaw);
        lot.block(Mat::PAINT, at(k, side * 1.9), 1.02, 1.1, 3.4, 0.07, 0xe8483a, yaw);
    }
    let high = |r: f64| 3.5 + 0.95 * (1. - r * r);
    let arch = |along: f64, r: f64, y: f64| {
        let p = lot.on(at(along, 0.), high(r) + y);
        crate::geom::v3(p.x + c * r * 4.6, p.y, p.z - s * r * 4.6)
    };
    let n = 8;
    for i in 0..n {
        let (u, v) = (i as f64 / 4. - 1., (i as f64 + 1.) / 4. - 1.);
        b.quad(Mat::GLASS, arch(-3.4, u, 0.), arch(3.4, u, 0.), arch(3.4, v, 0.), arch(-3.4, v, 0.), 0x62bd9b, 1.);
        for along in [-3.4, -1.1, 1.1, 3.4] {
            b.rod(Mat::STEEL, arch(along, u, -0.04), arch(along, v, -0.04), 0.045, 0xdfe3e0, 0.);
        }
    }
    for i in 0..=n {
        let r = i as f64 / 4. - 1.;
        b.rod(Mat::STEEL, arch(-3.4, r, -0.03), arch(3.4, r, -0.03), 0.03, 0xdfe3e0, 0.);
    }
    for along in [-2.6, 2.6] {
        lot.mast(Mat::STEEL, at(along, 0.), 0.09, 4.4, 0xdfe3e0);
        for side in [-1., 1.] {
            b.rod(Mat::STEEL, lot.on(at(along, 0.), 2.9), arch(along, side * 0.6, -0.05), 0.05, 0xdfe3e0, 0.);
        }
    }
    // Notice board and the green telephone boxes by the footway.
    lot.block(Mat::PAINT, at(-9.4, -5.6), 0.5, 2.1, 0.12, 2.6, 0x4a5663, yaw);
    for k in [-1.2, 1.2] {
        lot.mast(Mat::STEEL, at(-9.4 + k, -5.6), 0.05, 2.2, 0x4a5663);
    }
}
const KERBSTONE: u32 = 0xc0bfb8;
