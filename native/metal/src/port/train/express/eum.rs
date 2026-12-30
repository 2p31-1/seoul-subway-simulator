//! KTX-이음(150000호대, 6량)과, KTX-청룡(cheongryong.rs)이 함께 쓰는 동력분산식 고속열차의 몸.
//!
//! 앞이 -z, 레일면이 0이고 단위는 m다. 제어차의 앞머리는 코끝에서 뒤로 잰 거리 `d`로 적는다(z = d - CAB_HALF).
//! 공개 제원: 제어차 26.25 m, 중간차 23.5 m, 편성 150.5 m, 너비 3.15 m, 높이 4.0 m.
//! 앞머리의 윤곽, 도장의 경계, 이음선, 문과 창의 자리는 거의 옆에서 찍은 사진 두 장(525호, 601호)에서 읽었다.
//! 지붕 높이 4.0 m, 승강장 0.5 m, 축거 2.5 m가 함께 맞는 카메라를 찾아 점마다 원근을 풀었다. 오차는 5 cm 안팎이다.
//! 전체 길이와 정원은 https://info.korail.com/info/contents.do?key=1505 및 같은 안내의 key=2731을 따른다.
//! 아래 세부 형상은 정지 사진에서 추정했다. 턱과 물받이는 이음 정면(A0002708531),
//! 문·연결막·환기구는 이음 703편의 승차 기록(150301), 선반·발판·대차는 청룡 시승 기록에 근거한다.
//! https://m.ohmynews.com/NWS_Web/Mobile/at_pg.aspx?CNTN_CD=A0002708531
//! https://railtravelstation.com/korail-ktx-703-cheongnyangni-wonju-superior-class/
//! https://www.korea.kr/news/reporterView.do?newsId=148928837
use super::finishes::{Stock as Decor, Surface as FinishSkin};
use super::parts::{COATED, FRONT, IRON, RUBBERY, STEEL, TAIL, far_pane, finish, indoor, passenger};
use super::rig::{Cab, CarPlan, Curve, Floor, Joint, Motion, Part, Proof, Rig, Room, Screen, Signal, Spec, guess, source};
use super::{CoachGeometry, Align, BODY, Baseline, Car, Detail, Draw, Euler, Font, LETTERS, Mat, Material, Matrix4, Model, Shape, Shapes, Side, Surfaces, canvas_map_later, color, hex, mat, posed, signs, v3};
use crate::js;
use crate::model::Instance;
use crate::operators::{Operator, Slot, paint};
use crate::train::emu_ktx::dimensions::*;
use crate::train::geometry::*;
use crate::train::intercity::{cross, minus, normalize};
use crate::train::util::rgb;
use std::sync::Arc;

mod desk;
mod dragon_desk;
mod dragon_saloon;
mod saloon;
mod shell;

const FLOOR: f64 = 1.25;
const SILL: f64 = 1.0;
/// 옆벽을 세로 조각으로 만드는 위 끝. 그 위는 지붕이다.
const EAVE: f64 = 3.68;
/// 객실 쪽 창 둘레. 유리보다 넓고 네모지며, 창 위의 등 바로 밑까지 온다.
const RECESS: [f64; 4] = [2.385, 0.345, 0.375, 0.075];
const INNER: f64 = 1.43;

/// 금속 가루가 든 도장: 하늘과 등이 비친다.
const PAINTED: Finish = finish(0.22, 0.36, 0., 0.);
const GLOSS: Finish = finish(0.10, 0.04, 0., 0.);
const CLEAR: Finish = finish(0.05, 0.05, 0., 0.);
const MID_PANE: Finish = far_pane(0.45, 0.03, 0.9, 30.);
/// 문의 창. 승강대의 벽이 가까워 객실 창보다 밝다.
const MID_DOOR_PANE: Finish = far_pane(0.65, 0.09, 0.9, 30.);
const SEAM: f64 = rgb(0x14161a);
const RIM: f64 = rgb(0x8b8881);
const SMOKE: f64 = rgb(0x1a2329);
const BLACK: f64 = rgb(0x101214);
const SILVER: f64 = rgb(0xb5b8ba);
const GREASE: f64 = rgb(0x3a3b3b);
const FRAMES: f64 = rgb(0x767a79);
const IVORY: f64 = rgb(0xdcd8cd);
const PLINTH: f64 = rgb(0x7b7873);

/// 서울 쪽을 위로 본 좌석도 순서 D C | B A. 한 칸의 결박 공간은 좌석 두 칸의 폭을 쓴다.
/// 호차별 배치 참고 https://korailtalk.co.kr/704/ 및 https://korailtalk.co.kr/763/
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Chair,
    TieDown,
    Luggage,
    Clear,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Layout {
    Full(usize),
    FirstAb(usize),
    LastCd,
    Accessible,
}
impl Layout {
    fn rows(self) -> usize {
        match self {
            Self::Full(rows) | Self::FirstAb(rows) => rows,
            Self::LastCd => FRONT_WINDOWS,
            Self::Accessible => 15,
        }
    }

    fn places(self, row: usize) -> [Place; 4] {
        use Place::*;
        match (self, row) {
            (Self::LastCd, 11) => [Chair, Chair, Clear, Clear],
            (Self::FirstAb(_), 0) => [Luggage, Clear, Chair, Chair],
            // 1D와 2A는 전동 휠체어 결박 자리, 2D와 3A·3B는 의자가 있는 일반 휠체어석.
            (Self::Accessible, 0) => [TieDown, Clear, Clear, Luggage],
            (Self::Accessible, 1) => [Chair, Clear, Clear, TieDown],
            _ => [Chair; 4],
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Coach {
    pub layout: Layout,
    pub superior: bool,
    pub cab: bool,
    pub collector: bool,
    pub turned: bool,
}
/// 두 차종이 다른 값.
pub(super) struct Stock {
    /// 겉과 객실의 글자, 운전대의 화면. 회로가 달라 재질을 나눈다.
    pub keys: [&'static str; 2],
    pub labels: Mat,
    pub desk: Mat,
    pub dragon: bool,
    pub blue: f64,
    pub skirt: f64,
    /// 가운데의 윤곽, 앞면과 옆면이 만나는 모서리.
    pub top: Knots,
    pub crease: Knots,
    /// 옆의 검은 띠의 위와 아래. 청룡은 그 밑에 `wave` 두께의 금색 띠가 있다.
    pub black: [Knots; 2],
    pub wave: Knots,
    /// 앞 덮개와 옆면 사이의 비스듬한 이음, 앞머리와 차체 사이의 이음.
    pub joints: [&'static [[f64; 2]]; 2],
    /// 운전실 옆창의 아래와 위.
    pub quarter: [Knots; 2],
    pub quarter_bar: f64,
    /// 검은 앞판이 시작하는 자리(가운데), 앞유리의 아래와 위, 이마등, 승무원 문의 가운데.
    pub hood: f64,
    pub screen: [f64; 2],
    pub brow: f64,
    pub crew: f64,
    /// 옆 점검 뚜껑 둘: 가운데 d와 y, 너비, 높이.
    pub hatches: [[f64; 4]; 2],
    /// 의자 천(일반실, 우등실), 등판, 바닥(일반실, 우등실).
    pub cloth: [f64; 2],
    pub shell: f64,
    pub carpet: [f64; 2],
    pub cars: &'static [Coach],
}

const EUM: Stock = Stock {
    keys: ["eum labels", "eum desk"],
    labels: mat("eum labels"),
    desk: mat("eum desk"),
    dragon: false,
    blue: EUM_NOSE.blue,
    skirt: EUM_NOSE.skirt,
    top: EUM_NOSE.top,
    crease: EUM_NOSE.crease,
    black: EUM_NOSE.black,
    wave: EUM_NOSE.wave,
    joints: [&[[2.26, 1.96], [3.10, 0.93]], &[[3.72, SILL], [3.72, 1.166], [6.50, 3.107], [6.50, EAVE]]],
    quarter: EUM_NOSE.quarter,
    quarter_bar: 3.75,
    hood: EUM_NOSE.hood,
    screen: EUM_NOSE.screen,
    brow: EUM_NOSE.brow,
    crew: EUM_NOSE.crew,
    hatches: EUM_NOSE.hatches,
    cloth: [rgb(0x24458f), rgb(0x232c63)],
    shell: rgb(0xcdc4b6),
    carpet: [rgb(0x31557f), rgb(0x2e4a78)],
    // 좌석 46·78·55·74·76·52. 3호차 정원에 전동 휠체어 자리 2곳이 들어간다.
    cars: &[
        Coach { layout: Layout::LastCd, superior: true, cab: true, collector: false, turned: false },
        Coach { layout: Layout::FirstAb(20), superior: false, cab: false, collector: true, turned: false },
        Coach { layout: Layout::Accessible, superior: false, cab: false, collector: false, turned: false },
        Coach { layout: Layout::FirstAb(19), superior: false, cab: false, collector: false, turned: true },
        Coach { layout: Layout::Full(19), superior: false, cab: false, collector: true, turned: true },
        Coach { layout: Layout::Full(REAR_WINDOWS), superior: false, cab: true, collector: false, turned: true },
    ],
};

/// 따로 켜고 끄는 등의 회로. `board`는 옆면의 행선 표시기와 객실 화면, `desk`는 운전대의 화면과 단추다.
/// 어느 쪽 앞머리가 전조등을 켜는지는 재질(`BODY`)이 정한다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lights {
    pub front: bool,
    pub tail: bool,
    pub saloon: bool,
    pub cab: bool,
    pub desk: bool,
    pub board: bool,
}
pub(super) const RUNNING: Lights = Lights { front: true, tail: true, saloon: true, cab: true, desk: true, board: true };
impl Lights {
    /// 꺼진 회로의 밝기를 0으로 한 모양. 운전실에서 실내등(0.3 밑)보다 밝은 것은 운전대의 화면과 단추다.
    fn wire(self, shape: &Arc<CoachGeometry>, cab: bool) -> Arc<CoachGeometry> {
        let off = |f: [u8; 4]| match f[3] {
            1 if cab => !(if f[2] < 10 { self.cab } else { self.desk }),
            // 바깥빛을 받는 운전실 내장(express-body.glsl의 24번)
            24 => !self.cab,
            1 | 30 => !self.saloon,
            2 => !self.front,
            3 => !self.tail,
            _ => false,
        };
        if !shape.vertices.iter().any(|v| off(v.finish)) {
            return shape.clone();
        }
        let mut shape = CoachGeometry::clone(shape);
        shape.vertices.iter_mut().filter(|v| off(v.finish)).for_each(|v| v.finish[2] = 0);
        Arc::new(shape)
    }
}
fn mesh() -> CoachMesh {
    CoachMesh::new(false, false, false)
}
/// 검은 앞판의 반너비. 앞유리 위에서 가장 넓다(정면 사진).
const MASK: Knots = &[[1.0, 1.08], [1.5, 1.08], [2.3, 1.12], [3.2, 1.135], [3.9, 1.15], [5.2, 1.10], [6.3, 1.0], [7.2, 0.93]];

/// 앞판의 아래끝. 정면에서 수평으로 보이도록 바깥이 `BOW`만큼 뒤에 있다.
const BOW: f64 = 0.35;
fn mask(stock: &Stock, d: f64) -> f64 {
    flow(MASK, js::max(d, stock.hood)) * js::pow(clamp((d - stock.hood) / BOW, 0., 1.), 1. / 3.4)
}
/// 앞판의 겉면. 가운데가 두 와이퍼 축 사이에서 솟아 있다.
fn hump(stock: &Stock) -> impl Fn(f64, f64) -> V + '_ {
    let deck = stock.deck();
    let end = stock.screen[0];
    move |d, x| {
        let rise = 0.036 * knee(stock.hood + 0.03, stock.hood + 0.30, d) * knee(end, end - 0.05, d);
        let edge = 0.07 * (end - d);
        let k = rise * knee(0.37 - edge, 0.27 - edge, x.abs());
        if k > 0. { raise(facing(&deck, d, x), k) } else { deck(d, x) }
    }
}

fn span(a: f64, b: f64, n: usize) -> Vec<f64> {
    (0..=n).map(|i| mix(a, b, i as f64 / n as f64)).collect()
}
fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
    v
}
type Skin<'a> = &'a dyn Fn(f64, f64) -> V;
/// 겉면의 한 점과 밖을 보는 법선.
fn facing(at: Skin, u: f64, v: f64) -> (V, V) {
    let e = 0.004;
    let p = at(u, v);
    let n = cross(minus(at(u + e, v), at(u - e, v)), minus(at(u, v + e), at(u, v - e)));
    let n = normalize(n);
    // 차체의 안쪽 축에서 멀어지는 쪽
    let out = [p[0], p[1] - 1.9, p[2] - js::max(p[2], -CAB_HALF + 3.4)];
    let out = if p[2] < -CAB_HALF + 3.4 && p[1] < 1.9 { [out[0], out[1] * 0.2, out[2]] } else { out };
    let flip = n[0] * out[0] + n[1] * out[1] + n[2] * out[2] < 0.;
    (p, if flip { n.map(|c| -c) } else { n })
}
fn raise((p, n): (V, V), h: f64) -> V {
    [p[0] + n[0] * h, p[1] + n[1] * h, p[2] + n[2] * h]
}
fn patch4(m: &CoachMesh, f: Finish, c: f64, mut p: [V; 4], mut q: [V; 4]) {
    let face = cross(minus(p[2], p[0]), minus(p[3], p[1]));
    if face.iter().map(|k| k * k).sum::<f64>() < 1e-14 {
        return;
    }
    if (0..3).map(|k| face[k] * (q[0][k] + q[2][k])).sum::<f64>() < 0. {
        p.reverse();
        q.reverse();
    }
    m.quad(f, c, p[0], p[1], p[2], p[3], None, Some(&q), None);
}
/// 겉면의 조각. `us`마다 `lo`에서 `hi`까지를 `n`으로 나눈다. 법선을 면의 식에서 구하므로 조각 사이가 매끈하다.
#[allow(clippy::too_many_arguments)]
fn sheet(m: &CoachMesh, f: Finish, c: f64, at: Skin, us: &[f64], lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, n: usize, lift: f64) {
    let rows: Vec<Vec<(V, V)>> = us
        .iter()
        .map(|&u| {
            let (a, b) = (lo(u), hi(u));
            (0..=n).map(|j| facing(at, u, mix(a, b, clamp(j as f64 / n as f64, 0.0005, 0.9995)))).collect()
        })
        .collect();
    // 끝의 자리는 옆 조각과 꼭 맞게 다시 잡는다.
    let place = |i: usize, j: usize| {
        let (u, v) = (us[i], mix(lo(us[i]), hi(us[i]), j as f64 / n as f64));
        raise((at(u, v), rows[i][j].1), lift)
    };
    for i in 0..us.len() - 1 {
        if hi(us[i]) - lo(us[i]) < 1e-4 && hi(us[i + 1]) - lo(us[i + 1]) < 1e-4 {
            continue;
        }
        for j in 0..n {
            let k = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
            patch4(m, f, c, k.map(|(i, j)| place(i, j)), k.map(|(i, j)| rows[i][j].1));
        }
    }
}
/// 겉면 위에 누운 너비 `w`의 선.
fn trace(m: &CoachMesh, f: Finish, c: f64, at: Skin, path: &[[f64; 2]], w: f64, lift: f64) {
    // 굽은 면 위의 긴 선은 묻히지 않게 나눈다.
    let mut fine = vec![path[0]];
    for k in path.windows(2) {
        let n = js::max(1., js::ceil((k[1][1] - k[0][1]).abs() / 0.14));
        fine.extend((1..=n as usize).map(|i| [0, 1].map(|c| mix(k[0][c], k[1][c], i as f64 / n))));
    }
    let spots: Vec<(V, V)> = fine.iter().map(|[u, v]| facing(at, *u, *v)).collect();
    let n = spots.len();
    let edge = |i: usize| {
        let (p, q) = spots[i];
        let along = minus(spots[(i + 1).min(n - 1)].0, spots[i.saturating_sub(1)].0);
        let side = normalize(cross(q, along)).map(|k| k * w / 2.);
        let p = raise((p, q), lift);
        [[p[0] - side[0], p[1] - side[1], p[2] - side[2]], [p[0] + side[0], p[1] + side[1], p[2] + side[2]]]
    };
    for i in 1..n {
        let ([a, b], [d, e]) = (edge(i - 1), edge(i));
        patch4(m, f, c, [a, b, e, d], [spots[i - 1].1, spots[i - 1].1, spots[i].1, spots[i].1]);
    }
}
/// 꺾은선을 잘게 나눈다.
fn dense(path: &[[f64; 2]], step: f64) -> Vec<[f64; 2]> {
    let mut out = vec![path[0]];
    for k in path.windows(2) {
        let n = js::max(1., js::ceil(js::hypot(&[k[1][0] - k[0][0], k[1][1] - k[0][1]]) / step)) as usize;
        out.extend((1..=n).map(|i| [mix(k[0][0], k[1][0], i as f64 / n as f64), mix(k[0][1], k[1][1], i as f64 / n as f64)]));
    }
    out
}
/// 모서리가 둥근 네모의 둘레.
fn outline([y, w, h, r]: [f64; 4], u: f64, steps: f64) -> Vec<[f64; 2]> {
    let mut p = rounded(u, y, w * 2., h * 2., r, steps);
    p.push(p[0]);
    p
}
/// 그 네모의 높이 `v`에서의 반너비. 밖이면 0이다.
fn reach([y, w, h, r]: [f64; 4], v: f64) -> f64 {
    let over = (v - y).abs() - (h - r);
    if over <= 0. {
        w
    } else if over >= r {
        0.
    } else {
        w - r + js::sqrt(r * r - over * over)
    }
}
/// 네모의 모서리를 매끈하게 하는 높이들.
fn heights([y, _, h, r]: [f64; 4], n: usize) -> Vec<f64> {
    let bend = (0..=n).map(|k| js::sin(js::PI / 2. * k as f64 / n as f64) * r);
    bend.flat_map(|k| [y + h - r + k, y - h + r - k]).collect()
}

impl Stock {
    fn yc(&self, d: f64) -> f64 {
        flow(self.crease, d)
    }
    fn bulge(d: f64) -> f64 {
        mix(2.6, 4.5, clamp((d - 2.6) / 3.4, 0., 1.))
    }
    /// 옆 단면: 코끝에서 `d`, 높이 `y`의 반너비. 모서리 위로는 지붕을 따라 돈다.
    fn x(&self, d: f64, y: f64) -> f64 {
        let d = js::max(d, 0.);
        let (w, yc) = (flow(HALF, d), self.yc(d));
        let v = js::min(y, yc);
        let taper = if v < SILL { 1. - 0.135 * ((SILL - v) / 0.67) * ((SILL - v) / 0.67) } else { 1. - 0.050 * js::pow(js::max(0., v - 1.5) / 1.79, 2.) };
        let x = w * taper;
        if y <= yc {
            let chin = flow(CHIN, d);
            let bend = js::min(0.12, js::min(0.6 * w, 0.8 * (yc - chin))) * (1. - knee(0.35, 1.5, d));
            let q = clamp(1. - (y - chin) / js::max(1e-4, bend), 0., 1.);
            return x - bend * (1. - js::sqrt(1. - q * q));
        }
        let t = clamp((y - yc) / js::max(1e-4, flow(self.top, d) - yc), 0., 1.);
        x * js::pow(1. - t, 1. / Self::bulge(d))
    }
    fn side(&self, s: f64) -> impl Fn(f64, f64) -> V + '_ {
        move |d, y| [s * self.x(d, y), y, d - CAB_HALF]
    }
    /// 위에서 본 자리: 코끝에서 `d`, 가운데에서 옆으로 `x`.
    fn deck(&self) -> impl Fn(f64, f64) -> V + '_ {
        move |d, x| {
            let e = js::max(d, 0.);
            let (yc, w) = (self.yc(e), self.x(e, self.yc(e)));
            let r = js::min(1., x.abs() / w);
            [x, yc + (flow(self.top, e) - yc) * (1. - js::pow(r, Self::bulge(e))), d - CAB_HALF]
        }
    }
    /// 운전실 옆창의 앞과 뒤.
    fn quarter_span(&self) -> [f64; 2] {
        [self.quarter[0][0][0], self.quarter[0][self.quarter[0].len() - 1][0]]
    }
    fn band(&self, d: f64) -> [f64; 2] {
        let k = self.black.map(|k| flow(k, d));
        [js::min(k[1], self.yc(d)), k[0]]
    }
    /// 곧은 몸에서 높이마다의 칠.
    fn paint(&self, y: f64) -> f64 {
        let [lo, hi] = self.band(20.);
        let wave = flow(self.wave, 20.);
        if y < lo - wave {
            self.blue
        } else if y < lo {
            GOLD
        } else if y < hi {
            NIGHT
        } else if y < CREASE && !self.dragon {
            GOLD
        } else {
            self.blue
        }
    }
    fn breaks(&self) -> Vec<f64> {
        let [lo, hi] = self.band(20.);
        vec![SILL, 1.5, lo - flow(self.wave, 20.), lo, 2.25, 2.45, 2.65, 2.85, 3.05, hi, CREASE, 3.38, 3.48, 3.58, EAVE]
    }
}
/// 곧은 몸의 좌표: z 그대로. 제어차의 뒤쪽 단면을 쓴다.
fn plain(stock: &Stock, s: f64) -> impl Fn(f64, f64) -> V + '_ {
    move |z, y| [s * stock.x(20., y), y, z]
}
/// `outer`와 `hole` 사이의 판. `hole`이 0인 높이에서는 하나로 잇는다.
#[allow(clippy::too_many_arguments)]
fn cutout(m: &CoachMesh, paint: &dyn Fn(f64) -> (Finish, f64), at: Skin, u: f64, ys: &[f64], outer: &dyn Fn(f64) -> [f64; 2], hole: &dyn Fn(f64) -> f64, lift: f64) {
    for k in ys.windows(2) {
        let (a, b) = (k[0], k[1]);
        let (f, c) = paint((a + b) / 2.);
        // 모서리의 끝에서 갑자기 좁아지지 않게 안쪽 값을 쓴다.
        let e = (b - a) * 1e-3;
        let ([al, ar], [bl, br]) = (outer(a + e), outer(b - e));
        let (ha, hb) = (hole(a + e), hole(b - e));
        let spot = |z: f64, y: f64| {
            let (p, n) = facing(at, u + z, y);
            (raise((p, n), lift), n)
        };
        let put = |z: [f64; 4]| {
            let q = [spot(z[0], a), spot(z[1], a), spot(z[2], b), spot(z[3], b)];
            patch4(m, f, c, q.map(|k| k.0), q.map(|k| k.1));
        };
        if ha <= 1e-6 && hb <= 1e-6 {
            put([al, ar, br, bl]);
        } else {
            put([al, -ha, -hb, bl]);
            put([ha, ar, br, hb]);
        }
    }
}
/// 구멍의 두께: 겉에서 `depth`만큼 들어간 테두리.
fn reveal(m: &CoachMesh, f: Finish, c: f64, at: Skin, path: &[[f64; 2]], depth: f64) {
    let p: Vec<(V, V)> = path.iter().map(|[u, v]| facing(at, *u, *v)).collect();
    for k in p.windows(2) {
        m.quad(f, c, k[0].0, k[1].0, raise(k[1], -depth), raise(k[0], -depth), None, None, None);
    }
}
/// 둥근 네모의 면. 유리, 뚜껑, 표시기에 쓴다.
fn plate(m: &CoachMesh, f: Finish, c: f64, at: Skin, u: f64, shape: [f64; 4], lift: f64) {
    let ys = sorted(heights(shape, 4).into_iter().chain([shape[0]]).collect());
    cutout(m, &|_| (f, c), at, u, &ys, &|y| [-reach(shape, y), reach(shape, y)], &|_| 0., lift);
}
fn frame(m: &CoachMesh, f: Finish, c: f64, at: Skin, u: f64, shape: [f64; 4], w: f64, lift: f64) {
    trace(m, f, c, at, &outline(shape, u, 5.), w, lift);
}

// ---------------------------------------------------------------- 앞머리
/// 치마의 아래 끝.
fn hem(d: f64) -> f64 {
    let c = CAB_BOGIES[0] + CAB_HALF;
    let q = (d - c).abs();
    let open = if d < c { knee(1.98, 1.48, q) } else { knee(1.72, 1.34, q) };
    mix(flow(CHIN, d), 0.77, open)
}
fn knee(a: f64, b: f64, x: f64) -> f64 {
    clamp((x - a) / (b - a), 0., 1.)
}
fn nose(m: &CoachMesh, glass: &CoachMesh, front_pane: &FrontPane, stock: &Stock, near: bool) {
    let end = WALL;
    let step = |a: f64, b: f64, fine: f64| {
        let k = if near { 1. } else { 3.2 };
        span(a, b, js::max(1., js::ceil((b - a) / (fine * k))) as usize)
    };
    let tip = [0., 0.001, 0.003, 0.007, 0.012, 0.02, 0.03, 0.045, 0.07, 0.10, 0.14, 0.19, 0.25, 0.32, 0.42, 0.52, 0.62, 0.74, 0.86, 1.0];
    let quarter = stock.quarter_span();
    let bow: &[f64] = if near { &[0.0005, 0.006, 0.03, 0.08, 0.2, 0.4, 0.7, 1.] } else { &[0.0005, 0.08, 0.4, 1.] };
    let ends = [stock.hood, stock.screen[0], stock.screen[1], 2.2, quarter[0], quarter[1]];
    let mut ds: Vec<f64> = tip.to_vec();
    // 덮개가 이마 쪽으로 접히는 두 점을 근경과 중경에서 공통으로 잡는다.
    ds.extend(if stock.dragon { [0.68, 0.79] } else { [0.65, 0.73] });
    ds.extend(step(1.0, 6.6, 0.12));
    ds.extend(step(6.6, end, 0.22));
    ds.extend(ends);
    ds.extend(bow.iter().map(|k| stock.hood + BOW * k));
    let c = CAB_BOGIES[0] + CAB_HALF;
    let ds = sorted(ds.into_iter().filter(|d| *d <= end).collect());
    let low: Vec<f64> = sorted(ds.iter().copied().chain([c - 1.98, c - 1.48, c + 1.34, c + 1.72]).collect());
    let deck = stock.deck();
    let n = |k: usize| if near { k } else { (k / 3).max(1) };
    let band = |d: f64| stock.band(d);
    let has = |d: f64| d >= 2.2 - 1e-9;
    let split = 2.2;
    let (front, back): (Vec<f64>, Vec<f64>) = (ds.iter().copied().filter(|d| *d <= split + 1e-9).collect(), ds.iter().copied().filter(|d| has(*d)).collect());
    for s in SIDES {
        let side = stock.side(s);
        sheet(m, PAINTED, stock.skirt, &side, &low, &hem, &|d| js::min(SILL, stock.yc(d)), n(9), 0.);
        
        sheet(m, PAINTED, stock.blue, &side, &front, &|d| js::min(SILL, stock.yc(d)), &|d| stock.yc(d), n(6), 0.);
        let wave = |d: f64| flow(stock.wave, d);
        sheet(m, PAINTED, stock.blue, &side, &back, &|_| SILL, &|d| band(d)[0] - wave(d), n(6), 0.);
        if stock.dragon {
            sheet(m, shell::finish_for(stock, PAINTED, GOLD), GOLD, &side, &back, &|d| band(d)[0] - wave(d), &|d| band(d)[0], 1, 0.);
        } else {
            sheet(m, PAINTED, GOLD, &side, &back, &|d| band(d)[1], &|d| stock.yc(d), 1, 0.);
        }
        // 검은 띠. 운전실 옆창 자리는 비운다.
        let top = |d: f64| if stock.dragon { stock.yc(d) } else { band(d)[1] };
        let part = |a: f64, b: f64| back.iter().copied().filter(|d| *d >= a - 1e-9 && *d <= b + 1e-9).collect::<Vec<_>>();
        let [qa, qb] = quarter;
        sheet(m, GLOSS, NIGHT, &side, &part(split, qa), &|d| band(d)[0], &top, n(4), 0.);
        sheet(m, GLOSS, NIGHT, &side, &part(qb, end), &|d| band(d)[0], &top, n(4), 0.);
        let mid = sorted(part(qa, qb).into_iter().chain(span(qa, qb, if near { 24 } else { 6 })).collect());
        let hole = |k: usize| move |d: f64| flow(stock.quarter[k], d);
        sheet(m, GLOSS, NIGHT, &side, &mid, &|d| band(d)[0], &hole(0), n(2), 0.);
        sheet(m, GLOSS, NIGHT, &side, &mid, &hole(1), &top, n(2), 0.);
        if near {
            sheet(glass, CLEAR, SMOKE, &side, &mid, &hole(0), &hole(1), 3, -0.012);
        } else {
            sheet(m, GLOSS, SMOKE, &side, &mid, &hole(0), &hole(1), 1, -0.004);
        }
        // 어깨에서 지붕까지의 파란 면. 앞판과 지붕의 짙은 띠는 따로 칠한다.
        let shoulder = |d: f64| stock.x(d, stock.yc(d)) - 1e-4;
        let blunt: Vec<f64> = ds.iter().copied().filter(|d| *d <= stock.hood + 1e-9).collect();
        let rest: Vec<f64> = ds.iter().copied().filter(|d| *d >= stock.hood - 1e-9).collect();
        let half = |a: Skin, list: &[f64], lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, k: usize, f: Finish, c: f64| {
            let turned = |d: f64, x: f64| {
                let p = a(d, x);
                [s * p[0], p[1], p[2]]
            };
            sheet(m, f, c, &turned, list, lo, hi, k, 0.);
        };
        half(&deck, &blunt, &|_| 0., &shoulder, n(12), PAINTED, stock.blue);
        half(&deck, &rest, &|d| mask(stock, d), &shoulder, n(10), PAINTED, stock.blue);
        // 앞판: 앞유리 자리를 비운다.
        let [a, b] = stock.screen;
        let list = |lo: f64, hi: f64| rest.iter().copied().filter(|d| *d >= lo - 1e-9 && *d <= hi + 1e-9).collect::<Vec<_>>();
        let mask = |d: f64| mask(stock, d);
        let hood = hump(stock);
        if near {
            let fine = sorted(list(stock.hood, a).into_iter().chain([a - 0.05, a - 0.025]).collect());
            let lane = |k: f64| move |d: f64| js::min(mask(d), k - 0.07 * (a - d));
            half(&hood, &fine, &|_| 0., &lane(0.27), 4, GLOSS, NIGHT);
            half(&hood, &fine, &lane(0.27), &lane(0.37), 3, GLOSS, NIGHT);
            half(&deck, &fine, &lane(0.37), &mask, 6, GLOSS, NIGHT);
        } else {
            half(&deck, &list(stock.hood, a), &|_| 0., &mask, n(8), GLOSS, NIGHT);
        }
        half(&deck, &list(b, 6.6), &|_| 0., &mask, n(8), GLOSS, rgb(0x22272f));
        half(&deck, &list(6.6, end), &|_| 0., &mask, n(8), PAINTED, ROOFING);
        let pane = sorted(list(a, b).into_iter().chain(screen_steps(stock, if near { 6 } else { 2 })).collect());
        let wide = |d: f64| windscreen(stock, d);
        half(&deck, &pane, &wide, &mask, n(4), GLOSS, NIGHT);
        let screen = |d: f64, x: f64| {
            let p = deck(d, x);
            [s * p[0], p[1], p[2]]
        };
        if near {
            front_pane.get_or_init(|| windscreen_shape(stock, &pane));
        } else {
            sheet(m, GLOSS, SMOKE, &screen, &pane, &|_| 0., &wide, 2, -0.004);
        }
        lamps(m, glass, stock, s, near);
        crew_door(m, stock, s, near);
        // 프리셋의 글자 마크. 먼 모형(emu_ktx.rs)과 같은 자리다.
        let who = if stock.dragon { Operator::HighSpeedDragon } else { Operator::HighSpeedEmu };
        paint(m, who, Slot::Word, &|x, y| raise(facing(&stock.side(s), x, y), 0.012), stock.crew - 1.31, 2.09, -s * 1.46, 0.33);
        // 앞머리와 차체 사이의 검은 고무 이음
        trace(m, RUBBERY, SEAM, &side, &dense(stock.joints[1], 0.12), 0.052, 0.004);
        let shift = stock.joints[1][3][0];
        let over = |k: f64| {
            let x = stock.x(shift, EAVE) * (1. - k);
            [shift - 0.10 * k, s * x]
        };
        trace(m, RUBBERY, SEAM, &deck, &(0..=8).map(|k| over(k as f64 / 8.)).collect::<Vec<_>>(), 0.052, 0.004);
        if near {
            nose_lines(m, stock, s);
        }
        // 바닥
        let belly = |d: f64, x: f64| [s * x, hem(js::max(d, 0.)), d - CAB_HALF];
        let under: Vec<f64> = ds.iter().copied().filter(|d| *d <= 0.52 + 1e-9).collect();
        sheet(m, PAINTED, stock.skirt, &belly, &under, &|_| 0., &|d| stock.x(d, hem(d)), n(3), 0.);
        for k in low.windows(2).filter(|k| k[0] >= 0.52 - 1e-9) {
            let (p, q) = (side(k[0], hem(k[0])), side(k[1], hem(k[1])));
            m.quad(IRON, GREASE, p, q, [0., q[1], q[2]], [0., p[1], p[2]], None, None, None);
        }
    }
    brow(m, stock, near);
    // 코끝의 평평한 앞면
    let ring: Vec<UV> = {
        let half: Vec<UV> = span(hem(0.), stock.yc(0.), 10).into_iter().map(|y| [stock.x(0., y), y]).chain([[0.02, flow(stock.top, 0.)]]).collect();
        let back = half.iter().rev().map(|p| [-p[0], p[1]]);
        half.iter().copied().chain(back.collect::<Vec<_>>()).collect()
    };
    m.fill(PAINTED, stock.blue, &flat_at(-CAB_HALF), &ring);
    cover(m, stock, near);
    if near {
        wipers_base(m, stock);
    } else {
        shell::middle(m, stock);
    }
}
/// 앞유리의 아래 끝에서 양옆이 가운데보다 뒤에 있는 길이.
const SWEEP: f64 = 0.22;
const SCREEN_HALF: f64 = 0.94;
/// 앞유리의 반너비. 위가 조금 넓고, 아래 끝은 `SWEEP`만큼 휘었으며 위의 모서리는 둥글다.
fn windscreen(stock: &Stock, d: f64) -> f64 {
    let [a, b] = stock.screen;
    let t = (d - a) / (b - a);
    let w = mix(0.87, SCREEN_HALF, clamp(t, 0., 1.));
    let low = w * js::pow(clamp((d - a) / SWEEP, 0., 1.), 1. / 3.2);
    let shape = [(a + b) / 2., w, (b - a) / 2., 0.13];
    let high = if t > 0.5 { js::max(reach(shape, js::min(d, b - 1e-5)), w - 0.13) } else { w };
    js::min(low, high)
}
/// 앞유리를 나누는 자리: 휜 아래 끝과 둥근 위 모서리에서 촘촘하다.
fn screen_steps(stock: &Stock, n: usize) -> Vec<f64> {
    let [a, b] = stock.screen;
    let low = [0., 0.0005, 0.006, 0.03, 0.08, 0.2, 0.4, 0.7, 1.].map(|k| a + SWEEP * k);
    sorted(low.into_iter().chain(heights([(a + b) / 2., 0., (b - a) / 2., 0.13], n)).filter(|d| *d <= a + SWEEP + 1e-9 || *d > (a + b) / 2.).collect())
}
/// 양 끝 제어차가 같은 앞유리를 쓴다. 아래 끝에서 폭이 급변할 때 줄마다 등분하면
/// 일부 삼각형이 안쪽을 본다. 아래쪽 가로 간격은 고정하고 위쪽 모서리에서 원래 윗변의
/// 반폭 8등분에 부드럽게 맞춘다. 양옆은 앞판과 같은 윤곽에서 자른다.
type FrontPane = std::cell::OnceCell<Arc<CoachGeometry>>;
fn windscreen_shape(stock: &Stock, pane: &[f64]) -> Arc<CoachGeometry> {
    const N: usize = 9;
    let glass = mesh();
    let deck = stock.deck();
    let end = stock.screen[1];
    let upper = windscreen(stock, end) / (N - 1) as f64;
    let row = |d: f64| -> [(V, V); 2 * N + 1] {
        let w = windscreen(stock, d);
        let pitch = mix(SCREEN_HALF / N as f64, upper, knee(end - 0.13, end, d));
        std::array::from_fn(|j| {
            let x = if j == 0 {
                -w
            } else if j == 2 * N {
                w
            } else {
                clamp((j as f64 - N as f64) * pitch, -w, w)
            };
            let n = facing(&deck, d, clamp(x, -0.9995 * w, 0.9995 * w)).1;
            (raise((deck(d, x), n), -0.014), n)
        })
    };
    let mut prev = row(pane[0]);
    for &d in &pane[1..] {
        let next = row(d);
        for j in 0..2 * N {
            let q = [prev[j], prev[j + 1], next[j + 1], next[j]];
            patch4(&glass, CLEAR, SMOKE, q.map(|k| k.0), q.map(|k| k.1));
        }
        prev = next;
    }
    // 모서리에서 한 변만 점으로 줄어든 사각형은 점별 법선을 살리고 빈 삼각형만 뺀다.
    let mut pane = glass.take().body;
    pane.indices = pane
        .indices
        .chunks_exact(3)
        .filter(|t| {
            let [a, b, c] = [0, 1, 2].map(|i| pane.vertices[t[i] as usize].position);
            a != b && b != c && c != a
        })
        .flatten()
        .copied()
        .collect();
    Arc::new(pane)
}
fn lamps(m: &CoachMesh, glass: &CoachMesh, stock: &Stock, s: f64, near: bool) {
    let deck = stock.deck();
    let k = stock.hood - 0.95;
    // 자리의 앞뒤 끝은 앞판의 끝을 따라 바깥이 뒤로 간다.
    let at = move |d: f64, x: f64| {
        let p = deck(k + 1.14 + (d - k - 1.02) * 0.76 + 0.9 * (x - 0.87), x);
        [s * p[0], p[1], p[2]]
    };
    // 정면 사진에서 안쪽 끝은 앞에서 0.90 m, 뒤에서 0.83 m고 바깥 끝은 앞판의 끝이다.
    let inner = move |d: f64| mix(0.90, 0.83, (d - k - 1.02) / 0.78);
    let outer = move |d: f64| mix(1.065, 1.095, (d - k - 1.02) / 0.78);
    let ds = span(k + 1.02, k + 1.80, if near { 8 } else { 2 });
    sheet(m, GLOSS, BLACK, &at, &ds, &inner, &outer, 1, 0.004);
    let cell = |d: f64, t: f64| [d + k, mix(inner(d + k), outer(d + k), t)];
    // 뒤쪽 셋째: 흰 전조등 넷. 앞쪽: 점 다섯 줄의 빨간 후미등
    let lamp = |f: Finish, c: f64, d: f64, t: f64, r: f64, lift: f64| {
        let [u, v] = cell(d, t);
        plate(m, f, c, &|a, b| at(b, a), v, [u, r, r / 0.76, r * 0.95], lift);
    };
    for (d, t) in [(1.51, 0.36), (1.51, 0.70), (1.63, 0.33), (1.63, 0.69)] {
        if near {
            lamp(STEEL, SILVER, d, t, 0.044, 0.008);
            shell::reflector(m, &at, cell(d, t));
        }
        lamp(FRONT, rgb(0xf4f8ff), d, t, 0.033, 0.012);
    }
    if near {
        // 다섯 줄. 줄마다 안쪽 끝의 등이 크다.
        for i in 0..5 {
            let d = 1.10 + 0.072 * i as f64;
            lamp(TAIL, rgb(0xff2418), d, 0.24, 0.021, 0.010);
            for j in 0..5 {
                lamp(TAIL, rgb(0xff2418), d, 0.42 + 0.115 * j as f64, 0.0105, 0.010);
            }
        }
        trace(m, finish(0.35, 0., 0., 0.), rgb(0xdfe6ec), &at, &[cell(1.07, 0.08), cell(1.25, 0.08), cell(1.43, 0.08)], 0.009, 0.012);
        let line = |a: f64, b: f64, w: f64, c: f64, f: Finish| {
            let p: Vec<[f64; 2]> = [[a, 0.1], [a, 0.9], [b, 0.9], [b, 0.1], [a, 0.1]].iter().map(|[d, t]| cell(*d, *t)).collect();
            trace(m, f, c, &at, &p, w, 0.012);
        };
        line(1.45, 1.73, 0.010, rgb(0xdfe6ec), STEEL);
        sheet(glass, CLEAR, rgb(0x5a666e), &at, &ds, &inner, &outer, 2, 0.022);
        let rim: Vec<[f64; 2]> = ds.iter().map(|d| [*d, outer(*d)]).chain(ds.iter().rev().map(|d| [*d, inner(*d)])).chain([[ds[0], outer(ds[0])]]).collect();
        trace(m, RUBBERY, SEAM, &at, &rim, 0.012, 0.023);
    } else {
        sheet(m, TAIL, rgb(0xff2418), &at, &[k + 1.08, k + 1.40], &|d| inner(d) + 0.02, &|d| outer(d) - 0.02, 1, 0.010);
    }
}
/// 앞유리 위의 이마등: 위가 넓은 사다리꼴 테 안의 유리와 작은 전조등.
fn brow(m: &CoachMesh, stock: &Stock, near: bool) {
    let deck = stock.deck();
    let c = stock.brow;
    // 길이의 반, 앞(아래)과 뒤(위)의 반너비
    let slab = |f: Finish, color: f64, [h, a, b]: V, lift: f64| {
        let wide = |d: f64| mix(a, b, (d - c + h) / (2. * h));
        sheet(m, f, color, &deck, &span(c - h, c + h, if near { 4 } else { 1 }), &|d| -wide(d), &wide, if near { 6 } else { 2 }, lift);
    };
    if near {
        let [h, a, b] = [0.38, 0.375, 0.475];
        let path = [[c - h, -a], [c - h, 0.], [c - h, a], [c + h, b], [c + h, 0.], [c + h, -b], [c - h, -a]];
        trace(m, RUBBERY, rgb(0x5a5d62), &deck, &dense(&path, 0.10), 0.013, 0.004);
        slab(GLOSS, rgb(0x2b3a4c), [0.26, 0.255, 0.325], 0.004);
        if stock.dragon {
            shell::visor(m, stock);
        } else {
            slab(STEEL, SILVER, [0.12, 0.140, 0.180], 0.007);
        }
    }
    slab(FRONT, rgb(0xf4f8ff), [0.095, 0.120, 0.155], 0.010);
}
fn crew_door(m: &CoachMesh, stock: &Stock, s: f64, near: bool) {
    let side = stock.side(s);
    let d = stock.crew;
    let leaf = CREW_DOOR;
    frame(m, RUBBERY, SEAM, &side, d, leaf, 0.014, 0.004);
    for k in SIDES {
        // 홈 속의 손잡이 봉
        plate(m, RUBBERY, BLACK, &side, d + k * 0.477, [1.96, 0.034, 0.79, 0.02], 0.004);
        if near {
            let p = |y: f64| raise(facing(&side, d + k * 0.477, y), 0.030);
            m.rod(STEEL, rgb(0x54585c), p(1.21), p(2.71), 0.015, 8., 0.015, true);
            for y in [1.23, 1.96, 2.69] {
                m.rod(STEEL, rgb(0x3a3d40), raise(facing(&side, d + k * 0.477, y), 0.004), p(y), 0.012, 8., 0.018, true);
            }
        }
    }
    if !near {
        return;
    }
    frame(m, STEEL, RIM, &side, d, [2.24, 0.35, 0.99, 0.15], 0.008, 0.004);
    // 반원 홈의 손잡이
    let grip: Vec<[f64; 2]> = (0..=12).map(|k| { let a = js::PI * k as f64 / 12.; [d + 0.02 - 0.16 * js::cos(a), 1.70 + 0.16 * js::sin(a)] }).collect();
    trace(m, STEEL, RIM, &side, &grip, 0.012, 0.005);
    trace(m, STEEL, SILVER, &side, &[[d - 0.13, 1.72], [d + 0.15, 1.72]], 0.030, 0.010);
    // 문 아래 상자: 발 디딤 구멍 둘과 전원 자리
    for (y, h) in [(0.90, 0.055), (0.62, 0.050)] {
        plate(m, RUBBERY, BLACK, &side, d - 0.02, [y, 0.155, h, 0.02], 0.004);
    }
    frame(m, RUBBERY, SEAM, &side, d - 0.10, [0.72, 0.42, 0.27, 0.02], 0.007, 0.004);
    plate(m, COATED, rgb(0x5c6e88), &side, d - 0.42, [0.90, 0.05, 0.04, 0.01], 0.004);
    // 지붕 옆의 긴 물받이
    let eave = |u: f64, y: f64| side(u, y);
    trace(m, RUBBERY, SEAM, &eave, &span(d - 0.58, d + 0.58, 6).into_iter().map(|u| [u, 3.50]).collect::<Vec<_>>(), 0.030, 0.006);
}
/// 덮개의 위끝이 옆의 이음(d 0.74)보다 앞에 있는 길이. 옆 사진에서 위끝은 d 0.51이다.
const COVER: f64 = -0.23;
/// 코의 덮개: 가운데가 갈라져 양쪽으로 열리고 속에 연결기가 있다.
fn cover(m: &CoachMesh, stock: &Stock, near: bool) {
    let deck = stock.deck();
    let edge = 0.74;
    let arcs = if near { 20 } else { 12 };
    for s in SIDES {
        let side = stock.side(s);
        let rail: Vec<UV> = span(hem(edge) + 0.02, stock.yc(edge), if near { 10 } else { 5 }).into_iter().map(|y| [edge, y]).collect();
        trace(m, RUBBERY, SEAM, &side, &rail, 0.028, 0.004);
        let w = stock.x(edge, stock.yc(edge));
        let arc: Vec<UV> = (0..=arcs).map(|k| { let r = 1. - js::pow(k as f64 / arcs as f64, 1.4); [edge + COVER * (1. - js::pow(r, 2.4)), s * w * r] }).collect();
        trace(m, RUBBERY, SEAM, &deck, &arc, 0.028, 0.004);
        if near {
            shell::bead(m, &side, &rail, stock.blue);
            shell::bead(m, &deck, &arc, stock.blue);
        }
    }
    // 가운데 이음은 덮개의 위끝에서 코끝을 돌아 걸쇠까지 끊기지 않는다.
    let tip = [0., 0.003, 0.007, 0.012, 0.02, 0.03, 0.045, 0.07, 0.10, 0.14, 0.19, 0.25, 0.32, 0.38, 0.45, 0.52];
    let middle: Vec<[f64; 2]> = tip.into_iter().filter(|d| *d < edge + COVER - 0.02).chain([edge + COVER]).map(|d| [d, 0.]).collect();
    trace(m, RUBBERY, SEAM, &deck, &middle, 0.014, 0.005);
    let face = flat_at(-CAB_HALF - 0.004);
    m.sheet(RUBBERY, SEAM, &face, 0.007, 0.72, -0.007, flow(stock.top, 0.) + 0.004, None);
    // 견인 고리 구멍
    shell::socket(m, near);
    m.rod(STEEL, rgb(0x4a4c4e), [-0.10, 0.73, -CAB_HALF + 0.03], [-0.17, 0.66, -CAB_HALF - 0.07], 0.016, 8., 0.014, true);
    // 턱 밑의 공기 막이. 이음 정면 사진의 어두운 턱 안쪽은 밑판까지 접어 올린다.
    let lip = |x: f64, y: f64| [x, y, -CAB_HALF + 0.27 + 0.78 * js::pow((x / 1.12).abs(), 3.5)];
    let steps = if near { 16. } else { 8. };
    m.patch(COATED, tint(stock.blue, 0.75), &|u, v| lip(mix(1.12, -1.12, u), mix(0.285, 0.36, v)), steps, 1.);
    let return_edge = |u, v| {
        let [x, _, z] = lip(mix(1.12, -1.12, u), 0.36);
        let d = z + CAB_HALF + 0.18;
        [x, mix(0.36, hem(d) + 0.04, v), z + 0.18 * v]
    };
    m.patch(RUBBERY, GREASE, &return_edge, steps, 1.);
    m.patch(RUBBERY, BLACK, &|u, v| lip(mix(1.12, -1.12, u), mix(0.267, 0.285, v)), steps, 1.);
}
fn nose_lines(m: &CoachMesh, stock: &Stock, s: f64) {
    let side = stock.side(s);
    let deck = stock.deck();
    // 앞 덮개와 옆면 사이의 비스듬한 선. 앞판의 모서리까지 이어진다.
    let j = stock.joints[0];
    trace(m, RUBBERY, SEAM, &side, &dense(j, 0.08), 0.014, 0.004);
    let (d, y) = (j[0][0], stock.x(j[0][0], stock.yc(j[0][0])));
    trace(m, RUBBERY, SEAM, &deck, &span(0., 1., 6).into_iter().map(|t| [d - 0.09 * t, s * mix(y, 1.115, t)]).collect::<Vec<_>>(), 0.014, 0.004);
    // 치마의 이음
    let foot = [[-1.75, 0.40], [-1.55, 0.49], [-1.08, 0.715], [-0.63, 0.90], [-0.12, 0.98], [0.1, SILL]].map(|[d, y]| [stock.joints[1][0][0] + d, y]);
    trace(m, RUBBERY, SEAM, &side, &dense(&foot, 0.1), 0.012, 0.004);
    let end = WALL;
    trace(m, RUBBERY, SEAM, &side, &span(foot[5][0], end, 20).into_iter().map(|d| [d, SILL]).collect::<Vec<_>>(), 0.012, 0.004);
    for d in [stock.joints[1][0][0] + 0.80, stock.crew - 0.67] {
        trace(m, RUBBERY, SEAM, &side, &[[d, 0.79], [d, SILL]], 0.010, 0.004);
    }
    for d in [3.35, 3.85, 4.75, 5.6, 6.35, 7.0] {
        plate(m, COATED, rgb(0x5f7596), &side, d, [0.90, 0.030, 0.040, 0.02], 0.003);
    }
    // 점검 뚜껑 둘과 잠금쇠
    for [d, y, w, h] in stock.hatches {
        frame(m, RUBBERY, SEAM, &side, d, [y, w / 2., h / 2., 0.045], 0.011, 0.004);
        for (a, b) in [(-1., 1.), (1., 1.), (1., -1.)] {
            plate(m, STEEL, RIM, &side, d + a * (w / 2. - 0.07), [y + b * (h / 2. - 0.05), 0.013, 0.013, 0.012], 0.004);
        }
    }
    // 바깥에서 여는 손잡이와 명판
    let d = stock.joints[1][0][0] - 0.55;
    plate(m, COATED, rgb(0x6d84a8), &side, d, [1.40, 0.035, 0.12, 0.01], 0.003);
    plate(m, RUBBERY, BLACK, &side, d, [1.40, 0.016, 0.055, 0.014], 0.008);
    frame(m, RUBBERY, SEAM, &side, d + 0.15, [1.34, 0.034, 0.075, 0.01], 0.006, 0.004);
    // 운전실 옆창: 창틀, 세로 기둥, 밀어 여는 작은 창
    let [front, rear] = stock.quarter_span();
    let mut ring: Vec<[f64; 2]> = span(front, rear, 22).into_iter().map(|d| [d, flow(stock.quarter[1], d)]).collect();
    ring.extend(span(rear, front, 22).into_iter().map(|d| [d, flow(stock.quarter[0], d)]));
    ring.push(ring[0]);
    trace(m, RUBBERY, SEAM, &side, &ring, 0.040, 0.003);
    trace(m, STEEL, rgb(0x55585c), &side, &ring, 0.008, 0.006);
    let b = stock.quarter_bar;
    trace(m, RUBBERY, SEAM, &side, &[[b, flow(stock.quarter[0], b)], [b + 0.02, flow(stock.quarter[1], b)]], 0.055, 0.004);
    let y = (flow(stock.quarter[0], b + 0.31) + flow(stock.quarter[1], b + 0.31)) / 2.;
    shell::slider(m, &side, b + 0.31, y);
    // 앞판의 세로 통풍구 둘
    let k = stock.hood - 1.0;
    for x in [0.44, 0.555] {
        let slot = |a: f64, b: f64, w: f64, c: f64, l: f64| trace(m, RUBBERY, c, &deck, &[[k + a, s * x], [k + b, s * (x + 0.115)]], w, l);
        slot(1.06, 1.36, 0.075, BLACK, 0.004);
        for i in 0..9 {
            let d = k + 1.08 + 0.031 * i as f64;
            let c = x + 0.115 * (d - k - 1.06) / 0.30;
            trace(m, COATED, rgb(0x4a4f57), &deck, &[[d, s * (c - 0.03)], [d, s * (c + 0.03)]], 0.009, 0.008);
        }
    }
    // 앞판의 이음과 나사
    let hood = hump(stock);
    let fold = [[1.76, 0.73], [1.62, 0.50], [1.70, 0.27], [1.71, 0.]].map(|[d, x]| [k + d, s * x]);
    trace(m, RUBBERY, rgb(0x3c424b), &hood, &dense(&fold, 0.1), 0.010, 0.004);
    for [d, x] in [[1.06, 0.72], [1.84, 0.80], [1.80, 0.02]] {
        plate(m, STEEL, SILVER, &|u, v| hood(v, u), s * x, [k + d, 0.013, 0.013, 0.012], 0.005);
    }
    // 앞유리 고무와 가는 은빛 테
    let [a, e] = stock.screen;
    let ds = sorted(span(a, e, 14).into_iter().chain(screen_steps(stock, 6)).collect());
    let mut rim: Vec<[f64; 2]> = vec![[a, 0.]];
    rim.extend(ds.iter().map(|d| [*d, s * windscreen(stock, *d)]));
    rim.push([e, 0.]);
    trace(m, RUBBERY, BLACK, &deck, &rim, 0.045, 0.003);
    let wider: Vec<[f64; 2]> = rim.iter().map(|[d, x]| [mix((a + e) / 2., *d, 1.03), x * 1.03]).collect();
    trace(m, STEEL, rgb(0x73767a), &deck, &wider, 0.009, 0.005);
    // 앞유리 밑 덮개의 물결 모양 끝
    let hem: Vec<[f64; 2]> = [[0., -0.26], [0.1, -0.22], [0.25, -0.09], [0.36, -0.13], [0.5, -0.19], [0.64, -0.09], [0.78, 0.04], [0.90, 0.19]].map(|[x, d]| [a + d, s * x]).to_vec();
    let edge = dense(&hem, 0.04);
    trace(m, RUBBERY, BLACK, &hood, &edge, 0.020, 0.005);
    // 물받이의 앞쪽 턱은 양 끝에서 유리의 옆 테와 만나도록 낮춘다.
    let ridge = |[d, x]: UV| {
        let normal = facing(&hood, d - 0.013, x);
        let h = 0.010 * knee(0.90, 0.72, x.abs());
        [raise(normal, 0.003 + h), raise(facing(&hood, d - 0.042, x), 0.002)]
    };
    for p in edge.windows(2) {
        let ([a, b], [c, d]) = (ridge(p[0]), ridge(p[1]));
        m.quad(COATED, rgb(0x36393c), a, b, d, c, None, None, None);
    }
    for x in [0.12, 0.42, 0.72] {
        plate(m, STEEL, RIM, &|u, v| hood(v, u), s * x, [a - 0.10, 0.012, 0.012, 0.011], 0.006);
    }
}
/// 와이퍼의 축. 움직이는 팔은 마디에 따로 있다.
fn wiper_root(stock: &Stock, s: f64) -> (V, V) {
    facing(&hump(stock), stock.screen[0] - 0.07, s * 0.25)
}
fn wipers_base(m: &CoachMesh, stock: &Stock) {
    for s in SIDES {
        let root = wiper_root(stock, s);
        m.rod(RUBBERY, BLACK, root.0, raise(root, 0.05), 0.042, 12., 0.030, true);
    }
}
/// 쉬는 자리의 와이퍼 하나. 축이 원점이다.
fn wiper(stock: &Stock, s: f64) -> Shapes {
    let m = mesh();
    let deck = stock.deck();
    let (o, _) = wiper_root(stock, s);
    let at = |d: f64, x: f64, h: f64| minus(raise(facing(&deck, d, s * x), h), o);
    let a = stock.screen[0];
    for k in [0., 0.045] {
        let root = k * 0.52;
        m.tube(STEEL, rgb(0x6b6f73), &[at(a - 0.07 + root, 0.25, 0.075), at(a + 0.42 + k, 0.70, 0.06), at(a + 0.86 + k, 0.81, 0.055)], 0.013, 6., false);
    }
    let (h, end) = (0.049, 0.044);
    m.rod(STEEL, rgb(0x64676a), at(a + 0.86, 0.80, h), at(a + 0.86, 0.865, end), 0.016, 8., 0.016, true);
    m.tube(RUBBERY, BLACK, &span(0., 1., 6).into_iter().map(|t| at(mix(a + 0.30, a + 1.27, t), mix(0.755, 0.885, t), 0.022)).collect::<Vec<_>>(), 0.013, 6., false);
    Shapes::pack(m, mesh(), mesh())
}

// ---------------------------------------------------------------- 옆벽
impl Coach {
    /// 연결면 간 거리의 반. 이음은 24.50 / 2, 청룡은 (146.6 / 6) / 2이다.
    const fn half(self, stock: &Stock) -> f64 {
        half(stock.dragon, self.cab)
    }
    fn end(self) -> f64 {
        if self.cab { CAB_END } else { MID_END }
    }
    pub(super) fn bogies(self) -> [f64; 2] {
        if self.cab { CAB_BOGIES } else { MID_BOGIES }
    }
    /// 승강문의 가운데. 제어차는 뒤, 중간차는 앞의 끝이다.
    pub(super) fn door(self) -> f64 {
        door(self.cab)
    }
    /// 창 간격은 측면 사진 추정치로 우등실 1.06 m, 일반실 0.98 m이다.
    fn window_pitch(self) -> f64 {
        window_pitch(self.superior)
    }
    fn windows(self) -> Vec<f64> {
        let pitch = self.window_pitch();
        let first = first_window(self.cab, self.superior, self.layout.rows());
        (0..self.layout.rows()).map(|k| first + pitch * k as f64).collect()
    }
    /// 일반실 960 mm, 우등실 1060 mm. KTX매거진 2026년 3월 편의시설 안내.
    /// https://ktxmagazine.kr/wp-content/uploads/2026/02/2603.pdf#page=89
    /// 창과 좌석 열의 중심을 맞춘다. 20열인 차의 앞뒤 끝은 창 중심에서 각 190 mm 차이 난다.
    /// 뒤집은 객차의 좌석과 승객은 편성 앞을 보도록 평행이동한다.
    fn seating(self) -> (Vec<f64>, f64) {
        let windows = self.windows();
        let pitch = if self.superior { 1.06 } else { 0.96 };
        let last = windows.len() - 1;
        let center = (windows[0] + windows[last]) * 0.5;
        let first = center - pitch * last as f64 * 0.5;
        let rows = (0..=last).map(|i| first + pitch * i as f64).collect();
        let offset = if self.turned { -2. * center } else { 0. };
        (rows, offset)
    }
    /// 자리가 없는 곳(휠체어 자리)의 창.
    fn spare(self) -> Vec<f64> {
        // 중간차의 20칸 중 좌석을 걷어 낸 곳도 같은 간격으로 창이 남는다.
        let n = if self.cab { 0 } else { SALOON_WINDOWS - self.layout.rows() };
        let first = self.windows()[0];
        (1..=n).map(|k| first - self.window_pitch() * k as f64).collect()
    }
    /// 객실의 앞뒤 벽.
    pub(super) fn room(self) -> [f64; 2] {
        if self.cab { [8.46 - CAB_HALF, self.windows()[self.layout.rows() - 1] + 0.75] } else { [-MID_END + 3.35, MID_END - 0.42] }
    }
}
/// 앞머리 뒤의 대차 자리. 앞대차와 달리 허리선 바로 밑까지 둥글게 뚫려 있다.
fn hem_at(car: Coach, z: f64) -> f64 {
    let [a, b, top] = ARCH;
    let near = car.bogies().into_iter().map(|c| (z - c).abs()).fold(f64::MAX, f64::min);
    let t = clamp((near - a) / (b - a), 0., 1.);
    mix(0.33, top, js::sqrt(1. - t * t))
}
fn arches(car: Coach, steps: usize) -> Vec<f64> {
    let [a, b, _] = ARCH;
    let bend = move |k: usize| mix(a, b, js::sin(js::PI / 2. * k as f64 / steps as f64));
    car.bogies().into_iter().flat_map(|c| (0..=steps).flat_map(move |k| [c - bend(k), c + bend(k)])).collect()
}
fn wall(m: &CoachMesh, glass: &CoachMesh, stock: &Stock, car: Coach, s: f64, near: bool) {
    let at = plain(stock, s);
    let (start, end) = (if car.cab { WALL - CAB_HALF } else { -car.end() }, car.end());
    let mut low = vec![start, end];
    low.extend(arches(car, if near { 8 } else { 3 }));
    let low = sorted(low.into_iter().filter(|z| *z >= start && *z <= end).collect());
    sheet(m, PAINTED, stock.skirt, &at, &low, &|z| hem_at(car, z), &|_| SILL, if near { 4 } else { 2 }, 0.);
    // 구멍이 있는 세로 칸들
    let door = car.door();
    let mut holes: Vec<(f64, [f64; 4])> = car.windows().into_iter().chain(car.spare()).map(|z| (z, SALOON_PANE)).collect();
    holes.push((door, DOOR));
    holes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let paint = |y: f64| {
        let c = stock.paint(y);
        (shell::finish_for(stock, PAINTED, c), c)
    };
    let mut cursor = start;
    let steps = if near { 5 } else { 2 };
    let blank = |a: f64, b: f64| {
        if b - a > 1e-4 {
            cutout(m, &paint, &at, 0., &sorted(stock.breaks()), &|_| [a, b], &|_| 0., 0.);
        }
    };
    for (z, shape) in &holes {
        let half = shape[1] + 0.03;
        blank(cursor, z - half);
        let ys = sorted(stock.breaks().into_iter().chain(heights(*shape, steps)).chain([shape[0]]).filter(|y| *y >= SILL && *y <= EAVE).collect());
        if near {
            // 칸마다 나눈 높이가 달라 굽은 벽의 칸 사이로 빛이 샌다. 바로 뒤에 가는 띠를 댄다.
            for k in SIDES {
                cutout(m, &paint, &at, z + k * half, &sorted(stock.breaks()), &|_| [-0.012, 0.012], &|_| 0., -0.004);
            }
        }
        cutout(m, &paint, &at, *z, &ys, &|_| [-half, half], &|y| reach(*shape, y), 0.);
        cursor = z + half;
    }
    blank(cursor, end);
    // 지붕
    let deck = stock.deck();
    let roof = |z: f64, x: f64| {
        let p = deck(20., x);
        [s * p[0], p[1], z]
    };
    let w = stock.x(20., EAVE);
    sheet(m, PAINTED, stock.blue, &roof, &[start, end], &|_| 0.93, &|_| w, if near { 5 } else { 2 }, 0.);
    sheet(m, PAINTED, ROOFING, &roof, &[start, end], &|_| 0., &|_| 0.93, if near { 6 } else { 2 }, 0.);
    for z in car.windows().into_iter().chain(car.spare()) {
        if near {
            plate(glass, CLEAR, SMOKE, &at, z, SALOON_PANE, -0.014);
            reveal(m, RUBBERY, BLACK, &at, &outline(SALOON_PANE, z, 4.), 0.05);
            frame(m, STEEL, RIM, &at, z, [SALOON_PANE[0], SALOON_PANE[1] + 0.006, SALOON_PANE[2] + 0.006, SALOON_PANE[3]], 0.020, 0.003);
        } else {
            plate(m, MID_PANE, SMOKE, &at, z, SALOON_PANE, -0.003);
        }
    }
    if !stock.dragon {
        // 행선 표시기 아래의 흰 글자 마크(eum-005).
        let z = door - if car.cab { 2.37 } else { -2.37 };
        crate::operators::paint(m, Operator::Rail, Slot::WordOnDark, &|z, y| raise(facing(&at, z, y), 0.006), z, 1.68, -s * 0.9, 0.24);
    }
    if near {
        wall_details(m, stock, car, s, [start, end]);
    }
}
fn wall_details(m: &CoachMesh, stock: &Stock, car: Coach, s: f64, [start, end]: UV) {
    let at = plain(stock, s);
    let door = car.door();
    // 차체 끝 쪽(+1이면 문에서 +z)
    let out = if car.cab { 1. } else { -1. };
    trace(m, RUBBERY, SEAM, &at, &[[start, SILL], [end, SILL]], 0.012, 0.004);
    // 대차 자리의 테두리
    for c in car.bogies() {
        let mut path: Vec<[f64; 2]> = arches(car, 8).into_iter().filter(|z| (z - c).abs() < 1.8 && *z >= start).map(|z| [z, hem_at(car, z) + 0.008]).collect();
        path.sort_by(|a, b| a[0].total_cmp(&b[0]));
        if path.len() > 2 {
            trace(m, RUBBERY, SEAM, &at, &path, 0.014, 0.004);
        }
    }
    // 지붕의 이음 둘
    let deck = stock.deck();
    for x in [0.93, 1.16] {
        trace(m, RUBBERY, rgb(0x3b4d68), &|z, x| { let p = deck(20., x); [s * p[0], p[1], z] }, &[[start, x], [end, x]], 0.007, 0.003);
    }
    // 긴 문설주가 곧은 선이면 차체가 꺾이는 위쪽에서 고무와 은색 테가 외판 속으로 들어간다.
    let jamb = door_path(stock, DOOR, door);
    trace(m, RUBBERY, BLACK, &at, &jamb, 0.034, 0.003);
    reveal(m, RUBBERY, GREASE, &at, &jamb, 0.075);
    let surround = [DOOR[0], DOOR[1] + 0.030, DOOR[2] + 0.030, DOOR[3] + 0.02];
    trace(m, STEEL, RIM, &at, &door_path(stock, surround, door), 0.014, 0.004);
    // 문 여닫는 단추
    let z = door + out * 0.735;
    shell::entry_trim(m, &at, s, car, z);
    plate(m, RUBBERY, BLACK, &at, z, [1.94, 0.050, 0.17, 0.012], 0.004);
    for (y, c) in [(2.055, rgb(0x5bbf72)), (1.975, rgb(0xd0573a))] {
        plate(m, STEEL, SILVER, &at, z, [y, 0.027, 0.027, 0.026], 0.008);
        plate(m, finish(0.3, 0., 1.4, 4.), c, &at, z, [y, 0.016, 0.016, 0.015], 0.011);
    }
    // 단추 아래의 매입 손잡이와 금속 턱
    plate(m, STEEL, SILVER, &at, z, [1.859, 0.031, 0.056, 0.008], 0.008);
    plate(m, RUBBERY, BLACK, &at, z, [1.862, 0.022, 0.038, 0.006], 0.010);
    trace(m, STEEL, FRAMES, &at, &[[z - 0.026, 1.871], [z + 0.026, 1.871]], 0.014, 0.013);
    // 행선 표시기의 틀
    let z = door - out * 1.92;
    plate(m, GLOSS, BLACK, &at, z, [2.40, 0.255, 0.130, 0.012], 0.003);
    frame(m, STEEL, RIM, &at, z, [2.40, 0.250, 0.125, 0.012], 0.018, 0.006);
    // 치마의 점검 뚜껑, 통풍 살, 들어올리는 자리
    let [a, b] = car.bogies();
    let (p, q) = (a + 1.85, b - 1.85);
    let n = js::floor((q - p) / 1.9) as usize;
    for k in 0..=n {
        let z = mix(p, q, k as f64 / n as f64);
        trace(m, RUBBERY, SEAM, &at, &[[z, 0.36], [z, SILL]], 0.009, 0.004);
        if k < n && k % 2 == 0 && (k > 0 || !car.cab) {
            let c = z + (q - p) / n as f64 / 2.;
            for i in 0..7 {
                let y = 0.52 + 0.055 * i as f64;
                trace(m, RUBBERY, rgb(0x26324a), &at, &[[c - 0.30, y], [c + 0.30, y]], 0.022, 0.003);
                shell::louvre(m, &at, c, y);
            }
        }
        if k < n {
            for t in [0.18, 0.82] {
                plate(m, COATED, rgb(0x5f7596), &at, mix(z, z + (q - p) / n as f64, t), [0.90, 0.030, 0.040, 0.02], 0.003);
            }
        }
    }
    for z in [a, b] {
        for k in SIDES {
            plate(m, RUBBERY, rgb(0x26324a), &at, z + k * 0.13, [1.055, 0.045, 0.007, 0.003], 0.003);
        }
    }
}
/// 고무와 판의 두께를 따라가며, 옆벽의 단면이 바뀌는 높이에서 반드시 꺾는다.
fn door_path(stock: &Stock, shape: [f64; 4], z: f64) -> Vec<UV> {
    let path = dense(&outline(shape, z, 6.), 0.14);
    let line = shape[2] - shape[3];
    let breaks = stock.breaks();
    let mut edges = vec![path[0]];
    for pair in path.windows(2) {
        let [[x, a], [_, b]] = [pair[0], pair[1]];
        if (a - shape[0]).abs() <= line + 1e-8 && (b - shape[0]).abs() <= line + 1e-8 {
            let mut cuts = sorted(breaks.iter().copied().filter(|y| *y > a.min(b) + 1e-6 && *y < a.max(b) - 1e-6).collect());
            if a > b {
                cuts.reverse();
            }
            edges.extend(cuts.into_iter().map(|y| [x, y]));
        }
        edges.push(pair[1]);
    }
    edges
}
/// 문짝 하나. 가운데가 z=0이고 객실 쪽(+z)으로 열린다. `reverse`면 x축으로 반 바퀴 돌린 마디에 단다.
fn leaf(stock: &Stock, s: f64, reverse: bool, near: bool) -> Shapes {
    let (m, glass) = (mesh(), mesh());
    let skin = plain(stock, s);
    let at = |z: f64, y: f64| {
        let p = skin(z, y);
        if reverse { [p[0], 4. - p[1], -p[2]] } else { p }
    };
    // 돌린 좌표에서는 안팎을 가르는 축이 달라 법선을 본디 면에서 구한다.
    let flip = |p: V| if reverse { [p[0], -p[1], -p[2]] } else { p };
    let shape = [DOOR[0], DOOR[1] - 0.012, DOOR[2] - 0.012, DOOR[3]];
    let steps = if near { 5 } else { 2 };
    let ys = sorted(stock.breaks().into_iter().chain(heights(shape, steps)).chain(heights(DOOR_WINDOW, if near { 8 } else { 3 })).filter(|y| (*y - shape[0]).abs() <= shape[2] + 1e-9).collect());
    let slab = |mesh: &CoachMesh, f: Finish, paint: &dyn Fn(f64) -> f64, outer: [f64; 4], hole: Option<[f64; 4]>, lift: f64, ys: &[f64]| {
        for k in ys.windows(2) {
            let (a, b) = (k[0], k[1]);
            let e = (b - a) * 1e-3;
            let (oa, ob) = (reach(outer, a + e), reach(outer, b - e));
            let (ha, hb) = hole.map_or((0., 0.), |h| (reach(h, a + e), reach(h, b - e)));
            let c = paint((a + b) / 2.);
            let f = shell::finish_for(stock, f, c);
            let spot = |z: f64, y: f64| {
                let (_, n) = facing(&skin, z, y);
                let n = flip(n);
                (raise((at(z, y), n), lift), n)
            };
            let put = |z: [f64; 4]| {
                let q = [spot(z[0], a), spot(z[1], a), spot(z[2], b), spot(z[3], b)];
                patch4(mesh, f, c, q.map(|k| k.0), q.map(|k| k.1));
            };
            if ha < 1e-6 && hb < 1e-6 {
                put([-oa, oa, ob, -ob]);
            } else {
                put([-oa, -ha, -hb, -ob]);
                put([ha, oa, ob, hb]);
            }
        }
    };
    slab(&m, PAINTED, &|y| stock.paint(y), shape, Some(DOOR_WINDOW), 0.004, &ys);
    let oval = sorted(heights(DOOR_WINDOW, if near { 8 } else { 3 }));
    if near {
        slab(&glass, CLEAR, &|_| SMOKE, DOOR_WINDOW, None, -0.008, &oval);
        slab(&m, indoor(0.40), &|_| IVORY, shape, Some(DOOR_WINDOW), -0.045, &ys);
        let ring = |shape: [f64; 4], a: f64, b: f64, f: Finish, c: f64| {
            let p: Vec<V> = door_path(stock, shape, 0.).iter().map(|[z, y]| at(*z, *y)).collect();
            for k in p.windows(2) {
                let push = |p: V, h: f64| [p[0] + s * h, p[1], p[2]];
                m.quad(f, c, push(k[0], a), push(k[1], a), push(k[1], b), push(k[0], b), None, None, None);
            }
        };
        ring(shape, 0.004, -0.045, RUBBERY, BLACK);
        // 반지름도 폭만큼 줄이면 안팎의 직선 길이와 모서리 중심이 일치한다.
        let inner = [shape[0], shape[1] - 0.026, shape[2] - 0.026, shape[3] - 0.026];
        let (a, b) = (door_path(stock, shape, 0.), door_path(stock, inner, 0.));
        debug_assert_eq!(a.len(), b.len());
        let lift = |[z, y]: UV| {
            let p = at(z, y);
            [p[0] + s * 0.0075, p[1], p[2]]
        };
        for (p, q) in a.windows(2).zip(b.windows(2)) {
            m.quad(RUBBERY, BLACK, lift(p[0]), lift(p[1]), lift(q[1]), lift(q[0]), None, None, None);
        }
        // 타원 창 밑의 양쪽: 연결막 쪽에 매입 손잡이, 객실 쪽에 열쇠
        let out = if reverse { 1. } else { -1. };
        let push = |p: V, h: f64| [p[0] + s * h, p[1], p[2]];
        let key = at(-out * shell::lock_offset(stock), 1.80);
        m.rod(STEEL, SILVER, push(key, 0.002), push(key, 0.010), 0.021, 16., 0.020, true);
        m.rod(RUBBERY, BLACK, push(key, 0.009), push(key, 0.0115), 0.007, 8., 0.007, true);
        let grip = at(out * 0.435, 1.83);
        m.box_(RUBBERY, BLACK, push(grip, 0.004), [0.006, 0.142, 0.038]);
        m.box_(PAINTED, tint(stock.blue, 0.8), push(grip, 0.006), [0.006, 0.122, 0.020]);
        ring(DOOR_WINDOW, 0.008, -0.045, RUBBERY, BLACK);
        let rim: Vec<V> = outline(DOOR_WINDOW, 0., 8.).iter().map(|[z, y]| { let p = at(*z, *y); [p[0] + s * 0.006, p[1], p[2]] }).collect();
        m.tube(STEEL, RIM, &rim, 0.010, 5., false);
    } else {
        slab(&m, MID_DOOR_PANE, &|_| SMOKE, DOOR_WINDOW, None, 0., &oval);
    }
    Shapes::pack(m, glass, mesh())
}
/// 문이 열리면 나오는 두 단의 발판. 다 나온 모양이고, 닫히면 `STOW`만큼 들어간다.
const STOW: f64 = 0.34;
fn step(stock: &Stock, s: f64) -> Shapes {
    let m = mesh();
    for (y, reach, long) in [(0.955, 0.16, 1.06), (0.665, 0.35, 1.10)] {
        let a = stock.x(20., y) - 0.02;
        m.box_(STEEL, rgb(0x9aa0a4), [s * (a + reach / 2.), y, 0.], [reach, 0.030, long]);
        m.box_(STEEL, SILVER, [s * (a + reach - 0.008), y - 0.014, 0.], [0.019, 0.024, long]);
        for end in SIDES {
            m.box_(IRON, FRAMES, [s * (a + reach * 0.28), y - 0.036, end * (long * 0.5 - 0.12)], [reach + 0.08, 0.043, 0.055]);
        }
        // 노랑과 검정의 빗금
        let top = y + 0.0165;
        let (lo, hi) = (a + reach * if reach > 0.2 { 0.50 } else { 0.1 }, a + reach);
        let slant = |c: f64, y: f64, z: [f64; 4]| {
            let mut rim = [[s * lo, y, z[0]], [s * hi, y, z[1]], [s * hi, y, z[2]], [s * lo, y, z[3]]];
            if stock.dragon && s > 0. {
                rim.reverse();
            }
            let [p, q, r, t] = rim;
            m.quad(COATED, c, p, q, r, t, None, None, None);
        };
        if stock.dragon && reach > 0.2 {
            shell::tread(&m, s, a, y, long);
        }
        slant(BLACK, top, [-long / 2., -long / 2., long / 2., long / 2.]);
        for k in 0..9 {
            let (w, c) = (long / 9., long * (k as f64 / 9. - 0.5));
            // 위와 아래의 빗금은 서로 반대로 기운다.
            let z = if reach > 0.2 { [c + w * 0.45, c, c + w * 0.5, c + w * 0.95] } else { [c, c + w * 0.45, c + w * 0.95, c + w * 0.5] };
            slant(rgb(0xe8a727), top + 0.001, z);
        }
    }
    Shapes::pack(m, mesh(), mesh())
}

// ---------------------------------------------------------------- 연결부, 지붕, 바닥
fn hoop(stock: &Stock, z: f64, k: f64) -> Vec<V> {
    let mut half: Vec<UV> = [0.62, 0.8, 1.2, 1.8, 2.4, 2.9, 3.18, 3.45, 3.68, 3.82, 3.92, 3.98].iter().map(|y| [stock.x(20., *y), *y]).collect();
    half.push([0., TOP]);
    let right = half.iter().map(|p| [p[0] * k, mix(2.2, p[1], k), z]);
    let left = half.iter().rev().skip(1).map(|p| [-p[0] * k, mix(2.2, p[1], k), z]);
    right.chain(left).collect()
}
fn gangway(m: &CoachMesh, stock: &Stock, car: Coach, d: f64, near: bool) {
    let (a, b) = (d * car.end(), d * car.half(stock));
    // 청룡 반대쪽 주름막도 바깥을 향한다. 바닥 쪽까지 통으로 접고 둘레의 금속 테도 닫는다.
    let section = |z: f64, k: f64| {
        let mut points = hoop(stock, z, k);
        if stock.dragon && d < 0. {
            points.reverse();
        }
        points
    };
    let ring: Vec<UV> = section(a, 0.995).iter().map(|p| [p[0], p[1]]).collect();
    m.fill(COATED, rgb(0x2c2f33), &flat_at(a), &ring);
    // 차체와 같은 높이의 바깥 주름막
    let n = if near { 6 } else { 2 };
    let (hill, dale) = (rgb(0x85817a), rgb(0x353330));
    for k in 0..n {
        let z = |t: f64| mix(a, b, (k as f64 + t) / n as f64);
        let [p, q, r, t] = [(0., 0.945), (0.22, 0.985), (0.72, 0.985), (1., 0.945)].map(|(t, w)| section(z(t), w));
        m.loft(RUBBERY, dale, &p, &q, stock.dragon);
        m.loft(RUBBERY, hill, &q, &r, stock.dragon);
        m.loft(RUBBERY, dale, &r, &t, stock.dragon);
    }
    if near {
        // 바깥 주름의 앞뒤를 잡아 주는 금속 테. 마주 보는 반쪽은 이웃 차의 연결면에서 만난다.
        for (z, width) in [(a, 0.019), (b - d * 0.014, 0.014)] {
            let (start, end) = (section(z, 0.991), section(z + d * width, 0.991));
            m.loft(STEEL, FRAMES, &start, &end, stock.dragon);
            m.loft(RUBBERY, dale, &end, &section(z + d * width, 0.942), stock.dragon);
        }
        for s in SIDES {
            for y in [0.86, 1.68, 2.58, 3.08] {
                let x = s * (stock.x(20., y) * 0.992);
                m.box_(STEEL, SILVER, [x, y, a + d * 0.012], [0.016, 0.045, 0.032]);
            }
        }
    }
    // 연결 통로의 바닥과 문
    m.box_(RUBBERY, rgb(0x1a1b1d), [0., 2.3, (a + b) / 2.], [1.5, 2.3, (b - a).abs()]);
    m.box_(IRON, GREASE, [0., 0.88, (a + b) / 2.], [0.30, 0.26, (b - a).abs()]);
}
/// 지붕의 낮고 긴 덮개.
fn shroud(m: &CoachMesh, z: [f64; 2], w: f64, h: f64, near: bool) {
    let y = TOP - 0.05;
    let loop_ = |inset: f64, h: f64, z0: f64, z1: f64| -> Vec<V> {
        let w = w - inset;
        vec![[-w, y + h, z0], [w, y + h, z0], [w, y + h, z1], [-w, y + h, z1]]
    };
    let c = rgb(0x24282d);
    let [a, b] = z;
    let (p, q) = (loop_(0., 0., a, b), loop_(0.10, h, a + 0.34, b - 0.34));
    m.loft(COATED, c, &q, &p, true);
    m.quad(COATED, c, q[3], q[2], q[1], q[0], None, None, None);
    if !near {
        return;
    }
    let n = js::floor((b - a - 0.9) / 0.5) as usize;
    for k in 0..=n {
        let z = mix(a + 0.55, b - 0.55, k as f64 / js::max(1., n as f64));
        for s in SIDES {
            // 환기구마다 상자 다섯 개 대신 접어 올린 날을 넣어 틈으로 어두운 안쪽이 보인다.
            let slot = |u: f64, v: f64| [s * w * 0.42 + u * w, y + h + 0.004, z + v];
            m.sheet(IRON, BLACK, &slot, -0.275, 0.15, 0.275, -0.15, None);
            for i in 0..5 {
                let blade = |u: f64, v: f64| {
                    let [x, y, z] = slot(u, -0.12 + 0.06 * i as f64 + 0.020 * v);
                    [x, y + 0.015 * (1. - v.abs()), z]
                };
                m.sheet(COATED, FRAMES, &blade, -0.265, 0., 0.265, -1., None);
                m.sheet(COATED, GREASE, &blade, -0.265, 1., 0.265, 0., None);
            }
            // 옆 빗면의 흡입구
            for i in 0..4 {
                let side = |u: f64, v: f64| [s * (w - 0.10 * v + 0.002), y + v * h, z + u];
                let v = 0.48 + i as f64 * 0.105;
                m.sheet(COATED, BLACK, &side, -0.18, v, 0.18, v + 0.064, None);
            }
        }
    }
}
fn insulator(m: &CoachMesh, [x, y, z]: V, h: f64) {
    let red = rgb(0x6a3527);
    let n = 5;
    m.rod(COATED, tint(red, 0.74), [x, y, z], [x, y + h * 0.94, z], 0.033, 8., 0.033, false);
    for k in 0..n {
        let a = y + h * k as f64 / n as f64;
        m.rod(COATED, red, [x, a, z], [x, a + h * 0.55 / n as f64, z], 0.078, 12., 0.045, true);
    }
    m.rod(STEEL, SILVER, [x, y + h * 0.92, z], [x, y + h, z], 0.035, 10., 0.035, true);
}
fn roof(m: &CoachMesh, stock: &Stock, car: Coach, near: bool) {
    let end = car.end();
    if car.cab {
        let c = stock.crew - CAB_HALF;
        shroud(m, [c - 1.18, c + 0.72], 0.86, 0.15, near);
        shroud(m, [end - 4.4, end - 0.6], 0.92, 0.17, near);
        if near {
            for z in [c + 1.55, c + 2.75] {
                m.rod(COATED, SILVER, [0., TOP - 0.01, z], [0., TOP + 0.10, z], 0.13, 14., 0.075, true);
                m.rod(COATED, rgb(0x5b6470), [0., TOP + 0.10, z], [0., TOP + 0.17, z], 0.075, 12., 0.02, true);
            }
        }
    } else if car.collector {
        shroud(m, [-3.9, -0.4], 0.92, 0.17, near);
        shroud(m, [end - 4.4, end - 0.6], 0.92, 0.17, near);
        // 낮춘 바닥 위의 바탕틀과 애자, 차단기, 이웃 차로 가는 고압선
        m.box_(COATED, rgb(0x33383e), [0., TOP + 0.005, COLLECTOR], [1.75, 0.03, 3.3]);
        // 청룡은 뒤쪽 가로대와 그 애자를 함께 옮겨 접힌 관절에 닿지 않도록 한다.
        let crossbar = |side: f64| COLLECTOR + side * if stock.dragon && side < 0. { 0.77 } else { 0.72 };
        for x in SIDES {
            for z in SIDES {
                insulator(m, [x * 0.46, TOP + 0.02, crossbar(z)], 0.19);
            }
            m.rod(STEEL, FRAMES, [x * 0.46, TOP + 0.23, COLLECTOR - 0.90], [x * 0.46, TOP + 0.23, COLLECTOR + 0.90], 0.028, 8., 0.028, true);
            m.rod(STEEL, FRAMES, [-0.46, TOP + 0.23, crossbar(x)], [0.46, TOP + 0.23, crossbar(x)], 0.028, 8., 0.028, true);
            m.box_(IRON, GREASE, [x * 0.205, TOP + 0.245, COLLECTOR + 0.665], [0.076, 0.088, 0.165]);
        }
        if near {
            m.housing(COATED, rgb(0x8e9399), [0.42, TOP + 0.13, COLLECTOR + 2.1], [0.36, 0.22, 0.62], 0.06, 'z', 3.);
            insulator(m, [-0.30, TOP, COLLECTOR + 2.0], 0.26);
            insulator(m, [-0.30, TOP, COLLECTOR + 2.7], 0.26);
            let wire = [[-0.46, TOP + 0.24, COLLECTOR + 0.9], [-0.36, TOP + 0.30, COLLECTOR + 1.5], [-0.30, TOP + 0.27, COLLECTOR + 2.0], [-0.30, TOP + 0.27, COLLECTOR + 2.7], [-0.30, TOP + 0.12, COLLECTOR + 3.3]];
            m.tube(STEEL, rgb(0x9a6b43), &wire, 0.013, 6., false);
        }
    } else {
        shroud(m, [-end + 0.6, -end + 4.4], 0.92, 0.17, near);
        shroud(m, [end - 4.4, end - 0.6], 0.92, 0.17, near);
    }
    if near && !car.cab {
        // 차 사이를 잇는 고압선
        let e = car.half(stock);
        m.tube(RUBBERY, rgb(0x5d2c22), &[[-0.72, TOP - 0.03, -e + 1.0], [-0.72, TOP + 0.05, 0.], [-0.72, TOP - 0.03, e - 1.0]], 0.020, 6., false);
    }
}
/// 외팔 집전장치의 세 마디. 전차선은 4.6 m다(scene/catenary.rs와 같은 값).
struct Collector {
    lower: Shapes,
    upper: Shapes,
    head: Shapes,
}
fn collector(stock: &Stock) -> Collector {
    let parts = [mesh(), mesh(), mesh()];
    let [a, b, h] = &parts;
    let grey = rgb(0x83888b);
    let heel = if stock.dragon { 0.025 } else { 0.12 };
    a.rod(STEEL, grey, [0., 0., heel], [0., 0., -ARMS[0]], 0.050, 10., 0.038, true);
    a.rod(STEEL, grey, [0.11, -0.05, 0.0], [0.03, -0.045, -ARMS[0] + 0.1], 0.016, 7., 0.016, true);
    a.rod(STEEL, FRAMES, [-0.24, 0., 0.], [0.24, 0., 0.], 0.045, 10., 0.045, true);
    a.rod(STEEL, FRAMES, [-0.092, 0., -ARMS[0]], [0.092, 0., -ARMS[0]], 0.048, 10., 0.048, true);
    for s in SIDES {
        let root = if stock.dragon { 0.067 } else { 0.05 };
        b.rod(STEEL, grey, [s * root, 0., 0.], [s * 0.24, 0., ARMS[1]], 0.024, 8., 0.018, true);
    }
    if stock.dragon {
        // 접었을 때 가운데 아래팔을 가로지르지 않게 횡보 두 개의 가운데를 들어 올린다.
        shell::bridge(b, 0.70, 0.17, 0.014, 7.);
        shell::bridge(b, ARMS[1], 0.34, 0.017, 8.);
    } else {
        b.rod(STEEL, grey, [-0.17, 0., 0.7], [0.17, 0., 0.7], 0.014, 7., 0.014, true);
        b.rod(STEEL, grey, [-0.34, 0., ARMS[1]], [0.34, 0., ARMS[1]], 0.017, 8., 0.017, true);
    }
    // 습판 둘과 휜 뿔
    for s in SIDES {
        let q = |x: f64, y: f64| [x, y + 0.075, s * 0.19];
        h.rod(STEEL, rgb(0x2b2a29), q(-0.52, 0.), q(0.52, 0.), 0.018, 8., 0.018, true);
        if stock.dragon {
            // 습판 밑 받침. 위쪽 모서리까지 60 mm로 전차선에 닿는 봉의 윗면 높이는 바뀌지 않는다.
            h.box_(STEEL, FRAMES, q(0., -0.026), [1.04, 0.022, 0.044]);
        }
        for e in SIDES {
            h.tube(STEEL, rgb(0x8b8984), &[q(e * 0.52, 0.), q(e * 0.68, -0.017), q(e * 0.79, -0.08), q(e * 0.84, -0.18)], 0.015, 7., false);
        }
        h.rod(STEEL, grey, [s * 0.32, 0., -0.19], [s * 0.32, 0., 0.19], 0.013, 6., 0.013, true);
        for e in SIDES {
            h.rod(STEEL, grey, [e * 0.32, 0., s * 0.19], [e * 0.32, 0.07, s * 0.19], 0.012, 6., 0.012, true);
        }
    }
    let [a, b, h] = parts.map(|m| Shapes::pack(m, mesh(), mesh()));
    Collector { lower: a, upper: b, head: h }
}
fn coil(m: &CoachMesh, [x, y, z]: V, r: f64, h: f64) {
    let n = 40;
    let at = |i: usize| {
        let t = i as f64 / n as f64;
        let a = TAU * 4.5 * t;
        [x + r * js::cos(a), y + h * t, z + r * js::sin(a)]
    };
    m.tube(IRON, rgb(0x2a2c2e), &(0..=n).map(at).collect::<Vec<_>>(), 0.019, 5., false);
}
fn damper(m: &CoachMesh, a: V, b: V, r: f64) {
    let c = along(a, b, 0.6);
    m.rod(STEEL, rgb(0x9fa4a6), a, c, r, 12., r, true);
    m.rod(STEEL, rgb(0xd0d0cc), c, b, r * 0.6, 10., r * 0.6, true);
    for p in [a, b] {
        m.rod(RUBBERY, GREASE, [p[0] - 0.045, p[1], p[2]], [p[0] + 0.045, p[1], p[2]], r * 1.25, 10., r * 1.25, true);
    }
}
/// 볼스터 없는 대차의 틀. 가운데가 원점이다.
fn truck() -> Shapes {
    let m = mesh();
    for s in SIDES {
        // 가운데가 낮은 옆틀
        let run = [[-1.62, 0.60], [-1.25, 0.72], [-0.85, 0.73], [-0.5, 0.56], [0.5, 0.56], [0.85, 0.73], [1.25, 0.72], [1.62, 0.60]];
        for k in run.windows(2) {
            let [[a, p], [b, q]] = [k[0], k[1]];
            let ring = |x: f64| [[x, p + 0.085, a], [x, p - 0.085, a], [x, q - 0.085, b], [x, q + 0.085, b]];
            let (l, r) = (ring(s * 0.90), ring(s * 1.10));
            m.loft(IRON, FRAMES, &l, &r, true);
            for f in [l, r] {
                m.quad(IRON, FRAMES, f[0], f[1], f[2], f[3], None, None, None);
            }
        }
        // 공기 스프링과 보조 공기통
        m.rod(IRON, rgb(0x55595b), [s * 1.0, 0.62, 0.], [s * 1.0, 0.72, 0.], 0.24, 20., 0.27, true);
        m.rod(RUBBERY, rgb(0x232527), [s * 0.98, 0.70, 0.], [s * 0.98, 0.77, 0.], 0.30, 22., 0.31, true);
        for [y, r, q] in [[0.77, 0.32, 0.345], [0.80, 0.345, 0.345], [0.93, 0.345, 0.32]] {
            m.rod(COATED, rgb(0x9a9d99), [s * 0.98, y, -0.1], [s * 0.98, y + if y < 0.79 { 0.03 } else if y < 0.9 { 0.13 } else { 0.03 }, -0.1], r, 24., q, true);
        }
        for d in SIDES {
            let z = d * AXLES / 2.;
            // 축상, 그 위의 코일 스프링, 틀에 잇는 팔, 상하 댐퍼
            m.housing(IRON, rgb(0x5f6466), [s * 1.0, WHEEL, z], [0.24, 0.30, 0.34], 0.08, 'x', 3.);
            m.rod(IRON, rgb(0x6b7072), [s * 1.12, WHEEL, z], [s * 1.18, WHEEL, z], 0.115, 16., 0.10, true);
            for k in 0..6 {
                let a = TAU * k as f64 / 6.;
                let p = [s * 1.18, WHEEL + 0.075 * js::cos(a), z + 0.075 * js::sin(a)];
                m.rod(STEEL, SILVER, p, [s * 1.194, p[1], p[2]], 0.012, 6., 0.012, true);
            }
            coil(&m, [s * 1.0, WHEEL + 0.15, z], 0.105, 0.20);
            m.rod(IRON, FRAMES, [s * 1.0, WHEEL + 0.35, z], [s * 1.0, WHEEL + 0.42, z], 0.145, 14., 0.13, true);
            m.rod(IRON, FRAMES, [s * 1.0, WHEEL - 0.02, z - d * 0.15], [s * 1.0, 0.50, z - d * 0.60], 0.055, 8., 0.07, true);
            damper(&m, [s * 1.17, WHEEL + 0.06, z + d * 0.19], [s * 1.17, WHEEL + 0.52, z + d * 0.22], 0.036);
            // 바퀴 제동 자와 실린더
            for x in [0.62, 0.88] {
                m.housing(IRON, rgb(0x4e4741), [s * x, WHEEL + 0.12, z - d * 0.34], [0.05, 0.26, 0.15], 0.03, 'x', 2.);
            }
            m.housing(IRON, FRAMES, [s * 0.75, WHEEL + 0.20, z - d * 0.52], [0.30, 0.20, 0.22], 0.05, 'x', 2.);
            // 공기 호스
            let hose = [[s * 1.05, 0.78, d * 0.50], [s * 1.15, 0.62, d * 0.66], [s * 1.13, 0.55, d * 0.86], [s * 1.02, 0.66, d * 1.0]];
            m.tube(RUBBERY, BLACK, &hose, 0.015, 5., false);
        }
        // 차체와 잇는 긴 사행 댐퍼
        damper(&m, [s * 1.27, 0.54, -0.40], [s * 1.27, 0.55, 0.72], 0.062);
        m.box_(COATED, rgb(0xb8322a), [s * 1.30, 0.546, 0.16], [0.070, 0.05, 0.05]);
        m.box_(IRON, FRAMES, [s * 1.18, 0.57, -0.44], [0.20, 0.17, 0.10]);
        for z in [-0.44, 0.76] {
            m.rod(IRON, GREASE, [s * 1.24, 0.55, z], [s * 1.33, 0.55, z], 0.068, 10., 0.068, true);
            m.rod(STEEL, SILVER, [s * 1.328, 0.55, z], [s * 1.345, 0.55, z], 0.036, 6., 0.036, true);
        }
        // 차체에서 내려온 세모 받침
        let k = |y: f64, w: f64| [[s * 1.16, y, 0.76 - w], [s * 1.30, y, 0.76 - w], [s * 1.30, y, 0.76 + w], [s * 1.16, y, 0.76 + w]];
        m.loft(IRON, rgb(0x858886), &k(1.02, 0.17), &k(0.50, 0.055), true);
        m.rod(IRON, GREASE, [s * 1.29, 0.88, 0.76], [s * 1.315, 0.88, 0.76], 0.045, 12., 0.045, true);
        // 차체의 배선 상자와 관
        m.housing(COATED, rgb(0x8b8e8b), [s * 1.18, 0.90, 1.24], [0.20, 0.15, 0.24], 0.03, 'x', 2.);
        m.tube(RUBBERY, BLACK, &[[s * 1.24, 0.86, -0.62], [s * 1.28, 0.70, -0.70], [s * 1.20, 0.58, -0.80], [s * 1.12, 0.62, -0.98]], 0.018, 6., false);
    }
    for z in [-0.20, 0.20] {
        m.rod(IRON, FRAMES, [-0.95, 0.56, z], [0.95, 0.56, z], 0.08, 10., 0.08, true);
    }
    Shapes::pack(m, mesh(), mesh())
}
/// 제어차의 대차에는 전동기와 감속기가 없다. 축과 별도로 대차의 회전만 따른다.
fn traction_motors() -> Shapes {
    let m = mesh();
    for d in SIDES {
        m.housing(IRON, rgb(0x505557), [-d * 0.18, 0.52, d * 0.72], [0.66, 0.44, 0.48], 0.12, 'x', 3.);
        m.housing(IRON, rgb(0x5a5f61), [d * 0.36, 0.46, d * 1.08], [0.20, 0.50, 0.56], 0.12, 'x', 3.);
    }
    Shapes::pack(m, mesh(), mesh())
}
/// 윤축 하나. 축이 원점이라 그대로 돌린다.
fn wheelset() -> Shapes {
    let m = mesh();
    let tread = rgb(0x9a9893);
    m.rod(STEEL, FRAMES, [-0.98, 0., 0.], [0.98, 0., 0.], 0.085, 12., 0.085, true);
    for s in SIDES {
        m.rod(STEEL, tread, [s * 0.685, 0., 0.], [s * 0.812, 0., 0.], WHEEL, 32., WHEEL, true);
        m.rod(STEEL, tread, [s * 0.655, 0., 0.], [s * 0.687, 0., 0.], WHEEL + 0.028, 32., WHEEL + 0.028, true);
        m.rod(IRON, rgb(0x57483c), [s * 0.812, 0., 0.], [s * 0.820, 0., 0.], WHEEL - 0.045, 28., WHEEL - 0.06, true);
        // 바퀴 옆 제동 원판의 볼트. 돌 때 보인다.
        m.rod(STEEL, rgb(0x8b8a86), [s * 0.820, 0., 0.], [s * 0.832, 0., 0.], 0.34, 24., 0.34, true);
        for k in 0..12 {
            let a = TAU * k as f64 / 12.;
            let p = [s * 0.832, 0.20 * js::cos(a), 0.20 * js::sin(a)];
            m.rod(IRON, GREASE, p, [s * 0.842, p[1], p[2]], 0.014, 6., 0.014, true);
        }
    }
    Shapes::pack(m, mesh(), mesh())
}
fn underside(m: &CoachMesh, car: Coach, near: bool) {
    let [a, b] = car.bogies();
    m.box_(IRON, rgb(0x25282b), [0., 0.70, (a + b) / 2.], [2.66, 0.62, b - a - 3.5]);
    let start = if car.cab { a + 1.75 } else { -car.end() };
    for (p, q) in [(start, a - 1.75), (b + 1.75, car.end())] {
        if q > p {
            m.box_(IRON, rgb(0x25282b), [0., 0.72, (p + q) / 2.], [2.62, 0.56, q - p]);
        }
    }
    // 대차 위의 바닥
    for z in [a, b] {
        m.box_(IRON, rgb(0x34383b), [0., 1.06, z], [2.9, 0.06, 3.6]);
        if near {
            for x in [-0.55, 0.55] {
                m.rod(IRON, rgb(0x4b5052), [x, 0.98, z - 1.7], [x, 0.98, z + 1.7], 0.035, 8., 0.035, true);
            }
        } else {
            m.box_(IRON, FRAMES, [0., 0.60, z], [2.1, 0.26, 3.0]);
            for d in SIDES {
                for s in SIDES {
                    m.rod(STEEL, rgb(0x807f7b), [s * 0.68, WHEEL, z + d * AXLES / 2.], [s * 0.82, WHEEL, z + d * AXLES / 2.], WHEEL, 14., WHEEL, true);
                    m.box_(IRON, rgb(0x55595b), [s * 1.06, 0.55, z + d * AXLES / 2.], [0.2, 0.36, 0.34]);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- 객실
impl Stock {
    fn decor(&self, superior: bool) -> Decor {
        if self.dragon { Decor::Dragon(superior) } else { Decor::Eum(superior) }
    }
}
/// 머리 옆 날개의 높이와, 그 높이에서 단면의 크기.
const WING: [UV; 5] = [[0.86, 0.05], [0.95, 0.80], [1.05, 1.], [1.15, 0.90], [1.20, 0.05]];
/// 날개 단면의 가운데 x, z와 두 반지름.
fn wing_at(wide: f64, y: f64, k: f64) -> [f64; 4] {
    [wide * 0.80, 0.275 + (y - 1.) * 0.2, 0.040 * k, 0.080 * k]
}
/// 앞(-z)을 보는 의자 하나. 바닥 가운데가 원점이다. 여러 자리에 함께 쓴다.
fn chair(stock: &Stock, superior: bool) -> Shapes {
    let (m, weave) = (mesh(), mesh());
    let (cloth, shell) = (stock.cloth[superior as usize], stock.shell);
    let wide = if superior { 0.255 } else { 0.228 };
    let lit = indoor(0.46);
    let fabric = stock.decor(superior).material(FinishSkin::Cloth, lit);
    // 높이, 가운데의 z, 반너비, 반두께
    let back: [[f64; 4]; 9] = [
        [0.36, 0.20, 0.44, 0.045], [0.46, 0.23, 0.47, 0.060], [0.60, 0.265, 0.485, 0.062], [0.78, 0.305, 0.485, 0.058], [0.94, 0.345, 0.475, 0.060], [1.06, 0.375, 0.465, 0.066], [1.15, 0.395, 0.45, 0.060],
        [1.21, 0.405, 0.42, 0.045], [1.235, 0.408, 0.34, 0.015],
    ];
    let row = |[y, z, w, t]: [f64; 4], from: f64, to: f64, n: usize, grow: f64| -> Vec<V> {
        // 단면: 옆이 조금 앞으로 감싼 납작한 타원
        span(from, to, n).into_iter().map(|a| {
            let (c, s) = (js::cos(a), js::sin(a));
            let x = w * wide * 2. * js::sign(c) * js::pow(c.abs(), 0.45);
            let wing = -0.045 * js::pow((x / (w * wide * 2.)).abs(), 3.);
            [x, y, z + wing - (t + grow) * s]
        }).collect()
    };
    let cushion: Vec<Vec<V>> = back.iter().map(|k| row(*k, 0., js::PI, 8, 0.)).collect();
    super::parts::skin(&m, fabric, cloth, &cushion, |p| [0., p[1] - 0.04, 0.5]);
    // 천의 무늬: 등받이 앞과 방석 위에 겹친 그림
    let art = FABRIC[superior as usize];
    let print = |q: [V; 4], [u0, u1]: UV, [t0, t1]: UV| {
        let at = |u: f64, t: f64| [art[0] + u * art[2], 1. - art[1] - t * art[3]];
        weave.quad(finish(0.85, 0., 0., 0.), WHITE, q[0], q[1], q[2], q[3], Some(&[at(u0, t0), at(u1, t0), at(u1, t1), at(u0, t1)]), None, None);
    };
    // 일반실의 흰 덮개는 천에 바짝 붙으므로, 그 밑에는 무늬를 깔지 않는다.
    let low: [f64; 4] = std::array::from_fn(|i| mix(back[3][i], back[4][i], 0.62));
    let tall: Vec<[f64; 4]> = if superior { back[1..=6].iter().rev().copied().collect() } else { [low].into_iter().chain(back[1..=3].iter().rev().copied()).collect() };
    let face: Vec<Vec<V>> = tall.iter().map(|k| row(*k, 0.12 * js::PI, 0.88 * js::PI, 4, 0.003)).collect();
    for k in face.windows(2) {
        for j in 0..4 {
            let [t0, t1] = [k[0][j][1], k[1][j][1]].map(|y| tall[0][0] - y + j as f64 * 0.06);
            print([k[0][j], k[0][j + 1], k[1][j + 1], k[1][j]], [0., 1.], [t0, t1]);
        }
    }
    let half = wide * 0.72;
    for k in 0..4 {
        let [a, b] = [k, k + 1].map(|k| half * (1. - 0.5 * k as f64));
        let t = 0.40 + 0.06 * k as f64;
        print([[a, 0.4575, 0.13], [b, 0.4575, 0.13], [b, 0.4575, -0.22], [a, 0.4575, -0.22]], [0., 1.], [t, t + 0.35]);
    }
    // 뒤의 천은 흰 판에 가리지 않는 양옆만 만든다.
    for (from, to) in [(-1., -0.8), (-0.2, 0.)] {
        let rear: Vec<Vec<V>> = back.iter().map(|k| row(*k, from * js::PI, to * js::PI, 2, 0.)).collect();
        super::parts::skin(&m, fabric, cloth, &rear, |p| [0., p[1] - 0.04, 0.1]);
    }
    let crown: Vec<Vec<V>> = back[6..].iter().map(|k| row(*k, -js::PI, 0., 6, 0.001)).collect();
    super::parts::skin(&m, fabric, cloth, &crown, |p| [0., p[1] - 0.04, 0.1]);
    // 천이 둘레를 감싸고, 흰 판은 그 안쪽에 덧대어 있다.
    let inset: Vec<Vec<V>> = back[..7].iter().enumerate().map(|(i, k)| {
        let rim = if i == 6 { 0.10 } else { 0.085 };
        row(*k, -js::PI * (1. - rim), -js::PI * rim, 7, if i == 6 { 0.004 } else { 0.010 })
    }).collect();
    super::parts::skin(&m, lit, shell, &inset, |p| [0., p[1] - 0.04, 0.1]);
    // 방석
    let pad = |y: f64, k: f64| -> Vec<V> { rounded(0., -0.04, wide * 1.94 * k, 0.50 * k, 0.09, 2.).into_iter().map(|[x, z]| [x, y, z]).collect() };
    let rings = [pad(0.31, 0.97), pad(0.41, 1.0), pad(0.445, 0.94), pad(0.455, 0.80)];
    for k in rings.windows(2) {
        m.loft(fabric, cloth, &k[1], &k[0], true);
    }
    m.fill(fabric, cloth, &top_at(0.455), &rounded(0., -0.04, wide * 1.94 * 0.8, 0.40, 0.07, 2.));
    // 머리 양옆의 날개, 머리 받침과 흰 덮개
    for s in SIDES {
        let rings = WING.map(|[y, k]| -> Vec<V> {
            let [x, z, p, q] = wing_at(wide, y, k);
            span(0., 2. * js::PI, 7).into_iter().map(|a| [s * x + p * js::cos(a), y, z + q * js::sin(a)]).collect()
        });
        super::parts::skin(&m, fabric, cloth, &rings, |p| [s * wide * 0.80, 1.04, 0.275 + (p[1] - 1.) * 0.2]);
    }
    if superior {
        m.rod(fabric, tint(cloth, 0.93), [-wide * 0.62, 1.07, 0.285], [wide * 0.62, 1.07, 0.285], 0.062, 14., 0.062, true);
    }
    // 흰 덮개는 등받이 꼭대기에서 내려와 머리 받침의 앞을 덮는다.
    let (hw, cover): (f64, Vec<UV>) = if superior {
        let round = span(-0.35, 1.9, 9).into_iter().map(|a| [1.07 + 0.067 * js::cos(a), 0.285 - 0.067 * js::sin(a)]);
        (0.115, [[1.243, 0.415], [1.22, 0.350]].into_iter().chain(round).chain([[0.95, 0.246], [0.86, 0.246]]).collect())
    } else {
        let hug = |k: [f64; 4], front: f64| {
            let edge = js::acos(js::pow(js::min(0.128 / (k[2] * wide * 2.), 0.98), 1. / 0.45));
            row(k, front * edge, front * (js::PI - edge), 3, 0.006)
        };
        let over = [1.243, 0.409, 0.34, 0.002];
        let mut rows = vec![hug(low, 1.)];
        rows.extend(back[4..].iter().map(|k| hug(*k, 1.)));
        rows.extend([hug(over, 1.), hug(back[8], -1.), hug(back[7], -1.)]);
        super::parts::skin(&m, indoor(0.52), rgb(0xe0ddd4), &rows, |_| [0., 1.0, 0.375]);
        (0., vec![])
    };
    for k in cover.windows(2) {
        m.quad(indoor(0.56), rgb(0xe9e7e1), [-hw, k[0][0], k[0][1]], [hw, k[0][0], k[0][1]], [hw, k[1][0], k[1][1]], [-hw, k[1][0], k[1][1]], None, None, None);
    }
    // 청룡 팔걸이는 두 좌석 사이에 하나만 둔다. 다리는 바닥부터 좌판까지 닿는다.
    if stock.dragon {
        m.box_(indoor(0.30), rgb(0xa7a49b), [0., 0.155, 0.03], [0.09, 0.31, 0.34]);
    } else {
        for s in SIDES {
            m.housing(lit, rgb(0xd9d4c8), [s * wide * 1.02, 0.50, 0.06], [0.055, 0.24, 0.40], 0.05, 'x', 1.);
            m.box_(fabric, cloth, [s * wide * 1.02, 0.620, 0.03], [0.036, 0.012, 0.27]);
        }
        m.box_(indoor(0.30), rgb(0xa7a49b), [0., 0.16, 0.03], [0.09, 0.30, 0.34]);
    }
    // 등 뒤의 탁자, 그물, 안내, 화면
    let behind = |x: f64, y: f64, out: f64| {
        let k = back.partition_point(|b| b[0] < y).clamp(1, 8);
        let (a, b) = (back[k - 1], back[k]);
        let t = clamp((y - a[0]) / (b[0] - a[0]), 0., 1.);
        [x, y, mix(a[1], b[1], t) + mix(a[3], b[3], t) + 0.012 + out]
    };
    // 양옆으로 휜 겉면. 단면은 위의 `row`와 같다.
    let around = |x: f64, y: f64, out: f64| {
        let k = back.partition_point(|b| b[0] < y).clamp(1, 8);
        let (a, b) = (back[k - 1], back[k]);
        let t = clamp((y - a[0]) / (b[0] - a[0]), 0., 1.);
        let across = js::min(1., (x / (mix(a[2], b[2], t) * wide * 2.)).abs());
        let round = js::sin(js::acos(js::pow(across, 1. / 0.45)));
        let [x, y, z] = behind(x, y, out);
        [x, y, z - 0.045 * js::pow(across, 3.) - (mix(a[3], b[3], t) + 0.010) * (1. - round)]
    };
    let panel = |c: f64, f: Finish, w: f64, y0: f64, y1: f64, out: f64| {
        m.quad(f, c, behind(-w, y0, out), behind(w, y0, out), behind(w, y1, out), behind(-w, y1, out), None, None, None);
    };
    if superior {
        panel(tint(shell, 0.90), lit, wide * 0.72, 0.50, 0.72, 0.012);
        panel(tint(shell, 0.62), indoor(0.36), wide * 0.72, 0.725, 0.745, 0.012);
        m.housing(indoor(0.40), tint(shell, 0.94), behind(0., 0.46, 0.05), [wide * 1.5, 0.07, 0.10], 0.02, 'x', 1.);
        panel(BLACK, indoor(0.30), 0.140, 0.88, 1.09, 0.006);
        panel(rgb(0x8fb9cc), indoor(0.75), 0.120, 0.905, 1.065, 0.010);
        panel(rgb(0x273652), indoor(0.65), 0.120, 1.025, 1.065, 0.013);
        panel(rgb(0xcde5ed), indoor(0.80), 0.083, 0.964, 0.977, 0.014);
        for y in [0.921, 0.939] {
            panel(rgb(0x566b7b), indoor(0.70), 0.073, y, y + 0.006, 0.014);
        }
        panel(rgb(0x2c3a45), indoor(0.35), 0.085, 0.78, 0.85, 0.006);
        // 발판 중앙의 지지대는 각 차종의 의자에서 붙인다.
        m.housing(lit, tint(shell, 0.92), [0., 0.15, 0.34], [0.36, 0.035, 0.11], 0.012, 'x', 2.);
        for z in [0.315, 0.34, 0.365] {
            m.box_(lit, tint(shell, 0.72), [0., 0.169, z], [0.32, 0.003, 0.008]);
        }
    } else {
        // 일반실: 얕은 주머니, 짙은 안내, 가는 홈, 그 밑에 접은 탁자
        let w = wide * 0.62;
        let lip = |a: UV, b: UV| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let k = 0.005 / js::hypot(&[dx, dy]);
            let (ox, oy) = (-dy * k, dx * k);
            m.quad(lit, tint(shell, 0.78), around(a[0] + ox, a[1] + oy, 0.013), around(b[0] + ox, b[1] + oy, 0.013), around(b[0] - ox, b[1] - oy, 0.013), around(a[0] - ox, a[1] - oy, 0.013), None, None, None);
        };
        for s in SIDES {
            lip([s * w, 0.93], [s * w * 0.72, 0.88]);
            lip([s * w, 0.93], [s * w, 0.68]);
            lip([s * w, 0.68], [s * w * 0.88, 0.62]);
        }
        lip([-w * 0.72, 0.88], [w * 0.72, 0.88]);
        // 앞쪽이 살짝 벌어진 수납부. 청룡에서 보이는 파란 인쇄물은 색면만 둔다.
        panel(tint(shell, 0.54), indoor(0.32), w * 0.73, 0.874, 0.909, 0.009);
        if stock.dragon {
            panel(rgb(0x36587c), indoor(0.42), w * 0.67, 0.886, 0.977, 0.013);
            panel(rgb(0xe6e9de), indoor(0.52), w * 0.67, 0.958, 0.977, 0.015);
            panel(rgb(0xc2d3dc), indoor(0.52), w * 0.42, 0.924, 0.934, 0.015);
        }
        panel(rgb(0x3a3b3d), indoor(0.36), 0.108, 0.735, 0.830, 0.014);
        for (y, c) in [(0.812, 0x9c9c98), (0.780, 0x9c9c98), (0.755, 0x9a6a3c)] {
            panel(rgb(c), indoor(0.36), 0.060, y - 0.003, y + 0.003, 0.016);
        }
        panel(tint(shell, 0.68), indoor(0.32), w * 0.86, 0.672, 0.695, 0.013);
        let tray = |at: &dyn Fn(f64, f64) -> V| {
            let w = wide * 0.86;
            [at(-w, 0.368), at(w, 0.368), at(w, 0.55), at(-w, 0.55)]
        };
        // 옆은 휜 등판에 닿을 때까지 내려간다.
        let [a, b, c, d] = tray(&|x, y| behind(x, y, 0.048));
        m.loft(lit, tint(shell, 0.72), &tray(&|x, y| around(x, y, -0.004)), &[a, b, c, d], true);
        m.quad(lit, tint(shell, 0.93), a, b, c, d, None, None, None);
        for y in [0.42, 0.478] {
            panel(tint(shell, 0.78), lit, wide * 0.575, y - 0.005, y + 0.005, 0.051);
        }
        panel(tint(shell, 0.42), indoor(0.30), 0.059, 0.535, 0.582, 0.050);
        panel(SILVER, lit, 0.040, 0.542, 0.568, 0.055);
        if stock.dragon {
            // 등받이 쪽 가는 발판. 지지대는 dragon_saloon::chair에서 붙인다.
            m.box_(lit, FRAMES, [0., 0.139, 0.34], [0.31, 0.032, 0.078]);
            m.sheet(indoor(0.24), GREASE, &top_at(0.157), -0.145, 0.37, 0.145, 0.31, None);
        }
    }
    if stock.dragon {
        dragon_saloon::chair(&m, stock, superior, behind);
    } else {
        saloon::chair(&m, stock, superior, behind, around);
    }
    Shapes::pack(m, mesh(), weave)
}
/// 의자의 가운데 x.
fn places(stock: &Stock, superior: bool) -> [f64; 4] {
    if !superior {
        [-1.12, -0.63, 0.63, 1.12]
    } else if stock.dragon {
        [-1.156, -0.594, 0.594, 1.156]
    } else {
        [-1.09, -0.53, 0.53, 1.09]
    }
}
/// 화장실이나 짐칸이 있는 쪽 차 끝의 자리.
struct Lobby {
    /// 문이 있는 칸과 객실 사이의 벽.
    screen: f64,
    far: f64,
}
fn lobby(car: Coach) -> Lobby {
    let [a, b] = car.room();
    if car.cab { Lobby { screen: b, far: car.end() - 0.06 } } else { Lobby { screen: a, far: -car.end() + 0.06 } }
}
/// 천장에 매단 화면의 자리.
fn hung(car: Coach) -> [f64; 2] {
    let [a, b] = car.room();
    [0.34, 0.7].map(|t| mix(a, b, t))
}
/// 안내 화면과 비상창 표지. 앞뒤 벽마다 셋, 천장에 앞뒤로 넷이다.
fn guide(car: Coach, fit: impl FnOnce(&[super::guide::Panel], &super::guide::Wall)) {
    let [a, b] = car.room();
    let mut list = vec![];
    for (z, d) in [(a, 1.), (b, -1.)] {
        SIDES.iter().for_each(|s| list.push(([s * 0.86, 2.42, z + d * 0.048], d, [0.38, 0.22])));
        list.push(([0., 3.21, z + d * 0.056], d, [0.40, 0.22]));
    }
    for z in hung(car) {
        SIDES.iter().for_each(|d| list.push(([0., 3.36, z + d * 0.037], *d, [0.44, 0.24])));
    }
    // 좌석을 걷어 낸 쪽의 창까지 넣어 객실의 양 끝을 고른다.
    let all: Vec<f64> = car.windows().into_iter().chain(car.spare()).collect();
    let ends = vec![all.iter().copied().fold(f64::INFINITY, f64::min), all.iter().copied().fold(f64::NEG_INFINITY, f64::max)];
    fit(&list, &super::guide::Wall { at: &saloon::lining, windows: ends, y: 2.835, hammer: [1.472, 2.60], caption: [0.; 2], pale: true });
}
fn cabin(m: &CoachMesh, text: &CoachMesh, seating: &CoachMesh, stock: &Stock, car: Coach, index: usize) {
    let [z0, z1] = car.room();
    let lit = indoor(0.46);
    let superior = car.superior;
    let decor = stock.decor(superior);
    let windows: Vec<f64> = car.windows().into_iter().chain(car.spare()).collect();
    let mut dice = 2654435761u32.wrapping_mul(index as u32 + 3 + stock.dragon as u32 * 17) | 1;
    let mut chance = || {
        dice ^= dice << 13;
        dice ^= dice >> 17;
        dice ^= dice << 5;
        dice as f64 / u32::MAX as f64
    };
    // 바닥: 통로는 줄무늬
    let carpet = stock.carpet[superior as usize];
    // 통로 가운데에서 양쪽 좌석 쪽으로 어두워진다. 왼쪽은 z 순서도 뒤집어 윗면을 유지한다.
    let floor = |c: f64, half: f64, y: f64, g: f64| {
        for (x, a, b) in [(-half, z1, z0), (half, z0, z1)] {
            decor.panel(m, FinishSkin::Floor, indoor(g), c, [[0., y, a], [0., y, b], [x, y, b], [x, y, a]]);
        }
    };
    // 일반실은 통로만 색이 있고 의자 밑은 짙은 회색이다.
    floor(if superior { carpet } else { rgb(0x4d4f52) }, INNER, FLOOR, 0.36);
    let y = FLOOR + 0.003;
    if superior {
        let stripe = decor.material(FinishSkin::Floor, indoor(0.36));
        for k in 0..9 {
            let x = -0.28 + 0.07 * k as f64;
            let c = tint(carpet, if k % 2 == 0 { 0.55 } else { 1.5 });
            m.quad(stripe, c, [x - 0.008, y, z0], [x - 0.008, y, z1], [x + 0.008, y, z1], [x + 0.008, y, z0], None, None, None);
        }
    } else {
        floor(carpet, 0.42, y, 0.38);
    }
    let wall = decor.material(FinishSkin::Wall, lit);
    let half_light = if stock.dragon { 0.37 } else { saloon::half_light(superior) };
    let along = |s: f64, c: f64, f: Finish, a: UV, b: UV, z: [f64; 2]| m.quad(f, c, [s * a[0], a[1], z[0]], [s * a[0], a[1], z[1]], [s * b[0], b[1], z[1]], [s * b[0], b[1], z[0]], None, None, None);
    for s in SIDES {
        // 창이 뚫린 벽
        let at = |z: f64, y: f64| [s * saloon::lining(y), y, z];
        let ys = sorted([FLOOR, 1.62, 1.66, 2.05, 2.60].into_iter().chain(heights(RECESS, 3)).chain([RECESS[0]]).collect());
        let paint = |y: f64| if y < 1.62 { if superior && stock.dragon { rgb(0x7c2a34) } else { PLINTH } } else if y < 1.66 { SILVER } else { IVORY };
        let strip = |a: f64, b: f64, hole_at: Option<f64>| {
            for k in ys.windows(2) {
                let c = paint((k[0] + k[1]) / 2.);
                let quad = |z: [f64; 4]| {
                    let mut p = [at(z[0], k[0]), at(z[1], k[0]), at(z[2], k[1]), at(z[3], k[1])];
                    if s < 0. {
                        p.reverse();
                    }
                    m.quad(wall, c, p[0], p[1], p[2], p[3], None, None, None);
                };
                match hole_at {
                    None => quad([a, b, b, a]),
                    Some(c) => {
                        let e = (k[1] - k[0]) * 1e-3;
                        let (p, q) = (reach(RECESS, k[0] + e), reach(RECESS, k[1] - e));
                        if p < 1e-6 && q < 1e-6 {
                            quad([a, b, b, a]);
                        } else {
                            quad([a, c - p, c - q, a]);
                            quad([c + p, b, b, c + q]);
                        }
                    }
                }
            }
        };
        let mut sorted_windows = windows.clone();
        sorted_windows.sort_by(f64::total_cmp);
        let mut cursor = z0;
        for z in &sorted_windows {
            strip(cursor, z - 0.42, None);
            strip(z - 0.42, z + 0.42, Some(*z));
            cursor = z + 0.42;
        }
        strip(cursor, z1, None);
        saloon::window_headers(m, wall, s, [z0, z1], &sorted_windows, half_light);
        for z in &sorted_windows {
            // 창틀의 깊이와 가리개
            let (wide, deep) = (outline(RECESS, *z, 3.), outline(SALOON_PANE, *z, 3.));
            for (k, q) in wide.windows(2).zip(deep.windows(2)) {
                let p = |[z, y]: [f64; 2]| [s * 1.525, y, z];
                m.quad(indoor(0.42), rgb(0xd2cdc1), at(k[0][0], k[0][1]), at(k[1][0], k[1][1]), p(q[1]), p(q[0]), None, None, None);
            }
            // 유리 둘레의 검은 고무
            let [y, w, h, c] = SALOON_PANE;
            for (k, q) in deep.windows(2).zip(outline([y, w - 0.020, h - 0.020, c - 0.02], *z, 3.).windows(2)) {
                let p = |[z, y]: [f64; 2]| [s * 1.522, y, z];
                m.quad(indoor(0.2), rgb(0x1b1c1e), p(k[0]), p(k[1]), p(q[1]), p(q[0]), None, None, None);
            }
            // 창마다 따로 켜지는 등. 이음 우등실의 길이는 창 간격 1.06 m의 약 2/3로 추정.
            along(s, rgb(0xfff1d8), indoor(3.0), [1.408, 2.920], [1.332, 2.930], [z - half_light, z + half_light]);
            let drop = chance();
            if drop > 0.62 {
                let y = if drop > 0.9 { 2.16 } else { mix(2.62, 2.40, (drop - 0.62) / 0.28) };
                m.quad(indoor(0.42), rgb(0xcac6ba), [s * 1.48, 2.68, z - 0.285], [s * 1.48, 2.68, z + 0.285], [s * 1.48, y, z + 0.285], [s * 1.48, y, z - 0.285], None, None, None);
                m.box_(indoor(0.36), SILVER, [s * 1.48, y, *z], [0.014, 0.020, 0.57]);
            }
            saloon::window_fittings(m, s, *z);
            m.box_(indoor(0.30), rgb(0x2a2c2e), [s * (INNER - 0.006), 1.74, z + 0.47], [0.012, 0.07, 0.11]);
        }
        // 창 위의 등, 선반의 옆면과 밑, 비치는 푸른 유리, 선반 위의 벽과 등
        let shaded = |skin, c, f, [x, y]: UV, [u, v]: UV| {
            decor.panel(m, skin, f, c, [[s * x, y, z0], [s * x, y, z1], [s * u, v, z1], [s * u, v, z0]]);
        };
        along(s, rgb(0xd8d3c6), indoor(0.62), [saloon::lining(2.920), 2.920], [1.41, 2.925], [z0, z1]);
        along(s, rgb(0xd8d3c6), indoor(0.62), [1.41, 2.925], [1.33, 2.935], [z0, z1]);
        shaded(FinishSkin::Shelf, rgb(0xa49f93), indoor(0.42), [1.33, 2.935], [1.02, 3.045]);
        // 유리는 뒤에서 빛을 받아 창 쪽에서 안으로 서서히 옅어지는 초록이고, 짙은 틀이 양옆을 문다.
        for (k, c) in [0xa2d9c0, 0xabdac5, 0xb3dbc9, 0xbbdccd, 0xc2ddd0].into_iter().enumerate() {
            let [a, b] = [k, k + 1].map(|k| [mix(1.02, 0.80, k as f64 / 5.), mix(3.045, 3.075, k as f64 / 5.)]);
            along(s, rgb(c), indoor(0.70), a, b, [z0, z1]);
        }
        along(s, rgb(0x585b54), indoor(0.36), [1.025, 3.0415], [1.005, 3.0442], [z0, z1]);
        along(s, rgb(0x585b54), indoor(0.36), [0.822, 3.0691], [0.80, 3.0721], [z0, z1]);
        for z in saloon::joints(&sorted_windows) {
            along(s, rgb(0x6c6a65), indoor(0.39), [1.33, 2.933], [1.02, 3.043], [z - 0.002, z + 0.002]);
            along(s, rgb(0x5e625a), indoor(0.38), [1.02, 3.0435], [0.80, 3.0735], [z - 0.012, z + 0.012]);
        }
        along(s, rgb(0xe2ded2), decor.material(FinishSkin::Trim, indoor(0.52)), [0.80, 3.062], [0.785, 3.085], [z0, z1]);
        along(s, rgb(0xe2ded2), decor.material(FinishSkin::Trim, indoor(0.50)), [0.785, 3.085], [0.80, 3.118], [z0, z1]);
        along(s, rgb(0xa9c0b3), indoor(0.50), [0.80, 3.105], [1.25, 3.10], [z0, z1]);
        along(s, rgb(0xfaf0dc), indoor(1.75), [1.27, 3.09], [1.02, 3.42], [z0, z1]);
        along(s, rgb(0xefe9dc), indoor(1.10), [1.02, 3.42], [0.80, 3.46], [z0, z1]);
        saloon::ceiling(m, decor, s, [z0, z1], stock.dragon);
        along(s, rgb(0x3a3b3b), indoor(0.30), [0.50, 3.505], [0.485, 3.507], [z0, z1]);
        // 가운데의 가로 홈이 난 판
        along(s, rgb(0xd3d2ca), decor.material(FinishSkin::Ceiling, indoor(0.56)), [0.485, 3.507], [0., 3.52], [z0, z1]);
        let tiles = js::floor((z1 - z0) / 1.0) as usize;
        for k in 0..tiles {
            let [a, b] = [k, k + 1].map(|k| mix(z0, z1, k as f64 / tiles as f64));
            text.card(finish(0.6, 0., 0., 0.), GROOVES, [s * 0.45, 3.5035, a], [0., 3.5155, a], [0., 3.5155, b], [s * 0.45, 3.5035, b]);
        }
        // 선반의 빗면에 맞춘 두 개의 독서등과 천장 등.
        for z in &sorted_windows {
            let panel = |h: f64| move |u: f64, v: f64| {
                let x = 1.17 + u;
                [s * x, 2.935 + (1.33 - x) * (0.11 / 0.31) - h, z + v]
            };
            m.sheet(indoor(0.30), rgb(0x333638), &panel(0.006), -0.062, -0.13, 0.062, 0.13, None);
            for k in SIDES {
                // 팔각형의 여섯 삼각형을 세 면으로 묶어 같은 꼭짓점을 덜 담는다.
                let disc = |r: f64, h: f64, f: Finish, c: f64| {
                    let rim: [V; 8] = std::array::from_fn(|i| {
                        let a = TAU * i as f64 / 8.;
                        panel(h)(0.012 + r * js::cos(a), k * 0.064 + r * js::sin(a))
                    });
                    for j in [1, 3, 5] {
                        m.quad(f, c, rim[0], rim[j], rim[j + 1], rim[j + 2], None, None, None);
                    }
                };
                disc(0.037, 0.009, STEEL, SILVER);
                disc(0.025, 0.012, indoor(1.6), rgb(0xfff4e0));
                m.sheet(indoor(0.45), IVORY, &panel(0.009), -0.050, k * 0.064 - 0.019, -0.033, k * 0.064 + 0.019, None);
            }
        }
    }
    // 객실 앞뒤의 벽: 유리문, 검은 안내판, 화면 셋
    let front_is_solid = car.cab;
    for (z, d) in [(z0, 1.), (z1, -1.)] {
        let solid = front_is_solid && d > 0.;
        for s in SIDES {
            m.box_(lit, IVORY, [s * 0.925, 2.15, z], [1.05, 1.80, 0.05]);
            m.box_(indoor(0.34), BLACK, [s * 0.86, 2.42, z + d * 0.035], [0.44, 0.27, 0.02]);
        }
        m.box_(lit, IVORY, [0., 3.24, z], [2.62, 0.42, 0.05]);
        m.box_(indoor(0.34), rgb(0x1a1c1f), [0., 3.21, z + d * 0.035], [1.75, 0.25, 0.03]);
        for (x, c) in [(-0.66, rgb(0x59c6a4)), (-0.56, rgb(0xd8d8d2)), (-0.46, rgb(0xd8d8d2)), (0.46, rgb(0xa9cc3a)), (0.56, rgb(0xd8d8d2)), (0.66, rgb(0xd8d8d2))] {
            m.box_(indoor(0.9), c, [x, 3.21, z + d * 0.052], [0.07, 0.07, 0.006]);
        }
        if solid {
            m.box_(lit, tint(IVORY, 0.97), [0., 2.13, z], [0.80, 1.76, 0.045]);
            m.box_(indoor(0.3), RIM, [0.33, 2.14, z + d * 0.04], [0.09, 0.05, 0.04]);
        } else {
            // 자동문: 맑은 유리라 승강대의 갈색이 그대로 보이고, 눈높이에 흐린 띠와 은빛 틀이 있다.
            for k in 0..5 {
                m.box_(indoor(0.50), rgb(0xb4b9bd), [0.148 * (k as f64 - 2.), 2.12, z], [0.128, 0.17, 0.008]);
            }
            for x in SIDES {
                m.box_(STEEL, SILVER, [x * 0.39, 2.13, z], [0.035, 1.76, 0.06]);
            }
        }
    }
    // 매달린 화면
    for z in hung(car) {
        m.box_(lit, rgb(0xd9d6cc), [0., 3.36, z], [0.52, 0.30, 0.07]);
    }
    // 좌석, 짝 팔걸이, 충전함과 승객은 같은 좌표계에서 함께 돌아야 한다.
    saloon_rows(seating, stock, car, &mut chance);
    // 선반의 짐
    for k in 0..8 {
        let (s, z, w) = (if chance() < 0.5 { -1. } else { 1. }, mix(z0 + 0.6, z1 - 0.6, (k as f64 + 0.3 + 0.4 * chance()) / 8.), mix(0.34, 0.6, chance()));
        let c = [0x23252b, 0x3a4c66, 0x6a3a34, 0x77705f][(chance() * 3.99) as usize];
        let (bag, trim) = (indoor(0.36), tint(rgb(c), 0.55));
        if k % 2 == 0 {
            // 눕힌 여행 가방: 바퀴와 손잡이가 통로 쪽에 있다.
            m.housing(bag, rgb(c), [s * 1.0, 3.215, z], [0.36, 0.20, w], 0.035, 'z', 3.);
            m.box_(bag, trim, [s * 1.0, 3.215, z], [0.365, 0.012, w + 0.005]);
            m.box_(bag, trim, [s * 0.812, 3.215, z], [0.02, 0.03, 0.16]);
            for d in SIDES {
                m.rod(bag, BLACK, [s * 0.81, 3.135, z + d * w * 0.38], [s * 0.835, 3.135, z + d * w * 0.38], 0.024, 10., 0.024, true);
            }
        } else {
            // 천 가방: 처진 원통과 두 손잡이
            m.rod(bag, rgb(c), [s * 1.0, 3.205, z - w * 0.5], [s * 1.0, 3.205, z + w * 0.5], 0.105, 16., 0.10, true);
            for d in SIDES {
                let q = |y: f64, k: f64| [s * (1.0 - 0.03 * d), y, z + k * w];
                m.tube(bag, trim, &[q(3.30, -0.20), q(3.345, -0.14), q(3.345, 0.14), q(3.30, 0.20)], 0.009, 6., false);
                m.rod(bag, trim, [s * 1.0, 3.205, z + d * w * 0.24], [s * 1.0, 3.205, z + d * w * 0.24 + 0.03], 0.108, 16., 0.108, true);
            }
        }
    }
    vestibule(m, stock, car, index);
}
/// 좌석도에서 두 칸의 폭을 쓰는 짐칸이나 전동 휠체어 자리. 부속품 크기는 추정값이다.
fn bay(m: &CoachMesh, kind: Place, x: f64, z: f64) {
    match kind {
        Place::TieDown => {
            let center = z - 0.06;
            for d in SIDES {
                let x = x + d * 0.27;
                m.box_(STEEL, FRAMES, [x, FLOOR + 0.004, center], [0.046, 0.008, 1.12]);
                m.box_(RUBBERY, GREASE, [x, FLOOR + 0.009, center], [0.020, 0.004, 1.07]);
                for end in SIDES {
                    m.box_(STEEL, SILVER, [x, FLOOR + 0.018, center + end * 0.47], [0.063, 0.024, 0.07]);
                }
            }
        }
        Place::Luggage => {
            for d in SIDES {
                m.box_(indoor(0.45), IVORY, [x, FLOOR + 0.59, z + d * 0.31], [0.81, 1.18, 0.026]);
            }
            for h in [0.06, 0.69, 1.16] {
                m.box_(indoor(0.35), RIM, [x, FLOOR + h, z], [0.81, 0.03, 0.60]);
                m.box_(STEEL, SILVER, [x - x.signum() * 0.40, FLOOR + h + 0.017, z], [0.02, 0.048, 0.60]);
            }
        }
        _ => {}
    }
}

fn saloon_rows(m: &CoachMesh, stock: &Stock, car: Coach, chance: &mut impl FnMut() -> f64) {
    let lit = indoor(0.46);
    let superior = car.superior;
    let coats = [0x2a2c31, 0x5b5f66, 0x7c6a55, 0x33475f, 0x8c8478, 0x6e3335, 0xb9b4a8, 0x3d4a3c];
    for (i, z) in car.seating().0.into_iter().enumerate() {
        let row = car.layout.places(i);
        for (side, pair) in row.chunks_exact(2).enumerate() {
            let x = SIDES[side] * if superior && !stock.dragon { 0.81 } else { 0.875 };
            if pair != [Place::Chair; 2] {
                for &kind in pair {
                    bay(m, kind, x, z);
                }
                continue;
            }
            if superior {
                m.housing(lit, rgb(0xe2ddd1), [x, FLOOR + 0.43, z - 0.10], [if stock.dragon { 0.060 } else { 0.085 }, 0.46, 0.34], if stock.dragon { 0.025 } else { 0.03 }, 'z', 2.);
                m.housing(lit, stock.cloth[1], [x, FLOOR + 0.665, z - 0.06], [0.088, 0.045, 0.42], 0.018, 'z', 2.);
                m.box_(indoor(0.28), BLACK, [x, FLOOR + 0.42, z - 0.271], [0.050, 0.25, 0.006]);
                if !stock.dragon {
                    for y in [0.34, 0.49] {
                        m.box_(indoor(0.5), rgb(0x8c9094), [x, FLOOR + y, z - 0.275], [0.026, 0.040, 0.004]);
                    }
                }
            }
            // 두 자리 사이 뒤쪽의 충전함: 전화를 넣는 두 칸과 붉은 표시등
            let (y, z) = (FLOOR + 0.33, z + 0.33);
            m.box_(lit, tint(stock.shell, 0.90), [x, y, z], [0.22, 0.12, 0.10]);
            for k in SIDES {
                m.box_(indoor(0.25), rgb(0x2a2b2d), [x + k * 0.050, y + 0.061, z], [0.086, 0.004, 0.060]);
                m.box_(indoor(1.2), rgb(0xe03a30), [x + k * 0.092, y + 0.035, z + 0.051], [0.014, 0.006, 0.003]);
            }
        }
        if !row.contains(&Place::Chair) {
            continue;
        }
        for (x, kind) in places(stock, superior).into_iter().zip(row) {
            if chance() < 0.17 {
                let coat = rgb(coats[(chance() * 7.99) as usize]);
                let hair = rgb(if chance() < 0.8 { 0x1d1a18 } else { 0x4a3a2c });
                if kind == Place::Chair {
                    passenger(m, [x, FLOOR + 0.03, z + 0.06], -1., coat, hair);
                }
            }
        }
    }
}

/// 승강대: 나무빛 벽, 화장실이나 짐칸의 바깥벽, 소화기, 문 옆 손잡이.
fn vestibule(m: &CoachMesh, stock: &Stock, car: Coach, index: usize) {
    let hall = lobby(car);
    let door = car.door();
    let d = if car.cab { 1. } else { -1. };
    let wood = rgb(if stock.dragon { 0xcfab86 } else { 0xcfae84 });
    let lit = indoor(0.46);
    let (a, b) = (js::min(hall.screen, hall.far), js::max(hall.screen, hall.far));
    let c = (a + b) / 2.;
    m.box_(indoor(0.36), rgb(0x6a5a47), [0., FLOOR - 0.02, c], [2.86, 0.03, b - a]);
    // 청룡 문짝은 어깨 곡면을 따라 안으로 굽는다. 안판보다 안쪽에서 천장과 윗덮개를 끝낸다.
    let ceiling = if stock.dragon { 2.68 } else { 2.72 };
    m.box_(lit, rgb(0xe6e2d8), [0., 3.375, c], [ceiling, 0.03, b - a]);
    for k in 0..3 {
        m.rod(indoor(2.6), rgb(0xffeccb), [0., 3.359, mix(a, b, (k as f64 + 0.5) / 3.)], [0., 3.353, mix(a, b, (k as f64 + 0.5) / 3.)], 0.06, 14., 0.06, true);
    }
    // 끝벽과 연결 통로의 문
    for s in SIDES {
        m.box_(lit, wood, [s * 0.90, 2.31, hall.far], [0.98, 2.14, 0.05]);
    }
    m.box_(lit, wood, [0., 3.30, hall.far], [0.84, 0.16, 0.05]);
    m.box_(indoor(0.34), rgb(0x57392c), [0., 2.24, hall.far + d * 0.02], [0.84, 1.96, 0.03]);
    m.box_(indoor(0.24), rgb(0x1f2224), [0., 2.84, hall.far + d * 0.02], [0.54, 0.42, 0.036]);
    // 문에서 객실 쪽의 칸: 한쪽은 화장실, 다른 쪽은 짐 선반
    let inner = door - d * 0.62;
    let len = (inner - hall.screen).abs();
    let mid = (inner + hall.screen) / 2.;
    for s in SIDES {
        let toilet = s > 0. || index == 2;
        m.box_(lit, wood, [s * 0.95, 2.31, inner], [0.90, 2.14, 0.04]);
        // 차체 안쪽의 벽
        m.box_(lit, tint(wood, 1.06), [s * 1.405, 2.31, mid], [0.03, 2.14, len]);
        if toilet {
            m.box_(lit, wood, [s * 0.53, 2.34, mid], [0.04, 2.18, len]);
            // 화장실 문, 손잡이, 사용 중 등
            m.box_(indoor(0.44), rgb(0xe3dccd), [s * 0.505, 2.22, mid], [0.012, 1.90, 0.70]);
            m.box_(STEEL, SILVER, [s * 0.495, 2.20, mid + 0.26], [0.02, 0.22, 0.03]);
            m.box_(indoor(1.4), rgb(0x57c07a), [s * 0.50, 3.28, mid], [0.012, 0.09, 0.09]);
        } else {
            for y in [FLOOR + 0.05, 1.95, 2.65] {
                m.box_(indoor(0.40), rgb(0xb9bab8), [s * 0.98, y, mid], [0.86, 0.03, len - 0.08]);
            }
            m.housing(indoor(0.34), rgb(0x2d3b52), [s * 0.92, FLOOR + 0.40, mid - 0.2], [0.55, 0.62, 0.34], 0.06, 'x', 2.);
            m.housing(indoor(0.34), rgb(0x7a3038), [s * 0.95, 2.22, mid + 0.15], [0.50, 0.46, 0.30], 0.06, 'x', 2.);
        }
        // 문 옆의 세로 손잡이와 발밑 등
        for k in SIDES {
            let z = door + k * 0.585;
            m.box_(lit, rgb(0xe2d2ba), [s * 1.27, 2.28, z], [0.30, 2.06, 0.03]);
            m.rod(STEEL, SILVER, [s * 1.26, 1.62, z - k * 0.055], [s * 1.26, 2.46, z - k * 0.055], 0.016, 8., 0.016, true);
            if stock.dragon {
                for y in [1.65, 2.43] {
                    m.rod(STEEL, FRAMES, [s * 1.26, y, z - k * 0.055], [s * 1.26, y, z - k * 0.010], 0.012, 6., 0.012, false);
                }
            }
            m.rod(indoor(3.4), rgb(0xfff5dc), [s * 1.36, 1.36, z - k * 0.016], [s * 1.36, 1.36, z - k * 0.022], 0.030, 12., 0.030, true);
        }
        // 문턱과 문 위의 상자
        let (drop, header) = if stock.dragon { (0.010, 1.215) } else { (0.005, 1.27) };
        m.box_(STEEL, SILVER, [s * 1.46, FLOOR - drop, door], [0.17, 0.020, 1.08]);
        m.box_(indoor(0.38), rgb(0x55585b), [s * header, 3.42, door], [0.22, 0.10, 1.10]);
    }
    let (x, z) = if stock.dragon {
        m.box_(STEEL, FRAMES, [1.13, FLOOR + 0.25, inner + d * 0.045], [0.10, 0.22, 0.068]);
        (1.13, inner + d * 0.135)
    } else {
        (1.30, inner + d * 0.12)
    };
    m.rod(COATED, rgb(0xb02a22), [x, FLOOR + 0.06, z], [x, FLOOR + 0.52, z], 0.075, 14., 0.070, true);
}

// ---------------------------------------------------------------- 운전실
/// 운전사의 눈. 의자는 가운데에 하나 있다.
const EYE: V = [0., 2.78, 4.32 - CAB_HALF];
const CAB_FLOOR: f64 = 1.52;
/// 기관사 의자의 가운데 z.
const CHAIR: f64 = 4.28 - CAB_HALF;
/// 두 손목의 자리(왼손, 오른손). 운전대 안쪽 끝에서 손바닥이 상판에 닿고, 손끝 앞에 손잡이가 있다.
const WRISTS: [V; 2] = [[-0.36, 2.22, EYE[2] - 0.33], [0.30, 2.22, EYE[2] - 0.37]];
/// 앞 운전실에 앉은 기관사. 운전실 내장처럼 바깥빛을 받는다.
fn crew() -> Shapes {
    let m = mesh();
    m.surface.set(Some(|_| finish(0.6, 0.02, 0.20, 24.)));
    super::parts::driver(&m, [0., CAB_FLOOR + 0.03, CHAIR + 0.04], -1., rgb(0x27324b), rgb(0x1c1917), WRISTS);
    Shapes::pack(m, mesh(), mesh())
}
/// 운전대의 화면들: 눈을 둘러싼 각도(도, 오른쪽이 +), 거리, 가운데 높이, 너비, 높이, 뒤로 누운 각도.
const PANELS: [[f64; 6]; 7] = [
    [-37., 0.90, 2.325, 0.290, 0.215, 24.],
    [-13.5, 0.93, 2.325, 0.165, 0.225, 24.],
    [-1.5, 0.93, 2.325, 0.165, 0.225, 24.],
    [48., 0.82, 2.285, 0.310, 0.235, 30.],
    [-62., 0.86, 2.325, 0.235, 0.290, 24.],
    [22., 0.90, 2.310, 0.270, 0.300, 26.],
    [72., 0.88, 2.325, 0.225, 0.240, 24.],
];
/// 그 판 위의 자리: 오른쪽 u, 위 v, 앞으로 나온 높이 h.
fn panel_at(k: usize) -> impl Fn(f64, f64, f64) -> V {
    let [turn, r, y, _, _, lean] = PANELS[k];
    let (t, l) = (turn * js::PI / 180., lean * js::PI / 180.);
    let (st, ct, sl, cl) = (js::sin(t), js::cos(t), js::sin(l), js::cos(l));
    move |u, v, h| {
        // 판의 오른쪽, 위, 운전사를 보는 쪽
        let right = [ct, 0., st];
        let up = [st * sl, cl, -ct * sl];
        let out = [-st * cl, sl, ct * cl];
        let c = [EYE[0] + r * st, y, EYE[2] - r * ct];
        [0, 1, 2].map(|i| c[i] + right[i] * u + up[i] * v + out[i] * h)
    }
}
fn cockpit(m: &CoachMesh, text: &CoachMesh, stock: &Stock) {
    let black = rgb(0x26282b);
    let dim = finish(0.6, 0.02, 0.20, 24.);
    let z = |d: f64| d - CAB_HALF;
    let back = stock.joints[1][3][0] - 0.12;
    // 바닥, 뒷벽과 문, 옆의 밝은 내장, 천장
    m.box_(dim, rgb(0x3d3f42), [0., CAB_FLOOR - 0.02, z((3.6 + back) / 2.)], [2.94, 0.04, back - 3.6]);
    let wall = rgb(0xa8a49a);
    let low = rgb(0x4b4c4e);
    let arch: Vec<UV> = {
        let mut half: Vec<UV> = [1.4, 1.8, 2.2, 2.6, 3.0, 3.3, 3.5, 3.65, 3.78, 3.87].iter().map(|y| [stock.x(back, *y) - 0.05, *y]).collect();
        half.push([0., flow(stock.top, back) - 0.05]);
        half.iter().copied().chain(half.iter().rev().skip(1).map(|p| [-p[0], p[1]])).collect()
    };
    m.fill(dim, wall, &flat_at(z(back)), &arch);
    for s in SIDES {
        m.box_(dim, rgb(0x3b3e42), [s * 0.95, 2.05, z(back - 0.22)], [0.66, 1.05, 0.36]);
        m.box_(indoor(0.8), rgb(0x6fae7d), [s * 0.80, 2.30, z(back - 0.41)], [0.04, 0.025, 0.012]);
        m.box_(indoor(0.8), rgb(0xc9913d), [s * 0.90, 2.30, z(back - 0.41)], [0.04, 0.025, 0.012]);
        // 옆벽: 옆창 아래와 위
        let side = stock.side(s);
        let [front, rear] = stock.quarter_span();
        let ds = sorted(span(1.60, back, 16).into_iter().chain([front, rear]).collect());
        let part = |a: f64, b: f64| ds.iter().copied().filter(|d| *d >= a - 1e-9 && *d <= b + 1e-9).collect::<Vec<_>>();
        let quarter = |k: usize| move |d: f64| flow(stock.quarter[k], d);
        let ceil = |d: f64| stock.yc(d) + 0.06;
        // 허리 밑은 짙은 회색이다.
        let waist = |d: f64| js::min(2.02, ceil(d) - 0.02);
        for (from, to) in [(1.60, front), (rear, back), (front, rear)] {
            sheet(m, dim, low, &side, &part(from, to), &|_| 1.5, &waist, 2, -0.07);
        }
        sheet(m, dim, wall, &side, &part(1.60, front), &waist, &ceil, 3, -0.07);
        sheet(m, dim, wall, &side, &part(rear, back), &waist, &ceil, 3, -0.07);
        sheet(m, dim, wall, &side, &part(front, rear), &waist, &quarter(0), 2, -0.07);
        sheet(m, dim, wall, &side, &part(front, rear), &quarter(1), &ceil, 1, -0.07);
        // 옆창의 둘레: 겉판과 내장판 사이
        for k in 0..2 {
            let edge: Vec<[f64; 2]> = part(front, rear).into_iter().map(|d| [d, quarter(k)(d)]).collect();
            reveal(m, dim, rgb(0x24272b), &side, &edge, 0.075);
        }
        // 운전대 옆과 앞의 바닥은 좁아지는 몸을 따라간다.
        let floor = span(1.56, 3.62, 8);
        for k in floor.windows(2) {
            let w = |d: f64| s * (stock.x(d, CAB_FLOOR) - 0.03);
            m.quad(dim, rgb(0x2b2d30), [0., CAB_FLOOR - 0.004, z(k[0])], [0., CAB_FLOOR - 0.004, z(k[1])], [w(k[1]), CAB_FLOOR - 0.004, z(k[1])], [w(k[0]), CAB_FLOOR - 0.004, z(k[0])], None, None, None);
        }
        // 옆창 앞 모서리의 안쪽 기둥: 두 내장판이 만나는 틈을 덮는다.
        sheet(m, dim, wall, &side, &[front - 0.30, front - 0.12, front + 0.04], &|_| 1.9, &|d| stock.yc(d) + 0.03, 8, -0.085);
        let deck = stock.deck();
        let top = |d: f64, x: f64| { let p = deck(d, x); [s * p[0], p[1], p[2]] };
        let [a, b] = stock.screen;
        let over = |d: f64| stock.x(d, stock.yc(d)) - 0.02;
        sheet(m, dim, wall, &top, &span(b, back, 14), &|_| 0., &over, 9, -0.09);
        // 앞유리 둘레의 검은 테는 모서리까지 이어지고, 그 밖이 밝은 내장판이다.
        let rim = |d: f64| js::min(js::max(windscreen(stock, d), 0.80) + 0.10, over(d) - 0.01);
        // 뒤 천장판과 나눔이 달라 틈이 비치지 않게 6 cm 겹친다.
        let beside: Vec<f64> = span(a, b, 10).into_iter().chain([b + 0.06]).collect();
        sheet(m, dim, wall, &top, &beside, &rim, &over, 4, -0.087);
        sheet(m, dim, rgb(0x191b1e), &top, &screen_steps(stock, 4), &|d| js::min(windscreen(stock, d) + 0.004, rim(d)), &rim, 2, -0.075);
        sheet(m, dim, rgb(0x191b1e), &top, &[b - 0.002, b + 0.05, b + 0.10], &|_| 0., &|_| 0.90, 6, -0.098);
        // 천장판의 이음
        let joint = rgb(0x4d4b45);
        for d in [b + 0.62, b + 1.55, b + 2.60].into_iter().filter(|d| *d < back - 0.2) {
            trace(m, dim, joint, &top, &span(0.001, over(d), 8).into_iter().map(|x| [d, x]).collect::<Vec<_>>(), 0.007, -0.102);
        }
        trace(m, dim, joint, &top, &span(b + 0.12, back, 12).into_iter().map(|d| [d, 0.62]).collect::<Vec<_>>(), 0.007, -0.102);
        // 천장의 등판과 송풍구
        sheet(m, dim, rgb(0xe8e4d8), &top, &span(b + 0.85, b + 1.30, 3), &|_| 0.16, &|_| 0.44, 2, -0.104);
        for k in 0..5 {
            let d = b + 1.80 + 0.045 * k as f64;
            sheet(m, dim, rgb(0x2a2b2d), &top, &[d, d + 0.022], &|_| 0.18, &|_| 0.46, 2, -0.104);
        }
        sheet(m, dim, rgb(0x1b1d20), &top, &span(1.61, a - 0.01, 4), &|_| 0., &over, 4, -0.055);
        // 햇빛 가리개
        sheet(m, indoor(0.26), rgb(0x55585c), &top, &span(b - 0.24, b - 0.04, 3), &|_| 0.03, &|d| windscreen(stock, d) - 0.10, 3, -0.10);
    }
    // 발 앞의 검은 칸막이: 코 안쪽을 가린다.
    {
        let d = 1.58;
        let (low, high) = (CAB_FLOOR - 0.01, stock.yc(d));
        let deck = stock.deck();
        let mut half: Vec<UV> = span(low, high, 4).into_iter().map(|y| [stock.x(d, y) - 0.02, y]).collect();
        half.extend([0.75, 0.5, 0.25, 0.].map(|k| { let p = deck(d, k * stock.x(d, high)); [p[0], p[1] - 0.03] }));
        let whole: Vec<UV> = half.iter().copied().chain(half.iter().rev().skip(1).map(|p| [-p[0], p[1]])).collect();
        m.fill(dim, rgb(0x1b1d20), &flat_at(z(d)), &whole);
    }
    // 뒷벽: 오른쪽으로 치우친 나무빛 문과, 그 옆의 장비판
    m.box_(dim, rgb(0xc79d66), [0.33, 2.42, z(back)], [0.66, 1.80, 0.045]);
    for (x, y, w, h) in [(0.33, 3.33, 0.72, 0.03), (-0.015, 2.42, 0.03, 1.80), (0.675, 2.42, 0.03, 1.80)] {
        m.box_(dim, rgb(0x8d8f8c), [x, y, z(back)], [w, h, 0.060]);
    }
    m.box_(dim, RIM, [0.08, 2.42, z(back - 0.045)], [0.10, 0.035, 0.04]);
    m.box_(dim, rgb(0xcfcdc2), [-0.48, 2.78, z(back)], [0.62, 0.90, 0.050]);
    m.box_(dim, rgb(0x6c6f70), [-0.48, 2.78, z(back - 0.026)], [0.50, 0.76, 0.006]);
    for i in 0..3 {
        for j in 0..3 {
            let (x, y) = (-0.48 + 0.15 * (i as f64 - 1.), 2.78 + 0.22 * (j as f64 - 1.));
            m.box_(indoor(0.30), rgb(0xe4e2d8), [x, y, z(back - 0.031)], [0.105, 0.13, 0.004]);
            m.box_(dim, rgb(0x44484a), [x, y + 0.03, z(back - 0.034)], [0.075, 0.018, 0.003]);
        }
    }
    // 운전대: 운전사를 둘러싼 상판과 앞의 검은 덮개
    let arc = |r: f64, y: f64| -> Vec<V> { span(-80., 80., 16).into_iter().map(|t| { let t = t * js::PI / 180.; [EYE[0] + r * js::sin(t), y, EYE[2] - r * js::cos(t)] }).collect() };
    let strip = |a: &[V], b: &[V], c: f64| m.loft(dim, c, a, b, false);
    strip(&arc(0.50, 2.17), &arc(0.86, 2.20), black);
    strip(&arc(0.86, 2.20), &arc(1.00, 2.46), tint(black, 0.9));
    strip(&arc(1.00, 2.46), &arc(1.10, 2.45), black);
    strip(&arc(1.10, 2.45), &arc(1.30, 2.10), tint(black, 0.8));
    strip(&arc(0.50, 2.10), &arc(0.50, 2.17), tint(black, 1.2));
    strip(&arc(0.62, CAB_FLOOR), &arc(0.50, 2.10), tint(black, 0.8));
    // 화면 넷과 단추판 둘
    for (k, art) in [(0, Some(TCMS_ART)), (1, Some(SPEED_ART)), (2, None), (3, Some(RUN_ART)), (4, None), (5, None), (6, None)] {
        let at = panel_at(k);
        let [_, _, _, w, h, _] = PANELS[k];
        let slab = |w: f64, h: f64, lift: f64, c: f64| {
            let r = |l: f64| [at(-w / 2., h / 2., l), at(w / 2., h / 2., l), at(w / 2., -h / 2., l), at(-w / 2., -h / 2., l)];
            let (p, q) = (r(-0.03), r(lift));
            m.loft(dim, c, &p, &q, true);
            m.quad(dim, c, q[3], q[2], q[1], q[0], None, None, None);
        };
        slab(w + 0.055, h + 0.055, 0.010, rgb(0x35383b));
        let button = |u: f64, v: f64, r: f64, c: f64, glow: f64| {
            m.rod(STEEL, SILVER, at(u, v, 0.008), at(u, v, 0.016), r * 1.3, 14., r * 1.3, true);
            m.rod(indoor(glow), c, at(u, v, 0.012), at(u, v, 0.024), r, 14., r * 0.9, true);
        };
        if k < 4 {
            slab(w, h, 0.013, rgb(0x0b0e12));
            if let Some(art) = art {
                let (u, v) = (w / 2. - 0.012, h / 2. - 0.012);
                text.card(finish(0.4, 0., 0., 0.), art, at(-u, v, 0.015), at(u, v, 0.015), at(u, -v, 0.015), at(-u, -v, 0.015));
            }
            if k == 0 {
                for i in 0..8 {
                    let u = -w / 2. + w * (i as f64 + 0.5) / 8.;
                    m.quad(indoor(0.5), rgb(0x9fb2ad), at(u - 0.006, -h / 2. - 0.020, 0.012), at(u + 0.006, -h / 2. - 0.020, 0.012), at(u + 0.006, -h / 2. - 0.006, 0.012), at(u - 0.006, -h / 2. - 0.006, 0.012), None, None, None);
                }
            }
            if k == 1 || k == 2 {
                for i in 0..9 {
                    let v = h / 2. - 0.03 - 0.021 * i as f64;
                    m.quad(indoor(0.5), rgb(0x9fb2ad), at(w / 2. + 0.006, v, 0.012), at(w / 2. + 0.020, v, 0.012), at(w / 2. + 0.020, v + 0.012, 0.012), at(w / 2. + 0.006, v + 0.012, 0.012), None, None, None);
                }
            }
        } else if k == 4 {
            // 왼쪽 판: 공기 압력계와 단추
            m.rod(STEEL, rgb(0x55585b), at(0.02, 0.075, 0.), at(0.02, 0.075, 0.035), 0.066, 24., 0.066, true);
            m.rod(indoor(0.75), rgb(0xe6e4dc), at(0.02, 0.075, 0.030), at(0.02, 0.075, 0.0365), 0.057, 24., 0.057, true);
            // 눈금과 축. 이음의 두 바늘은 desk::install에서 각자 움직일 수 있게 단다.
            for i in 0..=30 {
                let a = mix(-2.36, 2.36, i as f64 / 30.);
                let (sn, cs) = (js::sin(a), js::cos(a));
                let tick = |r: f64, w: f64| at(0.02 + sn * r + cs * w, 0.075 + cs * r - sn * w, 0.0374);
                let (r, w) = if i % 5 == 0 { (0.041, 0.0014) } else { (0.047, 0.0008) };
                let ink = if i > 25 { rgb(0xb6221c) } else { BLACK };
                m.quad(dim, ink, tick(r, -w), tick(r, w), tick(0.053, w), tick(0.053, -w), None, None, None);
            }
            m.rod(STEEL, GREASE, at(0.02, 0.075, 0.036), at(0.02, 0.075, 0.043), 0.007, 8., 0.006, true);
            // 이름표, 여닫개와 노란 손잡이
            for (u, v) in [(-0.085, 0.036), (-0.005, -0.039), (-0.075, -0.129), (-0.005, -0.129), (0.065, -0.129), (-0.08, -0.028), (0.075, -0.052)] {
                m.quad(indoor(0.40), rgb(0xd9d8d2), at(u - 0.022, v - 0.005, 0.0115), at(u + 0.022, v - 0.005, 0.0115), at(u + 0.022, v + 0.005, 0.0115), at(u - 0.022, v + 0.005, 0.0115), None, None, None);
            }
            m.rod(STEEL, rgb(0xc7c8c4), at(-0.08, -0.010, 0.010), at(-0.08, 0.006, 0.040), 0.007, 8., 0.006, true);
            m.rod(dim, rgb(0x20262c), at(0.075, -0.025, 0.010), at(0.075, -0.025, 0.030), 0.017, 14., 0.014, true);
            m.rod(indoor(0.45), rgb(0xd8b52a), at(0.055, -0.025, 0.031), at(0.098, -0.025, 0.031), 0.006, 8., 0.005, true);
            for (u, v, c) in [(-0.085, 0.06, rgb(0x2f62c4)), (-0.005, -0.015, rgb(0xd9a625)), (-0.075, -0.105, rgb(0xd9a625)), (-0.005, -0.105, rgb(0x2f9a57)), (0.065, -0.105, rgb(0xd9a625))] {
                button(u, v, 0.014, c, 0.55);
            }
        } else if k == 6 {
            // 오른쪽 끝 판: 무전기의 작은 표시창과 단추, 송화구의 살
            slab(0.190, 0.105, 0.012, rgb(0x15181b));
            m.quad(indoor(0.55), rgb(0x9fb98f), at(-0.080, 0.012, 0.0135), at(0.020, 0.012, 0.0135), at(0.020, 0.044, 0.0135), at(-0.080, 0.044, 0.0135), None, None, None);
            for r in 0..3 {
                for i in 0..3 {
                    let (u, v) = (0.042 + 0.019 * i as f64, 0.034 - 0.019 * r as f64);
                    m.quad(indoor(0.40), rgb(0xc9ccca), at(u - 0.007, v - 0.006, 0.0135), at(u + 0.007, v - 0.006, 0.0135), at(u + 0.007, v + 0.006, 0.0135), at(u - 0.007, v + 0.006, 0.0135), None, None, None);
                }
            }
            for i in 0..6 {
                let v = -0.068 - 0.008 * i as f64;
                m.quad(dim, rgb(0x08090a), at(-0.085, v, 0.0115), at(0.0, v, 0.0115), at(0.0, v + 0.004, 0.0115), at(-0.085, v + 0.004, 0.0115), None, None, None);
            }
            m.rod(dim, rgb(0x14171a), at(-0.060, -0.022, 0.012), at(-0.060, -0.022, 0.030), 0.013, 14., 0.011, true);
            button(0.040, -0.088, 0.010, rgb(0x2f9a57), 0.6);
            button(0.080, -0.088, 0.010, rgb(0xc22a22), 0.6);
            button(-0.080, 0.090, 0.007, rgb(0xd9a625), 0.8);
            button(-0.045, 0.090, 0.007, rgb(0x2f62c4), 0.8);
        } else {
            // 오른쪽 판: 주 차단기, 스위치 두 줄, 큰 절환 손잡이
            button(-0.03, 0.095, 0.016, rgb(0xc22a22), 0.7);
            for (u, c) in [(0.045, 0xd9a625), (0.080, 0xd9a625)] {
                button(u, 0.105, 0.007, rgb(c), 0.8);
                button(u, 0.075, 0.007, rgb(0x2f62c4), 0.8);
            }
            for r in 0..2 {
                // 납작한 흰 젖힘 스위치 일곱과 그 사이의 보호대, 위의 이름표 줄
                let v = 0.012 - 0.078 * r as f64;
                for i in 0..7 {
                    let u = -0.112 + 0.0255 * i as f64;
                    let [a, b, c, d] = [[-0.0095, 0.], [0.0095, 0.], [0.0085, 0.030], [-0.0085, 0.030]];
                    let ring = |h: f64| [a, b, c, d].map(|[x, y]| at(u + x, v + y, 0.012 + y * 0.8 + h));
                    m.loft(indoor(0.42), rgb(0xcfd0cb), &ring(0.), &ring(0.007), true);
                    let [a, b, c, d] = ring(0.007);
                    m.quad(indoor(0.42), rgb(0xdcddd8), a, b, c, d, None, None, None);
                }
                for i in 0..8 {
                    let u = -0.1248 + 0.0255 * i as f64;
                    m.rod(dim, rgb(0x15171a), at(u, v - 0.006, 0.018), at(u, v + 0.036, 0.018), 0.0022, 5., 0.0022, true);
                }
                m.quad(indoor(0.38), rgb(0xd0d1cc), at(-0.122, v - 0.022, 0.0115), at(0.052, v - 0.022, 0.0115), at(0.052, v - 0.012, 0.0115), at(-0.122, v - 0.012, 0.0115), None, None, None);
            }
            m.rod(dim, rgb(0x55656d), at(0.095, -0.01, 0.01), at(0.095, -0.01, 0.035), 0.030, 18., 0.026, true);
            m.box_(dim, rgb(0x6b7b83), at(0.095, -0.01, 0.045), [0.07, 0.014, 0.018]);
            button(-0.06, -0.115, 0.014, rgb(0xd9a625), 0.6);
            button(0.0, -0.120, 0.014, rgb(0xd9a625), 0.6);
        }
    }
    // 가운데의 비스듬한 서류판: 앞면에 스위치가 둘 있는 두꺼운 상자
    // 중앙 두 세로 화면의 아랫줄 단추가 보이도록 눈높이에서 깊이와 기울기를 추정했다.
    let (depth, slope, page, lines) = (0.215, 0.14, 0.20, 0.195);
    let tray = |u: f64, v: f64, h: f64| [EYE[0] + u, 2.185 + v * slope + h, EYE[2] - 0.50 - v];
    let slab = |h: f64| [tray(-0.24, 0., h), tray(0.24, 0., h), tray(0.24, depth, h), tray(-0.24, depth, h)];
    let [p, q, u, v] = slab(0.055);
    m.loft(dim, tint(black, 1.15), &slab(-0.05), &slab(0.055), true);
    m.quad(dim, tint(black, 1.25), p, q, u, v, None, None, None);
    m.quad(indoor(0.36), rgb(0xd9d8d1), tray(-0.215, 0.02, 0.057), tray(0.205, 0.02, 0.057), tray(0.205, page, 0.057), tray(-0.215, page, 0.057), None, None, None);
    text.card(finish(0.7, 0., 0., 0.), PAPER, tray(-0.21, lines, 0.0585), tray(0.20, lines, 0.0585), tray(0.20, 0.025, 0.0585), tray(-0.21, 0.025, 0.0585));
    for x in [-0.17, 0.13] {
        m.box_(dim, rgb(0x0e1012), tray(x, -0.003, 0.004), [0.030, 0.058, 0.010]);
        m.box_(dim, rgb(0x3b3e41), tray(x, -0.009, 0.012), [0.022, 0.026, 0.008]);
        m.box_(indoor(0.4), rgb(0xd9d8d2), tray(x, -0.0135, 0.018), [0.010, 0.003, 0.001]);
    }
    m.rod(dim, rgb(0x15171a), tray(0.24, 0.10, 0.), tray(0.315, 0.10, 0.), 0.024, 14., 0.024, true);
    m.rod(indoor(0.42), rgb(0xd8bd2e), tray(0.262, 0.10, 0.), tray(0.290, 0.10, 0.), 0.0245, 14., 0.0245, false);
    // 상판에 놓인 것: 이름표가 붙은 단추와 돌리는 스위치
    let on = |deg: f64, r: f64, h: f64| {
        let t = deg * js::PI / 180.;
        [EYE[0] + r * js::sin(t), 2.170 + (r - 0.50) * 0.083 + h, EYE[2] - r * js::cos(t)]
    };
    let tag = |deg: f64, r: f64| m.box_(indoor(0.40), rgb(0xd9d8d2), on(deg, r, 0.003), [0.042, 0.003, 0.012]);
    for (deg, r, c) in [(-36., 0.80, 0xc22a22), (-31.5, 0.80, 0xe2e6e2), (-27., 0.80, 0xe2e6e2), (31., 0.72, 0xd9a625), (31., 0.60, 0xd9a625)] {
        if stock.dragon && (deg == -31.5 || deg == -27.) {
            continue; // 청룡의 사각 스위치는 dragon_desk에서 만든다.
        }
        m.rod(STEEL, SILVER, on(deg, r, 0.), on(deg, r, 0.010), 0.017, 14., 0.017, true);
        m.rod(indoor(0.55), rgb(c), on(deg, r, 0.006), on(deg, r, 0.018), 0.012, 14., 0.011, true);
        tag(deg, r - 0.032);
    }
    for (deg, r) in [(-41., 0.80), (66., 0.72), (76., 0.72)] {
        m.box_(STEEL, rgb(0xa9acab), on(deg, r, 0.003), [0.050, 0.006, 0.050]);
        m.rod(dim, rgb(0x1a1c1e), on(deg, r, 0.004), on(deg, r, 0.026), 0.016, 14., 0.013, true);
        m.box_(dim, rgb(0x2a2d30), on(deg, r, 0.030), [0.008, 0.012, 0.034]);
        tag(deg, r - 0.042);
    }
    // 비상 단추: 붉은 버섯과 흰 고리
    m.rod(indoor(0.4), rgb(0xdedcd6), on(57., 0.70, 0.), on(57., 0.70, 0.006), 0.034, 18., 0.034, true);
    m.rod(indoor(0.6), rgb(0xc21f1c), on(57., 0.70, 0.006), on(57., 0.70, 0.030), 0.020, 18., 0.027, true);
    // 덮개 위의 책과 서류철
    m.box_(dim, rgb(0x2b5fae), [0.50, 2.478, EYE[2] - 0.99], [0.27, 0.030, 0.19]);
    m.box_(dim, rgb(0xd9d8d2), [0.78, 2.480, EYE[2] - 0.76], [0.17, 0.034, 0.24]);
    m.box_(dim, rgb(0x1b1d20), [0.78, 2.499, EYE[2] - 0.76], [0.18, 0.004, 0.25]);
    // 손잡이: 왼쪽에 둘(전후진, 제동), 서류판 오른쪽에 하나(역행), 그 오른쪽의 막대
    let lever = |deg: f64, r: f64| {
        let p = on(deg, r, 0.010);
        // 손잡이 홈과 눈금판이 둥글고 기울어진 운전대 속으로 묻히지 않게 한다.
        let slot = |h: f64| move |x: f64, z: f64| {
            let radius = js::hypot(&[p[0] - EYE[0] + x, p[2] - EYE[2] + z]);
            [p[0] + x, 2.170 + (radius - 0.50) / 12. + h, p[2] + z]
        };
        let rim = |h| [[-0.038, 0.085], [0.038, 0.085], [0.038, -0.085], [-0.038, -0.085]].map(|[x, z]| slot(h)(x, z));
        m.loft(dim, FRAMES, &rim(0.), &rim(0.009), true);
        m.sheet(dim, rgb(0x323539), &slot(0.009), -0.038, 0.085, 0.038, -0.085, None);
        m.sheet(dim, BLACK, &slot(0.010), -0.014, 0.074, 0.014, -0.074, None);
        for k in 0..=8 {
            let z = -0.060 + 0.015 * k as f64;
            m.sheet(indoor(0.38), IVORY, &slot(0.0105), -0.032, z + 0.001, -0.021, z - 0.001, None);
        }
        // 홈 옆의 눈금: 흰 선, 가운데의 녹색 구간, 가까운 끝의 빨강
        for (c, z, l) in [(rgb(0xd9d8d2), -0.02, 0.12), (rgb(0x3f9a58), -0.03, 0.045), (rgb(0xb8312b), 0.055, 0.02)] {
            let offset = if l < 0.1 { 0.0115 } else { 0.0105 };
            m.sheet(indoor(0.34), c, &slot(offset), 0.027, z + l * 0.5, 0.033, z - l * 0.5, None);
        }
    };
    lever(-60., 0.68);
    lever(-46., 0.68);
    lever(-32.5, 0.66);
    lever(26., 0.60);
    lever(46., 0.62);
    // 오른쪽 막대의 고무 주름
    {
        let t = 46. * js::PI / 180.;
        let p = [EYE[0] + 0.62 * js::sin(t), 2.19, EYE[2] - 0.62 * js::cos(t)];
        for k in 0..5 {
            let (y, r) = (p[1] + 0.011 * k as f64, 0.036 - 0.004 * k as f64);
            m.rod(RUBBERY, rgb(0x17191b), [p[0], y, p[2]], [p[0], y + 0.010, p[2]], r, 14., r * 0.80, true);
        }
    }
    for (deg, c) in [(37., rgb(0xd9a625)), (62., rgb(0xc22a22)), (72., rgb(0xd8d9d6))] {
        let t = deg * js::PI / 180.;
        let p = [EYE[0] + 0.60 * js::sin(t), 2.185, EYE[2] - 0.60 * js::cos(t)];
        m.rod(indoor(0.5), c, p, [p[0], p[1] + 0.022, p[2]], 0.022, 14., 0.020, true);
    }
    // 운전대 양 끝에 이어진 옆 장: 왼쪽은 돌리는 스위치 여섯과 송수화기, 오른쪽은 스위치와 서랍
    for s in SIDES {
        let (x, zc, y) = (s * 1.10, EYE[2] + 0.34, 2.10);
        let (w, l) = (0.40, 0.92);
        m.box_(dim, rgb(0x24272a), [x, (CAB_FLOOR + y) / 2., zc], [w, y - CAB_FLOOR, l]);
        m.box_(dim, tint(black, 1.2), [x, y + 0.008, zc], [w + 0.03, 0.022, l + 0.02]);
        let face = x - s * (w / 2. + 0.002);
        for (h, tall) in [(1.70, 0.28), (1.955, 0.17)] {
            for d in SIDES {
                m.box_(dim, rgb(0x34383c), [face, h, zc + d * 0.225], [0.008, tall, 0.42]);
                m.box_(STEEL, rgb(0x9a9d9d), [face - s * 0.010, h + tall * 0.32, zc + d * 0.225], [0.014, 0.014, 0.09]);
            }
        }
        for r in 0..2 {
            for i in 0..3 {
                let (u, v) = (x - 0.10 + 0.13 * r as f64, zc - 0.34 + 0.115 * i as f64);
                m.box_(STEEL, rgb(0xa9acab), [u, y + 0.021, v], [0.056, 0.005, 0.056]);
                m.rod(dim, rgb(0x1a1c1e), [u, y + 0.022, v], [u, y + 0.044, v], 0.018, 14., 0.015, true);
                m.box_(dim, rgb(0x2c3034), [u, y + 0.048, v], [0.009, 0.012, 0.040]);
                m.box_(indoor(0.40), rgb(0xd9d8d2), [u, y + 0.020, v + 0.040], [0.052, 0.003, 0.013]);
            }
        }
        if s < 0. {
            // 송수화기와 말린 줄
            m.housing(dim, rgb(0x15181a), [x, y + 0.035, zc + 0.24], [0.085, 0.035, 0.24], 0.015, 'z', 2.);
            for d in SIDES {
                m.housing(dim, rgb(0x15181a), [x, y + 0.050, zc + 0.24 + d * 0.090], [0.075, 0.040, 0.065], 0.015, 'y', 3.);
            }
            for k in 0..9 {
                m.rod(RUBBERY, BLACK, [x - 0.09, y + 0.030, zc + 0.16 + 0.018 * k as f64], [x - 0.09, y + 0.030, zc + 0.170 + 0.018 * k as f64], 0.011, 8., 0.011, true);
            }
        } else {
            m.box_(indoor(0.36), rgb(0xd9d8d1), [x, y + 0.022, zc + 0.25], [0.21, 0.004, 0.297]);
            m.box_(dim, rgb(0x2a2d31), [x, y + 0.026, zc + 0.115], [0.12, 0.008, 0.022]);
        }
    }
    // 앞 벽: 덮개 앞면의 송풍구
    for k in -3..=3 {
        let t = (k as f64 * 17.) * js::PI / 180.;
        let p = |r: f64, o: f64, y: f64| [EYE[0] + r * js::sin(t + o), y, EYE[2] - r * js::cos(t + o)];
        m.quad(dim, rgb(0x0a0b0c), p(1.035, -0.10, 2.4605), p(1.035, 0.10, 2.4605), p(1.065, 0.10, 2.4575), p(1.065, -0.10, 2.4575), None, None, None);
    }
    // 기관사 의자: 목 받침이 있는 짙은 의자
    let (y, c) = (CAB_FLOOR, CHAIR);
    let blue = rgb(if stock.dragon { 0x294879 } else { 0x2a2f3a });
    m.rod(dim, rgb(0x4a4d50), [0., y, c], [0., y + 0.36, c], 0.07, 12., 0.055, true);
    m.housing(dim, blue, [0., y + 0.42, c - 0.02], [0.50, 0.13, 0.50], 0.06, 'y', 3.);
    m.housing(dim, blue, [0., y + 0.86, c + 0.27], [0.48, 0.66, 0.13], 0.06, 'z', 3.);
    m.housing(dim, blue, [0., y + 1.29, c + 0.30], [0.30, 0.19, 0.10], 0.05, 'z', 3.);
    for s in SIDES {
        m.housing(dim, rgb(0x1d1f22), [s * 0.29, y + 0.68, c + 0.02], [0.06, 0.05, 0.34], 0.02, 'z', 2.);
    }
}

// ---------------------------------------------------------------- 글자
const SHEET: [f64; 2] = [1024., 1024.];
const fn cell(x: f64, y: f64, w: f64, h: f64) -> Rect {
    [x / SHEET[0], y / SHEET[1], w / SHEET[0], h / SHEET[1]]
}
const TCMS_ART: Rect = cell(320., 640., 320., 240.);
const SPEED_ART: Rect = cell(640., 640., 200., 280.);
const RUN_ART: Rect = cell(0., 832., 320., 192.);
const SET_NUMBER: Rect = cell(512., 512., 200., 100.);
/// 천장의 홈, 운전대의 서류, 의자 천(일반실, 우등실).
const GROOVES: Rect = cell(4., 516., 120., 120.);
const PAPER: Rect = cell(132., 516., 240., 120.);
const FABRIC: [Rect; 2] = [cell(850., 516., 80., 400.), cell(938., 516., 80., 400.)];
/// 표시기의 너비와 높이(m).
const BOARD: UV = [0.455, 0.215];
fn board(car: usize) -> Rect {
    cell((car % 2) as f64 * 512., (car / 2) as f64 * 128., 256., 124.)
}
fn seats(car: usize) -> Rect {
    cell((car % 2) as f64 * 512. + 262., (car / 2) as f64 * 128. + 2., 138., 76.)
}
fn unit(car: usize) -> Rect {
    cell((car % 2) as f64 * 512. + 262., (car / 2) as f64 * 128. + 84., 138., 38.)
}
fn prints(stock: &Stock, lit: bool) -> crate::texture::Texture {
    let (dragon, cars) = (stock.dragon, stock.cars);
    canvas_map_later(SHEET[0], SHEET[1], move |c, w, h| {
        c.clear_rect(0., 0., w, h);
        if lit {
            c.set_fill_style(hex(0));
            c.fill_rect(0., 0., w, h);
        }
        c.set_text_align(Align::Center);
        c.set_text_baseline(Baseline::Middle);
        let write = |s: &str, x: f64, y: f64, size: f64, weight: u16, tint: u32| {
            c.set_fill_style(hex(tint));
            c.set_font(Font::new(LETTERS, weight, size));
            c.fill_text(s, x, y, None);
        };
        let block = |tint: u32, x: f64, y: f64, w: f64, h: f64| {
            c.set_fill_style(hex(tint));
            c.fill_rect(x, y, w, h);
        };
        // 표시기의 호차 칸만 쓴다. 번호와 행선의 칸은 열차마다 다르다(signs.rs).
        let first = if dragon { "160" } else { "150" };
        for (i, car) in cars.iter().enumerate() {
            let (x, y) = ((i % 2) as f64 * 512., (i / 2) as f64 * 128.);
            block(0x0c0d0e, x, y, 256., 124.);
            write(&format!("{}호차", i + 1), x + 70., y + 34., 44., 700, 0x5ce06a);
            // 점 표시기의 눈금
            for k in 0..52 {
                block(0x0c0d0e, x + 5. * k as f64, y, 1.1, 124.);
            }
            for k in 0..25 {
                block(0x0c0d0e, x, y + 5. * k as f64, 256., 1.1);
            }
            if !lit {
                write("좌석번호", x + 331., y + 20., 25., 600, 0xf0efe9);
                // 3호차 첫 열은 D에만 전동 휠체어 자리가 있고 A는 짐칸이다.
                let first_seat = if dragon && car.layout == Layout::Accessible { "1D" } else { "1A" };
                write(&format!("{}D→{first_seat}", car.layout.rows()), x + 331., y + 55., 36., 700, 0xf0efe9);
                let set = if dragon { 1 } else { 5 };
                write(&format!("{first}{set}0{}", i + 1), x + 331., y + 104., 34., 600, 0x20242a);
            }
        }
        if !lit {
            write(if dragon { "601" } else { "505" }, 612., 562., 92., 700, 0x14171b);
        }
        // 차량 상태 화면: 압력계 셋, 전동기마다의 막대, 아래의 단추
        block(0x15181b, 320., 640., 320., 240.);
        block(0x2a3036, 320., 640., 320., 18.);
        write("2026-03-26  09:59", 384., 650., 12., 500, 0xdfe5e5);
        write("운전모드: ATP", 500., 650., 13., 600, 0xe8c44a);
        write("MC-IC: 67", 596., 650., 12., 500, 0xe8c44a);
        let line = |tint: u32, w: f64, a: [f64; 2], b: [f64; 2]| {
            c.set_stroke_style(hex(tint));
            c.set_line_width(w);
            c.begin_path();
            c.move_to(a[0], a[1]);
            c.line_to(b[0], b[1]);
            c.stroke();
        };
        for k in 0..3 {
            let y = 706. + 60. * k as f64;
            c.set_stroke_style(hex(0xe8ecec));
            c.set_line_width(2.5);
            c.begin_path();
            c.arc(360., y, 26., js::PI, js::PI * 2.);
            c.stroke();
            for i in 0..=8 {
                let a = js::PI * (1. + i as f64 / 8.);
                line(0xe8ecec, 1.5, [360. + 20. * js::cos(a), y + 20. * js::sin(a)], [360. + 26. * js::cos(a), y + 26. * js::sin(a)]);
            }
            let a = js::PI * (1.25 + 0.12 * k as f64);
            line(0xe0503c, 2.5, [360., y], [360. + 22. * js::cos(a), y + 22. * js::sin(a)]);
            write(["7.1", "0.0", "0.0"][k], 360., y + 9., 12., 600, 0xf2f4f4);
        }
        block(0x2f9a57, 398., 672., 6., 150.);
        block(0xc83a32, 398., 672., 6., 34.);
        for k in 0..12 {
            let y = 672. + 13. * k as f64;
            block(0x59606a, 414., y + 9., 214., 1.);
            block(0xd8a43a, 414., y, 150. + 9. * (k % 5) as f64, 4.);
            write(&format!("{}", k + 1), 634., y + 3., 8., 500, 0xdfe5e5);
        }
        for k in 0..8 {
            block(0x4a5055, 322. + 40. * k as f64, 838., 36., 18.);
            block(0x3a4045, 322. + 40. * k as f64, 859., 36., 18.);
        }
        // 속도계: 눈금 0~400과 옆의 단추
        block(0x14306a, 640., 640., 200., 280.);
        for k in 0..=40 {
            let a = js::PI * (0.75 + 1.5 * k as f64 / 40.);
            let r0 = if k % 5 == 0 { 58. } else { 66. };
            line(0xf4f6f8, if k % 5 == 0 { 3. } else { 1.5 }, [728. + r0 * js::cos(a), 736. + r0 * js::sin(a)], [728. + 74. * js::cos(a), 736. + 74. * js::sin(a)]);
        }
        for k in 0..=4 {
            let a = js::PI * (0.75 + 1.5 * k as f64 / 4.);
            write(&format!("{}", k * 100), 728. + 43. * js::cos(a), 736. + 43. * js::sin(a), 14., 600, 0xf4f6f8);
        }
        write("km/h", 728., 826., 16., 500, 0xd6e0f0);
        for k in 0..3 {
            block(0xd6e0f0, 660., 850. + 14. * k as f64, 120. - 24. * k as f64, 3.);
        }
        for k in 0..9 {
            block(0x24488e, 814., 650. + 29. * k as f64, 22., 22.);
            write(&format!("F{}", k + 1), 825., 661. + 29. * k as f64, 11., 600, 0xe8eef6);
        }
        // 운전 정보와 TCMS에 그려진 시각·거리·설정속도·압력은 고정 예시다. 열차마다 다른 번호와 행선은 적지 않는다.
        block(0x07090c, 0., 832., 320., 192.);
        write("운전 정보", 160., 846., 17., 600, 0xf2f4f4);
        write("09:59:23", 284., 845., 15., 600, 0xf2f4f4);
        let n = cars.len();
        block(0x4a5560, 8., 872., 304., 1.);
        for k in 0..n {
            let w = 280. / n as f64;
            let x = 20. + w * k as f64;
            block(0xc9d6dc, x, 880., w - 4., 17.);
            block(0x07090c, x + 1.5, 881.5, w - 7., 14.);
            write(&format!("{}", k + 1), x + w / 2. - 2., 889., 12., 600, 0xf2f4f4);
            block(0x7f8a92, x + 4., 898., 7., 4.);
            block(0x7f8a92, x + w - 15., 898., 7., 4.);
        }
        line(0x59a7e0, 2., [20., 875.], [300., 875.]);
        write("누적거리", 50., 922., 13., 500, 0xc8d0d4);
        write("14808 m", 50., 942., 15., 600, 0x79e34b);
        write("설정속도", 160., 918., 16., 600, 0xf2f4f4);
        write("150", 160., 952., 48., 700, 0x79e34b);
        write("추진명령치", 268., 922., 13., 500, 0xc8d0d4);
        write("0 %", 280., 942., 15., 600, 0x79e34b);
        for k in 0..8 {
            block(if k > 5 { 0xb03a4a } else { 0x2f6fd8 }, 5. + 39. * k as f64, 986., 37., 32.);
            block(0x1f57b4, 6.5 + 39. * k as f64, 987.5, 34., 29.);
            block(0xe8eef6, 12. + 39. * k as f64, 998., 23., 3.);
            block(0xe8eef6, 15. + 39. * k as f64, 1005., 17., 3.);
        }
        if !lit {
            // 천장의 가로 홈: 1 m에 스물넷
            for k in 0..24 {
                block(0x96958d, 2., 517. + 5. * k as f64, 124., 1.5);
                block(0xb7b6ae, 2., 518.5 + 5. * k as f64, 124., 0.8);
            }
            // 두 쪽짜리 서류의 글줄
            for page in 0..2 {
                let x = 140. + 122. * page as f64;
                block(0x2f3a4a, x, 522., 78., 3.);
                for k in 0..17 {
                    let long = 60. + ((k * 37 + page * 23) % 45) as f64;
                    block(0x7c7f82, x, 531. + 6. * k as f64, long, 1.3);
                }
            }
            block(0x9a9a94, 252., 518., 1., 116.);
        }
        // 의자 천: 짧고 긴 실이 세로로 늘어선 무늬. 우등실은 점이 지그재그로 놓인다.
        let thread = match (dragon, lit) {
            (true, false) => [0x9d9b98, 0xaa9a94],
            (true, true) => [0x4c4f53, 0x4d443f],
            (false, false) => [0x4a6fc2, 0x4c5aa6],
            (false, true) => [0x20315e, 0x22294e],
        };
        let mut dice = 0x9e37_79b9u32;
        let mut roll = |n: u32| {
            dice ^= dice << 13;
            dice ^= dice >> 17;
            dice ^= dice << 5;
            f64::from(dice % n)
        };
        // 한 칸이 1 mm쯤이다. 실은 6 mm마다 한 줄이고 굵기는 1 mm 남짓이다.
        for k in 0..14 {
            let x = 851. + 5.7 * k as f64;
            let mut y = 517. + roll(16);
            while y < 910. {
                let long = 3. + roll(13);
                if roll(10) < 7. {
                    block(thread[0], x + 0.5 * roll(3), y, 1.1, js::min(long, 914. - y));
                }
                y += long + 1.5 + roll(5);
            }
        }
        for k in 0..66 {
            for i in 0..13 {
                let x = 940. + 6. * i as f64 + if k % 8 < 4 { (k % 4) as f64 } else { 4. - (k % 4) as f64 };
                block(thread[1], x, 518. + 6. * k as f64, 1.6, 2.2);
            }
        }
    })
}
const PANE_GLASS: Mat = mat("emu glass");
const WINDSCREEN: Mat = mat("emu windscreen");
fn furnish(kit: &Surfaces, stock: &Stock) {
    // 옆창, 등 덮개와 문 유리는 기존 양면 착색을 유지한다.
    if !kit.has(PANE_GLASS) {
        kit.set(
            "emu glass",
            Material { vertex_colors: true, transparent: true, depth_write: false, opacity: 0.70, roughness: 0.05, metalness: 0.05, side: Side::Front, ..Material::standard() },
        );
    }
    // set은 양면으로 등록하므로 앞유리만 외측에 같은 착색을 따로 입힌다.
    if !kit.has(WINDSCREEN) {
        let mut outer = (*kit.material(PANE_GLASS)).clone();
        outer.side = Side::Front;
        kit.set_apart("emu windscreen", outer);
    }
    if kit.has(stock.labels) {
        return;
    }
    let print = Material {
        map: Some(Arc::new(prints(stock, false))),
        emissive: color(0xffffff),
        emissive_intensity: SIGN_GLOW,
        emissive_map: Some(Arc::new(prints(stock, true))),
        transparent: true,
        depth_write: false,
        roughness: 0.4,
        polygon_offset: Some([-1., -2.]),
        ..Material::standard()
    };
    kit.set(stock.keys[1], print.clone());
    kit.set(stock.keys[0], print);
}
fn markings(text: &CoachMesh, stock: &Stock, car: Coach, index: usize) {
    let f = finish(0.4, 0., 0., 0.);
    for s in SIDES {
        let label = |rect: Rect, at: Skin, z: f64, y: f64, w: f64, h: f64| {
            let p = |u: f64, v: f64| raise(facing(at, z - s * u * w / 2., y + v * h / 2.), 0.008);
            text.card(f, rect, p(-1., 1.), p(1., 1.), p(1., -1.), p(-1., -1.));
        };
        let body = plain(stock, s);
        let out = if car.cab { 1. } else { -1. };
        let z = car.door() - out * 1.92;
        let lead = signs::Face::Emu.lead();
        let [along, up, w, h] = signs::place(lead, BOARD);
        label(signs::within(board(index), lead), &body, z - s * along, 2.40 + up, w, h);
        label(seats(index), &body, z, 2.17, 0.27, 0.144);
        label(unit(index), &body, car.door() - out * 1.55, 1.085, 0.25, 0.07);
        if car.cab {
            let nose = stock.side(s);
            if stock.dragon {
                label(unit(index), &nose, stock.joints[1][0][0] + 0.42, 1.075, 0.25, 0.07);
            }
            // 이음의 세 자리 차호 중심은 503·504호 사선과 525호 측면에서 추정했다.
            let (d, y) = if stock.dragon {
                (stock.joints[1][0][0] + 0.40, 1.965)
            } else {
                (4.11, 1.985)
            };
            label(SET_NUMBER, &nose, d, y, 0.50, 0.25);
        }
    }
}
/// 표시기에서 열차마다 다른 칸.
fn boards(stock: &Stock, car: Coach) -> CoachMesh {
    let text = mesh();
    let z = car.door() - if car.cab { 1.92 } else { -1.92 };
    for s in SIDES {
        let body = plain(stock, s);
        for cell in signs::Face::Emu.cells() {
            let [along, up, w, h] = signs::place(cell, BOARD);
            let p = |u: f64, v: f64| raise(facing(&body, z - s * (along + u * w / 2.), 2.40 + up + v * h / 2.), 0.008);
            text.card(finish(0.4, 0., 0., 0.), cell, p(-1., 1.), p(1., 1.), p(1., -1.), p(-1., -1.));
        }
    }
    text
}

// ---------------------------------------------------------------- 편성
fn coach(stock: &Stock, car: Coach, index: usize, rows: Option<&CoachMesh>, lights: Lights, front_pane: &FrontPane) -> Shapes {
    let near = rows.is_some();
    let (body, glass, text) = (mesh(), mesh(), mesh());
    if car.cab {
        nose(&body, &glass, front_pane, stock, near);
    } else {
        gangway(&body, stock, car, -1., near);
    }
    gangway(&body, stock, car, 1., near);
    for s in SIDES {
        wall(&body, &glass, stock, car, s, near);
    }
    roof(&body, stock, car, near);
    underside(&body, car, near);
    body.outdoors();
    if let Some(seating) = rows {
        cabin(&body, &text, seating, stock, car, index);
        if stock.dragon {
            dragon_saloon::detail(&body, &glass, seating, stock, car, index);
        } else {
            saloon::detail(&body, &text, &glass, seating, stock, car, index);
        }
    }
    markings(&text, stock, car, index);
    let whole = Shapes::pack(body, glass, text);
    Shapes { body: lights.wire(&whole.body, false), ..whole }
}
fn den(stock: &Stock, lights: Lights) -> Shapes {
    let (body, text) = (mesh(), mesh());
    cockpit(&body, &text, stock);
    desk::detail(&body, &text, stock);
    if stock.dragon {
        dragon_desk::detail(&body);
    }
    let whole = Shapes::pack(body, mesh(), text);
    Shapes { body: lights.wire(&whole.body, true), ..whole }
}
fn attach(model: &mut Model, stock: &Stock, list: &mut Vec<usize>, shapes: &Shapes, node: usize, tail: bool) {
    pin(model, stock.labels, list, shapes, node, tail)
}
fn pin(model: &mut Model, labels: Mat, list: &mut Vec<usize>, shapes: &Shapes, node: usize, tail: bool) {
    let paint = BODY[tail as usize];
    for (g, material) in [(&shapes.body, paint), (&shapes.glass, PANE_GLASS), (&shapes.text, labels)] {
        if g.indices.is_empty() {
            continue;
        }
        let mut draw = Draw::new(Shape::Coach(g.clone()), material);
        (draw.node, draw.visible, draw.receive_shadow) = (node, false, true);
        draw.cast_shadow = material == paint;
        list.push(model.push(draw));
    }
}
#[cfg(test)]
pub(super) fn make(kit: &Surfaces) -> Detail {
    make_with_controls(kit).0
}
pub(super) type Control = super::Control;
pub(super) type Controls = Vec<Control>;
pub(super) fn make_with_controls(kit: &Surfaces) -> (Detail, Controls) {
    build(kit, &EUM, RUNNING)
}
#[cfg(test)]
pub(super) fn make_with_lights(kit: &Surfaces, lights: Lights) -> Detail {
    build(kit, &EUM, lights).0
}
pub(super) fn build(kit: &Surfaces, stock: &Stock, lights: Lights) -> (Detail, Controls) {
    furnish(kit, stock);
    for (key, on) in [(stock.labels, lights.board), (stock.desk, lights.desk)] {
        kit.edit(key, false, |m| m.emissive_intensity = if on { SIGN_GLOW } else { 0. });
    }
    super::guide::furnish(kit);
    signs::furnish(kit);
    kit.edit(signs::SIGN, false, |m| m.emissive_intensity = if lights.board { SIGN_GLOW } else { 0. });
    kit.edit(super::guide::SCREEN, false, |m| m.emissive_intensity = if lights.board { super::guide::GLOW } else { 0. });
    consist(stock, lights)
}
const SIGN_GLOW: f64 = 1.25;
fn consist(stock: &Stock, lights: Lights) -> (Detail, Controls) {
    let n = stock.cars.len();
    let mut controls = Controls::new();
    let mut model = Model::default();
    for _ in 0..n {
        model.node(0, Matrix4::new());
    }
    let still = |p: V| posed(v3(p[0], p[1], p[2]), Euler::new(0., 0., 0.));
    let tilt = |p: V, a: f64| posed(v3(p[0], p[1], p[2]), Euler::new(a, 0., 0.));
    let leaves = [false, true].map(|reverse| {
        SIDES.map(|s| {
            [true, false].map(|near| {
                let l = leaf(stock, s, reverse, near);
                Shapes { body: lights.wire(&l.body, false), ..l }
            })
        })
    });
    let chairs = [false, true].map(|superior| {
        let c = chair(stock, superior);
        Shapes { body: lights.wire(&c.body, false), ..c }
    });
    let (frame, motors, axle, pickup) = (truck(), traction_motors(), wheelset(), collector(stock));
    let wipers = SIDES.map(|s| wiper(stock, s));
    let steps = SIDES.map(|s| step(stock, s));
    let den = den(stock, lights);
    let crew = crew();
    let crew = Shapes { body: lights.wire(&crew.body, true), ..crew };
    let front_pane = FrontPane::new();
    let mut cars = Vec::with_capacity(n);
    let mut made: Vec<(Coach, Shapes, Shapes, Shapes)> = vec![];
    for (i, &spec) in stock.cars.iter().enumerate() {
        let turned = spec.turned;
        let mut car = Car { turned, ..Car::default() };
        let node = if turned { model.node(i + 1, posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.))) } else { i + 1 };
        let key = Coach { turned: false, ..spec };
        let seating = mesh();
        let mut near = coach(stock, spec, i, Some(&seating), lights, &front_pane);
        let mut middle = coach(stock, spec, i, None, lights, &front_pane);
        let mut rows = Shapes::pack(seating, mesh(), mesh());
        if let Some((_, a, b, seats)) = made.iter().find(|k| k.0 == key) {
            (near.body, near.glass) = (a.body.clone(), a.glass.clone());
            (middle.body, middle.glass) = (b.body.clone(), b.glass.clone());
            rows.body = seats.body.clone();
        } else {
            rows.body = lights.wire(&rows.body, false);
        }
        attach(&mut model, stock, &mut car.near, &near, node, turned);
        attach(&mut model, stock, &mut car.middle, &middle, node, turned);
        signs::fit(&mut model, [&mut car.near, &mut car.middle], boards(stock, spec), node, true);
        guide(spec, |list, wall| super::guide::fit(&mut model, &mut car, node, list, wall));
        // 의자와 충전함·승객은 같은 마디에서 -z를 본다.
        let (rows_z, offset) = spec.seating();
        let rows_node = if offset == 0. { i + 1 } else { model.node(i + 1, still([0., 0., offset])) };
        attach(&mut model, stock, &mut car.near, &rows, rows_node, turned);
        made.push((key, near, middle, rows));
        if spec.cab {
            let mut pane = Draw::new(Shape::Coach(front_pane.get().unwrap().clone()), WINDSCREEN);
            (pane.node, pane.visible, pane.receive_shadow, pane.cast_shadow) = (node, false, true, false);
            car.near.push(model.push(pane));
        }
        // 승강문
        let z = spec.door();
        let reverse = z > 0.;
        let home = if reverse { posed(v3(0., 4., z), Euler::new(js::PI, 0., 0.)) } else { still([0., 0., z]) };
        car.leaves = Some([0, 1].map(|slot| {
            let hinge = model.node(node, home);
            let [near, mid] = &leaves[reverse as usize][slot];
            attach(&mut model, stock, &mut car.near, near, hinge, turned);
            attach(&mut model, stock, &mut car.middle, mid, hinge, turned);
            (hinge, home)
        }));
        for (k, s) in SIDES.into_iter().enumerate() {
            let home = still([-s * STOW, 0., z]);
            let slide = model.node(node, home);
            attach(&mut model, stock, &mut car.steps, &steps[k], slide, turned);
            car.joints.push(Joint { part: Part::Door(k), node: slide, home, motion: Motion::Slide([s * STOW, 0., 0.]) });
        }
        // 의자는 한 모양을 자리마다 놓는다. 운행 방향을 보게 돌아 있다.
        let mut seats = Draw::new(Shape::Coach(chairs[spec.superior as usize].body.clone()), BODY[turned as usize]);
        (seats.node, seats.visible, seats.receive_shadow) = (rows_node, false, true);
        for (row, z) in rows_z.into_iter().enumerate() {
            for (x, kind) in places(stock, spec.superior).into_iter().zip(spec.layout.places(row)) {
                if kind == Place::Chair {
                    seats.instances.push(Instance::new(&still([x, FLOOR, z]), [1.; 3]));
                }
            }
        }
        seats.bound();
        let mut weave = seats.clone();
        (weave.shape, weave.material, weave.cast_shadow) = (Shape::Coach(chairs[spec.superior as usize].text.clone()), stock.labels, false);
        weave.bound();
        car.near.push(model.push(seats));
        car.near.push(model.push(weave));
        // 대차와 바퀴
        for z in spec.bogies() {
            let home = still([0., 0., z]);
            let swivel = model.node(node, home);
            car.joints.push(Joint { part: Part::Bogie, node: swivel, home, motion: Motion::Turn([0., 1., 0.], 1.) });
            attach(&mut model, stock, &mut car.near, &frame, swivel, turned);
            if !spec.cab {
                attach(&mut model, stock, &mut car.near, &motors, swivel, turned);
            }
            for d in SIDES {
                let home = still([0., WHEEL, d * AXLES / 2.]);
                let spin = model.node(swivel, home);
                // 앞으로 구를 때 바퀴의 위가 앞(편성의 -z)으로 간다.
                car.joints.push(Joint { part: Part::Wheels, node: spin, home, motion: Motion::Turn([if turned { 1. } else { -1. }, 0., 0.], 1.) });
                attach(&mut model, stock, &mut car.near, &axle, spin, turned);
            }
        }
        if spec.collector {
            // 접은 자세가 0, 전차선에 닿은 자세가 1이다. 앞쪽 것만 올려 둔다.
            let up = if turned { 0. } else { 1. };
            let arm = [(PANTO_ROOT, &pickup.lower), ([0., 0., -ARMS[0]], &pickup.upper), ([0., 0., ARMS[1]], &pickup.head)];
            let mut parent = node;
            for ((origin, shapes), [rest, angle]) in arm.into_iter().zip(PANTO_TURNS) {
                let home = tilt(origin, rest);
                let joint = Joint { part: Part::Pantograph, node: model.nodes.len(), home, motion: Motion::Turn([1., 0., 0.], angle) };
                parent = model.node(parent, joint.at(up));
                attach(&mut model, stock, &mut car.near, shapes, parent, turned);
                attach(&mut model, stock, &mut car.middle, shapes, parent, turned);
                car.joints.push(joint);
            }
        }
        if spec.cab {
            pin(&mut model, stock.desk, &mut car.near, &den, node, turned);
            if !turned {
                attach(&mut model, stock, &mut car.driver, &crew, node, turned);
            }
            for (k, s) in SIDES.into_iter().enumerate() {
                let (p, up) = wiper_root(stock, s);
                let home = still(p);
                let pivot = model.node(node, home);
                let motion = shell::sweep(stock, up, s);
                car.joints.push(Joint { part: Part::Wiper, node: pivot, home, motion });
                attach(&mut model, stock, &mut car.near, &wipers[k], pivot, turned);
                controls.push((i, ["wiper_left", "wiper_right"][k], pivot, home, motion));
                attach(&mut model, stock, &mut car.middle, &wipers[k], pivot, turned);
            }
            desk::install(&mut model, &mut car, stock, i, node, lights, &mut controls);
        }
        cars.push(car);
    }
    (Detail { model, cars }, controls)
}

// ---------------------------------------------------------------- 자료
pub(super) const fn plan(name: &'static str, stock: &Stock, index: usize) -> CarPlan {
    let car = stock.cars[index];
    let half = car.half(stock);
    CarPlan {
        name,
        faces: [-half, half],
        bogies: if car.cab { CAB_BOGIES } else { MID_BOGIES },
        shared: [false; 2],
        driven: if car.cab { 0 } else { 4 },
        floor: FLOOR,
        turned: car.turned,
    }
}
const CARS: [CarPlan; 6] = [
    plan("우등실 제어차", &EUM, 0),
    plan("일반실 동력차(집전)", &EUM, 1),
    plan("일반실 동력차", &EUM, 2),
    plan("일반실 동력차", &EUM, 3),
    plan("일반실 동력차(집전)", &EUM, 4),
    plan("일반실 제어차", &EUM, 5),
];
const KORAIL: &str = "한국철도공사 KTX-이음 차량 안내";
const WIKI: &str = "영문 위키백과 KTX-Eum";
/// 226 kN으로 끌다가 6,080 kW에 닿은 뒤(96.8 km/h)에는 속도에 반비례한다.
const TRACTION: Curve = &[[0., 226.], [96.8, 226.], [120., 182.4], [150., 145.9], [180., 121.6], [210., 104.2], [240., 91.2], [260., 84.2], [286., 76.5]];
const BRAKING: Curve = &[[0., 0.75], [120., 0.75], [200., 0.62], [260., 0.50]];
const SPEC: Spec = Spec {
    name: "KTX-이음",
    cars: &CARS,
    width: source(3.15, KORAIL),
    height: source(4.0, KORAIL),
    axle_base: guess(AXLES, "옆 사진의 비율"),
    wheel: guess(WHEEL * 2., "옆 사진의 비율"),
    weight: source(318., KORAIL),
    seats: source(381, KORAIL),
    top_speed: source(260., KORAIL),
    power: source(6_080., KORAIL),
    traction: guess(TRACTION, "기동 견인력 226 kN(영문 위키백과)과 출력에서 계산. 곡선의 모양은 추정"),
    braking: guess(BRAKING, "상용 2.7 km/h/s라는 비공식 값과 260 km/h에서 제동 거리 2,430 m(한국철도공사)를 함께 보고 어림"),
    start_acceleration: source(2.0 / 3.6, WIKI),
    emergency_deceleration: guess(1.07, "260 km/h에서 제동 거리 2,430 m면 평균 1.07 m/s²"),
    electric_brake: source("회생과 저항", WIKI),
    supply: source("교류 25 kV 60 Hz", WIKI),
    signals: source(&[Signal::Ats, Signal::Atp, Signal::Tvm], WIKI),
    pantographs: source(2, "한국철도공사 전기 장치 그림. 2호차와 5호차"),
};
/// 켜고 끌 수 있는 화면. 네 모서리는 왼쪽 위에서 시계 방향이다. `panel_at`에서 계산한 값이고 시험이 맞는지 본다.
const SCREENS: [Screen; 4] = [
    Screen { name: "열차 상태(TCMS)", corners: [[-0.6630, 2.4183, -9.4638], [-0.4505, 2.4183, -9.6239], [-0.4038, 2.2439, -9.5618], [-0.6162, 2.2439, -9.4018]] },
    Screen { name: "신호(속도계)", corners: [[-0.2920, 2.4229, -9.7193], [-0.1549, 2.4229, -9.7522], [-0.1358, 2.2393, -9.6727], [-0.2729, 2.2393, -9.6398]] },
    Screen { name: "신호(예비)", corners: [[-0.0955, 2.4229, -9.7600], [0.0454, 2.4229, -9.7637], [0.0476, 2.2393, -9.6820], [-0.0934, 2.2393, -9.6783]] },
    Screen { name: "운전 정보", corners: [[0.5432, 2.3839, -9.4866], [0.7346, 2.3839, -9.2740], [0.6562, 2.2011, -9.2034], [0.4648, 2.2011, -9.4160]] },
];
pub(super) const CAB: Cab = Cab {
    eyes: [EYE, EYE],
    screens: &SCREENS,
    floor: CAB_FLOOR,
    proof: Proof::Guess("운전대의 배치는 현대로템의 운전실 사진, 눈과 의자의 자리는 앞유리 높이에서 어림"),
};
const fn aisle(z: [f64; 2]) -> Floor {
    Floor { x: [-0.32, 0.32], z, y: [FLOOR, FLOOR] }
}
const fn hall(z: [f64; 2]) -> Floor {
    Floor { x: [-1.38, 1.38], z, y: [FLOOR, FLOOR] }
}
// 제어차 칸막이는 z=11.28 ± 0.02 m에 있지만 가운데 1 m는 열려 있다.
// 통로는 칸막이의 승강대 쪽 면까지 같은 높이로 이어진다.
pub(super) const CAB_FLOORS: &[Floor] = &[aisle([-4.40, 11.30]), hall([11.30, 12.74])];
pub(super) const MID_FLOORS: &[Floor] = &[hall([-11.69, -10.23]), aisle([-10.23, 11.33])];
const ROOMS: [Room; 6] = [
    Room { car: 0, floors: CAB_FLOORS },
    Room { car: 1, floors: MID_FLOORS },
    Room { car: 2, floors: MID_FLOORS },
    Room { car: 3, floors: MID_FLOORS },
    Room { car: 4, floors: MID_FLOORS },
    Room { car: 5, floors: CAB_FLOORS },
];
pub const RIG: Rig = Rig { spec: &SPEC, cab: Some(&CAB), rooms: &ROOMS };

#[cfg(test)]
mod tests {
    use super::super::{cheongryong, rig};
    use super::*;
    use crate::seoul::intercity_schedule::IntercityKind as TimetableKind;
    use crate::scene::train_contact::Bounds;
    use crate::train::intercity::{IntercityKind, intercity_cars, intercity_lengths, make_intercity};

    fn sets() -> [(Detail, &'static Rig, IntercityKind); 2] {
        let kit = Surfaces::default();
        let sets = [
            (make(&kit), &RIG, IntercityKind::Eum),
            (cheongryong::make(&kit), &cheongryong::RIG, IntercityKind::Cheongryong),
        ];
        let front = kit.material(WINDSCREEN);
        let side = kit.material(PANE_GLASS);
        assert_eq!((front.side, side.side), (Side::Front, Side::Double));
        assert!(front.transparent && !front.depth_write && front.vertex_colors && front.force_single_pass);
        assert_eq!(
            (front.opacity, side.opacity, front.roughness, front.metalness),
            (0.70, 0.70, 0.05, 0.05)
        );
        sets
    }
    #[test]
    fn set_number_on_both_flanks() {
        let labels = mesh();
        markings(&labels, &EUM, EUM.cars[0], 0);
        let g = labels.take().body;
        for s in SIDES {
            let mut corners = 0;
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                if s * x > 1. && z + CAB_HALF < 6. {
                    // 8 mm의 도장면 오프셋까지 허용한다.
                    assert!(((z + CAB_HALF - 4.11).abs() - 0.25).abs() < 0.009);
                    assert!(((y - 1.985).abs() - 0.125).abs() < 0.009);
                    corners += 1;
                }
            }
            assert_eq!(corners, 4);
        }
    }
    fn check_windscreens(set: &Detail, kind: IntercityKind) {
        let draw = |i: &usize| &set.model.draws[*i];
        let last = set.cars.len() - 1;
        let mut panes = Vec::new();
        for (i, car) in set.cars.iter().enumerate() {
            assert!(car.middle.iter().map(draw).all(|d| d.material != WINDSCREEN));
            let mut glass = car.near.iter().map(draw).filter(|d| d.material == WINDSCREEN);
            if i != 0 && i != last {
                assert!(glass.next().is_none());
                continue;
            }
            let front = glass.next().unwrap();
            assert!(glass.next().is_none() && !front.cast_shadow);
            let Shape::Coach(g) = &front.shape else { panic!() };
            panes.push(g);
            let axis = set.model.world(front.node).elements[10];
            assert!((axis - if i == last { -1. } else { 1. }).abs() < 1e-9);
            // 양끝의 차량 기준 좌표. 기관사에게는 뒷면, 정면과 양쪽 승강장에서는 앞면이다.
            assert_eq!(g.indices.len(), 3 * if matches!(kind, IntercityKind::Eum) { 1012 } else { 1008 });
            for tri in g.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| g.vertices[tri[k] as usize].position.map(f64::from));
                let n = cross(minus(b, a), minus(c, a));
                let side = |p: V| (0..3).map(|k| n[k] * (p[k] - a[k])).sum::<f64>();
                assert!(side(EYE) < 0.);
                for eye in [
                    [0., 2.2, -CAB_HALF - 10.],
                    [2., 2.6, -24.],
                    [-2., 2.6, -24.],
                    [0., 2.8, -CAB_HALF - 1.],
                    [0., 1.6, -CAB_HALF - 3.],
                    [0., 1.8, -CAB_HALF - 2.],
                    [0., 1.6, -CAB_HALF - 2.],
                    [0., 1.2, -CAB_HALF - 3.],
                    [0., 1.6, -CAB_HALF - 5.],
                    [0., 2.4, -CAB_HALF - 10.8],
                    [-5., 1.9, -CAB_HALF - 6.],
                    [5., 1.9, -CAB_HALF - 6.],
                    [0., 3.8, -CAB_HALF - 6.],
                ] {
                    assert!(side(eye) > 0., "{kind:?} {i} {eye:?} {a:?}");
                }
            }
        }
        assert!(Arc::ptr_eq(panes[0], panes[1]));
    }
    #[test]
    fn door_rubber_follows_the_shoulder() {
        for stock in [&EUM, &cheongryong::LONG] {
            let outer = [DOOR[0], DOOR[1] - 0.012, DOOR[2] - 0.012, DOOR[3]];
            let inner = [outer[0], outer[1] - 0.026, outer[2] - 0.026, outer[3] - 0.026];
            let p = door_path(stock, outer, 0.);
            let q = door_path(stock, inner, 0.);
            assert_eq!(p.len(), q.len());
            for (a, b) in p.iter().zip(&q) {
                let w = js::hypot(&[a[0] - b[0], a[1] - b[1]]);
                assert!((w - 0.026).abs() < 1e-6);
            }
            for y in [stock.yc(20.), CREASE] {
                for side in SIDES {
                    assert!(p.iter().any(|v| (v[0] - side * outer[1]).abs() < 1e-6 && (v[1] - y).abs() < 1e-6));
                }
            }
        }
    }

    #[test]
    fn places_follow_the_numbered_rows() {
        use Place::*;
        assert_eq!(Layout::LastCd.places(11), [Chair, Chair, Clear, Clear]);
        assert_eq!(Layout::FirstAb(20).places(0), [Luggage, Clear, Chair, Chair]);
        assert_eq!(Layout::Accessible.places(0), [TieDown, Clear, Clear, Luggage]);
        assert_eq!(Layout::Accessible.places(1), [Chair, Clear, Clear, TieDown]);
        assert_eq!(Layout::Accessible.places(2), [Chair; 4]);
        for stock in [&EUM, &cheongryong::LONG] {
            for &car in stock.cars {
                let windows = car.windows();
                let [a, b] = car.room();
                let last = windows.len() - 1;
                assert!(windows.iter().chain(car.spare().iter()).all(|z| *z - 0.42 > a && *z + 0.42 < b));
                let (rows, offset) = car.seating();
                let pitch = if car.superior { 1.06 } else { 0.96 };
                assert!(rows.windows(2).all(|pair| (pair[1] - pair[0] - pitch).abs() < 1e-6));
                assert!((rows[0] + rows[last] - windows[0] - windows[last]).abs() < 1e-6);
                for (i, z) in rows.into_iter().enumerate() {
                    let target = if car.turned { -windows[last - i] } else { windows[i] };
                    assert!((z + offset - target).abs() <= 0.190001);
                }
            }
        }
    }

    /// 차량 노드 바로 아래 첫 draw가 충돌 외곽이다. 원경에서도 회전과 원점이 바뀌지 않는다.
    fn check_distant_set(set: &Detail, stock: &Stock, kind: IntercityKind, train: TimetableKind) {
        let (model, lengths) = make_intercity(&Surfaces::default(), kind);
        assert_eq!(lengths.as_slice(), train.lengths());
        assert_eq!(model.draws.len(), lengths.len());
        let mut start = -train.formation_length() / 2.;
        let mut unique = std::collections::HashMap::new();
        let mut triangles = 0;
        for (i, &spec) in stock.cars.iter().enumerate() {
            let car = &set.cars[i];
            let draw = &model.draws[i];
            assert!(draw.visible && draw.instances.is_empty());
            assert!(draw.node == i + 1 || model.nodes[draw.node].parent == Some(i + 1));
            let world = model.world(draw.node);
            assert_eq!(world.elements, set.model.world(set.model.draws[car.middle[0]].node).elements);
            assert_eq!(draw.material, if spec.turned { mat("intercity rear") } else { mat("intercity") });
            let size = draw.shape.bounding_box();
            let shell = Bounds { min: size.min, max: size.max };
            assert!(shell.is_shell(lengths[i]));
            assert!(size.min.x >= -1.60 && size.max.x <= 1.60);
            let center = start + 0.5 * lengths[i];
            start += lengths[i];
            if spec.cab {
                let eye = center + world.elements[10] * EYE[2];
                let target = if stock.dragon { 95.230 } else { 70.930 };
                assert!((eye - if spec.turned { target } else { -target }).abs() < 1e-8);
            }
            let Shape::Coach(g) = &draw.shape else { panic!() };
            unique.insert(Arc::as_ptr(g), g.vertices.len() * 40 + g.indices.len() * 4);
            triangles += g.indices.len() / 3;
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.is_finite() && (0.0..4.75).contains(&y) && z.abs() < lengths[i] / 2. + 0.007);
            }
            for z in [-lengths[i] / 2., lengths[i] / 2.] {
                assert!(g.vertices.iter().any(|v| (f64::from(v.position[2]) - z).abs() < 1e-5));
            }
            let has = |z: f64, y: f64| {
                g.vertices.iter().any(|v| (f64::from(v.position[2]) - z).abs() < 1e-5 && (f64::from(v.position[1]) - y).abs() < 1e-5)
            };
            for s in SIDES {
                for bogie in spec.bogies() {
                    assert!(has(bogie + s * AXLES / 2., 0.));
                }
                assert!(has(spec.door() + s * DOOR_WINDOW[1], DOOR_WINDOW[0] + DOOR_WINDOW[2] - DOOR_WINDOW[3]));
            }
            // 승강문의 창도 같은 마감이다. 객실 창만 센다.
            let windows: Vec<_> = g
                .vertices
                .iter()
                .filter(|v| (52..60).contains(&v.finish[2]) && (f64::from(v.position[2]) - spec.door()).abs() > DOOR[1])
                .collect();
            let panes: Vec<_> = spec.windows().into_iter().chain(spec.spare()).collect();
            assert_eq!(windows.len(), 2 * 6 * 4 * panes.len());
            for z in panes {
                assert!(windows.iter().any(|v| (f64::from(v.position[2]) - z + SALOON_PANE[1]).abs() < 1e-5));
            }
            let emitters: Vec<_> = g.vertices.iter().filter(|v| v.finish[2] == 240).collect();
            assert_eq!(!emitters.is_empty(), spec.cab);
            if spec.cab {
                assert_eq!(emitters.iter().any(|v| v.position[1] > 3.35), !spec.turned);
                assert!(emitters.iter().all(|v| (v.color[1] < 64) == spec.turned));
            }
            if spec.collector {
                let head = car.joints.iter().rev().find(|j| j.part == Part::Pantograph).unwrap();
                let height = set.model.world(head.node).elements[13] + 0.093;
                assert!((height - size.max.y).abs() < 1e-5);
                assert_eq!(size.max.y > 4.5, !spec.turned);
            }
        }
        assert_eq!(unique.len(), 5);
        let bytes = unique.values().sum::<usize>();
        println!("{kind:?} 원경 {triangles}개, {bytes}바이트");
        assert!(triangles < 18_000 && bytes < 1_500_000);
    }

    /// 간단한 모형의 차체, 띠, 앞머리, 창은 중간 모형과 같은 색과 마감이다.
    #[test]
    fn the_simple_model_wears_the_same_paint() {
        for (set, _, kind) in sets() {
            let (model, _) = make_intercity(&Surfaces::default(), kind);
            let stock: &Stock = if kind == IntercityKind::Eum { &EUM } else { &cheongryong::LONG };
            for (i, car) in set.cars.iter().enumerate() {
                let paints = |g: &CoachGeometry, color: f64| -> std::collections::HashSet<[u8; 2]> {
                    let m = CoachMesh::new(false, false, false);
                    m.box_(PAINTED, color, [0.; 3], [1.; 3]);
                    let want = m.take().body.vertices[0].color;
                    g.vertices.iter().filter(|v| v.color == want && v.finish[2] < 5).map(|v| [v.finish[0], v.finish[1]]).collect()
                };
                let Shape::Coach(simple) = &model.draws[i].shape else { panic!() };
                let Shape::Coach(middle) = &set.model.draws[car.middle[0]].shape else { panic!() };
                for color in [stock.blue, stock.skirt, GOLD, ROOFING] {
                    let (a, b) = (paints(simple, color), paints(middle, color));
                    assert!(!a.is_empty() && a.is_subset(&b), "{kind:?} {i} {color}: {a:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn trains_fit_their_place_and_budget() {
        for (set, rig, kind) in sets() {
            check_windscreens(&set, kind);
            let lengths = intercity_lengths(kind);
            rig::check(rig, &lengths);
            assert_eq!(set.cars.len(), lengths.len());
            let (stock, train, counts): (&Stock, TimetableKind, &[usize]) = match kind {
                IntercityKind::Eum => (&EUM, TimetableKind::Eum, &[46, 78, 55, 74, 76, 52]),
                IntercityKind::Cheongryong => (&cheongryong::LONG, TimetableKind::Cheongryong, &[46, 76, 55, 68, 74, 68, 76, 52]),
                _ => unreachable!(),
            };
            let far = intercity_cars(kind);
            check_distant_set(&set, stock, kind, train);
            assert_eq!(lengths.len(), train.lengths().len());
            assert_eq!(lengths.len(), far.len());
            assert!((lengths.iter().sum::<f64>() - train.formation_length()).abs() < 1e-8);
            assert!((train.formation_length() - if stock.dragon { 199.1 } else { 150.5 }).abs() < 1e-8);
            let eyes = rig.cab.as_ref().unwrap().eyes;
            for [x, y, z] in eyes {
                assert_eq!((x, y), (0., 2.78));
                assert!((z + 8.805).abs() < 1e-6);
            }
            assert_eq!(counts.iter().sum::<usize>(), rig.spec.seats.value as usize);
            let mut seen = std::collections::HashMap::new();
            for (i, car) in set.cars.iter().enumerate() {
                let spec = stock.cars[i];
                let plan = rig.spec.cars[i];
                let pitch = if spec.cab { 26.25 } else if stock.dragon { 146.6 / 6. } else { 24.5 };
                assert!((lengths[i] - pitch).abs() < 1e-6);
                assert!((lengths[i] - train.lengths()[i]).abs() < 1e-6);
                assert!((lengths[i] - far[i].length).abs() < 1e-6);
                assert_eq!(plan.turned, i >= lengths.len() / 2);
                assert_eq!(plan.turned, car.turned);
                assert_eq!(plan.turned, far[i].reverse);
                if spec.cab {
                    shell::check_wipers(&set.model, car, stock);
                }
                assert_eq!(plan.bogies, spec.bogies());
                let room = rig.rooms[i];
                assert_eq!(room.car, i);
                let [a, b] = room.floors else { panic!() };
                assert_eq!((a.z[1], a.y[1]), (b.z[0], b.y[0]));
                for floor in room.floors {
                    assert!(floor.x[0] <= -0.32 && floor.x[1] >= 0.32);
                }
                let platform = if spec.cab { b } else { a };
                assert!(platform.z[0] <= spec.door() - DOOR[1] && platform.z[1] >= spec.door() + DOOR[1]);
                assert!((plan.bogies[1] - plan.bogies[0] - 17.15).abs() < 1e-6);
                assert!((spec.end() - if spec.cab { 12.80 } else { 11.75 }).abs() < 1e-6);
                for (side, face) in SIDES.into_iter().zip(plan.faces) {
                    assert!((face - side * train.lengths()[i] / 2.).abs() < 1e-6);
                    assert!((face - side * spec.half(stock)).abs() < 1e-6);
                    for list in [&car.near, &car.middle] {
                        let Shape::Coach(shell) = &set.model.draws[list[0]].shape else { panic!() };
                        assert!(shell.vertices.iter().any(|p| (f64::from(p.position[2]) - face).abs() < 1e-5));
                    }
                }
                let tied = (0..spec.layout.rows()).flat_map(|i| spec.layout.places(i)).filter(|p| *p == Place::TieDown).count();
                assert_eq!(tied, if i == 2 { 2 } else { 0 });
                let seats: Vec<_> = car.near.iter().map(|d| &set.model.draws[*d]).filter(|d| !d.instances.is_empty()).collect();
                assert_eq!(seats.len(), 2);
                for seat in seats {
                    assert_eq!(seat.instances.len() + tied, counts[i]);
                    let world = set.model.world(seat.node);
                    assert!((world.elements[10] - 1.).abs() < 1e-6);
                    let (rows, offset) = spec.seating();
                    for instance in &seat.instances {
                        let [x, y, z] = instance.columns[3].map(f64::from);
                        let p = *v3(x, y, z).apply_matrix4(world);
                        assert_eq!(instance.columns[2], [0., 0., 1.]);
                        assert!((p.y - FLOOR).abs() < 1e-6);
                        assert!(rows.iter().any(|z| (p.z - z - offset).abs() < 1e-5));
                    }
                }
                let bogies: Vec<_> = car.joints.iter().filter(|j| j.part == Part::Bogie).collect();
                assert_eq!(bogies.len(), 2);
                for (bogie, z) in bogies.into_iter().zip(plan.bogies) {
                    let z = if plan.turned { -z } else { z };
                    assert!((set.model.world(bogie.node).elements[14] - z).abs() < 1e-6);
                    let attached = car.near.iter().filter(|d| set.model.draws[**d].node == bogie.node).count();
                    assert_eq!(attached, if spec.cab { 1 } else { 2 });
                }
                for (list, limit) in [(&car.near, 170_000), (&car.middle, 9_000)] {
                    let count = |d: &usize| {
                        let draw = &set.model.draws[*d];
                        let Shape::Coach(g) = &draw.shape else { panic!() };
                        g.indices.len() / 3 * draw.instances.len().max(1)
                    };
                    let crew = if limit > 9_000 { &car.driver[..] } else { &[] };
                    let triangles: usize = list.iter().chain(crew).map(count).sum();
                    println!("{kind:?} {i} {limit}: {triangles}");
                    assert!(triangles < limit, "{kind:?} {i}: {triangles}");
                }
                for d in car.near.iter().chain(&car.driver).chain(&car.middle).chain(&car.steps) {
                    let draw = &set.model.draws[*d];
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    seen.insert(Arc::as_ptr(g), g.vertices.len() * 40 + g.indices.len() * 4);
                    let world = set.model.world(draw.node);
                    for v in &g.vertices {
                        assert!(v.position.iter().all(|c| c.is_finite()));
                        if draw.instances.is_empty() {
                            let [x, y, z] = v.position.map(f64::from);
                            let p = *v3(x, y, z).apply_matrix4(world);
                            assert!(p.x.abs() < 1.68 && p.y > -0.05 && p.y < 4.75 && p.z.abs() < lengths[i] / 2. + 0.12, "{kind:?} {i} {p:?}");
                        }
                    }
                }
            }
            let bytes: usize = seen.values().sum();
            println!("{kind:?} {bytes}");
            assert!(bytes < 40_000_000, "{kind:?} {bytes}");
        }
    }
    #[test]
    fn a_driver_sits_in_the_leading_cab() {
        for (set, ..) in sets() {
            assert!(set.cars.iter().enumerate().all(|(i, c)| c.driver.len() == usize::from(i == 0)));
            let Shape::Coach(g) = &set.model.draws[set.cars[0].driver[0]].shape else { panic!() };
            let points: Vec<V> = g.vertices.iter().map(|v| v.position.map(f64::from)).collect();
            for at in WRISTS {
                let near = points.iter().map(|p| js::hypot(&minus(*p, at))).fold(f64::MAX, f64::min);
                assert!(near < 0.06, "손목에서 {near} m");
            }
            // 다리는 운전대 밑에(발끝은 받침 속으로 조금 들어가도 보이지 않는다), 머리는 눈높이의 둘레에 있다.
            let front = points.iter().filter(|p| p[1] < 2.05).map(|p| p[2]).fold(f64::MAX, f64::min);
            assert!(front > EYE[2] - 0.75, "{front}");
            let top = points.iter().map(|p| p[1]).fold(0., f64::max);
            assert!((EYE[1]..EYE[1] + 0.25).contains(&top), "{top}");
        }
    }
    #[test]
    fn lamps_switch_by_circuit() {
        // 회로를 하나 끄면 그 회로의 밝기만 사라진다.
        let glow = |lights: Lights| {
            let kit = Surfaces::default();
            let set = make_with_lights(&kit, lights);
            let mut sum = [0u64; 5];
            for draw in &set.model.draws {
                let Shape::Coach(g) = &draw.shape else { panic!() };
                let desk = set.cars[0].near.iter().chain(&set.cars[5].near).any(|d| std::ptr::eq(&set.model.draws[*d], draw)) && draw.shape.bounding_box().max.z < 0. && draw.node != 0 && draw.instances.is_empty();
                for v in &g.vertices {
                    let k = match v.finish[3] {
                        2 => 0,
                        3 => 1,
                        24 => 2,
                        1 if desk => {
                            if v.finish[2] < 10 { 2 } else { 3 }
                        }
                        1 | 30 => 4,
                        _ => continue,
                    };
                    sum[k] += v.finish[2] as u64;
                }
            }
            (sum, kit.material(EUM.labels).emissive_intensity, kit.material(EUM.desk).emissive_intensity)
        };
        let (all, board, desk) = glow(RUNNING);
        assert!(all.iter().all(|k| *k > 0) && board > 0. && desk > 0.);
        for (k, off) in [Lights { front: false, ..RUNNING }, Lights { tail: false, ..RUNNING }, Lights { cab: false, ..RUNNING }, Lights { desk: false, ..RUNNING }, Lights { saloon: false, ..RUNNING }].into_iter().enumerate() {
            let (sum, ..) = glow(off);
            assert_eq!(sum[k], 0, "{off:?}");
            assert!((0..5).all(|i| i == k || sum[i] == all[i]), "{off:?} {sum:?} {all:?}");
        }
        assert_eq!(glow(Lights { board: false, ..RUNNING }).1, 0.);
    }
    #[test]
    fn the_collector_reaches_the_wire() {
        for (set, ..) in sets() {
            let car = set.cars.iter().find(|c| !c.turned && c.joints.iter().any(|j| j.part == Part::Pantograph)).unwrap();
            let mut nodes = set.model.nodes.clone();
            let top = |nodes: &[crate::model::Node]| {
                let model = Model { nodes: nodes.to_vec(), ..Model::default() };
                let head = car.joints.iter().filter(|j| j.part == Part::Pantograph).last().unwrap();
                model.world(head.node).elements[13] + 0.093
            };
            for (amount, want) in [(1., 4.6), (0., 4.35)] {
                for j in car.joints.iter().filter(|j| j.part == Part::Pantograph) {
                    nodes[j.node].local = j.at(amount);
                }
                let y = top(&nodes);
                assert!((y - want).abs() < 0.05, "{amount}: {y}");
            }
        }
    }
    #[test]
    fn screens_lie_on_their_panels() {
        for (k, screen) in SCREENS.iter().enumerate() {
            let at = panel_at(k);
            let (u, v) = (PANELS[k][3] / 2. - 0.012, PANELS[k][4] / 2. - 0.012);
            for (corner, [u, v]) in screen.corners.iter().zip([[-u, v], [u, v], [u, -v], [-u, -v]]) {
                let p = at(u, v, 0.015);
                assert!((0..3).all(|i| (p[i] - corner[i]).abs() < 1e-3), "{} {p:?}", screen.name);
            }
        }
    }
}
