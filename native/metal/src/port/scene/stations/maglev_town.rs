//! `src/scene/stations/maglev-town.ts`.
//!
//! Buildings beside the airport maglev between stops 102 and 106. Plans are
//! OpenStreetMap outlines. Cladding, storey rhythm and heights are read from
//! the 2019 cab films listed in docs/seoul-maglev.md. No brand is copied.
use super::super::materials::LightMode;
use super::town_parts::{Bands, Block, Form, Grid, Pen, Spot, hash, length, round, sides, turn};
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;

const CONCRETE: u32 = 0xc9c6bf;
const WHITE: u32 = 0xe3e4e2;
const ROOF: u32 = 0x8d908f;

/// White cargo and shopping block: blue glass towards stop 103 (55582).
fn airjoy(d: &Pen, plan: &[Spot]) {
    let h = 30.;
    d.prism(plan, -3., h, WHITE, 0xb9bcba);
    for (i, a, z) in sides(plan) {
        let l = length(a, z);
        if l < 1.5 {
            continue;
        }
        let w = [a, z];
        // The outward z component, negative to the north.
        let north = (z[0] - a[0]) / l;
        if north < -0.25 {
            for f in js::range(0., 6.) {
                d.pane(w, [0., 1.], [4. + f * 4.1, 7.6 + f * 4.1], if f == 5. { 0x4d6a7c } else { 0x24445e }, i * 7. + f);
            }
            continue;
        }
        // Panel joints, then a few strip windows and one tall dark pane.
        for y in js::upto(3., h, 3.) {
            d.wall(a, z, y, y + 0.12, 0xb4b8b7, 0.06);
        }
        if l < 20. {
            continue;
        }
        if north > 0.4 {
            d.pane(w, [0.12, 0.42], [9., 17.5], 0x1a2229, 1.);
            d.pane(w, [0.08, 0.5], [21.5, 24.5], 0x59636a, 2.);
            d.wall(a, z, 20.6, 21.4, WHITE, 0.7);
            for f in js::range(0., 5.) {
                d.pane(w, [0.7, 0.86], [6. + f * 4.4, 7.1 + f * 4.4], 0x2a3238, 3. + f);
            }
        } else {
            d.pane(w, [0.56, 0.72], [3., 25.], 0x23394c, 4.);
            for f in js::range(0., 6.) {
                d.wall(a, z, 4. + f * 4., 4.3 + f * 4., 0xf0f1ef, 0.5);
            }
        }
    }
    d.prism(&turn(round(-45949., 13978., 8., 14)), h - 1., h + 5., 0x2b4d66, 0xcfd2d1);
}

/// Concrete slab hotel by the sea with its upper storeys pushed towards the
/// track (55659, 55660 and 55640).
fn nest(d: &Pen, _: &[Spot]) {
    let (o, u, v) = ([-48665.9, 15693.8], [0.6676, -0.7446], [0.7446, 0.6676]);
    let p = |a: f64, c: f64| [o[0] + u[0] * a + v[0] * c, o[1] + u[1] * a + v[1] * c];
    let slab = |a: f64, z: f64, c: f64, e: f64| turn(vec![p(a, c), p(z, c), p(z, e), p(a, e)]);
    let yaw = js::atan2(-u[1], u[0]);
    d.prism(&slab(7., 149., 3., 17.), -3., 8., 0xaeaca6, ROOF);
    for (plan, low, high) in [(slab(0., 149., 0., 19.), 8., 24.), (slab(1., 149., -3., 15.), 24., 39.)] {
        d.prism(&plan, low, high, CONCRETE, 0xa5a49f);
        d.lid(&plan, 0x77756f, true, |_| low);
    }
    // Podium fins on both long sides.
    for c in [2.5, 17.5] {
        for a in js::upto(9., 148., 2.4) {
            let q = p(a, c);
            d.b.block(Mat::BASE, q[0], d.y + 4., q[1], 0.5, 8., 1., 0xc4c1ba, yaw);
        }
    }
    // Balcony bays, dark below and blue above, broken by blank panels.
    let blank = |a: f64| a > 36. && a < 44. || a > 92. && a < 100.;
    for (face, low, colour) in [(0., 8., 0x2d2c2a), (-3., 24., 0x3b5a80)] {
        let back = if face == 0. { 19. } else { 15. };
        for f in js::range(0., 4.) {
            let y = low + 1.1 + f * 3.65;
            for a in js::upto(10., 142., 4.1).filter(|&a| !blank(a)) {
                d.pane([p(a + 3.6, face), p(a, face)], [0., 1.], [y, y + 2.7], colour, a + f);
            }
            for a in js::upto(10., 142., 4.1).filter(|&a| !blank(a)) {
                d.pane([p(a, back), p(a + 3.6, back)], [0., 1.], [y, y + 2.7], colour, a + f + 7.);
            }
            for [from, to] in [[9., 36.], [44., 92.], [100., 142.]] {
                let m = p((from + to) / 2., face - 0.35);
                d.b.block(Mat::BASE, m[0], d.y + y - 0.25, m[1], to - from, 0.3, 0.9, 0xd6d3cb, yaw);
            }
        }
    }
    for f in js::range(0., 4.) {
        d.pane([p(0., 9.6), p(0., 11.)], [0., 1.], [10.2 + f * 3.6, 12. + f * 3.6], 0x20262b, f);
        d.pane([p(1., 5.6), p(1., 7.)], [0., 1.], [26. + f * 3.4, 27.8 + f * 3.4], 0x20262b, f + 9.);
    }
}

/// Shopping plaza beside the arch: a folded pale roof over dark glazing on a
/// stone base (55588, 55590 and 55704).
fn plaza(d: &Pen, _: &[Spot]) {
    let base = turn(vec![
        [-46022., 14231.],
        [-46027., 14278.],
        [-46024., 14291.],
        [-45985., 14306.],
        [-45957., 14328.],
        [-45934., 14331.],
        [-45907., 14314.],
        [-45900., 14293.],
        [-45931., 14266.],
        [-45949., 14236.],
    ]);
    d.prism(&base, -3., 13., 0xcfc6b8, 0xa8a49c);
    let eaves = [
        [-46026., 14267.5, 24.],
        [-46027.3, 14278.4, 24.5],
        [-46029.2, 14295.4, 27.],
        [-45985.1, 14311.9, 29.],
        [-45956.2, 14334.9, 30.],
        [-45932.4, 14337.5, 28.],
        [-45903.2, 14318.1, 23.5],
        [-45895.1, 14292.2, 21.5],
        [-45927.4, 14263.1, 21.],
        [-45945.7, 14232.4, 21.],
        [-45995., 14235., 22.5],
    ];
    let mid = [-45965., 14285.];
    // The glazing follows the eaves, which climb towards the sea.
    let glass: Vec<Spot> = base.iter().map(|[x, z]| [mid[0] + (x - mid[0]) * 0.93, mid[1] + (z - mid[1]) * 0.93]).collect();
    let under = |p: Spot| {
        let nearest = eaves.iter().fold((f64::INFINITY, 0.), |m, e| {
            let l = length(p, [e[0], e[1]]);
            if l < m.0 { (l, e[2]) } else { m }
        });
        nearest.1 - 0.4
    };
    for (i, a, z) in sides(&glass) {
        const PANE: u32 = 0x2a3b46;
        d.b.quad(Mat::PAINT, d.at(a, 13.), d.at(z, 13.), d.at(z, under(z)), d.at(a, under(a)), PANE, 1.);
        let n = js::round(length(a, z) / 6.);
        if d.mode != LightMode::Day {
            for j in js::range(0., n).filter(|&j| hash([i, j, 3.]) < 0.5) {
                d.pane_over([a, z], [(j + 0.1) / n, (j + 0.9) / n], [14.5, 18.], [PANE, 0x4a4d48], i * 9. + j);
            }
        }
    }
    for (i, a, z) in sides(&base) {
        let n = js::floor(length(a, z) / 3.4);
        for j in js::range(0., n) {
            d.pane([a, z], [(j + 0.18) / n, (j + 0.82) / n], [2.2, 9.4], 0x3a3d3f, i * 13. + j);
        }
    }
    // Eleven folds up to two peaks, with a dark fascia and soffit.
    let peaks = [[-45940., 14278., 32.], [-45984., 14282., 33.]];
    let vec = |p: [f64; 3], drop: f64| d.at([p[0], p[1]], p[2] - drop);
    let near = eaves.map(|e| {
        let to = |p: [f64; 3]| length([e[0], e[1]], [p[0], p[1]]);
        if to(peaks[0]) < to(peaks[1]) { 0 } else { 1 }
    });
    let tones = [0xd8d1c1, 0xc9c2b1, 0xd2cbbb];
    let up = |a: Vector3, b: Vector3, c: Vector3, color: u32| {
        let flip = (b.x - a.x) * (c.z - a.z) - (b.z - a.z) * (c.x - a.x) > 0.;
        let (b, c) = if flip { (c, b) } else { (b, c) };
        d.b.quad(Mat::BASE, a, b, c, c, color, 6.);
    };
    for (i, &e) in eaves.iter().enumerate() {
        let j = (i + 1) % eaves.len();
        let o = eaves[j];
        up(vec(e, 0.), vec(o, 0.), vec(peaks[near[i]], 0.), tones[i % 3]);
        if near[i] != near[j] {
            up(vec(o, 0.), vec(peaks[0], 0.), vec(peaks[1], 0.), tones[(i + 1) % 3]);
        }
        d.b.quad(Mat::BASE, vec(e, 1.), vec(o, 1.), vec(o, 0.), vec(e, 0.), 0x6d6a63, 6.);
        d.b.quad(Mat::BASE, vec(o, 1.), vec(e, 1.), vec(e, 0.), vec(o, 0.), 0x6d6a63, 6.);
    }
    d.lid(&eaves.map(|e| [e[0], e[1]]), 0x4a4843, true, |i| eaves[i][2] - 1.);
}
fn gold(d: &Pen, plan: &[Spot]) {
    d.prism(plan, -3., 16., 0xd49a2b, 0xb58a3a);
    for (_, a, z) in sides(plan) {
        for y in js::upto(2., 16., 2.) {
            d.wall(a, z, y, y + 0.1, 0xb07d1d, 0.06);
        }
    }
}
/// Blue glazed drum on the corner by the road, under a thin round cap.
fn glazed_corner(d: &Pen, _: &[Spot]) {
    let drum = turn(round(-45790.5, 14059.5, 7.6, 14));
    for (i, a, z) in sides(&drum) {
        for f in js::range(0., 11.) {
            d.pane_out([a, z], [0., 1.], [4.4 + f * 3.2, 7.4 + f * 3.2], 0x2f5478, i + f * 3., 0.);
        }
    }
    d.prism(&drum, 39., 43., 0xc9c5bd, ROOF);
    d.prism(&turn(round(-45790.5, 14059.5, 9., 14)), 43., 43.6, 0xd9d6cf, ROOF);
}
/// Green glazing on the corner by the guideway, below a raised screen.
fn green_corner(d: &Pen, _: &[Spot]) {
    let (corner, north, south) = ([-45835.8, 14175.5], [-45833.4, 14170.8], [-45828.5, 14179.]);
    for w in [[north, corner], [corner, north], [corner, south], [south, corner]] {
        for f in js::range(0., 9.) {
            d.pane_out(w, [0., 1.], [1. + f * 3.2, 4. + f * 3.2], 0x5f7c84, f, 0.35);
        }
    }
    let screen = turn(vec![[-45836.6, 14175.6], [-45819.2, 14141.2], [-45816., 14143.], [-45833.4, 14177.]]);
    d.prism(&screen, 29.8, 33.4, 0xe6e6e3, 0xb9bab7);
}
fn round_tower(d: &Pen, _: &[Spot]) {
    d.prism(&turn(round(-45656., 13918., 6., 14)), -3., 38., 0xc3c7c7, 0xd2d5d4);
}

/// One storey of dark glass under a pale flat roof.
fn low(d: &Pen, plan: &[Spot]) {
    d.prism(plan, -3., 3.4, 0x4a575c, ROOF);
    for (_, a, z) in sides(plan) {
        d.wall(a, z, 3., 4., 0xd3d7d7, 0.5);
    }
    d.lid(plan, 0xb4bcbf, false, |_| 4.);
}

fn pale(h: f64, floors: f64) -> Option<Form> {
    Some(Form::Grid(Grid { h, floors, bay: 4., base: 5., open: [0.62, 0.55], wall: 0xcfd0cd, pane: 0x46606b, foot: Some(0x33434c) }))
}
pub fn maglev_block(x: f64, z: f64) -> Option<Block> {
    Some(match (x, z) {
        // Low glazed rooms that flank the transportation centre (OSM 1471518751/2).
        (-46348., 13120.) => Block {
            draw: Some(low),
            height: 4.,
            plan: Some(&[
                [-46315., 13086.], [-46304., 13087.], [-46302., 13095.], [-46321., 13119.], [-46345., 13140.],
                [-46371., 13153.], [-46392., 13154.], [-46391., 13141.], [-46367., 13116.], [-46332., 13095.],
            ]),
            ..Block::default()
        },
        (-46525., 13244.) => Block {
            draw: Some(low),
            height: 4.,
            plan: Some(&[
                [-46567., 13266.], [-46570., 13274.], [-46562., 13278.], [-46522., 13262.], [-46486., 13240.],
                [-46477., 13225.], [-46482., 13213.], [-46506., 13213.], [-46538., 13240.],
            ]),
            ..Block::default()
        },
        (-48595., 15657.) => Block { height: 39., draw: Some(nest), ..Block::default() },
        (-45999., 14254.) => Block { height: 21., draw: Some(plaza), ..Block::default() },
        (-45929., 14281.) => Block { height: 9., ..Block::default() },
        (-45977., 14400.) => Block {
            height: 16.,
            plan: Some(&[[-46007.9, 14423.5], [-45986.8, 14434.9], [-45980.6, 14440.2], [-45945.3, 14375.], [-45973.4, 14359.9]]),
            draw: Some(gold),
            ..Block::default()
        },
        (-45937., 14012.) => Block {
            height: 30.,
            plan: Some(&[
                [-45976.7, 13998.2],
                [-45968.9, 13984.8],
                [-45957.9, 13969.8],
                [-45952.9, 13967.5],
                [-45947., 13967.1],
                [-45941.2, 13968.5],
                [-45930.4, 13977.9],
                [-45919.4, 13978.8],
                [-45902.3, 13991.1],
                [-45888.5, 14007.7],
                [-45916.9, 14064.3],
                [-45990., 14023.8],
            ]),
            draw: Some(airjoy),
            ..Block::default()
        },
        (-45780., 14092.) => Block {
            height: 40.,
            plan: Some(&[
                [-45779.3, 14054.6],
                [-45789.4, 14053.],
                [-45797.6, 14059.],
                [-45822.5, 14107.7],
                [-45804.3, 14117.1],
                [-45793., 14098.],
                [-45777.7, 14096.6],
                [-45760., 14086.2],
                [-45746.8, 14092.9],
                [-45741., 14074.1],
            ]),
            form: Some(Form::Grid(Grid {
                h: 40.,
                floors: 11.,
                bay: 4.1,
                base: 4.4,
                open: [0.66, 0.58],
                wall: 0xd3cec5,
                pane: 0x4a5c60,
                foot: Some(0x3a4446),
            })),
            draw: Some(glazed_corner),
        },
        (-45806., 14169.) => Block {
            height: 31.,
            plan: Some(&[
                [-45793.8, 14196.2],
                [-45785.1, 14179.2],
                [-45808.3, 14168.8],
                [-45799.5, 14152.5],
                [-45818.8, 14141.9],
                [-45835.8, 14175.5],
            ]),
            form: Some(Form::Grid(Grid {
                h: 31.,
                floors: 8.,
                bay: 3.1,
                base: 5.,
                open: [0.5, 0.72],
                wall: 0xd9d9d6,
                pane: 0x4a5c64,
                foot: Some(0x4c6a6c),
            })),
            draw: Some(green_corner),
        },
        (-45694., 14106.) => Block {
            height: 38.,
            plan: Some(&[
                [-45715., 14081.7],
                [-45666.7, 14082.1],
                [-45667.1, 14130.8],
                [-45720.7, 14130.4],
                [-45720.6, 14116.1],
                [-45715.3, 14116.1],
            ]),
            form: pale(38., 11.),
            ..Block::default()
        },
        (-45630., 14120.) => Block {
            height: 38.,
            plan: Some(&[
                [-45659.6, 14080.3],
                [-45660.4, 14102.],
                [-45618.2, 14103.6],
                [-45620.3, 14159.4],
                [-45600.5, 14160.1],
                [-45598.1, 14095.6],
                [-45603.4, 14085.7],
                [-45624.5, 14084.9],
            ]),
            form: pale(38., 11.),
            ..Block::default()
        },
        (-45528., 14125.) => Block {
            height: 36.,
            plan: Some(&[
                [-45563.1, 14164.],
                [-45562.4, 14110.3],
                [-45564.2, 14101.5],
                [-45546.9, 14085.],
                [-45538.7, 14088.5],
                [-45490.8, 14089.6],
                [-45491.3, 14110.6],
                [-45525.5, 14109.9],
                [-45536.7, 14130.9],
                [-45543.8, 14127.1],
                [-45544.3, 14164.3],
            ]),
            form: pale(36., 10.),
            ..Block::default()
        },
        (-45451., 14087.) => Block {
            height: 30.,
            plan: Some(&[[-45486., 14082.9], [-45480.5, 14106.5], [-45415.7, 14091.4], [-45421.2, 14067.8]]),
            form: Some(Form::Bands(Bands { h: 30., floors: 8., base: 4., wall: 0x555d63, pane: 0x24384a, share: 0.7 })),
            ..Block::default()
        },
        // The outline in the common data repeats the east tower.
        (-46012., 13922.) => Block { height: 6., ..Block::default() },
        (-46011., 13920.) => Block {
            height: 39.,
            form: Some(Form::Bands(Bands { h: 39., floors: 10., base: 5., wall: 0x3d4a55, pane: 0x1d3346, share: 0.72 })),
            ..Block::default()
        },
        (-46136., 13995.) => Block {
            height: 51.,
            form: Some(Form::Bands(Bands { h: 51., floors: 11., base: 6., wall: 0x3d4a55, pane: 0x1d3346, share: 0.72 })),
            ..Block::default()
        },
        (-45654., 13824.) => Block {
            height: 32.,
            form: Some(Form::Bands(Bands { h: 32., floors: 8., base: 4., wall: 0xb4bcc0, pane: 0x2c5773, share: 0.62 })),
            ..Block::default()
        },
        (-45671., 13940.) => Block {
            height: 32.,
            form: Some(Form::Bands(Bands { h: 32., floors: 8., base: 4., wall: 0xb4bcc0, pane: 0x2f5f6e, share: 0.62 })),
            draw: Some(round_tower),
            ..Block::default()
        },
        // Hotel Paradise, whose outline is missing from the common data.
        (-46204., 14246.) => Block {
            height: 29.,
            plan: Some(&[
                [-46303.3, 14274.3],
                [-46303., 14294.4],
                [-46186.4, 14294.6],
                [-46174.2, 14300.8],
                [-46157.5, 14327.6],
                [-46115.6, 14403.3],
                [-46099.4, 14393.8],
                [-46145.1, 14320.4],
                [-46158., 14291.8],
                [-46159.6, 14275.6],
                [-46137.2, 14233.1],
                [-46154.4, 14226.2],
                [-46176.2, 14267.5],
                [-46188.4, 14274.9],
            ]),
            form: Some(Form::Grid(Grid {
                h: 29.,
                floors: 7.,
                bay: 4.4,
                base: 4.,
                open: [0.55, 0.62],
                wall: 0xbdb09c,
                pane: 0x2f383d,
                foot: Some(0x3a3f40),
            })),
            ..Block::default()
        },
        // Convention centre: low stone halls behind the plaza.
        (-46101., 14168.) => Block {
            height: 15.,
            plan: Some(&[
                [-46191.4, 14165.6],
                [-46182.9, 14170.2],
                [-46191., 14185.1],
                [-46149.6, 14207.4],
                [-46125.3, 14162.6],
                [-46108., 14171.9],
                [-46133.9, 14219.6],
                [-46105.1, 14238.2],
                [-46071.5, 14217.2],
                [-46071.8, 14205.4],
                [-46029.4, 14204.2],
                [-46031., 14151.2],
                [-46040.3, 14151.5],
                [-46041., 14129.3],
                [-46117.2, 14127.9],
                [-46133.8, 14123.9],
                [-46164.3, 14115.5],
            ]),
            form: Some(Form::Grid(Grid {
                h: 15.,
                floors: 2.,
                bay: 9.,
                base: 3.,
                open: [0.4, 0.6],
                wall: 0xc9bfae,
                pane: 0x39434a,
                foot: None,
            })),
            ..Block::default()
        },
        _ => return None,
    })
}
