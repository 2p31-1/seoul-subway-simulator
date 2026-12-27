//! src/scene/stations/bank-scrub.ts
//!
//! 경강선 둑길 양옆의 덤불. 운전실 영상 y1SC3C0GhiI 1662–1686초, 2226–2253초,
//! 2424–2439초, 2796–2850초에서 자갈 턱 바로 바깥부터 이어진다. 빽빽한 정도와
//! 키는 영상에서 어림했다. 논 위 둑과 역 구내는 비워 둔다.
//!
//! 경춘선은 깎은 비탈만 여기서 만든다. 둑의 덤불은 `verge`가 심고, 비탈이 선
//! 곳(`cut_at`)에서는 심지 않는다.
use super::road_boxes::{Kind, road_boxes};
use crate::course::Course;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, random};
use crate::scene::open_concrete::cement;
use crate::scene::props::placing::{cut_fenced, slope_fence};
use crate::scene::rail_ground::{bank_surface, rail_decks, rail_foot};
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::turnout::platform_end;
use crate::scene::verge::{barriers, verge_land};
use std::sync::Arc;

const PITCH: f64 = 1.9;
/// 역, 여주 쪽으로 잰 앞뒤 끝, 여주 방향 기준의 쪽(1은 오른쪽), 높이, 콘크리트 턱의 높이.
// 덤불로 덮인 깎은 비탈과 그 앞의 낮은 콘크리트 턱: 2232–2241초 왼쪽,
// 2832–2847초 양쪽. 1206–1212초 왼쪽은 턱 없이 산비탈이 바로 내려온다.
// 2022–2043초는 이천 앞, 2583–2616초는 부발과 세종대왕릉 사이의 두 육교 둘레,
// 2820–2840초는 세종대왕릉 뒤 두 상자 사이다. 2904–2931초는 그 뒤 굴을 나온
// 다음이다. 거리는 도로 상자와 굴 입구를 지나는 시각 사이에서 나누었고 높이는
// 전차선 기둥에 견준 추정이다.
type Cut = (&'static str, f64, f64, f64, f64, f64);
#[rustfmt::skip]
const CUTS: [Cut; 16] = [
    ("K414", 2185., 2450., -1., 13., 0.), ("K417", 2860., 3075., -1., 6.5, 0.9),
    ("K419", 1672., 1800., -1., 7., 0.9), ("K419", 1672., 1800., 1., 7.5, 0.9),
    ("K419", 3183., 3655., 1., 8.6, 0.9), ("K419", 3270., 3600., -1., 7.4, 0.9), ("K419", 3785., 3965., -1., 6., 0.),
    ("K416", 7140., 7545., -1., 7., 0.9), ("K416", 7140., 7545., 1., 8., 0.9),
    ("K418", 5400., 5690., -1., 6.6, 0.9), ("K418", 5400., 5690., 1., 6.6, 0.9),
    ("K418", 5815., 5935., 1., 5.5, 0.), ("K418", 6060., 6300., -1., 6.6, 0.9), ("K418", 6060., 6300., 1., 6.8, 0.9),
    ("K419", 1055., 1598., -1., 7.6, 0.9), ("K419", 1055., 1598., 1., 7.8, 0.9),
];
/// 경춘선의 깎은 비탈. 앞뒤 끝은 춘천 쪽으로 재고 쪽도 춘천 방향 기준이다.
// 운전실 영상 xd6NO3G6Lh8 2270–2278초, 2221–2236초, 2192–2200초, 2180–2185초(금곡),
// 1799–1816초(천마산), 1744–1751초, 1709–1715초, 1699–1705초(마석)에서 보았다.
// 거리는 굴 입구와 다리를 지나는 시각 사이에서 나누어 100 m까지 어긋날 수 있고,
// 높이와 턱은 추정이다. 겉은 모두 풀과 덤불이고 바위나 격자 옹벽은 보이지 않았다.
// 금곡의 둘은 지도의 좁은 길 앞에서 끊었다. 하나는 767 m에서 비탈 자리로 들어오고,
// 하나는 1066 m에서 가로지른 뒤 굴 입구까지 비탈 자리를 따라간다.
// 오른쪽(1)은 역광이라 겉을 다 가리지 못했으며 풀로 둔 것은 추정이다.
// 대성리와 가평의 넷은 굴 어귀에 닿은 산비탈이다: 1407, 1410초(대성리 6.4 km 오른쪽), 1419초(그 굴의
// 대성리 쪽 왼쪽, 덩굴이 덮은 격자 옹벽이라 풀로 둔 것은 추정), 1050, 1053초(가평 앞 양쪽).
// 턱이 음수인 둘은 밑에 배수로(placing/verge.rs)가 있어 그 윗면에서 비탈이 시작한다.
#[rustfmt::skip]
const GYEONGCHUN: [Cut; 23] = [
    ("P127", -1825., -1577., -1., 9., -1.15), ("P127", -1750., -1577., 1., 6.5, 0.),
    ("P127", -585., -165., -1., 8., -1.15), ("P127", -565., -165., 1., 5.5, 0.),
    ("P127", 530., 760., -1., 5., 0.9), ("P127", 590., 758., 1., 5.5, 0.),
    ("P127", 980., 1058., 1., 6., 0.),
    ("P129", 1100., 1530., -1., 10., 0.9), ("P129", 1240., 1530., 1., 7., 0.),
    ("P130", 485., 672., -1., 7., 0.9), ("P130", 485., 672., 1., 5., 0.),
    ("P130", 1823., 1910., -1., 5., 0.9), ("P130", 1823., 2020., 1., 6., 0.),
    ("P130", 2200., 2440., -1., 9., 0.9), ("P130", 2230., 2420., 1., 7., 0.),
    // 신내 앞뒤 굴의 어귀 앞. 2745–2751초(망우 쪽)는 바위가 드문드문 드러난 덤불이고,
    // 2625–2631초(갈매 쪽)는 양쪽이 나무로 덮였다. 두 방향의 열차가 서는 자리가 망우와
    // 별내에서는 130 m 넘게 달라 신내와 퇴계원에서 잰다.
    ("P122", -932., -857., -1., 7., 0.),
    ("P122", 1236., 1345., 1., 7., 0.), ("P122", 1236., 1345., -1., 5., 0.),
    // 별내 앞 두 고가도로 바로 앞, 2478–2487초. 드러난 바위는 만들지 않았다.
    ("P125", -1210., -1078., -1., 9., 0.),
    ("P131", 6075., 6192., -1., 8., 0.), ("P131", 6440., 6690., 1., 9., 0.),
    ("P133", 6636., 6770., -1., 8., 0.), ("P133", 6636., 6770., 1., 9., 0.),
];
/// An end this near to a bore belongs to its mouth.
const MOUTH: f64 = 40.;
const FOOT: f64 = 5.15;
const BROW: f64 = 13.5;
#[derive(Clone, Copy)]
pub struct CutBank {
    pub a: f64,
    pub z: f64,
    pub side: f64,
    pub height: f64,
    pub curb: f64,
}
struct Banks(Vec<CutBank>);
pub fn cut_banks(c: &Course) -> Vec<CutBank> {
    let gyeongchun = c.line.code != "Kh";
    let rows: &[Cut] = match c.line.code.as_str() {
        "Kh" => &CUTS,
        "Kf" | "KfG" => &GYEONGCHUN,
        _ => return vec![],
    };
    let one = |&(code, from, to, side, height, curb): &Cut| {
        let st = c.stations.iter().find(|s| s.stop.code == code)?;
        let (p, q) = (st.d + c.dir * from, st.d + c.dir * to);
        let (mut a, mut z) = (js::min(p, q), js::max(p, q));
        // Stop at the mouth of the bore.
        while z > a && c.tunnel(z) {
            z -= 1.;
        }
        while a < z && c.tunnel(a) {
            a += 1.;
        }
        let mut side = side * c.dir;
        if gyeongchun {
            side *= c.layout_sign((a + z) / 2.);
            // Or run on to it, and leave the bridges free.
            let mouth = |d: f64, way: f64| js::range(1., MOUTH).find(|t| c.tunnel(d + way * t)).map_or(d, |t| d + way * (t - 1.));
            (a, z) = (mouth(a, -1.), mouth(z, 1.));
            for deck in rail_decks(c).iter() {
                let (from, to) = (deck.a - 2., deck.z + 2.);
                if from >= z || to <= a {
                    continue;
                }
                if from + to < a + z {
                    a = to;
                } else {
                    z = from;
                }
            }
        }
        (a < z).then_some(CutBank { a, z, side, height, curb })
    };
    rows.iter().filter_map(one).collect()
}
fn banks(c: &Course) -> Arc<Banks> {
    c.memo.get(|| Banks(cut_banks(c)))
}
/// Height of the cut slope at distance d and offset x from the outer rail axis.
fn cut_rise(c: &Course, d: f64, side: f64, offset: f64) -> Option<f64> {
    let banks = banks(c);
    let cut = banks.0.iter().find(|r| r.side == side && d > r.a && d < r.z)?;
    if offset < FOOT {
        return None;
    }
    let ease = |v: f64| {
        let t = js::min(1., js::max(0., v / 32.));
        t * t * (3. - 2. * t)
    };
    let open = |q: f64| if c.tunnel(q) { 1. } else { 0. };
    let f = js::max(open(cut.a - 3.), ease(d - cut.a)) * js::max(open(cut.z + 3.), ease(cut.z - d));
    if c.line.code != "Kh" {
        // Meets the bank of `suburban_bank` at the foot, and sinks below it at an open end.
        let foot = if cut.curb != 0. { cut.curb * js::min(1., f * 3.) } else { DITCH };
        let top = cut.height * (0.94 + 0.06 * js::sin(d * 0.09));
        let sunk = (1. - f) * (2.6 + (offset - FOOT) * 0.9);
        return Some(foot + (top - foot) * f * js::min(1., (offset - FOOT) / (BROW - FOOT)) - sunk);
    }
    Some(
        cut.curb * js::min(1., f * 3.) - (if cut.curb != 0. { 0. } else { 0.45 })
            + (cut.height * (0.94 + 0.06 * js::sin(d * 0.09)) - cut.curb) * f * js::min(1., (offset - FOOT) / (BROW - FOOT)),
    )
}
/// Top of the kerb at the foot of a slope, above the rail.
pub(crate) fn kerb_top(c: &Course, d: f64, side: f64) -> Option<f64> {
    let kerbed = banks(c).0.iter().find(|r| r.side == side && d > r.a && d < r.z)?.curb > 0.;
    if kerbed { cut_rise(c, d, side, FOOT) } else { None }
}
/// Level of a slope `offset` out from the outermost track, above the rail.
pub(crate) fn slope_top(c: &Course, d: f64, side: f64, offset: f64) -> Option<f64> {
    cut_rise(c, d, side, offset)
}
/// Metres past Sejongdaewangneung where the lower half of both slopes is bare, pale
/// sprayed rock behind the fence (y1SC3C0GhiI 2835 and 2838 s). The ends are estimates.
const BARE: std::ops::Range<f64> = 1385. ..1560.;
fn rocky(c: &Course, d: f64) -> bool {
    !WEB_LOOK && c.line.code == "Kh" && c.stations.iter().any(|s| s.stop.code == "K419" && BARE.contains(&((d - s.d) * c.dir)))
}
/// Level of the foot of a slope without a kerb on the Gyeongchun Line.
const DITCH: f64 = -1.7;
/// Where the faces begin there, just under the bank, which lies at -1.72 m.
const UNDER: f64 = -2.1;
/// Whether a slope stands above the rails here. `verge` leaves its bushes out,
/// which stand on the bank below. The slopes have their own.
pub fn cut_at(c: &Course, d: f64, side: f64) -> bool {
    cut_rise(c, d, side, 9.).is_some_and(|y| y > 0.)
}
/// Offset and level of the edge behind the brow on the Gyeongchun Line: at the
/// ground, and before a street that runs up there.
fn back(c: &Course, d: f64, side: f64, x0: f64) -> [f64; 2] {
    let land = verge_land(c);
    // Narrow lanes count as well.
    let street = |x: f64| {
        let p = c.place(d, (x0 + side * x) * c.layout_sign(d), 0.);
        land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_some_and(|clear| !clear(p.x, p.z, 0.5))
    };
    let x = js::through(BROW + 2., 42., 2.).find(|x| street(*x)).map_or(42., |x| js::max(BROW + 0.5, x - 3.));
    [x, js::min(cut_rise(c, d, side, BROW).unwrap_or(-4.) - 1., rail_foot(c, d, x0 + side * x, -4., 0., 0.))]
}
type Axis<'a> = &'a dyn Fn(f64) -> f64;
fn cut_slope(b: &Batch, a: f64, z: f64, side: f64, axis: Axis) {
    let c = &*b.course;
    for cut in &banks(c).0 {
        let u = js::max(a, cut.a + 0.1);
        let v = js::min(z, cut.z - 0.1);
        if cut.side != side || v - u < 0.1 {
            continue;
        }
        let n = js::ceil((v - u) / 6.);
        let green = bank_surface(b);
        let flip = side * c.layout_sign(u) < 0.;
        let at = |d: f64, x: f64, y: f64| b.coord(d, axis(d) + side * x, y);
        for i in js::range(0., n) {
            let d = u + (v - u) * i / n;
            let e = u + (v - u) * (i + 1.) / n;
            let face = |key: Mat, x: f64, h: Axis, w: f64, k: Axis, color: u32, tile: f64| {
                let mut q = [at(d, x, h(d)), at(e, x, h(e)), at(e, w, k(e)), at(d, w, k(d))];
                if flip {
                    q.reverse();
                }
                b.quad(key, q[0], q[1], q[2], q[3], color, tile);
            };
            let rise = |x: f64| move |q: f64| cut_rise(c, q, side, x).unwrap_or(0.);
            let gyeongchun = c.line.code != "Kh";
            if gyeongchun && cut.curb == 0. {
                face(green, FOOT - 0.3, &|_| UNDER, FOOT, &rise(FOOT), 0xe2e0c4, 23.);
            }
            if cut.curb != 0. {
                let under = if gyeongchun { UNDER } else { -1.6 };
                face(cement(b), FOOT - 0.3, &|_| under, FOOT - 0.3, &rise(FOOT), 0xbfc6ca, 2.5);
                face(cement(b), FOOT - 0.3, &rise(FOOT), FOOT, &rise(FOOT), 0xcbd2d5, 2.5);
            }
            if rocky(c, (d + e) / 2.) {
                face(cement(b), FOOT, &rise(FOOT), 9.3, &rise(9.3), 0xd6c7ab, 6.);
            } else {
                face(green, FOOT, &rise(FOOT), 9.3, &rise(9.3), 0xe2e0c4, 23.);
            }
            face(green, 9.3, &rise(9.3), BROW, &rise(BROW), 0xe2e0c4, 23.);
            if gyeongchun {
                let brow = rise(BROW);
                let ([x, y], [w, k]) = (back(c, d, side, axis(d)), back(c, e, side, axis(e)));
                let [m, n] = [x, w].map(|x| js::min(20., (BROW + x) / 2.));
                for mut q in [
                    [at(d, BROW, brow(d)), at(e, BROW, brow(e)), at(e, n, brow(e)), at(d, m, brow(d))],
                    [at(d, m, brow(d)), at(e, n, brow(e)), at(e, w, k), at(d, x, y)],
                ] {
                    if flip {
                        q.reverse();
                    }
                    b.quad(green, q[0], q[1], q[2], q[3], 0xffffff, 23.);
                }
                continue;
            }
            face(green, BROW, &rise(BROW), 20., &rise(BROW), 0xffffff, 23.);
            face(green, 20., &rise(BROW), 42., &|_| -4., 0xffffff, 23.);
        }
    }
}
/// Nearest offset, spread, lowest height and spread of the four rows on a cut
/// slope, and of the two on a bank.
const SLOPE: [[f64; 4]; 4] = [[5.6, 2.4, 0.7, 1.2], [7.8, 2.6, 0.9, 1.7], [10.2, 3.4, 1.2, 2.4], [13.6, 3.4, 4., 3.2]];
const BANK: [[f64; 4]; 2] = [[4.9, 1., 1., 1.6], [6.6, 2.2, 2., 2.7]];
pub fn bank_scrub(b: &Batch, a: f64, z: f64, side: f64, axis: Axis) {
    let c = &*b.course;
    let gyeongchun = matches!(&*c.line.code, "Kf" | "KfG");
    if c.line.code != "Kh" && !gyeongchun || gyeongchun && !banks(c).0.iter().any(|r| r.side == side && r.a < z && r.z > a) {
        return;
    }
    cut_slope(b, a, z, side, axis);
    if !b.kit.has(FOLIAGE) {
        return;
    }
    let p = c.before((a + z) / 2.);
    let Some(q) = c.stations.get(p.index + 1) else { return };
    let land = verge_land(c);
    let origin = if c.dir > 0. { p.d } else { q.d };
    let from = platform_end(c, p, 1.) + 45.;
    let to = platform_end(c, q, -1.) - 45.;
    let bank = side * c.layout_sign((a + z) / 2.) * c.dir;
    let mut runs = barriers(c, a - 4., z + 4.);
    runs.retain(|r| r.side == 0. || r.side == side);
    let boxes = road_boxes(c);
    // The same place looks the same whichever way the train runs.
    let west = (if c.dir > 0. { p } else { q }).stop.code[1..].parse::<f64>().unwrap_or(0.) % 7.;
    let start = js::min((a - origin) * c.dir, (z - origin) * c.dir);
    let finish = start + z - a;
    // Fixed slots from the same station keep every bush in place both ways.
    let mut i = js::floor(start / PITCH);
    while i * PITCH < finish {
        let slot = i;
        i += 1.;
        let rng = random((js::imul(js::to_int32(slot + 7.), js::to_int32(2654435761.)) ^ if bank > 0. { 0x51f1 } else { 0x2c93 }) as f64);
        let s = (slot + rng.next()) * PITCH;
        let d = origin + c.dir * s;
        if d < a || d >= z || d < from || d > to || c.tunnel(d - 12.) || c.tunnel(d + 12.) {
            continue;
        }
        if runs.iter().any(|r| d > r.first - 3. && d < r.last + 3.)
            || boxes.iter().any(|r| {
                let m = if matches!(r.kind, Kind::Frame | Kind::Mapped) { 1.5 + js::abs(r.skew) * 9. } else { 14. };
                d > r.a - m && d < r.z + m
            })
        {
            continue;
        }
        // Long thickets with short open stretches between them.
        let cut = if gyeongchun { cut_at(c, d, side) } else { cut_rise(c, d, side, 9.).is_some_and(js::truthy) };
        if gyeongchun && !cut {
            continue;
        }
        let cover = if cut { 2. } else { js::sin(s * 0.021 + bank * 2.1 + west) + js::sin(s * 0.13 + bank) * 0.45 };
        if cover < -0.8 + rng.next() * 0.5 {
            continue;
        }
        for &[near, spread, low, high] in if cut { &SLOPE[..] } else { &BANK[..] } {
            let offset = near + rng.next() * spread;
            let height = low + rng.next() * high;
            let width = 1.5 + height * 0.55 + rng.next() * 0.8;
            let salt = rng.next() * 4294967296.;
            // Every third slot has a full tree on the brow.
            if rng.next() < (if near > 13. { 0.66 } else { 0.18 }) {
                continue;
            }
            // Nothing grows through the fence or on the bare rock.
            if cut && ((cut_fenced(c, d) || slope_fence(c, d - 1., d + 1., side).is_some()) && offset < 7.2 || rocky(c, d) && offset < 10.2) {
                continue;
            }
            let x = axis(d) + side * offset;
            // The shoulder falls away on a bank and meets the ground in a field.
            let slope = if offset < 5.9 { -1.64 - (offset - 4.8) * 1.53 } else { -3.32 };
            let y = cut_rise(c, d, side, offset).unwrap_or_else(|| js::max(slope, js::min(2.5, rail_foot(c, d, x, slope, 0., 0.))));
            let at = b.coord(d, x, y);
            if land.as_ref().is_some_and(|land| !(land.planting_clear)(at.x, at.z, width)) {
                continue;
            }
            tree(b, at.x, at.y, at.z, height, &random(salt), width, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Material, Surfaces};
    use crate::model::Shape;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::seoul_land::LandData;
    use crate::scene::way::outer_axis;
    use crate::seoul::network::{Database, departure};

    fn courses(line: &str) -> [Arc<Course>; 2] {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&db, line, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        })
    }
    fn station(c: &Course, code: &str) -> f64 {
        c.stations.iter().find(|s| s.stop.code == code).unwrap().d
    }
    /// Level of the bank of `suburban_bank` between 3.06 and 5.9 m.
    fn bank_level(x: f64) -> f64 {
        if x < 4.8 { -0.48 - (x - 3.06) * 1.16 / 1.74 } else { -1.64 - (x - 4.8) * 1.68 / 1.1 }
    }

    /// The table and the shape as they were before the Gyeongchun Line came in.
    #[test]
    fn the_gyeonggang_line_keeps_its_slopes() {
        #[rustfmt::skip]
        const BEFORE: [Cut; 16] = [
            ("K414", 2185., 2450., -1., 13., 0.), ("K417", 2860., 3075., -1., 6.5, 0.9),
            ("K419", 1672., 1800., -1., 7., 0.9), ("K419", 1672., 1800., 1., 7.5, 0.9),
            ("K419", 3183., 3655., 1., 8.6, 0.9), ("K419", 3270., 3600., -1., 7.4, 0.9), ("K419", 3785., 3965., -1., 6., 0.),
            ("K416", 7140., 7545., -1., 7., 0.9), ("K416", 7140., 7545., 1., 8., 0.9),
            ("K418", 5400., 5690., -1., 6.6, 0.9), ("K418", 5400., 5690., 1., 6.6, 0.9),
            ("K418", 5815., 5935., 1., 5.5, 0.), ("K418", 6060., 6300., -1., 6.6, 0.9), ("K418", 6060., 6300., 1., 6.8, 0.9),
            ("K419", 1055., 1598., -1., 7.6, 0.9), ("K419", 1055., 1598., 1., 7.8, 0.9),
        ];
        for c in courses("Kh") {
            let cuts = cut_banks(&c);
            assert_eq!(cuts.len(), BEFORE.len());
            for (cut, (code, from, to, side, height, curb)) in cuts.iter().zip(BEFORE) {
                let (p, q) = (station(&c, code) + c.dir * from, station(&c, code) + c.dir * to);
                let (mut a, mut z) = (p.min(q), p.max(q));
                while z > a && c.tunnel(z) {
                    z -= 1.;
                }
                while a < z && c.tunnel(a) {
                    a += 1.;
                }
                assert_eq!([cut.a, cut.z, cut.side, cut.height, cut.curb], [a, z, side * c.dir, height, curb]);
            }
            for cut in &cuts {
                for d in js::through(cut.a + 0.1, cut.z - 0.1, 7.) {
                    let first = cuts.iter().find(|r| r.side == cut.side && d > r.a && d < r.z).unwrap();
                    let ease = |v: f64| {
                        let t = (v / 32.).clamp(0., 1.);
                        t * t * (3. - 2. * t)
                    };
                    let open = |q: f64| f64::from(u8::from(c.tunnel(q)));
                    let f = open(first.a - 3.).max(ease(d - first.a)) * open(first.z + 3.).max(ease(first.z - d));
                    for x in [FOOT, 9.3, BROW] {
                        let low = if first.curb == 0. { 0.45 } else { 0. };
                        let wave = first.height * (0.94 + 0.06 * js::sin(d * 0.09));
                        let y = first.curb * (f * 3.).min(1.) - low + (wave - first.curb) * f * ((x - FOOT) / (BROW - FOOT)).min(1.);
                        assert!((cut_rise(&c, d, cut.side, x).unwrap() - y).abs() < 1e-9);
                    }
                }
            }
        }
    }
    /// Behind the fence past Sejongdaewangneung the lower half of the slope is bare, and
    /// no bush stands on it. The next cutting is green down to the kerb.
    #[test]
    fn the_rock_past_sejongdaewangneung_is_bare() {
        // Only the app has it.
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        for c in courses("Kh") {
            let grown = |past: f64, side: f64| -> usize {
                let d: f64 = station(&c, "K419") + c.dir * past;
                let b = Batch::new(&c, &kit, "scrub");
                bank_scrub(&b, d - 25.0_f64, d + 25.0_f64, side, &|d| outer_axis(&c, d, side));
                let draws = b.finish().draws;
                let near = |i: &crate::model::Instance| {
                    let [x, z] = [0_usize, 2].map(|k| f64::from(i.columns[3][k]));
                    js::through(d - 30.0_f64, d + 30.0_f64, 1.0_f64).any(|q| {
                        let p = c.place(q, (outer_axis(&c, q, side) + side * FOOT) * c.layout_sign(q), 0.0_f64);
                        (p.x - x).hypot(p.z - z) < 4.6_f64
                    })
                };
                draws.iter().filter(|r| r.material == FOLIAGE).flat_map(|r| &r.instances).filter(|i| near(i)).count()
            };
            for side in [-1.0_f64, 1.0_f64] {
                assert_eq!(grown(1470.0_f64, side), 0_usize, "{} {side}", c.dir);
            }
            assert!(grown(3400.0_f64, -c.dir) + grown(3400.0_f64, c.dir) > 0_usize, "{}", c.dir);
        }
    }
    #[test]
    fn other_lines_have_no_slope() {
        for c in ["Kc", "K1"].into_iter().flat_map(courses) {
            assert!(cut_banks(&c).is_empty());
        }
    }
    #[test]
    fn slopes_stand_where_the_film_shows_them() {
        for c in ["Kf", "KfG"].into_iter().flat_map(courses) {
            let cuts = cut_banks(&c);
            assert_eq!(cuts.len(), GYEONGCHUN.len());
            for (cut, (code, from, to, side, ..)) in cuts.iter().zip(GYEONGCHUN) {
                let (p, q) = (station(&c, code) + c.dir * from, station(&c, code) + c.dir * to);
                assert!((cut.a - p.min(q)).abs() < 60. && (cut.z - p.max(q)).abs() < 60. && cut.z - cut.a > 60., "{code} {from} {} {}", cut.a, cut.z);
                let mid = (cut.a + cut.z) / 2.;
                assert_eq!(cut.side, side * c.dir * c.layout_sign(mid));
                assert!(cut_at(&c, mid, cut.side), "{code} {from}");
            }
            // The rows that end at a bore reach it.
            let mouths = cuts.iter().flat_map(|r| [r.a - 3., r.z + 3.]).filter(|d| c.tunnel(*d)).count();
            assert_eq!(mouths, 11);
            for d in js::through(0., c.length, 5.) {
                for side in [-1., 1.] {
                    let inside = cuts.iter().any(|r| r.side == side && d > r.a && d < r.z);
                    assert_eq!(cut_rise(&c, d, side, 9.).is_some(), inside);
                    assert!(inside || !cut_at(&c, d, side));
                }
            }
        }
    }
    #[test]
    fn slopes_leave_the_line_free() {
        for c in ["Kf", "KfG"].into_iter().flat_map(courses) {
            assert!(!cut_banks(&c).is_empty(), "{}", c.line.code);
            for cut in cut_banks(&c) {
                assert!(rail_decks(&c).iter().all(|s| s.z < cut.a || s.a > cut.z), "{} {}", cut.a, cut.z);
                assert!(!barriers(&c, cut.a, cut.z).iter().any(|r| r.side == 0. || r.side == cut.side), "{} {}", cut.a, cut.z);
                for d in js::through(cut.a, cut.z, 3.) {
                    let st = c.nearest(d);
                    assert!(!c.tunnel(d) && (d - platform_end(&c, st, if d > st.d { 1. } else { -1. })) * (d - st.d) > 0.);
                    let x = outer_axis(&c, d, cut.side) + cut.side * (FOOT - 0.3);
                    assert!(rails(&c, d).into_iter().all(|axis| (axis - x).abs() > 2.35), "{d}");
                }
            }
        }
    }
    /// No road of the map runs over the face between the foot and the brow. What
    /// lies behind the brow is left to `back`.
    #[test]
    fn no_road_lies_under_a_slope() {
        let maps = LandData::load().unwrap();
        for c in ["Kf", "KfG"].into_iter().flat_map(courses) {
            assert!(!cut_banks(&c).is_empty(), "{}", c.line.code);
            for cut in cut_banks(&c) {
                for d in js::through(cut.a, cut.z, 4.) {
                    for x in js::through(FOOT, BROW, 2.) {
                        let p = c.place(d, (outer_axis(&c, d, cut.side) + cut.side * x) * c.layout_sign(d), 0.);
                        let [i, j] = [p.x, p.z].map(|q| (q / 250.).floor() as i32);
                        for id in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).flat_map(|cell| maps.streets.corrected(cell)) {
                            let r = &maps.streets[id];
                            let (dx, dz) = (r.u - r.x, r.v - r.z);
                            let t = (((p.x - r.x) * dx + (p.z - r.z) * dz) / (dx * dx + dz * dz).max(1e-9)).clamp(0., 1.);
                            let far = js::hypot(&[p.x - r.x - dx * t, p.z - r.z - dz * t]);
                            assert!(r.bridge || far > r.width / 2., "{} {d} {x}: a road {far} away", c.line.code);
                        }
                    }
                }
            }
        }
    }
    /// The foot starts in the bank, the face goes up without a gap and an open
    /// end goes down into the bank.
    #[test]
    fn slopes_grow_out_of_the_bank() {
        assert!(UNDER < bank_level(FOOT - 0.3));
        for c in ["Kf", "KfG"].into_iter().flat_map(courses) {
            assert!(!cut_banks(&c).is_empty(), "{}", c.line.code);
            for cut in cut_banks(&c) {
                for (end, beyond) in [(cut.a + 0.1, cut.a - 3.), (cut.z - 0.1, cut.z + 3.)] {
                    let foot = cut_rise(&c, end, cut.side, FOOT).unwrap();
                    assert!(c.tunnel(beyond) || foot < bank_level(FOOT), "{end} {foot}");
                }
                for d in js::through(cut.a + 0.1, cut.z - 0.1, 5.) {
                    let y = [FOOT, 9.3, BROW].map(|x| cut_rise(&c, d, cut.side, x).unwrap());
                    assert!(!cut_at(&c, d, cut.side) || y[0] < y[1] && y[1] < y[2]);
                    let [x, low] = back(&c, d, cut.side, outer_axis(&c, d, cut.side));
                    assert!(x > BROW && low < y[2]);
                }
            }
        }
    }
    /// The slopes of both courses stand on the same land.
    #[test]
    fn slopes_stand_on_the_same_side_both_ways() {
        for line in ["Kf", "KfG"] {
            let [down, up] = courses(line);
            let count = [&down, &up].map(|c| cut_banks(c).len());
            assert!(count[0] > 0 && count[0] == count[1], "{line} {count:?}");
            for (p, q) in cut_banks(&down).iter().zip(cut_banks(&up)) {
                let at = |c: &Course, cut: &CutBank| {
                    let d = (cut.a + cut.z) / 2.;
                    c.place(d, (outer_axis(c, d, cut.side) + cut.side * 9.) * c.layout_sign(d), 0.)
                };
                let (p, q) = (at(&down, p), at(&up, &q));
                let far = js::hypot(&[p.x - q.x, p.z - q.z]);
                assert!(far < 8., "{line} {far}");
            }
        }
    }
    /// Bushes of its own only on the slope, and all of them clear of the trains.
    #[test]
    fn bushes_stand_on_the_slope() {
        let [c, _] = courses("Kf");
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        let cut = cut_banks(&c)[2];
        let grown = |a: f64, z: f64, side: f64| {
            let b = Batch::new(&c, &kit, "scrub");
            bank_scrub(&b, a, z, side, &|d| outer_axis(&c, d, side));
            let mut out = vec![];
            for draw in b.finish().draws.iter().filter(|d| d.material == FOLIAGE) {
                let Shape::Standard(shape) = &draw.shape else { continue };
                for i in &draw.instances {
                    out.extend(shape.vertices.iter().map(|v| *v.p().apply_matrix4(i.matrix())));
                }
            }
            out
        };
        let mid = (cut.a + cut.z) / 2.;
        let points = grown(mid - 30., mid + 30., cut.side);
        assert!(!points.is_empty());
        for p in points {
            let mut d = mid;
            for _ in 0..4 {
                let f = c.frame(d);
                d += (p.x - f.x) * f.dx + (p.z - f.z) * f.dz;
            }
            let f = c.frame(d);
            let x = f.flat((p.z - f.z) * f.dx - (p.x - f.x) * f.dz) * c.layout_sign(d);
            assert!(rails(&c, d).into_iter().all(|axis| (axis - x).abs() > 2.35), "{d} {x}");
        }
        assert!(grown(cut.z + 60., cut.z + 80., cut.side).is_empty());
    }
}
