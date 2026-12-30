//! Keeps the walls and fences along the line off the side tracks that the land draws from the
//! map. Such a track is drawn as far as some 5.8 m from a running road, and `yard_joins.rs` leads
//! it on from there. The openings for that lead begin at the last drawn piece, while a wall 3.2 m
//! or a fence 4 m from the road already stands in the way of a train on it.
use super::siding_forks::{Road, across};
use super::turnout::Axis;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;
use std::sync::RwLock;

/// Half a train and the room beside it, from the middle of a track.
pub const ROOM: f64 = 2.35;
/// A side track this far above or below the rail passes over the wall or lies below its foot.
const LEVEL: f64 = 4.;

/// Whether a side track is drawn within `ROOM` of a point of the map, between two levels.
pub type Sidings = Box<dyn Fn([f64; 2], [f64; 2]) -> bool + Send + Sync>;
#[derive(Default)]
struct Drawn(RwLock<Option<Sidings>>);
/// Like `set_verge_land`, for the sections built from now on.
pub fn set_sidings(c: &Course, on: Sidings) {
    *c.memo.get(Drawn::default).0.write().unwrap() = Some(on);
}
/// 지도의 한 점에서 어느 거리 안에 그려지는 측선들. 분기기에서 침목이 겹치지 않게 이음이 묻는다.
pub type Tracks = Box<dyn Fn([f64; 2], f64) -> Vec<Road> + Send + Sync>;
#[derive(Default)]
struct Laid(RwLock<Option<Tracks>>);
/// `set_sidings`와 같다.
pub fn set_tracks(c: &Course, about: Tracks) {
    *c.memo.get(Laid::default).0.write().unwrap() = Some(about);
}
/// 선형의 `d`에서 `x`만큼 옆의 점에서 `reach` 안에 그려지는 측선들. 땅이 없으면 비어 있다.
pub fn tracks_about(c: &Course, d: f64, x: f64, reach: f64) -> Vec<Road> {
    let p = c.place(d, x * c.layout_sign(d), 0.);
    let known = c.memo.peek(Laid::default).0.read().unwrap();
    known.as_ref().map_or_else(Vec::new, |about| about([p.x, p.z], reach))
}
/// `d`의 단면에서 `x`의 둘레 `reach` 안을 지나는, 그려지는 측선들의 가운데. 레일의 높이가 `LEVEL` 안인 것만이다.
pub fn tracks_across(c: &Course, d: f64, x: f64, reach: f64) -> Vec<f64> {
    if WEB_LOOK || c.tunnel(d) {
        return vec![];
    }
    #[cfg(test)]
    if BLIND.get() {
        return vec![];
    }
    let p = c.frame(d);
    let met = tracks_about(c, d, x, reach).into_iter().filter_map(|road| across(&road, [p.x, p.z], [p.dx, p.dz]));
    met.filter(|[_, y]| js::abs(y - p.y) < LEVEL).map(|[off, _]| p.flat(-off) * c.layout_sign(d)).collect()
}
/// 한 구간의 바깥 선로 `outer`에서 `side` 쪽으로 나란히 그려지는 측선들. 둑의 비탈이 그 노반의 옹벽을 뚫지 않게 한다.
pub struct Abreast<'a> {
    c: &'a Course,
    side: f64,
    outer: Axis<'a>,
    tracks: Vec<Road>,
}
impl<'a> Abreast<'a> {
    pub fn new(c: &'a Course, a: f64, z: f64, side: f64, outer: Axis<'a>) -> Self {
        /// 비탈이 넓게 퍼지는 폭.
        const WIDE: f64 = 31.;
        let mid = (a + z) / 2.;
        #[allow(unused_mut)]
        let mut blind = WEB_LOOK || c.tunnel(mid);
        #[cfg(test)]
        {
            blind |= BLIND.get();
        }
        let tracks = if blind { vec![] } else { tracks_about(c, mid, outer(mid), (z - a) / 2. + WIDE) };
        Self { c, side, outer, tracks }
    }
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }
    /// 바깥 선로에서 비탈이 나갈 수 있는 거리. 막는 측선이 없으면 무한대다.
    pub fn room(&self, d: f64) -> f64 {
        /// 비탈을 훑는 한 걸음. 측선이 걸음 사이에서 끝나도 그 앞에서 비탈이 벽 밖으로 나오지 않는다.
        const STEP: f64 = 2.5;
        if self.is_empty() {
            return f64::INFINITY;
        }
        [-STEP, 0., STEP].map(|t| self.room_at(d + t)).into_iter().fold(f64::INFINITY, js::min)
    }
    fn room_at(&self, d: f64) -> f64 {
        /// 한 노반으로 볼 두 선로의 높이 차. 어림이다.
        const FLUSH: f64 = 0.6;
        let (p, from) = (self.c.frame(d), (self.outer)(d));
        let met = self.tracks.iter().filter_map(|road| across(road, [p.x, p.z], [p.dx, p.dz]));
        let level = met.filter(|[_, y]| js::abs(y - p.y) < FLUSH);
        past_tracks(level.map(|[off, _]| (p.flat(-off) * self.c.layout_sign(d) - from) * self.side).collect())
    }
}
/// 바깥 선로에서 `gaps`만큼 떨어진 측선들이 잇달아 놓였을 때, 가장 바깥 노반의 속까지의 거리. 첫 측선이 멀면 무한대다.
fn past_tracks(mut gaps: Vec<f64>) -> f64 {
    /// 노반의 반너비는 2.44 m이다. 비탈의 끝을 그 옆면보다 안에 둔다.
    const INSIDE: f64 = 1.9;
    /// 두 선로가 이보다 멀면 사이에 땅이 있다. 비탈의 자갈이 5.9 m까지 나간다.
    const NEXT: f64 = 6.;
    gaps.retain(|q| *q > 0.5);
    gaps.sort_by(f64::total_cmp);
    let mut last = 0.;
    for q in gaps {
        if q - last > NEXT {
            break;
        }
        last = q;
    }
    if last == 0. { f64::INFINITY } else { last + INSIDE }
}
/// 신호기나 표지의 기둥이 `x`에서 비켜 설 자리. `half`는 그 반너비, `height`는 높이, `roads`는 이미 아는 선로들이다.
///
/// 이웃한 두 선로 사이를 벗어나지 않으므로 기둥은 제 선로의 같은 쪽에 남는다. 두 선로에 보통의 여유가 있으면 가장 조금 옮기고,
/// 없으면 두 열차에서 똑같이 떨어진 가운데에 세운다. 그래도 차체에 닿을 만큼 좁으면 그대로 둔다.
pub fn aside(c: &Course, d: f64, x: f64, roads: &[f64], half: f64, height: f64) -> f64 {
    /// 두 선로의 여유와 가장 넓은 표지의 반에, 기운 차체의 몫을 더한 것보다 멀다.
    const REACH: f64 = 3.;
    /// 이보다 가까우면 이미 아는 선로를 지도가 한 번 더 그린 것이다.
    const SAME: f64 = 1.;
    // `wayside::post_position`과 같은 여유다.
    let lean = -height * js::sin(c.frame(d).roll) * c.layout_sign(d);
    let overhang = js::abs(c.curvature(d)) * js::pow(c.line.train.length, 2.) * 0.066;
    let body = |side: f64| c.line.train.width * 0.5 + js::max(0., lean * side) + overhang + 0.045 + half;
    // 아는 선로에서 막 갈라지는 측선도 그만큼 가깝다. 거기 선 열차에 닿으면 따로 비킨다. 수원 북쪽에서 상행의 표지가 0.5 m쯤 벌어진
    // 건넘선의 차체 안에 섰다.
    let known = |t: &f64| roads.iter().any(|r| js::abs(r - t) < SAME) && js::abs(x - t) >= body(js::sign(x - t));
    let tracks: Vec<f64> = tracks_across(c, d, x, REACH).into_iter().filter(|t| !known(t)).collect();
    if tracks.is_empty() {
        return x;
    }
    let usual = |side: f64| js::max(1.7 + half, body(side));
    if tracks.iter().all(|t| js::abs(x - t) >= usual(js::sign(x - t)) - 1e-9) {
        return x;
    }
    let near = |side: f64| roads.iter().chain(&tracks).map(|r| (r - x) * side).filter(|u| *u > 0.).fold(f64::INFINITY, js::min);
    let (left, right) = (x - near(-1.), x + near(1.));
    let between = |room: &dyn Fn(f64) -> f64| Some([left + room(1.), right - room(-1.)]).filter(|[a, z]| a <= z);
    // 흔들림의 몫까지는 없어도 선 열차에 닿지 않는 자리. `touches`와 같은 여유다.
    let bare = |_: f64| c.line.train.width * 0.5 + 0.02 + half;
    match (between(&usual), between(&body).or_else(|| between(&bare))) {
        (Some([a, z]), _) => js::max(a, js::min(z, x)),
        (None, Some([a, z])) => (a + z) / 2.,
        _ => x,
    }
}
/// 반너비가 `half`인 것이 `x`에 서면 그려지는 측선의 열차에 닿는가.
pub fn touches(c: &Course, d: f64, x: f64, half: f64) -> bool {
    let room = c.line.train.width * 0.5 + 0.02 + half;
    tracks_across(c, d, x, room + 0.5).iter().any(|t| js::abs(t - x) < room)
}
#[cfg(test)]
thread_local! {
    /// Leaves the side tracks out, for a look at what stands on them without the cuts.
    pub(super) static BLIND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Whether something at `d`, `x` to the right of the course, stands on such a track.
pub fn on_siding(c: &Course, d: f64, x: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    #[cfg(test)]
    if BLIND.get() {
        return false;
    }
    let known = c.memo.peek(Drawn::default).0.read().unwrap();
    let Some(on) = known.as_ref() else { return false };
    let p = c.place(d, x * c.layout_sign(d), 0.);
    let rail = c.frame(d).y;
    on([p.x, p.z], [rail - LEVEL, rail + LEVEL])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stations::neighbour::beside_neighbours;
    use crate::scene::way::FENCE;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// 비탈은 나란한 측선들의 가장 바깥 노반 속에서 끝난다. 멀리 떨어진 측선이나 겹쳐 그린 제 선로는 막지 않는다.
    #[test]
    fn a_bank_ends_inside_the_outermost_bed() {
        assert_eq!(past_tracks(vec![]), f64::INFINITY);
        assert_eq!(past_tracks(vec![0.2, -4.]), f64::INFINITY);
        assert_eq!(past_tracks(vec![9.]), f64::INFINITY);
        // 동두천 남쪽: 대피선에서 2.8 m 떨어진 측선.
        assert!((past_tracks(vec![2.8]) - 4.7).abs() < 1e-9);
        assert!((past_tracks(vec![7., 2.8, 20.]) - 8.9).abs() < 1e-9);
    }
    /// 본선 옆에 측선이 그려지면 신호기와 표지의 기둥은 제 선로의 같은 쪽에서 두 열차를 모두 비킨다. 사이가 좁으면 가운데에
    /// 서고, 어디에 서도 차체에 닿을 만큼 좁으면 옮기지 않는다.
    #[test]
    fn a_post_stands_between_the_main_and_a_side_track() {
        use crate::scene::rail_signals::places::fit;
        use crate::scene::siding_curve::Curve;
        use crate::scene::wayside::post_position;
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "Kf", 0, 1.0_f64, None, None);
        let c = Course::new(&plan.line, 1.0_f64, &tracks);
        let [p, q] = ["퇴계원", "사릉"].map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap().d);
        // 곧고 기울지 않은 자리.
        let level = |d: &f64| c.curvature(*d).abs() < 1e-4 && c.frame(*d).roll.abs() < 1e-3 && !c.tunnel(*d) && post_position(&c, *d, false, 0.24, 3.8, false) == Some(-2.168);
        let d: f64 = js::through(p + 300.0_f64, q - 300.0_f64, 5.0_f64).find(level).unwrap();
        let lay = |off: f64, up: f64| {
            let (at, sign, y) = (move |u: f64| (d + u, off), c.layout_sign(d), c.frame(d).y + up - crate::scene::siding_forks::RAIL);
            let ends = [-10.0_f64, 10.0_f64].map(|u| c.place(at(u).0, at(u).1 * sign, 0.)).map(|p| [p.x, p.z]);
            set_tracks(&c, Box::new(move |_, _| {
                let [a, b] = ends;
                let long = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
                let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
                vec![Road { row: [a[0], a[1], b[0], b[1]], curve: Curve::new(ends, [way, [-way[0], -way[1]]]), rise: [y, y] }]
            }));
            let signal = post_position(&c, d, false, 0.24, 3.8, false).unwrap();
            // 구내의 신호기를 놓는 셈도 같은 자리를 고른다.
            assert!((fit(&c, d, 0., 1., 0.24, 3.8, &[0.]).unwrap() - signal).abs() < 1e-6, "{off} {up}");
            signal
        };
        // 측선의 자리, 레일의 높이 차, 기둥의 자리. 넉넉한 곳, 조금 옮기는 곳, 가운데에 서는 곳, 자리가 없는 곳, 위로 지나는 측선, 제 선로를
        // 한 번 더 그린 것, 제 선로에서 막 갈라지는 측선.
        let near = [(-0.2, 0., -2.168), (-0.5, 0., -2.44)];
        for (off, up, at) in [(-5., 0., -2.168), (-4., 0., -2.06), (-3.8, 0., -1.9), (-3.6, 0., -2.168), (-4., 6., -2.168)].into_iter().chain(near) {
            let x = lay(off, up);
            assert!((x - at).abs() < 0.02, "측선 {off}, 높이 {up}: 기둥 {x:.3}, {at}이어야 한다");
        }
    }

    /// A track that crosses the fence at the level of the rails opens it on both sides, and one
    /// on a bridge leaves it as it is.
    #[test]
    fn the_fence_opens_for_a_side_track() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kf").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kf", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            // On the way from Toegyewon to Sareung.
            let [p, q] = ["퇴계원", "사릉"].map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap().d);
            let a: f64 = (p + q) / 2.0_f64;
            let line = |_: f64| -FENCE;
            let whole = |parts: &[(f64, f64)]| parts.iter().map(|(u, v)| v - u).sum::<f64>();
            let before: f64 = whole(&beside_neighbours(&c, a, a + 60.0_f64, line));
            let mid = c.place(a + 30.0_f64, -FENCE * c.layout_sign(a + 30.0_f64), 0.0_f64);
            for (high, least, most) in [(0.5_f64, 4.0_f64, 9.0_f64), (6.0_f64, 0.0_f64, 0.0_f64)] {
                let (u, v, rail) = (mid.x, mid.z, c.frame(a + 30.0_f64).y + high);
                set_sidings(&c, Box::new(move |[x, z], [low, top]| js::hypot(&[x - u, z - v]) < ROOM && (low..top).contains(&rail)));
                let cut: f64 = before - whole(&beside_neighbours(&c, a, a + 60.0_f64, line));
                assert!((least..=most).contains(&cut), "{dir:+} {high}: {cut:.1} of {before:.1} m");
            }
        }
    }
}
