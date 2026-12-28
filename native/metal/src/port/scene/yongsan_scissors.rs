//! 용산 북쪽의 갈림. 서울역에서 온 강릉선과 경의중앙선이 나란한 두 선로 사이에서 X자로 엇갈린다.
//!
//! OSM 985754785(경의중앙선)와 507937920(서울역 쪽)이 마디 5986751689에서 평면으로 엇갈리고, 634360972와
//! 309151268이 그 양쪽을 곧게 잇는다. 634360973은 가운데 선로에서 상행으로 건너간다. Map data ©
//! OpenStreetMap contributors, ODbL. 위성 사진에서도 네 선로의 자리가 같다. 레일은 선로마다 이어서 그려져 있으므로
//! 여기서는 엇갈리는 레일의 홈, 크로싱의 날개 레일, 가드레일, 전철기를 얹는다. 부품의 치수는 추정이다.
use super::geometry::{Batch, UNITS};
use super::turnout::{HEAD_WIDTH, TIP, rail_centre};
use super::yongsan_tracks::{YongsanPoint, YongsanTrack};
use crate::geom::{Matrix4, Vector3, v3};
use crate::js;
use crate::lines::mix;
use crate::material::Mat;

/// 두 곧은 선로가 갈리고 만나는 마디. 역에서 잰 거리로, 앞의 것은 경의중앙선, 뒤의 것은 서울역 쪽 선로의 값이다.
const APART: [f64; 2] = [-315.8, -318.8];
const TOGETHER: [f64; 2] = [-261.9, -257.5];
/// 가운데 선로에서 상행으로 건너가는 자리.
pub const CROSSOVER: [f64; 2] = [-257.5, -216.7];
/// 가운데 선로를 지도의 배경 선로가 이어받는 마디와 거기서의 방향(OSM 405672568).
const MIDDLE: ([f64; 2], [f64; 2]) = ([-992.7, 3906.6], [-0.7296, 0.6839]);
const MIDDLE_END: f64 = -210.1;

/// 이 모형에만 있는 세 선로: 북쪽의 곧은 선로, 남쪽의 곧은 선로, 가운데 선로의 이어짐.
pub fn straights(down: &YongsanTrack, ktx: &YongsanTrack) -> [YongsanTrack; 3] {
    let (at, way) = MIDDLE;
    let p = YongsanPoint { x: at[0], z: at[1], dx: way[0], dz: way[1], y: down.point(MIDDLE_END).y, s: MIDDLE_END, ..YongsanPoint::default() };
    [
        YongsanTrack::between(down.point(APART[0]), ktx.point(TOGETHER[1])),
        YongsanTrack::between(ktx.point(APART[1]), down.point(TOGETHER[0])),
        YongsanTrack::between(ktx.point(TOGETHER[1]), p),
    ]
}

/// `r`의 `s`에서 오른쪽으로 `other`의 가운데까지. 그 선로가 거기 없으면 `None`.
pub fn gap(r: &YongsanTrack, other: &YongsanTrack, s: f64) -> Option<f64> {
    beside(&r.point(s), other, s)
}
/// `p`에서 오른쪽으로 `other`의 가운데까지.
fn beside(p: &YongsanPoint, other: &YongsanTrack, s: f64) -> Option<f64> {
    let mut u = s;
    for _ in 0..3 {
        let q = other.point(u);
        let step = (q.x - p.x) * p.dx + (q.z - p.z) * p.dz;
        u -= step;
    }
    if u < other.start - 0.5 || u > other.end + 0.5 {
        return None;
    }
    let q = other.point(u);
    Some((q.z - p.z) * p.dx - (q.x - p.x) * p.dz)
}

/// 레일 머리의 점과, 거기서 선로가 나아가는 방향.
fn rail(r: &YongsanTrack, s: f64, x: f64, h: f64) -> Vector3 {
    let p = r.point(s);
    v3(p.x - p.dz * x, p.y + h, p.z + p.dx * x)
}
fn heading(r: &YongsanTrack, s: f64) -> Vector3 {
    *rail(r, s + 0.5, 0., 0.).sub(rail(r, s - 0.5, 0., 0.)).normalize()
}
/// `from`에서 `way` 쪽으로 가며 `f`가 0을 지나는 첫 자리.
fn zero(from: f64, way: f64, length: f64, f: impl Fn(f64) -> Option<f64>) -> Option<f64> {
    const STEP: f64 = 0.5;
    let mut last = (from, f(from)?);
    for i in 1..=(length / STEP) as i32 {
        let s = from + way * STEP * f64::from(i);
        let v = f(s)?;
        if v * last.1 <= 0. {
            let (mut a, mut z) = (last.0, s);
            for _ in 0..30 {
                let m = (a + z) / 2.;
                if f(m)? * last.1 > 0. { a = m } else { z = m }
            }
            return Some((a + z) / 2.);
        }
        last = (s, v);
    }
    None
}

/// 레일 머리의 안쪽 면에서 바퀴의 테가 지나는 홈의 너비.
const FLANGE: f64 = 0.045;
/// 가드레일과 날개 레일의 가운데가 레일의 가운데에서 떨어진 거리.
const GUARD: f64 = HEAD_WIDTH + FLANGE;

struct Works<'a> {
    b: &'a Batch,
    lo: f64,
    hi: f64,
    half: f64,
}
impl Works<'_> {
    fn beam(&self, u: Vector3, v: Vector3, key: Mat, w: f64, h: f64, color: u32) {
        let mut axis = *v.clone().sub(u);
        let length = axis.length();
        axis.normalize();
        let side = *Vector3::default().cross_vectors(v3(0., 1., 0.), axis).normalize();
        let mut m = *Matrix4::new().make_basis(side, *Vector3::default().cross_vectors(axis, side), axis);
        let middle = *u.clone().lerp(v, 0.5);
        m.scale(v3(w, h, length + 0.01)).set_position(middle.x, middle.y, middle.z);
        self.b.add(&UNITS.unit_box, key, &m, color);
    }
    /// `r`의 바퀴 테가 `t`의 레일 `j`를 끊고 지나는 홈. `i`는 `r`의 어느 쪽 레일인가이다. 두 방향을 변으로 하는 평행사변형이다.
    fn notch(&self, [r, t]: [&YongsanTrack; 2], [i, j]: [f64; 2], near: f64) {
        let x = i * (self.half - (HEAD_WIDTH + FLANGE) / 2.);
        let off = |s: f64| {
            let (p, q) = (heading(r, s), heading(t, s));
            Some(gap(r, t, s)? + j * self.half / (p.x * q.x + p.z * q.z) - x)
        };
        let Some(s) = zero(near - 3., 1., 6., off) else { return };
        let (p, q) = (heading(r, s), heading(t, s));
        let sin = js::abs(p.x * q.z - p.z * q.x);
        if sin < 0.02 {
            return;
        }
        let at = rail(r, s, x, -0.021);
        let (long, short) = (*p.clone().multiply_scalar(HEAD_WIDTH / sin), *q.clone().multiply_scalar(FLANGE / sin));
        let (u, v) = if p.x * q.z - p.z * q.x > 0. { (long, short) } else { (short, long) };
        let mut m = *Matrix4::new().make_basis(u, v3(0., 0.05, 0.), v);
        m.set_position(at.x, at.y, at.z);
        self.b.add(&UNITS.unit_box, Mat::BASE, &m, 0x2b2622);
    }
    /// 레일 `i`의 안쪽에 나란히 놓는 짧은 레일. 양 끝 0.8 m는 안쪽으로 벌어진다. `cut`이 있으면 그쪽 끝은 벌어지지 않는다.
    fn guard(&self, r: &YongsanTrack, i: f64, from: f64, to: f64, cut: Option<f64>) {
        let flared = |end: f64| cut.is_none_or(|c| js::abs(c - end) > 0.01);
        let at = |s: f64| {
            let near = |end: f64| if flared(end) { js::max(0., 0.8 - js::abs(s - end)) } else { 0. };
            rail(r, s, i * (self.half - GUARD - 0.1 * js::max(near(from), near(to))), -0.075)
        };
        let marks = [from, from + 0.8, (from + to) / 2., to - 0.8, to];
        for w in marks.windows(2).filter(|w| w[1] - w[0] > 0.01) {
            self.beam(at(w[0]), at(w[1]), Mat::STEEL, 0.07, 0.12, 0x704733);
        }
    }
    /// `r`의 레일 `i`와 `t`의 레일 `-i`가 엇갈리는 뾰족한 크로싱. `way` 쪽으로 두 선로가 벌어진다.
    fn frog(&self, r: &YongsanTrack, t: &YongsanTrack, i: f64, s: f64, way: f64) {
        self.notch([r, t], [i, -i], s);
        // 다른 선로의 거리는 몇 미터 다르다.
        let u = level_with(r, t, s);
        self.notch([t, r], [-i, i], u);
        for (road, side, s) in [(r, i, s), (t, -i, u)] {
            self.guard(road, -side, s - 2.4, s + 2.4, None);
            let ends = [s, s + way * 2.1];
            self.guard(road, side, js::min(ends[0], ends[1]), js::max(ends[0], ends[1]), Some(s));
        }
    }
    /// `s`에서 `way` 쪽으로 `branch`가 갈라지는 분기기의 전철기와 크로싱.
    fn turnout(&self, main: &YongsanTrack, branch: &YongsanTrack, s: f64, way: f64) {
        let wide = |x: f64| move |s: f64| Some(js::abs(gap(main, branch, s)?) - x);
        let Some(frog) = zero(s, way, 60., wide(2. * self.half)) else { return };
        let side = js::sign(gap(main, branch, frog).unwrap_or(0.));
        if self.holds(frog) {
            self.frog(main, branch, side, frog, way);
        }
        // 텅레일의 끝에서 0.3 m 안쪽에 전철기가 있다. 갈라지는 반대쪽에 선다.
        let toe = zero(s, way, 40., wide(TIP)).unwrap_or(s) + way * 0.3;
        if !self.holds(toe) {
            return;
        }
        let put = |f: f64, x: f64, h: f64| rail(main, toe + f, x, h);
        let x = -side * (self.half + 0.84);
        self.beam(put(-0.69, x, -0.254), put(0.69, x, -0.254), Mat::CEMENT, 0.71, 0.19, 0x837e75);
        self.beam(put(-0.57, x, -0.108), put(0.57, x, -0.108), Mat::GRIME, 0.604, 0.18, 0x46433c);
        self.beam(put(-0.59, x, 0.011), put(0.59, x, 0.011), Mat::STEEL, 0.61, 0.075, 0x787774);
        for f in [-0.16, 0.16] {
            self.beam(put(f, -side * (self.half + 0.6), -0.112), put(f, side * (self.half - 0.05), -0.112), Mat::STEEL, 0.045, 0.043, 0x6c665f);
        }
    }
    /// 두 선로가 평면으로 엇갈리는 자리. 뾰족한 크로싱 둘과 가운데의 무딘 크로싱 둘이다.
    fn diamond(&self, r: &YongsanTrack, t: &YongsanTrack, near: f64) {
        let Some(middle) = zero(near - 20., 1., 40., |s| gap(r, t, s)) else { return };
        for way in [-1., 1.] {
            let Some(s) = zero(middle, way, 40., |s| Some(js::abs(gap(r, t, s)?) - 2. * self.half)) else { continue };
            if self.holds(s) {
                self.frog(r, t, js::sign(gap(r, t, s).unwrap_or(0.)), s, way);
            }
        }
        if !self.holds(middle) {
            return;
        }
        let other = level_with(r, t, middle);
        for i in [-1., 1.] {
            self.notch([r, t], [i, i], middle);
            self.notch([t, r], [i, i], other);
            // 상대의 레일이 바깥으로 나간 쪽에만 가드레일을 놓을 자리가 있다.
            for (a, b, s) in [(r, t, middle), (t, r, other)] {
                let way = if gap(a, b, s + 2.).unwrap_or(0.) * i > 0. { 1. } else { -1. };
                let ends = [s - way * 0.2, s + way * 2.6];
                self.guard(a, i, js::min(ends[0], ends[1]), js::max(ends[0], ends[1]), Some(ends[0]));
            }
        }
    }
    fn holds(&self, s: f64) -> bool {
        s >= self.lo && s < self.hi
    }
}
/// `r`의 `s` 옆에서 `t`가 자기 거리로 어디인가.
fn level_with(r: &YongsanTrack, t: &YongsanTrack, s: f64) -> f64 {
    let p = r.point(s);
    let mut u = s;
    for _ in 0..3 {
        let q = t.point(u);
        u -= (q.x - p.x) * p.dx + (q.z - p.z) * p.dz;
    }
    u
}

pub struct Roads<'a> {
    pub down: &'a YongsanTrack,
    pub up: &'a YongsanTrack,
    pub ktx: &'a YongsanTrack,
    pub spur: &'a YongsanTrack,
    pub straights: &'a [YongsanTrack; 3],
}
/// 역에서 잰 거리 `lo`에서 `hi`까지의 부품.
pub fn works(b: &Batch, lo: f64, hi: f64, roads: &Roads) {
    let Roads { down, up, ktx, spur, straights: [north, south, middle] } = *roads;
    if hi <= -780. || lo >= CROSSOVER[1] {
        return;
    }
    let w = Works { b, lo, hi, half: rail_centre(b.course.line.train.gauge) };
    w.turnout(ktx, spur, -777., 1.);
    w.turnout(down, spur, spur.end, -1.);
    w.turnout(down, north, APART[0], 1.);
    w.turnout(ktx, south, APART[1], 1.);
    w.turnout(down, south, TOGETHER[0], -1.);
    w.turnout(ktx, north, TOGETHER[1], -1.);
    w.turnout(middle, ktx, CROSSOVER[0], 1.);
    w.turnout(up, ktx, CROSSOVER[1], -1.);
    w.diamond(down, ktx, -278.);
}
/// 침목의 양 끝에서, 먼저 놓인 선로의 침목이 덮는 부분을 뺀 토막들.
pub fn bare_ties(r: &YongsanTrack, s: f64, laid: &[&YongsanTrack], reach: f64) -> Vec<[f64; 2]> {
    let mut left = vec![[-reach, reach]];
    for x in laid.iter().filter_map(|t| gap(r, t, s)).filter(|x| js::abs(*x) < 2. * reach) {
        let [u, v] = [x - reach, x + reach];
        left = left.into_iter().flat_map(|[a, b]| [[a, js::min(b, u)], [js::max(a, v), b]]).filter(|[a, b]| b - a > 0.2).collect();
    }
    left
}

/// 긴 분기침목을 놓는 구간. 경의중앙선 하행의 거리이다.
const LONG_TIES: [f64; 2] = [-316., -216.];
/// `r`의 `s`가 하행 `down` 옆의 긴 분기침목 위인가.
pub fn on_long_ties(r: &YongsanTrack, down: &YongsanTrack, s: f64) -> bool {
    let u = level_with(r, down, s);
    u >= LONG_TIES[0] && u < LONG_TIES[1]
}
/// 여러 선로를 한 번에 받치는 긴 분기침목. `own`이면 하행의 침목은 본선의 자갈이 이미 놓았으므로, 같은 자리에서 그 양옆을
/// 이어 한 개로 보이게 한다. 상행의 침목은 늘 따로 놓인다. 긴 침목의 간격과 굵기는 본선에 맞춘 추정이다.
pub fn long_ties(b: &Batch, [lo, hi]: [f64; 2], yongsan: f64, own: bool, roads: &Roads) {
    const PITCH: f64 = 0.625;
    const REACH: f64 = 1.185;
    /// 침목 끝의 틈이 이보다 좁으면 한 개로 잇는다.
    const JOIN: f64 = 0.25;
    let Roads { down, up, ktx, straights: [north, south, middle], .. } = *roads;
    if hi <= LONG_TIES[0] - 5. || lo >= LONG_TIES[1] + 5. {
        return;
    }
    let c = &b.course;
    // 본선의 침목은 노선의 거리로 센다.
    let [from, to] = if !own {
        [lo, hi]
    } else if c.dir > 0. {
        [yongsan + lo, yongsan + hi]
    } else {
        [yongsan - hi, yongsan - lo]
    };
    for i in js::range(js::ceil(from / PITCH), js::ceil(to / PITCH)) {
        let d = i * PITCH;
        let p = if own {
            let f = c.frame(d);
            let q = down.point((d - yongsan) * c.dir);
            let way = if f.dx * q.dx + f.dz * q.dz < 0. { -1. } else { 1. };
            let (dx, dz) = (f.dx * way, f.dz * way);
            YongsanPoint { x: f.x, z: f.z, dx, dz, yaw: js::atan2(-dx, -dz), ..q }
        } else {
            down.point(d)
        };
        let mut s = p.s;
        for _ in 0..3 {
            let q = down.point(s);
            s -= (q.x - p.x) * p.dx + (q.z - p.z) * p.dz;
        }
        if s < LONG_TIES[0] || s >= LONG_TIES[1] {
            continue;
        }
        let ties = |roads: &[&YongsanTrack]| -> Vec<[f64; 2]> {
            roads.iter().filter_map(|t| beside(&p, t, s)).map(|x| [x - REACH, x + REACH]).collect()
        };
        let laid = if own { ties(&[down, up]) } else { ties(&[up]) };
        let mut all = ties(&[down, up, ktx, north, south, middle]);
        js::sort_by(&mut all, |a, b| a[0] - b[0]);
        let mut whole: Vec<[f64; 2]> = vec![];
        for [u, v] in all {
            match whole.last_mut() {
                Some(last) if u < last[1] + JOIN => last[1] = js::max(last[1], v),
                _ => whole.push([u, v]),
            }
        }
        for [u, v] in laid {
            whole = whole.into_iter().flat_map(|[a, b]| [[a, js::min(b, u)], [js::max(a, v), b]]).collect();
        }
        for [u, v] in whole.into_iter().filter(|[u, v]| v - u > 0.05) {
            let x = (u + v) / 2.;
            b.block(Mat::BASE, p.x - p.dz * x, p.y - 0.225, p.z + p.dx * x, v - u, 0.123, 0.238, 0x918a7d, p.yaw);
        }
    }
}

impl YongsanTrack {
    /// 두 점을 그 방향대로 잇는 선로. 다리는 없다.
    pub fn between(a: YongsanPoint, z: YongsanPoint) -> Self {
        let long = js::hypot(&[z.x - a.x, z.z - a.z]);
        let at = |t: f64| {
            let (t2, t3) = (t * t, t * t * t);
            let (h, k) = (t3 - 2. * t2 + t, t3 - t2);
            let f = 3. * t2 - 2. * t3;
            [mix(a.x, z.x, f) + long * (h * a.dx + k * z.dx), mix(a.z, z.z, f) + long * (h * a.dz + k * z.dz)]
        };
        let count = js::ceil(long / 2.);
        let points = js::through(0., count, 1.).map(|i| {
            // 마지막 점은 끝을 조금 지난다. 점 사이는 늘 2 m여야 한다.
            let d = i * 2.;
            let t = d / long;
            let ([x, y], [u, v], [p, q]) = (at(t), at(t - 0.01), at(t + 0.01));
            let len = js::hypot(&[p - u, q - v]);
            let (dx, dz) = ((p - u) / len, (q - v) / len);
            YongsanPoint { s: a.s + d, x, z: y, y: mix(a.y, z.y, t), dx, dz, yaw: js::atan2(-dx, -dz), pitch: js::atan((z.y - a.y) / long), roll: 0. }
        });
        Self::surveyed(a.s, a.s + long, points.collect())
    }
}
