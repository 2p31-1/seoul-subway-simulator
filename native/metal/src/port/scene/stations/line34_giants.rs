//! Large buildings beside exits of Lines 3 and 4, in place of the plain blocks
//! of the common data: the government offices at Gyeongbokgung (1760, 47353),
//! the pink stone store at Apgujeong (20445, 47187), the bus terminal with its
//! steps and the hotel tower above a store at the Express Bus Terminal (21122,
//! 22016), the brown round front and the glass store at Nowon (19915, 19916) and
//! the hospital at the National Police Hospital (18983, 27627), and offices,
//! stores and arcade houses at Anguk, Jeongbalsan, Baekseok, Suseo and
//! Chungmuro (22943, 22946, 42397, 41500, 19865, 1656, 1663). Outlines follow
//! OpenStreetMap (ODbL; ways 196076051, 136986976, 159117108, 309352819,
//! 381674544, 1338355163, 170199474, 780976646, 1222872598 and 597046051).
//! Heights the map does not give, colours and the division of the fronts are
//! read from the photographs and are estimates. The boards carry no names.
use super::line34_town::{Site, axes};
use super::town_parts::{Bands, Block, Form, Grid, Pen, Spot, length, sides, turn};
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;

const SIDES: [f64; 2] = [-1., 1.];
const OFFICES: [Spot; 4] = [[-238.5, -1036.], [-286., -1034.5], [-283., -939.], [-235.8, -940.6]];
const OFFICE_FOOT: [Spot; 16] = [
    [-267.6, -935.2],
    [-234.9, -936.3],
    [-236.2, -973.6],
    [-236.8, -1002.],
    [-238.5, -1039.6],
    [-268.9, -1038.5],
    [-284.8, -1038.],
    [-285.1, -1047.1],
    [-305.9, -1046.3],
    [-304.9, -1016.5],
    [-292., -1016.9],
    [-289.8, -953.5],
    [-303.4, -953.],
    [-302.1, -913.3],
    [-266.9, -914.5],
    [-267.2, -925.],
];
const ROUND_FRONT: [Spot; 19] = [
    [7193.3, -9813.7],
    [7261.4, -9836.],
    [7262.6, -9823.5],
    [7261.2, -9818.5],
    [7258.1, -9814.3],
    [7255., -9811.2],
    [7252.4, -9809.1],
    [7249.3, -9806.7],
    [7245.8, -9804.6],
    [7240.4, -9802.2],
    [7235., -9801.],
    [7226.3, -9799.1],
    [7214.4, -9798.7],
    [7208.8, -9799.4],
    [7204.1, -9800.8],
    [7200.1, -9803.2],
    [7198.5, -9804.3],
    [7195.4, -9809.],
    [7194.2, -9811.6],
];
const HOTEL: [Spot; 4] = [[2346.9, 6935.], [2409.2, 6911.3], [2365.6, 6797.5], [2303.2, 6821.2]];
const STORE: [Spot; 4] = [[2303.2, 6821.2], [2365.6, 6797.5], [2335.4, 6718.], [2272.7, 6741.9]];
const HOSPITAL: [Spot; 20] = [
    [12801.9, 7713.9],
    [12835.9, 7764.9],
    [12869.1, 7770.4],
    [12903.9, 7749.1],
    [12898., 7735.4],
    [12910.3, 7726.7],
    [12899.4, 7716.5],
    [12914.3, 7709.9],
    [12921.9, 7717.7],
    [12932.1, 7711.3],
    [12927.4, 7703.8],
    [12941.8, 7694.8],
    [12929.4, 7679.7],
    [12919.3, 7683.],
    [12911.3, 7675.7],
    [12900.1, 7682.7],
    [12873.3, 7649.2],
    [12833., 7677.1],
    [12827.8, 7687.9],
    [12797.2, 7708.],
];

const GLASS_HOUSE: [Spot; 8] = [
    [922.3, -1299.6],
    [923.5, -1290.5],
    [929.9, -1291.3],
    [929.5, -1294.4],
    [926.3, -1294.],
    [925.9, -1297.2],
    [928.1, -1297.4],
    [927.7, -1300.2],
];
const BRICK_HOUSE: [Spot; 13] = [
    [920.6, -1320.6],
    [920.2, -1321.7],
    [916.7, -1320.7],
    [919., -1311.],
    [922.4, -1311.8],
    [925.4, -1301.7],
    [927.3, -1302.1],
    [930.9, -1290.9],
    [935.9, -1292.4],
    [929.3, -1313.9],
    [928.9, -1315.3],
    [934.7, -1316.9],
    [933., -1323.5],
];
const HEAD_OFFICE: [Spot; 12] = [
    [791.4, -1311.9],
    [797.5, -1311.9],
    [829.8, -1311.9],
    [831.1, -1311.7],
    [853.8, -1312.],
    [855., -1311.9],
    [886.6, -1311.9],
    [893.6, -1311.9],
    [893.6, -1351.7],
    [885.8, -1351.7],
    [798.4, -1351.7],
    [791.4, -1351.7],
];
const TWIN_BLOCK: [Spot; 16] = [
    [11101.4, 8702.7],
    [11109.4, 8723.6],
    [11098.5, 8727.9],
    [11101.7, 8735.9],
    [11024.1, 8764.2],
    [11020.9, 8754.9],
    [11013.7, 8751.7],
    [11011., 8743.5],
    [11011.9, 8737.6],
    [11014.3, 8733.1],
    [11016.9, 8728.6],
    [11053.2, 8714.8],
    [11092.3, 8699.8],
    [11095.2, 8699.5],
    [11098., 8700.2],
    [11099.9, 8701.2],
];

/// By the centre in the common data.
pub(super) fn giant_block(x: f64, z: f64) -> Option<Block> {
    let own = |height, plan: &'static [Spot], form| Block { height, plan: Some(plan), form, draw: None };
    Some(match (x, z) {
        (-270., -981.) => Block { draw: Some(offices), ..own(82., &OFFICE_FOOT, None) },
        (4378., 4286.) => Block { height: 34., draw: Some(pink_store), ..Block::default() },
        // The record of a shed behind the terminal, which has none itself.
        (2479., 6711.) => Block { height: 6., draw: Some(terminal), ..Block::default() },
        (2356., 6866.) => {
            let foot = Grid {
                h: 40.,
                floors: 7.,
                bay: 5.,
                base: 6.,
                open: [0.4, 0.42],
                wall: 0xc6b9a2,
                pane: 0x46525a,
                foot: Some(0x515d62),
            };
            Block { draw: Some(hotel), ..own(144., &HOTEL, Some(Form::Grid(foot))) }
        }
        (2319., 6770.) => {
            let front = Grid {
                h: 48.,
                floors: 7.,
                bay: 8.,
                base: 7.,
                open: [0.5, 0.2],
                wall: 0xb69a8a,
                pane: 0x5a6166,
                foot: Some(0x4d585e),
            };
            own(48., &STORE, Some(Form::Grid(front)))
        }
        (7231., -9813.) => {
            let front = Grid {
                h: 56.,
                floors: 12.,
                bay: 3.4,
                base: 5.6,
                open: [0.5, 0.5],
                wall: 0x7f4e3c,
                pane: 0x27323a,
                foot: Some(0x39454b),
            };
            own(56., &ROUND_FRONT, Some(Form::Grid(front)))
        }
        (7350., -9879.) => {
            let front = Bands { h: 58., floors: 10., base: 6.5, wall: 0xc3c9c8, pane: 0x83a1a6, share: 0.62 };
            Block { height: 58., form: Some(Form::Bands(front)), ..Block::default() }
        }
        (12874., 7709.) => {
            let front = Bands { h: 25., floors: 6., base: 4.2, wall: 0xd8d2c2, pane: 0x3d566a, share: 0.44 };
            own(25., &HOSPITAL, Some(Form::Bands(front)))
        }
        // The builders' head office and its neighbour, white with arched tops
        // (22943), and the glass and the dark brick house before them (22946).
        (843., -1332.) => Block { draw: Some(arcade), ..own(63., &HEAD_OFFICE, Some(Form::Grid(office(63., 14., 0xd3d2cc)))) },
        (868., -1420.) => Block { height: 35., form: Some(Form::Grid(office(35., 8., 0xb4b3ad))), ..Block::default() },
        (929., -1307.) => Block { height: 18., draw: Some(glass_house), ..Block::default() },
        // Store of pale stone at Jeongbalsan (42397).
        (-18200., -10487.) => {
            let front = Grid {
                h: 50.,
                floors: 8.,
                bay: 9.,
                base: 7.,
                open: [0.34, 0.22],
                wall: 0xc7c5be,
                pane: 0x55706c,
                foot: Some(0x4c5659),
            };
            Block { height: 50., form: Some(Form::Grid(front)), ..Block::default() }
        }
        // Orange store and terminal at Baekseok with large blank panels (41500).
        // Which side the photograph shows is not known.
        (-16637., -8551.) => {
            let front = Grid {
                h: 38.,
                floors: 2.,
                bay: 13.,
                base: 13.,
                open: [0.66, 0.66],
                wall: 0xbf7650,
                pane: 0xcf9a74,
                foot: Some(0x5d7480),
            };
            Block { height: 38., form: Some(Form::Grid(front)), draw: Some(shop_band), ..Block::default() }
        }
        // Round white tower house at Suseo, brown on the lower floors (19865).
        (11059., 8732.) => {
            let front = Grid {
                h: 83.,
                floors: 20.,
                bay: 3.6,
                base: 5.,
                open: [0.62, 0.52],
                wall: 0xdcdcd7,
                pane: 0x557487,
                foot: Some(0x46525a),
            };
            Block { draw: Some(brown_floors), ..own(83., &TWIN_BLOCK, Some(Form::Grid(front))) }
        }
        // The long arcade houses at Chungmuro (1656, 1663): slabs with a pale
        // balcony along every floor, and the taller white one at the south end.
        (1584., 372.) => {
            let front = Bands { h: 48., floors: 13., base: 9., wall: 0xb8b4a9, pane: 0x4d565a, share: 0.5 };
            Block { height: 48., form: Some(Form::Bands(front)), ..Block::default() }
        }
        (1574., 249.) => {
            let front = Bands { h: 35., floors: 9., base: 8., wall: 0xb1ada3, pane: 0x4d565a, share: 0.5 };
            Block { height: 35., form: Some(Form::Bands(front)), ..Block::default() }
        }
        (1589., 428.) => {
            let front = Grid {
                h: 63.,
                floors: 17.,
                bay: 3.3,
                base: 8.,
                open: [0.6, 0.46],
                wall: 0xcac7be,
                pane: 0x4a5459,
                foot: Some(0x4d565a),
            };
            Block { height: 63., form: Some(Form::Grid(front)), ..Block::default() }
        }
        _ => return None,
    })
}
/// White piers close together with tall windows between them.
fn office(h: f64, floors: f64, wall: u32) -> Grid {
    Grid { h, floors, bay: 3.4, base: 4.5, open: [0.62, 0.74], wall, pane: 0x39454e, foot: Some(0x39434a) }
}
/// Width and length that the far view uses where one block of the common data
/// covers a tower and a low building.
pub(super) fn giant_size(x: f64, z: f64) -> Option<[f64; 2]> {
    ((x, z) == (2356., 6866.)).then_some([44., 34.])
}

/// Round heads over the windows of the top floor.
fn arcade(d: &Pen, plan: &[Spot]) {
    let y = 61.4;
    for (_, a, z) in sides(plan) {
        let n = js::floor(length(a, z) / 3.4);
        let on = |u: f64| [a[0] + (z[0] - a[0]) * u, a[1] + (z[1] - a[1]) * u];
        for j in js::range(0., n) {
            for (step, high) in [(0.31, 0.35), (0.25, 0.75), (0.14, 1.05)] {
                let c = (j + 0.5) / n;
                d.sheet(Mat::PAINT, [on(c - step / n), on(c + step / n)], [y - 1.2, y - 0.1 + high], 0x39454e, 0.1);
            }
        }
    }
}
/// A glass box on a pale foot beside towers of dark brick.
fn glass_house(d: &Pen, _: &[Spot]) {
    let box_ = turn(GLASS_HOUSE.to_vec());
    d.prism(&box_, -3., 3.6, 0xb7b3a8, 0x8d908f);
    d.prism(&box_, 3.6, 17.4, 0x6f979d, 0x6b655c);
    for (i, a, z) in sides(&box_) {
        let l = length(a, z);
        let n = js::max(1., js::round(l / 1.7));
        for f in js::range(0., 5.) {
            let y = 3.6 + 2.76 * f;
            d.wall(a, z, y - 0.06, y + 0.1, 0x4f6a70, 0.06);
            for j in js::range(0., n) {
                d.pane([a, z], [(j + 0.03) / n, (j + 0.97) / n], [y + 0.12, y + 2.68], 0x84aeb3, i * 31. + j + f * 7.);
            }
        }
    }
    let brick = turn(BRICK_HOUSE.to_vec());
    d.prism(&brick, -3., 18., 0x57524c, 0x77756f);
    for (i, a, z) in sides(&brick) {
        if length(a, z) > 4. {
            for f in js::range(0., 5.) {
                d.pane([a, z], [0.42, 0.58], [2.6 + 3.1 * f, 4.2 + 3.1 * f], 0x2b3338, i + f);
            }
        }
    }
}
/// A pale canopy over the shop windows.
fn shop_band(d: &Pen, plan: &[Spot]) {
    for (_, a, z) in sides(plan) {
        d.wall(a, z, 11.6, 12.8, 0xdccbb0, 0.5);
        d.wall(a, z, 6., 7., 0xdccbb0, 0.35);
    }
}
/// Brown stone between the windows of the lower storeys.
fn brown_floors(d: &Pen, plan: &[Spot]) {
    let storey = (83. - 5. - 1.2) / 20.;
    for (_, a, z) in sides(plan) {
        for f in js::range(0., 9.) {
            let y = 5. + storey * f;
            d.wall(a, z, y - 0.7, y + 0.75, 0xb27a5a, 0.09);
        }
    }
}
/// Pale fins over the whole height before dark glass, on a low building.
fn offices(d: &Pen, foot: &[Spot]) {
    d.prism(foot, -3., 8.5, 0xb9b6ac, 0x8d908f);
    for (i, a, z) in sides(foot) {
        if length(a, z) > 6. {
            d.pane([a, z], [0.04, 0.96], [1.2, 6.6], 0x39434a, i);
        }
    }
    let plan = turn(OFFICES.to_vec());
    let (low, high) = (8.5, 82.);
    d.prism(&plan, low, high - 1.4, 0x2d3438, 0x8d908f);
    let storey = (high - low - 6.) / 18.;
    for (i, a, z) in sides(&plan) {
        let l = length(a, z);
        let (x, y) = ((z[0] - a[0]) / l, (z[1] - a[1]) / l);
        // Along the wall and out of it.
        let on = |u: f64, o: f64| [a[0] + x * u - y * o, a[1] + y * u + x * o];
        let n = js::round(l / 3.3);
        for f in js::range(0., 18.) {
            let y = low + 3.5 + storey * f;
            d.wall(a, z, y, y + 0.9, 0x565c5e, 0.06);
            for j in js::range(0., n) {
                d.pane([a, z], [(j + 0.22) / n, (j + 0.78) / n], [y + 1.1, y + storey - 0.2], 0x2f3b43, i * 31. + j);
            }
        }
        for j in js::range_to(0., n) {
            let u = js::max(0.45, js::min(l - 0.45, l * j / n));
            let (p, q) = (on(u - 0.45, 0.), on(u + 0.45, 0.));
            let (r, s) = (on(u - 0.45, 0.85), on(u + 0.45, 0.85));
            for (from, to) in [(p, r), (r, s), (s, q)] {
                d.wall(from, to, low, high, 0xc3bfb3, 0.);
            }
        }
        d.wall(a, z, high - 2.2, high - 1., 0xc3bfb3, 0.5);
    }
}
/// Pink granite with a row of tall piers before dark glass, a porch with a
/// gable towards the station and a box on the roof.
fn pink_store(d: &Pen, _: &[Spot]) {
    const PINK: u32 = 0xb3958a;
    const PALE: u32 = 0xcbb5aa;
    let at = axes(4378., 4286., 0.5884);
    let s = Site { d, at };
    let (half, front, h) = (33.5, 36., 34.);
    s.capped([0., 0., 2. * half, 2. * front], -4., h, PINK, 0x8f8f8c);
    for (low, high, out) in [(4.6, 5.3, 0.25), (27., 28.6, 0.7), (h - 0.8, h + 0.5, 0.4)] {
        for k in SIDES {
            s.block([0., k * (front + out / 2.), 2. * (half + out), out], low, high, PALE);
            s.block([k * (half + out / 2.), 0., out, 2. * front], low, high, PALE);
        }
    }
    // Panels of dark glass between the piers on the station side.
    s.block([0., front + 0.05, 46., 0.1], 6., 26.6, 0x2f3438);
    for i in js::range_to(-3., 3.) {
        s.block([i * 7.6, front + 0.7, 2.2, 1.4], 5.3, 27., PALE);
    }
    for k in SIDES {
        s.block([k * (half + 0.05), 8., 0.1, 34.], 14., 26., 0x2f3438);
        s.block([k * 28.5, front + 0.05, 5., 0.1], 9., 24., 0x8d7a72);
    }
    // Shop windows at the foot.
    for i in js::range_to(-3., 3.) {
        if js::abs(i) > 1. {
            s.block([i * 9.2, front + 0.08, 7., 0.1], 0.5, 4.1, 0x3b444a);
        }
    }
    s.block([0., front + 2.6, 19., 5.2], 6.4, 7.6, PALE);
    s.block([0., front + 0.1, 15., 0.12], 0., 5.6, 0x353e44);
    for i in [-1.5, -0.5, 0.5, 1.5] {
        let p = at(i * 5.6, front + 4.4);
        d.b.rod(Mat::PAINT, d.at(p, -0.5), d.at(p, 6.4), 0.62, 0xd3c3b9, 0.);
        s.block([i * 5.6, front + 4.4, 1.6, 1.6], -0.5, 0.5, PALE);
    }
    let gable = |v: f64| -> [Vector3; 3] { [d.at(at(-9.8, v), 7.6), d.at(at(9.8, v), 7.6), d.at(at(0., v), 11.)] };
    let (near, far) = (gable(front + 5.3), gable(front));
    d.b.quad(Mat::BASE, near[0], near[1], near[2], near[2], PALE, 6.);
    d.b.quad(Mat::BASE, near[1], far[1], far[2], near[2], 0xa89c94, 6.);
    d.b.quad(Mat::BASE, far[0], near[0], near[2], far[2], 0xa89c94, 6.);
    s.block([14., 12., 17., 11.], h, h + 7., PALE);
}
/// Ten storeys that step back on both sides, with white parapets, a sloping
/// brick front towards the street and a long low wing beside it.
fn terminal(d: &Pen, _: &[Spot]) {
    const WHITE: u32 = 0xd9d8d2;
    const BRICK: u32 = 0xa4583f;
    let at = axes(2445., 6766.3, 0.364);
    let s = Site { d, at };
    let front = -78.;
    for f in js::range(0., 10.) {
        let (w, l, low) = (75. - 5.4 * f, 156. - 1.6 * f, if f > 0. { 1.4 + 4.9 * f } else { -6. });
        let sill = 1.4 + 4.9 * f + 1.7;
        s.capped([0., 0., w, l], low, sill, WHITE, 0xa9aaa6);
        s.capped([0., 0., w - 1.6, l - 1.6], sill, 1.4 + 4.9 * (f + 1.), 0x3c464c, 0xa9aaa6);
        for j in js::range(1., 22.) {
            // Posts between the windows of the long sides.
            let v = (j / 22. - 0.5) * (l - 1.6);
            for k in SIDES {
                s.block([k * (w / 2. - 0.7), v, 0.3, 0.6], sill, 1.4 + 4.9 * (f + 1.), WHITE);
            }
        }
    }
    // The front leans back: wide at the foot, narrow at the top.
    let p = |u: f64, v: f64, y: f64| d.at(at(u, v), y);
    let slab = |[a, b]: [f64; 2], [c, e]: [f64; 2], out: f64, high: f64, color: u32| {
        let (v, w) = (front - out, front + 7.);
        let quad = |k: [Vector3; 4]| d.b.quad(Mat::BASE, k[0], k[1], k[2], k[3], color, 6.);
        quad([p(b, v, -1.), p(a, v, -1.), p(c, v, high), p(e, v, high)]);
        quad([p(a, v, -1.), p(a, w, -1.), p(c, w, high), p(c, v, high)]);
        quad([p(b, w, -1.), p(b, v, -1.), p(e, v, high), p(e, w, high)]);
        quad([p(e, v, high), p(c, v, high), p(c, w, high), p(e, w, high)]);
    };
    slab([-17., 17.], [-6.5, 4.5], 2.2, 48., BRICK);
    slab([-8.6, -3.4], [-5.6, -1.6], 2.9, 50., WHITE);
    slab([-1., 6.], [0.4, 2.8], 2.5, 42., 0x8f4a35);
    s.block([-1.5, front + 9., 13., 12.], 48., 54.5, BRICK);
    // Entrance at the foot, and the wing along the street.
    s.block([0., front - 4.5, 44., 9.], 4.6, 5.8, 0xc9ccca);
    s.block([0., front - 2.4, 40., 0.4], 0., 4.4, 0x45555c);
    let wing: Vec<Spot> = [[37.5, front], [279.5, front], [279.5, front + 28.], [37.5, front + 28.]].map(|[u, v]| at(u, v)).to_vec();
    let bands = Bands { h: 13.5, floors: 2., base: 5.2, wall: 0xc9cbc7, pane: 0x5b8088, share: 0.6 };
    Form::Bands(bands).draw(d, &turn(wing));
    // The shed of the record.
    let shed = Site { d, at: axes(2479., 6711., 0.364) };
    shed.block([0., 0., 11., 11.], -2., 6., 0xb7b5ae);
}
/// The tower above the lower storeys of the hotel, with cut corners.
fn hotel(d: &Pen, _: &[Spot]) {
    let at = axes(2356., 6866., 0.364);
    let (w, l, c) = (17., 22., 5.);
    let plan = [[-w + c, -l], [w - c, -l], [w, -l + c], [w, l - c], [w - c, l], [-w + c, l], [-w, l - c], [-w, -l + c]];
    let plan = turn(plan.map(|[u, v]| at(u, v)).to_vec());
    let bands = Bands { h: 138., floors: 28., base: 41., wall: 0xd3d5d3, pane: 0x303b43, share: 0.48 };
    Form::Bands(bands).draw(d, &plan);
    Site { d, at }.block([0., 0., 26., 34.], 138., 144., 0xd9dad8);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each plan turns once and never crosses itself.
    #[test]
    fn plans_are_simple() {
        for plan in [&OFFICES[..], &OFFICE_FOOT, &ROUND_FRONT, &HOTEL, &STORE, &HOSPITAL, &GLASS_HOUSE, &BRICK_HOUSE, &HEAD_OFFICE, &TWIN_BLOCK] {
            let side = |a: Spot, b: Spot, p: Spot| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            let all: Vec<_> = sides(plan).collect();
            for (i, a, b) in &all {
                for (j, c, e) in &all {
                    let apart = side(*a, *b, *c) * side(*a, *b, *e) >= -1e-9 || side(*c, *e, *a) * side(*c, *e, *b) >= -1e-9;
                    assert!(j <= i || apart, "{a:?} {c:?}");
                }
            }
        }
    }
}
