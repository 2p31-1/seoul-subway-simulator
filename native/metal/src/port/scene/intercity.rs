//! src/scene/intercity.ts
//!
//! Which intercity trains are near, and where their cars stand. The models
//! belong to the renderer, which keeps one per `Train::id`.
use super::bores::{BoreForm, bore_form};
use super::cheongnyangni_yard::Yard;
use super::intercity_ends as ends;
use super::gwangmyeong::gwangmyeong_layout;
use super::guro_junction::{Junction, guro_bounds, guro_junction_layout, guro_roads};
use super::guro_yard::guro_layout;
use super::gwangmyeong_yard;
use super::dujeong_flyover::{Main, mains};
use super::wide_yards::suwon_main;
use super::han::han_layout;
use super::traffic::beside;
use super::yongsan_north_yard::yongsan_north_pairs;
use super::other_lines::{axis as other_axis, line_code, mains_past_byeongjeom, other_roads, rise};
use crate::seoul::map::l1::{crossovers, facing_main, is_limited, on_spur, open_roads, reference, seen, trunk_pair, under};
use crate::seoul::map::walled_mains;
use super::way::{far_siding_at, gap_at, is_tube, siding_at};
use super::yeongdeungpo::{yeongdeungpo_axis, yeongdeungpo_layout};
use super::yongsan_north_yard::{yongsan_berth, yongsan_north_main, yongsan_north_roads};
use super::yongsan_traffic::{YongsanTraffic, yongsan_cars, yongsan_traffic};
use crate::course::{Course, Frame};
use crate::drive::signals::Signals;
use crate::js;
use crate::lines::{Dir, mix, smoothstep};
use crate::seoul::drive_state::DriveState;
pub use crate::seoul::intercity_schedule::*;
use crate::seoul::track_spacing::JUNGNANG_FORK;

mod continuation;
mod dujeong;
mod shared;
mod tangjeong;

/// Two roads at least this far apart carry a train each. At Yangjeong the map has the through
/// roads 3.52 m from those at the platforms, and the widest cars need 3.2 m.
pub(crate) const ABREAST: f64 = 3.4;

pub(crate) fn gwangmyeong(c: &Course) -> Option<f64> {
    let station = c.stations.iter().find(|s| s.stop.name == "광명").filter(|_| c.line.code == "K1G")?;
    Some(gwangmyeong_layout(station.d, c.dir).center)
}

/// The Jungang and Gyeongchun routes overlap through Jungnang. Beyond the
/// Mangwoo-line crossover (OSM 404546101), a KTX cannot follow the Kf player
/// north to the Gyeongchun platforms. Distances increase towards Mangwoo.
#[derive(Clone, Copy, Debug)]
struct Corridor {
    west: f64,
    east: f64,
}
fn jungang(c: &Course) -> Option<Corridor> {
    let at = |code: &str| Some(c.stations.iter().find(|s| s.stop.code == code)?.d * c.dir);
    // Trains share the mains from Cheongnyangni. They come and go halfway,
    // out of sight of both platforms, not beside the one at Hoegi.
    let half = |a: &str, b: &str| Some((at(a)? + at(b)?) / 2.);
    match c.line.code.as_str() {
        // Past Jipyeong, where the locals turn back on a road of their own.
        "Kc" => Some(Corridor { west: half("K117", "K118")?, east: ends::east(c).or_else(|| half("K137", "K138"))? }),
        "Kf" => Some(Corridor { west: half("K117", "K118")?, east: at("K119")? + JUNGNANG_FORK }),
        // The ITX-Cheongchun only, from where the roads have joined, out of
        // sight of the platforms.
        "KfG" => half("K121", "P122").map(|west| Corridor { west, east: west }),
        // From the sidings beyond Pangyo. Those to Mungyeong leave after Bubal.
        "Kh" => match ends::gyeonggang(c) {
            Some([west, east]) => Some(Corridor { west, east }),
            None => Some(Corridor { west: half("K409", "K410")?, east: half("K417", "K418")? }),
        },
        _ => None,
    }
}
/// How far east the ITX-Cheongchun is on the way of the player: past Chuncheon,
/// where it has roads of its own (intercity_ends.rs).
/// On the Jungang Line it leaves the road of the player beyond Jungnang.
fn chuncheon(c: &Course) -> Option<f64> {
    let at = |code: &str| Some(c.stations.iter().find(|s| s.stop.code == code)?.d * c.dir);
    if c.line.code == "Kc" {
        return Some(at("K119")? + JUNGNANG_FORK);
    }
    matches!(c.line.code.as_str(), "Kf" | "KfG").then(|| ends::east(c).or_else(|| Some((at("P139")? + at("P140")?) / 2.))).flatten()
}

/// How far west the trains from Yongsan and from Seoul Station share the mains of the Jungang Line. They
/// come and go halfway to Ichon, out of sight of the platforms. The ITX-Cheongchun stands on the mains
/// there, and for how long is not published. The others come off the flyover (yongsan_traffic.rs), and
/// how those towards Seoul cross over to it is not known.
fn city(c: &Course) -> Option<f64> {
    let at = |code: &str| Some(c.stations.iter().find(|s| s.stop.code == code)?.d * c.dir);
    if c.line.code == "Kc" { Some((at("K110")? + at("K111")?) / 2.) } else { None }
}

/// How far from Suseo the roads of the GTX-A and of the high speed trains join. Until there each
/// has a pair and a tunnel of its own, 15 to 45 m apart (OSM 1106264478, 1106264479, 1262631295
/// and 1262631296, which end at 330060684 and 588474657).
pub(super) const SUSEO_JOIN: f64 = 4450.;
const SUSEO_CLEAR: f64 = 700.;
/// The tunnel the GTX-A shares with the high speed trains from Suseo. Those that call at Dongtan come
/// in to the platforms there (stations/dongtan.rs) and go on for as far as the rails reach. The others
/// keep 700 m away from it (a guess).
fn suseo(c: &Course) -> Option<Corridor> {
    let at = |name: &str| Some(c.stations.iter().find(|s| s.stop.name == name)?.d * c.dir);
    let (a, b) = (at("수서").filter(|_| c.line.code == "KoS")?, at("동탄")?);
    Some(Corridor { west: a.min(b) + SUSEO_JOIN, east: a.max(b) - SUSEO_CLEAR })
}

/// 용산 북쪽의 구내에서 경부 본선의 하행과 상행. 상행 열차는 줄기의 하행에서 잰 자리를 제 선로에서 본 것으로 옮겨 읽는다.
fn mains_north_of_yongsan(c: &Course, d: f64) -> Option<[f64; 2]> {
    seen(c, d, &mains_north_of_yongsan).or_else(|| yongsan_north_pairs(c, d).map(|pairs| pairs[1]))
}
/// 구로의 선로 번호. 본선의 하행이 10번, 상행이 9번이다.
const GURO_MAINS: [usize; 2] = [10, 9];
/// 구로 남쪽의 갈림에서 고가로 떠난 열차가 다시 나란해질 때까지 경부 본선의 하행과 상행. 완행의 고가는 본선에서 126 m까지
/// 멀어지고 24도까지 비껴가므로, 갈림의 단면(guro_junction.rs)이 60 m에서 버리는 자리까지 선로의 마디를 따라 적는다. 돌아오지 않는
/// 경인선에는 `guro_stretch`까지만 있고, 본선을 달리는 열차에는 없다.
fn guro_mains(c: &Course) -> Option<&[Main; 2]> {
    struct Found(Option<[Main; 2]>);
    if !c.line.shared || !c.line.code.starts_with("K1") {
        return None;
    }
    let find = || {
        let j = guro_bounds(c).filter(|j| !GURO_MAINS.contains(&(j.player as usize)))?;
        let plan = guro_junction_layout(c, &j);
        let road = |id: usize| {
            let nodes: Vec<_> = plan.roads.iter().find(|r| r.id == id as f64)?.nodes.iter().map(|q| [q.p.x, q.p.y, q.p.z]).collect();
            main_through(c, &nodes, guro_stretch(c, &j))
        };
        Some([road(GURO_MAINS[0])?, road(GURO_MAINS[1])?])
    };
    c.memo.peek(|| Found(find())).0.as_ref()
}
/// 그 표가 답하는 구간. 경인선은 본선을 떠나 돌아오지 않으므로, 두 본선이 모두 `main_through`가 재는 150 m 안에 있고 이 열차의
/// 1 m가 본선의 1.5 m를 넘지 않는 데까지만 읽는다. 거기서 본선은 107~127 m 옆이다. 구내의 끝은 마디의 끝과 겹쳐 한 줄도 못 읽을
/// 수 있으므로 조금 안쪽에서 시작하고, 그 앞은 갈림의 단면이 안다.
fn guro_stretch(c: &Course, j: &Junction) -> [f64; 2] {
    /// 구로에서 잰 거리. 중심선에서 셈해 고른 값.
    const GYEONGIN: [f64; 2] = [150., 410.];
    if c.line.code != "K1" {
        return [j.a, j.b];
    }
    let [near, far] = GYEONGIN.map(|t| j.start + t * c.dir);
    [js::min(near, far), js::max(near, far)]
}
/// 북쪽에서 남쪽으로 적은 땅 위의 점들 `nodes`를 지나는 본선을, 이 열차의 거리 `a`에서 `b`까지 이 열차에서 본 표로 옮긴다.
fn main_through(c: &Course, nodes: &[[f64; 3]], [a, b]: [f64; 2]) -> Option<Main> {
    const REACH: f64 = 150.;
    let n = ((b - a) / Main::STEP).ceil() as usize;
    // 북쪽 끝에서 재기 시작한다. 반대쪽 끝은 조금 지난다.
    let start = if c.dir > 0. { a } else { b - n as f64 * Main::STEP };
    // 마디마다 선로를 따라 남쪽으로 잰 거리.
    let mut run = vec![0.];
    for w in nodes.windows(2) {
        run.push(run[run.len() - 1] + js::hypot(&[w[1][0] - w[0][0], w[1][2] - w[0][2]]));
    }
    let meet = |d: f64| {
        let p = c.frame(d);
        let mut near: Option<[f64; 3]> = None;
        for (w, s) in nodes.windows(2).zip(run.windows(2)) {
            let [u, v] = [w[0], w[1]].map(|q| (q[0] - p.x) * p.dx + (q[2] - p.z) * p.dz);
            if u * v > 0. || u == v {
                continue;
            }
            let f = u / (u - v);
            let [x, y, z] = std::array::from_fn(|k| mix(w[0][k], w[1][k], f));
            let off = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d);
            if js::abs(off) < near.map_or(REACH, |q| js::abs(q[0])) {
                near = Some([off, mix(s[0], s[1], f) * c.dir, y]);
            }
        }
        near
    };
    let mut rows = (0..=n).map(|i| meet(start + i as f64 * Main::STEP)).collect::<Option<Vec<_>>>()?;
    if rows.windows(2).any(|w| w[1][1] <= w[0][1]) {
        return None;
    }
    // 두 끝 너머에서는 이 열차와 나란하므로 차 사이를 이 열차의 거리로 잰다.
    let ([x, s, y], [u, t, v]) = (rows[0], rows[n]);
    rows.insert(0, [x, s - Main::STEP, y]);
    rows.push([u, t + Main::STEP, v]);
    Some(Main::new(start - Main::STEP, [a, b], rows))
}
/// 서동탄 가지가 줄기를 떠난 뒤 이 열차가 달리는 경부 본선. 가지에서 40도쯤까지 비껴가므로 차 사이도 이 표로 잰다. 광명을 지나는
/// 열차는 여기에 없다.
fn past_byeongjeom<'a>(c: &'a Course, path: &Path) -> Option<&'a Main> {
    struct Found(Option<[Main; 2]>);
    if path.via_gm || c.line.code != "K1D" || !c.line.shared {
        return None;
    }
    let find = || {
        let [(down, there), (up, back)] = mains_past_byeongjeom(c)?;
        Some([main_through(c, &down, there)?, main_through(c, &up, back)?])
    };
    let mains = c.memo.peek(|| Found(find())).0.as_ref()?;
    Some(&mains[usize::from(path.forward * c.dir < 0.)])
}
/// 구로의 구내와 그 남쪽 갈림에서 경부 본선의 하행과 상행: 좌우 거리와 이 열차의 레일에서 잰 높이.
/// 갈림에서는 레일을 그리는 그 표(guro_junction.rs)를 5 m마다 읽어 둔다. 열차마다 칸마다 묻는 값이라 그때그때 셈하지 않는다.
fn mains_at_guro(c: &Course, d: f64) -> Option<[[f64; 2]; 2]> {
    const STEP: f64 = 5.;
    struct Fork(Vec<Option<[[f64; 2]; 2]>>);
    if !c.line.shared {
        return None;
    }
    if let Some(yard) = guro_layout(c, d) {
        return Some(GURO_MAINS.map(|i| [yard.positions[i], 0.]));
    }
    if let Some([down, up]) = guro_mains(c) {
        let at = |main: &Main| Some([main.axis(d)?, main.level(d)? - c.frame(d).y]);
        if let Some(mains) = at(down).zip(at(up)) {
            return Some(mains.into());
        }
    }
    let j = guro_bounds(c).filter(|j| d > j.a && d < j.b)?;
    // 경인선 상행의 맨 끝 5 m는 갈림의 한쪽 마디가 단면에 못 미친다. 145 m의 구내와
    // 150 m의 실선형이 모두 있는 구간에서만 같은 번호의 본선을 땅 위의 좌우 거리와 높이로 잇는다.
    if c.line.code == "K1" && c.dir < 0. {
        let [_, edge] = guro_stretch(c, &j);
        if d > edge && let (Some(yard), Some(roads)) = (guro_layout(c, j.b), guro_mains(c)) {
            let (a, b, here) = (c.frame(j.b), c.frame(edge), c.frame(d));
            let t = (j.b - d) / (j.b - edge);
            let join = |i: usize| {
                let x = a.onto(yard.positions[GURO_MAINS[i]] * c.layout_sign(j.b));
                let z = b.onto(roads[i].axis(edge)? * c.layout_sign(edge));
                let y = mix(a.y, roads[i].level(edge)?, t);
                Some([here.flat(mix(x, z, t)) * c.layout_sign(d), y - here.y])
            };
            return Some([join(0)?, join(1)?]);
        }
    }
    let rows = &c.memo.peek(|| {
        // 끝점은 갈림의 바깥이라, 조금 안쪽에서 읽는다.
        let at = |i: usize| js::min(js::max(j.a + i as f64 * STEP, j.a + 0.01), j.b - 0.01);
        let row = |i: usize| {
            let roads = guro_roads(c, at(i));
            // 본선을 달리는 열차의 제 선로는 그 표에 없다.
            let road = |id: usize| if j.player == id as f64 { Some([0.; 2]) } else { roads.iter().find(|r| r.0 == id as f64).map(|r| r.1) };
            Some([road(GURO_MAINS[0])?, road(GURO_MAINS[1])?])
        };
        // 구내와 맞닿은 끝에서는 마디가 단면에 못 미치기도 한다. 거기는 구내의 표가 안다.
        let end = j.start + 145. * c.dir;
        let yard = |i: usize| guro_layout(c, end).filter(|_| js::abs(at(i) - end) < 1.).map(|yard| GURO_MAINS.map(|id| [yard.positions[id], 0.]));
        Fork((0..=((j.b - j.a) / STEP).ceil() as usize).map(|i| row(i).or_else(|| yard(i))).collect())
    }).0;
    let u = (d - j.a) / STEP;
    let i = u as usize;
    let (p, q) = ((*rows.get(i)?)?, (*rows.get(i + 1)?)?);
    let f = u - i as f64;
    Some(std::array::from_fn(|k| std::array::from_fn(|n| p[k][n] + (q[k][n] - p[k][n]) * f)))
}

/// 금천구청 남쪽의 시흥연결선. 광명을 지나는 고속열차가 경부 본선을 떠나 고속선으로 드는 두 선로다(OSM 310013691과
/// 310013692, 굴은 167718880과 167714001). 레일은 셔틀의 기준 선형에서 옆 선로로 그려져 있으므로 자리와 높이도 거기서 읽는다.
#[derive(Clone, Copy, Debug)]
struct Branch {
    /// 하행과 상행의 `other_lines` 번호.
    roads: [usize; 2],
    /// 줄기의 거리로 잰 갈림과 굴의 어귀.
    ends: [[f64; 2]; 2],
}
/// 그려진 레일은 본선에서 벗어난 자리에서 시작한다. 열차는 그 앞의 이만큼에서 본선으로부터 옮겨 온다.
const BRANCH_EASE: f64 = 30.;
fn branch(trunk: &Course) -> Option<Branch> {
    /// 금천구청에서 갈림을 찾기 시작하는 자리와, 두 선로가 모두 본선에서 벗어나 있는 자리.
    const FROM: f64 = 300.;
    const APART: f64 = 600.;
    struct Found(Option<Branch>);
    if trunk.line.code != "K1S" || !reference(trunk) || is_limited(trunk) {
        return None;
    }
    let find = || {
        let at = trunk.stations.iter().find(|s| s.stop.code == "P144")?.d;
        let here = |(i, [a, z]): &(usize, [f64; 2])| line_code(trunk, *i) == Some("K1G") && *a < at + APART && *z > at + APART;
        let mut roads: Vec<_> = other_roads(trunk).filter(here).collect();
        // 상행은 하행의 서쪽 너머에 있어 완행의 하행에서 더 멀다.
        let off = |i: usize| js::abs(other_axis(trunk, i, at + APART));
        roads.sort_by(|p, q| off(p.0).total_cmp(&off(q.0)));
        let [(i, down), (j, up)] = roads[..] else { return None };
        Some(Branch { roads: [i, j], ends: [down, up].map(|[a, z]| [js::max(a, at + FROM), z]) })
    };
    trunk.memo.peek(|| Found(find())).0
}
/// 줄기의 배치에서 본 그 연결선의 좌우 거리와 줄기의 하행 레일에서 잰 높이. `road`는 하행이 0, 상행이 1이다.
/// 갈리기 전과 굴 안에서는 None이다.
fn on_branch(trunk: &Course, d: f64, road: usize) -> Option<[f64; 2]> {
    let link = branch(trunk)?;
    let (i, [from, to]) = (link.roads[road], link.ends[road]);
    if d < from - BRANCH_EASE || d > to {
        return None;
    }
    let there = |d: f64| [other_axis(trunk, i, d), rise(trunk, i, d)];
    if d >= from {
        return Some(there(d));
    }
    let main = |d: f64| open_roads(trunk, d).map_or_else(|| [[siding_at(trunk, d), 0.], [far_siding_at(trunk, d), trunk.beside(d)]][road], |r| r[2 + road]);
    let (own, end, first) = (main(d), main(from), there(from));
    let u = smoothstep(from - BRANCH_EASE, from, d);
    Some([0, 1].map(|k| own[k] + mix(0., first[k] - end[k], u)))
}
/// 이 열차가 따르는 1호선의 줄기에서, 광명으로 가는 고속열차가 이미 본선을 떠난 자리인가. 줄기와 거기서의 거리를 준다.
/// 셔틀에서는 두 선로가 제 선로라 따로 다룬다.
fn past_branch(c: &Course, d: f64, road: usize) -> Option<(&Course, f64)> {
    if !matches!(c.line.code.as_str(), "K1S" | "K1D") {
        return None;
    }
    let own = || c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    let (trunk, at) = under(c, d).unwrap_or_else(own);
    (at >= branch(trunk)?.ends[road][0] - BRANCH_EASE).then_some((trunk, at))
}
/// 그 연결선을 이 열차에서 본 좌우 거리.
fn branch_axis(c: &Course, d: f64, road: usize) -> Option<f64> {
    let on = |trunk: &Course, at: f64| on_branch(trunk, at, road).map(|[x, _]| [x]);
    let view = seen(c, d, &|map, at| seen(map, at, &on).or_else(|| on(map, at)));
    view.or_else(|| on(c, d)).map(|[x]| x)
}
/// 이 열차가 스스로 경부 본선을 달리는가. 같은 방향의 간선열차는 그때 제 선로 위에 있으므로 그리지 않는다. `is_limited`는
/// 구로에서 떠나는 완행처럼 줄기의 완행 선로를 달리는 열차에서도 참이라, 금천구청에서 어느 선로에 있는지 본다.
pub(crate) fn rides_the_mains(c: &Course) -> bool {
    struct Rides(bool);
    if !is_limited(c) {
        return false;
    }
    let find = || c.stations.iter().find(|s| s.stop.code == "P144").is_some_and(|s| facing_main(c, s.d).is_some());
    c.memo.peek(|| Rides(find())).0
}
/// 1호선이 장항선을 따라 떠나는 천안의 목보다 남쪽인가. 경부선, 호남선, 전라선의 열차는 거기서 동쪽의 제 승강장으로 간다.
/// 완행의 두 선로 사이에 있는 것은 장항선의 선로다(OSM 624255510과 624255509).
fn leaves_at_cheonan(c: &Course, path: &Path, d: f64) -> bool {
    /// 안쪽 선로가 갈라지는 목은 정차 지점에서 560 m 북쪽이다.
    const THROAT: f64 = 600.;
    let Some(cheonan) = c.stations.iter().find(|s| s.stop.code == "P169") else { return false };
    (d - cheonan.d) * c.dir > -THROAT && !to_janghang(c, path)
}
/// 장항선이 아닌 열차가 두정의 남쪽부터 달리는 경부 본선.
fn gyeongbu_main<'a>(c: &'a Course, path: &Path) -> Option<&'a Main> {
    if path.via_gm || to_janghang(c, path) {
        return None;
    }
    Some(&mains(c)?[usize::from(path.forward * c.dir < 0.)])
}
/// 천안보다 남쪽의 1호선 역에 서는 열차인가. 장항선의 열차는 모두 아산과 온양온천에 선다.
pub fn to_janghang(c: &Course, path: &Path) -> bool {
    let Some(cheonan) = c.stations.iter().find(|s| s.stop.code == "P169") else { return false };
    path.calls.iter().any(|q| (q.at - cheonan.d) * c.dir > 1000.)
}
/// 장항선의 열차가 두정에서 건넘선에 든 뒤 달리는 완행의 선로. 하행은 경부1선에서 완행의 하행으로(OSM 624334374), 상행은 완행의
/// 상행에서 경부1선으로(932866835) 옮긴다. 그 남쪽에서 경부1선은 완행이 고가로 넘는 동안에도 장항선에 이어지지 않고, 지도에서 꺾어
/// 되돌아가지 않고 천안의 안쪽 두 선로로 가는 길은 완행의 선로뿐이다. 하행은 두정의 대피선을 거치는 길도 있어, 곧장 옮기는 이
/// 건넘선을 고른 것은 추정이다. 건넘선의 북쪽과 두정이 가장 가까운 역이 아닌 곳에서는 None이다.
fn on_the_locals(c: &Course, d: f64, down: bool) -> Option<f64> {
    /// 하행과 상행의 `crossovers` 번호와, 두정에서 하행으로 잰 그 가운데.
    const LINKS: [(usize, f64); 2] = [(1, -846.), (2, -593.)];
    if let Some([x]) = seen(c, d, &|map, at| on_the_locals(map, at, down).map(|x| [x])) {
        return Some(x);
    }
    let st = c.nearest(d);
    if c.line.code != "K1S" || !reference(c) || st.stop.code != "P168" {
        return None;
    }
    let road = usize::from(!down);
    let (link, middle) = LINKS[road];
    crossovers(c, d)[link].or_else(|| (d - st.d > middle).then(|| trunk_pair(c, d)[road][0]))
}

/// 서울역 6번으로 이어지는 경부 상행 본선. seoul-yards.bin의 0.1 m 마디다.
/// l1::BESIDE_BAY[0]의 마지막 두 칸으로 직진한다. z 1794.4의 서쪽 갈래는
/// 7번과 섬이 없는 선로로 가며, 그 동쪽의 X자는 지상 전철 2번으로 드는 길이다.
#[rustfmt::skip]
const SEOUL_UP: [[f64; 2]; 52] = [
    [-607.3, 1885.5], [-607.6, 1870.1], [-607.8, 1854.7], [-608.1, 1839.3],
    [-608.3, 1824.3], [-608.5, 1809.3], [-608.7, 1794.4], [-608.8, 1780.2],
    [-608.9, 1766.1], [-609.1, 1751.9], [-609.5, 1738.9], [-609.9, 1725.9],
    [-610.4, 1712.9], [-611.6, 1698.0], [-612.8, 1683.1], [-614.0, 1668.2],
    [-615.2, 1653.4], [-616.4, 1635.6], [-617.5, 1617.9], [-618.6, 1600.1],
    [-619.2, 1582.9], [-619.7, 1565.7], [-619.9, 1548.4], [-620.0, 1531.0],
    [-620.2, 1513.6], [-620.2, 1496.2], [-620.3, 1478.8], [-620.4, 1461.4],
    [-620.4, 1444.0], [-620.5, 1426.6], [-620.6, 1409.2], [-620.6, 1391.8],
    [-620.7, 1374.3], [-620.7, 1356.9], [-621.0, 1339.2], [-621.2, 1321.5],
    [-621.5, 1303.8], [-621.7, 1286.0], [-622.0, 1268.3], [-622.2, 1250.6],
    [-622.4, 1232.9], [-622.7, 1215.2], [-622.9, 1197.4], [-623.2, 1179.7],
    [-623.4, 1162.0], [-623.7, 1144.3], [-623.9, 1126.5], [-624.2, 1108.8],
    [-624.4, 1091.1], [-624.4, 1076.6], [-624.3, 1062.1], [-624.3, 1047.6],
];

/// 6번 표시는 추정이다. 원표에는 서울역의 승강장 번호가 없다.
/// 전철의 2번 정차점과 간선 시각표는 그대로 두고 6번의 별도 선로 마디에 편성 중심을 놓는다.
struct SeoulSix {
    rail: Main,
    join: f64,
    first_scale: f64,
    bay: f64,
    distance: f64,
}

impl SeoulSix {
    fn new(c: &Course, bay: f64) -> Option<Self> {
        use crate::seoul::map::l1::{north_end, north_end_level};
        use crate::scene::wayside::cross_section;
        let ([x, z], [dx, dz], _) = north_end(c)?;
        // 기존 줄기가 직접 그리는 마지막 단면. 두 표를 이어 보이게 하는 별도 선로를 만들지 않는다.
        let at = |[x, z]: [f64; 2]| cross_section(c, x, z, bay + (z - c.frame(bay).z) * c.dir).0;
        let (mut outside, mut inside) = (at(SEOUL_UP[2]), at(SEOUL_UP[0]));
        if open_roads(c, outside).is_some() || open_roads(c, inside).is_none() {
            return None;
        }
        for _ in 0..32 {
            let d = (outside + inside) / 2.;
            if open_roads(c, d).is_some() { inside = d } else { outside = d }
        }
        let join = inside;
        let [off, level] = open_roads(c, join)?[3];
        let p = c.place(join, off * c.layout_sign(join), level);
        // 남영 쪽 첫 토막은 sidetrack_support와 같이 줄기의 축에 물린다.
        let mut pts = vec![[p.x, p.z]];
        pts.extend(SEOUL_UP.into_iter().filter(|r| r[1] < p.z));
        let mut runs = vec![0.];
        for w in pts.windows(2) {
            runs.push(*runs.last()? + js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]]));
        }
        // mainline_islands::SEOUL의 6번 섬은 z 1049.9~1623.6. 2번 정차점에서 가장
        // 가까운 마디(1444.0)에서는 KTX 뒤 동력차가 벗어난다. 다음 마디에서 꼬리까지 3 m 남는다.
        let distance = runs[pts.iter().position(|&p| p == [-620.5, 1426.6])?];
        let mut rows = vec![[off, 0., p.y]];
        for t in js::through(Main::STEP, js::abs(at(*pts.last()?) - join), Main::STEP) {
            let d = join - t * c.dir;
            let f = c.frame(d);
            let along = |[u, v]: [f64; 2]| (u - f.x) * f.dx + (v - f.z) * f.dz;
            // 지도의 선분과 해당 단면의 교점. 거리는 전철의 곡선이 아닌 간선의 선분을 따라 잰다.
            let Some(i) = pts.windows(2).position(|w| along(w[0]) * along(w[1]) <= 0.) else { break };
            let (a, b) = (pts[i], pts[i + 1]);
            let k = along(a) / (along(a) - along(b));
            let (u, v) = (mix(a[0], b[0], k), mix(a[1], b[1], k));
            let side = f.flat((v - f.z) * f.dx - (u - f.x) * f.dz) * c.layout_sign(d);
            let s = mix(runs[i], runs[i + 1], k);
            let y = north_end_level(c, (u - x) * dx + (v - z) * dz)?;
            rows.push([side, -s * c.dir, y]);
        }
        let far = join - (rows.len() - 1) as f64 * Main::STEP * c.dir;
        if js::abs(rows.last()?[1]) < distance + IntercityKind::Ktx.lengths().iter().sum::<f64>() / 2. {
            return None;
        }
        let first_scale = js::abs(rows[1][1]) / Main::STEP;
        if c.dir > 0. {
            rows.reverse();
        }
        let ends = [join.min(far), join.max(far)];
        Some(Self { rail: Main::new(ends[0], ends, rows), join, first_scale, bay, distance })
    }
    /// 편성 중심과 대차가 경계의 양쪽에 있을 때는 경부 본선에서 달리는 몫만
    /// 원래 줄기의 길이로 잰다. Main::along의 첫 토막 비율을 줄기 끝까지 늘이지 않는다.
    fn along(&self, c: &Course, d: f64, run: f64) -> Option<f64> {
        if (d - self.join) * c.dir >= 0. {
            let remaining = d + run - self.join;
            if remaining * c.dir >= 0. {
                return None;
            }
            return self.rail.along(self.join, remaining);
        }
        let q = self.rail.along(d, run)?;
        Some(if (q - self.join) * c.dir > 0. { self.join + (q - self.join) * self.first_scale } else { q })
    }
    fn centre(&self, c: &Course, at: f64) -> Option<f64> {
        let progress = (at - self.join) / (self.bay - self.join);
        // 종착 뒤 공통 계산의 여분 시간에도 끝을 지나 전철 선로로 돌아오지 않는다.
        if progress < 0. { return None }
        // 두 정차점까지의 실거리 차만 주행 거리에 반영한다. 진입과 정차에서 거리 보정의
        // 기울기는 영이다. 칸 간격과 레일 좌표는 늘 간선 자체의 호길이로 읽는다.
        let run = js::abs(self.bay - self.join);
        let s = run * progress.min(1.) + (self.distance - run) * smoothstep(0., 1., progress);
        self.rail.along(self.join, -c.dir * s)
    }
}

fn seoul_six<'a>(c: &'a Course, path: &Path) -> Option<&'a SeoulSix> {
    use crate::seoul::map::l1::seoul_bay;
    if c.line.code != "K1S" || path.forward * c.dir >= 0.
        || !matches!((path.kind, path.number), (IntercityKind::Mugunghwa, "1172") | (IntercityKind::Ktx, "136" | "144"))
    {
        return None;
    }
    let bay = seoul_bay(c)?.d;
    let last = path.calls.last()?;
    if last.pass || last.at != bay {
        return None;
    }
    struct Found(Option<SeoulSix>);
    c.memo.peek(|| Found(SeoulSix::new(c, bay))).0.as_ref()
}

/// The lateral positions of the roads intercity trains run on.
#[derive(Clone, Copy, Debug)]
pub struct Roads {
    jungang: Option<Corridor>,
    chuncheon: Option<f64>,
    city: Option<f64>,
    suseo: Option<Corridor>,
    /// Where Dongtan is on that way.
    dongtan: Option<f64>,
    /// Between the mains and platforms 7 and 8 of Cheongnyangni, west of the corridor.
    yard: Option<Yard>,
    /// 다른 선로에 이보다 가까운 선로에는 열차를 그리지 않는다. 시험은 이 값을 없애, 가까워서 숨긴 곳과 선로를 모르는 곳을 가른다.
    room: f64,
}
impl Roads {
    pub fn new(c: &Course) -> Self {
        Self { jungang: jungang(c), chuncheon: chuncheon(c), city: city(c), suseo: suseo(c), dongtan: suseo(c).map(|road| (road.east + SUSEO_CLEAR) * c.dir), yard: Yard::new(c), room: 3.6 }
    }
    /// Whether a train calls at the high speed platforms of Dongtan.
    pub fn calls_at_dongtan(&self, path: &Path) -> bool {
        self.dongtan.is_some_and(|d| path.calls.iter().any(|q| !q.pass && (q.at - d).abs() < 1.))
    }
    /// The part of the shared tunnel on which a train is seen.
    fn tunnel(&self, path: &Path) -> Option<Corridor> {
        let more = if self.calls_at_dongtan(path) { SUSEO_CLEAR + ends::PAST } else { 0. };
        self.suseo.map(|road| Corridor { east: road.east + more, ..road })
    }
    /// How far west a train runs that goes on from Cheongnyangni towards Yongsan.
    fn city_of(&self, c: &Course, path: &Path) -> Option<f64> {
        self.city.filter(|west| path.calls.iter().any(|q| q.at * c.dir < *west))
    }
    /// Whether it leaves the mains for a platform road at Cheongnyangni and returns to them.
    pub fn loops(&self, c: &Course, path: &Path) -> bool {
        path.beside && self.city_of(c, path).is_some()
    }
    /// From where to where along the player's way a train shares the mains.
    pub fn corridor(&self, c: &Course, path: &Path) -> Option<(f64, f64)> {
        if rides_the_mains(c) {
            return self.beside_locals(c, path);
        }
        let road = self.jungang.or(self.tunnel(path))?;
        let east = if path.kind == IntercityKind::Cheongchun { self.chuncheon? } else { road.east };
        let (a, b) = (self.city_of(c, path).unwrap_or(road.west) * c.dir, east * c.dir);
        // The sidings beyond a terminus are not part of the course, whose rails go on there.
        Some((js::max(-ends::PAST, js::min(a, b)), js::min(c.length + ends::PAST, js::max(a, b))))
    }
    /// 서울 급행이 달리는 경부 본선에서 신호가 같은 방향의 간선열차를 맡는 구간. 남쪽 끝은 급행이 완행의 선로로 옮기는 수원이고,
    /// 광명의 열차는 연결선에서 들고 난다. 용산과 서울역의 구내에서는 저마다 제 승강장으로 가므로 그 앞에서 손을 뗀다.
    fn beside_locals(&self, c: &Course, path: &Path) -> Option<(f64, f64)> {
        /// 종착역 구내, 수원 남쪽에서 미리 세는 거리, 연결선에서 미리 세는 거리. 모두 추정.
        const YARD: f64 = 600.;
        const SOUTH: f64 = 1500.;
        const LINK: f64 = 3000.;
        /// 금천구청에서 연결선의 어귀까지와, 갈린 뒤 KTX의 꼬리가 본선을 벗어나는 데 드는 거리.
        const MOUTH: f64 = 844.;
        const TAIL: f64 = 200.;
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
        let (first, last) = (path.calls.first()?.at, path.calls.last()?.at);
        let (from, to) = if c.dir < 0. {
            let from = if path.via_gm { self.join(c, path)? - LINK } else { at("P155")? - SOUTH };
            (from, js::min(last, c.stations.last()?.d) - YARD)
        } else {
            let leaves = |st: f64| js::upto(st, st + MOUTH, 1.).find(|d| !self.fouls(c, path, *d)).unwrap_or(st + MOUTH) + TAIL;
            (js::max(first, c.stations.first()?.d) + YARD, if path.via_gm { leaves(at("P144")?) } else { at("P155")? })
        };
        Some((from, js::max(from, to)))
    }
    /// 이 열차가 `d`에서 플레이어와 한 선로를 달리는가.
    pub fn on_own_road(&self, c: &Course, path: &Path, d: f64) -> bool {
        // 신호(drive/guests.rs)는 용산에 서는 열차도 본선에 있는 것으로 센다. 비켜 있는 자리는 `at_berth`가 안다.
        let on_main = || self.fouls(c, &Path { berth: None, ..path.clone() }, d);
        if rides_the_mains(c) { on_main() } else { self.axis(c, path, d).is_some_and(|x| x.abs() < ABREAST) }
    }
    /// 서울 급행이 달리는 본선에서 용산의 승강장 선로로 비켜 있는 자리인가.
    pub fn at_berth(&self, c: &Course, path: &Path, d: f64) -> bool {
        path.berth.is_some() && self.on_own_road(c, path, d) && !self.fouls(c, path, d)
    }
    /// 앞뒤로 겹치는 두 열차가 서로 다른 선로에 있어 나란히 지날 수 있는가. 용산의 승강장에 서는 열차가 있을 때만 옆 자리를 본다.
    /// 열차마다 가운데의 자리와 길이의 반이다.
    fn abreast(&self, c: &Course, one: (&Path, f64, f64), two: (&Path, f64, f64)) -> bool {
        const STEP: f64 = 10.;
        if one.0.berth.or(two.0.berth).is_none() {
            return false;
        }
        let rides = rides_the_mains(c);
        let x = |path: &Path, d: f64| if rides && path.forward > 0. { self.same_road(c, path, d) } else { self.axis(c, path, d) };
        let apart = |d: f64| x(one.0, d).zip(x(two.0, d)).is_some_and(|(a, b)| js::abs(a - b) >= ABREAST);
        let from = js::max(one.1 - one.2, two.1 - two.2) - STEP;
        let to = js::min(one.1 + one.2, two.1 + two.2) + STEP;
        js::upto(from, to, STEP).chain([to]).all(apart)
    }
    /// Whether a train at `x` runs in the tunnel beside the player's bore, which is not drawn.
    /// The metro trains are left out there too (traffic.rs).
    pub fn walled_off(&self, c: &Course, d: f64, x: f64) -> bool {
        x.abs() > 1. && (bore_form(c, d) == Some(BoreForm::Ring) && is_tube(c, d) || walled_mains(c, d))
    }
    /// `intercityAxis`: `None` where no separate road is modelled.
    pub fn axis(&self, c: &Course, path: &Path, d: f64) -> Option<f64> {
        self.road(c, path, d, false)
    }
    /// 서울 급행과 같은 방향의 열차가 달리는 본선. 급행이 바로 그 선로에 있는 곳에서는 0이다. 둘이 겹치지 않는지는 `keep_apart`가
    /// 본다.
    fn same_road(&self, c: &Course, path: &Path, d: f64) -> Option<f64> {
        /// 수원 북쪽에서 급행이 본선을 떠나는 건넘선보다 앞이다. 거기까지는 급행의 선로가 곧 본선이다.
        const LEAVES: f64 = -760.;
        let link = || path.via_gm && past_branch(c, d, usize::from(path.forward * c.dir < 0.)).is_some();
        let north = || c.stations.iter().find(|s| s.stop.code == "P155").is_some_and(|s| (d - s.d) * c.dir < LEAVES);
        let own = || ((0. ..=c.length).contains(&d) && !c.tunnel(d) && north() && !link()).then_some(0.);
        self.road(c, path, d, true).or_else(own)
    }
    /// `own`이면 플레이어의 선로와 겹치는 본선도 준다.
    fn road(&self, c: &Course, path: &Path, d: f64, own: bool) -> Option<f64> {
        let down = path.forward * c.dir > 0.;
        let one = c.line.code.starts_with("K1");
        let clear = |x: f64, distance: f64| (distance >= self.room).then_some(x);
        // The other direction of a Seoul express has the main itself.
        let limited = one && is_limited(c);
        let across = |x: f64, gap: f64| if limited { f64::INFINITY } else { (x - gap).abs() };
        let mine = |x: f64| if own { f64::INFINITY } else { x.abs() };
        // 두 선로가 땅에서 떨어진 거리. 배치의 간격은 역 모형에 맞춘 값이라 레일과 열차가 놓이는 자리보다 좁은 곳이 있다.
        // 신도림 둘레의 두 본선은 배치에서 3.5 m, 땅에서 3.8~4.0 m다.
        let ground = |x: f64, other: f64| {
            let (p, sign) = (c.frame(d), c.layout_sign(d));
            js::abs(p.onto(x * sign) - p.onto(other * sign))
        };
        if path.kind == IntercityKind::Cheongchun && c.line.code != "Kc" {
            // The Gyeongchun line has two tracks for all trains. They take the
            // platform road where they call and the through road elsewhere.
            let station = c.nearest(d);
            let calls = path.calls.iter().any(|q| !q.pass && (q.at - station.d).abs() < 1.);
            let aside = !calls && matches!(station.siding.as_deref(), Some("through" | "outer"));
            let x = if aside { siding_at(c, d) } else { 0. };
            let at = d * c.dir;
            let back = path.forward < 0.;
            let within = self.jungang.is_some_and(|road| at >= road.west) && self.chuncheon.is_some_and(|east| at <= east);
            let main = if back { gap_at(c, d) - x } else { x };
            return within.then(|| ends::axis(c, d, down, main).unwrap_or(main));
        }
        if let Some(road) = self.tunnel(path) {
            // Two tracks for all trains. At the stations these keep to the straight road in the middle.
            let at = d * c.dir;
            let within = at >= road.west && at <= road.east;
            return within.then(|| if path.forward < 0. { far_siding_at(c, d) } else { siding_at(c, d) });
        }
        // 용산에 서는 열차는 제 승강장의 선로로 비킨다. 이웃한 저상 선로는 3.5 m까지 붙고 분기에서는 만나므로, 플레이어의 두
        // 선로와만 견준다.
        if let Some(x) = path.berth.and_then(|number| yongsan_berth(c, d, number)) {
            return clear(x, mine(x).min(across(x, gap_at(c, d))));
        }
        if let Some(han) = han_layout(c, d) {
            // North of the hall the rails lie as surveyed (yongsan_north_yard.rs).
            let mains = mains_north_of_yongsan(c, d).unwrap_or([han.positions[4], han.positions[5]]);
            let x = mains[usize::from(!down)];
            let pair = if own { f64::INFINITY } else { (mains[0] - mains[1]).abs() };
            return clear(x, mine(x).min(across(x, han.gap)).min(pair));
        }
        let station = c.nearest(d);
        let code = station.stop.code.as_str();
        if code == "139" && one && (d - station.d).abs() < 475. {
            let x = yeongdeungpo_axis(c, station, d, down);
            return clear(x, mine(x).min(across(x, gap_at(c, d))));
        }
        if c.line.code == "K1G" && station.stop.name == "광명" {
            if !path.via_gm {
                return None;
            }
            let road = match (path.stop_gm, down) {
                (true, true) => 2,
                (true, false) => 5,
                (false, true) => 3,
                (false, false) => 4,
            };
            // Through the hall and on along the same roads into the tunnels, as
            // far as the shuttle takes over the rails.
            return gwangmyeong_yard::offset(c, road, d).filter(|x| js::min(x.abs(), (x - gap_at(c, d)).abs()) > self.room);
        }
        let siding = station.siding.as_deref();
        if let Some(road) = self.jungang {
            let at = d * c.dir;
            let (yard, city) = (self.yard_of(c, path), self.city_of(c, path));
            if at < road.west && city.is_none() && let Some(yard) = yard {
                let main = if path.forward > 0. { 0. } else { gap_at(c, d) };
                if !path.beside {
                    return yard.axis(c, d, down, main);
                }
                return if at >= yard.beside_from(down) { yard.beside(c, d, down, main) } else { None };
            }
            if at > road.east && c.line.code.starts_with("Kf") {
                return None;
            }
            let east = self.chuncheon.filter(|_| path.kind == IntercityKind::Cheongchun).unwrap_or(road.east);
            if at >= city.unwrap_or(road.west) && at <= east {
                // The two through roads continue across the points. Running out
                // of siding is not the end of the physical route.
                // At Bubal the platforms for these trains are on the outer roads.
                let refuge = matches!(siding, Some("through" | "outer")) || code == "K418";
                let main = match (path.forward > 0., refuge) {
                    (true, true) => siding_at(c, d),
                    (true, false) => 0.,
                    (false, true) => far_siding_at(c, d),
                    (false, false) => gap_at(c, d),
                };
                let main = match yard.filter(|_| path.beside) {
                    Some(yard) => yard.beside(c, d, down, main)?,
                    None => main,
                };
                return Some(ends::axis(c, d, down, main).unwrap_or(main));
            }
            // Its sidings beyond that are none of their roads.
            if c.line.code == "Kc" {
                return None;
            }
        }
        // 서동탄 가지가 줄기를 떠난 뒤에도 본선의 레일은 옆에 남는다. 가지의 상행은 굴로 그 밑을 지나므로 `tunnel`보다 먼저 보고,
        // 위아래로 엇갈리는 곳에서는 부딪치지 않는다. 가지의 대피선은 이들의 선로가 아니다.
        if one && on_spur(c, d) {
            let main = past_byeongjeom(c, path)?;
            let (x, y) = (main.axis(d)?, self.level(c, path, d));
            let apart = |other: f64, level: f64| if js::abs(level - y) > 4.5 { f64::INFINITY } else { js::abs(x - other) };
            return clear(x, js::min(apart(0., 0.), apart(gap_at(c, d), c.beside(d))));
        }
        // 지상 전철 2번의 북쪽은 전철에만 헛선로(터널)다. 지상 6번은 그 서쪽으로 계속된다.
        if let Some(x) = seoul_six(c, path).and_then(|six| six.rail.axis(d)) {
            return clear(x, if own { f64::INFINITY } else { ground(x, 0.) });
        }
        if c.tunnel(d) {
            return None;
        }
        // 광명을 지나는 고속열차는 금천구청 남쪽에서 연결선으로 들고, 굴의 어귀를 지나서는 보이지 않는다.
        if path.via_gm && past_branch(c, d, usize::from(!down)).is_some() {
            let x = branch_axis(c, d, usize::from(!down))?;
            return clear(x, js::min(mine(x), across(x, gap_at(c, d)))).filter(|_| own || path.forward < 0. || !rides_the_mains(c));
        }
        // 장항선의 열차는 두정의 건넘선부터 천안의 목까지 완행과 한 선로를 달린다. 완행의 두 선로에는 전철이 다니므로 거기서는 언제나
        // 숨긴다. 그 남쪽은 아래의 옆 선로가 이어받는다.
        if one && code == "P168" && to_janghang(c, path) && let Some(x) = on_the_locals(c, d, down) {
            return clear(x, trunk_pair(c, d).iter().fold(js::abs(x), |near, road| js::min(near, js::abs(x - road[0]))));
        }
        // 두정 남쪽에서 줄기가 그리던 본선이 끝나면 지도의 본선을 따라 천안의 동쪽 승강장으로 간다. 완행은 고가로 그 위를 넘는다.
        if one && let Some(x) = gyeongbu_main(c, path).and_then(|main| main.axis(d)) {
            let apart = js::abs(self.level(c, path, d)) > 4.5;
            return clear(x, if apart { f64::INFINITY } else { mine(x) }).filter(|_| own || path.forward < 0. || !rides_the_mains(c));
        }
        if one && leaves_at_cheonan(c, path, d) {
            return None;
        }
        if code == "P155" && one {
            // Where a train follows the trunk the mains are those of the trunk, seen from its own road.
            if under(c, d).is_some() {
                let mains = |trunk: &Course, at: f64| {
                    let main = |down: bool| suwon_main(trunk, trunk.nearest(at), at, down);
                    Some([main(true)?, main(false)?])
                };
                let x = seen(c, d, &|map, at| seen(map, at, &mains).or_else(|| mains(map, at)))?[usize::from(!down)];
                return clear(x, mine(x));
            }
            return suwon_main(c, station, d, down);
        }
        // Beside the local roads the trunk draws the mains themselves.
        if let Some(mains) = open_roads(c, d).filter(|_| one && c.line.shared) {
            let south = code.strip_prefix('P').and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n > 144);
            let [x, y] = mains[if down { 2 } else { 3 }];
            // 대방 북쪽의 지하도에서는 본선이 완행의 7 m 밑을 지나므로 부딪치지 않는다. 신길에서는 옆 승강장의 옮김이 급행이 달리는
            // 두 본선의 배치를 좁힌다.
            let apart = |other: f64, level: f64| {
                if js::abs(level - y) > 4.5 {
                    f64::INFINITY
                } else if limited {
                    ground(x, other)
                } else {
                    js::abs(x - other)
                }
            };
            let mate = if limited { f64::INFINITY } else { apart(gap_at(c, d), c.beside(d)) };
            return clear(x, js::min(if own { f64::INFINITY } else { apart(0., 0.) }, mate)).filter(|_| !(path.via_gm && south));
        }
        // 구로의 구내와 갈림에서는 거기서 레일을 그리는 표가 본선의 자리를 안다. 완행의 고가 밑을 지나는 곳에서는 부딪치지 않는다.
        if let Some(mains) = mains_at_guro(c, d).filter(|_| one) {
            let [x, y] = mains[usize::from(!down)];
            let apart = |other: f64, level: f64| if js::abs(level - y) > 4.5 { f64::INFINITY } else { ground(x, other) };
            let mate = if limited { f64::INFINITY } else { apart(gap_at(c, d), c.beside(d)) };
            return clear(x, js::min(if own { f64::INFINITY } else { apart(0., 0.) }, mate));
        }
        // The Seoul express is on the mains itself, and the roads beside it are the local ones. The trains
        // the same way are on its own road.
        if let Some(x) = facing_main(c, d).filter(|_| one && c.line.shared) {
            let south = code.strip_prefix('P').and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n > 144);
            let x = if own { 0. } else { x };
            return clear(x, mine(x)).filter(|_| (own || path.forward < 0.) && !(path.via_gm && south));
        }
        // Where one trunk hands over to the next, the roads beside the express are those of its own course.
        if limited && under(c, d).is_none() && [-40., 40.].iter().any(|o| facing_main(c, d + o).is_some()) {
            let x = if own { 0. } else { gap_at(c, d) };
            return clear(x, mine(x)).filter(|_| own || path.forward < 0.);
        }
        // 용산 북쪽의 구내에서 역의 표(`han_layout`)는 650 m 앞까지, 줄기의 표(`open_roads`)는 1100 m 앞까지만 답한다. 그 사이의 본선은
        // 구내의 표가 안다. 없으면 용산에 서지 않는 열차가 거기서 사라진다.
        if one && yongsan_north_roads(c, d).is_some() && let Some(mains) = mains_north_of_yongsan(c, d) {
            let x = mains[usize::from(!down)];
            return clear(x, mine(x).min(across(x, gap_at(c, d))));
        }
        // 탕정(P173, PTTP)은 장항선 본선 두 가닥을 전철과 함께 쓴다.
        // 아산·배방의 대피선을 연장하지 않는다. 아래의 선로 간격 검사도 그대로 거친다.
        let tangjeong = code == "P173" && c.line.code == "K1S" && siding.is_none()
            && !path.via_gm && to_janghang(c, path)
            && path.calls.windows(2).any(|w| (w[0].at - station.d) * path.forward < 0. && (w[1].at - station.d) * path.forward > 0.);
        if !tangjeong {
            siding?;
        }
        if one {
            // Never continue a southbound train onto the Incheon or Seodongtan spur.
            let number = code.strip_prefix('P').filter(|n| n.len() == 3).and_then(|n| n.parse::<u32>().ok());
            let number = number.filter(|n| (142..=179).contains(n))?;
            if path.via_gm && number > 144 {
                return None;
            }
            // The Gunpo outer road and Dangjeong inner road switch sides at the
            // midpoint. No continuous third track is modelled through this throat.
            let next = if d > station.d { Some(station.index + 1) } else { station.index.checked_sub(1) };
            if let Some(next) = next.and_then(|i| c.stations.get(i))
                && next.parallel
                && (siding == Some("flank") || next.siding.as_deref() == Some("flank"))
                && (d - (station.d + next.d) / 2.).abs() < 220.
            {
                return None;
            }
        }
        // The inner road of the trains back is not always the mirror image of the one out.
        let (x, far, gap) = if tangjeong {
            let gap = gap_at(c, d);
            (0., gap, gap)
        } else {
            (siding_at(c, d), far_siding_at(c, d), gap_at(c, d))
        };
        let (own, other) = if path.forward > 0. { (x, far) } else { (far, x) };
        (js::min_of([own.abs(), (gap - own).abs(), (own - other).abs()]) >= self.room).then_some(own)
    }

    /// The way through Cheongnyangni, for a train that calls there.
    fn yard_of(&self, c: &Course, path: &Path) -> Option<Yard> {
        self.yard.filter(|yard| path.kind != IntercityKind::Cheongchun && path.calls.iter().any(|q| !q.pass && yard.at_stop(c, q.at)))
    }
    /// Which side the platform is on, 1 for the right of the formation. The
    /// low islands at Yeongdeungpo, Gwangmyeong, Suwon and further south lie
    /// outside the two main roads, so it is the side away from the other one.
    pub(crate) fn platform_side(&self, c: &Course, path: &Path, at: f64) -> Option<f64> {
        if let Some(side) = self.jungang.and_then(|_| ends::platform_side(c, at, path.forward * c.dir > 0.)) {
            return Some(side);
        }
        if let Some(d) = self.dongtan {
            // The platforms there lie outside the two roads, on the left of the trains on either.
            return ((at - d).abs() < 1. && self.calls_at_dongtan(path)).then(|| -c.layout_sign(at));
        }
        if path.kind == IntercityKind::Cheongchun {
            // Both platforms of a station look alike from a train on their track.
            return Some(js::sign(c.door_side(&c.nearest(at).track)));
        }
        if self.yard_of(c, path).is_some_and(|yard| yard.at_stop(c, at)) {
            if path.beside {
                // The platform lies between its road and the main, on the right of the trains on either.
                return Some(1.);
            }
            // The island lies between the two roads, on the left of the trains on either.
            return Some(-1.);
        }
        // 용산의 섬은 7·8번, 9·10번, 12·13번 사이에 있다.
        if let Some(number) = path.berth.filter(|number| yongsan_berth(c, at, *number).is_some()) {
            let west = if matches!(number, 7 | 9 | 12) { 1. } else { -1. };
            return Some(west * c.dir * c.layout_sign(at) * path.forward);
        }
        let station = c.nearest(at);
        if station.stop.code == "139" && c.line.code.starts_with("K1") {
            // The islands lie between platforms 6 and 7 and between 8 and 9.
            let own = self.axis(c, path, at)?;
            let all = yeongdeungpo_layout(c, station, at);
            let i = (5..9).find(|i| (all[*i] - own).abs() < 0.1)?;
            let mate = all[if i % 2 == 1 { i + 1 } else { i - 1 }];
            return Some(js::sign(mate - own) * c.layout_sign(at) * path.forward);
        }
        // 천안의 낮은 섬은 두 본선의 안쪽에 있다.
        if let Some(own) = gyeongbu_main(c, path).and_then(|main| main.axis(at)) {
            let mate = mains(c)?[usize::from(path.forward * c.dir > 0.)].axis(at)?;
            return Some(js::sign(mate - own) * c.layout_sign(at) * path.forward);
        }
        // 천안에서는 어디에 서는 열차인지가 선로를 가른다.
        let calls = if c.line.code.starts_with("K1") { path.calls.clone() } else { Calls::new(vec![], path.kind) };
        let back = Path { calls, forward: -path.forward, ..path.clone() };
        let mate = self.axis(c, &back, at).or_else(|| facing_main(c, at).filter(|_| c.line.shared).map(|_| 0.));
        let away = self.axis(c, path, at)? - mate?;
        (away.abs() > 1.).then(|| js::sign(away) * c.layout_sign(at) * path.forward)
    }
    /// How far the road of a train lies above the player's rails, as beside the ramps of the local roads
    /// and where the link to the high speed line goes down to its tunnel.
    pub fn level(&self, c: &Course, path: &Path, d: f64) -> f64 {
        if let Some(y) = seoul_six(c, path).and_then(|six| six.rail.level(d)) {
            return y - c.frame(d).y;
        }
        let road = usize::from(path.forward * c.dir < 0.);
        if path.via_gm && let Some((trunk, at)) = past_branch(c, d, road) && let Some([_, y]) = on_branch(trunk, at, road) {
            return trunk.frame(at).y + y - c.frame(d).y;
        }
        if on_spur(c, d) && let Some(y) = past_byeongjeom(c, path).and_then(|main| main.level(d)) {
            return y - c.frame(d).y;
        }
        if let Some(y) = gyeongbu_main(c, path).and_then(|main| main.level(d)) {
            return y - c.frame(d).y;
        }
        let mains = open_roads(c, d).filter(|_| c.line.shared && c.line.code.starts_with("K1"));
        let guro = || mains_at_guro(c, d).filter(|_| c.line.code.starts_with("K1")).map_or(0., |r| r[0][1]);
        mains.map_or_else(guro, |r| r[2][1])
    }
    /// 시흥연결선의 굴 어귀를 막 지난 자리의 좌우 거리와 높이. 레일은 어귀에서 끝나지만, 차가 어둠 속에 다 들기 전에
    /// 사라지지 않도록 어귀 앞의 곧은 비탈을 그만큼 늘인다.
    fn into_the_mouth(&self, c: &Course, path: &Path, d: f64) -> Option<[f64; 2]> {
        /// 가장 긴 차(26.25 m)의 앞 대차가 여기까지 가면 뒤 끝도 어귀에 닿는다.
        const INSIDE: f64 = 24.;
        const RUN: f64 = 8.;
        if !path.via_gm {
            return None;
        }
        let road = usize::from(path.forward * c.dir < 0.);
        let (trunk, at) = past_branch(c, d, road)?;
        let past = at - branch(trunk)?.ends[road][1];
        if !(0. ..INSIDE).contains(&past) {
            return None;
        }
        // 상행은 줄기와 반대로 거리를 센다.
        let back = if c.track.lane.is_some() { -1. } else { 1. };
        let spot = |before: f64| {
            let d = d - back * (past + before);
            Some([branch_axis(c, d, road)?, self.level(c, path, d)])
        };
        let ([x, y], [u, v]) = (spot(0.01)?, spot(RUN)?);
        let t = past / (RUN - 0.01);
        Some([x + (x - u) * t, y + (y - v) * t])
    }

    /// 서울 급행과 같은 방향의 열차를 놓을 자리. 급행과 겹치거나 뚫고 지나게 되면 None이다. `at`은 시각표의 자리, `was`는 바로
    /// 앞 화면에 보이던 자리다. 시각표의 시각은 1분 단위로 어림한 것이고 급행은 늦거나 이를 수 있으므로 두 열차의 간격을 여기서
    /// 다시 본다.
    fn keep_apart(&self, c: &Course, path: &Path, at: f64, sim: &DriveState, was: Option<Fellow>, dt: f64, signals: Option<&Signals>) -> Option<Fellow> {
        /// 정지 신호와 앞차 꼬리 사이(drive/signals.rs의 `block`과 같은 추정).
        const SLIP: f64 = 50.;
        /// 신호를 끄면 폐색을 모르므로 이만큼 떨어져야 한다. 추정.
        const ALONE: f64 = 400.;
        let [rear, front] = [sim.position - c.half_train, sim.position + c.half_train];
        let meets = |d: f64| self.fouls(c, path, d);
        let lengths = path.kind.lengths();
        let half = lengths.iter().sum::<f64>() / 2.;
        let main = gyeongbu_main(c, path);
        // 같은 선로에 있는 앞차의 꼬리까지. 앞에 없으면 무한대이고, 겹치거나 바로 뒤에서 따라오면 None이다.
        let room = |at: f64| {
            let (mut room, mut left) = (f64::INFINITY, half);
            for length in lengths {
                let run = left - length / 2.;
                left -= length;
                let center = main.and_then(|main| main.along(at, run)).unwrap_or(at + run);
                if center < rear - BEHIND || center > front + AHEAD {
                    continue;
                }
                let [a, z] = [center - length / 2., center + length / 2.];
                if ![a, center, z].into_iter().any(&meets) {
                    continue;
                }
                if a >= front {
                    room = js::min(room, a - front);
                } else if z > rear || meets(rear) {
                    return None;
                }
            }
            Some(room)
        };
        // 연결선에서 본선으로 들어올 열차는 급행이 합류점에 있거나 곧 닿으면 그 앞에서 기다린다. 시각표에서 급행이 먼저이기 때문이
        // 아니다. 제시간의 K1904보다 KTX-산천 202의 머리가 합류점에 11초쯤 먼저 닿는다. 여기는 신호를 껐을 때의 규칙이다. 급행을
        // 멈출 신호가 없으므로 이 열차를 세운다. 신호를 켜면 drive/guests.rs가 차례를 정한다. 세우는 것은 추정이다.
        let limits = approach_limits(path.kind);
        let pace = || path.calls.pace(path.days, intercity_clock(sim)).unwrap_or(PACE);
        let mut late = match was {
            Some(was) => was.late,
            None => self.join(c, path).filter(|join| (0. ..=BRAKE + 80.).contains(&(join - at - half)) && yields(c, *join, at + half, sim, 0.)).map(|join| {
                let initial = IntercityMotion::initial(pace(), join - BEFORE - half - at, limits);
                Late { v: initial.v, a: 0., waits: true }
            }),
        };
        let mut at = at;
        if let Some(late) = &mut late {
            let last = was.map_or(at, |w| w.at);
            // 급행이 멈추거나 느려져 합류점에 한참 뒤에 닿으면 먼저 떠난다. 떠난 열차는 다시 기다리지 않는다.
            let join = self.join(c, path).filter(|join| late.waits && yields(c, *join, last + half, sim, if was.is_some() { START } else { 0. }));
            late.waits = join.is_some();
            let free = join.map_or(f64::INFINITY, |d| (d - BEFORE - half - last).max(0.));
            let motion = IntercityMotion { v: late.v, a: late.a };
            let (dx, next) = motion.advance(PACE, free, Some((at - last, pace())), limits, dt);
            (late.v, late.a) = (next.v, next.a);
            at = js::max(last, js::min(at, last + dx));
            if late.waits {
                return Some(Fellow { at, least: None, late: Some(*late) });
            }
        }
        // 앞으로 밀어 둔 열차는 시각표의 자리로 물러나지 않는다.
        let at = js::max(at, was.map_or(at, |w| w.at));
        let free = room(at)?;
        let Some(was) = was else {
            // 같은 선로의 앞차는 그 뒤의 정지 신호 앞에 설 수 있을 만큼 떨어져 있을 때만 나타난다. 감속도는 drive/guests.rs와 같다.
            let way = sim.speed * sim.speed / 1.2;
            let seen = match signals {
                _ if free == f64::INFINITY => true,
                Some(s) => s.heads().any(|d| d >= front + way && d + SLIP <= front + free),
                None => free >= js::max(ALONE, way + SLIP),
            };
            return seen.then_some(Fellow { at, least: (free < f64::INFINITY).then(|| js::min(free, SLIP)), late });
        };
        if free == f64::INFINITY {
            return Some(Fellow { at, late, ..was });
        }
        // 멀리 있던 열차는 `SLIP`에서, 옆에서 들어온 열차는 들어올 때의 간격에서 더 가까워지지 않는다. 급행이 다가가면 그만큼 앞서 간다.
        let least = was.least.unwrap_or(js::min(free, SLIP));
        let at = at + js::max(0., least - free);
        room(at).map(|_| Fellow { at, least: Some(least), late })
    }
    /// 이 열차가 `d`에서 플레이어의 선로에 걸리는가.
    fn fouls(&self, c: &Course, path: &Path, d: f64) -> bool {
        self.same_road(c, path, d).is_some_and(|x| js::abs(x) < ABREAST && (js::abs(x) < 1. || js::abs(self.level(c, path, d)) < 4.5))
    }
    /// 시흥연결선의 상행 선로가 급행의 선로에 걸리기 시작하는 자리. 연결선으로 오는 상행 열차가 아니면 None이다.
    fn join(&self, c: &Course, path: &Path) -> Option<f64> {
        struct Join(Option<f64>);
        if !path.via_gm || path.forward < 0. || c.dir > 0. {
            return None;
        }
        // 어귀는 금천구청에서 844 m다. 상행에서는 남쪽의 거리가 더 작다.
        let find = || {
            let at = c.stations.iter().find(|s| s.stop.code == "P144")?.d;
            js::upto(at - 844., at, 1.).find(|d| self.fouls(c, path, *d))
        };
        c.memo.peek(|| Join(find())).0
    }

    /// Reserve the whole formation before adding any cars. Through trains can
    /// pass a local on its platform road but cannot occupy the same track after
    /// the merge. Test the visible opposing train too, including free-run traffic.
    fn clear_formation(&self, c: &Course, path: &Path, at: f64, half: f64, position: f64, opposing: &[[f64; 2]]) -> bool {
        let count = (2. * half / 4.).ceil() as usize;
        let mut previous: Option<f64> = None;
        for i in 0..=count {
            let d = at - half + 2. * half * i as f64 / count as f64;
            let extra = continuation::branch_point(self, c, path, d);
            let Some(x) = extra.map(|p| p[0]).or_else(|| self.axis(c, path, d)) else { return false };
            if previous.is_some_and(|p| (x - p).abs() > 1.5) {
                return false;
            }
            previous = Some(x);
            // 고가의 위아래로 엇갈리는 열차는 가까워도 부딪치지 않는다.
            if x.abs() < ABREAST && (d - position).abs() < c.half_train + 6.
                && extra.map_or_else(|| self.level(c, path, d), |p| p[1]).abs() < 4.5
            {
                return false;
            }
            if !opposing.is_empty() && (x - gap_at(c, d)).abs() < ABREAST {
                let p = c.place(d, x * c.layout_sign(d), 0.);
                let near = |car: &[f64; 2]| js::hypot(&[p.x - car[0], p.z - car[1]]) < c.length_of_car / 2. + 6.;
                if opposing.iter().any(near) {
                    return false;
                }
            }
        }
        true
    }
}

/// Identifies one timetabled train for as long as the traffic lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrainId {
    Road(usize),
    /// On the single-track flyover at Yongsan.
    Flyover(usize),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarPose {
    /// Place in the formation, from the leading end.
    pub car: usize,
    pub position: [f64; 3],
    /// Radians about x, y and z, applied in the order YXZ.
    pub rotation: [f64; 3],
}
#[derive(Clone, Debug)]
pub struct Train {
    pub id: TrainId,
    pub kind: IntercityKind,
    /// The visible cars only.
    pub cars: Vec<CarPose>,
    /// How far the doors on the left and right of the formation are open, 0 to 1.
    pub doors: [f64; 2],
    /// While they are open, the middle of that side of the train.
    pub edge: Option<[f64; 3]>,
}
impl Train {
    /// Where it stands with open doors, and how far those are open. Screen
    /// doors move with them where the platform has any.
    pub fn opened(&self) -> Option<([f64; 3], f64)> {
        Some((self.edge?, self.doors[0].max(self.doors[1])))
    }
}
/// The leaves start after the brakes are set and are shut before the train leaves.
pub(crate) fn opening([since, left]: [f64; 2]) -> f64 {
    let part = |t: f64| (t / 2.8).clamp(0., 1.);
    part(since - 1.2).min(part(left - 2.))
}
fn pose(car: usize, p: &Frame, q: &Frame, forward: Dir) -> CarPose {
    CarPose {
        car,
        position: [(p.x + q.x) / 2., (p.y + q.y) / 2., (p.z + q.z) / 2.],
        rotation: [
            js::atan2(q.y - p.y, js::hypot(&[q.x - p.x, q.z - p.z])),
            js::atan2(p.x - q.x, p.z - q.z),
            forward * (p.roll + q.roll) / 2.,
        ],
    }
}
/// 서울 급행과 같은 방향으로 보이는 열차의 자리와, 같은 선로에서 그 꼬리까지 두는 가장 짧은 거리.
#[derive(Clone, Copy, Debug)]
struct Fellow {
    at: f64,
    least: Option<f64>,
    /// 합류점 앞에서 기다렸으면 그 뒤로 시각표를 벗어나 달린다.
    late: Option<Late>,
}
/// 합류점 앞에서 기다리거나, 기다린 뒤 시각표를 따라가는 열차.
#[derive(Clone, Copy, Debug)]
struct Late {
    v: f64,
    a: f64,
    waits: bool,
}
/// 연결선을 지나는 빠르기. 시각표의 어림(seoul/intercity_schedule.rs)과 같다.
const PACE: f64 = 25.;
/// 그 빠르기에서 서는 데 드는 거리. 감속도는 drive/guests.rs와 같다.
const BRAKE: f64 = PACE * PACE / 1.2;
/// 합류점에서 다시 출발하는 열차의 추가 상한. 급행을 먼저 보내는
/// 연결선은 기존의 완만한 0.5 / 0.6 m/s² 아래에서 차종 한계도 지킨다.
const PULL: f64 = 0.5;
fn approach_limits(kind: IntercityKind) -> crate::seoul::service::motion::Limits {
    let mut limits = kind.limits();
    limits.accel = limits.accel.min(PULL);
    limits.brake = limits.brake.min(0.6);
    limits
}
/// 온 편성이 합류점을 지나는 데 드는 시간. 추정.
const START: f64 = 30.;
/// 합류점 앞에 남기는 거리. 추정.
const BEFORE: f64 = 20.;
/// 급행이 `join`에 있거나, 머리가 `nose`에 있는 열차가 거기에 닿고 `after`초가 지날 때까지 가까이 오는가.
fn yields(c: &Course, join: f64, nose: f64, sim: &DriveState, after: f64) -> bool {
    /// 앞뒤 열차 사이에 비우는 거리. 신호기의 간격(scene/wayside_plan.rs)인 480 m와 정지 신호 뒤의 50 m다. 추정.
    const CLEAR: f64 = 530.;
    let v = js::max(0., sim.speed);
    let then = sim.position + v * (js::max(0., join - nose) / PACE + after);
    then + c.half_train > join - v * v / 1.2 - CLEAR && sim.position - c.half_train < join + CLEAR
}
/// 열차의 뒤와 앞으로 이만큼까지 차를 그린다.
const BEHIND: f64 = 90.;
const AHEAD: f64 = 600.;
struct Occupied {
    /// `paths`의 번호.
    path: usize,
    center: f64,
    half: f64,
    forward: f64,
}

pub struct IntercityTraffic {
    paths: Vec<Path>,
    crossing: Option<YongsanTraffic>,
    bridge_calls: Vec<Calls>,
    roads: Roads,
    /// In the order they appeared.
    trains: Vec<Train>,
    active: Vec<TrainId>,
    occupied: Vec<Occupied>,
    poses: Vec<CarPose>,
    /// 서울 급행과 같은 방향의 열차: 바로 앞 화면에 보이던 것과, 겹치게 되어 화면에서 멀어질 때까지 그리지 않는 것. `paths`의 번호다.
    fellows: Vec<(usize, Fellow)>,
    /// Delayed on a shared stretch. Keep the actual position until the timetable catches up.
    shared: Vec<(usize, shared::Section)>,
    #[cfg(test)]
    conflicts: Vec<usize>,
    /// 제동을 계산한 뒤 표시 경계를 적용하기 전의 위치. 원표부터 실제 대기 위치까지 추적한다.
    #[cfg(test)]
    shared_positions: Vec<(usize, Fellow)>,
    barred: Vec<usize>,
    /// 바로 앞 화면의 시각과 플레이어의 자리.
    last: Option<[f64; 2]>,
}
impl IntercityTraffic {
    /// `None` on lines that share no corridor with intercity trains.
    pub fn new(c: &Course) -> Option<Self> {
        if !supported(&c.line.code) {
            return None;
        }
        let crossing = yongsan_traffic(c, &ROWS);
        let bridge_calls = crossing.iter().flat_map(|bridge| &bridge.paths).map(|path| {
            let calls = path.calls.iter().map(|q| Call { at: q.at, time: q.time, pass: false }).collect();
            Calls::new(calls, IntercityKind::Eum)
        }).collect();
        Some(Self {
            paths: intercity_paths(c, &ROWS, gwangmyeong(c)),
            crossing,
            bridge_calls,
            roads: Roads::new(c),
            trains: vec![],
            active: vec![],
            occupied: vec![],
            poses: vec![],
            fellows: vec![],
            shared: vec![],
            #[cfg(test)]
            conflicts: vec![],
            #[cfg(test)]
            shared_positions: vec![],
            barred: vec![],
            last: None,
        })
    }
    /// The kinds of train that can turn up here.
    pub fn kinds(&self) -> impl Iterator<Item = IntercityKind> {
        let bridge = self.crossing.as_ref().map(|_| IntercityKind::Eum);
        self.paths.iter().map(|p| p.kind).chain(bridge)
    }
    pub fn trains(&self) -> &[Train] {
        &self.trains
    }
    /// The timetabled train and how far along the course its middle is.
    pub fn run(&self, id: TrainId) -> Option<(&Path, f64)> {
        let TrainId::Road(index) = id else { return None };
        // `update` adds to both lists together. Only the flyover comes after.
        let i = self.active.iter().position(|a| *a == id)?;
        Some((self.paths.get(index)?, self.occupied.get(i)?.center))
    }
    /// 그 열차의 번호와 종착역. 이어 달리는 두 열차는 모형이 하나라 앞의 번호만 있다.
    pub fn service(&self, id: TrainId) -> Option<(&'static str, Option<&'static str>)> {
        let (number, row) = match id {
            TrainId::Road(i) => self.paths.get(i).map(|p| (p.number, p.row()))?,
            TrainId::Flyover(i) => {
                let path = self.crossing.as_ref()?.paths.get(i)?;
                (path.number, ROWS.iter().find(|r| r.number == path.number))
            }
        };
        Some((number, row.and_then(Row::terminus)))
    }
    pub fn paths(&self) -> &[Path] {
        &self.paths
    }
    /// Takes the poses gathered for a train.
    fn place(&mut self, id: TrainId, kind: IntercityKind, doors: [f64; 2], edge: Option<[f64; 3]>) {
        self.active.push(id);
        let i = self.trains.iter().position(|t| t.id == id).unwrap_or_else(|| {
            self.trains.push(Train { id, kind, cars: Vec::with_capacity(kind.lengths().len()), doors, edge });
            self.trains.len() - 1
        });
        (self.trains[i].doors, self.trains[i].edge) = (doors, edge);
        std::mem::swap(&mut self.trains[i].cars, &mut self.poses);
    }
    /// `opposing` holds x and z of every visible car of the opposing subway train.
    /// `signals` moves those on the player's own road.
    pub fn update(&mut self, sim: &DriveState, opposing: &[[f64; 2]], signals: Option<&Signals>) {
        self.advance(sim, opposing, None, signals);
    }
    pub(super) fn update_with_locals(&mut self, sim: &DriveState, traffic: &super::traffic::Traffic, signals: Option<&Signals>) {
        let opposing: Vec<_> = traffic.other.cars.iter().map(|p| [p.position[0], p.position[2]]).collect();
        self.advance(sim, &opposing, Some(traffic), signals);
    }
    fn advance(&mut self, sim: &DriveState, opposing: &[[f64; 2]], locals: Option<&super::traffic::Traffic>, signals: Option<&Signals>) {
        let c = sim.course;
        let clock = intercity_clock(sim);
        let position = sim.position;
        self.active.clear();
        self.occupied.clear();
        let rides = rides_the_mains(c);
        let (mut before, mut barred) = (std::mem::take(&mut self.fellows), std::mem::take(&mut self.barred));
        // 운행을 새로 시작하거나 자리를 건너뛰면 앞 화면과 이어지지 않는다.
        let goes_on = |[t, d]: [f64; 2]| (t..=t + 5.).contains(&sim.elapsed) && js::abs(position - d) < 200.;
        let past = self.last.replace([sim.elapsed, position]).filter(|last| goes_on(*last));
        #[cfg(test)]
        self.conflicts.clear();
        #[cfg(test)]
        self.shared_positions.clear();
        let mut delayed = std::mem::take(&mut self.shared);
        if past.is_none() {
            delayed.clear();
            before.clear();
            barred.clear();
        }
        let dt = past.map_or(0., |[t, _]| sim.elapsed - t);
        for index in 0..self.paths.len() {
            let path = &self.paths[index];
            let scheduled = position_on_day(&path.calls, path.forward, path.days, clock);
            let held = signals.filter(|_| path.forward > 0.).and_then(|s| s.guest(index, sim.service_time()));
            // It passes the player's own train at a stand.
            let beside = held.and_then(|g| g.1);
            let held = held.map(|g| g.0);
            // On the shared road only those that keep to the signals.
            let planned = scheduled.filter(|at| path.forward < 0. || !signals.is_some_and(|s| s.shares(index, *at)));
            let was = before.iter().find(|f| f.0 == index).map(|f| f.1);
            // 기다린 열차는 시각표가 끝나도 있던 자리에서 이어 간다.
            let late = was.filter(|w| held.is_none() && w.late.is_some()).map(|w| w.at);
            let Some(at) = held.or(planned).or(late.map(|_| f64::INFINITY)) else { continue };
            // 서울 종착 열차의 계산이 꼬리를 빼기 위해 주는 연장 거리로 6번 너머까지
            // 달리지 않는다. 원표의 활성 시간과 신호가 쥔 위치는 그대로다.
            let six = seoul_six(c, path);
            let at = six.filter(|six| held.is_none() && (at - six.bay) * c.dir < 0.).map_or(at, |six| six.bay);
            // The station at Gwangmyeong is looked through from one tunnel to the
            // other. Its trains leave the scene only deep in the dark.
            let yard = c.line.code == "K1G" && path.via_gm;
            // 기다린 열차는 시각표의 자리가 아니라 있던 자리에서 잰다.
            let there = late.unwrap_or(at);
            let behind = if yard { 1000. } else { 440. };
            let ahead = if yard { 1000. } else { 850. };
            let outside = |d: f64| d < position - behind || d > position + ahead;
            // Start braking before a train becomes visible, without widening
            // the drawing window or keeping an unrelated service alive.
            let approach = outside(there) && c.line.code == "K1S" && held.is_none()
                && (position - behind - BRAKE..=position + ahead + BRAKE).contains(&there)
                && to_janghang(c, path);
            if outside(there) && !approach {
                // 급행이 두고 간 열차의 시각표 자리는 이미 급행의 앞일 수 있다. 거기에 다시 나타나지 않는다.
                if late.is_some() {
                    self.barred.push(index);
                }
                continue;
            }
            let (kind, forward) = (path.kind, path.forward);
            let lengths = kind.lengths();
            let half = lengths.iter().fold(0., |a, b| a + b) / 2.;
            let mut section = if held.is_none() {
                shared::Section::at(c, path, there, half)
                    .or_else(|| delayed.iter().find(|(i, _)| *i == index).map(|(_, road)| *road))
            } else {
                None
            };
            let mut progress = None;
            if let Some(road) = section {
                let scene = shared::Scene { roads: &self.roads, locals, opposing, signals, placed: &self.active, trains: &self.trains };
                // A timetable may end before a delayed formation clears the view.
                let planned = if at.is_finite() { at } else { forward * f64::INFINITY };
                let Some(next) = scene.place(road, sim, path, half, planned, was, dt) else {
                    // A discontinuous input left no physical room. Never draw two
                    // bodies in one place or teleport a train to the other side.
                    #[cfg(test)]
                    self.conflicts.push(index);
                    if let Some(f) = was {
                        self.fellows.push((index, shared::stopped(f)));
                        self.shared.push((index, road));
                    }
                    continue;
                };
                #[cfg(test)]
                self.shared_positions.push((index, next));
                if next.late.is_some() {
                    self.shared.push((index, road));
                } else if !road.touches(there, half + BEFORE) {
                    section = None;
                }
                // A delayed southbound consist entering the Dujeong
                // crossover can fall back relative to a departing driver.
                // Its centre must still enter the usual window first.
                // Once drawn, keep every car until the nose also leaves.
                let in_rear = next.at < position - behind && next.late.is_some()
                    && past.is_some() && late.is_some()
                    && self.trains.iter().any(|t| t.id == TrainId::Road(index))
                    && dujeong::nose_in_window(c, path, next.at, half, position - behind);
                if outside(next.at) && !in_rear {
                    if next.late.is_some() {
                        self.fellows.push((index, next));
                    }
                    continue;
                }
                progress = section.map(|_| next);
            } else if approach {
                continue;
            }
            let (same, planned) = (section.is_none() && rides && forward > 0., at);
            let mut fellow = None;
            // 서울 급행과 같은 방향의 열차는 신호가 맡은 구간이면 신호 안의 자리에 그대로 놓고, 신호를 껐거나 그 구간의 밖이면
            // `keep_apart`가 맡는다. 구간을 벗어난 열차는 있던 자리에서 시각표를 따라간다.
            if same && held.is_some() {
                fellow = Some(Fellow { at, least: None, late: Some(Late { v: path.calls.pace(path.days, clock).unwrap_or(PACE), a: 0., waits: false }) });
            } else if same {
                // 이어 달리는 두 번호는 한 열차이므로 늘 앞의 번호로만 보인다.
                let twin = |p: &Path| p.calls == path.calls && position_on_day(&p.calls, p.forward, p.days, clock).is_some();
                // 연결선에서 기다리는 열차가 있으면 그 뒤로 오는 열차는 굴에서 나오지 않는다.
                let behind = |f: &(usize, Fellow)| f.0 != index && f.1.late.is_some() && at < f.1.at;
                let hidden = barred.contains(&index) || self.paths[..index].iter().any(twin) || was.is_none() && path.via_gm && before.iter().any(behind);
                if !hidden {
                    fellow = self.roads.keep_apart(c, path, at, sim, was, dt, signals);
                }
                if fellow.is_none() {
                    self.barred.push(index);
                    continue;
                }
            }
            if progress.is_some() {
                fellow = progress;
            } else if !same && held.is_none() {
                fellow = continuation::approach(&self.roads, sim, path, half, planned, was, dt);
            }
            let yielding = section.is_none() && !same && fellow.is_some();
            let at = fellow.map_or(at, |f| f.at);
            // Coupled services can appear under two numbers in the published
            // timetable. Also prevent interpolated trains on one road overlapping.
            let close = |p: &&Occupied| p.forward == forward && (p.center - at).abs() < p.half + half + 20.;
            if self.occupied.iter().filter(close).any(|p| !self.roads.abreast(c, (path, at, half), (&self.paths[p.path], p.center, p.half))) {
                // 앞 열차가 멀어져도 가운데에서 나타나지 않는다.
                if same {
                    self.barred.push(index);
                }
                continue;
            }
            let mainline = self.roads.yard_of(c, path);
            let west = |road: Corridor| {
                let yard = mainline.map(|y| if path.beside { y.beside_from(forward * c.dir > 0.) } else { y.west });
                self.roads.city_of(c, path).or(yard).unwrap_or(road.west)
            };
            let whole = self.roads.jungang.is_some_and(|road| at * c.dir + half >= west(road) && at * c.dir - half <= road.east);
            // They come and go behind the platforms too, on the way to Seoul.
            let back = if mainline.is_some_and(|y| at * c.dir < y.stop) || ends::around(c, at) { 340. } else { 90. };
            let tunnel = self.roads.suseo.is_some();
            let whole = whole || tunnel || kind == IntercityKind::Cheongchun || yielding;
            // A train waiting behind us can have its tail outside the normal
            // rear window. Keep the whole set and its approach speed together.
            let back = if yielding { back + half } else { back };
            if whole
                && (at < position - c.half_train - if tunnel { half } else { back }
                    || at > position + if tunnel { 850. } else { c.half_train + 600. }
                    || held.is_none() && !self.roads.clear_formation(c, path, at, half, position, opposing))
            {
                if yielding {
                    self.fellows.extend(fellow.map(|f| (index, f)));
                }
                continue;
            }
            // The approach already reserved the full span on both sides. Do not let
            // a car disappear by itself at a switch or at a platform boundary.
            let whole = whole || section.is_some();
            self.poses.clear();
            let mut hidden = 0;
            let mut remaining = half;
            let running = if section.is_some() {
                dujeong::rail(c, path, at)
            } else {
                six.and_then(|six| six.centre(c, at)).unwrap_or_else(|| continuation::centre(c, path, at))
            };
            for (i, length) in lengths.iter().enumerate() {
                // 이 열차에서 비껴가는 본선: 두정 남쪽, 구로 남쪽, 서동탄 가지의 옆.
                let mains = [gyeongbu_main(c, path), guro_mains(c).map(|mains| &mains[usize::from(forward * c.dir < 0.)]), past_byeongjeom(c, path)];
                let along = |d: f64, run: f64| {
                    if section.is_some() {
                        return dujeong::along(c, path, d, run);
                    }
                    if let Some(q) = six.and_then(|six| six.along(c, d, run)) {
                        return q;
                    }
                    mains.into_iter().flatten().find_map(|main| main.along(d, run)).unwrap_or(d + run)
                };
                let center = along(running, forward * (remaining - length / 2.));
                remaining -= length;
                if !whole {
                    let behind = if yard { 800. } else { BEHIND };
                    let ahead = if yard { 800. } else if c.tunnel(center) { 310. } else { AHEAD };
                    if center < position - c.half_train - behind || center > position + c.half_train + ahead {
                        continue;
                    }
                }
                let span = length * 0.35 * forward;
                let axis = |d: f64| match beside {
                    _ if section.is_some() => section?.point(&self.roads, c, path, d).map(|p| p[0]),
                    Some([from, to]) if d > from && d < to => Some(siding_at(c, d)),
                    _ if same => self.roads.same_road(c, path, d),
                    _ => self.roads.axis(c, path, d),
                };
                // 플레이어의 선로에서는 플레이어의 레일 높이다.
                let level = |d: f64, x: f64| self.roads.level(c, path, d) * if same { smoothstep(1., 3., js::abs(x)) } else { 1. };
                let [rear, front] = [along(center, -span), along(center, span)];
                let spot = |d: f64| {
                    if let Some(road) = section {
                        return road.point(&self.roads, c, path, d);
                    }
                    let extra = || continuation::branch_point(&self.roads, c, path, d);
                    let projected = if held.is_none() { extra() } else { None };
                    projected.or_else(|| axis(d).map(|x| [x, level(d, x)])).or_else(|| self.roads.into_the_mouth(c, path, d))
                };
                let Some([a, low]) = spot(rear) else { continue };
                let Some([b, high]) = spot(front) else { continue };
                // 거기서는 한 차의 두 끝도 이보다 멀다. 용산의 12·13번이 본선 상행으로 모이는 남쪽 목에서도 5 m까지 벌어진다.
                let fan = || path.berth.is_some_and(|number| yongsan_berth(c, center, number).is_some());
                // 노량진과 대방 사이의 본선은 완행과 17도까지 비껴 지난다. 1 m쯤마다 보아 이어져 있으면 다른 선로로 튄 것이 아니다.
                let slants = || {
                    let n = js::max(js::ceil(js::abs(front - rear)), 1.);
                    // 대방은 완행·급행만 배치 변환표에 있다. 본선은 레일을 실제로 놓는 거리로 되돌려 비교한다.
                    let below = crate::seoul::map::l1::mains_unlisted(c, center);
                    let steps: Option<Vec<f64>> = js::through(0., n, 1.)
                        .map(|i| {
                            let d = mix(rear, front, i / n);
                            let x = axis(d)?;
                            Some(if below { c.frame(d).onto(x * c.layout_sign(d)) } else { x })
                        })
                        .collect();
                    c.line.code.starts_with("K1") && steps.is_some_and(|xs| xs.windows(2).all(|w| js::abs(w[1] - w[0]) < 0.6))
                };
                if (a - b).abs() > 3.5 && mains.into_iter().flatten().all(|main| main.axis(center).is_none()) && !fan() && !slants() {
                    continue;
                }
                if self.roads.walled_off(c, center, (a + b) / 2.) {
                    hidden += 1;
                    continue;
                }
                if forward > 0. && held.is_none() {
                    // Leave the road free for an express overtaking the player here.
                    let pass = c.track.service.as_ref().and_then(|s| s.times.get(&c.nearest(center).i));
                    let overtake = pass.and_then(|p| p.pass_at.filter(|t| *t != 0.).zip(p.leave.filter(|t| *t != 0.)));
                    let now = sim.service_time();
                    if overtake.is_some_and(|(from, to)| now >= from - 26. && now <= to + 26.) {
                        continue;
                    }
                }
                let p = c.place(rear, a * c.layout_sign(rear), low);
                let q = c.place(front, b * c.layout_sign(front), high);
                self.poses.push(pose(i, &p, &q, forward));
            }
            if self.poses.is_empty() || whole && self.poses.len() + hidden != lengths.len() {
                // 굴 안에서 멈추기 시작한 열차도 이어서 센다.
                self.fellows.extend(fellow.filter(|f| f.late.is_some()).map(|f| (index, f)));
                continue;
            }
            // 플레이어 앞에서 시각표보다 앞서 가는 열차는 역에 서 있지 않다.
            let at_rest = scheduled.is_some_and(|d| (at - d).abs() < 1e-6) && was.is_none_or(|f| (at - f.at).abs() < 1e-6);
            let open = if at_rest { standing(&path.calls, path.days, clock).map_or(0., opening) } else { 0. };
            let side = if open > 0. { self.roads.platform_side(c, path, at) } else { None };
            let doors = side.map_or([0.; 2], |side| if side > 0. { [0., open] } else { [open, 0.] });
            let edge = side.zip(self.roads.axis(c, path, at)).map(|(side, x)| {
                let p = c.place(at, x * c.layout_sign(at), self.roads.level(c, path, at));
                // The right of a train the other way is the left of the course.
                super::traffic::beside(c, at, [p.x, p.y, p.z], side * forward)
            });
            self.place(TrainId::Road(index), kind, doors, edge);
            self.occupied.push(Occupied { path: index, center: at, half, forward });
            self.fellows.extend(fellow.map(|f| (index, f)));
        }
        if let Some(id) = self.flyover(sim, clock) {
            self.place(id, IntercityKind::Eum, [0.; 2], None);
        }
        let active = &self.active;
        self.trains.retain(|t| active.contains(&t.id));
    }
    /// Gathers the poses of the train on the flyover, if any.
    fn flyover(&mut self, sim: &DriveState, clock: IntercityClock) -> Option<TrainId> {
        let YongsanTraffic { rail, paths } = self.crossing.as_ref()?;
        let (c, position) = (sim.course, sim.position);
        if position < rail.from || position > rail.to {
            return None;
        }
        let lengths = IntercityKind::Eum.lengths();
        let half = lengths.iter().fold(0., |a, b| a + b) / 2.;
        for (index, path) in paths.iter().enumerate() {
            let Some(at) = position_on_day(&self.bridge_calls[index], path.forward, path.days, clock) else { continue };
            if at < rail.track.start || at > rail.track.end {
                continue;
            }
            // The bridge is streamed in the same sections as the player's rails.
            // Do not let an entire train appear beyond the last loaded deck.
            let center = rail.yongsan + c.dir * at;
            let back = rail.from.max(position - c.half_train - 105.);
            let front = rail.to.min(position + c.half_train + if c.tunnel(position) { 330. } else { 620. });
            if center - half < back || center + half > front {
                continue;
            }
            let Some(cars) = yongsan_cars(rail, path, at, lengths) else { continue };
            self.poses.clear();
            let pose = |(i, [p, q]): (usize, &[_; 2])| pose(i, &Frame::from(*p), &Frame::from(*q), path.forward);
            self.poses.extend(cars.iter().enumerate().map(pose));
            // Both directions share the single physical alignment.
            return Some(TrainId::Flyover(index));
        }
        None
    }
}

#[cfg(test)]
mod continuity;

#[cfg(test)]
mod tests {
    use super::*;
    
    use crate::seoul::intercity_schedule::tests::{plan, state};

    /// Every train of the timetable that goes the other way past `at` in the
    /// day the clock covers. Two numbers with the same times are one coupled train.
    fn due(traffic: &IntercityTraffic, sim: impl Fn(f64) -> IntercityClock, at: f64) -> std::collections::BTreeSet<u64> {
        let mut due = std::collections::BTreeSet::new();
        for path in traffic.paths().iter().filter(|p| p.forward < 0.) {
            let place = |t: i32| position_on_day(&path.calls, path.forward, path.days, sim(t as f64));
            if (5..86400).step_by(5).any(|t| place(t - 5).zip(place(t)).is_some_and(|(a, b)| a > at && b <= at)) {
                due.insert(path.calls[0].time.to_bits());
            }
        }
        due
    }
    fn times(traffic: &IntercityTraffic, seen: &std::collections::HashSet<TrainId>) -> std::collections::BTreeSet<u64> {
        seen.iter().map(|id| if let TrainId::Road(i) = id { traffic.paths()[*i].calls[0].time.to_bits() } else { panic!() }).collect()
    }

    #[test]
    fn itx_maeum_opens_four_cars_at_suwon() {
        use crate::seoul::network::{Database, departure};

        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (journey, tracks) = departure(&data, "K1S", 0, 1., None, None);
        let c = Course::new(&journey.line, 1., &tracks);
        let suwon = c.stations.iter().find(|s| s.stop.name == "수원").unwrap().d;
        let mut traffic = IntercityTraffic::new(&c).unwrap();
        for (number, time) in [("1007", 33720.), ("1014", 69780.), ("1506", 86430.)] {
            // Free drive starts at the Unix epoch, 09:00 in Korea.
            for offset in [-15., 0., 15.] {
                let sim = state(&c, &journey, time + offset - 32400., suwon);
                traffic.update(&sim, &[], None);
                let train = traffic.trains().iter().find(|t| traffic.run(t.id).is_some_and(|(p, _)| p.number == number)).unwrap();
                assert_eq!(train.kind, IntercityKind::Maeum);
                assert_eq!(train.cars.len(), 4);
                assert!((train.kind.formation_length() - 96.7).abs() < 1e-8);
                let (path, center) = traffic.run(train.id).unwrap();
                assert_eq!(center, suwon);
                if offset == 0. {
                    let side = traffic.roads.platform_side(&c, path, center).unwrap();
                    assert_eq!(train.doors, if side > 0. { [0., 1.] } else { [1., 0.] });
                    assert!(train.opened().is_some());
                } else {
                    assert_eq!(train.doors, [0.; 2]);
                }
            }
        }
    }

    /// Going to Chuncheon the player meets the ITX-Cheongchun on the other
    /// track, and at Gapyeong it stands with its doors open on the platform side.
    #[test]
    fn the_itx_cheongchun_calls_at_gapyeong() {
        let railway = crate::session::Railway::open().unwrap();
        for dir in [1., -1.] {
            let line = railway.line("Kf").unwrap();
            let index = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let pick = crate::session::Pick { key: "Kf".into(), index, dir, booking: None, vehicle: line.train.number.clone() };
            let prefs = crate::seoul::environment::Preferences::default();
            let Ok(game) = railway.depart(&pick, crate::simulation::Mode::Drive, prefs, 1_797_562_800_000., None) else { panic!("{dir}") };
            let c = game.sim.course.clone();
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            assert_eq!(traffic.paths().iter().filter(|p| p.kind == IntercityKind::Cheongchun).count(), 88);
            let plan = plan(&c, None);
            let gapyeong = c.stations.iter().find(|s| s.stop.name == "가평").unwrap().d;
            let (mut seen, mut opened) = (std::collections::HashSet::new(), std::collections::HashSet::new());
            for t in (0..86400).step_by(5) {
                traffic.update(&state(&c, &plan, t as f64, gapyeong), &[], None);
                for train in traffic.trains().iter().filter(|t| t.kind == IntercityKind::Cheongchun) {
                    seen.insert(train.id);
                    assert_eq!(train.cars.len(), 8);
                    assert_eq!(train.opened().is_some_and(|o| o.1 > 0.), train.doors != [0.; 2]);
                    if train.doors != [0.; 2] {
                        // 승강장이 편성의 왼쪽이면 왼쪽 문만, 오른쪽이면 오른쪽 문만 열린다.
                        let edge = train.edge.unwrap();
                        let far = |car: &CarPose| (car.position[0] - edge[0]).hypot(car.position[2] - edge[2]);
                        let car = train.cars.iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
                        let ([x, y, z], [_, turn, _]) = (car.position, car.rotation);
                        let home = *crate::geom::Matrix4::new().make_rotation_y(turn).set_position(x, y, z).invert();
                        let x = crate::geom::v3(edge[0], edge[1], edge[2]).apply_matrix4(home).x;
                        assert!((1. ..2.2).contains(&x.abs()) && (x < 0.) == (train.doors[0] > 0.) && (x > 0.) == (train.doors[1] > 0.), "{x} {:?}", train.doors);
                        opened.insert(train.id);
                    }
                }
            }
            println!("Kf {dir}: {}편, 문 연 것 {}편", seen.len(), opened.len());
            let due = due(&traffic, |t| intercity_clock(&state(&c, &plan, t, gapyeong)), gapyeong);
            assert!(due.len() >= 15 && due.is_subset(&times(&traffic, &seen)), "{} {}", due.len(), seen.len());
            assert!(due.is_subset(&times(&traffic, &opened)), "{} {}", due.len(), opened.len());
        }
    }

    /// 용산과 청량리 사이의 옥수에서는 하루 동안 마주 오는 ITX-청춘과 KTX-이음을 모두 만나고, 모두 전철과 같은 두 선로를
    /// 달린다. 청량리에서 서울역을 오가는 이음은 본선 옆의 선로에 선다.
    #[test]
    fn trains_from_yongsan_and_seoul_share_the_riverside_road() {
        let railway = crate::session::Railway::open().unwrap();
        for dir in [1., -1.] {
            let line = railway.line("Kc").unwrap();
            let index = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let pick = crate::session::Pick { key: "Kc".into(), index, dir, booking: None, vehicle: line.train.number.clone() };
            let prefs = crate::seoul::environment::Preferences::default();
            let Ok(game) = railway.depart(&pick, crate::simulation::Mode::Drive, prefs, 1_797_562_800_000., None) else { panic!("{dir}") };
            let c = game.sim.course.clone();
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            let (roads, plan) = (Roads::new(&c), plan(&c, None));
            let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let (oksu, stop) = (at("K114"), at("K117"));
            let through = |p: &&Path| roads.city_of(&c, p).is_some();
            assert_eq!(traffic.paths().iter().filter(through).filter(|p| p.kind == IntercityKind::Cheongchun).count(), 88);
            for path in traffic.paths().iter().filter(through) {
                let main = |d: f64| if path.forward > 0. { 0. } else { gap_at(&c, d) };
                assert!((roads.axis(&c, path, oksu).unwrap() - main(oksu)).abs() < 0.1);
                let off = (roads.axis(&c, path, stop).unwrap() - main(stop)).abs();
                assert!(if path.beside { off > 11. } else { off < 0.1 }, "{} {off}", path.number);
            }
            let mut seen = std::collections::HashSet::new();
            for t in (0..86400).step_by(5) {
                traffic.update(&state(&c, &plan, t as f64, oksu), &[], None);
                seen.extend(traffic.trains().iter().filter(|t| matches!(t.id, TrainId::Road(_))).map(|t| t.id));
            }
            let due = due(&traffic, |t| intercity_clock(&state(&c, &plan, t, oksu)), oksu);
            println!("Kc {dir}: 마주 오는 {}편", due.len());
            assert!(due.len() >= 30 && due.is_subset(&times(&traffic, &seen)), "{} {}", due.len(), seen.len());
        }
    }

    /// 간선열차 차종마다, 왼쪽을 열면 그려지는 문짝 가운데 차의 왼쪽 것만 움직이고 오른쪽도 그런지 꼭짓점으로 잰다.
    #[test]
    fn the_leaves_of_every_intercity_train_open_on_the_side_asked_for() {
        use crate::model::Shape;
        use crate::train::intercity::IntercityKind;
        let kit = crate::material::Surfaces::open();
        for kind in [
            IntercityKind::Ktx, IntercityKind::Mugunghwa, IntercityKind::Itx, IntercityKind::Sancheon, IntercityKind::Srt,
            IntercityKind::Cheongchun, IntercityKind::Maeum, IntercityKind::Eum, IntercityKind::Cheongryong,
        ] {
            let detail = crate::train::express::make_detail(&kit, kind).unwrap();
            let mut moved = [0; 2];
            for (i, car) in detail.cars.iter().enumerate() {
                let shut: Vec<_> = car.opened([0.; 2]).collect();
                for side in [0, 1] {
                    let open = if side == 0 { [1., 0.] } else { [0., 1.] };
                    for ((node, local), (_, before)) in car.opened(open).zip(&shut) {
                        if local.elements == before.elements {
                            continue;
                        }
                        // 문짝에서 차의 마디까지 올라간다.
                        let (mut at, mut up) = (local, detail.model.nodes[node].parent);
                        while let Some(n) = up.filter(|n| *n != i + 1) {
                            at = *crate::geom::Matrix4::new().multiply_matrices(detail.model.nodes[n].local, at);
                            up = detail.model.nodes[n].parent;
                        }
                        assert_eq!(up, Some(i + 1), "{kind:?} {i}");
                        let (mut sum, mut count) = (0., 0.);
                        for draw in detail.model.draws.iter().filter(|d| d.node == node) {
                            let Shape::Coach(g) = &draw.shape else { continue };
                            for v in &g.vertices {
                                let [x, y, z] = v.position.map(f64::from);
                                sum += crate::geom::v3(x, y, z).apply_matrix4(at).x;
                                count += 1.;
                            }
                        }
                        if count > 0. {
                            let x = sum / count;
                            assert!(if side == 0 { x < -0.8 } else { x > 0.8 }, "{kind:?} {i}호차: {side}쪽을 열었는데 {x:.2} m의 문짝이 움직임");
                            moved[side] += 1;
                        }
                    }
                }
            }
            println!("{kind:?}: 움직인 문짝 {moved:?}");
            assert!(moved[0] > 0 && moved[1] > 0, "{kind:?} {moved:?}");
        }
    }

    /// 하루 동안 보이는 열차마다 문 옆 표시기의 번호와 행선이 시각표에서 그 시각에 그 자리를 지나는 열차의 것이다.
    #[test]
    fn the_boards_say_the_number_and_the_end_of_the_train() {
        use crate::train::express::signs::Words;
        let railway = crate::session::Railway::open().unwrap();
        // 노선, 역, 표시기의 글을 아는 열차
        let places = [
            ("K1G", "광명", &[("00031", "부 산"), ("00079", "부 산")][..]),
            ("K1", "용산", &[("00429", "광주송정")][..]),
            // 부전행 703은 청량리에서 서원주까지 강릉행 851과 한 편성이라, 앞의 번호만 보인다. 701은 혼자 달린다.
            ("Kc", "양평", &[("00869", "강 릉"), ("00851", "강 릉"), ("00701", "부 전")][..]),
        ];
        for (key, station, known) in places {
            let line = railway.line(key).unwrap();
            let index = line.stops.iter().position(|s| s.name == station).unwrap();
            let dir = if index + 1 < line.stops.len() { 1. } else { -1. };
            let pick = crate::session::Pick { key: key.into(), index, dir, booking: None, vehicle: line.train.number.clone() };
            let prefs = crate::seoul::environment::Preferences::default();
            let Ok(game) = railway.depart(&pick, crate::simulation::Mode::Drive, prefs, 1_797_562_800_000., None) else { panic!("{key}") };
            let c = game.sim.course.clone();
            let plan = plan(&c, None);
            let at = c.stations.iter().find(|s| s.stop.name == station).unwrap().d;
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            let mut seen = std::collections::HashSet::new();
            for t in (0..86400).step_by(20) {
                let sim = state(&c, &plan, t as f64, at);
                traffic.update(&sim, &[], None);
                let time = intercity_clock(&sim).time;
                for train in traffic.trains() {
                    let (number, end) = traffic.service(train.id).unwrap();
                    let row = ROWS.iter().find(|r| r.number == number).unwrap();
                    assert_eq!(end, row.terminus());
                    // 자료의 첫 역 앞과 마지막 역 뒤도 한 시간까지는 화면에 있을 수 있다.
                    let runs = |t: f64| (row.stops[0].1 - 3600. ..=row.stops[row.stops.len() - 1].1 + 3600.).contains(&t);
                    assert!(runs(time) || runs(time + 86400.), "{number} {time}");
                    if let Some((path, _)) = traffic.run(train.id) {
                        assert_eq!((path.number, path.kind), (number, train.kind));
                    }
                    let words = Words::new(number, end);
                    assert_eq!((words.number.len(), words.number.parse::<u32>().unwrap()), (5, number.parse().unwrap()));
                    assert!(end.is_none() || !words.goal.is_empty());
                    seen.insert((words.number, words.goal));
                }
            }
            println!("{key} {station}: {}편 {seen:?}", seen.len());
            for (number, goal) in known {
                assert!(seen.contains(&(number.to_string(), goal.to_string())), "{key} {number} {goal}");
            }
        }
    }
    /// 용산 고가의 열차는 노선의 자료가 아니라 고가의 표에서 번호를 얻는다.
    #[test]
    fn the_trains_on_the_flyover_have_their_own_numbers() {
        let railway = crate::session::Railway::open().unwrap();
        let line = railway.line("Kc").unwrap();
        let pick = crate::session::Pick { key: "Kc".into(), index: 0, dir: 1., booking: None, vehicle: line.train.number.clone() };
        let prefs = crate::seoul::environment::Preferences::default();
        let Ok(game) = railway.depart(&pick, crate::simulation::Mode::Drive, prefs, 1_797_562_800_000., None) else { panic!() };
        let traffic = IntercityTraffic::new(&game.sim.course).unwrap();
        let paths = &traffic.crossing.as_ref().unwrap().paths;
        assert!(!paths.is_empty());
        for (i, path) in paths.iter().enumerate() {
            let (number, end) = traffic.service(TrainId::Flyover(i)).unwrap();
            assert_eq!(number, path.number);
            assert_eq!(end == Some("서울역") || end == Some("행신"), path.forward < 0., "{number} {end:?}");
        }
    }

    /// Through the shared tunnel to Dongtan the trains of a whole day come the
    /// other way, complete, clear of the player's own track.
    #[test]
    fn trains_from_suseo_meet_the_player_in_the_tunnel() {
        let railway = crate::session::Railway::open().unwrap();
        for dir in [1., -1.] {
            let line = railway.line("KoS").unwrap();
            let index = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let pick = crate::session::Pick { key: "KoS".into(), index, dir, booking: None, vehicle: line.train.number.clone() };
            let prefs = crate::seoul::environment::Preferences::default();
            let Ok(game) = railway.depart(&pick, crate::simulation::Mode::Drive, prefs, 1_797_562_800_000., None) else { panic!("{dir}") };
            let c = game.sim.course.clone();
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            assert!(traffic.kinds().any(|k| k == IntercityKind::Srt) && traffic.kinds().any(|k| k == IntercityKind::Ktx));
            for path in traffic.paths() {
                assert!(path.calls.windows(2).all(|q| q[1].time - q[0].time > 900. && q[1].time - q[0].time < 1200.), "{path:?}");
            }
            let plan = plan(&c, None);
            let middle = c.stations.iter().map(|s| s.d).sum::<f64>() / c.stations.len() as f64;
            let mut seen = std::collections::HashSet::new();
            for t in (0..86400).step_by(5) {
                traffic.update(&state(&c, &plan, t as f64, middle), &[], None);
                for train in traffic.trains() {
                    seen.insert(train.id);
                    assert_eq!(train.cars.len(), train.kind.lengths().len());
                    assert_eq!(train.doors, [0.; 2]);
                    for car in &train.cars {
                        let near = c.place(middle, 0., 0.);
                        assert!((car.position[1] - near.y).abs() < 60.);
                    }
                }
            }
            println!("KoS {dir}: {}편", seen.len());
            let due = due(&traffic, |t| intercity_clock(&state(&c, &plan, t, middle)), middle);
            assert!(due.len() > 50 && due.is_subset(&times(&traffic, &seen)), "{} {}", due.len(), seen.len());
        }
    }

    /// Around Seongnam the GTX has a bore of its own. The trains on the mains do not come through
    /// the wall, and are seen again where the bore ends.
    #[test]
    fn trains_in_the_other_bore_stay_behind_its_wall() {
        let railway = crate::session::Railway::open().unwrap();
        for dir in [1., -1.] {
            let line = railway.line("KoS").unwrap();
            let index = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let pick = crate::session::Pick { key: "KoS".into(), index, dir, booking: None, vehicle: line.train.number.clone() };
            let prefs = crate::seoul::environment::Preferences::default();
            let Ok(game) = railway.depart(&pick, crate::simulation::Mode::Drive, prefs, 1_797_562_800_000., None) else { panic!("{dir}") };
            let c = game.sim.course.clone();
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            let plan = plan(&c, None);
            let st = c.stations.iter().find(|s| s.stop.name == "성남").unwrap();
            let here = st.d;
            // 막음벽을 300 m 앞둔 열차에서 본다. 벽 앞의 본선과 벽 너머가 모두 보일 거리에 든다.
            let seat = crate::seoul::map::walls_of_gtx(&c, st).unwrap()[0] - 300.;
            // The middle of the two mains, away from the walls where the GTX joins them.
            let inside = |d: f64| [-13., 0., 13.].iter().all(|o| walled_mains(&c, d + o));
            let mains = |d: f64| [siding_at(&c, d), far_siding_at(&c, d)].map(|x| c.place(d, x * c.layout_sign(d), 0.));
            let axis: Vec<_> = js::upto(here - 1300., here + 1300., 2.).filter(|d| inside(*d)).flat_map(mains).collect();
            // 정차점에서 막음벽까지는 지도의 분기기 376 m와 1160 m보다 조금 짧다.
            assert!((1200..1500).contains(&axis.len()), "{}", axis.len());
            let (mut whole, mut part) = (0, 0);
            for t in (0..86400).step_by(5) {
                traffic.update(&state(&c, &plan, t as f64, seat), &[], None);
                for train in traffic.trains() {
                    if train.cars.len() == train.kind.lengths().len() { whole += 1 } else { part += 1 }
                    for car in &train.cars {
                        let [x, _, z] = car.position;
                        let off = axis.iter().map(|p| (p.x - x).hypot(p.z - z)).fold(f64::INFINITY, f64::min);
                        assert!(off > 1.5, "{dir} {t} s, car {}: {off:.2} m", car.car);
                    }
                }
            }
            println!("KoS {dir}: 온전한 편성 {whole}번, 벽에 가린 편성 {part}번");
            assert!(whole > 50 && part > 50);
        }
    }

    /// Trains that call at Dongtan come in beside the platforms there and open the doors
    /// towards them. The others are not seen in the station.
    #[test]
    fn only_trains_that_call_come_in_to_dongtan() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = crate::seoul::network::Database::read(&std::fs::read(file).unwrap()).unwrap();
        for c in db.trunk("KoS") {
            let roads = Roads::new(&c);
            let at = c.stations.iter().find(|s| s.stop.name == "동탄").unwrap().d;
            let (mut called, mut passed) = (0, 0);
            for path in intercity_paths(&c, &ROWS, None) {
                assert!(roads.axis(&c, &path, at - c.dir * 710.).is_some());
                if !roads.calls_at_dongtan(&path) {
                    passed += 1;
                    assert!([-200., 0., 200.].iter().all(|o| roads.axis(&c, &path, at + o).is_none()));
                    continue;
                }
                called += 1;
                // The rails of the platform for this direction, 13.7 m from those of the GTX.
                let x = roads.axis(&c, &path, at).unwrap();
                let own = if path.forward > 0. { x } else { gap_at(&c, at) - x };
                assert!((own - 13.7).abs() < 0.01, "{own}");
                assert_eq!(roads.platform_side(&c, &path, at), Some(-c.layout_sign(at)));
                assert_eq!(roads.platform_side(&c, &path, at - c.dir * 300.), None);
            }
            assert!(called > 50 && passed > 20, "{called} {passed}");
        }
    }

    /// 용산을 지나는 선형: 1호선 세 계통과 서울 급행의 두 방향.
    fn views_of_yongsan() -> Vec<(String, std::sync::Arc<Course>)> {
        use crate::seoul::network::{Database, departure, seoul_express};
        use std::sync::Arc;
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut out = vec![];
        for dir in [1., -1.] {
            for key in ["K1", "K1S", "K1D"] {
                let start = if dir > 0. { 0 } else { data.route(key).stops.len() - 1 };
                let (plan, tracks) = departure(&data, key, start, dir, None, None);
                out.push((format!("{key} {dir:+}"), Arc::new(Course::new(&plan.line, dir, &tracks))));
            }
            out.push((format!("서울 급행 {dir:+}"), seoul_express(&data, dir)));
        }
        out
    }
    fn yongsan(c: &Course) -> f64 {
        c.stations.iter().find(|s| s.stop.name == "용산").unwrap().d
    }
    /// 열차가 있는 자리. 서울 급행과 같은 방향이면 급행의 선로와 겹치는 본선도 준다.
    fn ridden(roads: &Roads, c: &Course, path: &Path, d: f64) -> Option<f64> {
        if rides_the_mains(c) && path.forward > 0. { roads.same_road(c, path, d) } else { roads.axis(c, path, d) }
    }

    /// 용산에 서는 열차는 어느 장면에서 보아도 땅의 같은 자리에서, 그려진 레일 위에 서고, 문은 바로 옆의 섬 쪽으로 연다.
    #[test]
    fn trains_at_yongsan_stand_on_the_roads_of_the_low_islands() {
        use crate::scene::open_station::yongsan_island;
        use crate::scene::wayside::has_axis;
        // 넓은 차와 좁은 차의 반폭.
        const HALF: [f64; 2] = [1.6, 1.45];
        let mut known: std::collections::HashMap<u8, [f64; 4]> = std::collections::HashMap::new();
        let mut wrong = vec![];
        for (name, c) in views_of_yongsan() {
            let (roads, at) = (Roads::new(&c), yongsan(&c));
            let mut seen = std::collections::BTreeMap::new();
            for path in intercity_paths(&c, &ROWS, None) {
                let Some(number) = path.berth else { continue };
                *seen.entry(number).or_insert(0) += 1;
                let Some(x) = roads.axis(&c, &path, at) else {
                    wrong.push(format!("{name} {} {number}번: 선로가 없음", path.number));
                    continue;
                };
                let (p, f) = (c.place(at, x * c.layout_sign(at), 0.), c.frame(at));
                let [px, pz, dx, dz] = *known.entry(number).or_insert([p.x, p.z, f.dx, f.dz]);
                let off = js::abs((p.x - px) * dz - (p.z - pz) * dx);
                if off > 0.3 {
                    wrong.push(format!("{name} {} {number}번: 다른 장면에서 {off:.2} m", path.number));
                }
                let half = path.kind.lengths().iter().sum::<f64>() / 2.;
                for d in js::through(at - half, at + half, 10.) {
                    if !roads.axis(&c, &path, d).is_some_and(|x| has_axis(&c, d, x, 0.05)) {
                        wrong.push(format!("{name} {} {number}번 {:+.0} m: 레일이 없음", path.number, d - at));
                    }
                }
                let place = match number {
                    7 | 8 => 16.,
                    9 => 32.,
                    _ => 64.,
                };
                let (middle, wide) = yongsan_island(&c, at, place);
                let side = roads.platform_side(&c, &path, at).unwrap() * path.forward * c.layout_sign(at);
                if side != js::sign(middle - x) {
                    wrong.push(format!("{name} {} {number}번: 문이 섬의 반대쪽", path.number));
                }
                for half in HALF {
                    let gap = js::abs(middle - x) - wide / 2. - half;
                    if !(0.05..0.3).contains(&gap) {
                        wrong.push(format!("{name} {} {number}번: 섬까지 {gap:.2} m", path.number));
                    }
                }
            }
            println!("{name}: {seen:?}");
            assert!(seen.len() == 5 && seen.values().sum::<i32>() == 173, "{name} {seen:?}");
        }
        assert!(wrong.is_empty(), "{}: {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    }

    /// 용산에 드나드는 길은 본선에서 갈라져 본선으로 돌아올 때까지 튀지도 끊기지도 않는다.
    #[test]
    fn the_way_to_the_low_platforms_of_yongsan_never_jumps() {
        const STEP: f64 = 2.;
        /// 청량리의 시험과 같은 값.
        const JUMP: f64 = 0.75;
        let mut wrong = vec![];
        for (name, c) in views_of_yongsan() {
            let (roads, at) = (Roads::new(&c), yongsan(&c));
            let mut done = std::collections::HashSet::new();
            for path in intercity_paths(&c, &ROWS, None) {
                let Some(number) = path.berth.filter(|n| done.insert(*n)) else { continue };
                // 서울역에서 오는 열차가 본선을 떠나는 자리까지 본다.
                let mut last: Option<f64> = None;
                let (mut most, mut steps) = (0f64, 0);
                for s in js::through(-2050., 600., STEP) {
                    let d = at + s * c.dir;
                    if !(0. ..=c.length).contains(&d) || c.tunnel(d) {
                        last = None;
                        continue;
                    }
                    let Some(x) = ridden(&roads, &c, &path, d) else {
                        wrong.push(format!("{name} {number}번 {s:+.0} m: 선로가 끊김"));
                        last = None;
                        continue;
                    };
                    let jump = last.map_or(0., |l| js::abs(x - l));
                    if jump >= JUMP {
                        wrong.push(format!("{name} {number}번 {s:+.0} m: {jump:.2} m 튐"));
                    }
                    (most, steps, last) = (js::max(most, jump), steps + 1, Some(x));
                }
                println!("{name} {number}번: {steps}곳, 가장 크게 {most:.2} m");
                assert!(steps > 900, "{name} {number}번 {steps}");
            }
            assert_eq!(done.len(), 5, "{name}");
        }
        assert!(wrong.is_empty(), "{}: {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    }

    /// 용산에 서지 않고 지나는 열차의 본선도 북쪽의 구내에서 끊기거나 튀지 않는다. 역의 표가 끝나는 -650 m와 줄기의 표가 끝나는
    /// -1100 m 사이에 자리가 없어, 1호선 완행에서 보던 KTX가 거기서 사라졌다.
    #[test]
    fn trains_that_pass_yongsan_keep_their_road_through_the_north_yard() {
        const STEP: f64 = 2.;
        /// 위의 시험과 같은 값.
        const JUMP: f64 = 0.75;
        let mut wrong = vec![];
        for (name, c) in views_of_yongsan() {
            let (roads, at) = (Roads::new(&c), yongsan(&c));
            let mut done = std::collections::HashSet::new();
            for path in intercity_paths(&c, &ROWS, None) {
                let along = |q: Option<&Call>| q.map_or(0., |q| (q.at - at) * c.dir);
                let (one, two) = (along(path.calls.first()), along(path.calls.last()));
                if path.berth.is_some() || one.min(two) > -1400. || one.max(two) < 0. || !done.insert(path.forward > 0.) {
                    continue;
                }
                let mut last: Option<f64> = None;
                let (mut most, mut gone) = (0f64, vec![]);
                for s in js::through(-1300., -200., STEP) {
                    let x = ridden(&roads, &c, &path, at + s * c.dir);
                    if x.is_none() {
                        gone.push(s);
                    }
                    if let Some((x, l)) = x.zip(last) {
                        most = js::max(most, js::abs(x - l));
                    }
                    last = x;
                }
                println!("{name} {}: 빈 자리 {}곳, 가장 크게 {most:.2} m", path.number, gone.len());
                if let (Some(a), Some(z)) = (gone.first(), gone.last()) {
                    wrong.push(format!("{name} {} {a:+.0}~{z:+.0} m: 선로가 없는 자리 {}곳", path.number, gone.len()));
                }
                if most >= JUMP {
                    wrong.push(format!("{name} {}: {most:.2} m 튐", path.number));
                }
            }
            assert_eq!(done.len(), 2, "{name}");
        }
        assert!(wrong.is_empty(), "{}: {wrong:#?}", wrong.len());
    }

    /// 이틀 동안 용산에 열차가 서 있는 사이에 본선을 지나는 열차는 숨지 않고, 보이는 두 열차의 차체는 겹치지 않는다.
    #[test]
    fn trains_pass_those_that_stand_at_yongsan() {
        // 차체의 폭보다 조금 좁고, 차마다 끝을 조금 뺀 상자.
        const WIDE: f64 = 3.;
        const SHORT: f64 = 1.;
        let data = crate::seoul::network::Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in data.trunk("K1S") {
            let (at, plan) = (yongsan(&c), plan(&c, None));
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            let mut passed = std::collections::BTreeSet::new();
            let mut wrong = std::collections::BTreeSet::new();
            let mut slanted = 0;
            for t in (0..2 * 86400).step_by(5) {
                let sim = state(&c, &plan, t as f64, at);
                traffic.update(&sim, &[], None);
                let clock = intercity_clock(&sim);
                let shown: Vec<_> = traffic.trains().iter().filter_map(|t| Some((t, traffic.run(t.id)?))).collect();
                for (_, (stands, _)) in shown.iter().filter(|(_, (p, d))| p.berth.is_some() && js::abs(d - at) < 0.01) {
                    for path in traffic.paths().iter().filter(|p| p.berth.is_none() && p.forward == stands.forward) {
                        let Some(d) = position_on_day(&path.calls, path.forward, path.days, clock) else { continue };
                        if js::abs(d - at) > 150. {
                            continue;
                        }
                        passed.insert((stands.number, path.number));
                        if !shown.iter().any(|(_, (p, _))| p.calls == path.calls) {
                            wrong.insert(format!("{} 옆을 지나는 {}가 숨음", stands.number, path.number));
                        }
                    }
                }
                // 완행에서 비스듬한 선로를 지날 때도 편성의 가운데 차가 빠지지 않는다.
                for (train, (p, _)) in shown.iter().filter(|(_, (p, d))| p.berth.is_some() && js::abs(d - at) < 450.) {
                    slanted += 1;
                    if train.cars.windows(2).any(|w| w[1].car != w[0].car + 1) {
                        wrong.insert(format!("{}의 가운데 차가 빠짐", p.number));
                    }
                }
                for (i, (one, (p, _))) in shown.iter().enumerate() {
                    for (two, (q, _)) in shown[i + 1..].iter().filter(|(_, (q, _))| p.berth.or(q.berth).is_some()) {
                        let hit = one.cars.iter().any(|a| {
                            two.cars.iter().any(|b| {
                                let (dx, dz) = (b.position[0] - a.position[0], b.position[2] - a.position[2]);
                                let (sin, cos) = a.rotation[1].sin_cos();
                                let long = (p.kind.lengths()[a.car] + q.kind.lengths()[b.car]) / 2. - SHORT;
                                js::abs(dx * sin + dz * cos) < long && js::abs(dx * cos - dz * sin) < WIDE
                            })
                        });
                        if hit {
                            wrong.insert(format!("{}와 {}가 겹침", p.number, q.number));
                        }
                    }
                }
            }
            println!("용산 {:+}: 선 열차 옆을 지난 짝 {}: {passed:?}", c.dir, passed.len());
            assert!(slanted > 1000 && !passed.is_empty() && wrong.is_empty(), "{:+} {slanted} {} {wrong:#?}", c.dir, passed.len());
        }
    }

    /// 서울역 6번은 추정 배정이다. 배경 레일의 실제 마디, 2번으로 드는 급행과의
    /// 교차, 승강장 양끝 여유와 차체를 확인하고 본선의 2 m 검사도 양방향 그대로 한다.
    #[test]
    fn seoul_six_keeps_the_three_inbound_trains_on_the_low_platform_road() {
        use crate::seoul::city::{read, unzip};
        use crate::seoul::network::{Database, seoul_express};
        // mainline_islands::SEOUL의 6번 가까운 가장자리. z, x 순서.
        #[rustfmt::skip]
        const EDGE: [[f64; 2]; 24] = [
            [1049.9, -622.60], [1074.8, -622.69], [1099.8, -622.60], [1124.7, -622.23],
            [1149.7, -621.91], [1174.6, -621.56], [1199.6, -621.18], [1224.5, -620.84],
            [1249.4, -620.51], [1274.4, -620.20], [1299.3, -619.85], [1324.3, -619.47],
            [1349.2, -619.13], [1374.2, -619.00], [1399.1, -618.90], [1424.1, -618.81],
            [1449.0, -618.70], [1473.9, -618.63], [1498.9, -618.50], [1523.8, -618.38],
            [1548.8, -618.20], [1573.7, -617.77], [1598.7, -616.95], [1623.6, -615.45],
        ];
        let edge = |z: f64| {
            let i = EDGE.partition_point(|p| p[0] < z);
            let (a, b) = (EDGE[i - 1], EDGE[i]);
            mix(a[1], b[1], (z - a[0]) / (b[0] - a[0]))
        };
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let yards: std::collections::HashMap<String, Vec<[f64; 4]>> =
            serde_json::from_slice(&unzip("data/seoul-yards.bin").unwrap()).unwrap();
        let runs: Vec<_> = (4..=7).flat_map(|k| &yards[&format!("-3,{k}")]).collect();
        for w in SEOUL_UP.windows(2) {
            let [a, b] = [w[0], w[1]];
            assert!(runs.iter().any(|&&[x, z, u, v]| [[x, z], [u, v]] == [a, b] || [[u, v], [x, z]] == [a, b]), "{w:?}");
        }
        drop(yards);
        let mut cases = 0;
        for dir in [1., -1.] {
            let c = seoul_express(&db, dir);
            let roads = Roads::new(&c);
            let bare = Roads { room: f64::NEG_INFINITY, ..roads };
            let journey = plan(&c, None);
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            // 금요일에는 세 편성이 모두 운행한다. 실제 다른 열차도 지우지 않는다.
            let now = |t: f64, position: f64| {
                let mut sim = state(&c, &journey, t, position);
                sim.environment_start = (86400. - 32400.) * 1000.;
                sim
            };
            for number in ["1172", "136", "144"] {
                let index = traffic.paths().iter().position(|p| p.number == number && p.forward * dir < 0.).unwrap();
                let path = traffic.paths()[index].clone();
                let six = seoul_six(&c, &path).unwrap();
                let (bay, join) = (six.bay, six.join);
                let station = path.calls.last().unwrap();
                assert_eq!(station.at, bay);
                assert!(!station.pass);
                let mut other = path.clone();
                other.number = "504";
                assert!(seoul_six(&c, &other).is_none());
                other = path.clone();
                other.forward = -other.forward;
                assert!(seoul_six(&c, &other).is_none());
                other = path.clone();
                let mut calls = other.calls.to_vec();
                calls.pop();
                other.calls = Calls::new(calls, other.kind);
                assert!(seoul_six(&c, &other).is_none());
                let lengths = path.kind.lengths();
                let half = path.kind.formation_length() / 2.;
                assert!(!roads.abreast(&c, (&path, bay, half), (&path, bay, half)));
                // 경계를 사이에 두고 양쪽 끝을 바꿔 재도 정확히 제자리로 돌아온다.
                for start in [1., half / 2., half - 1.] {
                    let from = join + start * dir;
                    let to = six.along(&c, from, -half * dir).unwrap();
                    let back = six.along(&c, to, half * dir).unwrap();
                    assert!((back - from).abs() < 1e-6);
                }
                // 2번으로 옮겨 가는 건넘선의 남쪽에서는 급행도 본선을 쓴다.
                let shared = join + dir * 100.;
                assert!(six.rail.axis(shared).is_none());
                if dir < 0. {
                    let (_, signal_end) = roads.corridor(&c, &path).unwrap();
                    assert!(signal_end < join);
                    assert!(roads.fouls(&c, &path, shared));
                    assert!(roads.keep_apart(&c, &path, shared, &now(station.time, shared), None, 0., None).is_none());
                }
                let mut trail: Vec<[f64; 2]> = vec![];
                let (mut jumps, mut peak, mut steps) = (0, 0.0_f64, 0);
                for t in js::through(-10., 520., 2.) {
                    let d = bay + t * dir;
                    let x = ridden(&bare, &c, &path, d).unwrap();
                    let shown = ridden(&roads, &c, &path, d);
                    let p = c.place(d, x * c.layout_sign(d), roads.level(&c, &path, d));
                    let f = c.frame(d);
                    let apart = js::hypot(&[p.x - f.x, p.z - f.z]);
                    if dir > 0. {
                        assert_eq!(shown.is_some(), apart >= roads.room, "{number} t={t} apart={apart}");
                    } else {
                        assert_eq!(shown, Some(x));
                    }
                    if let [.., r, q] = trail[..] {
                        let delta = (p.x - 2. * q[0] + r[0]) * p.dz - (p.z - 2. * q[1] + r[1]) * p.dx;
                        peak = peak.max(delta.abs());
                        jumps += usize::from(delta.abs() >= 0.75);
                        steps += 1;
                    }
                    trail.push([p.x, p.z]);
                }
                println!("SIX_ENTRY dir={dir:+} train={number} join={:.3} checks={steps} peak={peak:.4} jumps={jumps}", (join - bay) * dir);
                assert_eq!(jumps, 0);
                // 6번 섬과 차체를 선로 길이로 대조한다. 끝 차의 끝은 대차보다 바깥이므로 연결면까지 본다.
                let centre = six.centre(&c, bay).unwrap();
                let car = |run: f64| {
                    let d = six.rail.along(centre, run * path.forward).unwrap();
                    let x = ridden(&roads, &c, &path, d).unwrap();
                    c.place(d, x * c.layout_sign(d), roads.level(&c, &path, d))
                };
                let (front, middle, tail) = (car(half), car(0.), car(-half));
                let margin = (front.z - 1049.9).min(1623.6 - tail.z);
                assert!(margin > 0. && (middle.z - 1426.6).abs() < 0.1);
                assert!((middle.x + 620.5).abs() < 0.1 && (middle.y - 27.5).abs() < 0.1);
                // 실제 표시된 호차별 두 시점을 비교한다. 속도 상한은 이 셈과 독립인 원표 종거리에서 읽는다.
                // 관측차는 전철 승강장의 근처에 세워 둔다. 통상 거리 안으로 들어오기 전은 표본 수에서 뺀다.
                let observer = bay - if dir > 0. { 20. } else { 50. };
                let planned = |t: f64| intercity_position(&path.calls, path.forward, t).unwrap();
                let speed = |t: f64| (planned(t + 0.1) - planned(t - 0.1)).abs() / 0.2;
                let (mut pairs, mut losses, mut leaps, mut peak) = (0, 0, 0, 0.0_f64);
                let mut old: Vec<CarPose> = vec![];
                for tick in -1000..=0 {
                    let t = station.time + f64::from(tick) * 0.1;
                    if (planned(t) - join) * dir > 10. {
                        continue;
                    }
                    traffic.update(&now(t, observer), &[], None);
                    let active = traffic.trains().iter().find(|train| train.id == TrainId::Road(index));
                    let next = active.map_or(&[][..], |train| train.cars.as_slice());
                    let limit = 0.1 * speed(t - 0.1).max(speed(t)) + 0.5 * 1.6 * 0.1 * 0.1 + 0.10;
                    for p in &old {
                        let Some(q) = next.iter().find(|q| q.car == p.car) else {
                            losses += 1;
                            continue;
                        };
                        let delta: [f64; 3] = std::array::from_fn(|k| q.position[k] - p.position[k]);
                        let travel = js::hypot(&delta);
                        peak = peak.max(travel);
                        if !travel.is_finite() || travel > limit {
                            if leaps == 0 {
                                println!("SIX_LEAP {dir:+} {number} t={t:.1} car={} moved={travel:.4} max={limit:.4}", p.car);
                            }
                            leaps += 1;
                        }
                        pairs += 1;
                    }
                    old.clear();
                    old.extend_from_slice(next);
                }
                println!("SIX_SPEED dir={dir:+} train={number} pairs={pairs} peak={peak:.4} loss={losses} jumps={leaps}");
                assert!(pairs > 0 && losses == 0 && leaps == 0);
                let mut least = f64::INFINITY;
                let mut previous: Option<Vec<CarPose>> = None;
                for dt in [-16., -15., 0., 15., 16., 79., 80.] {
                    let sim = now(station.time + dt, observer);
                    assert_eq!(intercity_clock(&sim).day, 5);
                    traffic.update(&sim, &[], None);
                    let mut seen = traffic.trains().iter().filter(|train| train.id == TrainId::Road(index));
                    let train = seen.next().unwrap_or_else(|| panic!("{dir} {number} {dt}"));
                    assert!(seen.next().is_none());
                    assert_eq!(train.cars.len(), lengths.len(), "{dir} {number} {dt}");
                    if dt == 0. {
                        let (mut axle, mut door, mut gap) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
                        let (mut bogies, mut doors) = (0, 0);
                        let mut ends = [f64::INFINITY; 2];
                        for pose in &train.cars {
                            let i = pose.car;
                            // train/express/{ktx,mugunghwa}.rs의 각 단부·중간차 대차와 출입문.
                            let (axles, openings, width) = match (path.kind, i) {
                                (IntercityKind::Ktx, 0 | 19) => ([-5.71, 8.51], &[][..], 2.904),
                                (IntercityKind::Ktx, 1 | 18) => ([-7.93, 10.85], &[-5.95][..], 2.904),
                                (IntercityKind::Ktx, _) => ([-9.35, 9.35], &[-6.6][..], 2.904),
                                (IntercityKind::Mugunghwa, 0) => ([-4.95, 4.95], &[][..], 3.2),
                                (IntercityKind::Mugunghwa, _) => ([-7.95, 7.95], &[-10.97, 10.97][..], 3.2),
                                _ => unreachable!(),
                            };
                            let turn = if i > 9 { -1. } else { 1. };
                            let (sin, cos) = js::sin_cos(pose.rotation[1]);
                            let point = |run: f64, side: f64| [
                                pose.position[0] + run * sin + side * cos,
                                pose.position[2] + run * cos - side * sin,
                            ];
                            let inside = |z: f64| (z - 1049.9).min(1623.6 - z);
                            for sign in [-1., 1.] {
                                for side in [-width / 2., width / 2.] {
                                    let [_, z] = point(sign * lengths[i] / 2., side);
                                    ends[0] = ends[0].min(z - 1049.9);
                                    ends[1] = ends[1].min(1623.6 - z);
                                }
                            }
                            for a in axles {
                                axle = axle.min(inside(point(turn * a, 0.)[1]));
                                bogies += 1;
                            }
                            for &a in openings {
                                let [x, z] = point(turn * a, width / 2.);
                                assert!(inside(z) > 0.);
                                gap = gap.min(edge(z) - x);
                                door = door.min(inside(z));
                                doors += 1;
                            }
                        }
                        println!("SIX_LIMITS {dir:+} {number} front={:.3} tail={:.3} bogies={bogies} axle={axle:.3} doors={doors} door={door:.3} side={gap:.3}", ends[0], ends[1]);
                        assert_eq!(bogies, lengths.len() * 2);
                        assert_eq!(doors, if lengths.len() == 20 { 18 } else { 12 });
                        assert!(ends.into_iter().all(|m| m > 0.) && axle > 0. && door > 0. && gap > 0.);
                    }
                    for (i, pose) in train.cars.iter().enumerate() {
                        assert_eq!(pose.car, i);
                        if i > 0 {
                            let q = train.cars[i - 1].position;
                            let pitch = js::hypot(&[q[0] - pose.position[0], q[2] - pose.position[2]]);
                            assert!((pitch - (lengths[i - 1] + lengths[i]) * 0.5).abs() < 0.1, "{dir} {number} {dt} {i} {pitch}");
                        }
                        if dt >= -15. {
                            let run = half - lengths[..i].iter().sum::<f64>() - lengths[i] * 0.5;
                            let p = car(run);
                            let offset = js::hypot(&[p.x - pose.position[0], p.z - pose.position[2]]);
                            assert!(offset < 0.1, "{dir} {number} {dt} {i} {offset}");
                            least = least.min(js::hypot(&[p.x - c.frame(bay).x, p.z - c.frame(bay).z]));
                        }
                    }
                    if dt >= -15. {
                        if let Some(last) = &previous {
                            assert_eq!(&train.cars, last);
                        }
                        previous = Some(train.cars.clone());
                    }
                }
                assert!(least > ABREAST);
                traffic.update(&now(station.time + 80.1, observer), &[], None);
                assert!(!traffic.trains().iter().any(|train| train.id == TrainId::Road(index)));
                assert_eq!(traffic.paths()[index], path);
                println!("SIX_STOP dir={dir:+} train={number} cars={} centre=({:.3},{:.3},{:.3}) z={:.3}..{:.3} margin={margin:.3} from_bay={least:.3}", lengths.len(), middle.x, middle.y, middle.z, front.z, tail.z);
                cases += 1;
            }
        }
        assert_eq!(cases, 6);
    }

    /// 서울 급행에서 보아도 간선열차는 완행에서 본 것과 같은 본선을 달리고, 안양과 수원에서는 낮은 섬 쪽으로 문을 연다.
    #[test]
    fn the_seoul_express_sees_the_mainline_trains_on_the_mains() {
        use crate::seoul::map::l1::trunk_pair;
        use crate::seoul::network::{Database, departure, seoul_express};
        use std::sync::Arc;
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let local = |dir: f64| {
            let start = if dir > 0. { 0 } else { data.route("K1S").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1S", start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        };
        let at = |c: &Course, name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
        let point = |c: &Course, d: f64, x: f64| {
            let p = c.place(d, x * c.layout_sign(d), 0.);
            [p.x, p.z]
        };
        // 장항선의 열차는 두정 북쪽에서 완행의 선로로 옮긴다.
        let path = |c: &Course, traffic: &IntercityTraffic, way: f64| {
            let on = |p: &&Path| p.forward == way && !p.via_gm && p.kind != IntercityKind::Cheongchun && !to_janghang(c, p);
            traffic.paths().iter().find(on).unwrap().clone()
        };
        // 완행의 하행에서 본 본선의 하행과 상행.
        let map = local(1.);
        let (traffic, roads) = (IntercityTraffic::new(&map).unwrap(), Roads::new(&map));
        let mains = [1., -1.].map(|way| {
            let path = path(&map, &traffic, way);
            let all = js::upto(0., at(&map, "천안") + 100., 2.);
            all.filter_map(|d| roads.axis(&map, &path, d).map(|x| point(&map, d, x))).collect::<Vec<_>>()
        });
        // 열차의 옆으로 잰 거리. 그 옆에 완행에서 본 본선이 없으면 무한대다.
        let off = |road: &[[f64; 2]], c: &Course, d: f64, x: f64| {
            let ([px, pz], f) = (point(c, d, x), c.frame(d));
            let near = road.iter().map(|q| (q[0] - px, q[1] - pz)).filter(|(x, z)| js::abs(x * f.dx + z * f.dz) < 1.5);
            near.map(|(x, z)| js::abs(x * f.dz - z * f.dx)).fold(f64::INFINITY, f64::min)
        };
        let mut wrong = vec![];
        for (dir, c) in [(1., seoul_express(&data, 1.)), (-1., seoul_express(&data, -1.)), (-1., local(-1.))] {
            let (traffic, roads) = (IntercityTraffic::new(&c).unwrap(), Roads::new(&c));
            let (a, z) = (at(&c, "서울역"), at(&c, "천안"));
            // 맞은편 급행이 달리는 선로.
            let facing: Vec<_> = if is_limited(&c) {
                let back = seoul_express(&data, -dir);
                js::upto(js::min(at(&back, "서울역"), at(&back, "천안")), js::max(at(&back, "서울역"), at(&back, "천안")), 2.).map(|d| point(&back, d, 0.)).collect()
            } else {
                vec![]
            };
            for way in [1., -1.] {
                let (path, down) = (path(&c, &traffic, way), way * dir > 0.);
                let mut rows: Vec<(String, [usize; 5], f64)> = vec![];
                for d in js::upto(js::min(a, z), js::max(a, z), 10.) {
                    let st = c.nearest(d);
                    // 건넘선 앞뒤를 따로 센다.
                    let part = format!("{}{} {}", if is_limited(&c) { "" } else { "완행 " }, st.stop.name, if (d - st.d) * dir < 0. { "북쪽" } else { "남쪽" });
                    if rows.last().is_none_or(|r| r.0 != part) {
                        rows.push((part.clone(), [0; 5], 0.));
                    }
                    let row = rows.last_mut().unwrap();
                    row.1[0] += 1;
                    let own = off(&mains[usize::from(!down)], &c, d, 0.) < 1.;
                    let Some(x) = roads.axis(&c, &path, d) else {
                        // 급행이 바로 그 선로에 있거나 완행에서도 그리지 않는 곳만 비운다.
                        row.1[if own { 2 } else { 3 }] += 1;
                        if !own && part.contains("완행 구로") {
                            let (at, main) = ((d - st.d) * dir, mains_at_guro(&c, d).map(|m| m[usize::from(!down)]));
                            println!("빔 {dir:+} {way:+} {at:+.0} m: 본선 {main:.1?}, 맞은편 {:.1} m 높이 {:.1}", gap_at(&c, d), c.beside(d));
                        }
                        // 급행의 맞은편 선로가 본선이면 마주 오는 간선열차가 거기 있어야 한다.
                        let gap = gap_at(&c, d);
                        if way < 0. && is_limited(&c) && js::abs(gap) >= 3.6 && off(&mains[usize::from(!down)], &c, d, gap) < 1. {
                            row.1[4] += 1;
                            if row.1[4] % 10 == 1 {
                                wrong.push(format!("{dir:+} {way:+} {d:.0} m {part}: 맞은편 본선 {gap:.1} m가 비어 있음"));
                            }
                        }
                        continue;
                    };
                    row.1[1] += 1;
                    let far = off(&mains[usize::from(!down)], &c, d, x);
                    // 노량진과 대방 사이에서는 본선과 완행 선로가 높이를 달리해 엇갈린다.
                    let level = roads.level(&c, &path, d);
                    let aside = trunk_pair(&c, d).iter().filter(|l| js::abs(l[1] - level) < 3.).map(|l| js::abs(l[0] - x)).fold(f64::INFINITY, f64::min);
                    if far < 50. {
                        row.2 = js::max(row.2, far);
                    }
                    // 줄기가 바뀌는 곳에서는 `trunk_pair`가 급행의 두 선로다. 거기서는 맞은편 급행의 선로에 있어야 한다.
                    let aside = if is_limited(&c) && under(&c, d).is_none() && off(&facing, &c, d, x) < 1. { f64::INFINITY } else { aside };
                    if (1. ..50.).contains(&far) || !c.tunnel(d) && aside < 2. {
                        row.1[4] += 1;
                        if row.1[4] % 10 != 1 {
                            continue;
                        }
                        let (from, pair) = ((d - st.d) * dir, trunk_pair(&c, d).map(|l| l[0]));
                        wrong.push(format!("{dir:+} {way:+} {part} {from:+.0} m: 본선에서 {far:.1} m, 완행 선로에서 {aside:.1} m ({x:.1}, 완행 {pair:.1?})"));
                    }
                }
                for (part, [all, shown, own, none, bad], far) in rows {
                    // 완행 옆의 본선은 구로와 수원의 앞뒤에서도 끊기지 않는다.
                    if none > 0 && (part.contains("완행 구로") || part.contains("완행 수원")) {
                        wrong.push(format!("{dir:+} {way:+} {part}: {all}곳 가운데 {none}곳이 비어 있음"));
                    }
                    println!("본선 {dir:+} {way:+} {part}: {all}곳, 그림 {shown}, 제 선로 {own}, 빔 {none}, 틀림 {bad}, 가장 먼 곳 {far:.2} m");
                }
            }
        }
        for (label, c) in [("완행", local(1.)), ("완행", local(-1.)), ("급행", seoul_express(&data, 1.)), ("급행", seoul_express(&data, -1.))] {
            let (traffic, roads) = (IntercityTraffic::new(&c).unwrap(), Roads::new(&c));
            for (name, way) in ["안양", "수원"].into_iter().flat_map(|n| [(n, 1.), (n, -1.)]) {
                let (path, d) = (path(&c, &traffic, way), at(&c, name));
                let (x, side) = (roads.axis(&c, &path, d), roads.platform_side(&c, &path, d));
                let pair = trunk_pair(&c, d);
                // 낮은 섬은 본선과 같은 방향의 완행 선로 사이에 있다.
                let want = x.map(|x| js::sign(pair[usize::from(way * c.dir < 0.)][0] - x) * c.layout_sign(d) * way);
                println!("문 {label} {:+} {name} {way:+}: 본선 {x:.1?}, 완행 {pair:.1?}, 문 {side:?}, 섬 {want:?}", c.dir);
                if side != want || x.is_none() && (label == "완행" || way < 0.) {
                    wrong.push(format!("{label} {:+} {name} {way:+}: 문 {side:?}, 섬 {want:?}", c.dir));
                }
            }
        }
        assert!(wrong.is_empty(), "{}곳 {:#?}", wrong.len(), wrong);
    }

    /// 완행이 구로 남쪽의 고가로 본선에서 멀리 떨어졌다가 돌아오는 동안에도 간선열차는 끊기지 않고, 차 사이는 제 길이다. 경인선에서는
    /// 본선이 60 m 옆으로 멀어지는 데서 열차가 사라졌다. 레일은 그 뒤로도 그린다.
    #[test]
    fn mainline_trains_stay_whole_past_the_viaducts_of_guro() {
        use crate::seoul::network::{Database, departure};
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong = vec![];
        for (key, dir) in [("K1S", 1.), ("K1S", -1.), ("K1", 1.), ("K1", -1.)] {
            let start = if dir > 0. { 0 } else { data.route(key).stops.len() - 1 };
            let (local, tracks) = departure(&data, key, start, dir, None, None);
            let c = Course::new(&local.line, dir, &tracks);
            let (journey, roads, j) = (plan(&c, None), Roads::new(&c), guro_bounds(&c).unwrap());
            // 경인선은 돌아오지 않으므로 표가 끝나는 데까지만 보고, 구내 쪽으로만 20 m를 더 본다.
            let (leaves, far) = (key == "K1", j.start + 410. * dir);
            let [a, b] = if !leaves { [j.a, j.b] } else if dir > 0. { [j.a, far] } else { [far, j.b] };
            let [from, to] = [a - if leaves && dir < 0. { 0. } else { 20. }, b + if leaves && dir > 0. { 0. } else { 20. }];
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            for way in [1., -1.] {
                let path = traffic.paths().iter().find(|p| p.forward == way && p.kind != IntercityKind::Cheongchun).unwrap();
                let (mut last, mut bare, mut far) = (None::<[f64; 2]>, 0, 0f64);
                for d in js::upto(from, to, 2.) {
                    let Some(x) = roads.axis(&c, path, d) else {
                        (last, bare) = (None, bare + 1);
                        continue;
                    };
                    far = far.max(x.abs());
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    if let Some(q) = last.replace([p.x, p.z]).filter(|q| js::hypot(&[p.x - q[0], p.z - q[1]]) > 3.) {
                        wrong.push(format!("{key} {dir:+} {way:+} {:+.0} m: {q:.1?}에서 [{:.1}, {:.1}]로 뜀", (d - j.start) * dir, p.x, p.z));
                    }
                }
                println!("구로 남쪽 {key} {dir:+} {way:+}: 빔 {bare}, 가장 먼 곳 {far:.1} m");
                if bare > 0 || far < 100. {
                    wrong.push(format!("{key} {dir:+} {way:+}: 2 m마다 {bare}곳이 비어 있음, 가장 먼 곳 {far:.1} m"));
                }
            }
            // 갈림의 두 끝 사이에 있는 차만 잰다.
            let ends = [a, b].map(|d| c.frame(d));
            let inside = |p: [f64; 3]| {
                let [a, b] = [&ends[0], &ends[1]].map(|f| (p[0] - f.x) * f.dx + (p[2] - f.z) * f.dz);
                a > 0. && b < 0.
            };
            let (mut looked, mut worst) = (0, 0f64);
            // 경인선은 구간이 짧아 더 자주 본다.
            for t in (0..86400).step_by(if leaves { 10 } else { 30 }) {
                traffic.update(&state(&c, &journey, t as f64, (a + b) / 2.), &[], None);
                for train in traffic.trains() {
                    let lengths = train.kind.lengths();
                    for w in train.cars.windows(2).filter(|w| w.iter().all(|car| inside(car.position))) {
                        let ([a, b], [p, q]) = ([w[0].car, w[1].car], [w[0].position, w[1].position]);
                        let off = js::hypot(&[p[0] - q[0], p[2] - q[2]]) - (lengths[a] + lengths[b]) / 2.;
                        (looked, worst) = (looked + 1, worst.max(off.abs()));
                        if b != a + 1 || off.abs() > 0.5 {
                            wrong.push(format!("{key} {dir:+} {:?} {t}초: {a}호차와 {b}호차 사이가 {off:+.1} m 어긋남", train.id));
                        }
                    }
                }
            }
            println!("구로 남쪽 {key} {dir:+}: 차 사이 {looked}곳, 가장 어긋난 곳 {worst:.2} m");
            assert!(looked > 1000, "{looked}");
        }
        assert!(wrong.is_empty(), "{}곳 {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    }

    /// 서울 급행이 달리는 두 본선은 신도림과 신길에서 배치의 간격이 3.6 m보다 좁지만 땅에서는 더 떨어져 있다. 마주 오는 간선열차는
    /// 거기서도 끊기지 않고, 지도의 중심선(레일)에 있고, 급행과 겹치지 않는다.
    #[test]
    fn oncoming_trains_stay_beside_the_seoul_express_at_sindorim_and_singil() {
        use crate::seoul::map::centre::{across, centre};
        use crate::seoul::network::{Database, seoul_express};
        /// 구내의 중심선 시험(centre.rs)과 같은 값.
        const RAIL: f64 = 0.3;
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong = vec![];
        for dir in [1., -1.] {
            let c = seoul_express(&data, dir);
            let (journey, roads) = (plan(&c, None), Roads::new(&c));
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            let path = traffic.paths().iter().find(|p| p.forward < 0. && !p.via_gm && p.kind != IntercityKind::Cheongchun).unwrap().clone();
            let road = centre("gyeongbu", if dir > 0. { "main1-up" } else { "main1-down" });
            // 역에서 남쪽으로 잰 구간과, 급행을 세워 두고 볼 자리.
            for (name, [from, to], stand) in [("구로", [-1400., -120.], -1000.), ("신길", [-300., 100.], -50.)] {
                let st = c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
                let (mut bare, mut least, mut most) = (0, f64::INFINITY, 0f64);
                let mut last: Option<[f64; 2]> = None;
                for t in js::upto(from, to, 2.) {
                    let d = st + t * dir;
                    let Some(x) = roads.axis(&c, &path, d) else {
                        (last, bare) = (None, bare + 1);
                        continue;
                    };
                    let (me, p) = (c.frame(d), c.place(d, x * c.layout_sign(d), 0.));
                    let apart = js::hypot(&[p.x - me.x, p.z - me.z]);
                    least = least.min(apart);
                    if apart < roads.room {
                        wrong.push(format!("{dir:+} {name} {t:+.0} m: 급행에서 {apart:.2} m"));
                    }
                    match across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]) {
                        Some((_, off)) => most = most.max(js::abs(off)),
                        None => wrong.push(format!("{dir:+} {name} {t:+.0} m: 옆에 중심선이 없음")),
                    }
                    if let Some(q) = last.replace([p.x, p.z]).filter(|q| js::hypot(&[p.x - q[0], p.z - q[1]]) > 3.) {
                        wrong.push(format!("{dir:+} {name} {t:+.0} m: {q:.1?}에서 [{:.1}, {:.1}]로 뜀", p.x, p.z));
                    }
                }
                println!("마주 옴 {dir:+} {name}: 빔 {bare}, 급행에서 {least:.2} m, 중심선에서 {most:.2} m");
                if bare > 0 || most > RAIL {
                    wrong.push(format!("{dir:+} {name}: 2 m마다 {bare}곳이 비어 있음, 중심선에서 {most:.2} m"));
                }
                // 그 구간에 있는 차는 빠짐없이 보이고, 서 있는 급행에 닿지 않는다.
                let ends = [from, to].map(|t| c.frame(st + t * dir));
                let inside = |p: [f64; 3]| {
                    let [a, b] = [&ends[0], &ends[1]].map(|f| ((p[0] - f.x) * f.dx + (p[2] - f.z) * f.dz) * dir);
                    a > 0. && b < 0.
                };
                let at = st + stand * dir;
                let me: Vec<Frame> = js::through(-c.half_train, c.half_train, 5.).map(|u| c.frame(at + u)).collect();
                let (mut looked, mut met, mut near) = (0, None::<i32>, f64::INFINITY);
                for t in (0..86400).step_by(10) {
                    traffic.update(&state(&c, &journey, f64::from(t), at), &[], None);
                    for train in traffic.trains() {
                        if traffic.run(train.id).is_none_or(|r| r.0.forward > 0.) {
                            continue;
                        }
                        for car in train.cars.iter().filter(|car| inside(car.position)) {
                            let [x, _, z] = car.position;
                            let close = me.iter().map(|p| js::hypot(&[p.x - x, p.z - z])).fold(f64::INFINITY, f64::min);
                            if close < 6. {
                                met.get_or_insert(t);
                            }
                            near = near.min(close);
                        }
                        for w in train.cars.windows(2).filter(|w| w.iter().all(|car| inside(car.position))) {
                            looked += 1;
                            if w[1].car != w[0].car + 1 {
                                wrong.push(format!("{dir:+} {name} {t}초: {}호차와 {}호차 사이가 비어 있음", w[0].car, w[1].car));
                            }
                        }
                    }
                }
                println!("마주 옴 {dir:+} {name}: 차 사이 {looked}곳, 가장 가까운 차 {near:.2} m, 처음 만난 때 {met:?}초");
                if looked < 100 || met.is_none() || near < ABREAST - 0.05 {
                    wrong.push(format!("{dir:+} {name}: 차 사이 {looked}곳, 가장 가까운 차 {near:.2} m, 만난 때 {met:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}곳 {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    }
    #[test]
    fn guro_inbound_seam_and_daebang_crossing_follow_the_drawn_mains() {
        use crate::seoul::network::{Database, departure};
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (local, tracks) = departure(&data, "K1", data.route("K1").stops.len() - 1, -1., None, None);
        let c = Course::new(&local.line, -1., &tracks);
        let j = guro_bounds(&c).unwrap();
        let yard = guro_layout(&c, j.start - 145.).unwrap();
        let roads = guro_mains(&c).unwrap();
        for i in 0..2 {
            let ground = |t, x| {
                let d = j.start - t;
                c.place(d, x * c.layout_sign(d), 0.)
            };
            let a = ground(145., yard.positions[GURO_MAINS[i]]);
            let b = ground(150., roads[i].axis(j.start - 150.).unwrap());
            let mut previous = a;
            for t in js::through(145.25, 150., 0.25) {
                let [x, y] = mains_at_guro(&c, j.start - t).unwrap()[i];
                let p = ground(t, x);
                let f = (t - 145.) / 5.;
                let error = js::hypot(&[p.x - mix(a.x, b.x, f), p.z - mix(a.z, b.z, f)]);
                assert!(error < 0.3 && js::hypot(&[p.x - previous.x, p.z - previous.z]) < 0.5, "{i} {t} {error}");
                assert!((p.y + y - mix(a.y, roads[i].level(j.start - 150.).unwrap(), f)).abs() < 0.01);
                previous = p;
            }
        }
        let station = c.stations.iter().find(|s| s.stop.name == "대방").unwrap().d;
        for i in [2, 3] {
            let (mut last, mut raw, mut physical) = (None::<[f64; 2]>, 0f64, 0f64);
            for t in js::through(100., 600., 1.) {
                let d = station + t;
                let x = open_roads(&c, d).unwrap()[i][0];
                let (a, b) = (c.frame(d), c.place(d, x * c.layout_sign(d), 0.));
                let ground = (b.z - a.z) * a.dx - (b.x - a.x) * a.dz;
                if let Some([z, g]) = last.replace([x, ground]) {
                    raw = raw.max((x - z).abs());
                    physical = physical.max((ground - g).abs());
                }
            }
            println!("대방 북쪽 K1 상행 {i}번 축, 1 m마다 배치 {raw:.3} m, 땅 {physical:.3} m");
            assert!(physical < 0.6);
        }
    }

    /// 경부 본선은 대방의 북쪽에서 완행의 7 m 밑을 비껴 지난다. 간선열차는 거기서 끊기지 않고 차도 빠지지 않는다. 높이가 비슷한데 완행과
    /// 겹치는 자리에서는 그대로 숨는다.
    #[test]
    fn mainline_trains_pass_under_the_locals_at_daebang() {
        use crate::seoul::network::{Database, departure};
        const FROM: f64 = -600.;
        const TO: f64 = -100.;
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong = vec![];
        for (key, dir) in [("K1S", 1.), ("K1S", -1.), ("K1", 1.), ("K1", -1.)] {
            let start = if dir > 0. { 0 } else { data.route(key).stops.len() - 1 };
            let (local, tracks) = departure(&data, key, start, dir, None, None);
            let c = Course::new(&local.line, dir, &tracks);
            let (journey, roads) = (plan(&c, None), Roads::new(&c));
            let bare = Roads { room: f64::NEG_INFINITY, ..roads };
            let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            for way in [1., -1.] {
                let path = traffic.paths().iter().find(|p| p.forward == way && !p.via_gm && p.kind != IntercityKind::Cheongchun).unwrap();
                // 완행의 두 선로 가운데 `room`보다 가까운 것과의 높이차. 없으면 무한대다.
                let above = |d: f64, x: f64| {
                    let y = roads.level(&c, path, d);
                    let tracks = [[0., 0.], [gap_at(&c, d), c.beside(d)]];
                    tracks.into_iter().filter(|r| js::abs(r[0] - x) < roads.room).map(|r| js::abs(r[1] - y)).fold(f64::INFINITY, f64::min)
                };
                let (mut empty, mut crossed, mut low) = (0, 0, f64::INFINITY);
                for t in js::upto(FROM, TO, 2.) {
                    let d = at("대방") + t * dir;
                    let Some(x) = roads.axis(&c, path, d) else {
                        empty += 1;
                        continue;
                    };
                    let high = above(d, x);
                    if high.is_finite() {
                        (crossed, low) = (crossed + 1, low.min(high));
                    }
                }
                println!("대방 북쪽 {key} {dir:+} {way:+}: 빔 {empty}, 엇갈림 {crossed}곳, 높이차 {low:.2} m부터");
                if empty > 0 || crossed == 0 || low < 4.5 {
                    wrong.push(format!("{key} {dir:+} {way:+}: 2 m마다 {empty}곳이 비어 있음, 엇갈림 {crossed}곳, 높이차 {low:.2} m"));
                }
                let [a, b] = [at("남영") - 300. * dir, at("신길")];
                for d in js::upto(js::min(a, b), js::max(a, b), 2.) {
                    let Some(x) = bare.axis(&c, path, d) else { continue };
                    if above(d, x) < 4.5 && roads.axis(&c, path, d).is_some() {
                        wrong.push(format!("{key} {dir:+} {way:+} {d:.0} m: 완행과 겹치는데 보임"));
                    }
                }
            }
            let ends = [FROM, TO].map(|t| c.frame(at("대방") + t * dir));
            let inside = |p: [f64; 3]| {
                let [a, b] = [&ends[0], &ends[1]].map(|f| ((p[0] - f.x) * f.dx + (p[2] - f.z) * f.dz) * dir);
                a > 0. && b < 0.
            };
            let mut looked = 0;
            for t in (0..86400).step_by(20) {
                traffic.update(&state(&c, &journey, f64::from(t), at("대방") - 250. * dir), &[], None);
                for train in traffic.trains() {
                    for w in train.cars.windows(2).filter(|w| w.iter().all(|car| inside(car.position))) {
                        looked += 1;
                        if w[1].car != w[0].car + 1 {
                            wrong.push(format!("{key} {dir:+} {:?} {t}초: {}호차와 {}호차 사이가 비어 있음", train.id, w[0].car, w[1].car));
                        }
                    }
                }
            }
            println!("대방 북쪽 {key} {dir:+}: 차 사이 {looked}곳");
            assert!(looked > 100, "{key} {dir:+}: {looked}");
        }
        assert!(wrong.is_empty(), "{}곳 {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    }

    /// 장항선 1271·1272는 아산과 온양온천 사이에서 탕정의 두 본선을 지난다.
    /// 위치를 아는 것과 전철이 이미 쓰는 선로에 간선열차를 표시하는 것은 따로 본다.
    #[test]
    fn janghang_uses_the_two_through_roads_at_tangjeong() {
        use crate::seoul::network::{Database, departure, seoul_express};
        use std::sync::Arc;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let route = db.route("K1S");
        let index = route.stops.iter().position(|st| st.code == "P173").unwrap();
        assert_eq!(route.sections.as_ref().unwrap()[index], "PTTP");
        for (dir, limited) in [(1., false), (-1., false), (1., true), (-1., true)] {
            let c = if limited {
                seoul_express(&db, dir)
            } else {
                let start = if dir > 0. { 0 } else { route.stops.len() - 1 };
                let (plan, tracks) = departure(&db, "K1S", start, dir, None, None);
                Arc::new(Course::new(&plan.line, dir, &tracks))
            };
            let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let mid = at("P173");
            let a = (at("P172") + mid) / 2.;
            let b = (at("P174") + mid) / 2.;
            let (enter, leave) = (a.min(b), a.max(b));
            let roads = Roads::new(&c);
            let bare = Roads { room: f64::NEG_INFINITY, ..roads };
            let paths = intercity_paths(&c, &ROWS, None);
            let excluded = paths.iter().find(|p| !p.via_gm && !to_janghang(&c, p)).unwrap();
            assert!(c.nearest(mid).siding.is_none());
            for (run, way) in [("1271", 1.), ("1272", -1.)] {
                let path = paths.iter().find(|p| p.number == run).unwrap();
                assert_eq!(path.forward * dir, way);
                let row = path.row().unwrap();
                assert_eq!(row.line, "장항선");
                assert!(!row.stops.iter().any(|s| s.0 == "탕정"));
                for name in ["아산", "온양온천"] {
                    assert!(row.stops.iter().any(|s| s.0 == name));
                }
                let (mut samples, mut hidden) = (0, 0);
                let (mut peak, mut jump) = (0f64, 0f64);
                let mut trail = Vec::<[f64; 3]>::new();
                let point = |d| {
                    let x = ridden(&bare, &c, path, d).unwrap_or_else(|| panic!("{run} {dir:+} {d}"));
                    let p = c.place(d, x * c.layout_sign(d), bare.level(&c, path, d));
                    ([p.x, p.y, p.z], p.dx, p.dz)
                };
                // 양쪽 이음 너머까지 기존 전체 검사와 같은 2m 보폭, 0.75m 횡방향 한도.
                for d in js::upto(enter - 8., leave + 8., 2.) {
                    if c.nearest(d).stop.code == "P173" {
                        samples += 1;
                        let x = if path.forward > 0. { 0. } else { gap_at(&c, d) };
                        assert_eq!(ridden(&bare, &c, path, d), Some(x));
                        assert!(ridden(&bare, &c, excluded, d).is_none());
                        if ridden(&roads, &c, path, d).is_none() { hidden += 1 }
                    }
                    let (p, dx, dz) = point(d);
                    if let [.., r, q] = trail[..] {
                        let off = (p[0] - 2. * q[0] + r[0]) * dz - (p[2] - 2. * q[2] + r[2]) * dx;
                        let step = ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
                        assert!(off.abs() < 0.75 && step < 3., "{run} {dir:+} {d} {off} {step}");
                        (peak, jump) = (peak.max(off.abs()), jump.max(step));
                    }
                    trail.push(p);
                }
                assert!(samples > 0);
                assert_eq!(hidden, samples, "기존 전철과 같은 선로에 배경 열차를 놓음");
                println!("TANGJEONG dir={dir:+} express={limited} run={run} samples={samples} hidden={hidden} off={peak:.6} step={jump:.6} enter={enter:.3} xyz={:.4?} leave={leave:.3} xyz={:.4?}",
                    [point(enter - 1.).0, point(enter + 1.).0], [point(leave - 1.).0, point(leave + 1.).0]);
            }
        }
    }

    /// 간선열차가 다니는 모든 노선에서, 열차의 처음과 끝 사이에 `Roads::road`가 답하지 않는 틈과 자리가 튀는 곳이 없다. 표마다 답하는
    /// 구간이 달라 그 사이가 비면 열차가 거기서 사라진다. 땅속과, 한 번도 답하지 않은 앞뒤의 끝은 틈으로 치지 않는다. 다른 선로가 가까워
    /// 일부러 숨기는 곳은 틀린 것으로 세지 않고 자리만 적는다.
    /// 보통은 대표 노선만 본다. 다른 노선은 `PLACES=K1D,Kc`, 전 노선은 `PLACES=all`. `급행`은 서울 급행이다.
    #[test]
    fn mainline_roads_have_no_gaps_between_their_tables() {
        use crate::seoul::network::{Database, departure, seoul_express};
        use std::sync::Arc;
        const STEP: f64 = 2.;
        /// 앞의 두 점을 이은 줄에서 옆으로 벗어난 거리. 용산의 시험과 같은 값.
        const JUMP: f64 = 0.75;
        const ALL: [&str; 10] = ["K1", "K1S", "급행", "K1D", "K1G", "Kc", "Kf", "KfG", "Kh", "KoS"];
        const USUAL: &str = "K1,K1S,급행";
        let wanted = std::env::var("PLACES").unwrap_or(USUAL.into());
        for w in wanted.split(',').filter(|w| *w != "all") {
            assert!(ALL.contains(&w), "없는 노선: {w}");
        }
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let course = |key: &str, dir: f64| {
            if key == "급행" {
                return seoul_express(&data, dir);
            }
            let start = if dir > 0. { 0 } else { data.route(key).stops.len() - 1 };
            let (plan, tracks) = departure(&data, key, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        };
        let lines = ALL.into_iter().filter(|key| wanted == "all" || wanted.split(',').any(|w| w == *key));
        let mut wrong = vec![];
        for (key, dir) in lines.flat_map(|key| [(key, 1.), (key, -1.)]) {
            let c = course(key, dir);
            let roads = Roads::new(&c);
            let bare = Roads { room: f64::NEG_INFINITY, ..roads };
            let place = |d: f64| {
                let st = c.nearest(d);
                format!("{} {:+.0}", st.stop.name, (d - st.d) * dir)
            };
            let mut done = std::collections::HashSet::new();
            let mut answered = 0;
            for path in IntercityTraffic::new(&c).unwrap().paths() {
                // 길을 가르는 것이 모두 같은 열차는 하나만 본다.
                let calls = [path.berth.is_some(), path.via_gm, path.stop_gm, path.beside, to_janghang(&c, path), roads.calls_at_dongtan(path)];
                let ways = [path.forward > 0., path.kind == IntercityKind::Cheongchun, roads.yard_of(&c, path).is_some(), roads.city_of(&c, path).is_some()];
                if !done.insert((calls, ways)) {
                    continue;
                }
                let name = format!("{key} {dir:+} {:+} {}", path.forward, path.number);
                let ends = [path.calls[0].at, path.calls[path.calls.len() - 1].at];
                let (from, to) = (js::max(0., js::min(ends[0], ends[1])), js::min(c.length, js::max(ends[0], ends[1])));
                // 답이 끊긴 자리, 숨기 시작한 자리와 그 동안 가장 가까웠던 플레이어와의 거리.
                let (mut known, mut gap, mut hid) = (false, None::<f64>, None::<(f64, f64)>);
                let mut trail: Vec<[f64; 2]> = vec![];
                for d in js::upto(from, to, STEP) {
                    let x = ridden(&bare, &c, path, d);
                    let hidden = x.filter(|_| ridden(&roads, &c, path, d).is_none());
                    if let Some(x) = hidden {
                        let near = hid.map_or(f64::INFINITY, |h| h.1);
                        hid = Some((hid.map_or(d, |h| h.0), js::min(near, js::abs(x))));
                    } else if let Some((since, near)) = hid.take() {
                        println!("숨김 {name}: {}~{} m, 플레이어에서 {near:.1} m", place(since), place(d - STEP));
                    }
                    let Some(x) = x else {
                        trail.clear();
                        if c.tunnel(d) {
                            (known, gap) = (false, None);
                        } else if known {
                            gap.get_or_insert(d);
                        }
                        continue;
                    };
                    (known, answered) = (true, answered + 1);
                    if let Some(since) = gap.take() {
                        wrong.push(format!("{name}: {}~{} m에 선로가 없음", place(since), place(d - STEP)));
                    }
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    if let [.., r, q] = trail[..] {
                        let off = (p.x - 2. * q[0] + r[0]) * p.dz - (p.z - 2. * q[1] + r[1]) * p.dx;
                        if js::abs(off) >= JUMP {
                            wrong.push(format!("{name}: {} m에서 {off:+.2} m 튐", place(d)));
                            // 한 번 튄 것을 두 번 세지 않는다.
                            trail.clear();
                        }
                    }
                    trail.push([p.x, p.z]);
                }
                if let Some(since) = gap {
                    println!("끝 {name}: {} m부터 선로가 없음", place(since));
                }
                if let Some((since, near)) = hid {
                    println!("숨김 {name}: {} m부터 끝까지, 플레이어에서 {near:.1} m", place(since));
                }
            }
            println!("{key} {dir:+}: 열차 {}가지, 답한 자리 {answered}곳", done.len());
            assert!(answered > 100, "{key} {dir:+}: {answered}");
        }
        assert!(wrong.is_empty(), "{}곳 {:#?}", wrong.len(), wrong);
    }

    /// 장항선의 열차는 두정 북쪽의 건넘선으로 본선과 완행의 선로를 오가고, 거기서 자리가 튀지 않는다. 본선과 건넘선에서는 보이고
    /// 완행의 선로에서는 전철에 자리를 내준다. 전에는 두정 남쪽 300 m까지 본선을 달리다가 완행의 선로로 18.8 m를 튀었다.
    #[test]
    fn janghang_trains_change_to_the_local_roads_north_of_dujeong() {
        use crate::seoul::network::{Database, departure, seoul_express};
        use std::sync::Arc;
        const STEP: f64 = 2.;
        /// 위의 시험과 같은 값.
        const JUMP: f64 = 0.75;
        /// 두정에서 하행으로 잰 건넘선의 두 끝과, 지도의 두 마디(OSM 624334374, 932866835).
        const LINKS: [([f64; 2], [[f64; 2]; 2]); 2] = [
            ([-884.5, -808.6], [[15014.59, 80354.63], [15032.01, 80428.63]]),
            ([-639.4, -546.4], [[15045.02, 80597.97], [15051.62, 80691.46]]),
        ];
        /// 건넘선의 끝을 고르게 휜 데와 급행의 거리가 다른 몫을 넘어, 어느 선로에 있는지 분명한 데까지.
        const EASED: f64 = 25.;
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong = vec![];
        for (key, dir) in [("K1S", 1.), ("K1S", -1.), ("급행", 1.), ("급행", -1.)] {
            let c = if key == "급행" {
                seoul_express(&data, dir)
            } else {
                let start = if dir > 0. { 0 } else { data.route(key).stops.len() - 1 };
                let (plan, tracks) = departure(&data, key, start, dir, None, None);
                Arc::new(Course::new(&plan.line, dir, &tracks))
            };
            let (roads, paths) = (Roads::new(&c), intercity_paths(&c, &ROWS, None));
            let bare = Roads { room: f64::NEG_INFINITY, ..roads };
            let st = c.stations.iter().find(|s| s.stop.code == "P168").unwrap().d;
            for way in [1., -1.] {
                let path = paths.iter().find(|p| p.forward == way && to_janghang(&c, p)).unwrap();
                let road = usize::from(way * dir < 0.);
                let ([from, to], [[a, b], [u, v]]) = LINKS[road];
                let long = js::hypot(&[u - a, v - b]);
                let (mut trail, mut on, mut most) = (Vec::<[f64; 2]>::new(), 0, 0f64);
                for t in js::upto(-1100., 1200., STEP) {
                    let d = st + t * dir;
                    let label = format!("{key} {dir:+} {way:+} {t:+} m");
                    let Some(x) = ridden(&bare, &c, path, d) else {
                        wrong.push(format!("{label}: 선로가 없음"));
                        trail.clear();
                        continue;
                    };
                    let locals = trunk_pair(&c, d);
                    if t < from - EASED && open_roads(&c, d).is_none_or(|r| js::abs(x - r[2 + road][0]) > 0.05) {
                        wrong.push(format!("{label}: 본선에 있지 않음"));
                    }
                    if t > to + EASED && js::abs(x - locals[road][0]) > 0.05 {
                        wrong.push(format!("{label}: 완행의 선로에서 {:.2} m", js::abs(x - locals[road][0])));
                    }
                    let near = locals.iter().fold(js::abs(x), |near, r| js::min(near, js::abs(x - r[0])));
                    let shown = ridden(&roads, &c, path, d).is_some();
                    if shown != (near >= roads.room) {
                        wrong.push(format!("{label}: 완행의 선로에서 {near:.2} m인데 보이는가 {shown}"));
                    }
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    let along = ((p.x - a) * (u - a) + (p.z - b) * (v - b)) / long;
                    if along > 0. && along < long {
                        on += 1;
                        most = js::max(most, js::abs((p.x - a) * (v - b) - (p.z - b) * (u - a)) / long);
                    }
                    if let [.., r, q] = trail[..] {
                        let off = (p.x - 2. * q[0] + r[0]) * p.dz - (p.z - 2. * q[1] + r[1]) * p.dx;
                        if js::abs(off) >= JUMP {
                            wrong.push(format!("{label}: {off:+.2} m 튐"));
                            trail.clear();
                        }
                    }
                    trail.push([p.x, p.z]);
                }
                println!("장항선 {key} {dir:+} {way:+}: 건넘선 위 {on}곳, 지도에서 {most:.2} m까지");
                // 건넘선을 지도의 자리와 견주는 허용값은 l1.rs의 시험과 같다.
                if on < 30 || most > 0.7 {
                    wrong.push(format!("{key} {dir:+} {way:+}: 건넘선 위 {on}곳, 지도에서 {most:.2} m"));
                }
            }
        }
        let count = wrong.len();
        wrong.truncate(30);
        assert!(wrong.is_empty(), "{count}곳 {wrong:#?}");
    }

    /// 서울 급행의 화면에 보이는 같은 방향의 열차를 따라가며, 플레이어와 겹치거나 화면 가운데에서 나타나고 사라지거나 튀는 것을 적는다.
    struct Watch {
        label: String,
        /// 바로 앞 화면의 시각과, 보이던 차의 자리.
        last: Option<(f64, std::collections::HashMap<(TrainId, usize), [f64; 3]>)>,
        /// 가장 가까웠던 앞차와 보인 열차의 번호.
        nearest: f64,
        seen: std::collections::BTreeMap<&'static str, usize>,
        /// 보인 열차의 시각표와 번호. 시각표가 같은 두 번호는 한 열차다.
        known: Vec<(Calls, &'static str)>,
        wrong: Vec<String>,
    }
    impl Watch {
        fn new(label: String) -> Self {
            Self { label, last: None, nearest: f64::INFINITY, seen: Default::default(), known: vec![], wrong: vec![] }
        }
        fn look(&mut self, traffic: &IntercityTraffic, sim: &DriveState) {
            let (c, t) = (sim.course, sim.elapsed);
            let me: Vec<Frame> = js::through(-c.half_train, c.half_train, 5.).map(|u| c.frame(sim.position + u)).collect();
            let head = c.frame(sim.position);
            // 플레이어의 가운데에서 앞으로 잰 거리와 레일의 높이차.
            let place = |p: &[f64; 3]| [(p[0] - head.x) * head.dx + (p[2] - head.z) * head.dz, p[1] - head.y];
            // 차를 그리는 두 끝과 시흥연결선의 굴 어귀에서만 나타나고 사라진다. 굽은 선로에서는 곧게 잰 거리가 조금 짧다.
            let edge = |p: &[f64; 3]| {
                let [ahead, high] = place(p);
                ahead > c.half_train + 480. || ahead < -c.half_train - 60. || high < -5.
            };
            let mut now = std::collections::HashMap::new();
            for train in traffic.trains() {
                let Some((path, center)) = traffic.run(train.id).filter(|r| r.0.forward > 0.) else { continue };
                *self.seen.entry(path.number).or_default() += 1;
                match self.known.iter().find(|k| k.0 == path.calls) {
                    Some((_, number)) if *number != path.number => self.wrong.push(format!("{} {t:.1}초: 한 열차가 {number}와 {}로 보임", self.label, path.number)),
                    Some(_) => {}
                    None => self.known.push((path.calls.clone(), path.number)),
                }
                for car in &train.cars {
                    let half = train.kind.lengths()[car.car] / 2.;
                    let near = me.iter().filter(|p| js::abs(p.y - car.position[1]) < 4.).map(|p| js::hypot(&[p.x - car.position[0], p.z - car.position[2]]));
                    let near = near.fold(f64::INFINITY, f64::min);
                    // 옆 선로의 차와는 3.4 m, 같은 선로의 차와는 반 량보다 멀다.
                    if near < ABREAST - 0.05 || traffic.roads.same_road(c, path, center).is_some_and(|x| x.abs() < 1.) && near < half {
                        self.wrong.push(format!("{} {} {t:.1}초 {}호차: 플레이어에서 {near:.1} m", self.label, path.number, car.car));
                    }
                    self.nearest = js::min(self.nearest, near);
                    now.insert((train.id, car.car), car.position);
                }
            }
            if let Some((before, last)) = self.last.replace((t, now.clone())) {
                for (id, p) in &now {
                    match last.get(id) {
                        Some(q) => {
                            let run = js::hypot(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]]);
                            // 시속 300 km와 어림한 자리의 1 m.
                            if run > 83. * (t - before) + 1. {
                                self.wrong.push(format!("{} {id:?} {t:.1}초: 한 번에 {run:.1} m를 감", self.label));
                            }
                        }
                        None if !edge(p) => self.wrong.push(format!("{} {id:?} {t:.1}초: {:.0?}에 갑자기 나타남", self.label, place(p))),
                        None => {}
                    }
                }
                for (id, p) in last.iter().filter(|(id, p)| !now.contains_key(*id) && !edge(*p)) {
                    self.wrong.push(format!("{} {id:?} {t:.1}초: {:.0?}에서 갑자기 사라짐", self.label, place(p)));
                }
            }
        }
    }
    /// 시각표의 서울 급행과 그 선로.
    fn expresses() -> Vec<(String, crate::lines::Journey, Course)> {
        use crate::seoul::city::read;
        use crate::seoul::network::{Database, departure};
        use crate::seoul::service::{Booking, read_runs, runs_file};
        let data = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let runs = read_runs(&read(&format!("data/{}", runs_file("K1S", 0.))).unwrap(), "K1S").unwrap();
        let make = |run: &std::sync::Arc<crate::seoul::service::Run>| {
            let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
            let (journey, tracks) = departure(&data, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None);
            let c = Course::new(&journey.line, run.dir, &tracks);
            assert!(rides_the_mains(&c), "{}", run.number);
            (run.number.clone(), journey, c)
        };
        runs.iter().filter(|r| r.type_ == "서울 급행").map(make).collect()
    }
    /// 급행의 역마다 자리, 닿고 떠나는 시각, 통과하는가.
    fn booked(c: &Course, journey: &crate::lines::Journey) -> Vec<(f64, [f64; 2], bool)> {
        let service = journey.service.as_ref().unwrap();
        let mut calls: Vec<(f64, [f64; 2], bool)> = vec![];
        for s in &c.stations {
            let pass = service.pass_times.as_ref().and_then(|p| p.get(&s.i)).map(|t| ([*t; 2], true));
            let stop = service.times.get(&s.i).map(|t| ([if t.arr > 0. { t.arr } else { t.dep }, if t.dep > 0. { t.dep } else { t.arr }], false));
            if let Some((time, pass)) = stop.or(pass).filter(|(t, _)| calls.last().is_none_or(|q| t[0] > q.1[1])) {
                calls.push((s.d, time, pass));
            }
        }
        calls
    }
    /// 자동 운전처럼 도착 시각에 닿아 출발 시각까지 서는 급행의 자리. 역 사이는 `intercity_position`으로 어림한다.
    fn on_time(calls: &[(f64, [f64; 2], bool)], t: f64) -> Option<f64> {
        if let Some(stop) = calls.iter().find(|q| (q.1[0]..=q.1[1]).contains(&t)) {
            return Some(stop.0);
        }
        let i = calls.partition_point(|q| q.1[1] < t);
        let (a, b) = (calls.get(i.wrapping_sub(1))?, calls.get(i)?);
        // 그 함수는 한 시각의 앞뒤 15초를 서 있는다.
        let stand = |pass: bool| if pass { 0. } else { 15. };
        let ends = [Call { at: a.0, time: a.1[1] - stand(a.2), pass: a.2 }, Call { at: b.0, time: b.1[0] + stand(b.2), pass: b.2 }];
        intercity_position(&ends, 1., t)
    }
    /// 시각표의 서울 급행 셋이 서울역과 수원 사이를 달릴 때, 같은 방향의 간선열차는 시각표에서 가까이 있는 것만 보이고 급행과
    /// 겹치거나 튀지 않으며, 이어 달리는 두 번호가 따로 나타나지 않는다. 상행 K1904와 광명에서 온 고속열차 202는 금천구청 남쪽의
    /// 합류점에 거의 함께 닿으므로 40초 이른 때부터 60초 늦은 때까지 2초마다 본다. 신호는 끈다.
    #[test]
    fn the_seoul_express_meets_the_trains_of_its_own_way_by_the_timetable() {
        let mut wrong = vec![];
        let mut met = std::collections::BTreeSet::new();
        for (number, journey, c) in expresses() {
            let start = journey.service.as_ref().unwrap().start;
            let calls = booked(&c, &journey);
            let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
            let (a, z) = (js::min(at("서울역"), at("수원")), js::max(at("서울역"), at("수원")) + 1000.);
            let one = number == "K1904";
            let lates: Vec<f64> = if one { [-120., -60.].into_iter().chain(js::through(-40., 60., 2.)).chain([90., 120., 180.]).collect() } else { vec![0.] };
            for late in lates {
                let mut traffic = IntercityTraffic::new(&c).unwrap();
                let mut watch = Watch::new(format!("{number} {late:+}초"));
                for t in js::upto(calls[0].1[0] + js::max(0., late), calls[calls.len() - 1].1[0], 1.) {
                    let spot = |t: f64| on_time(&calls, t - late);
                    let Some((position, next)) = spot(t).zip(spot(t + 1.)).filter(|p| (a..z).contains(&p.0)) else { continue };
                    let sim = DriveState { speed: next - position, ..state(&c, &journey, t - start, position) };
                    let clock = intercity_clock(&sim);
                    let close = |p: &&Path| p.forward > 0. && position_on_day(&p.calls, 1., p.days, clock).is_some_and(|q| js::abs(q - position) < 1100.);
                    if !traffic.paths().iter().any(|p| close(&p)) {
                        watch.last = None;
                        continue;
                    }
                    traffic.update(&sim, &[], None);
                    watch.look(&traffic, &sim);
                }
                println!("{number} {late:+}초: 같은 방향으로 보인 열차와 초 {:?}, 가장 가까운 차 {:.0} m", watch.seen, watch.nearest);
                if one && (0. ..=30.).contains(&late) && !watch.seen.contains_key("202") {
                    watch.wrong.push(format!("{number} {late:+}초: 202가 보이지 않음"));
                }
                met.extend(watch.seen.keys().map(|n| format!("{number} {n}")));
                wrong.extend(watch.wrong);
            }
        }
        wrong.truncate(30);
        assert!(wrong.is_empty(), "{wrong:#?}");
        // 202와 252는 이어 달리는 한 열차라 앞의 번호로만 나온다.
        assert!(met.contains("K1904 202") && !met.contains("K1904 252"), "{met:?}");
    }
    /// 상행 급행이 합류점 남쪽이나 바로 위에 17분 남짓 선다. 가까이 서면 202는 시각표가 끝난 뒤에도 연결선에 그대로 있고, 멀리
    /// 서면 먼저 지나간다. 어느 쪽도 눈앞에서 나타나거나 사라지지 않고, 뒤에 오는 404가 202에 겹치지 않는다.
    #[test]
    fn a_train_waiting_for_a_standing_express_neither_vanishes_nor_blocks_it() {
        let (_, journey, c) = expresses().into_iter().find(|e| e.0 == "K1904").unwrap();
        let start = journey.service.as_ref().unwrap().start;
        let calls = booked(&c, &journey);
        let geumcheon = c.stations.iter().find(|s| s.stop.code == "P144").unwrap().d;
        let due = calls.iter().find(|q| q.0 == geumcheon).unwrap().1[0];
        let mut wrong = vec![];
        // 급행의 가운데가 서는 자리와, 202가 먼저 지나가는가.
        for (stop, passes) in [(-600., false), (-1000., false), (-1250., true)] {
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            let mut watch = Watch::new(format!("{stop:+} m"));
            let (mut seen, mut ahead) = (0, f64::NEG_INFINITY);
            for t in js::upto(due - 180., due + 1020., 1.) {
                let spot = |t: f64| on_time(&calls, t).map_or(geumcheon + stop, |d| js::min(d, geumcheon + stop));
                let position = spot(t);
                let sim = DriveState { speed: spot(t + 1.) - position, ..state(&c, &journey, t - start, position) };
                traffic.update(&sim, &[], None);
                watch.look(&traffic, &sim);
                let near = traffic.trains().iter().filter_map(|train| traffic.run(train.id)).find(|r| r.0.number == "202");
                if let Some((_, center)) = near {
                    (seen, ahead) = (seen + 1, js::max(ahead, center - position));
                }
            }
            println!("{stop:+} m: {:?}, 202는 {seen}초 보이고 급행 앞 {ahead:.0} m까지 감", watch.seen);
            // 보이는 끝까지 가서 사라지거나, 끝까지 기다린다.
            if if passes { seen == 0 || seen > 120 || ahead < 600. } else { seen < 1000 || ahead > 500. } {
                watch.wrong.push(format!("{stop:+} m: 202가 {seen}초 보이고 {ahead:.0} m까지 감"));
            }
            wrong.extend(watch.wrong);
        }
        wrong.truncate(30);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// 시각표에 없는 만남: 늦거나 이른 서울 급행의 앞뒤와 옆에 다른 열차를 놓는다. 앞차는 다가가도 사라지거나 뚫리지 않고, 가까운
    /// 앞뒤의 열차는 처음부터 그리지 않으며, 수원에 선 급행의 옆은 열차가 본선에서 본선으로 끊기지 않고 지나간다.
    #[test]
    fn a_train_of_the_same_way_never_runs_through_the_seoul_express() {
        use crate::seoul::network::{Database, seoul_express};
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong = vec![];
        for dir in [1., -1.] {
            let c = seoul_express(&data, dir);
            let plan = plan(&c, None);
            let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
            // 이름, 급행의 처음 자리와 속도, 다른 열차의 가운데까지와 속도, 보여야 하는가. 이 급행에는 시각표가 없어 폐색도 없다.
            let cases = [
                ("앞차에 다가감", at("관악"), 14., 650., 8., true),
                ("바로 앞의 열차", at("관악"), 14., 300., 14., false),
                ("뒤에서 따라잡음", at("관악"), 14., -400., 25., false),
                ("겹친 자리", at("관악"), 0., 0., 20., false),
                ("수원에서 옆을 지나감", at("수원"), 0., -430., 25., true),
            ];
            for (label, from, speed, gap, pace, shown) in cases {
                let mut traffic = IntercityTraffic::new(&c).unwrap();
                let find = |p: &&Path| p.forward > 0. && !p.via_gm && p.kind == IntercityKind::Itx;
                let sample = traffic.paths.iter().find(find).unwrap().clone();
                // 화면의 시각은 아침 9시부터다.
                let clock = intercity_clock(&state(&c, &plan, 0., from));
                let call = |t: f64| Call { at: from + gap + pace * t, time: clock.time + t, pass: true };
                traffic.paths = vec![Path { days: Days(0xff), calls: Calls::new(vec![call(-60.), call(400.)], sample.kind), ..sample }];
                let mut watch = Watch::new(format!("{dir:+} {label}"));
                for t in js::upto(0., 100., 0.5) {
                    let sim = DriveState { speed, ..state(&c, &plan, t, from + speed * t) };
                    traffic.update(&sim, &[], None);
                    watch.look(&traffic, &sim);
                }
                let seen = watch.seen.values().sum::<usize>();
                println!("{dir:+} {label}: {seen}번 보임, 가장 가까운 차 {:.1} m", watch.nearest);
                if shown != (seen > 0) {
                    watch.wrong.push(format!("{dir:+} {label}: {seen}번 보임"));
                }
                wrong.extend(watch.wrong);
            }
        }
        wrong.truncate(30);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// 광명을 지나는 고속열차는 금천구청 남쪽에서 경부 본선을 떠나 연결선의 레일 위를 굴의 어귀까지 달리고, 다른
    /// 간선열차는 본선에 남는다. 완행과 서울 급행, 서동탄행의 두 방향에서 잰다.
    #[test]
    fn trains_for_gwangmyeong_leave_the_mains_at_geumcheon() {
        use crate::seoul::network::{Database, departure, seoul_express};
        use std::sync::Arc;
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let local = |key: &str, dir: f64| {
            let start = if dir > 0. { 0 } else { data.route(key).stops.len() - 1 };
            let (plan, tracks) = departure(&data, key, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        };
        let courses = [1., -1.].into_iter().flat_map(|dir| [("완행", local("K1S", dir)), ("서동탄", local("K1D", dir)), ("급행", seoul_express(&data, dir))]);
        let mut wrong = vec![];
        for (label, c) in courses {
            let (roads, paths) = (Roads::new(&c), intercity_paths(&c, &ROWS, None));
            let st = c.stations.iter().find(|s| s.stop.code == "P144").unwrap().d;
            let next = c.stations.iter().find(|s| s.stop.code == "P145").unwrap().d;
            for way in [1., -1.] {
                // 급행에서는 맞은편 열차만 그린다.
                if way > 0. && is_limited(&c) {
                    continue;
                }
                let pick = |gm: bool| paths.iter().find(|p| p.forward == way && p.via_gm == gm).unwrap();
                let (fast, slow) = (pick(true), pick(false));
                let (mut on, mut last, mut low, mut end) = (0, None::<[f64; 2]>, 0f64, 0f64);
                for t in js::upto(0., (next - st) * c.dir, 2.) {
                    let d = st + t * c.dir;
                    let (x, main) = (roads.axis(&c, fast, d), roads.axis(&c, slow, d));
                    if t < 230. {
                        if x != main {
                            wrong.push(format!("{label} {:+} {way:+} {t} m: 갈림 앞에서 {x:?}, 본선 {main:?}", c.dir));
                        }
                        continue;
                    }
                    let Some(x) = x else { continue };
                    let y = roads.level(&c, fast, d);
                    if last.is_some_and(|[p, q]| js::abs(x - p) > 0.6 || js::abs(y - q) > 0.2) {
                        wrong.push(format!("{label} {:+} {way:+} {t} m: {last:?}에서 [{x:.2}, {y:.2}]로 뜀", c.dir));
                    }
                    (last, end, low) = (Some([x, y]), t, js::min(low, y));
                    if t < 500. {
                        continue;
                    }
                    // 셔틀의 기준 선형에서 그린 레일 위에 있고, 본선에서 벗어나 있다.
                    // 상행의 옆 거리는 하행의 것과 조금 다른 자리에서 재므로 앞뒤 3 m의 레일과 견준다.
                    let (map, at) = c.track.lane.as_ref().map_or((&*c, d), |lane| (&*lane.course, lane.reference(d)));
                    let p = c.place(d, x * c.layout_sign(d), y);
                    let rail = other_roads(map).filter(|(i, [a, z])| line_code(map, *i) == Some("K1G") && *a <= at && at <= *z);
                    let off = |(i, _): (usize, [f64; 2])| {
                        let spots = js::upto(at - 3., at + 3., 0.1).map(|u| map.place(u, other_axis(map, i, u) * map.layout_sign(u), rise(map, i, u)));
                        spots.map(|q| js::hypot(&[q.x - p.x, q.y - p.y, q.z - p.z])).fold(f64::INFINITY, f64::min)
                    };
                    let near = rail.map(off).fold(f64::INFINITY, f64::min);
                    if near > 0.15 || main.is_none_or(|main| js::abs(main - x) < 1.) {
                        wrong.push(format!("{label} {:+} {way:+} {t} m: 레일에서 {near:.2} m, 자리 {x:.2}, 본선 {main:?}", c.dir));
                    }
                    on += 1;
                }
                println!("연결선 {label} {:+} {way:+}: 레일 위 {on}곳, {end:.0} m까지, 가장 낮은 곳 {low:.1} m", c.dir);
                // OSM의 굴 어귀는 금천구청에서 850 m 앞이다.
                if on < 50 || end > 1000. || low > -5. {
                    wrong.push(format!("{label} {:+} {way:+}: {on}곳, {end:.0} m까지, {low:.1} m", c.dir));
                }
            }
        }
        wrong.truncate(30);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// 서동탄 가지가 병점 남쪽에서 경부선을 떠난 뒤에도 간선열차는 옆에 남은 본선의 레일 위를 달린다. 가지가 갈라지는 +361.5 m에서
    /// 차마다 없어졌다. 두 방향의 장면에서 자리와 높이가 이어지는지, 레일 위인지, 차 사이가 벌어지지 않는지 본다.
    #[test]
    fn trains_stay_on_the_gyeongbu_mains_beside_the_seodongtan_branch() {
        use crate::seoul::network::{Database, departure};
        use std::sync::Arc;
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong = vec![];
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { data.route("K1D").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1D", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let (roads, paths) = (Roads::new(&c), intercity_paths(&c, &ROWS, None));
            let st = c.stations.iter().find(|s| s.stop.code == "P157").unwrap().d;
            for way in [1., -1.] {
                let path = paths.iter().find(|p| p.forward == way && !p.via_gm).unwrap();
                let (mut last, mut end, mut on) = (None::<[f64; 3]>, 0f64, 0);
                for t in js::upto(300., 1500., 1.) {
                    let d = st + t * dir;
                    let Some(x) = roads.axis(&c, path, d) else {
                        if t < 560. {
                            wrong.push(format!("{dir:+} {way:+} {t} m: 열차가 없음"));
                        }
                        continue;
                    };
                    let y = roads.level(&c, path, d);
                    let p = c.place(d, x * c.layout_sign(d), y);
                    // 40도로 비껴가도 1 m에 0.9 m를 넘게 옆으로 가지 않는다.
                    if last.is_some_and(|q| end == t - 1. && (js::hypot(&[p.x - q[0], p.z - q[2]]) > 1.6 || js::abs(p.y - q[1]) > 0.06)) {
                        wrong.push(format!("{dir:+} {way:+} {t} m: {last:?}에서 [{:.2}, {:.2}, {:.2}]로 뜀", p.x, p.y, p.z));
                    }
                    (last, end) = (Some([p.x, p.y, p.z]), t);
                    if t < 380. {
                        continue;
                    }
                    let (map, at) = c.track.lane.as_ref().map_or((&*c, d), |lane| (&*lane.course, lane.reference(d)));
                    // 상행은 제 자리에서 옆을 보므로 레일의 같은 자리가 기준 선형에서는 앞뒤로 어긋난다.
                    let u = crate::scene::other_lines::settle(map, at, p.x, p.z);
                    let rail = other_roads(map).filter(|(i, [a, z])| line_code(map, *i) == Some("K1S") && *a <= u && u <= *z);
                    let off = |(i, _): (usize, [f64; 2])| {
                        let q = map.place(u, other_axis(map, i, u) * map.layout_sign(u), rise(map, i, u));
                        js::hypot(&[q.x - p.x, q.y - p.y, q.z - p.z])
                    };
                    let near = rail.map(off).fold(f64::INFINITY, f64::min);
                    if near > 0.15 {
                        wrong.push(format!("{dir:+} {way:+} {t} m: 레일에서 {near:.2} m"));
                    }
                    on += 1;
                    // 이 선로를 따라 잰 20 m는 땅 위에서도 20 m다.
                    let next = past_byeongjeom(&c, path).and_then(|main| main.along(d, 20. * dir));
                    if let Some((e, x)) = next.and_then(|e| Some((e, roads.axis(&c, path, e)?))) {
                        let q = c.place(e, x * c.layout_sign(e), 0.);
                        let run = js::hypot(&[q.x - p.x, q.z - p.z]);
                        if js::abs(run - 20.) > 0.3 {
                            wrong.push(format!("{dir:+} {way:+} {t} m: 차 사이 20 m가 {run:.2} m"));
                        }
                    }
                }
                println!("서동탄 {dir:+} {way:+}: 레일 위 {on}곳, 병점에서 {end:.0} m까지");
                if on < 180 {
                    wrong.push(format!("{dir:+} {way:+}: {on}곳, {end:.0} m까지"));
                }
            }
            // 광명을 지나는 열차는 경부선에 없다.
            let fast = paths.iter().find(|p| p.via_gm).unwrap();
            assert!(js::upto(300., 700., 5.).all(|t| roads.axis(&c, fast, st + t * dir).is_none()));
        }
        wrong.truncate(30);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// `update`가 광명을 지나는 열차를 시흥연결선의 레일 위에 실제로 놓고, 차마다 굴의 어귀를 지나서야 없앤다. 구로에서 떠나는
    /// 완행은 제 선로가 완행 선로인데도 급행처럼 다루어져 같은 방향의 열차가 모두 빠졌으므로 시각표의 열차로도 본다.
    #[test]
    fn trains_for_gwangmyeong_are_placed_on_the_link_down_to_its_mouth() {
        use crate::seoul::city::read;
        use crate::seoul::network::{Database, departure, seoul_express};
        use crate::seoul::service::{departures, read_runs, runs_file};
        use std::sync::Arc;
        let data = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let stops = &data.route("K1S").stops;
        let doksan = stops.iter().position(|s| s.name == "독산").unwrap();
        let runs = read_runs(&read(&format!("data/{}", runs_file("K1S", 0.))).unwrap(), "K1S").unwrap();
        let booked = departures(&runs, "K1S", doksan, 1., 0.).into_iter().find(|b| b.run.number == "K647").unwrap();
        let (journey, tracks) = departure(&data, "K1S", doksan, 1., Some(&booked), None);
        // 시각표 없이 달리면 하루를 모두, K647은 독산을 떠난 뒤 15분을 본다.
        let mut cases = vec![("K647".to_string(), Arc::new(Course::new(&journey.line, 1., &tracks)), Some(journey))];
        for dir in [1., -1.] {
            for key in ["K1S", "K1D"] {
                let start = if dir > 0. { 0 } else { data.route(key).stops.len() - 1 };
                let (plan, tracks) = departure(&data, key, start, dir, None, None);
                cases.push((format!("{key} {dir:+}"), Arc::new(Course::new(&plan.line, dir, &tracks)), None));
            }
            cases.push((format!("급행 {dir:+}"), seoul_express(&data, dir), None));
        }
        assert!(is_limited(&cases[0].1) && !rides_the_mains(&cases[0].1));
        let mut wrong = vec![];
        for (label, c, journey) in cases {
            let booked = journey.is_some();
            let journey = journey.unwrap_or_else(|| plan(&c, None));
            let st = c.stations.iter().find(|s| s.stop.code == "P144").unwrap().d;
            // 장면에 그려진 두 선로. 갈림의 바로 앞인 400 m부터 어귀까지다. 급행과 구로에서 떠나는 완행도 줄기의 장면을 본다.
            let [shown, _] = data.trunk(if c.line.code == "K1D" { "K1D" } else { "K1S" });
            let from = shown.stations.iter().find(|s| s.stop.code == "P144").unwrap().d + 400.;
            let rails: Vec<Vec<[f64; 3]>> = other_roads(&shown)
                .filter(|(i, [a, z])| line_code(&shown, *i) == Some("K1G") && *a < from + 200. && from + 200. < *z)
                .map(|(i, [a, z])| {
                    // 연결선의 레일은 본선에서 벗어난 자리(하행 420 m, 상행 433 m쯤)에서 시작하고, 그 앞에서는 본선의 레일이 그 길이다.
                    // `other_axis`는 표의 앞에서도 첫 값을 주므로, 거기서 읽으면 레일이 없는 자리와 견주게 된다.
                    let mains = |d: f64| [[siding_at(&shown, d), 0.], [far_siding_at(&shown, d), shown.beside(d)]];
                    let first = other_axis(&shown, i, a);
                    let [near, far] = mains(a).map(|[x, _]| js::abs(x - first));
                    assert!(js::min(near, far) < 0.15, "{label}: 본선에서 {near:.2}, {far:.2} m 떨어져 시작함");
                    let main = usize::from(far < near);
                    let point = |d: f64| {
                        let [x, y] = if d < a { mains(d)[main] } else { [other_axis(&shown, i, d), rise(&shown, i, d)] };
                        let p = shown.place(d, x * shown.layout_sign(d), y);
                        [p.x, p.y, p.z]
                    };
                    js::upto(from, z, 1.).chain([z]).map(point).collect()
                })
                .collect();
            assert_eq!(rails.len(), 2, "{label}");
            // 레일에서 떨어진 거리와, 레일을 따라 400 m 자리부터 잰 거리.
            let nearest = |p: [f64; 3]| {
                let all = rails.iter().flat_map(|r| r.windows(2).enumerate().map(move |(k, w)| (w, k, r.len())));
                let off = all.map(|(w, k, n)| {
                    let ([a, b], rest) = ([w[0], w[1]], n - k);
                    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
                    let u = ((p[0] - a[0]) * dx + (p[2] - a[2]) * dz) / js::max(1e-9, dx * dx + dz * dz);
                    let u = js::max(0., js::min(1., u));
                    let q = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * u);
                    (js::hypot(&[q[0] - p[0], q[2] - p[2]]), js::abs(q[1] - p[1]), k, rest)
                });
                off.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
            };
            let bottom = rails.iter().map(|r| r[r.len() - 1][1]).fold(f64::INFINITY, f64::min);
            // 뒤로는 앞보다 짧게 보이므로 상행은 어귀에 더 가까이 둔다.
            let position = st + if c.dir > 0. { 330. } else { -700. };
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            // 두 방향마다 한꺼번에 레일 위에 있던 차의 수와 가장 낮은 차.
            let mut best = [(0, f64::INFINITY); 2];
            let (step, until) = if booked { (1, 900) } else { (10, 86400) };
            for t in (0..until).step_by(step) {
                traffic.update(&state(&c, &journey, f64::from(t), position), &[], None);
                for train in traffic.trains() {
                    let TrainId::Road(i) = train.id else { continue };
                    let path = &traffic.paths()[i];
                    if !path.via_gm || booked && path.number != "545" {
                        continue;
                    }
                    let mut on = 0;
                    let seen = &mut best[usize::from(path.forward < 0.)];
                    // 굽은 선로에서 차체의 가운데는 레일의 안쪽으로 들어간다. 레일 위에 있는 두 대차의 자리를 잰다.
                    let lengths = path.kind.lengths();
                    let bogies = train.cars.iter().flat_map(|car| {
                        let ([up, turn, _], span) = (car.rotation, lengths[car.car] * 0.35);
                        let ahead = [js::sin(turn), 0., js::cos(turn)].map(|v| v * js::cos(up) * span);
                        [1., -1.].map(|s| (car, [0, 1, 2].map(|i| car.position[i] + if i == 1 { -s * js::sin(up) * span } else { s * ahead[i] })))
                    });
                    for (car, point) in bogies {
                        let (off, high, k, rest) = nearest(point);
                        // 어귀에 걸친 차와 갈림에 있는 차는 레일의 끝과 견줄 수 없다.
                        if off > 9. || k < 14 || rest < 14 {
                            if off < 9. && rest < 14 {
                                seen.1 = js::min(seen.1, car.position[1]);
                            }
                            continue;
                        }
                        if off > 0.15 || high > 0.15 {
                            wrong.push(format!("{label} {} {t}초 {}호차: 레일에서 옆 {off:.2}, 위아래 {high:.2} m", path.number, car.car));
                        }
                        on += 1;
                    }
                    seen.0 = seen.0.max(on / 2);
                }
            }
            println!("{label}: 연결선 위의 차 {best:?}, 어귀의 레일 {bottom:.2} m");
            for (k, (on, low)) in best.into_iter().enumerate() {
                // 본선을 달리는 급행은 맞은편 열차만, K647은 545만 본다.
                if k == 0 && rides_the_mains(&c) || k == 1 && booked {
                    continue;
                }
                if on < 15 || low > bottom {
                    wrong.push(format!("{label} 방향 {k}: 한꺼번에 {on}량, 가장 낮은 차 {low:.2} m, 어귀 {bottom:.2} m"));
                }
            }
        }
        wrong.truncate(30);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// 천안에서 1호선의 두 선로 사이에 서는 것은 장항선의 열차뿐이다. 경부선, 호남선, 전라선의 열차와 천안을 지나는 KTX는
    /// 두정부터 끊기지 않고 경부 본선의 레일 위에 있고, 천안에서는 낮은 섬 쪽으로 문을 연다.
    #[test]
    fn only_janghang_trains_call_between_the_roads_of_line_one_at_cheonan() {
        use crate::seoul::network::{Database, departure};
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { data.route("K1S").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1S", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let (roads, paths) = (Roads::new(&c), intercity_paths(&c, &ROWS, None));
            let at = c.stations.iter().find(|s| s.stop.code == "P169").unwrap().d;
            let line = |p: &Path| ROWS.iter().find(|r| r.number == p.number && r.type_ != "ITX-청춘").unwrap().line;
            let dujeong = c.stations.iter().find(|s| s.stop.code == "P168").unwrap().d;
            let point = |d: f64, x: f64, y: f64| {
                let p = c.place(d, x * c.layout_sign(d), y);
                [p.x, p.y, p.z]
            };
            let far = |a: [f64; 3], b: [f64; 3]| js::hypot(&[a[0] - b[0], a[2] - b[2]]);
            // OSM 985750771과 985750772가 천안의 정차 지점 앞뒤에서 지나는 마디.
            let rails = [[[14987.91, 83758.17], [14975.75, 83843.24], [14959.91, 83941.15]], [[14992.62, 83553.82], [14961.08, 83759.03], [14931.97, 83938.88]]];
            let mut measured = [false; 2];
            let (mut inside, mut away) = (0, 0);
            for path in paths.iter().filter(|p| !p.via_gm) {
                let own = line(path) == "장항선";
                assert_eq!(to_janghang(&c, path), own, "{}", path.number);
                let x = roads.axis(&c, path, at).unwrap_or_else(|| panic!("{}", path.number));
                assert_eq!(x > 0. && x < gap_at(&c, at), own, "{} {x}", path.number);
                if own {
                    inside += 1;
                    assert!(roads.platform_side(&c, path, at).is_some(), "{}", path.number);
                } else {
                    away += 1;
                    // 정차 지점에서 그 방향의 본선 위에 있고, 문은 낮은 섬 쪽으로 연다.
                    let road = usize::from(path.forward * c.dir < 0.);
                    let [px, _, pz] = point(at, x, 0.);
                    let off = rails[road].windows(2).map(|w| {
                        let ([a, b], [u, v]) = (w[0], w[1]);
                        let (dx, dz) = (u - a, v - b);
                        let t = js::max(0., js::min(1., ((px - a) * dx + (pz - b) * dz) / (dx * dx + dz * dz)));
                        js::hypot(&[a + t * dx - px, b + t * dz - pz])
                    });
                    let off = off.fold(f64::INFINITY, f64::min);
                    assert!(off < 0.1, "{} 본선에서 {off:.2} m", path.number);
                    let side = roads.platform_side(&c, path, at).unwrap() * path.forward * c.layout_sign(at);
                    let [px, _, pz] = point(at, x + side * 3., 0.);
                    assert!(crate::scene::wide_yards::on_cheonan_island(&c, px, pz), "{} {side}", path.number);
                    // 같은 방향의 열차는 모두 같은 길이라 처음 것만 걸어 본다.
                    if std::mem::replace(&mut measured[road], true) {
                        continue;
                    }
                    let main = gyeongbu_main(&c, path).unwrap();
                    let (mut last, mut steep) = (None::<[f64; 3]>, 0f64);
                    for t in js::upto(200., js::abs(at - dujeong) + 499., 2.) {
                        let d = dujeong + t * c.dir;
                        let x = roads.axis(&c, path, d).unwrap_or_else(|| panic!("{} 두정 {t:+} m에서 끊김", path.number));
                        let here = point(d, x, roads.level(&c, path, d));
                        if let Some(before) = last {
                            assert!(far(here, before) < 3., "{} 두정 {t:+} m에서 {:.2} m 뜀", path.number, far(here, before));
                            steep = js::max(steep, js::abs(here[1] - before[1]));
                        }
                        last = Some(here);
                        // 차 하나의 길이만큼 가면 레일 위에서도 그만큼 간다.
                        let next = main.along(d, 20. * c.dir).and_then(|d| Some((d, main.axis(d)?)));
                        if let Some((d, x)) = next.filter(|_| main.axis(d).is_some()) {
                            let long = far(here, point(d, x, 0.));
                            assert!((long - 20.).abs() < 0.3, "{} 두정 {t:+} m: 20 m가 {long:.2} m", path.number);
                        }
                    }
                    println!("{dir:+} {}: 2 m 사이의 높이 차는 {steep:.3} m까지", path.number);
                    assert!(steep < 0.06, "{} {steep}", path.number);
                }
            }
            println!("천안 {dir:+}: 장항선 {inside}편, 그 밖 {away}편");
            assert!(inside >= 10 && away > 50 && measured == [true; 2]);
        }
    }
}
