//! Old gates, a cathedral, markets and other well-known buildings within sight
//! of exits of Lines 3 and 4: Gwanghwamun and the first courts of the palace
//! behind it (1570, 53360), Donhwamun (22950), Unhyeongung (1847), Sungnyemun
//! (21967, 21968), Hyehwamun (21886), Myeongdong Cathedral (20294, 21939), the
//! tower and the long market halls at Dongdaemun (1781, 1784), the hotel beside
//! Heunginjimun (22621), the old bank with its two corner domes (53588), the red
//! brick theatre and gallery at Hyehwa (1932) and the bakery and the hotel at
//! Dongguk University (1800, 53573), the theatre at Myeongdong (3431), the stone
//! stores and the towers at Hoehyeon (1948, 23036), the tower in white bands at
//! Seoul Station (21776) and the library, the fire station and the store in
//! Gwacheon and Pyeongchon (46337, 46194, 34404). Outlines follow OpenStreetMap (ODbL).
//! Heights the map does not give, colours and parts are read from the
//! photographs and are estimates.
use super::line34_town::{Site, axes};
use super::line78_town::tile_of;
use super::town_parts::{Bands, Block, Form, Grid, Pen, Spot, length, round, sides, turn};
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::land::Land;
use crate::scene::materials::LightMode;
use crate::scene::seoul_landmarks::pavement;

const SIDES: [f64; 2] = [-1., 1.];
const TILES: u32 = 0x43484b;
const PLASTER: u32 = 0xcdcac2;
const BRICK: u32 = 0x8b4c3b;
const TRIM: u32 = 0x6e655c;
static TOWER: [Spot; 9] = [
    [2695.9, -319.6],
    [2702.7, -325.6],
    [2728.7, -325.4],
    [2734.8, -319.],
    [2735.5, -270.5],
    [2731.9, -267.2],
    [2701., -267.5],
    [2695.9, -271.9],
    [2695.9, -294.3],
];
static MARKET_WEST: [Spot; 19] = [
    [2518.7, -382.],
    [2522.9, -375.9],
    [2523.2, -371.3],
    [2523.2, -365.1],
    [2506.5, -365.2],
    [2474.9, -366.1],
    [2466.3, -366.4],
    [2457.8, -366.6],
    [2429.1, -367.5],
    [2422.1, -365.8],
    [2338.6, -366.],
    [2302.3, -369.6],
    [2271.2, -370.2],
    [2234.7, -369.8],
    [2228.7, -371.7],
    [2205.4, -371.],
    [2173., -368.6],
    [2173., -377.9],
    [2208.4, -380.3],
];
static MARKET_EAST: [Spot; 9] = [
    [2777.9, -391.7],
    [2778.5, -379.2],
    [2569.6, -367.1],
    [2533.7, -366.3],
    [2533.8, -371.1],
    [2533.9, -376.1],
    [2538.8, -381.4],
    [2771.7, -394.],
    [2775., -392.8],
];
static BANK: [Spot; 51] = [
    [234.2, 416.1],
    [228., 408.3],
    [233.6, 403.8],
    [235.9, 402.],
    [237.9, 404.7],
    [243.5, 400.3],
    [247.7, 405.6],
    [242., 410.1],
    [258.9, 432.3],
    [261., 430.1],
    [263.5, 430.],
    [265.6, 431.7],
    [266.1, 434.2],
    [265.1, 436.3],
    [262.8, 437.4],
    [264.9, 440.2],
    [255.2, 447.9],
    [252., 443.9],
    [245., 449.3],
    [247.9, 452.9],
    [249.8, 455.4],
    [247.2, 457.4],
    [244.6, 457.7],
    [240.6, 452.6],
    [232.2, 459.3],
    [235.6, 463.1],
    [231.1, 466.7],
    [222.3, 473.6],
    [220.4, 471.],
    [217.9, 473.],
    [215.3, 472.8],
    [213.6, 471.1],
    [213.2, 468.8],
    [214.3, 466.7],
    [216.3, 465.5],
    [212.5, 460.5],
    [205.7, 451.2],
    [200.3, 444.1],
    [187.9, 453.6],
    [185., 455.9],
    [186.5, 457.7],
    [181.4, 461.6],
    [176.6, 455.5],
    [179.5, 453.3],
    [176.9, 450.],
    [170.6, 442.5],
    [174.2, 439.7],
    [188.4, 428.5],
    [192.6, 433.8],
    [201.5, 426.8],
    [208.8, 435.7],
];
static THEATRE: [Spot; 33] = [
    [2216.5, -1713.9],
    [2236.9, -1692.7],
    [2231., -1687.2],
    [2225.7, -1682.6],
    [2225.3, -1672.7],
    [2233.7, -1672.8],
    [2233.5, -1659.8],
    [2229.4, -1659.8],
    [2229.5, -1662.],
    [2223.8, -1662.1],
    [2223.9, -1666.2],
    [2210.9, -1666.2],
    [2210.9, -1664.5],
    [2203.7, -1664.5],
    [2203.5, -1661.2],
    [2198.9, -1661.2],
    [2198.9, -1663.2],
    [2197.3, -1663.2],
    [2191.7, -1668.8],
    [2191.8, -1674.4],
    [2187.6, -1674.5],
    [2187.6, -1679.6],
    [2181.1, -1679.8],
    [2181.2, -1672.2],
    [2175.8, -1672.],
    [2176.1, -1695.6],
    [2173.6, -1695.7],
    [2173.6, -1701.4],
    [2187.2, -1701.6],
    [2187.1, -1698.6],
    [2195.8, -1698.6],
    [2195.9, -1700.6],
    [2202.4, -1700.5],
];
static BAKERY: [Spot; 8] = [
    [2373.3, 718.6],
    [2373.1, 710.4],
    [2410.5, 709.7],
    [2409.4, 734.],
    [2394.7, 734.8],
    [2394.4, 722.6],
    [2378.9, 722.9],
    [2378.5, 718.5],
];
static STAGE: [Spot; 11] = [
    [530.6, 195.6], [560.8, 192.2], [565.6, 233.8], [560.2, 237.9], [539.9, 240.2], [541.2, 249.2],
    [528.3, 250.9], [526.1, 231.7], [522.2, 232.2], [520.8, 217.4], [534.8, 215.1],
];
static HALLS: [[Spot; 4]; 3] = [
    [[8274.1, 7728.1], [8334.9, 7705.3], [8353.9, 7755.9], [8293.1, 7778.7]],
    [[8261.0, 7891.1], [8235.5, 7832.5], [8285.0, 7810.9], [8310.5, 7869.5]],
    [[8343.3, 7836.4], [8299.2, 7820.1], [8312.7, 7783.6], [8356.8, 7799.9]],
];
/// Glass foyer between the halls (way 583785168).
static FOYER: [Spot; 12] = [
    [8276.6, 7781.2], [8291.7, 7785.4], [8293.7, 7778.5], [8323.8, 7766.3], [8325.6, 7770.7], [8337.8, 7775.8],
    [8309.3, 7844.], [8300.9, 7847.8], [8284.2, 7811.], [8285.6, 7806.2], [8270.7, 7802.], [8273.9, 7790.7],
];
static EAST_COURT: [Spot; 4] = [[-82.6, -1298.0], [-33.6, -1295.9], [-37.4, -1208.0], [-86.4, -1210.1]];
static INNER_COURT: [Spot; 4] = [[-142.7, -1436.3], [-140.2, -1513.2], [-33.3, -1509.7], [-35.8, -1432.8]];

/// By the centre in the common data.
pub(super) fn gate_block(x: f64, z: f64) -> Option<Block> {
    let own = |height: f64, draw: fn(&Pen, &[Spot])| Block { height, draw: Some(draw), ..Block::default() };
    let formed = |height: f64, plan: Option<&'static [Spot]>, form: Form| Block { height, plan, form: Some(form), draw: None };
    Some(match (x, z) {
        (-105., -1102.) => own(22., palace_gate),
        (-97., -1216.) => own(16., inner_gate),
        (-89., -1392.) => own(24., throne_hall),
        // The record has the whole court as one building.
        (-90., -1366.) => own(5., court),
        (-93., -1302.) => own(16., court_gate),
        // Two more courts that the records have as solid blocks.
        (-60., -1253.) => Block { plan: Some(&EAST_COURT), ..own(4., walled_court) },
        (-88., -1473.) => Block { plan: Some(&INNER_COURT), ..own(4., walled_court) },
        (1059., -1316.) => own(15., timber_gate),
        (804., -1137.) => own(7., old_house),
        (-238., 673.) => own(20., south_gate),
        (2287., -2438.) => own(12., small_gate),
        (825., 303.) => own(23., cathedral),
        // The tower of the cathedral, drawn with its nave.
        (813., 281.) => Block { height: 47., ..Block::default() },
        (220., 441.) => {
            let front = Grid {
                h: 12.5,
                floors: 2.,
                bay: 4.4,
                base: 1.6,
                open: [0.4, 0.6],
                wall: 0xa7a296,
                pane: 0x3a4146,
                foot: None,
            };
            Block { height: 12.5, plan: Some(&BANK), form: Some(Form::Grid(front)), draw: Some(domes) }
        }
        (2671., -532.) => {
            let front = Grid {
                h: 31.,
                floors: 7.,
                bay: 4.2,
                base: 5.,
                open: [0.66, 0.62],
                wall: 0xcfc6b4,
                pane: 0x2f363a,
                foot: Some(0x3b4449),
            };
            formed(31., None, Form::Grid(front))
        }
        (2206., -1683.) | (2232., -1609.) => {
            let gallery = x > 2210.;
            let h = if gallery { 13. } else { 19. };
            let front =
                Grid { h, floors: 3., bay: 9., base: 3.4, open: [0.24, 0.3], wall: BRICK, pane: 0x30363a, foot: Some(0x3b3f41) };
            formed(h, if gallery { None } else { Some(&THEATRE[..]) }, Form::Grid(front))
        }
        (2392., 722.) => {
            let front = Bands { h: 15.2, floors: 4., base: 3.4, wall: 0xd9d8d2, pane: 0x59666c, share: 0.5 };
            formed(15.2, Some(&BAKERY[..]), Form::Bands(front))
        }
        (2400., 1122.) | (2381., 1128.) => {
            let h = if x > 2390. { 78. } else { 69. };
            let front = Grid {
                h,
                floors: 20.,
                bay: 3.8,
                base: 5.,
                open: [0.72, 0.5],
                wall: 0x835747,
                pane: 0x3c3633,
                foot: Some(0x3b4144),
            };
            formed(h, None, Form::Grid(front))
        }
        (2923., -384.) => {
            let front = Bands { h: 12., floors: 3., base: 3.4, wall: 0xc6c6c0, pane: 0x5f6c73, share: 0.5 };
            formed(12., None, Form::Bands(front))
        }
        (543., 222.) => {
            let front = Grid { h: 19., floors: 4., bay: 4.6, base: 5., open: [0.3, 0.62], wall: 0xa99e88, pane: 0x2c3033, foot: Some(0x34393b) };
            Block { height: 21., plan: Some(&STAGE), form: Some(Form::Grid(front)), draw: Some(round_corner) }
        }
        // The trade halls at Hangnyeoul (1288, 1290).
        (8314., 7742.) => Block { plan: Some(&HALLS[0]), ..own(14.5, vaulted) },
        (8273., 7851.) => Block { plan: Some(&HALLS[1]), ..own(14.5, vaulted) },
        (8328., 7810.) => Block { plan: Some(&HALLS[2]), ..own(14.5, vaulted) },
        (8298., 7801.) => {
            let front = Grid { h: 9., floors: 1., bay: 3., base: 0.8, open: [0.9, 0.86], wall: 0xd3d6d4, pane: 0x5f7d84, foot: None };
            formed(9., Some(&FOYER), Form::Grid(front))
        }
        (_, z) if z > 0. => return stone_block(x, z),
        _ => return None,
    })
}
/// Fronts that differ only in stone and windows.
fn stone_block(x: f64, z: f64) -> Option<Block> {
    let front = |h, floors, bay, base, open, wall, pane, foot| Some(Form::Grid(Grid { h, floors, bay, base, open, wall, pane, foot }));
    let (height, form) = match (x, z) {
        // The old bank with a deep cornice, and the old store beside it.
        (226., 553.) => (30., front(29., 5., 5.4, 6., [0.5, 0.6], 0xbab2a3, 0x363d40, Some(0x4a4a45))),
        (283., 557.) => (25., front(25., 4., 4.6, 5.2, [0.36, 0.56], 0xcdc6b6, 0x383f43, Some(0x3f4549))),
        (250., 629.) => (90., front(90., 19., 3.6, 9., [0.42, 0.4], 0x9a8f84, 0x34383a, Some(0x4a4f50))),
        // White fins from the street to the roof.
        (-157., 735.) => (86., front(86., 22., 2.3, 6., [0.56, 0.9], 0xdcdbd6, 0x2c3237, Some(0x3a4044))),
        (-385., 1393.) => {
            let bands = Bands { h: 99., floors: 24., base: 7., wall: 0xe3e3df, pane: 0x5b6469, share: 0.42 };
            (99., Some(Form::Bands(bands)))
        }
        (1638., 14836.) => (13.5, front(13.5, 3., 5.6, 1.6, [0.36, 0.5], 0xaba9a3, 0x4f7867, None)),
        (1106., 15253.) => (12.5, front(12.5, 2., 4.2, 4.4, [0.62, 0.5], 0x8d4837, 0x59676b, Some(0x3a3331))),
        (-1267., 19004.) => (25., front(25., 5., 9., 5., [0.2, 0.3], 0xc4bfb4, 0x4d5a60, Some(0x49535a))),
        _ => return None,
    };
    let draw: Option<fn(&Pen, &[Spot])> = (x == 226.).then_some(cornice as fn(&Pen, &[Spot]));
    Some(Block { height, form, draw, plan: None })
}
/// White hall under a shallow curved roof of pale metal.
fn vaulted(d: &Pen, plan: &[Spot]) {
    let &[a, q, r, e] = plan else { return };
    let (eave, rise, n) = (11., 3.5, 12.);
    d.prism(plan, -3., eave, 0xdddbd3, 0x9fadb5);
    // From the side a-q across to e-r.
    let on = |u: Spot, v: Spot, t: f64| [u[0] + (v[0] - u[0]) * t, u[1] + (v[1] - u[1]) * t];
    let high = |t: f64| eave + rise * js::sin(js::PI * t);
    let quad = |k: [Vector3; 4], color: u32| d.b.quad(Mat::PAINT, k[0], k[1], k[2], k[3], color, 6.);
    for i in js::range(0., n) {
        let (t, u) = (i / n, (i + 1.) / n);
        let tone = if i % 2. == 0. { 0xa3b1b9 } else { 0x98a7b0 };
        let [p0, p1, p2, p3] = [d.at(on(a, e, t), high(t)), d.at(on(q, r, t), high(t)), d.at(on(q, r, u), high(u)), d.at(on(a, e, u), high(u))];
        quad([p0, p1, p2, p3], tone);
        // The two gables.
        quad([d.at(on(a, e, u), eave), d.at(on(a, e, t), eave), p0, p3], 0xdddbd3);
        quad([d.at(on(q, r, t), eave), d.at(on(q, r, u), eave), p2, p1], 0xdddbd3);
    }
    for (i, a, z) in sides(plan) {
        d.pane([a, z], [0.04, 0.96], [8.6, 10.2], 0x6b7f88, i);
        d.pane([a, z], [0.3, 0.7], [0.3, 4.6], 0x4b5559, i + 9.);
    }
}
/// Overhanging edge along the roof.
fn cornice(d: &Pen, plan: &[Spot]) {
    for (_, a, z) in sides(plan) {
        let yaw = -js::atan2(z[1] - a[1], z[0] - a[0]);
        let s = Site { d, at: axes((a[0] + z[0]) / 2., (a[1] + z[1]) / 2., yaw) };
        s.block([0., 0., length(a, z) + 1.4, 1.4], 28.6, 30., 0xc4bcae);
        s.block([0., 0., length(a, z) + 0.7, 0.7], 27.2, 27.7, 0xc4bcae);
    }
}
/// Tall round corner of the theatre with oval windows below its rim, and the
/// glass drum on the roof.
fn round_corner(d: &Pen, _: &[Spot]) {
    const STONE: u32 = 0xb0a58e;
    let (x, z) = (560.5, 234.);
    d.prism(&turn(round(x, z, 6.4, 24)), -2., 21.6, STONE, 0x8d8a82);
    for (y, r) in [(4.6, 7.8), (18.2, 6.7), (21., 6.9)] {
        d.prism(&turn(round(x, z, r, 24)), y, y + 0.7, 0xbdb29c, 0x8d8a82);
    }
    for k in js::range(0., 5.) {
        // From the street in the east round to the south.
        let t = -0.5 + k * 0.62;
        let (u, v) = (js::cos(t), js::sin(t));
        let side = |w: f64| [x + u * 6.45 - v * w, z + v * 6.45 + u * w];
        for (low, high, w) in [(6.4, 9.6, 1.1), (11., 14.6, 1.1), (15.8, 17.6, 0.55)] {
            d.pane([side(w), side(-w)], [0., 1.], [low, high], 0x2c3033, k);
        }
    }
    d.prism(&turn(round(541., 221., 7., 20)), 19., 24., 0xb9c7cb, 0x9aa5a8);
}

/// Middles of the buildings that the records leave out.
const LOST: [Spot; 3] = [[2716., -296.], [2346., -374.], [2656., -380.]];
pub(super) fn has_lost(tile: (i32, i32)) -> bool {
    LOST.iter().any(|p| tile == tile_of(p[0], p[1]))
}
pub(super) fn lost_buildings(b: &Batch, land: &dyn Land, tile: (i32, i32), mode: LightMode) {
    for (i, [x, z]) in LOST.into_iter().enumerate() {
        if tile != tile_of(x, z) {
            continue;
        }
        let d = Pen { b, y: pavement(land, x, z), mode };
        if i == 0 {
            tower(&d);
        } else {
            let plan: &[Spot] = if i == 1 { &MARKET_WEST } else { &MARKET_EAST };
            let front = Bands { h: 12.5, floors: 3., base: 3.6, wall: 0xcbcbc6, pane: 0x64727a, share: 0.52 };
            Form::Bands(front).draw(&d, &turn(plan.to_vec()));
        }
    }
}
/// Pale blue tower with white uprights and a lighter crown (1781, 1784).
fn tower(d: &Pen) {
    let plan = turn(TOWER.to_vec());
    let front = Grid {
        h: 148.,
        floors: 33.,
        bay: 3.4,
        base: 8.,
        open: [0.66, 0.7],
        wall: 0xb4c0cc,
        pane: 0x6885a2,
        foot: Some(0x44525c),
    };
    Form::Grid(front).draw(d, &plan);
    let s = Site { d, at: axes(2716., -296., 0.) };
    s.capped([0., 0., 34., 50.], 148., 156., 0xc7d1da, 0x9aa3aa);
    s.block([0., 0., 12., 22.], 156., 160., 0xaab4bb);
}

type Way = (f64, f64, f64);
/// A gate with two tiled roofs: podium of width, depth and height, its ways
/// through as place, width and spring, and the hall above it.
struct Gate<'a> {
    podium: [f64; 3],
    ways: &'a [Way],
    hall: [f64; 2],
    stone: u32,
    ring: u32,
    roofs: usize,
}
impl Gate<'_> {
    fn draw<A: Fn(f64, f64) -> Spot + Copy>(&self, s: &Site<A>) {
        let [w, l, top] = self.podium;
        s.capped([0., 0., w, l], -3., top, self.stone, 0x99958b);
        for k in SIDES {
            for &(u, wide, spring) in self.ways {
                let at = s.at;
                Site { d: s.d, at: move |p: f64, v: f64| at(u + p, v) }.arch(k * l / 2., k, wide, spring, 0x34302d, self.ring);
            }
            let (a, z) = ((s.at)(-w / 2. + 0.2, k * (l / 2. - 0.2)), (s.at)(w / 2. - 0.2, k * (l / 2. - 0.2)));
            for (p, q) in [(a, z), (z, a)] {
                s.d.wall(p, q, top, top + 0.95, 0x5d5a55, 0.12);
            }
        }
        timber(s, self.hall, top, self.roofs);
    }
}
/// One or two storeys of painted timber with their roofs.
fn timber<A: Fn(f64, f64) -> Spot + Copy>(s: &Site<A>, [w, l]: [f64; 2], low: f64, roofs: usize) {
    let bays = js::max(3., js::round(w / 5.));
    let mut y = low;
    if roofs > 1 {
        s.storey(0., w, l, y, y + 3.7, bays);
        s.hip(0., [w / 2. + 3.8, l / 2. + 3.4], y + 3.6, 3.1, 0.62);
        y += 5.7;
    }
    let (w, l) = if roofs > 1 { (w * 0.9, l * 0.78) } else { (w, l) };
    let rise = 1.6 + l * 0.42;
    s.storey(0., w, l, y, y + 3., bays);
    s.hip(0., [w / 2. + 3.4, l / 2. + 3.2], y + 2.9, rise, 1.);
    let ridge = w + 6.8 - (l + 6.4) * 1.05;
    let top = y + 2.9 + rise;
    s.capped([0., 0., ridge, 0.5], top - 0.2, top + 0.7, PLASTER, TILES);
    for k in SIDES {
        s.block([k * ridge / 2., 0., 0.7, 0.6], top - 0.2, top + 1.5, 0x5d6163);
    }
}
/// A low hall or gallery with a plain tiled roof, `u` along it.
fn gallery<A: Fn(f64, f64) -> Spot + Copy>(s: &Site<A>, long: f64, deep: f64, wall: u32) {
    s.block([0., 0., long, deep], -1.5, 3.4, wall);
    for k in SIDES {
        for i in js::range_to(0., js::round(long / 5.)) {
            let u = (i / js::round(long / 5.) - 0.5) * long;
            s.block([u, k * deep / 2., 0.36, 0.3], -1., 3.4, 0x6a332b);
        }
    }
    s.hip(0., [long / 2. + 1.2, deep / 2. + 1.3], 3.2, 1.2 + deep * 0.22, 1.);
}
/// A wall with a tiled cap between two places.
fn capped_wall<A: Fn(f64, f64) -> Spot + Copy>(s: &Site<A>, plan: [f64; 4], high: f64, color: u32) {
    let [u, v, w, l] = plan;
    s.block(plan, -3., high, color);
    s.capped([u, v, w + 0.7, l + 0.7], high, high + 0.35, 0x4c5052, TILES);
}

/// Gwanghwamun: three ways through pale granite, palace walls to both sides.
fn palace_gate(d: &Pen, _: &[Spot]) {
    const PALE: u32 = 0xd0cbbe;
    let s = Site { d, at: axes(-105., -1102., -0.02) };
    let ways = [(0., 5.6, 3.1), (-10., 4.8, 2.5), (10., 4.8, 2.5)];
    Gate { podium: [35., 12.5, 7.8], ways: &ways, hall: [27.5, 9.], stone: PALE, ring: 0xbeb8aa, roofs: 2 }.draw(&s);
    for k in SIDES {
        capped_wall(&s, [k * 49., 0., 63., 1.1], 4.6, 0xc5bfb1);
    }
}
fn inner_gate(d: &Pen, _: &[Spot]) {
    let s = Site { d, at: axes(-97., -1216., 0.04) };
    s.block([0., 0., 23., 14.], -2., 1., 0xc9c4b8);
    timber(&s, [18., 9.], 1., 2);
}
/// Geunjeongjeon on its two terraces.
fn throne_hall(d: &Pen, _: &[Spot]) {
    let s = Site { d, at: axes(-89., -1392., 0.04) };
    s.block([0., 0., 52., 44.], -2., 1.3, 0xcac6bb);
    s.block([0., 0., 44., 35.], 1.3, 2.7, 0xcac6bb);
    timber(&s, [29., 20.], 2.7, 2);
}
/// The galleries on the four sides of the court around it.
fn court(d: &Pen, _: &[Spot]) {
    let at = axes(-90., -1366., 0.044);
    for k in SIDES {
        gallery(&Site { d, at: move |u: f64, v: f64| at(u, v + k * 64.) }, 122., 7.5, 0x9b8f80);
        gallery(&Site { d, at: move |u: f64, v: f64| at(k * 61.5 + v, u) }, 120., 7.5, 0x9b8f80);
    }
}
fn court_gate(d: &Pen, _: &[Spot]) {
    let s = Site { d, at: axes(-93., -1302., 0.04) };
    s.block([0., 0., 22., 13.], -2., 1., 0xc9c4b8);
    timber(&s, [17., 8.4], 1., 2);
}
/// Tiled walls along the outline of a court.
fn walled_court(d: &Pen, plan: &[Spot]) {
    for (_, a, z) in sides(plan) {
        let yaw = -js::atan2(z[1] - a[1], z[0] - a[0]);
        let s = Site { d, at: axes((a[0] + z[0]) / 2., (a[1] + z[1]) / 2., yaw) };
        capped_wall(&s, [0., 0., length(a, z), 0.8], 3.2, 0xaaa294);
    }
}
fn timber_gate(d: &Pen, _: &[Spot]) {
    let s = Site { d, at: axes(1059., -1316., 0.2) };
    s.block([0., 0., 30., 14.], -2., 0.9, 0xb6b1a5);
    timber(&s, [24., 8.6], 0.9, 2);
    for k in SIDES {
        capped_wall(&s, [k * 34., 0., 36., 0.9], 3.6, 0xaea798);
    }
}
/// Unhyeongung: long low halls in walled courts. Middles follow the map (nodes
/// 5984925688, 5984925689 and 5984925690), sizes are estimates.
fn old_house(d: &Pen, _: &[Spot]) {
    for (x, z, long, deep) in [(806., -1159., 27., 8.5), (830., -1125., 30., 9.), (840., -1095., 25., 8.), (800., -1098., 34., 5.)] {
        gallery(&Site { d, at: axes(x, z, 0.28) }, long, deep, 0xbdb4a4);
    }
    let s = Site { d, at: axes(804., -1137., 0.28) };
    for k in SIDES {
        capped_wall(&s, [k * 43.5, 0., 0.7, 124.], 2.5, 0xaaa294);
        capped_wall(&s, [0., k * 62., 87., 0.7], 2.5, 0xaaa294);
    }
}
/// Sungnyemun, whose podium falls away in steps on both sides.
fn south_gate(d: &Pen, _: &[Spot]) {
    const STONE: u32 = 0xaea390;
    let s = Site { d, at: axes(-233.5, 667.5, -0.75) };
    Gate { podium: [27., 16., 6.6], ways: &[(0., 5., 3.1)], hall: [21., 8.4], stone: STONE, ring: 0xbfb6a5, roofs: 2 }.draw(&s);
    for k in SIDES {
        for i in js::range(0., 8.) {
            let tone = if i % 2. != 0. { STONE } else { 0xb9af9d };
            s.capped([k * (13.5 + (i + 0.5) * 1.3), 0., 1.3, 8.], -3., 6.6 * (1. - (i + 1.) / 9.), tone, 0x9b968c);
        }
    }
}
/// Hyehwamun: one roof on a small podium of smooth pale stone.
fn small_gate(d: &Pen, _: &[Spot]) {
    let s = Site { d, at: axes(2287., -2438., 1.835) };
    Gate { podium: [12.5, 7.6, 5.4], ways: &[(0., 3.8, 2.3)], hall: [8.6, 4.4], stone: 0xc3beb3, ring: 0xaaa59a, roofs: 1 }.draw(&s);
}

/// Walls and a steep roof whose ridge runs along v.
fn nave<A: Fn(f64, f64) -> Spot>(s: &Site<A>, [u, v, w, l]: [f64; 4], eave: f64, top: f64, roof: u32) {
    s.block([u, v, w, l], -3., eave, BRICK);
    let p = |a: f64, c: f64, y: f64| s.d.at((s.at)(u + a, v + c), y);
    let (w, l) = (w / 2., l / 2.);
    let quad = |k: [Vector3; 4], color: u32| s.d.b.quad(Mat::BASE, k[0], k[1], k[2], k[3], color, 6.);
    quad([p(-w, l, eave), p(w, l, eave), p(0., l, top), p(0., l, top)], BRICK);
    quad([p(w, -l, eave), p(-w, -l, eave), p(0., -l, top), p(0., -l, top)], BRICK);
    let (o, e) = (w + 0.4, eave - 0.3);
    quad([p(o, l + 0.3, e), p(o, -l - 0.3, e), p(0., -l - 0.3, top + 0.15), p(0., l + 0.3, top + 0.15)], roof);
    quad([p(-o, -l - 0.3, e), p(-o, l + 0.3, e), p(0., l + 0.3, top + 0.15), p(0., -l - 0.3, top + 0.15)], roof);
}
/// Red brick with grey brick at the edges, a tower at the front.
fn cathedral(d: &Pen, _: &[Spot]) {
    const SLATE: u32 = 0x54595b;
    const COPPER: u32 = 0x5c7568;
    let at = axes(825., 303., -2.64);
    let s = Site { d, at };
    // Aisles below, the nave above them and the arms of the cross.
    s.capped([0., -3., 21., 50.], -3., 9.4, BRICK, SLATE);
    nave(&s, [0., -3., 11.5, 52.], 16.5, 22.5, SLATE);
    let across = Site { d, at: move |u: f64, v: f64| at(v, -13. - u) };
    nave(&across, [0., 0., 10.5, 30.], 16., 22., SLATE);
    for i in js::range(0., 8.) {
        let v = 18. - i * 5.6;
        for k in SIDES {
            s.block([k * 10.7, v, 1.1, 1.1], -3., 10.6, TRIM);
            s.block([k * 5.95, v, 0.5, 0.9], 9.4, 16.8, TRIM);
            if (i > 3.) && (i < 6.) {
                continue;
            }
            s.block([k * 10.52, v - 2.8, 0.1, 1.5], 2.6, 7.2, 0x2f3437);
            s.block([k * 5.78, v - 2.8, 0.1, 1.7], 10.8, 14.8, 0x2f3437);
        }
    }
    let t = 25.;
    s.block([0., t, 9., 9.], -3., 26., BRICK);
    for (a, c) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.block([a * 4.3, t + c * 4.3, 1.9, 1.9], -3., 27., TRIM);
        // A pinnacle on every corner.
        spire(&s, [a * 4.3, t + c * 4.3], 0.9, 27., 32., COPPER);
    }
    for (y, h) in [(8.6, 0.6), (17.4, 0.6), (25.6, 0.8)] {
        s.block([0., t, 9.7, 9.7], y, y + h, TRIM);
    }
    // Doors, windows and the clock on the front.
    let face = Site { d, at: move |u: f64, v: f64| at(u, v + t) };
    face.arch(4.5, 1., 3., 3.2, 0x2a2422, 0x8b8176);
    for (y, w, h) in [(11., 2.2, 4.4), (19., 1.8, 4.)] {
        for k in SIDES {
            face.block([0., k * 4.52, w, 0.1], y, y + h, 0x2f3437);
            face.block([k * 4.52, 0., 0.1, w], y, y + h, 0x2f3437);
        }
    }
    face.block([0., 4.62, 1.7, 0.1], 23.4, 25.1, 0xdad6c8);
    // Belfry with a dark opening on each side, then the spire.
    s.block([0., t, 6.6, 6.6], 26., 33.5, TRIM);
    for k in SIDES {
        face.block([0., k * 3.32, 3.2, 0.1], 27., 32., 0x24282a);
        face.block([k * 3.32, 0., 0.1, 3.2], 27., 32., 0x24282a);
    }
    spire(&s, [0., t], 3.7, 33.5, 46.5, COPPER);
    s.block([0., t, 0.16, 0.16], 46., 49., 0x3b3f40);
    s.block([0., t, 1.2, 0.16], 47.8, 48., 0x3b3f40);
}
fn spire<A: Fn(f64, f64) -> Spot>(s: &Site<A>, [u, v]: [f64; 2], r: f64, low: f64, high: f64, color: u32) {
    let ring: Vec<Spot> = round(0., 0., r * 1.1, 8).into_iter().map(|[a, c]| (s.at)(u + a, v + c)).collect();
    let ring = turn(ring);
    let top = s.d.at((s.at)(u, v), high);
    for i in 0..8 {
        let (a, z) = (s.d.at(ring[i], low), s.d.at(ring[(i + 1) % 8], low));
        s.d.b.quad(Mat::BASE, a, z, top, top, color, 6.);
    }
}
/// Domes on the two round corners of the old bank, and its porch.
fn domes(d: &Pen, _: &[Spot]) {
    const STONE: u32 = 0xa7a296;
    const LEAD: u32 = 0x4d5753;
    for [x, z] in [[262.3, 433.8], [217., 469.]] {
        d.prism(&turn(round(x, z, 4.7, 16)), -2., 14.4, STONE, LEAD);
        d.prism(&turn(round(x, z, 5.1, 16)), 12.2, 12.9, 0xb7b2a6, LEAD);
        let ring = |r: f64| turn(round(x, z, r, 16));
        for i in js::range(0., 5.) {
            let (r, s) = (4.7 * js::cos(i * 0.3), 4.7 * js::cos((i + 1.) * 0.3));
            let (low, high) = (14.4 + 4.6 * js::sin(i * 0.3), 14.4 + 4.6 * js::sin((i + 1.) * 0.3));
            let (a, c) = (ring(r), ring(s));
            for k in 0..16 {
                let n = (k + 1) % 16;
                d.b.quad(Mat::BASE, d.at(a[k], low), d.at(a[n], low), d.at(c[n], high), d.at(c[k], high), LEAD, 6.);
            }
        }
        d.prism(&turn(round(x, z, 0.9, 8)), 18.6, 20.4, STONE, LEAD);
    }
    // The gable over the entrance looks to the crossroads.
    let at = axes(246.5, 456.5, 0.664);
    let s = Site { d, at };
    s.block([0., 0.6, 9., 3.], -2., 7., STONE);
    let p = |u: f64, v: f64, y: f64| d.at(at(u, v), y);
    d.b.quad(Mat::BASE, p(-4.8, 2.2, 7.), p(4.8, 2.2, 7.), p(0., 2.2, 9.4), p(0., 2.2, 9.4), 0xb7b2a6, 6.);
    d.b.quad(Mat::BASE, p(4.8, 2.2, 7.), p(4.8, -1., 7.), p(0., -1., 9.4), p(0., 2.2, 9.4), LEAD, 6.);
    d.b.quad(Mat::BASE, p(-4.8, -1., 7.), p(-4.8, 2.2, 7.), p(0., 2.2, 9.4), p(0., -1., 9.4), LEAD, 6.);
    for i in [-1.5, -0.5, 0.5, 1.5] {
        let foot = at(i * 2.4, 3.);
        d.b.rod(Mat::PAINT, d.at(foot, -0.5), d.at(foot, 6.4), 0.42, 0xb7b2a6, 0.);
    }
    s.block([0., 2.6, 9.6, 1.6], 6.3, 7., 0xb7b2a6);
}
