//! src/scene/stations/refuge-walls.ts
//!
//! Walls behind the refuge tracks of the Gyeongui-Jungang line. The numbered
//! boards of the photographs give the side: `Munsan` lies beyond the road for
//! Munsan, `Yongmun` beyond the road for Yongmun. Heights above the rail and
//! lengths are estimates from the photographs.
//!   Sinwon 4532, 20184, 34985; Asin 957, 4530; Guksu 34984, 37965, 33550
//!   Ungilsan 2097, 4534, 33556; Yangsu 427, 20088; Paldang 3055, 25830
//!   Deokso 53652, 33364, 31438; Unjeong 3040, 34088; Neunggok 41488, 27927
//! At Paldang and Deokso more tracks lie between the refuge and the wall: one at Paldang
//! (3055, 25830, 25934) and two on the side for Munsan at Deokso, with works trains on the
//! outer one (31438, 33364). On its other side the map has one. The walls stand behind them.
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::acoustic_wall::{self, Kind::{Cast, Clear, Louver}, Look as Wall, Reach, UNJEONG};
use crate::scene::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use crate::scene::rail_signals::places::rails;
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use std::borrow::Cow;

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
/// From the refuge to a wall behind the last of the tracks beside it, which is `last` away.
const fn behind(last: f64, web: f64) -> f64 {
    if WEB_LOOK { web } else { last + 3.6 }
}
const UNGILSAN: &[Look] = &[CURVED, Look { side: Yongmun, ..CURVED }];
const PALDANG: &[Look] = &[Look { side: Yongmun, bands: &[(1.25, 0x77736b, Plain)], post: 0x5f5c55, bay: 6., bank: true, off: behind(4., 3.7), ..LOOK }];
const DEOKSO: &[Look] = &[
    Look { side: Yongmun, bands: &[(2.9, 0xa79f92, Block)], post: 0x9a9388, bay: 8., off: behind(5.5, 3.7), ..LOOK },
    Look { off: behind(8.8, 8.4), open: Some(44.), bands: &[(0.5, 0xa9a69e, Plain), (3., 0xbdb8ae, Rib)], post: 0x98958d, ..LOOK },
];
/// Concrete foot of the sheet walls.
const FOOT: acoustic_wall::Band = (0.12, 0xaaa79d, Cast);
const fn slotted(bands: &'static [acoustic_wall::Band], post: u32, bay: f64, lean: Option<(f64, f64)>) -> Wall {
    Wall { foot: -0.9, bands: Cow::Borrowed(bands), post, bay, lean, accent: None, dusty: false }
}
static SINWON: Wall = slotted(&[FOOT, (1.5, 0x4bab76, Louver), (4.3, 0xb4e4b2, Louver)], 0xb7bdb9, 2.6, None);
static ASIN: Wall = slotted(&[FOOT, (1.5, 0x45a570, Louver), (4.3, 0x9fdca6, Louver)], 0xaab2ae, 2.6, None);
static GUKSU: Wall = slotted(&[FOOT, (1.05, 0x2f9a66, Louver), (2., 0x55b87c, Louver), (2.4, 0x6fb3a6, Clear), (3.3, 0x6fb3a6, Clear)], 0x9db1ab, 2.6, Some((2.4, 0.36)));
static YANGSU: Wall = slotted(&[FOOT, (1.7, 0x3f9a4c, Louver), (2.5, 0x7fae9c, Clear), (4.4, 0x4aa65a, Louver)], 0x9fb8a4, 2.6, None);
static NEUNGGOK: Wall = slotted(&[
        (0.5, 0xa8a69f, Cast),
        (1.4, 0x3da968, Louver),
        (1.85, 0xcdbfae, Louver),
        (2.85, 0x9fb7ae, Clear),
        (3.3, 0xcdbfae, Louver),
    ], 0x8d9698, 4., Some((2.85, 0.3)));
/// The walls built of sheets between H posts, and their side.
fn sheets(code: &str) -> Option<(Side, &'static Wall)> {
    Some(match code {
        "K329" => (Yongmun, &UNJEONG),
        "K131" => (Munsan, &SINWON),
        "K133" => (Munsan, &ASIN),
        "K132" => (Munsan, &GUKSU),
        "K130" => (Yongmun, &YANGSU),
        "K321" => (Yongmun, &NEUNGGOK),
        _ => return None,
    })
}
fn looks(code: &str) -> &'static [Look] {
    match code {
        "K129" => UNGILSAN,
        "K128" => PALDANG,
        "K126" => DEOKSO,
        _ => &[],
    }
}
/// 퇴계원 승강장 옆, 춘천 쪽으로 왼쪽의 벽(3030, 25446). 승강장 앞뒤의 표에 있는 벽과 같은 꼴로 그 사이를 잇는다. 지도에서
/// 가장 바깥 선로의 뒤에 두었고, 거리는 추정이다.
fn toegyewon(b: &Batch, st: &Platform) {
    let c = &*b.course;
    let Some(look) = acoustic_wall::look_of("meadow") else { return };
    let (s, axis) = axis_of(b, Yongmun, 0.);
    let last = rails(c, st.d).into_iter().map(|x| s * (x - axis(st.d))).filter(|x| *x < 12.).fold(0., js::max);
    let line = |d: f64| axis(d) + s * (last + 3.6);
    let ends = [st.d - st.half - 6., st.d + st.half + 6.];
    acoustic_wall::acoustic_wall(b, look, Reach { first: ends[0], last: ends[1], step: [false; 2] }, [ends[0], ends[1] + 1.], s, &line, &|_| 0.);
}
pub fn refuge_wall(b: &Batch, st: &Platform) {
    if !WEB_LOOK && b.course.line.code.starts_with("Kf") && st.stop.code == "P125" {
        return toegyewon(b, st);
    }
    if b.course.line.code != "Kc" || st.siding.as_deref() != Some("inner") {
        return;
    }
    if let Some((side, look)) = sheets(&st.stop.code) {
        let (s, axis) = sheets_line(b, &st.stop.code, side);
        let ends = [st.d - REACH, st.d + REACH];
        return acoustic_wall::acoustic_wall(b, look, Reach { first: ends[0], last: ends[1], step: [true; 2] }, [ends[0], ends[1] + 1.], s, &axis, &|_| 0.);
    }
    for look in looks(&st.stop.code) {
        if let Some(open) = look.open {
            wall(b, look, st.d - REACH, st.d - open);
            wall(b, look, st.d + open, st.d + REACH);
        } else {
            wall(b, look, st.d - REACH, st.d + REACH);
        }
    }
}
/// From the running road to the wall of Neunggok. A straight track lies 15 m from it beyond the
/// refuge, by the map only: no photograph shows it.
const NEUNGGOK_OFF: f64 = 18.6;
/// Where a wall of sheets stands: behind the refuge, or at Neunggok behind the track beyond it.
fn sheets_line<'a>(b: &'a Batch, code: &str, side: Side) -> (f64, Box<dyn Fn(f64) -> f64 + 'a>) {
    let (s, axis) = axis_of(b, side, LOOK.off);
    if WEB_LOOK || code != "K321" {
        return (s, Box::new(axis));
    }
    let c = &*b.course;
    (s, Box::new(move |d| s * NEUNGGOK_OFF + if s < 0. { 0. } else { gap_at(c, d) }))
}
/// The side of the plan a wall lies on, and its distance from the course. The
/// course runs on the left of the plan, so its own refuge lies at -x.
fn axis_of(b: &Batch, side: Side, off: f64) -> (f64, impl Fn(f64) -> f64 + '_) {
    let c = &*b.course;
    let s = if (side == Yongmun) == (c.dir > 0.) { -1. } else { 1. };
    (s, move |d| s * off + if s < 0. { siding_at(c, d) } else { far_siding_at(c, d) })
}
fn wall(b: &Batch, &Look { side, bands, post, bay, lean, off, bank, .. }: &Look, a: f64, z: f64) {
    let (s, axis) = axis_of(b, side, off);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::{city, pack};
    use std::sync::Arc;

    /// No wall stands on a side track of the map, and each stands right behind the last one.
    #[test]
    fn walls_stand_behind_the_side_tracks_of_the_map() {
        // Only the app has them there.
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let yards = pack::yards();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kc").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kc", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let b = Batch::new(&c, &kit, "");
            for (code, many) in [("K128", 1_usize), ("K126", 2_usize), ("K321", 1_usize)] {
                let Some(st) = c.stations.iter().find(|s| s.stop.code == code) else {
                    wrong.push(format!("{dir:+} {code}: no such station"));
                    continue;
                };
                let mut lines: Vec<Box<dyn Fn(f64) -> f64 + '_>> = vec![];
                for look in looks(code) {
                    lines.push(Box::new(axis_of(&b, look.side, look.off).1));
                }
                lines.extend(sheets(code).map(|(side, _)| sheets_line(&b, code, side).1));
                if lines.len() != many {
                    wrong.push(format!("{dir:+} {code}: {} walls of {many}", lines.len()));
                }
                for axis in lines {
                    for d in js::upto(st.d - REACH, st.d + REACH, 8.0_f64) {
                        let p = c.place(d, axis(d) * c.layout_sign(d), 0.0_f64);
                        let off = |&[a, b, u, v]: &[f64; 4]| {
                            let (dx, dz) = (u - a, v - b);
                            let long = js::max(dx * dx + dz * dz, 1e-9_f64);
                            let t = (((p.x - a) * dx + (p.z - b) * dz) / long).clamp(0.0_f64, 1.0_f64);
                            js::hypot(&[p.x - a - dx * t, p.z - b - dz * t])
                        };
                        let near: f64 = yards.values().flatten().map(off).fold(f64::INFINITY, f64::min);
                        if !(2.9_f64..6.5_f64).contains(&near) {
                            wrong.push(format!("{dir:+} {code} {:.0} m, {:.1} from the course: {near:.2} m from a track", d - st.d, axis(d)));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
