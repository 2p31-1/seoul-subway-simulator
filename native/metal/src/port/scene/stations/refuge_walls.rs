//! src/scene/stations/refuge-walls.ts
//!
//! Walls behind the refuge tracks of the Gyeongui-Jungang line. The numbered
//! boards of the photographs give the side: `Munsan` lies beyond the road for
//! Munsan, `Yongmun` beyond the road for Yongmun. Heights above the rail and
//! lengths are estimates from the photographs.
//!   Sinwon 4532, 20184, 34985; Asin 957, 4530; Guksu 34984, 37965, 33550
//!   Ungilsan 2097, 4534, 33556; Yangsu 427, 20088; Paldang 3055, 25830
//!   Deokso 53652, 33364, 31438; Unjeong 3040, 34088; Neunggok 41488, 27927
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use crate::scene::way::{gap_at, siding_at};

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Munsan,
    Yongmun,
}
use Side::{Munsan, Yongmun};
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Rib,
    Plain,
    Glass,
    Block,
}
use Kind::{Block, Glass, Plain, Rib};
/// Top, colour and kind.
type Band = (f64, u32, Kind);
struct Look {
    side: Side,
    bands: &'static [Band],
    post: u32,
    bay: f64,
    /// Height where the wall starts to lean over the track, and how far.
    lean: Option<(f64, f64)>,
    off: f64,
    bank: bool,
    /// Half the stretch left out beneath the station building.
    open: Option<f64>,
}
/// Half the length of each wall.
const REACH: f64 = 104.;
const LOOK: Look = Look { side: Munsan, bands: &[], post: 0, bay: 2.6, lean: None, off: 3.7, bank: false, open: None };
const CURVED: Look = Look {
    bands: &[(0.5, 0xb4b8b4, Plain), (1.7, 0x5fb08f, Glass), (2.9, 0x5fb08f, Glass), (4.2, 0x6bb698, Glass)],
    post: 0xd5d9d6,
    bay: 2.,
    lean: Some((1.7, 0.75)),
    ..LOOK
};
const SINWON: &[Look] = &[Look { bands: &[(1.5, 0x4bab76, Rib), (4.3, 0xb4e4b2, Rib)], post: 0xb7bdb9, ..LOOK }];
const ASIN: &[Look] = &[Look { bands: &[(1.5, 0x45a570, Rib), (4.3, 0x9fdca6, Rib)], post: 0xaab2ae, ..LOOK }];
const GUKSU: &[Look] = &[Look {
    bands: &[(1.05, 0x2f9a66, Rib), (2., 0x55b87c, Rib), (3.3, 0x6fb3a6, Glass)],
    post: 0x9db1ab,
    lean: Some((2.4, 0.36)),
    ..LOOK
}];
const UNGILSAN: &[Look] = &[CURVED, Look { side: Yongmun, ..CURVED }];
const YANGSU: &[Look] =
    &[Look { side: Yongmun, bands: &[(1.7, 0x3f9a4c, Rib), (2.5, 0x7fae9c, Glass), (4.4, 0x4aa65a, Rib)], post: 0x9fb8a4, ..LOOK }];
const PALDANG: &[Look] = &[Look { side: Yongmun, bands: &[(1.25, 0x77736b, Plain)], post: 0x5f5c55, bay: 6., bank: true, ..LOOK }];
const DEOKSO: &[Look] = &[
    Look { side: Yongmun, bands: &[(2.9, 0xa79f92, Block)], post: 0x9a9388, bay: 8., ..LOOK },
    Look { off: 8.4, open: Some(44.), bands: &[(0.5, 0xa9a69e, Plain), (3., 0xbdb8ae, Rib)], post: 0x98958d, ..LOOK },
];
const UNJEONG: &[Look] = &[Look {
    side: Yongmun,
    bands: &[(2.1, 0x8d8c86, Block), (3., 0xb3b9bb, Rib), (4.2, 0xc3d2d0, Glass)],
    post: 0x7f9fc2,
    bay: 4.,
    lean: Some((3.5, 0.3)),
    ..LOOK
}];
const NEUNGGOK: &[Look] = &[Look {
    side: Yongmun,
    bands: &[(0.5, 0xa8a69f, Plain), (1.4, 0x3da968, Rib), (1.85, 0xcdbfae, Rib), (2.85, 0x9fb7ae, Glass), (3.3, 0xcdbfae, Rib)],
    post: 0x8d9698,
    bay: 4.,
    lean: Some((2.85, 0.3)),
    ..LOOK
}];
pub fn refuge_wall(b: &Batch, st: &Platform) {
    if b.course.line.code != "Kc" || st.siding.as_deref() != Some("inner") {
        return;
    }
    let looks = match st.stop.code.as_str() {
        "K131" => SINWON,
        "K133" => ASIN,
        "K132" => GUKSU,
        "K129" => UNGILSAN,
        "K130" => YANGSU,
        "K128" => PALDANG,
        "K126" => DEOKSO,
        "K329" => UNJEONG,
        "K321" => NEUNGGOK,
        _ => return,
    };
    for look in looks {
        if let Some(open) = look.open {
            wall(b, look, st.d - REACH, st.d - open);
            wall(b, look, st.d + open, st.d + REACH);
        } else {
            wall(b, look, st.d - REACH, st.d + REACH);
        }
    }
}
fn wall(b: &Batch, &Look { side, bands, post, bay, lean, off, bank, .. }: &Look, a: f64, z: f64) {
    // The course runs on the left of the plan, so its own refuge lies at -x.
    let c = &*b.course;
    let s = if (side == Yongmun) == (c.dir > 0.) { -1. } else { 1. };
    let axis = |d: f64| s * off + if s < 0. { siding_at(c, d) } else { gap_at(c, d) - siding_at(c, d) };
    let top = bands[bands.len() - 1].0;
    let lay = |key: Mat, line: &[ProfilePoint], color: u32| {
        b.sweep_with(key, a, z, line, color, 2., 4., Sweep { shift: Some(&axis), ..Default::default() })
    };
    let inward = |h: f64| match lean {
        Some((from, by)) if h > from => -s * by * js::pow((h - from) / (top - from), 1.4),
        _ => 0.,
    };
    lay(Mat::CEMENT, &[P3(-0.13, -0.9, 0.6), P(-0.13, 0.12), P(0.13, 0.12), P3(0.13, -0.9, 0.6)], 0xaaa79d);
    let mut low = 0.12;
    for &(high, color, kind) in bands {
        let bent = lean.is_some_and(|(from, _)| high > from);
        let cuts = if bent { vec![low, (low + high) / 2., high] } else { vec![low, high] };
        let line: Vec<_> = cuts.into_iter().map(|h| P(inward(h), h)).collect();
        let key = match kind {
            Glass => Mat::GLASS,
            Plain | Block => Mat::CEMENT,
            Rib => Mat::PAINT,
        };
        lay(key, &line, color);
        // Shadow lines of folded sheets, joints of split-faced blocks.
        let step = match kind {
            Rib => 0.24,
            Block => 0.3,
            _ => 0.,
        };
        if step > 0. {
            for y in js::upto(low + step, high - 0.05, step) {
                let x = inward(y) - s * 0.03;
                lay(Mat::PAINT, &[P(x, y), P(x, y + 0.035)], shade(color, 0.8));
            }
        }
        if kind == Glass || high == top {
            let x = inward(high);
            lay(Mat::STEEL, &[P(x - 0.05, high - 0.04), P(x - 0.05, high + 0.04), P(x + 0.05, high + 0.04), P(x + 0.05, high - 0.04)], post);
        }
        low = high;
    }
    let n = js::round((z - a) / bay);
    let straight = lean.map_or(top, |(from, _)| from);
    for i in js::range_to(0., n) {
        let d = a + (z - a) * i / n;
        let x = axis(d);
        b.box_(Mat::STEEL, d, x - s * 0.07, (straight + 0.12) / 2., 0.14, straight - 0.12, 0.13, post);
        if lean.is_some() {
            let mid = (straight + top) / 2.;
            let at = |h: f64, up: f64| b.coord(d, x - s * 0.07 + inward(h), h + up);
            b.rod(Mat::STEEL, at(straight, 0.), at(mid, 0.), 0.09, post, 0.);
            b.rod(Mat::STEEL, at(mid, 0.), at(top, 0.16), 0.08, post, 0.);
        }
    }
    if !bank {
        return;
    }
    // Grass rises behind the concrete foot, with a thin green fence above it.
    let rise = [(0.05, top - 0.05), (3.2, top + 0.95), (7., top + 2.1), (11., -6.2), (0.05, -6.2)];
    let grass = 0x7f8b55;
    let slope: Vec<_> = rise[..4].iter().map(|&(x, h)| P(s * x, h)).collect();
    let turf = crate::scene::season::turf(b, Mat::BED);
    b.sweep_with(turf, a, z, &slope, grass, 4., 4., Sweep { shift: Some(&axis), ..Default::default() });
    for d in [a, z] {
        let [p, q, r, t, u] = rise.map(|(x, h)| b.coord(d, axis(d) + s * x, h));
        b.quad(turf, p, q, r, t, grass, 4.);
        b.quad(turf, p, t, u, u, grass, 4.);
    }
    let m = js::round((z - a) / 3.);
    for i in js::range_to(0., m) {
        let d = a + (z - a) * i / m;
        b.pole(Mat::STEEL, d, axis(d) + s * 1.5, top + 1., 0.03, 1.3, 0x4fae5b);
    }
    for y in [0.75, 1.1, 1.45] {
        lay(Mat::STEEL, &[P(s * 1.5, top + y), P(s * 1.5, top + y + 0.02)], 0x5cb868);
    }
}
fn shade(color: u32, k: f64) -> u32 {
    [16, 8, 0].into_iter().fold(0, |v, n| v | (js::round(f64::from(color >> n & 255) * k) as u32) << n)
}
