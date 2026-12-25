//! src/seoul/seongsu.ts
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{mix, smoothstep, Dir, Stop};
use std::sync::{Arc, OnceLock};

// West from the station centre. The two branch stop_position nodes are
// at opposite ends of the station, NOT opposite one another.
const MARKER: f64 = 99.;
pub const ISLAND_PITCH: f64 = 8.4;
const BASE: f64 = 3.86;
/// 지선의 정차점이 역 가운데에서 서쪽으로 얼마나 떨어져 있는가. 한 지도에서는 상행이 하행의
/// 차선이라 정차점도 하행과 같은 서쪽 끝이고, 따로 지은 상행만 동쪽 끝에 선다.
fn marker(c: &Course) -> f64 {
    if c.dir < 0. && c.track.lane.is_none() { -MARKER } else { MARKER }
}
pub fn west(c: &Course, station: f64, d: f64) -> f64 {
    if c.line.code == "K2S" {
        return (d - station) * c.dir + marker(c);
    }
    (station - d) * c.dir
}

// https://m.blog.naver.com/ianhan/120116566741 (west-facing platform)
// https://www.redaily.co.kr/news/articleView.html?idxno=2599
// Estimated, not surveyed: the central pair crests above the south
// branch road. Keep the north road beside it, not crossing the mains.
/// `stops` are the distances of the stops, `labels` their stations in the same order.
pub fn seongsu_profile(profile: &mut Vec<[f64; 3]>, stops: &[f64], labels: &[Stop], dir: Dir, branch: bool) {
    for i in 0..labels.len() {
        if labels[i].code != "211" {
            continue;
        }
        let d = stops[i];
        if branch {
            let centre = d - MARKER;
            profile.iter_mut().find(|p| p[0] == d).expect("no level at 211")[2] = 149. - dir * MARKER;
            profile.push([centre + dir * 454., 21.4, 24.]);
        } else if neighbour(labels, i, -dir).is_some_and(|s| s.code == "210") {
            profile.push([d - dir * 448., 30.7, 24.]);
        }
    }
    profile.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
}
/// `list[i + step]`, if there is one.
fn neighbour<T>(list: &[T], i: usize, step: Dir) -> Option<&T> {
    list.get(i.checked_add_signed(step as isize)?)
}

type Build = Box<dyn Fn() -> [Arc<Course>; 4] + Send + Sync>;
/// The eastbound and westbound main line and the northern and southern
/// branch, for the tracks of those four (`Track::seongsu`). Only a scenery
/// cell containing the junction needs the other routes, so they are built
/// on first use and shared by every track of one database.
pub struct Roads {
    build: Build,
    courses: OnceLock<[Arc<Course>; 4]>,
}
impl Roads {
    /// `registerSeongsu`. `build` makes K2 and K2S, each in directions 1 and -1.
    pub fn new(build: impl Fn() -> [Arc<Course>; 4] + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self { build: Box::new(build), courses: OnceLock::new() })
    }
    fn courses(&self) -> &[Arc<Course>; 4] {
        self.courses.get_or_init(&self.build)
    }
}
impl std::fmt::Debug for Roads {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Roads")
    }
}

// A row runs south to north at the station: south branch, eastbound
// main, westbound main, north branch. Distances along each path diverge
// on the turn. Each independently sampled road carries its own cant.
/// x, y, z and roll.
pub type RoadPoint = [f64; 4];
pub type Row = [RoadPoint; 4];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub start: f64,
    pub end: f64,
    pub sign: f64,
    pub centre: f64,
    pub branch: bool,
}
/// The four roads west of Seongsu, or the yard east of it when `yard` is set.
#[derive(Clone, Debug, PartialEq)]
pub struct Junction {
    pub start: f64,
    pub end: f64,
    pub sign: f64,
    pub branch: bool,
    pub rows: Vec<Row>,
    pub yard: Option<Yard>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Yard {
    pub links: Vec<Link>,
    /// The row at which the outer roads end.
    pub buffers: usize,
}
/// One road of a scissors crossover, from row `i` on.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub i: usize,
    pub path: Vec<RoadPoint>,
}

fn seongsu(c: &Course, branch: bool, step: Dir, next: &str) -> Platform {
    let beside = |s: &Platform| neighbour(&c.stations, s.index, step).is_some_and(|s| s.stop.code == next);
    c.stations.iter().find(|s| s.stop.code == "211" && (branch || beside(s))).expect("no Seongsu on this course").clone()
}
fn own_road(branch: bool, dir: Dir) -> usize {
    match (branch, dir == 1.) {
        (true, true) => 3,
        (true, false) => 0,
        (false, true) => 1,
        (false, false) => 2,
    }
}
fn origin(c: &Course) -> f64 {
    c.stations.iter().find(|s| s.stop.code == "211").expect("no Seongsu on this course").d
}

pub fn seongsu_bounds(c: &Course) -> Option<Bounds> {
    c.track.seongsu.as_ref()?;
    let branch = c.line.code == "K2S";
    let s = seongsu(c, branch, -c.dir, "210");
    let sign = if branch { c.dir } else { -c.dir };
    let centre = s.d - west(c, s.d, s.d) * sign;
    let start = 5. * js::round((centre + sign * 145.) / 5.);
    let end = start + sign * 530.;
    Some(Bounds { start, end, sign, centre, branch })
}
pub fn seongsu_rows(c: &Course) -> Option<Junction> {
    let Bounds { start, end, sign, centre, branch } = seongsu_bounds(c)?;
    let [east, westbound, north, south] = c.track.seongsu.as_ref()?.courses();
    let roads = [south, east, westbound, north];
    let own = own_road(branch, c.dir);
    let axes = [-ISLAND_PITCH, 0., BASE, BASE + ISLAND_PITCH];
    let origins = roads.map(|r| origin(r) - if r.line.code == "K2S" { r.dir * marker(r) } else { 0. });
    // 한 지도에서는 네 선로가 처음부터 제자리에 있다. 고른 간격에서 옮겨 가면 그만큼 어긋난다.
    let exact = c.line.shared && roads.iter().all(|r| r.line.shared);
    let rows = (0..107)
        .map(|i| {
            let i = i as f64;
            let d = start + sign * i * 5.;
            let w = (d - centre) * sign;
            let far = c.place(d, -BASE, 0.);
            std::array::from_fn(|k| {
                let r = roads[k];
                let main = k == 1 || k == 2;
                let forward = (if main { -1. } else { 1. }) * r.dir;
                let local = c.place(d, (axes[own] - axes[k]) * if own < 2 { 1. } else { -1. }, 0.);
                if k == own {
                    return [local.x, local.y, local.z, local.roll * sign];
                }
                // Continue the non-player line past the junction and out of the
                // local scene, rather than cutting it off just beyond the bridge.
                let passive = main == branch;
                let run = w + if passive { js::max(0., i - 85.) * if main { 1. } else { 9. } } else { 0. };
                let p = r.frame(origins[k] + forward * run);
                let t = if exact { 1. } else { smoothstep(0., 12., i) };
                let u = if passive { 0. } else { smoothstep(88., 106., i) };
                [
                    mix(mix(local.x, p.x, t), far.x, u),
                    mix(mix(local.y, p.y, t), far.y, u),
                    mix(mix(local.z, p.z, t), far.z, u),
                    mix(mix(local.roll * sign, p.roll * forward, t), far.roll * sign, u),
                ]
            })
        })
        .collect();
    Some(Junction { start, end, sign, branch, rows, yard: None })
}

struct West(Arc<Junction>);
pub fn seongsu_cell(c: &Course, a: f64, z: f64) -> Option<Arc<Junction>> {
    let Bounds { start, end, .. } = seongsu_bounds(c)?;
    if z <= js::min(start, end) || a >= js::max(start, end) {
        return None;
    }
    Some(c.memo.get(|| West(Arc::new(seongsu_rows(c).unwrap()))).0.clone())
}

// East of 211 the four roads share a deck. Projected OSM nodes in metres
// along the station tangent; see docs/seongsu-track-layout.md. Track order
// is the same as on the west side. The middle pair is not a depot lead.
const SCISSORS: [([f64; 3], [usize; 2]); 3] = [
    ([119., 147., 174.], [1, 2]), // 625534092/093
    ([200., 228., 257.], [0, 1]), // 625534088/089
    ([200., 228., 257.], [2, 3]), // 625534090/091
];
pub fn east_yard(c: &Course) -> Option<Junction> {
    let sources = c.track.seongsu.as_ref()?;
    let branch = c.line.code == "K2S";
    let sign = if branch { -c.dir } else { c.dir };
    let s = seongsu(c, branch, c.dir, "212");
    let centre = s.d + sign * west(c, s.d, s.d);
    // On the outbound shuttle the measured road ends at the west platform
    // marker. Replace its extrapolated tail from the back of the train.
    let start = 5. * js::round((if branch && c.dir == 1. { s.d - 45. } else { centre + sign * 110. }) / 5.);
    let first = (start - centre) * sign;
    // Ways 909585304/305 stop at nodes 5906079882/3 (498 m east).
    // Leave at least 2 m of slab for the frame behind each buffer.
    let count = ((500. - first) / 5.).ceil();
    let [east, westbound, ..] = sources.courses();
    let (a, b) = (origin(east), origin(westbound));
    let own = own_road(branch, c.dir);
    let offsets = [ISLAND_PITCH, 0., -BASE, -BASE - ISLAND_PITCH];
    let mut rows: Vec<Row> = js::range_to(0., count)
        .map(|i| {
            let d = start + sign * i * 5.;
            let u = first + i * 5.;
            let south = east.frame(a + u);
            let north = westbound.frame(b - u);
            // The yard narrows beyond the islands. Ease the map's two sharp
            // vertices before the lateral crossovers, leaving room for both cars.
            let factor = smoothstep(145., 200., u);
            let pitch = mix(ISLAND_PITCH, 4.05, factor);
            let blend = if branch && c.dir == -1. {
                smoothstep(145., 195., u)
            } else {
                smoothstep(first, if branch { 90. } else { 158. }, u)
            };
            std::array::from_fn(|k| {
                let local = c.place(d, sign * (offsets[k] - offsets[own]), 0.);
                let main = if k < 2 { south } else { north };
                let r = if k == 0 || k == 3 { pitch } else { 0. };
                let (x, z) = (main.x - main.dz * r, main.z + main.dx * r);
                let join = if !branch && k != own && r == 0. { smoothstep(425., 490., u) } else { 0. };
                if !branch && k == own {
                    return [local.x, local.y, local.z, local.roll * sign];
                }
                let t = blend * (1. - join);
                [mix(local.x, x, t), mix(local.y, main.y, t), mix(local.z, z, t), 0.]
            })
        })
        .collect();
    let mut links = Vec::with_capacity(6);
    for ([begin, mid, finish], [left, right]) in SCISSORS {
        let index = |v: f64| js::round((v - first) / 5.) as usize;
        let (i, j) = (index(begin), index(finish));
        for (from, to) in [(left, right), (right, left)] {
            let path = (i..=j)
                .map(|row| {
                    let (p, q) = (rows[row][from], rows[row][to]);
                    if row == i {
                        return p;
                    }
                    if row == j {
                        return q;
                    }
                    let u = first + row as f64 * 5.;
                    let t = if u <= mid { 0.5 * (u - begin) / (mid - begin) } else { 0.5 + 0.5 * (u - mid) / (finish - mid) };
                    std::array::from_fn(|n| mix(p[n], q[n], t))
                })
                .collect();
            links.push(Link { i, path });
        }
    }
    // The K2 scene resumes its normal pair here. On K2S there is no
    // following track section, so carry both mains beyond the buffers
    // using K2 geometry. The outside slots become the deck edges only.
    if branch {
        for i in js::range_to(1., 130.) {
            let u = first + (count + i) * 5.;
            // Match the ordinary K2 scene outside the yard: equal chainages
            // on independently digitised lines drift apart on the next curve.
            let p = east.frame(a + u);
            let q = east.place(a + u, -BASE, 0.);
            let main = [p.x, p.y, p.z, p.roll];
            let opposite = [q.x, q.y, q.z, p.roll];
            rows.push([main, main, opposite, opposite]);
        }
    }
    let end = start + sign * (rows.len() as f64 - 1.) * 5.;
    Some(Junction { start, end, sign, branch, rows, yard: Some(Yard { links, buffers: count as usize }) })
}

struct East(Arc<Junction>);
pub fn yard_cell(c: &Course, a: f64, z: f64) -> Option<Arc<Junction>> {
    c.track.seongsu.as_ref()?;
    let yard = c.memo.get(|| East(Arc::new(east_yard(c).unwrap()))).0.clone();
    let inside = if yard.branch {
        z > yard.start && yard.sign == 1. || a <= yard.start && yard.sign == -1.
    } else {
        z > js::min(yard.start, yard.end) && a < js::max(yard.start, yard.end)
    };
    inside.then_some(yard)
}

/// Offsets, in the cross section of a course at `d`, of all the roads and crossovers that the
/// two drawings on either side of Seongsu lay there.
pub fn seongsu_axes(c: &Course, d: f64) -> Vec<f64> {
    let mut out = vec![];
    for j in [seongsu_cell(c, d, d), yard_cell(c, d, d)].into_iter().flatten() {
        let at = js::max(0., (d - j.start) * j.sign / 5.);
        let (i, t) = (at.floor() as usize, at.fract());
        let p = c.frame(d);
        let mut add = |a: &RoadPoint, b: &RoadPoint| {
            let (x, z) = (mix(a[0], b[0], t), mix(a[2], b[2], t));
            out.push(((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d));
        };
        if let [a, b, ..] = &j.rows[i.min(j.rows.len())..] {
            let whole = j.yard.as_ref().is_none_or(|yard| i < yard.buffers);
            for k in (0..4).filter(|k| whole || matches!(k, 1 | 2)) {
                add(&a[k], &b[k]);
            }
        }
        for link in j.yard.iter().flat_map(|yard| &yard.links).filter(|link| i >= link.i) {
            if let Some([a, b, ..]) = link.path.get(i - link.i..) {
                add(a, b);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{check, course, Value};

    fn junction(j: Option<Junction>, centre: Option<f64>) -> Value {
        let Some(j) = j else { return Value::Null };
        let mut out = vec![
            ("start".into(), j.start.into()),
            ("end".into(), j.end.into()),
            ("sign".into(), j.sign.into()),
            ("branch".into(), j.branch.into()),
            ("rows".into(), j.rows.into()),
        ];
        if let Some(centre) = centre {
            out.push(("centre".into(), centre.into()));
        }
        if let Some(yard) = j.yard {
            let link = |l: Link| Value::object([("i", l.i.into()), ("path", l.path.into())]);
            out.push(("links".into(), yard.links.into_iter().map(link).collect::<Vec<_>>().into()));
            out.push(("buffers".into(), yard.buffers.into()));
        }
        Value::Object(out)
    }

    #[test]
    fn same_as_web() {
        check("seoul/seongsu", |case, input| {
            if case == "profile" {
                let one = |v: &Value| {
                    let labels: Vec<_> = v[0].list().iter().map(|c| Stop { code: c.text().into(), ..Stop::default() }).collect();
                    let mut profile: Vec<_> = v[2].list().iter().map(|p| [p[0].num(), p[1].num(), p[2].num()]).collect();
                    seongsu_profile(&mut profile, &v[1].nums(), &labels, v[3].num(), v[4].bool());
                    profile
                };
                return input.list().iter().map(one).collect::<Vec<_>>().into();
            }
            let [east, westbound, north, south] = [0, 1, 2, 3].map(|i| course(&input["roads"][i]));
            let mut c = Arc::into_inner(course(input)).unwrap();
            let track = Arc::make_mut(&mut c.track);
            track.seongsu = Some(Roads::new(move || [&east, &westbound, &north, &south].map(Arc::clone)));
            let mut spans = vec![];
            for a in js::upto(-480., c.length + 400., 60.) {
                let flag = |v: Option<Arc<Junction>>| if v.is_some() { 1. } else { 0. };
                spans.extend([flag(seongsu_cell(&c, a, a + 60.)), flag(yard_cell(&c, a, a + 60.)), west(&c, c.stations[1].d, a)]);
            }
            Value::object([
                ("west", junction(seongsu_rows(&c), seongsu_bounds(&c).map(|b| b.centre))),
                ("yard", junction(east_yard(&c), None)),
                ("spans", Value::F64(spans)),
            ])
        });
    }
}
