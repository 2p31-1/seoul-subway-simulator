//! 지축에서 기지로 내려가는 두 선로(지축기지선).
//!
//! 운전실 영상 -9OR7YaHIpM의 90~123초(삼송→지축, 2017년)에서 본 것: 승강장의 구파발 쪽 끝부터 바깥 선로가
//! 벽 너머로 내려가 승강장 가운데에서는 벽 위로 레일이 보이지 않고, 삼송 쪽에서는 두 본선이 저마다의
//! 고가에 있다가 낮은 벽 하나를 지나 한 상판으로 모인다. 자리는 OSM(635106247, 635106264, 635106243)이다.
//! 비탈, 상판의 두께, 기둥의 간격과 본선 밑의 벽은 추정이다.
use super::ballast::shoulder_stone;
use super::geometry::{Batch, P, Sweep};
use super::rail_ground::rail_street;
use super::subway_entrances::at_entrance;
use super::turnout::Axis;
use super::verge::verge_land;
use super::way::{gap_at, interval, outer_axis, rails};
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::seoul::map::{Lead, decks_meet, leads};
use std::sync::Mutex;

/// 배경 선로의 레일은 땅에서 이만큼 위에 있다.
const BED: f64 = 0.593;
/// 상판의 반 너비와 밑면. 본선의 상판과 같다.
const HALF: f64 = 2.52;
const UNDER: f64 = -1.33;
/// 본선 상판의 밑면과 바깥 면.
const SOFFIT: f64 = -1.5;
const DECK: f64 = 2.74;
/// 전차선의 높이.
const WIRE: f64 = 5.19;
const WALL: u32 = 0xb1afa9;

/// 기지선은 기준 선형에만 적는다.
pub fn home(c: &Course) -> Option<&Course> {
    let c = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    (!leads(c).is_empty()).then_some(c)
}
/// 구내에 닿는 두 자리의 땅.
#[derive(Default)]
struct Feet(Mutex<Option<[f64; 2]>>);
fn feet(c: &Course) -> [f64; 2] {
    let seen = c.memo.peek(Feet::default);
    if let Some(known) = *seen.0.lock().unwrap() {
        return known;
    }
    let level = |i: usize| {
        let lead: &Lead = &leads(c)[i];
        let d = lead.span()[0];
        let own = c.frame(d).y;
        own + rail_street(c, d, lead.at(d), c.surface_level(d) - own)
    };
    let found = [level(0), level(1)];
    // 땅을 읽기 전의 값은 어림이라 남기지 않는다.
    if verge_land(c).is_some_and(|l| l.ground.is_some()) {
        *seen.0.lock().unwrap() = Some(found);
    }
    found
}
/// `i`째 기지선의 레일이 그 자리의 본선보다 낮은 만큼.
pub fn fall(c: &Course, i: usize, d: f64) -> f64 {
    let lead = &leads(c)[i];
    let top = c.frame(lead.span()[1]).y;
    c.frame(d).y - (top + (feet(c)[i] + BED - top) * lead.sunk(d))
}
fn lift(c: &Course, i: usize, d: f64) -> f64 {
    -fall(c, i, d)
}
/// 기지선이 이 점의 `room` 안을 지나는가. 그 밑과 위에 나무를 심지 않는다.
pub fn over(c: &Course, x: f64, z: f64, room: f64) -> bool {
    if !(-6000. ..-5550.).contains(&x) || !(-9230. ..-9050.).contains(&z) {
        return false;
    }
    let Some(c) = home(c) else { return false };
    leads(c).iter().any(|lead| {
        let [from, to] = lead.span();
        js::through(from, to, 4.).any(|d| {
            let p = c.place(d, lead.at(d) * c.layout_sign(d), 0.);
            js::hypot(&[p.x - x, p.z - z]) < room + 3.4
        })
    })
}
/// `a..z`에 드는 기지선 두 가닥과 그 상판, 두 본선의 상판이 모이는 자리의 벽.
pub fn leads_down(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if b.part {
        return;
    }
    for (i, lead) in leads(c).iter().enumerate() {
        let [from, to] = lead.span();
        let (u, v) = (js::max(a, from), js::min(z, to));
        if v - u > 0.01 {
            b.raised((i, lift), || way(b, i, lead, u, v));
        }
    }
    throat(b, a, z);
    if let Some([meet, _]) = decks_meet(c).filter(|[meet, _]| (a..z).contains(meet)) {
        let gap = gap_at(c, meet);
        let wide = gap - 2. * (DECK - 0.25);
        b.box_(Mat::CEMENT, meet + 0.14, gap / 2., -0.2, wide, 2.6, 0.24, 0x9d978a);
        b.box_(Mat::CEMENT, meet + 0.14, gap / 2., 1.13, wide, 0.08, 0.32, 0xb1ab9e);
    }
}
/// 승강장 끝 너머에서 두 본선과 기지선 사이를 난간까지 채운 자갈(영상 120초). 상판의 윗면(-0.35)을 덮고
/// 노반의 가장자리보다는 낮다. 두 본선이 다시 모일 때까지 간다.
fn throat(b: &Batch, a: f64, z: f64) {
    const LONGEST: f64 = 400.;
    let c = &*b.course;
    let Some(from) = leads(c).first().map(|lead| lead.span()[1]) else { return };
    let to = js::through(from, from + LONGEST, 2.).find(|d| gap_at(c, *d) < 5.).unwrap_or(from + LONGEST);
    let (a, z) = (js::max(a, from), js::min(z, to));
    if z - a < 0.01 {
        return;
    }
    let edges = |d: f64| [outer_axis(c, d, -1.), outer_axis(c, d, 1.)];
    let centre = |d: f64| edges(d).iter().sum::<f64>() / 2.;
    let half = |d: f64| (edges(d)[1] - edges(d)[0]) / 2. + 2.38;
    // 무늬는 늘이기 전의 너비로 깔리므로 가운데의 실제 너비를 쓴다.
    let own = half((a + z) / 2.);
    let (stone, tone) = shoulder_stone(&b.kit, 0);
    let form = Sweep { shift: Some(&centre), stretch: Some(&|d| half(d) / own), ..Sweep::default() };
    b.sweep_with(stone, a, z, &[P(-own, -0.33), P(own, -0.33)], tone, 1.8, 2., form);
}
/// 여기서 `y`는 기지선의 레일에서 잰 높이다.
fn way(b: &Batch, i: usize, lead: &Lead, a: f64, z: f64) {
    let c = &*b.course;
    let axis = |d: f64| lead.at(d);
    let ground = |d: f64, x: f64| rail_street(c, d, x, -7.2) + fall(c, i, d);
    // 상판 밑이 사람 키보다 낮은 곳부터는 속을 채운 둑이고, 땅에 닿으면 자갈만 남는다. 기지 쪽이 낮다.
    let [from, to] = lead.span();
    let falls = |limit: f64| js::through(from, to, 2.).find(|d| ground(*d, lead.at(*d)) < limit).unwrap_or(to);
    let (solid, open) = (falls(-1.1), falls(-3.4));
    rails(b, a, z, true, 0, Some(&axis));
    let along = || Sweep { shift: Some(&axis), ..Sweep::default() };
    let shoulder = [P(-3.1, -0.64), P(-1.75, -0.36), P(1.75, -0.36), P(3.1, -0.64)];
    b.sweep_with(Mat::STONE, a, js::min(z, solid), &shoulder, 0xada9a5, 1.35, 2.5, along());
    let u = js::max(a, solid);
    if z > u {
        let slab = [P(-HALF, UNDER), P(-HALF, -0.35), P(HALF, -0.35), P(HALF, UNDER), P(-HALF, UNDER)];
        b.sweep_with(Mat::CEMENT, u, z, &slab, 0xacaaa2, 2., 3.2, along());
        for s in [-1., 1.] {
            let edge = s * 2.4;
            let wall = [P(edge, -0.42), P(edge, 0.92), P(edge + s * 0.2, 0.92), P(edge + s * 0.2, UNDER)];
            b.sweep_with(Mat::CEMENT, u, z, &wall, WALL, 1.78, 3.2, along());
        }
    }
    for s in [-1., 1.] {
        let side = |d: f64| lead.at(d) + s * HALF;
        let down = |d: f64, _: f64, y: f64| if y > -1. { UNDER } else { js::min(UNDER, ground(d, side(d)) - 0.5) };
        let o = Sweep { shift: Some(&side), height: Some(&down), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, js::max(a, solid), js::min(z, open), &[P(0., -2.), P(0., 0.)], 0xa8a59c, 2., 3.2, o);
    }
    piers(b, lead, a, z, open, &ground);
    under_mains(b, i, lead, a, z);
    wires(b, i, lead, a, z);
}
/// 상판의 기둥. 길과 출구를 비킨다.
fn piers(b: &Batch, lead: &Lead, a: f64, z: f64, open: f64, ground: &dyn Fn(f64, f64) -> f64) {
    const PITCH: f64 = 25.;
    let c = &*b.course;
    let land = verge_land(c);
    let clear = |d: f64| {
        let p = c.place(d, lead.at(d) * c.layout_sign(d), 0.);
        !at_entrance(p.x, p.z, 1.6) && land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|test| test(p.x, p.z, 1.3))
    };
    let to = lead.span()[1];
    for n in js::range(0., js::ceil((to - open) / PITCH)) {
        let at = to - (n + 0.5) * PITCH;
        let Some(d) = [0., -3., 3., -6., 6., -9., 9.].into_iter().map(|q| at + q).find(|d| *d > open + 1. && clear(*d)) else { continue };
        if d < a || d >= z {
            continue;
        }
        let x = lead.at(d);
        let foot = ground(d, x) - 0.8;
        // 승강장 밑의 대합실과 만나지 않게 기둥머리를 상판보다 좁게 둔다.
        b.box_(Mat::CEMENT, d, x, UNDER - 0.3, 3.6, 0.62, 1.7, 0xa8a59c);
        b.box_(Mat::COLUMN, d, x, (foot + UNDER - 0.55) / 2., 1.5, UNDER - 0.55 - foot, 1.5, 0xa6a399);
    }
}
/// 본선의 상판 밑을 지나는 동안 양옆에서 그 상판을 받치는 벽.
fn under_mains(b: &Batch, i: usize, lead: &Lead, a: f64, z: f64) {
    let c = &*b.course;
    if i != 0 {
        return;
    }
    for s in [-1., 1.] {
        let x = |d: f64| lead.at(d) + s * 2.7;
        let below = |d: f64| d < lead.low && (-DECK..gap_at(c, d) + DECK).contains(&x(d));
        let at: Vec<f64> = js::through(lead.span()[0], lead.low, 1.).filter(|d| below(*d)).collect();
        let (Some(first), Some(last)) = (at.first(), at.last()) else { continue };
        let top = |d: f64, _: f64, y: f64| if y > 0. { SOFFIT + fall(c, i, d) } else { y };
        let face = [P(-0.2, -1.2), P(-0.2, 1.), P(0.2, 1.), P(0.2, -1.2)];
        let o = Sweep { shift: Some(&x), height: Some(&top), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, js::max(a, *first), js::min(z, *last), &face, 0xa8a59c, 2., 3.2, o);
    }
}
/// 전차선의 높이. 본선의 상판 밑에서는 그 밑면을 비켜 내려가고, 앞뒤로 3 %로 되올라간다.
fn contact(c: &Course, i: usize, under: Option<[f64; 2]>, d: f64) -> f64 {
    under.map_or(WIRE, |[from, to]| {
        let edge = d.clamp(from, to);
        js::min(WIRE, SOFFIT + fall(c, i, edge) - 0.2 + 0.03 * js::abs(d - edge))
    })
}
/// 기지선이 본선의 상판 밑을 지나는 구간.
fn covered(c: &Course, i: usize, lead: &Lead) -> Option<[f64; 2]> {
    let below = |d: &f64| (-6. ..gap_at(c, *d) + 6.).contains(&lead.at(*d));
    let mut at = js::through(lead.span()[0], lead.low, 1.).filter(below).filter(|_| i == 0);
    let first = at.next()?;
    Some([first, at.last().unwrap_or(first)])
}
/// 전차선과 조가선, 바깥쪽 난간에 선 전주. 본선 밑에서는 조가선 없이 낮게 지난다.
fn wires(b: &Batch, i: usize, lead: &Lead, a: f64, z: f64) {
    let c = &*b.course;
    let under = covered(c, i, lead);
    let axis: Axis = &|d| lead.at(d);
    let line = |r: f64, height: &dyn Fn(f64) -> f64, from: f64, to: f64| {
        if to - from > 0.01 {
            let height = |d: f64, _: f64, q: f64| height(d) + q;
            let o = Sweep { shift: Some(axis), height: Some(&height), ..Sweep::default() };
            b.sweep_with(Mat::STEEL, from, to, &[P(-r, -r), P(0., r), P(r, -r)], 0x443d34, 1., 4., o);
        }
    };
    line(0.016, &|d| contact(c, i, under, d), a, z);
    let [low, high] = under.unwrap_or([a, a]);
    line(0.014, &|_| 6.1, a, js::min(z, low));
    line(0.014, &|_| 6.1, js::max(a, high), z);
    let out = if i == 0 { -1. } else { 1. };
    let to = lead.span()[1];
    interval(
        a,
        z,
        44.,
        &mut |d, _| {
            if under.is_some_and(|[low, high]| (low..=high).contains(&d)) || d > to - 6. {
                return;
            }
            let x = lead.at(d) + out * 2.86;
            b.box_(Mat::BASE, d, x, 2.75, 0.24, 8., 0.24, 0x979a95);
            b.box_(Mat::BASE, d, (x + lead.at(d)) / 2., 6.35, 2.86, 0.09, 0.09, 0x999b94);
            b.box_(Mat::RUBBER, d, x - out * 0.5, 6.35, 0.4, 0.14, 0.14, 0x50432f);
            b.box_(Mat::STEEL, d, lead.at(d) + out * 0.7, 5.32, 1.4, 0.05, 0.05, 0x5c5a53);
            b.box_(Mat::STEEL, d, lead.at(d) + out * 1.3, 5.83, 0.05, 1.05, 0.05, 0x5c5a53);
        },
        to - 20.,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::map::{level_lead, own_decks};
    use crate::seoul::network::Database;

    /// 기지선은 승강장 끝에서 본선과 한 자리에 이어지고, 비탈이 4 %를 넘지 않으며, 두 본선의 밑에서는 열차가
    /// 지날 만큼 낮다.
    #[test]
    fn the_leads_of_the_depot_pass_under_line_3() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let [c, up] = db.trunk("K3");
        assert!(leads(&up).is_empty() && home(&up).is_some_and(|h| leads(h).len() == 2));
        let st = c.stations.iter().find(|s| s.stop.code == "319").unwrap();
        assert_eq!(level_lead(&c, st, st.d), Some(false));
        assert!(own_decks(&c, st.d - 150.) && !own_decks(&c, st.d) && !own_decks(&c, st.d - 190.));
        for (i, lead) in leads(&c).iter().enumerate() {
            let [from, to] = lead.span();
            let gap = gap_at(&c, to);
            assert!((lead.at(to) - if i == 0 { -5. } else { gap + 5. }).abs() < 0.01 && fall(&c, i, to).abs() < 0.001);
            let rail = |d: f64| c.frame(d).y - fall(&c, i, d);
            let mut crossed = 0;
            let under = covered(&c, i, lead);
            assert_eq!(under.is_some(), i == 0);
            for d in js::through(from, to - 1., 1.) {
                let grade = rail(d + 1.) - rail(d);
                assert!((-0.001..0.04).contains(&grade), "{i} {}: {grade}", d - st.d);
                assert!((lead.at(d + 1.) - lead.at(d)).abs() < 0.3, "{i} {}", d - st.d);
                let x = lead.at(d);
                // 열차의 지붕(3.9 m)보다 높고, 본선 밑이 아니면 제 높이다.
                let wire = contact(&c, i, under, d);
                assert!(wire > 3.95 && (wire == WIRE || d < lead.low + 40.), "{i} {}: {wire}", d - st.d);
                for main in [0., gap_at(&c, d)] {
                    let away = js::abs(x - main);
                    assert!(away > 4.5 || fall(&c, i, d) > 5.6, "{i} {}: {away} {}", d - st.d, fall(&c, i, d));
                    crossed += usize::from(away < 1.);
                }
            }
            assert_eq!(crossed > 2, i == 0, "{crossed}");
        }
    }
}
