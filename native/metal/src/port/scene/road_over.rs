//! 지도의 측선 위를 건너는 도로. `Clearance`는 열차가 달리는 선로만 알아서, 그 옆의 경부선이나
//! 차량기지 위를 지나는 다리는 땅에서 3.8 m만 떠 있었다. 측선의 열차와 전차선을 그 다리가
//! 뚫지 않도록 바닥판의 높이와 교각의 자리를 여기서 정한다.
use super::base_crossing::at_grade;
use super::clearance::Clearance;
use super::daebang::daebang_rail;
use super::geumjeong::geumjeong_level;
use super::land::Surface;
use super::oksu_bank::oksu_rail_level;
use super::road_network::Road;
use super::seoul_land::LandData;
use super::sidetrack_support::SidetrackLevels;
use super::way::proportions;
use crate::course::Course;
use crate::js;
use crate::lines::mix;
use crate::material::WEB_LOOK;
use std::sync::Arc;

/// 측선의 노반에서 그 위 도로면까지. 레일은 노반에서 0.59 m, 조가선은 5.98 m 위에 있다.
/// 바닥판 두께 0.7 m와 그 밑의 틈 0.3 m를 더한다. 실제 다리 높이를 잰 값은 아니다.
pub const OVER: f64 = 7.;
/// 열차 자리의 꼭대기에서 그 밑 도로면까지. 레일에서 5 m 아래라 지붕의 장비까지 3.4 m인 버스가
/// 평지에서 철교 바닥판(레일 밑 1.56 m)에 4 cm까지 다가간다. 비탈에서는 `RoadGrade::tilt`가 더 내린다. 예전에는 2.7 m 아래여서 버스가 노반을
/// 밑에서 뚫었다. 꼭대기의 높이는 노선마다 다르다(`Clearance::new`). 실제 통과 높이를 잰
/// 값은 아니다.
pub fn under(c: &Course) -> f64 {
    proportions(c).roof + 0.83 + 5.
}
/// 버스 가운데에서 지붕 장비의 끝까지.
pub const ROOF_END: f64 = 4.7;
/// 평지에서 지붕 장비와 바닥판의 틈 4 cm 가운데 비탈에 내줄 수 있는 몫.
pub const ROOF_ROOM: f64 = 0.03;
/// 선로 중심에서 교각까지 비워 둘 거리.
const ROOM: f64 = 2.6;

/// 지도의 철교 밑을 지나는 도로의 가운데. 그 철교는 다른 노선에서는 측선으로 그려진다.
/// 한강철교 북단의 강변북로.
const BELOW: &[[f64; 2]] = &[[-1900.5, 4703.8], [-1918., 4687.7]];
/// 측선의 노반에서 그 밑 도로면까지. `under`와 같은 틈이다.
pub const DOWN: f64 = 4.41;

/// 건널목에서 노반부터 도로면까지. 레일 머리보다 1 cm 높다.
pub const FLUSH: f64 = 0.605;

/// 지도의 측선과 그 노반의 높이.
#[derive(Default)]
pub struct SideTracks(Option<Tracks>);
struct Tracks {
    data: Arc<LandData>,
    /// 대방, 금정, 옥수와 서빙고로 건널목의 높이를 얹기 전의 노반.
    natural: Arc<dyn Fn(f64, f64) -> f64 + Send + Sync>,
    level: Box<dyn Fn(f64, f64) -> f64 + Send + Sync>,
    /// 열차가 달리는 선로.
    running: Arc<Clearance>,
}
impl SideTracks {
    /// `ground`는 도로를 깎기 전의 땅이다. 측선 둘레의 땅은 돋우지 않으므로 그려지는 측선은 대개 여기서 구한 높이
    /// 이하다. 다만 갈래의 두 선로는 높이 차를 나누어 맞추므로, 한쪽 땅이 깎이면 다른 쪽이 조금 오를 수 있다. 1호선에서
    /// 어림한 값은 1 cm 아래이고 도로 밑에서는 1 mm를 넘지 않아, `OVER`에 든 틈 0.3 m로 넉넉하다.
    pub fn new(c: &Arc<Course>, data: &Arc<LandData>, ground: Arc<dyn Surface>, envelope: &Arc<Clearance>) -> Self {
        let running = envelope.clone();
        let (own, yards, envelope, levels) = (c.clone(), data.clone(), envelope.clone(), SidetrackLevels::default());
        let natural = move |x: f64, z: f64| levels.at(&yards.yards, &*ground, &|x, z| envelope.adjacent(x, z), &own, x, z);
        let natural: Arc<dyn Fn(f64, f64) -> f64 + Send + Sync> = Arc::new(natural);
        let (c, base) = (c.clone(), natural.clone());
        let level = move |x: f64, z: f64| {
            let bed = daebang_rail(&c, x, z).map_or_else(|| super::base_crossing::bed(x, z, &*base), |rail| rail - 0.58);
            geumjeong_level(&c, x, z, oksu_rail_level(&c, x, z, bed))
        };
        Self(Some(Tracks { data: data.clone(), natural, level: Box::new(level), running }))
    }
    /// 바닥 자리(가운데, 폭, 길이, 회전) 밑에 있는 측선 가운데 가장 높은 노반. 없으면 -∞.
    pub fn below(&self, x: f64, z: f64, w: f64, l: f64, turn: f64) -> f64 {
        let (cs, sn) = (js::cos(turn), js::sin(turn));
        self.highest(x, z, js::hypot(&[w, l]) * 0.5 + ROOM, |[a, b, u, v]| {
            let n = js::ceil(js::hypot(&[u - a, v - b]) / 3.);
            js::range_to(0., n).any(|i| {
                let (dx, dz) = (mix(a, u, i / n) - x, mix(b, v, i / n) - z);
                js::abs(dx * cs + dz * sn) < w * 0.5 + ROOM && js::abs(dz * cs - dx * sn) < l * 0.5 + ROOM
            })
        })
    }
    /// 그 자리를 다른 선로보다 낮게 지나는 달리는 선로의 꼭대기(`Clearance::lower_track`).
    pub fn lower(&self, x: f64, z: f64, w: f64, l: f64, turn: f64) -> Option<f64> {
        self.0.as_ref().filter(|_| !WEB_LOOK)?.running.lower_track(x, z, w, l, turn)
    }
    /// 측선의 철교 밑을 지나는 도로가 넘지 못할 높이.
    pub fn cap(&self, r: &Road) -> Option<f64> {
        let (x, z) = ((r.x + r.u) / 2., (r.z + r.v) / 2.);
        if r.bridge || !BELOW.iter().any(|p| js::hypot(&[p[0] - x, p[1] - z]) < 3.) {
            return None;
        }
        let bed = self.below(x, z, r.width, r.length(), -js::atan2(r.u - r.x, r.v - r.z));
        (bed != f64::NEG_INFINITY).then_some(bed - DOWN)
    }
    /// 비탈길이 측선 위를 낮게 지나면 올릴 높이. 같은 높이로 건너는 길은 아니다.
    pub fn lift(&self, r: &Road, y: f64) -> Option<f64> {
        if r.bridge || at_grade(r) || self.cap(r).is_some() {
            return None;
        }
        let bed = self.below((r.x + r.u) / 2., (r.z + r.v) / 2., r.width, r.length(), -js::atan2(r.u - r.x, r.v - r.z));
        (y > bed + 1.5 && y < bed + OVER - 0.1 && bed != f64::NEG_INFINITY).then_some(bed + OVER)
    }
    /// 땅의 도로가 같은 높이에서 가로지르는 측선의 노반. 없으면 -∞.
    pub fn crossed(&self, r: &Road) -> f64 {
        // 비스듬히 건너는 넓은 차도는 선로가 닿는 토막을 모두 같은 높이에 놓는다.
        if at_grade(r) {
            return self.below((r.x + r.u) / 2., (r.z + r.v) / 2., r.width, r.length(), -js::atan2(r.u - r.x, r.v - r.z));
        }
        self.highest((r.x + r.u) / 2., (r.z + r.v) / 2., r.length() * 0.5, |row| crosses(r, row))
    }
    /// 그 측선의 마디와, 길을 내느라 땅을 깎기 전의 노반. 건널목의 도로는 이 높이에 놓인다.
    pub fn held(&self, r: &Road) -> Vec<([f64; 2], f64)> {
        let Some(Tracks { natural, .. }) = self.0.as_ref().filter(|_| !WEB_LOOK && !at_grade(r)) else { return vec![] };
        let rows = self.rows((r.x + r.u) / 2., (r.z + r.v) / 2., r.length() * 0.5, |row| crosses(r, row));
        rows.into_iter().flat_map(|[a, b, u, v]| [[a, b], [u, v]]).map(|[x, z]| ([x, z], natural(x, z))).collect()
    }
    fn highest(&self, x: f64, z: f64, reach: f64, under: impl Fn([f64; 4]) -> bool) -> f64 {
        let Some(Tracks { level, .. }) = &self.0 else { return f64::NEG_INFINITY };
        let rows = self.rows(x, z, reach, under).into_iter();
        rows.fold(f64::NEG_INFINITY, |top, [a, b, u, v]| js::max(top, js::max(level(a, b), level(u, v))))
    }
    fn rows(&self, x: f64, z: f64, reach: f64, under: impl Fn([f64; 4]) -> bool) -> Vec<[f64; 4]> {
        let Some(Tracks { data, .. }) = &self.0 else { return vec![] };
        // 측선은 한 토막이 18 m까지이고 가운데 점의 칸에 들어 있다.
        let reach = reach + 9.1;
        let cells = |q: f64| ((q - reach) / 250.).floor() as i32..=((q + reach) / 250.).floor() as i32;
        let mut out = vec![];
        for i in cells(x) {
            for j in cells(z) {
                for &row in data.yards.get(&(i, j)).into_iter().flatten() {
                    let [a, b, u, v] = row;
                    if js::hypot(&[(a + u) / 2. - x, (b + v) / 2. - z]) <= reach && under(row) {
                        out.push(row);
                    }
                }
            }
        }
        out
    }
}
/// 도로와 측선의 토막이 서로를 가로지르는가.
fn crosses(r: &Road, row: [f64; 4]) -> bool {
    let side = |[x, z, u, v]: [f64; 4], a: f64, b: f64| (u - x) * (b - z) - (v - z) * (a - x);
    let (road, [a, b, u, v]) = ([r.x, r.z, r.u, r.v], row);
    side(road, a, b) * side(road, u, v) < 0. && side(row, r.x, r.z) * side(row, r.u, r.v) < 0.
}
