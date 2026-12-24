//! The ground in front of Namwirye: the one-way access road round the curved
//! front with its bus bay, the small car park below the embankment and the
//! footbridge over Heolleung-ro. Lines, exits and stops are those of the map
//! (ways 1021851308, 1206205728, 1206205729 and 1119878752). Finishes follow
//! photographs 43446 to 43475 and 47052 to 47061; widths and heights are estimates.
use super::lot::*;
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

/// From the road at the car park to the main road, as the traffic runs.
const ACCESS: [Point; 13] = [
    [14341.3, 11462.6],
    [14329.3, 11463.9],
    [14319.7, 11459.6],
    [14306., 11444.6],
    [14295.1, 11432.5],
    [14273.8, 11419.3],
    [14266.2, 11414.6],
    [14261.3, 11409.9],
    [14258.2, 11405.2],
    [14256.9, 11399.9],
    [14257.3, 11394.8],
    [14259.4, 11388.7],
    [14282.5, 11353.3],
];
const PARK: [Point; 5] = [[14305.4, 11447.], [14297.5, 11452.], [14291.8, 11466.4], [14312.2, 11479.6], [14325., 11465.2]];
pub const GROUND: [Point; 14] = [
    [14329., 11459.],
    [14314., 11481.],
    [14291., 11467.],
    [14270., 11445.],
    [14243., 11422.],
    [14238., 11393.],
    [14251., 11387.],
    [14273., 11354.],
    [14287., 11362.],
    [14267., 11394.],
    [14268., 11403.],
    [14284., 11411.],
    [14304., 11425.],
    [14321., 11445.],
];
const HALF: f64 = 3.1;
/// The bay of the buses lies on the right.
const BAY: [f64; 4] = [68., 73., 95., 100.];
const CROSSING: f64 = 60.5;
/// Where the pavement of the two main roads begins.
const MOUTHS: [f64; 2] = [11., 8.];

fn bay(t: f64) -> f64 {
    HALF + 2.7 * js::max(0., js::min(1., js::min((t - BAY[0]) / (BAY[1] - BAY[0]), (BAY[3] - t) / (BAY[3] - BAY[2]))))
}

pub fn namwirye_yard(b: &Batch, st: &Platform) {
    let Some(lot) = Lot::new(b) else { return };
    let path = Path::new(&ACCESS);
    let [start, end] = [MOUTHS[0], path.length() - MOUTHS[1]];
    let rng = random(82105.);
    // The mouths climb over the footways of the main roads.
    let rise = |t: f64| ROAD + 0.14 * js::max(0., js::max(1. - (t - start) / 5., 1. - (end - t) / 5.));
    lot.strip(BLACKTOP, &path, [start, end], &|_| -HALF, &bay, &rise);
    let left = |_: f64| -HALF;
    // The building side has a broad paved apron under the hall, the other a
    // footway with the stop. The car park opens on the left.
    let gate = [21., 30., 40., 47.];
    let far = |t: f64| {
        let k = |a: f64, z: f64| js::max(0., js::min(1., (t - a) / (z - a)));
        -HALF - 0.18 - 2.6 - 14. * k(47., 54.) * (1. - k(118., 126.))
    };
    for [u, v] in [[start + 3., gate[0]], [gate[3], end - 3.]] {
        lot.kerb(&path, [u, v], &left, -1.);
        lot.strip(GREY_BLOCK, &path, [u, v], &far, &|_| -HALF - 0.18, &|_| WALK);
    }
    let right = [start + 3., end - 3.];
    lot.kerb(&path, right, &bay, 1.);
    let outer = |t: f64| bay(t) + 0.18 + 2.7 + 1.3 * js::max(0., js::min(1., js::min((t - 64.) / 5., (104. - t) / 5.)));
    lot.strip(GREY_BLOCK, &path, right, &|t| bay(t) + 0.18, &outer, &|_| WALK);
    // Tactile paving along the stop and from the crossing to the escalators.
    for (from, to, q) in [(70., 98., 1.1), (56., 66., 1.1)] {
        lot.strip((Mat::RIBS, 0xffffff), &path, [from, to], &|t| bay(t) + q, &|t| bay(t) + q + 0.6, &|_| WALK + 0.015);
    }
    lot.strip((Mat::RIBS, 0xffffff), &path, [58., 104.], &|_| -HALF - 2.4, &|_| -HALF - 1.8, &|_| WALK + 0.015);
    marks(&lot, &path, [start, end]);
    parking(&lot, &rng);
    // Planted wedge between the access road and the car park, with the flags.
    let bed: [Point; 4] = [[14306.4, 11450.6], [14304., 11453.2], [14314.4, 11462.6], [14316.6, 11460.6]];
    lot.patch((Mat::STONE, 0x7d6148), &bed, WALK + 0.02);
    lot.rim(&bed);
    lot.shrubs(&bed, 0.9, 0.7, 0x8b4a40, &rng);
    for i in 0..3 {
        let p = [14307.4 + 1.5 * i as f64, 11453.2 + 1.45 * i as f64];
        lot.mast(Mat::STEEL, p, 0.05, 9.2 + 0.7 * i as f64, 0xd4d7d8);
    }
    // Exit pillars stand by the kerb, 5 beside the escalators and 1 before the
    // glazed foot of the hall.
    let en = &*st.stop.en;
    lot.pillar([14289.6, 11434.4], path.yaw(62.), &st.stop.name, en, "5", [0.5, 5.4]);
    lot.pillar(path.at(112., -HALF - 1.1), path.yaw(112.), &st.stop.name, en, "1", [0.5, 5.4]);
    for t in [77., 90.] {
        lot.bus_roof(path.at(t, bay(t) + 2.5), path.yaw(t), 4.2);
    }
    for t in [48., 71., 92., 113., 136.] {
        lot.lamp(path.at(t, -HALF - 0.75), path.yaw(t) + js::PI / 2., 6.8, 0x8c9296);
    }
    for t in js::through(30., 56., 2.6) {
        lot.bollard(path.at(t, HALF + 0.55), 0xe2482f);
    }
    // Young pines behind the stop, then a dense belt of saplings towards the
    // road and the car park.
    for t in [66., 86., 104., 127.] {
        for k in 0..3 {
            let p = path.at(t + 2.2 * k as f64, outer(t) + 2.2 + rng.next() * 1.8);
            lot.red_pine(p, 8.2 + rng.next() * 2., &rng);
        }
    }
    for t in js::through(24., 60., 1.5) {
        let p = path.at(t, outer(t) + 1. + rng.next() * 2.4);
        let q = [p[0] + 0.8, p[1] + 0.8];
        lot.shrubs(&[p, [q[0], p[1]], q, [p[0], q[1]]], 0.7, 2.1, 0x7f7a4a, &rng);
    }
    footbridge(&lot);
}

/// Edge lines, the bay with its letters, the arrows and the raised crossing.
fn marks(lot: &Lot, path: &Path, [start, end]: Point) {
    let clear = [[start + 5., CROSSING - 3.9], [CROSSING + 3.9, end - 6.]];
    for span in clear {
        lot.stripe(path, span, &|_| -HALF + 0.3, 0.12, LINE);
        lot.stripe(path, span, &|t| bay(t) - 0.3, 0.12, if span[0] < 50. { AMBER } else { LINE });
    }
    lot.stripe(path, [BAY[0] + 1., BAY[3] - 1.], &|_| HALF - 0.05, 0.12, LINE);
    for t in [BAY[1] + 1., (BAY[1] + BAY[2]) / 2., BAY[2] - 1.] {
        lot.line(path.at(t, HALF), path.at(t, HALF + 2.4), 0.12, LINE);
    }
    // BUS, three times as tall as wide, read by the driver.
    let letters: [&[[f64; 4]]; 3] = [
        &[[0., 0., 0., 1.], [0., 0., 0.8, 0.], [0., 0.5, 0.8, 0.5], [0., 1., 0.8, 1.], [1., 0.06, 1., 0.44], [1., 0.56, 1., 0.94]],
        &[[0., 0., 0., 1.], [1., 0., 1., 1.], [0., 0., 1., 0.]],
        &[[0., 0., 1., 0.], [0., 0.5, 1., 0.5], [0., 1., 1., 1.], [0., 0.5, 0., 1.], [1., 0., 1., 0.5]],
    ];
    for base in [76., 87.] {
        for (i, letter) in letters.iter().enumerate() {
            let point = |u: f64, v: f64| path.at(base + v * 2.4, HALF + 0.42 + 0.68 * i as f64 + 0.44 * u);
            for [a, c, d, e] in *letter {
                lot.line(point(*a, *c), point(*d, *e), if a == d { 0.11 } else { 0.26 }, LINE);
            }
        }
    }
    for t in [40., 72., 104., 138.] {
        lot.line(path.at(t, 0.), path.at(t + 2.6, 0.), 0.16, LINE);
        for i in 0..5 {
            let w = 1.1 - 0.22 * i as f64;
            let at = t + 2.6 + 0.28 * (i as f64 + 0.5);
            lot.paint(path.at(at, 0.), path.yaw(at), w, 0.29, LINE);
        }
    }
    // Zebra between two red ramps with white teeth.
    for q in js::through(-HALF + 0.35, HALF, 0.9) {
        lot.line(path.at(CROSSING - 1.9, q), path.at(CROSSING + 1.9, q), 0.45, LINE);
    }
    for s in [-1., 1.] {
        let t = CROSSING + s * 2.9;
        lot.paint(path.at(t, 0.), path.yaw(t), 2. * HALF - 0.1, 1.5, 0xa8483c);
        for q in [-1.9, 0., 1.9] {
            for i in 0..4 {
                let along = t + s * (0.62 - 0.34 * i as f64);
                let p = path.at(along, q);
                let mut top = lot.on(p, 0.);
                top.y += ROAD + 0.03;
                let w = 0.2 + 0.36 * i as f64;
                lot.b.block(Mat::BASE, top.x, top.y, top.z, w, 0.008, 0.34, LINE, path.yaw(along));
            }
        }
    }
}

/// Bays along the foot of the embankment behind a concrete wall.
fn parking(lot: &Lot, rng: &Random) {
    lot.patch(BLACKTOP, &PARK, ROAD - 0.004);
    let (a, z) = (PARK[2], PARK[3]);
    let long = js::hypot(&[z[0] - a[0], z[1] - a[1]]);
    let (dx, dz) = ((z[0] - a[0]) / long, (z[1] - a[1]) / long);
    // Out from the wall is to the left of the direction a → z.
    let at = |t: f64, q: f64| [a[0] + dx * t + dz * q, a[1] + dz * t - dx * q];
    let yaw = js::atan2(dx, dz);
    let bays = js::floor((long - 0.6) / 2.5);
    for i in js::range_to(0., bays) {
        let t = 0.4 + i * 2.5;
        lot.line(at(t, 0.4), at(t, 5.2), 0.11, LINE);
        if i == bays {
            break;
        }
        // Two blue bays by the hall, one left free.
        if i < 2. {
            lot.paint(at(t + 1.25, 2.8), yaw, 4.7, 2.36, 0x2f8fd0);
            lot.paint(at(t + 1.25, 2.8), yaw, 0.9, 0.9, LINE);
        }
        lot.block(Mat::RUBBER, at(t + 1.25, 0.9), ROAD, ROAD + 0.12, 0.14, 1.7, 0x2b2d2f, yaw);
        if i != 1. && rng.next() < 0.86 {
            lot.car(at(t + 1.25, 2.9), yaw + js::PI / 2., rng);
        }
    }
    let wall = |t: f64| at(t, -0.25);
    let n = js::ceil(long / 4.);
    for i in js::range(0., n) {
        let t = (i + 0.5) * long / n;
        lot.block(Mat::CEMENT, wall(t), -0.5, 2.5, 0.32, long / n, 0x9b9a93, yaw);
        lot.block(Mat::CEMENT, wall(t), 2.5, 2.62, 0.44, long / n, 0xb7b6ae, yaw);
        // The slope above the wall is planted with small trees.
        let p = at(t + rng.next(), -1.6);
        lot.shrubs(&[p, [p[0] + 1.2, p[1]], [p[0] + 1.2, p[1] + 1.2], [p[0], p[1] + 1.2]], 0.8, 3., 0x6f7d4c, rng);
    }
    // Pay machine, barrier and the blue parking sign.
    lot.block(Mat::PAINT, [14321.6, 11466.4], ROAD, 1.55, 0.5, 0.42, 0xe9a81d, 0.6);
    lot.block(Mat::PAINT, [14322.8, 11465.2], ROAD, 1.1, 0.34, 0.34, 0xe9a81d, 0.6);
    lot.block(Mat::PAINT, [14321.4, 11467.6], 0.92, 1.02, 0.08, 4.2, 0xe8483a, -0.65);
    lot.mast(Mat::STEEL, at(3.8, 5.9), 0.04, 2.9, 0xa9aeb0);
    lot.block(Mat::PAINT, at(3.8, 5.94), 2.1, 2.9, 0.05, 0.72, 0x2a5ea8, yaw);
}

/// Steel footbridge from the second floor over both carriageways.
fn footbridge(lot: &Lot) {
    let (a, z): (Point, Point) = ([14241.2, 11393.], [14300.6, 11312.9]);
    let long = js::hypot(&[z[0] - a[0], z[1] - a[1]]);
    let (dx, dz) = ((z[0] - a[0]) / long, (z[1] - a[1]) / long);
    let yaw = js::atan2(dx, dz);
    let deck = lot.level(a) + 7.95;
    let at = |t: f64, q: f64, y: f64| crate::geom::v3(a[0] + dx * t - dz * q, deck + y, a[1] + dz * t + dx * q);
    let part = |key: Mat, q: f64, low: f64, high: f64, w: f64, color: u32| {
        let p = at(long / 2., q, (low + high) / 2.);
        lot.b.block(key, p.x, p.y, p.z, w, high - low, long, color, yaw);
    };
    part(Mat::BASE, 0., -0.28, 0., 3.7, 0x9aa1a3);
    part(Mat::STEEL, 0., -1.25, -0.28, 1.7, 0xb7bdbf);
    for s in [-1., 1.] {
        part(Mat::STEEL, s * 1.86, -0.42, 0.14, 0.09, 0xc4c9ca);
        part(Mat::GLASS, s * 1.78, 0.14, 1.16, 0.03, 0xa9cfd2);
        part(Mat::STEEL, s * 1.78, 1.16, 1.22, 0.07, 0xb7bdbf);
    }
    for t in js::through(1., long, 2.) {
        for s in [-1., 1.] {
            lot.b.rod(Mat::STEEL, at(t, s * 1.78, 0.), at(t, s * 1.78, 1.18), 0.03, 0xb7bdbf, 0.);
        }
        // Ribs carry the cantilevered edges of the deck.
        let p = at(t, 0., -0.5);
        lot.b.block(Mat::STEEL, p.x, p.y, p.z, 3.5, 0.26, 0.09, 0xa9b0b2, yaw);
    }
    for t in [3., 37., 66.2, 94.] {
        let p = at(t, 0., 0.);
        let foot = lot.level([p.x, p.z]) - 0.4;
        lot.b.block(Mat::CEMENT, p.x, (foot + deck - 1.25) / 2., p.z, 1.7, deck - 1.25 - foot, 0.95, 0xc2c2bc, yaw);
    }
    // One straight flight down to the far footway, along the road.
    let (u, v): (Point, Point) = ([14302.6, 11313.8], [14314.4, 11321.4]);
    let run = js::hypot(&[v[0] - u[0], v[1] - u[1]]);
    let turn = js::atan2(v[0] - u[0], v[1] - u[1]);
    let low = lot.level(v) + 0.2;
    let n = 46.;
    for i in js::range(0., n) {
        let k = (i + 0.5) / n;
        let y = deck + (low - deck) * k;
        lot.b.block(Mat::CEMENT, u[0] + (v[0] - u[0]) * k, y - 0.12, u[1] + (v[1] - u[1]) * k, 2.4, 0.24, run / n + 0.03, 0xb9bab5, turn);
    }
    let (ex, ez) = ((v[1] - u[1]) / run, -(v[0] - u[0]) / run);
    for s in [-1.2, 1.2] {
        let rail = |k: f64, y: f64| crate::geom::v3(u[0] + (v[0] - u[0]) * k + ex * s, deck + (low - deck) * k + y, u[1] + (v[1] - u[1]) * k + ez * s);
        lot.b.quad(Mat::GLASS, rail(0., 0.1), rail(1., 0.1), rail(1., 1.1), rail(0., 1.1), 0xa9cfd2, 1.);
        lot.b.quad(Mat::STEEL, rail(0., -0.4), rail(1., -0.4), rail(1., 0.06), rail(0., 0.06), 0xb7bdbf, 1.);
        lot.b.rod(Mat::STEEL, rail(0., 1.12), rail(1., 1.12), 0.035, 0xb7bdbf, 0.);
    }
}
