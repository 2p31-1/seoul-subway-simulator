//! src/scene/yongsan-tracks.ts
use crate::seoul::rail_curves::{YARD_TOLERANCE, fair_rails};
use crate::seoul::yongsan_profile::{HYOCHANG_HEIGHT, YONGSAN_CREST, YONGSAN_HEIGHT, align_ramp};
use crate::course::{Course, Frame, elevation};
use crate::js;
use crate::lines::{clamp, mix, segment, smoothstep};
use crate::material::WEB_LOOK;
use crate::seoul::map::centre::{across, centre};
use crate::seoul::map::pairs;
use std::sync::{Arc, LazyLock};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct YongsanPoint {
    pub s: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub dx: f64,
    pub dz: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
}
impl From<YongsanPoint> for Frame {
    fn from(p: YongsanPoint) -> Self {
        Frame { x: p.x, y: p.y, z: p.z, dx: p.dx, dz: p.dz, yaw: p.yaw, pitch: p.pitch, roll: p.roll, ..Frame::default() }
    }
}
/// A surveyed centreline, sampled every two metres.
pub struct Survey {
    start: f64,
    end: f64,
    points: Vec<YongsanPoint>,
}
impl Survey {
    fn point(&self, s: f64) -> YongsanPoint {
        let (start, points) = (self.start, &self.points);
        let s = clamp(s, start, self.end);
        let i = (points.len() - 2).min(((s - start) / 2.).floor() as usize);
        let (a, b) = (points[i], points[i + 1]);
        let f = (s - a.s) / (b.s - a.s);
        let (dx, dz) = (mix(a.dx, b.dx, f), mix(a.dz, b.dz, f));
        YongsanPoint {
            s,
            x: mix(a.x, b.x, f),
            y: mix(a.y, b.y, f),
            z: mix(a.z, b.z, f),
            dx,
            dz,
            yaw: js::atan2(-dx, -dz),
            pitch: mix(a.pitch, b.pitch, f),
            roll: 0.,
        }
    }
}
/// How the last 310 m before Yongsan leave the survey.
#[derive(Clone)]
enum Bend {
    None,
    /// Ease by an offset into a road of the station.
    Approach { ox: f64, oy: f64, oz: f64 },
    /// Merge from one road into another.
    /// `start`부터 옮겨 간다.
    Ladder { from: Arc<Survey>, to: Box<YongsanTrack>, start: f64 },
}
#[derive(Clone)]
pub struct YongsanTrack {
    pub start: f64,
    pub end: f64,
    pub bridge_start: f64,
    pub bridge_end: f64,
    survey: Arc<Survey>,
    bend: Bend,
}
impl YongsanTrack {
    /// 고가 선로가 다리가 아니라 땅까지 찬 옹벽 위에 놓이는 자리인가. 다리는 받침까지 조금 더 이어진다.
    pub fn walled(&self, s: f64) -> bool {
        s < self.bridge_start || s >= self.bridge_end + 5.
    }
    pub fn points(&self) -> &[YongsanPoint] {
        &self.survey.points
    }
    pub fn point(&self, s: f64) -> YongsanPoint {
        let q = self.survey.point(s);
        if s <= -310. {
            return q;
        }
        match &self.bend {
            Bend::None => q,
            Bend::Approach { ox, oy, oz } => {
                let t = smoothstep(-310., self.end, s);
                let derivative = 6. * (s + 310.) * (self.end - s) / 2197000.;
                let (u, v) = (q.dx + derivative * ox, q.dz + derivative * oz);
                let len = js::hypot(&[u, v]);
                let yaw = js::atan2(-u, -v);
                YongsanPoint { x: q.x + t * ox, z: q.z + t * oz, y: q.y + t * oy, dx: u / len, dz: v / len, yaw, ..q }
            }
            Bend::Ladder { from, to, start } => {
                let last = self.survey.point(self.survey.end);
                let extra = s - q.s;
                let (original, target) = (from.point(s), to.point(s));
                let t = smoothstep(*start, self.end, s);
                YongsanPoint {
                    s,
                    x: target.x + (q.x + last.dx * extra - original.x) * (1. - t),
                    z: target.z + (q.z + last.dz * extra - original.z) * (1. - t),
                    ..target
                }
            }
        }
    }
    /// 지도의 점열 대신 노선이 실제로 달리는 차선에 놓는다. `lane`은 이 선로의 점에서 진행 방향의 오른쪽으로
    /// 차선까지 잰 거리다. 거리와 높이는 그대로다.
    pub fn on_lane(&self, lane: impl Fn(&YongsanPoint) -> f64) -> Self {
        let old = &self.survey.points;
        let moved: Vec<[f64; 2]> = old.iter().map(|p| (p, lane(p))).map(|(p, x)| [p.x - p.dz * x, p.z + p.dx * x]).collect();
        let points = old.iter().enumerate().map(|(i, p)| {
            let (a, b) = (moved[i.saturating_sub(1)], moved[(i + 1).min(old.len() - 1)]);
            let len = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
            let (dx, dz) = ((b[0] - a[0]) / len, (b[1] - a[1]) / len);
            YongsanPoint { x: moved[i][0], z: moved[i][1], dx, dz, yaw: js::atan2(-dx, -dz), ..*p }
        });
        let survey = Survey { start: self.survey.start, end: self.survey.end, points: points.collect() };
        Self { survey: Arc::new(survey), ..self.clone() }
    }
    /// 경의중앙선의 그 본선(`down`이나 `up`)의 중심선에 놓는다. `share`는 시작에서 잰 거리마다 옮기는 몫이다.
    fn on_centre(&self, road: &str, share: impl Fn(f64) -> f64) -> Self {
        let road = centre("Kc", road);
        self.on_lane(|p| {
            let at = [p.x, p.z];
            across(road, road.nearest(at), at, [p.dx, p.dz]).map_or(0., |(_, x)| x * share(p.s - self.start))
        })
    }
    /// 옆에 있는 선로 `beside`의 높이로 맞춘다. `profile`은 그 선로의 것이다. 거리는 두 선로가 저마다 잰다.
    fn level_with(&self, beside: &Self, profile: &[[f64; 3]]) -> Self {
        let points = self.points().iter().map(|p| {
            let s = (0..8).fold(p.s, |s, _| {
                let q = beside.point(s);
                q.s + (p.x - q.x) * q.dx + (p.z - q.z) * q.dz
            });
            let pitch = js::atan((elevation(profile, s + 2.) - elevation(profile, s - 2.)) / 4.);
            YongsanPoint { y: elevation(profile, s), pitch, ..*p }
        });
        let survey = Survey { start: self.survey.start, end: self.survey.end, points: points.collect() };
        Self { survey: Arc::new(survey), ..self.clone() }
    }
    /// `end`에서 끝나는 같은 선로.
    pub fn until(&self, end: f64) -> Self {
        Self { end, ..self.clone() }
    }
    /// Ease over the last 130 m so that `end` moves by the offset.
    pub fn approach(&self, end: f64, ox: f64, oy: f64, oz: f64) -> Self {
        Self { end, bend: Bend::Approach { ox, oy, oz }, ..self.clone() }
    }
    /// Cross from the surveyed road `from` and merge into `to` between `start` and `end`.
    pub fn ladder(&self, [start, end]: [f64; 2], from: &Self, to: &Self) -> Self {
        Self { end, bend: Bend::Ladder { from: from.survey.clone(), to: Box::new(to.clone()), start }, ..self.clone() }
    }
    /// 2 m마다 적은 점으로 된, 다리 없는 선로.
    pub fn surveyed(start: f64, end: f64, points: Vec<YongsanPoint>) -> Self {
        Self { start, end, bridge_start: start, bridge_end: start - 5., survey: Arc::new(Survey { start, end, points }), bend: Bend::None }
    }
}

// Chainage increases towards Yongsan, independently of the camera direction.
// The plan coordinates are in the same local grid as scripts/seoul/extract.py.
// Rail levels are estimates. Match the playable station flats and vertical
// curves exactly, including the separate arrival and departure chainages.
fn ground(n: f64) -> [[f64; 3]; 2] {
    [[n, 24.5, 109.], [0., 22.5, 109.]]
}
fn commuter(h: f64) -> [[f64; 3]; 3] {
    [[h, HYOCHANG_HEIGHT, 89.], [-YONGSAN_CREST, YONGSAN_HEIGHT, 0.], [0., 22.5, 89.]]
}
/// 북쪽에서는 나란한 경부 본선, 1호선과 같은 높이다.
const CONNECTOR: [[f64; 3]; 4] = [[-3000., 24.5, 100.], [-1420., 24.5, 109.], [-YONGSAN_CREST, YONGSAN_HEIGHT, 0.], [0., 22.5, 89.]];

#[derive(Clone, Copy)]
struct Plan {
    s: f64,
    x: f64,
    z: f64,
}
/// 두 마디 사이의 현을 호로 되돌리는 옮김. 두 끝이 같은 쪽으로 굽을 때만 옮긴다. 식은 rail_curves.rs의
/// `ease_rail_curves`와 같다.
fn bulge(path: &[Plan], j: usize, f: f64) -> (f64, f64) {
    // 마디와 그 앞뒤 마디를 지나는 원의 곡률.
    let bend = |i: usize| {
        if i == 0 || i + 1 >= path.len() {
            return 0.;
        }
        let (a, b, c) = (path[i - 1], path[i], path[i + 1]);
        let (dx, dz, ex, ez) = (b.x - a.x, b.z - a.z, c.x - b.x, c.z - b.z);
        2. * js::atan2(dx * ez - dz * ex, dx * ex + dz * ez) / (c.s - a.s)
    };
    let (p, q) = (bend(j), bend(j + 1));
    if !(0. ..=1.).contains(&f) || p * q <= 0. {
        return (0., 0.);
    }
    let (a, b) = (path[j], path[j + 1]);
    let long = b.s - a.s;
    let rise = f * (1. - f) * js::min(long * long, 150f64.powi(4) / (long * long)) / 2.;
    let steady = js::sign(p) * js::min(1.5, rise * js::min(p.abs(), q.abs()));
    (steady * (b.z - a.z) / long, -steady * (b.x - a.x) / long)
}
/// `arc`이면 마디 사이를 현이 아니라 호로 잇는다. 1호선은 반지름 400 m 안팎으로 굽는데 마디가 30~90 m 떨어져 있어,
/// 현을 다듬은 선로는 굽이의 안쪽으로 0.4 m까지 치우친다.
#[allow(clippy::too_many_arguments)]
fn alignment(
    origin: f64, coords: &[(f64, f64)], profile: &[[f64; 3]], start: f64, end: f64, bridge_start: f64, bridge_end: f64, tolerance: f64,
    arc: bool,
) -> YongsanTrack {
    let mut s = origin;
    let mut path = vec![];
    for (i, &(x, z)) in coords.iter().enumerate() {
        if i > 0 {
            s += js::hypot(&[x - coords[i - 1].0, z - coords[i - 1].1]);
        }
        let (mut px, mut pz) = (x, z);
        align_ramp(&mut px, &mut pz);
        path.push(Plan { s, x: px, z: pz });
    }
    // Fit the rail on Course's two-metre grid with the tolerance it keeps in
    // this yard. The two connector roads part at a switch, so keep them closer
    // to the map. Extend the end tangents so the approach has no flat spots.
    let n = ((end + 82. - start) / 2.).ceil() as usize;
    let (mut x, mut z): (Vec<f64>, Vec<f64>) = (0..n)
        .map(|i| {
            let d = start - 40. + 2. * i as f64;
            let j = segment(&path, d, |p| p.s);
            let (a, b) = (path[j], path[j + 1]);
            let f = (d - a.s) / (b.s - a.s);
            let (dx, dz) = if arc && !WEB_LOOK { bulge(&path, j, f) } else { (0., 0.) };
            (mix(a.x, b.x, f) + dx, mix(a.z, b.z, f) + dz)
        })
        .unzip();
    fair_rails(&mut x, &mut z, &mut vec![tolerance; n], None);
    let smoothed: Vec<(f64, f64)> = x.into_iter().zip(z).skip(17).take(n - 34).collect();
    let mut points = vec![];
    for i in 3..smoothed.len() - 3 {
        let (a, b): ((f64, f64), (f64, f64)) = (smoothed[i - 3], smoothed[i + 3]);
        let d = start + 2. * (i - 3) as f64;
        let len = js::hypot(&[b.0 - a.0, b.1 - a.1]);
        let (dx, dz) = ((b.0 - a.0) / len, (b.1 - a.1) / len);
        points.push(YongsanPoint {
            x: smoothed[i].0,
            z: smoothed[i].1,
            s: d,
            y: elevation(profile, d),
            dx,
            dz,
            yaw: js::atan2(-dx, -dz),
            pitch: js::atan((elevation(profile, d + 2.) - elevation(profile, d - 2.)) / 4.),
            roll: 0.,
        });
    }
    let mut survey = Survey { start, end, points };
    if survey.points[survey.points.len() - 1].s > end {
        let last = survey.point(end);
        *survey.points.last_mut().unwrap() = last;
    }
    YongsanTrack { start, end, bridge_start, bridge_end, survey: Arc::new(survey), bend: Bend::None }
}

#[derive(Clone)]
pub struct Junction {
    pub ktx: YongsanTrack,
    pub spur: YongsanTrack,
    pub down: YongsanTrack,
    pub up: YongsanTrack,
    pub one_down: YongsanTrack,
    pub one_up: YongsanTrack,
    pub yongsan: f64,
    pub from: f64,
    pub to: f64,
}
fn build() -> Junction {
    // OSM 308993311/307, the pair from Hyochang Park. Start at the tunnel mouth.
    let down = alignment(
        -1052.184,
        &[
            (-961., 3203.3), (-937.4, 3227.4), (-933.1, 3232.5), (-852.5, 3342.3), (-824.2, 3388.5), (-810.4, 3412.), (-804.5, 3422.9),
            (-795.9, 3440.5), (-786.8, 3462.6), (-782.7, 3477.7), (-778.2, 3493.7), (-774.9, 3510.5), (-772.5, 3528.1), (-771.1, 3546.2),
            (-770.2, 3567.1), (-771.5, 3593.4), (-775.2, 3618.8), (-775.9, 3621.9), (-782.3, 3648.7), (-787.5, 3667.3), (-791.4, 3679.2),
            (-798., 3695.7), (-810.5, 3718.6), (-828.8, 3746.3), (-845.2, 3768.4), (-861.3, 3785.8), (-873.3, 3797.6), (-889.9, 3812.2),
            (-901.1, 3822.1), (-915.7, 3835.), (-942., 3861.7), (-952.8, 3874.1), (-1019.8, 3935.3), (-1157.6, 4059.2),
        ],
        &commuter(-1493.145),
        -1008., -140., -738.26, -517.47, YARD_TOLERANCE, false,
    );
    let up = alignment(
        -1087.626,
        &[
            (-998.5, 3181.3), (-963.1, 3208.7), (-939.3, 3236.2), (-856.4, 3344.6), (-823., 3395.1), (-813.1, 3413.5), (-808., 3423.9),
            (-799.2, 3441.9), (-790.9, 3464.3), (-786.6, 3477.8), (-782.2, 3494.5), (-779., 3510.2), (-777.1, 3523.2), (-774.7, 3546.6),
            (-774., 3567.9), (-776.3, 3594.4), (-778.4, 3613.9), (-779.5, 3621.2), (-786.2, 3650.), (-795.5, 3678.), (-807.1, 3705.),
            (-817.4, 3723.), (-840.4, 3755.7), (-868., 3785.8), (-943.3, 3855.1), (-948.4, 3859.1), (-982.3, 3889.7), (-991.6, 3898.5),
            (-1024.5, 3929.7), (-1028.3, 3933.3), (-1286., 4165.7),
        ],
        &commuter(-1483.491),
        -1008., -140., -733.08, -514.98, YARD_TOLERANCE, false,
    );
    // 마디는 91~136 m까지 떨어져 있어 그 사이의 현은 굽이에서 1 m 가까이 벗어난다. 두 선로를 열차와 같은 중심선에 놓는다.
    // 하행은 굴 앞에서 열차(pairs.rs의 `hold`)처럼 옮겨 가고, 상행의 높이는 열차처럼 하행을 따른다.
    let (down, up) = if WEB_LOOK {
        (down, up)
    } else {
        let down = down.on_centre("down", |s| smoothstep(pairs::EASE[0], pairs::EASE[1], s));
        let up = up.on_centre("up", |_| 1.).level_with(&down, &commuter(-1493.145));
        (down, up)
    };
    // OSM 308993740/317153983, Line 1 below the crossing.
    let one_down = alignment(
        -1544.262,
        &[
            (-585.9, 2702.8), (-582.7, 2933.6), (-583.7, 2997.8), (-585.1, 3032.3), (-588.1, 3081.9), (-591.6, 3127.7), (-595.4, 3171.6),
            (-598.7, 3209.6), (-602.5, 3253.), (-607.4, 3293.9), (-613.7, 3339.2), (-619.7, 3376.6), (-624.9, 3401.), (-633.3, 3430.1),
            (-640.9, 3454.7), (-651.8, 3480.2), (-668.2, 3513.), (-685.1, 3542.), (-698.7, 3563.2), (-715., 3585.2), (-733.8, 3607.7),
            (-751., 3626.4), (-813.3, 3690.4), (-829.4, 3705.6), (-889.6, 3766.5), (-946.6, 3818.8), (-1002.2, 3870.1), (-1032.6, 3897.6),
            (-1039.2, 3903.6), (-1044., 3907.9), (-1295., 4136.5),
        ],
        &ground(-1422.62),
        -1450., -140., -1450., -140., YARD_TOLERANCE, true,
    );
    let one_up = alignment(
        -1527.513,
        &[
            (-596.2, 2715.4), (-595.2, 2831.6), (-594.6, 2940.6), (-593.8, 3014.6), (-594.9, 3071.), (-597.6, 3128.2), (-602.5, 3206.3),
            (-607.2, 3254.1), (-612.1, 3298.5), (-616.7, 3330.8), (-623., 3369.9), (-630.3, 3403.5), (-643.4, 3446.6), (-657., 3479.4),
            (-675.5, 3516.6), (-694.9, 3549.1), (-710.7, 3572.1), (-738.2, 3605.5), (-755.1, 3623.9), (-825.9, 3696.4), (-854.2, 3725.1),
            (-873.1, 3744.2), (-888.8, 3760.1), (-931.3, 3798.2), (-947.1, 3813.7), (-993.4, 3855.3), (-1003.3, 3864.1), (-1046.3, 3902.2),
            (-1056.9, 3911.7), (-1309.7, 4144.8),
        ],
        &ground(-1418.36),
        -1450., -140., -1450., -140., YARD_TOLERANCE, true,
    );
    // OSM relation 12239797. The single Gyeongbu III approach splits at
    // (-698.7,3447). Keep the parallel shunting road separate over Line 1.
    let ktx = alignment(
        -1929.949,
        &[
            (-614.1, 2309.6), (-613.3, 2345.5), (-613.1, 2511.4), (-613.5, 2676.7), (-613.3, 2708.3), (-613., 2797.), (-612., 2966.6),
            (-612.2, 3064.8), (-617.9, 3136.2), (-620.6, 3171.1), (-626., 3224.3), (-629.9, 3272.8), (-632.8, 3286.5), (-636., 3304.6),
            (-638.8, 3320.), (-647.1, 3341.8), (-653.2, 3361.9), (-660.9, 3377.7), (-667.8, 3392.7), (-675.1, 3406.3), (-698.7, 3447.),
            (-721.1, 3487.6), (-739.7, 3526.7), (-744.5, 3537.9), (-747.7, 3548.3), (-749.5, 3554.6), (-753.2, 3567.2), (-756., 3578.8),
            (-766.6, 3638.8), (-769., 3655.2), (-775.4, 3679.3), (-779., 3691.2), (-784.4, 3704.3), (-790.4, 3717.), (-797.5, 3728.1),
            (-807., 3740.), (-819.6, 3759.7), (-828.6, 3768.4), (-838., 3780.4), (-846.9, 3787.4), (-853.8, 3794.2), (-862.6, 3802.),
            (-882.9, 3818.), (-909.6, 3836.7), (-942., 3861.7), (-958.1, 3874.2), (-963.6, 3879.3), (-965.4, 3881.), (-992.7, 3906.6),
            (-1022.9, 3932.5), (-1029.2, 3937.7),
        ],
        &CONNECTOR,
        // 지도의 배경 선로가 이어받는 마디(z 2345.5)에서 시작한다.
        -1894., -245., -664.3, -555.18, 0.05, false,
    );
    let spur = alignment(
        -777.035,
        &[
            (-698.7, 3447.), (-719.2, 3479.6), (-728.8, 3496.9), (-737.6, 3514.8), (-746.9, 3537.), (-753.4, 3554.2), (-756.4, 3563.5),
            (-761.2, 3584.2), (-765.3, 3609.7), (-774.3, 3659.3), (-779.8, 3677.9), (-785.1, 3691.7), (-790.4, 3704.3), (-797.4, 3718.6),
            (-802.6, 3726.6), (-817.7, 3748.1), (-838.7, 3770.1), (-857.2, 3788.1), (-901.1, 3822.1),
        ],
        &CONNECTOR,
        -777.03, -337.75, -656.34, -549.08, 0.05, false,
    );
    Junction { ktx, spur, down, up, one_down, one_up, yongsan: 0., from: 0., to: 0. }
}

static TRACKS: LazyLock<Junction> = LazyLock::new(build);
pub fn yongsan_tracks(c: &Course) -> Option<Junction> {
    let kc = c.line.code == "Kc";
    if !kc && c.track.han.is_none() {
        return None;
    }
    let yongsan = c.stations.iter().find(|s| s.stop.name == "용산")?.d;
    let a = yongsan - c.dir * if kc { 1300. } else { 2300. };
    let b = yongsan + c.dir * 400.;
    Some(Junction { yongsan, from: js::min(a, b), to: js::max(a, b), ..TRACKS.clone() })
}

pub struct TrainPath {
    pub track: YongsanTrack,
    pub yongsan: f64,
    pub from: f64,
    pub to: f64,
}
pub fn yongsan_train_path(c: &Course) -> Option<TrainPath> {
    let Junction { ktx, yongsan, from, to, .. } = yongsan_tracks(c)?;
    Some(TrainPath { track: ktx, yongsan, from, to })
}
