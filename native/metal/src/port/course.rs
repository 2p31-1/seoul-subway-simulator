//! src/course.ts
use crate::js;
use crate::lines::{Dir, Line, Point, Stop, clamp, mix, segment, smoothstep};
use crate::memo::Memo;
use crate::samples::Samples;
use crate::seoul::rail_curves::ease_rail_curves;
use crate::seoul::service::Service;
use crate::seoul::track_spacing::RunningSection;
use crate::warp::Warp;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Optional fields the code only compares are `None` when the web leaves
/// them out. `parallel` is false in that case.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackStop {
    pub d: f64,
    pub i: usize,
    pub side: Dir,
    pub src: f64,
    pub span: Option<f64>,
    pub platform_length: Option<f64>,
    pub width: Option<f64>,
    pub level: Option<String>,
    /// side, island, stacked or twin
    pub layout: Option<String>,
    pub platform: Option<String>,
    /// outer, inner, through, bypass or flank
    pub siding: Option<String>,
    /// Width of the island beside the third road, where only the trains on the
    /// opposite road stop at it.
    pub isle: Option<f64>,
    pub parallel: bool,
    /// Length of the platform north and south of the stop, where the train
    /// does not stop at its middle.
    pub reach: Option<[f64; 2]>,
    /// Platform edge from the track centre, shared by both directions.
    pub edge: Option<f64>,
    /// The road passes this station without a platform of its own.
    pub absent: bool,
    pub ground: Option<f64>,
    pub rail_z: Option<f64>,
    pub platform_depth: Option<f64>,
    pub elevation_source: Option<String>,
    /// 여기에 서는 가장 긴 열차의 량수. 이 계통의 열차가 더 짧을 때만 있다(seoul/berths.rs).
    pub bank: Option<f64>,
    /// `d`에서 열차의 가운데가 서는 자리까지, 이 방향의 앞쪽으로 몇 m: 이 열차, 마주 오는 열차.
    /// 긴 열차와 함께 쓰는 승강장에 서는 짧은 열차에만 있다.
    pub ahead: [f64; 2],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Platform {
    pub track: TrackStop,
    pub stop: Stop,
    pub index: usize,
    pub half: f64,
    pub outside: bool,
    pub edge: f64,
    /// 열차의 가운데가 서는 자리. `d`는 승강장의 기준이고, 짧은 열차는 그 앞쪽에 설 수 있다.
    pub berth: f64,
    /// 마주 오는 열차의 가운데가 서는 자리.
    pub meets: f64,
}
impl Platform {
    /// 승강장이나 거기에 선 열차의 끝에서 `d`까지. 그 안이면 0보다 작다.
    pub fn away(&self, d: f64) -> f64 {
        (d - self.d).abs().min((d - self.berth).abs()) - self.half
    }
}
/// The fields of `TrackStop` read as the platform's own: `s.d`, `s.side`.
impl std::ops::Deref for Platform {
    type Target = TrackStop;
    fn deref(&self) -> &TrackStop {
        &self.track
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HanCrossing {
    pub north: f64,
    pub south: f64,
    pub yongsan: f64,
    pub noryangjin: f64,
    /// main, local or express
    pub road: String,
}
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub sections: Option<Vec<RunningSection>>,
    pub han: Option<HanCrossing>,
    pub service: Option<Arc<Service>>,
    pub opposite: Option<Dir>,
    pub change_at: Option<f64>,
    pub path: Samples<Point>,
    pub stops: Vec<TrackStop>,
    /// Distance, tunnel (0 or 1) and km/h.
    pub zones: Vec<[f64; 3]>,
    /// Distance, altitude and half length.
    pub profile: Vec<[f64; 3]>,
    /// The land beside open cuts, distance and level, one list for each leg.
    pub surface: Vec<Vec<[f64; 2]>>,
    pub water: Option<Vec<[f64; 2]>>,
    /// Distance and altitude of the ground along the track, where stations
    /// alone do not describe it.
    pub ground: Option<Vec<[f64; 2]>>,
    /// The part that runs over roads of the map (seoul/rail_map.rs), with
    /// their rail levels. Its plan needs no fairing.
    pub rails: Option<crate::seoul::rail_map::Rails>,
    /// The lane of another course this track runs on (seoul/lanes.rs).
    pub lane: Option<Arc<crate::seoul::lanes::Lane>>,
    /// Rails of the opposite road above those of this one, per sample of the
    /// reference course.
    pub rise: Option<Samples<f64>>,
    /// Metres along the rails of the opposite road, by the samples of the
    /// train that runs there (seoul/lanes.rs).
    pub beside_run: Option<Samples<f64>>,
    /// The mapped distance to the opposite road and how far it applies, from 0
    /// to 1, per sample of the reference course (seoul/lanes.rs).
    pub spread: Option<Samples<[f64; 2]>>,
    /// 표본마다, 배치의 선로를 제 중심선으로 옮기는 거리(seoul/map/centre.rs).
    pub warp: Option<Arc<[Warp]>>,
    /// The course of the trains on the opposite road, where they share this one.
    pub facing: Option<crate::seoul::lanes::Facing>,
    /// Where this reference course runs over that of another line (seoul/trunk.rs).
    pub trunks: Vec<crate::seoul::trunk::On>,
    /// Lines that run beside this one on tracks of their own (scene/other_lines.rs).
    pub others: Option<Arc<crate::scene::other_lines::Others>>,
    /// K1에만 있다. 구로에서 갈라져 나가는 경부선 완행과 서울 급행의 기준 선형(scene/guro_junction.rs).
    pub fork: Option<Arc<crate::scene::other_lines::Others>>,
    /// 이 기준 선형의 위나 밑을 엇갈려 지나고 여기서도 선로를 짓는 계통(scene/crossing_line.rs). 나란한 선로가 아니므로 `others`에 넣지 않는다.
    pub crossed: Option<Arc<crate::scene::other_lines::Others>>,
    /// 이 기준 선형의 밑을 지나는 계통(scene/airport_beside.rs). 배경 선로의 높이와 자리만 여기서 읽는다.
    pub beneath: Option<Arc<crate::scene::other_lines::Others>>,
    /// 2호선과 신정지선에만 있다. 신도림과 구로 사이에서 배경 선로로 그리는 1호선(scene/line_one_beside.rs). 그 높이만 여기서 읽는다.
    pub line_one: Option<Arc<crate::scene::other_lines::Others>>,
    /// Lines that call at the stations of this reference course (scene/lane_station.rs).
    pub guests: Vec<crate::scene::lane_station::Guests>,
    /// The other roads at Seongsu, on lines K2 and K2S.
    pub seongsu: Option<Arc<crate::seoul::seongsu::Roads>>,
}
pub type Tracks = HashMap<String, [Arc<Track>; 2]>;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub dx: f64,
    pub dz: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    /// 배치의 옆 좌표를 땅으로 옮기는 셈. 대부분의 자리에서는 아무것도 옮기지 않는다.
    pub warp: Warp,
}
impl Frame {
    /// 배치에서 오른쪽으로 `x`인 것이 땅 위에서 오른쪽 몇 m에 놓이는가.
    pub fn onto(&self, x: f64) -> f64 {
        self.warp.onto(x)
    }
    /// 땅 위에서 오른쪽으로 `x`인 자리의 배치 좌표.
    pub fn flat(&self, x: f64) -> f64 {
        self.warp.flat(x)
    }
}

pub const STEP: f64 = 2.;
pub const MARGIN: f64 = 500.;

// Surveyed station structures can extend beyond a six-car formation.
// span is an inferred length, so retain its tighter clamp elsewhere.
fn half_platform(s: &TrackStop, half_train: f64) -> f64 {
    match s.platform_length {
        Some(l) => l * 0.5,
        None => clamp(s.span.unwrap_or(0.) / 2., half_train + 5., half_train + 16.),
    }
}
fn mix_angle(a: f64, b: f64, t: f64) -> f64 {
    a + js::atan2(js::sin(b - a), js::cos(b - a)) * t
}

/// 기준 선형의 옮김. 줄기를 타는 표본에서는 줄기의 것(`trunk`)이고, 나머지에서는 제 표다.
fn warps(data: &Track, n: usize, trunk: impl Fn(usize) -> Option<Warp>) -> Arc<[Warp]> {
    if data.trunks.iter().all(|on| on.course.warps.is_empty()) {
        return data.warp.clone().unwrap_or_default();
    }
    let own = |i: usize| data.warp.as_ref().and_then(|w| w.get(i)).copied().unwrap_or_default();
    (0..n).map(|i| trunk(i).unwrap_or_else(|| own(i))).collect()
}

// The same constraint must apply from either end of an S-bend. Pin a
// zero between opposite signs before clipping, so a high value on one
// side cannot force the wrong rail up on the other side.
fn limit_cant(rise: &mut [f32]) {
    let rate = 0.00125 * STEP;
    let n = rise.len();
    for i in 1..n {
        if rise[i] as f64 * (rise[i - 1] as f64) < 0. {
            for k in [i - 1, i] {
                let v = rise[k] as f64;
                rise[k] = (js::sign(v) * js::min(v.abs(), rate / 2.)) as f32;
            }
        }
    }
    let clip = |v: f32, near: f32| clamp(v as f64, js::min(0., near as f64) - rate, js::max(0., near as f64) + rate) as f32;
    for i in 1..n {
        rise[i] = clip(rise[i], rise[i - 1]);
    }
    for i in (0..n - 1).rev() {
        rise[i] = clip(rise[i], rise[i + 1]);
    }
}

/// Smooth the changes of grade into the level stretches in stations.
/// Heights are based on the GSI surface, public depths and estimates.
/// They are not as-built rail survey elevations.
pub fn elevation(profile: &[[f64; 3]], d: f64) -> f64 {
    let i = segment(profile, d, |p| p[0]);
    let [a, y, r] = profile[i];
    let [b, z, s] = profile[i + 1];
    let length = b - a - s - r;
    let ease = js::min(70., length * 0.145);
    let x = clamp(d - a - r, 0., length);
    let run = if x < ease {
        x * x / (2. * ease)
    } else if x > length - ease {
        length - ease - js::pow(length - x, 2.) / (2. * ease)
    } else {
        x - ease / 2.
    };
    mix(y, z, run / (length - ease))
}

fn loop_path(path: &[Point], lap: f64) -> Vec<Point> {
    let n = path.len();
    let ([x, z, _], [a, b, _], [u, v, _]) = (path[0], path[n - 2], path[1]);
    // The cut inside an existing chord is not an extra survey vertex.
    let split = usize::from(((x - a) * (v - z) - (z - b) * (u - x)).abs() < 1e-7);
    let before = path.partition_point(|p| p[2] < lap - MARGIN).saturating_sub(2);
    let after = (path.partition_point(|p| p[2] < MARGIN) + 2).min(n);
    let mut points = Vec::with_capacity(n - before + n + after);
    points.extend(path[before..n - 1].iter().map(|&[x, z, d]| [x, z, d - lap]));
    points.extend_from_slice(&path[split..n - split]);
    points.extend(path[1..after].iter().map(|&[x, z, d]| [x, z, d + lap]));
    points
}

/// The distance `metres` along the rails from `d`, with the length of the rails
/// up to each sample. Without it distances are lengths themselves.
fn along(run: &[f64], d: f64, metres: f64) -> f64 {
    if run.is_empty() {
        return d + metres;
    }
    let at = |d: f64| {
        let t = clamp((d + MARGIN) / STEP, 0., (run.len() - 1) as f64);
        let i = (t as usize).min(run.len() - 2);
        mix(run[i], run[i + 1], t - i as f64)
    };
    let start = at(d);
    (0..3).fold(d + metres, |e, _| e + metres - (at(e) - start))
}
/// Eased bends are shorter than the surveyed line. Trains on both roads
/// measure along the rails once they share the course.
fn runs(data: &Track) -> bool {
    data.lane.is_some() || data.rise.is_some() || data.trunks.iter().any(|on| !on.measured())
}
/// The length of the rails up to each sample.
fn lengths(x: &[f64], z: &[f64]) -> Vec<f64> {
    let mut sum = 0.;
    let step = |i: usize| {
        let k = i.saturating_sub(1);
        sum += js::hypot(&[x[i] - x[k], z[i] - z[k]]);
        sum
    };
    (0..x.len()).map(step).collect()
}
/// 선형을 가리는 번호. 0은 쓰지 않는다. 주소는 버린 선형의 것을 다시 쓸 수 있어 열쇠가 되지 못한다.
fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
/// Physical metres along the chosen directional track. East +X, north -Z.
pub struct Course {
    /// 만든 선형마다 다르다(recent.rs).
    pub(crate) id: u64,
    pub line: Arc<Line>,
    pub dir: Dir,
    pub stations: Vec<Platform>,
    pub track: Arc<Track>,
    pub length: f64,
    pub half_train: f64,
    pub length_of_car: f64,
    /// For `WeakMap<Course, …>`.
    pub memo: Memo,
    /// 표본과 역의 자리만으로 정해지는 표. 표본을 나눠 쓰는 선형(`again`, `relaid`)끼리 함께 쓴다. 승강장 끝선, 옮김(`warps`),
    /// 건너편 열차, 옆 노선에 기대는 값은 여기에 두지 않고 `memo`에 둔다.
    pub shape: Arc<Memo>,
    x: Samples<f64>,
    z: Samples<f64>,
    y: Samples<f32>,
    heading: Samples<f64>,
    bank: Samples<f32>,
    curves: Samples<f32>,
    speed: Samples<f32>,
    advisory: Samples<f32>,
    tunnels: Samples<u8>,
    /// Metres along the rails up to each sample, where distances are those
    /// of a reference course beside this road.
    run: Samples<f64>,
    /// 표본마다의 옮김. 옮기는 것이 없는 선형에서는 비어 있다.
    warps: Arc<[Warp]>,
}
impl Course {
    pub fn new(line: &Arc<Line>, dir: Dir, tracks: &Tracks) -> Self {
        Self::with_smoothing(line, dir, tracks, true)
    }
    pub fn with_smoothing(line: &Arc<Line>, dir: Dir, tracks: &Tracks, smooth_curves: bool) -> Self {
        let data = tracks.get(&line.code).expect("no track for the line")[if dir > 0. { 0 } else { 1 }].clone();
        let length = data.stops.last().unwrap().d;
        let half_train = line.train.count * line.train.length / 2.;
        let half_platform = |s: &TrackStop| half_platform(s, half_train);
        let n = ((length + 2. * MARGIN) / STEP).ceil() as usize + 1;
        let (mut xx, mut zz, mut hh) = (vec![0.; n], vec![0.; n], vec![0f64; n]);
        let (mut yy, mut cc, mut vv, mut signs) = (vec![0f32; n], vec![0f32; n], vec![0f32; n], vec![0f32; n]);
        let mut tt = vec![0u8; n];
        // Sample the real approach on both sides of the loop seam. Include
        // adjacent vertices so the curve fit sees the same bend at both ends.
        let looped = line.code == "K2" && line.stops[0].code == line.stops.last().unwrap().code && length > 2. * MARGIN;
        let padded;
        let rails = if looped {
            padded = Track { path: loop_path(&data.path, length).into(), stops: data.stops.clone(), ..Track::default() };
            &padded
        } else {
            data.as_ref()
        };
        let (mut j, mut q) = (0, 0);
        for i in 0..n {
            let d = i as f64 * STEP - MARGIN;
            while j + 2 < rails.path.len() && rails.path[j + 1][2] < d {
                j += 1;
            }
            // Beyond the seam of a circle lies its other end, with its levels and tunnels.
            let ground = if looped && !(0. ..=length).contains(&d) { d.rem_euclid(length) } else { d };
            if looped {
                q = data.zones.partition_point(|z| z[0] <= ground).saturating_sub(1);
            }
            while q + 1 < data.zones.len() && data.zones[q + 1][0] <= ground {
                q += 1;
            }
            let (a, b) = (rails.path[j], rails.path[j + 1]);
            let f = (d - a[2]) / (b[2] - a[2]);
            xx[i] = mix(a[0], b[0], f);
            zz[i] = mix(a[1], b[1], f);
            vv[i] = js::min(line.max, js::or(data.zones[q][2], line.max)) as f32;
            tt[i] = data.zones[q][1] as u8;
            yy[i] = elevation(&data.profile, ground) as f32;
        }
        if let Some(crate::seoul::rail_map::Rails { from, to, level }) = &data.rails {
            let mut k = 1;
            for i in ((from + MARGIN) / STEP).ceil() as usize..n {
                let d = i as f64 * STEP - MARGIN;
                if d > *to {
                    break;
                }
                while k < level.len() - 1 && level[k][0] < d {
                    k += 1;
                }
                let ([a, y], [b, z]) = (level[k - 1], level[k]);
                yy[i] = mix(y, z, (d - a) / (b - a)) as f32;
            }
        }
        let seoul = line.code.starts_with('K');
        if let Some(lane) = &data.lane {
            let [x, z, y, _] = &lane.points;
            (xx, zz) = (x.to_vec(), z.to_vec());
            yy = y.iter().map(|y| *y as f32).collect();
        } else if smooth_curves && seoul {
            ease_rail_curves(&mut xx, &mut zz, &tt, line, rails, &half_platform, STEP, MARGIN);
            crate::seoul::map::l1::hold_bay(line, &data, &mut xx, &zz);
            crate::seoul::map::l1::hold_centre(line, &data, &mut xx, &mut zz);
            crate::seoul::map::pairs::hold(line, &data, &tt, &mut xx, &mut zz);
        } else {
            let (xs, zs) = (xx.clone(), zz.clone());
            // Flatten cartographic vertices into a continuous tangent.
            for i in 0..n {
                let (mut x, mut z, mut w) = (0., 0., 0.);
                for h in -17i32..=17 {
                    let p = (i as i64 + h as i64).clamp(0, n as i64 - 1) as usize;
                    let h = h as f64;
                    let a = js::exp(-h * h / 61.);
                    x += xs[p] * a;
                    z += zs[p] * a;
                    w += a;
                }
                xx[i] = x / w;
                zz[i] = z / w;
            }
        }
        if seoul && data.lane.is_none() {
            // Local trains leave the through road for the loop at their platform.
            let aside = |d: f64| crate::seoul::map::aside(line, &data, &half_platform, d);
            let (xs, zs) = (xx.clone(), zz.clone());
            for i in 1..n - 1 {
                let x = aside(i as f64 * STEP - MARGIN);
                if x != 0. {
                    let (u, v) = (xs[i + 1] - xs[i - 1], zs[i + 1] - zs[i - 1]);
                    let l = js::hypot(&[u, v]);
                    xx[i] -= x * v / l;
                    zz[i] += x * u / l;
                }
            }
        }
        let on_trunk = |i: usize| {
            let d = i as f64 * STEP - MARGIN;
            crate::seoul::trunk::on_trunk(&data.trunks, d).map(|(on, w)| (on, d, w))
        };
        let laid = if data.trunks.is_empty() { vec![] } else { crate::spread::map(n, |i| on_trunk(i).map(|(on, d, w)| (on.laid(d), w))) };
        for (i, at) in laid.iter().enumerate() {
            if let Some((([x, z, y], _), w)) = *at {
                (xx[i], zz[i], yy[i]) = (mix(xx[i], x, w), mix(zz[i], z, w), mix(yy[i] as f64, y, w) as f32);
            }
        }
        let warps = match &data.lane {
            Some(lane) => lane.warps(n),
            None => warps(&data, n, |i| laid[i].map(|((_, warp), w)| warp.eased(w))),
        };
        drop(laid);
        for i in 0..n {
            let (a, b) = (i.saturating_sub(3), (i + 3).min(n - 1));
            let raw = js::atan2(xx[a] - xx[b], zz[a] - zz[b]);
            hh[i] = if i > 0 { mix_angle(hh[i - 1], raw, 1.) } else { raw };
        }
        let mut guide = line.max;
        for i in (0..n).rev() {
            let (a, b) = (i.saturating_sub(7), (i + 7).min(n - 1));
            cc[i] = ((hh[b] - hh[a]) / ((b - a) as f64 * STEP)) as f32;
            let curve_v = line.drive.bend_speed(cc[i] as f64);
            let upper = js::min(vv[i] as f64 - 0.8, curve_v);
            guide = js::min((js::pow(guide / 3.6, 2.) + 1.18 * STEP).sqrt() * 3.6, upper);
            signs[i] = guide as f32;
        }
        let ix = |d: f64| clamp(js::round((d + MARGIN) / STEP), 1., (n - 2) as f64) as usize;
        // Seoul reports R140 at Gwanghwamun (https://news.seoul.go.kr/citybuild/archives/200564).
        // The short chord picks up individual map vertices there. Use a longer
        // heading baseline within the sustained arc, keeping local tangents at
        // the reverse curves and the original conservative driving advisory.
        if line.code.starts_with("K1") {
            let (from, to) = if dir == 1. { ("종각", "시청") } else { ("시청", "종각") };
            let name = |s: &TrackStop| line.stops[s.i].name.as_str();
            if let Some(j) = data.stops.iter().position(|s| name(s) == from)
                && let Some(end) = data.stops.get(j + 1)
                && name(end) == to
            {
                let half = (60. / STEP) as usize;
                for i in ix(data.stops[j].d)..ix(end.d) {
                    let arc = (hh[i + half] - hh[i - half]) / 120.;
                    let c = cc[i] as f64;
                    if c * arc > 0. {
                        cc[i] = mix(c, arc, smoothstep(1. / 250., 1. / 180., arc.abs())) as f32;
                    }
                }
            }
        }
        // Estimate equilibrium cant from signed curvature, then smooth over a
        // bogie transition. These are design assumptions, not survey data.
        let mut bank = vec![0f32; n];
        if seoul && line.train.gauge > 0. && line.code != "Kp" {
            let gauge = line.train.gauge + 0.067;
            let rise: Vec<f32> = (0..n)
                .map(|i| {
                    let (a, b) = (i.saturating_sub(16), (i + 16).min(n - 1));
                    let curvature = (hh[b] - hh[a]) / ((b - a) as f64 * STEP);
                    clamp(gauge * curvature * js::pow(vv[i] as f64 * 0.78 / 3.6, 2.) / 9.81, -0.13, 0.13) as f32
                })
                .collect();
            // Positive yaw turns left in this frame, raising the right rail.
            // The long averaging window can straddle a reversal. Stop the
            // transition at the local inflection, regardless of running side.
            let mut sum = 0.;
            for i in 0..n {
                if i == 0 {
                    for v in &rise[..=10] {
                        sum += *v as f64;
                    }
                } else {
                    let entering = rise.get(i + 10).map_or(0., |v| *v as f64);
                    let leaving = i.checked_sub(11).map_or(0., |k| rise[k] as f64);
                    sum += entering - leaving;
                }
                // Straight tangents can carry roundoff of either sign after yaw unwrap.
                let agrees = |k: usize| {
                    let c = cc[k] as f64;
                    c.abs() < 1e-10 || sum * c >= 0.
                };
                // 굽이가 바뀌는 자리는 표본 사이에 있다. 한쪽 표본만 0이면 그 사이에서 2.5 mm까지 반대쪽 레일이 높고, 표본이
                // 어긋나 있는 상행이 그것을 읽는다. 한 지도에서는 바뀌는 자리의 두 표본을 모두 눕힌다.
                let beside = !line.shared || agrees(i.saturating_sub(1)) && agrees((i + 1).min(n - 1));
                if agrees(i) && beside {
                    bank[i] = (sum / 21.) as f32;
                }
            }
            // Keep the platform and the whole boarding envelope level. Limit
            // change of rail height to 1.25 mm per metre in both directions.
            for s in &data.stops {
                let half = half_platform(s) + 35.;
                bank[ix(s.d - half)..=ix(s.d + half)].fill(0.);
                // All four Seongsu roads leave one level slab. Only branch stop
                // nodes are at the leading cab, and on the shared map not even those.
                if (line.code == "K2" || line.code == "K2S") && line.stops[s.i].code == "211" {
                    let ahead = if line.shared { 0. } else { 99. };
                    let centre = s.d - if line.code == "K2S" { ahead } else { 0. };
                    bank[ix(centre - 155.)..=ix(centre + 155.)].fill(0.);
                }
            }
            limit_cant(&mut bank);
            for v in &mut bank {
                *v = js::asin(*v as f64 / gauge) as f32;
            }
            // Both roads of one level lie on rails drawn with the cant of the reference course.
            // A road at a level of its own has its own rails.
            if let Some(lane) = &data.lane {
                const LEVEL: f64 = 0.3;
                for (i, v) in bank.iter_mut().enumerate() {
                    let [y, _, roll] = lane.course.tilt(lane.reference(i as f64 * STEP - MARGIN));
                    let own = smoothstep(0., LEVEL, (y - yy[i] as f64).abs());
                    *v = mix(-roll, *v as f64, own) as f32;
                }
            }
            for (i, v) in bank.iter_mut().enumerate() {
                if let Some((on, d, w)) = on_trunk(i) {
                    *v = mix(*v as f64, on.course.tilt(on.at(d))[2], w) as f32;
                }
            }
        }
        if let Some(lane) = &data.lane {
            // Offsets are measured across the reference course.
            hh = lane.points[3].to_vec();
        }
        for i in 0..n {
            if let Some((on, d, w)) = on_trunk(i) {
                // So are those of a line that follows another.
                hh[i] = mix_angle(hh[i], on.course.tilt(on.at(d))[1], w);
            }
        }
        let run = if runs(&data) { lengths(&xx, &zz) } else { vec![] };
        let mut course = Self {
            id: next_id(),
            line: line.clone(),
            dir,
            stations: vec![],
            track: data.clone(),
            length,
            half_train,
            length_of_car: line.train.length,
            memo: Memo::default(),
            shape: Arc::default(),
            x: xx.into(),
            z: zz.into(),
            y: yy.into(),
            heading: hh.into(),
            bank: bank.into(),
            curves: cc.into(),
            speed: vv.into(),
            advisory: signs.into(),
            tunnels: tt.into(),
            run: run.into(),
            warps,
        };
        course.stations = course.platforms(None);
        course
    }
    /// 표본에 들지 않는 것(승강장 끝선, `beside_run`, `facing`)만 다른 선로의 선형. 표본은 이 선형의 것을 함께 쓴다.
    pub fn again(&self, track: Arc<Track>) -> Self {
        let mut course = self.sampled(track);
        course.stations = course.platforms(None);
        course
    }
    /// 표본을 함께 쓰고 역은 아직 없는 선형.
    fn sampled(&self, track: Arc<Track>) -> Self {
        debug_assert!(track.path.len() == self.track.path.len() && track.stops.len() == self.track.stops.len());
        Self {
            id: next_id(),
            line: self.line.clone(),
            dir: self.dir,
            stations: vec![],
            length: self.length,
            half_train: self.half_train,
            length_of_car: self.length_of_car,
            memo: Memo::default(),
            shape: self.shape.clone(),
            x: self.x.clone(),
            z: self.z.clone(),
            y: self.y.clone(),
            heading: self.heading.clone(),
            bank: self.bank.clone(),
            curves: self.curves.clone(),
            speed: self.speed.clone(),
            advisory: self.advisory.clone(),
            tunnels: self.tunnels.clone(),
            run: self.run.clone(),
            warps: self.warps.clone(),
            track,
        }
    }
    /// 평면과 높이를 다듬는 데 드는 값은 그대로이고 `rise`, `spread`, `warp`, 열차가 서는 자리(`ahead`)만 다른 선로의 선형.
    /// 다듬은 표본은 이 선형의 것을 쓰고, 레일을 따라 잰 길이와 옮김만 새로 셈한다. 1호선은 `rise`가 있으면 더 바짝
    /// 다듬으므로(rail_curves.rs) 그것이 새로 생길 때는 쓰지 못한다.
    pub fn relaid(&self, track: Arc<Track>) -> Self {
        let same = self.track.rise.is_some() == track.rise.is_some();
        debug_assert!(same || !self.line.code.starts_with("K1"));
        debug_assert!(self.track.lane.is_none() && track.lane.is_none());
        let mut course = self.sampled(track);
        if !same {
            // 기준 선형인지에 따라 달라지는 표가 있다.
            course.shape = Arc::default();
        }
        if runs(&course.track) != self.has_run() {
            course.run = if self.has_run() { Samples::default() } else { lengths(&self.x, &self.z).into() };
        }
        // 줄기는 그대로이므로 줄기를 타는 표본의 옮김도 그대로다.
        let kept = match (&self.track.warp, &course.track.warp) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        if !kept {
            let trunk = |i: usize| crate::seoul::trunk::on_trunk(&course.track.trunks, i as f64 * STEP - MARGIN).map(|_| self.warps[i]);
            course.warps = warps(&course.track, self.samples(), trunk);
        }
        course.stations = course.platforms(Some(self));
        course
    }
    /// `like`는 표본이 같은 선형이다. 레일을 따라 잰 길이와 서는 자리도 같은 역의 끝선은 거기서 가져온다.
    fn platforms(&self, like: Option<&Self>) -> Vec<Platform> {
        let (course, data, line, length) = (self, &self.track, &self.line, self.length);
        let platform = |index: usize| {
            let s = &data.stops[index];
            let half = half_platform(s, self.half_train);
            let known = like.filter(|c| c.has_run() == course.has_run()).map(|c| &c.stations[index]);
            let known = known.filter(|p| p.track.edge.is_none() && p.half == half && (p.d, p.side, p.ahead[0]) == (s.d, s.side, s.ahead[0]));
            Platform {
                track: s.clone(),
                stop: line.stops[s.i].clone(),
                half,
                index,
                outside: !course.tunnel(s.d),
                edge: s.edge.unwrap_or_else(|| known.map_or_else(|| course.platform_edge(s, half), |p| p.edge)),
                berth: if s.ahead[0] == 0. { s.d } else { course.shift(s.d, s.ahead[0]) },
                meets: match &data.lane {
                    _ if s.ahead[1] == 0. => s.d,
                    // 상행에게 마주 오는 열차는 기준 선형을 달린다.
                    Some(lane) => length - lane.course.shift(length - s.d, -s.ahead[1]),
                    None => course.shift_beside(s.d, s.ahead[1]),
                },
            }
        };
        // 끝선을 새로 재는 역은 오래 걸린다.
        crate::spread::few(data.stops.len(), platform)
    }
    /// `a`와 `b` 사이에서 배치를 옮기는 곳이 있는가.
    pub fn warped(&self, a: f64, b: f64) -> bool {
        !self.warps.is_empty() && self.warps[self.ix(a.min(b))..=self.ix(a.max(b))].iter().any(Warp::moves)
    }
    /// The Seoul circle is rotated to the chosen departure station.
    /// Only a complete circuit shares track on either side of distance zero.
    pub fn closed_circuit(&self) -> bool {
        let stops = &self.line.stops;
        self.line.code == "K2" && stops[0].code == stops.last().unwrap().code
    }
    /// Whether two places in `stations` are the same one: the circle ends where
    /// it began.
    pub fn same_station(&self, a: usize, b: usize) -> bool {
        a == b || a.abs_diff(b) == self.stations.len() - 1 && self.closed_circuit()
    }
    /// Whether something from `a` to `b` is nearer than `reach` along the
    /// track, on a circle also beyond the place where it closes.
    pub fn within(&self, [a, b]: [f64; 2], d: f64, reach: f64) -> bool {
        let round = if self.closed_circuit() { self.length } else { 0. };
        [d, d - round, d + round].iter().any(|d| a < d + reach && b > d - reach)
    }
    /// Local layout coordinates put the opposite line at positive x.
    /// Keep signs readable when placing this layout on right-running tracks.
    pub fn layout_sign(&self, d: f64) -> Dir {
        let opposite = self.track.opposite.unwrap_or(1.);
        match self.track.change_at {
            Some(at) if d >= at => {
                if opposite == 1. {
                    -1.
                } else {
                    1.
                }
            }
            _ => opposite,
        }
    }
    pub fn door_side(&self, s: &TrackStop) -> Dir {
        s.side * self.layout_sign(s.d)
    }
    /// The wheelsets follow the track. A long rigid coach joins the two
    /// bogie pivots on a chord and overhangs the outside of bends at each end.
    pub fn coach(&self, d: f64) -> Frame {
        let span = self.length_of_car * 0.348;
        let (a, b) = (self.frame(self.shift(d, -span)), self.frame(self.shift(d, span)));
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let n = js::or(js::hypot(&[dx, dz]), 1.);
        Frame {
            x: (a.x + b.x) / 2.,
            y: (a.y + b.y) / 2.,
            z: (a.z + b.z) / 2.,
            dx: dx / n,
            dz: dz / n,
            yaw: js::atan2(-dx, -dz),
            pitch: js::atan2(b.y - a.y, n),
            roll: (a.roll + b.roll) / 2.,
            warp: Warp::default(),
        }
    }
    /// Lateral extent of the coach at the longitudinal coordinate z in that
    /// coach's local frame. Used for clearance and retractable boarding
    /// plates. `body` is `coach(centre)` unless the caller has it already.
    pub fn body_edge(&self, centre: f64, z: f64, side: Dir, body: Option<Frame>) -> f64 {
        let body = body.unwrap_or_else(|| self.coach(centre));
        let side = side * self.layout_sign(centre);
        let p = self.frame(self.shift(centre, -z));
        let x = body.x - body.dx * z - body.dz * side * self.line.train.width * 0.5;
        let y = body.z - body.dz * z + body.dx * side * self.line.train.width * 0.5;
        side * ((x - p.x) * (-p.dz) + (y - p.z) * p.dx)
    }
    fn platform_edge(&self, st: &TrackStop, half: f64) -> f64 {
        let car = &self.line.train;
        let extent = car.length * 0.5;
        let mut swept = car.width * 0.5 + 0.028;
        // Sample moving and stopped cars. Use a small additional allowance for
        // suspension movement, track tessellation and the curved screen-door sill.
        let mut sweep = |at: f64| {
            for centre in js::through(at - half - extent, at + half + extent, 1.) {
                let p = self.coach(centre);
                for z in js::through(-extent, extent + 0.01, 1.) {
                    if (centre - z - at).abs() > half + 0.5 {
                        continue;
                    }
                    swept = js::max(swept, self.body_edge(centre, z, st.side, Some(p)));
                }
            }
        };
        sweep(st.d);
        // 승강장의 앞쪽에 서는 짧은 열차는 거기서도 닿지 않아야 한다.
        if st.ahead[0] != 0. {
            sweep(self.shift(st.d, st.ahead[0]));
        }
        swept + 0.06
    }
    /// The distance `metres` along the rails from `d`. Cars of a train and
    /// doors of a platform are spaced by this.
    pub fn shift(&self, d: f64, metres: f64) -> f64 {
        along(&self.run, d, metres)
    }
    /// `shift` and `car` on the rails of the opposite road.
    pub fn shift_beside(&self, d: f64, metres: f64) -> f64 {
        let Some(run) = &self.track.beside_run else { return self.shift(d, metres) };
        self.length - along(run, self.length - d, -metres)
    }
    pub fn car_beside(&self, d: f64, i: f64) -> f64 {
        self.shift_beside(d, self.half_train - (i + 0.5) * self.length_of_car)
    }
    /// Centre of car `i` of a train whose middle is at `d`.
    pub fn car(&self, d: f64, i: f64) -> f64 {
        if self.run.is_empty() {
            return d + self.half_train - (i + 0.5) * self.length_of_car;
        }
        self.shift(d, self.half_train - (i + 0.5) * self.length_of_car)
    }
    /// The course that the scenery is built on, the same whichever way a train
    /// goes. Its distances are `length - d` for a train on a lane beside it.
    pub fn map(self: &Arc<Self>) -> Arc<Self> {
        self.track.lane.as_ref().map_or_else(|| self.clone(), |lane| lane.course.clone())
    }
    /// How far the rails of the opposite road lie above those of this one.
    pub fn beside(&self, d: f64) -> f64 {
        if let Some(lane) = &self.track.lane {
            return -lane.course.beside(lane.reference(d));
        }
        let Some(rise) = &self.track.rise else { return 0. };
        let t = clamp((d + MARGIN) / STEP, 0., (rise.len() - 1) as f64);
        let i = (t as usize).min(rise.len() - 2);
        mix(rise[i], rise[i + 1], t - i as f64)
    }
    /// Whether the opposite road has levels of its own anywhere.
    pub fn uneven(&self) -> bool {
        self.track.lane.as_ref().map_or(self, |lane| &lane.course).track.rise.is_some()
    }
    /// Whether distances are not lengths along the rails.
    pub fn has_run(&self) -> bool {
        !self.run.is_empty()
    }
    /// 옮김의 표가 있는가.
    pub fn has_warps(&self) -> bool {
        !self.warps.is_empty()
    }
    pub fn samples(&self) -> usize {
        self.x.len()
    }
    pub fn travel_index(&self, i: usize) -> usize {
        if self.dir == 1. { i } else { self.stations.len() - 1 - i }
    }
    pub fn before(&self, d: f64) -> &Platform {
        &self.stations[segment(&self.stations, d, |s| s.d)]
    }
    pub fn nearest(&self, d: f64) -> &Platform {
        let first = self.before(d);
        let second = &self.stations[first.index + 1];
        if d - first.d < second.d - d { first } else { second }
    }
    /// 시간표의 호출은 역의 기준 `d`로 적혀 있다. 그 사이를 달리는 열차의 가운데가 실제로 있는 자리.
    /// `against`는 마주 오는 열차인가이다.
    pub fn on_the_way(&self, at: f64, against: bool) -> f64 {
        let off = |s: &Platform| if against { s.meets - s.d } else { s.berth - s.d };
        if self.stations.iter().all(|s| off(s) == 0.) {
            return at;
        }
        let i = self.stations.partition_point(|s| s.d < at).clamp(1, self.stations.len() - 1);
        let (a, b) = (&self.stations[i - 1], &self.stations[i]);
        at + mix(off(a), off(b), clamp((at - a.d) / js::max(b.d - a.d, 1.), 0., 1.))
    }
    pub fn surface_level(&self, d: f64) -> f64 {
        let round = self.closed_circuit() && !(0. ..=self.length).contains(&d);
        let d = if round { d.rem_euclid(self.length) } else { d };
        // The land beside a cut is known in more detail than the ground of its leg.
        if let Some(leg) = self.track.surface.iter().find(|l| d >= l[0][0] && d <= l[l.len() - 1][0]) {
            let i = leg.partition_point(|p| p[0] < d).max(1);
            let ([a, y], [b, z]) = (leg[i - 1], leg[i]);
            return mix(y, z, (d - a) / (b - a));
        }
        if let Some(land) = &self.track.ground {
            let i = (1..land.len() - 1).find(|&i| land[i][0] >= d).unwrap_or(land.len() - 1);
            let ([p, a], [q, b]) = (land[i - 1], land[i]);
            return mix(a, b, clamp((d - p) / (q - p), 0., 1.));
        }
        let a = self.before(d);
        let b = &self.stations[a.index + 1];
        mix(a.ground.unwrap_or(0.), b.ground.unwrap_or(0.), clamp((d - a.d) / (b.d - a.d), 0., 1.))
    }
    /// Route distance for the generalised map.
    pub fn chainage(&self, d: f64) -> f64 {
        let a = self.before(d);
        let b = &self.stations[a.index + 1];
        mix(a.stop.d, b.stop.d, clamp((d - a.d) / (b.d - a.d), 0., 1.))
    }
    fn ix(&self, d: f64) -> usize {
        clamp(js::round((d + MARGIN) / STEP), 1., (self.x.len() - 2) as f64) as usize
    }
    pub fn limit(&self, d: f64) -> f64 {
        self.speed[self.ix(d)] as f64
    }
    pub fn tunnel(&self, d: f64) -> bool {
        self.tunnels[self.ix(d)] != 0
    }
    pub fn suggested(&self, d: f64) -> f64 {
        self.advisory[self.ix(d)] as f64
    }
    pub fn curvature(&self, d: f64) -> f64 {
        self.curves[self.ix(d)] as f64
    }
    pub fn grade(&self, d: f64) -> f64 {
        let i = self.ix(d);
        (self.y[i + 1] as f64 - self.y[i - 1] as f64) / (2. * STEP)
    }
    /// `d` 앞의 표본과, 거기서 다음 표본까지의 몫.
    fn between(&self, d: f64) -> (usize, f64) {
        let t = clamp((d + MARGIN) / STEP, 1., (self.x.len() - 2) as f64);
        (t as usize, t - (t as usize) as f64)
    }
    /// `frame`의 y, yaw, roll만. 표본마다 물을 때 쓰지 않을 옮김과 각도를 셈하지 않는다.
    fn tilt(&self, d: f64) -> [f64; 3] {
        let (i, f) = self.between(d);
        [
            mix(self.y[i] as f64, self.y[i + 1] as f64, f),
            mix(self.heading[i], self.heading[i + 1], f),
            mix(self.bank[i] as f64, self.bank[i + 1] as f64, f),
        ]
    }
    pub fn frame(&self, d: f64) -> Frame {
        let (i, f) = self.between(d);
        let yaw = mix(self.heading[i], self.heading[i + 1], f);
        let (sin, cos) = js::sin_cos(yaw);
        Frame {
            x: mix(self.x[i], self.x[i + 1], f),
            y: mix(self.y[i] as f64, self.y[i + 1] as f64, f),
            z: mix(self.z[i], self.z[i + 1], f),
            dx: -sin,
            dz: -cos,
            yaw,
            pitch: js::atan(self.grade(d)),
            roll: mix(self.bank[i] as f64, self.bank[i + 1] as f64, f),
            warp: if self.warps.is_empty() { Warp::default() } else { self.warps[i].between(&self.warps[i + 1], f) },
        }
    }
    /// `height` is 0 when the web leaves it out.
    pub fn place(&self, d: f64, lateral: f64, height: f64) -> Frame {
        let mut p = self.frame(d);
        let right = p.onto(lateral);
        p.x -= p.dz * right;
        p.z += p.dx * right;
        p.y += height;
        p.warp = p.warp.aside(lateral);
        p
    }
}

#[cfg(test)]
impl Course {
    /// 표본, 옮김, 역이 비트까지 같은가.
    pub(crate) fn assert_same(&self, other: &Self, what: &str) {
        let wide = |c: &Self| [&c.x, &c.z, &c.heading, &c.run].map(|list| list.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
        let narrow = |c: &Self| [&c.y, &c.bank, &c.curves, &c.speed, &c.advisory].map(|list| list.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
        assert!(wide(self) == wide(other), "{what}: x, z, heading, run");
        assert!(narrow(self) == narrow(other), "{what}: y, bank, curves, speed, advisory");
        assert!(self.tunnels[..] == other.tunnels[..], "{what}: tunnels");
        assert_eq!((self.dir, self.length, self.half_train, self.length_of_car), (other.dir, other.length, other.half_train, other.length_of_car), "{what}");
        assert_eq!(self.warps.len(), other.warps.len(), "{what}: warps");
        // 글로 적으면 0과 -0도 갈린다.
        for (i, (a, b)) in self.warps.iter().zip(&*other.warps).enumerate() {
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "{what}: warp {i}");
        }
        assert_eq!(format!("{:?}", self.stations), format!("{:?}", other.stations), "{what}: stations");
    }
}
/// 상행이 받아 둔 옮김은 기준 선형에서 그 자리마다 본 것이고, `tilt`는 `frame`의 값이다.
#[test]
fn a_lane_sees_the_shifts_of_its_reference() {
    use crate::seoul::network::Database;
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let mut moved = 0;
    for key in ["K1S", "K4", "K6"] {
        let [_, up] = db.trunk(key);
        let lane = up.track.lane.as_ref().unwrap();
        let c = &lane.course;
        assert_eq!(up.has_warps(), c.has_warps(), "{key}");
        for (i, w) in up.warps.iter().enumerate() {
            let d = lane.reference(i as f64 * STEP - MARGIN);
            let plain = c.frame(d).warp.aside(crate::scene::way::gap_at(c, d) * c.layout_sign(d)).back();
            assert_eq!(format!("{w:?}"), format!("{plain:?}"), "{key} {d}");
            moved += usize::from(w.moves());
        }
        for d in js::through(-MARGIN - 10., c.length + MARGIN + 10., 7.3) {
            let p = c.frame(d);
            assert_eq!(c.tilt(d).map(f64::to_bits), [p.y, p.yaw, p.roll].map(f64::to_bits), "{key} {d}");
        }
    }
    assert!(moved > 0, "옮기는 자리가 없음");
}
/// 스레드에 나눈 셈이 하나씩 셈한 것과 비트까지 같다.
#[test]
fn shared_sums_are_those_of_a_plain_loop() {
    use crate::seoul::network::{Database, seoul_express};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let mut moved = 0;
    for c in db.trunk("K1S").into_iter().chain([seoul_express(&db, 1.)]) {
        let over = c.track.trunks.iter().any(|on| !on.course.warps.is_empty());
        for (i, w) in c.warps.iter().enumerate().filter(|_| over) {
            let own = c.track.warp.as_ref().and_then(|w| w.get(i)).copied().unwrap_or_default();
            let d = i as f64 * STEP - MARGIN;
            let plain = crate::seoul::trunk::on_trunk(&c.track.trunks, d).map_or(own, |(on, k)| on.warp(d).eased(k));
            // 0과 -0도 가른다.
            assert_eq!(format!("{w:?}"), format!("{plain:?}"), "{} {d}", c.line.code);
            moved += usize::from(w.moves());
        }
        // 승강장 끝선을 다시 재게 한다.
        let mut bare = (*c.track).clone();
        bare.stops.iter_mut().for_each(|s| s.edge = None);
        let c = c.again(Arc::new(bare));
        assert_eq!(c.stations.len(), c.track.stops.len());
        for (i, (st, s)) in c.stations.iter().zip(&c.track.stops).enumerate() {
            let edge = c.platform_edge(s, st.half);
            assert_eq!((st.index, st.d, st.edge.to_bits()), (i, s.d, edge.to_bits()), "{} {}", c.line.code, st.stop.name);
        }
    }
    assert!(moved > 0, "옮기는 자리가 없음");
}
