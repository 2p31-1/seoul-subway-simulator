//! 병점 남쪽에서 서동탄 상행이 경부선 밑을 지나는 자리.
//!
//! OSM에서 상행은 병점의 서울 방면 승강장 바깥에서 갈라져(476268644) 역 중심의 남쪽
//! 561.5~681.5 m를 굴로 지나고(476268643, layer -1), 경부선의 동쪽으로 나와 하행 옆에 붙는다
//! (625380187). 레일의 깊이와 옹벽, 굴의 모양은 추정이다. 서동탄행과 신창행의 장면이 모두
//! 이 파일로 짓는다.
use crate::scene::wire_height::wire_height;
use super::ballast::{ballast, shoulder_stone};
use super::catenary::aerial;
use super::geometry::*;
use super::other_lines::settle;
use super::rail_ground::{WallFoot, bank_foot, bank_surface, rail_street};
use super::turnout::Axis;
use super::way::{gap_at, interval};
use crate::course::{Course, Frame};
use crate::geom::Vertex;
use crate::js;
use crate::lines::smoothstep;
use crate::material::Mat;
use crate::seoul::map::l1::{BORE, DIVE, LINK_PARTS, dive, held_road};
use crate::seoul::trunk::trunk_roads;

/// 선로의 가운데에서 옹벽의 안쪽과 바깥쪽까지.
const INNER: f64 = 2.75;
const OUTER: f64 = 3.05;
/// 레일에서 굴의 천장 밑면과 윗면까지.
const SOFFIT: f64 = 5.62;
const ROOF: f64 = 6.;
const FLOOR: f64 = -0.5;
const CONCRETE: u32 = 0xb7b4aa;
/// 선로의 가운데에서 둑의 가장자리까지. 대피선의 이음이 까는 둑(yard_joins.rs)과 같다.
const BANK: f64 = 2.44;

/// 이 장면에서 보는 서동탄 가지의 기준 선형과 병점의 거리.
fn branch(c: &Course) -> Option<(&Course, f64)> {
    if !c.line.shared || !matches!(&*c.line.code, "K1S" | "K1D") {
        return None;
    }
    let home = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    let k = if &*home.line.code == "K1D" {
        home
    } else {
        home.track.others.as_ref()?.courses().iter().find(|o| &*o.line.code == "K1D")?
    };
    Some((k, k.stations.iter().find(|s| s.stop.code == "P157")?.d))
}
/// 이 장면에서 보는 경부선 완행의 기준 선형과 병점의 거리.
fn gyeongbu(c: &Course) -> Option<(&Course, f64)> {
    let home = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    let s = if &*home.line.code == "K1S" {
        home
    } else {
        home.track.others.as_ref()?.courses().iter().find(|o| &*o.line.code == "K1S")?
    };
    Some((s, s.stations.iter().find(|s| s.stop.code == "P157")?.d))
}
/// 장면의 좌표 `x`, `z`가 내려가는 상행 선로 위이면 병점에서 잰 거리.
fn along(k: &Course, stop: f64, x: f64, z: f64) -> Option<f64> {
    let (t, off) = beside(k, stop, x, z)?;
    (off < 0.8).then_some(t)
}
/// 이 장면에서 `x`에 있는 옆 선로가 내려가는 상행인가.
pub fn sunk(c: &Course, d: f64, x: f64) -> bool {
    let Some((k, stop)) = branch(c).filter(|_| &*c.line.code == "K1S") else { return false };
    let p = c.place(d, x * c.layout_sign(d), 0.);
    along(k, stop, p.x, p.z).is_some()
}
/// `x`에 있는 선로가 굴 안의 상행인가. 어느 쪽의 장면에서든 묻는다.
pub fn bored(c: &Course, d: f64, x: f64) -> bool {
    let Some((k, stop)) = branch(c) else { return false };
    let p = c.place(d, x * c.layout_sign(d), 0.);
    along(k, stop, p.x, p.z).is_some_and(|t| t > BORE[0] && t < BORE[1])
}
/// 병점에서 잰 거리와, 상행 선로에서 벗어난 거리.
fn beside(k: &Course, stop: f64, x: f64, z: f64) -> Option<(f64, f64)> {
    place(k, stop, x, z).map(|(t, side)| (t, js::abs(side)))
}
/// 그 거리에 어느 쪽인지를 붙인 것.
fn place(k: &Course, stop: f64, x: f64, z: f64) -> Option<(f64, f64)> {
    foot(k, stop, x, z).filter(|(t, _)| *t > DIVE[0] && *t < DIVE[1])
}
/// 내려가기 전과 다 올라온 뒤에도 답하는 `place`.
fn foot(k: &Course, stop: f64, x: f64, z: f64) -> Option<(f64, f64)> {
    const MIDDLE: f64 = (DIVE[0] + DIVE[1]) / 2.;
    let from = k.frame(stop + MIDDLE * k.dir);
    if js::hypot(&[from.x - x, from.z - z]) > 420. {
        return None;
    }
    let mut d = stop + MIDDLE * k.dir;
    for _ in 0..16 {
        let p = k.frame(d);
        let step = (x - p.x) * p.dx + (z - p.z) * p.dz;
        d += step;
        if js::abs(step) < 0.002 {
            break;
        }
    }
    let p = k.frame(d);
    let side = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * k.layout_sign(d);
    Some(((d - stop) * k.dir, side - gap_at(k, d)))
}
/// 옹벽이 시작하는 곳. 병점에서 잰 거리다. 막 내려가기 시작한 상행은 대피선이 본선으로 드는 자리의 바로 옆이라, 거기서부터 벽을
/// 세우면 대피선의 자갈을 비스듬히 건넌다. 벽의 바깥 면이 대피선의 둑을 벗어난 데서 시작하고, 그 앞은 `bank`가 받친다.
fn first_wall(k: &Course, stop: f64) -> f64 {
    struct First(f64);
    let clear = |t: &f64| {
        let refuge = trunk_roads(k, stop + t * k.dir).and_then(|(trunk, at, [_, up])| Some(up - held_road(trunk, at, true)?));
        refuge.is_none_or(|off| js::abs(off) - OUTER >= BANK)
    };
    k.memo.peek(|| First(js::through(DIVE[0], BORE[0], 0.5).find(clear).unwrap_or(DIVE[0]))).0
}
/// 굴의 안쪽. 둑의 비탈과 어깨는 비스듬히 굴을 건너므로, 어느 노선이 그리든 이 안에 드는 면은 만들지
/// 않는다. 잘린 가장자리는 굴의 벽과 천장의 두께 안에 숨고, 지붕 위는 `bore`의 자갈이 덮는다.
pub struct Hollow<'a> {
    k: &'a Course,
    stop: f64,
    /// 흙의 면인가. 콘크리트와 자갈은 굴 자신의 것도 있어 안쪽만 본다.
    earth: bool,
}
impl<'a> Hollow<'a> {
    pub fn near(b: &'a Batch, key: Mat, [a, z]: [f64; 2]) -> Option<Self> {
        const REACH: f64 = 130.;
        let c = &*b.course;
        if !c.line.shared || !matches!(&*c.line.code, "K1S" | "K1D") {
            return None;
        }
        let earth = [Mat::STONE, super::ballast::SHOULDER, super::rail_ground::RAIL_BANK].contains(&key);
        if !earth && key != Mat::CEMENT && key != super::ballast::BALLAST {
            return None;
        }
        let (k, stop) = branch(c)?;
        let (p, q) = (c.frame((a + z) / 2.), k.frame(stop + (BORE[0] + BORE[1]) / 2. * k.dir));
        (js::hypot(&[p.x - q.x, p.z - q.z]) < REACH + (z - a) / 2.).then_some(Self { k, stop, earth })
    }
    /// 병점에서 잰 거리, 상행 선로에서 옆으로 벗어난 거리, 그 레일에서 잰 높이.
    fn at(&self, p: &Vertex) -> Option<[f64; 3]> {
        let [x, y, z] = p.position.map(f64::from);
        let (t, side) = place(self.k, self.stop, x, z)?;
        let d = self.stop + t * self.k.dir;
        Some([t, side, y - self.k.frame(d).y - self.k.beside(d)])
    }
    fn holds(&self, [t, side, up]: [f64; 3]) -> bool {
        // 어귀의 바로 앞은 옹벽 사이다. 하늘이 열려 있어 흙은 어느 높이에도 없다.
        const MOUTH: f64 = 12.;
        if !self.earth {
            return t > BORE[0] && t < BORE[1] && js::abs(side) < 2.3 && up > 0.4 && up < SOFFIT - 0.1;
        }
        let bored = t > BORE[0] && t < BORE[1];
        t > BORE[0] - MOUTH && t < BORE[1] + MOUTH && js::abs(side) < INNER + 0.15 && up > FLOOR + 0.1 && (!bored || up < SOFFIT + 0.1)
    }
    /// 네 꼭짓점(앞의 왼쪽과 오른쪽, 뒤의 왼쪽과 오른쪽)의 면이 굴 안을 지나면, 굴 밖에 남는 조각들.
    pub fn cut(&self, corners: &[Vertex; 4]) -> Option<(Vec<Vertex>, Vec<u32>)> {
        const CELL: f64 = 0.2;
        let [p, q, r, s] = corners.each_ref().map(|v| self.at(v));
        let at = [p?, q?, r?, s?];
        let far = |i: usize, low: f64, high: f64| at.iter().all(|p| p[i] < low) || at.iter().all(|p| p[i] > high);
        if far(0, BORE[0] - 12., BORE[1] + 12.) || far(1, -INNER - 0.15, INNER + 0.15) || far(2, FLOOR, 1e3) {
            return None;
        }
        let length = |i: usize, j: usize| {
            let [p, q] = [i, j].map(|i| corners[i].position.map(f64::from));
            js::hypot(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]])
        };
        let count = |a: f64, b: f64| js::max(1., js::min(200., js::ceil(js::max(a, b) / CELL))) as usize;
        let (n, m) = (count(length(0, 2), length(1, 3)), count(length(0, 1), length(2, 3)));
        let weights = |i: usize, j: usize| {
            let (u, v) = (i as f64 / n as f64, j as f64 / m as f64);
            [(1. - u) * (1. - v), (1. - u) * v, u * (1. - v), u * v]
        };
        let grid = || (0..=n).flat_map(|i| (0..=m).map(move |j| (i, j)));
        let inside: Vec<bool> = grid().map(|(i, j)| {
            let w = weights(i, j);
            self.holds([0, 1, 2].map(|k| (0..4).map(|c| w[c] * at[c][k]).sum()))
        }).collect();
        if !inside.contains(&true) {
            return None;
        }
        let blend = |of: &dyn Fn(&Vertex, usize) -> f32, w: [f64; 4], k: usize| (0..4).map(|c| w[c] * f64::from(of(&corners[c], k))).sum::<f64>();
        let vertices = grid().map(|(i, j)| {
            let w = weights(i, j);
            let position = [0, 1, 2].map(|k| blend(&|v, k| v.position[k], w, k));
            let uv = [0, 1].map(|k| blend(&|v, k| v.uv[k], w, k));
            Vertex::at(position, uv).with_color([0, 1, 2].map(|k| blend(&|v, k| v.color[k], w, k)))
        });
        let mut indices = vec![];
        for (i, j) in (1..=n).flat_map(|i| (1..=m).map(move |j| (i, j))) {
            let (wide, index) = (m + 1, i * (m + 1) + j);
            let cell = [index - wide - 1, index - wide, index, index - 1];
            if !cell.iter().any(|v| inside[*v]) {
                indices.extend([cell[0], cell[1], cell[2], cell[0], cell[2], cell[3]].map(|v| v as u32));
            }
        }
        Some((vertices.collect(), indices))
    }
}
/// `x`, `z`에서 `u`, `v`까지의 배경 선로가 굴 위를 지나면 굴 지붕의 높이. 그 받침은 파낸 땅의 바닥까지가
/// 아니라 여기까지만 내려간다.
pub fn roof_under(c: &Course, [x, z, u, v]: [f64; 4], y: f64) -> Option<f64> {
    /// 받침의 반너비.
    const HALF: f64 = 2.44;
    let (k, stop) = branch(c)?;
    let middle = k.frame(stop + (BORE[0] + BORE[1]) / 2. * k.dir);
    if js::hypot(&[(x + u) / 2. - middle.x, (z + v) / 2. - middle.z]) > 100. {
        return None;
    }
    let length = js::max(0.01, js::hypot(&[u - x, v - z]));
    let (nx, nz) = ((v - z) / length, (x - u) / length);
    let n = js::ceil(length);
    let at = |i: f64, side: f64| [x + (u - x) * i / n + nx * side, z + (v - z) * i / n + nz * side];
    let level = |[x, z]: [f64; 2]| {
        let (t, side) = place(k, stop, x, z)?;
        let d = stop + t * k.dir;
        (t > BORE[0] && t < BORE[1] && js::abs(side) < OUTER).then(|| k.frame(d).y + k.beside(d) + ROOF)
    };
    let points = js::range_to(0., n).into_iter().flat_map(|i| [-HALF, 0., HALF].map(|side| at(i, side)));
    // 굴로 내려가는 선로 자신은 아니다.
    points.filter_map(level).filter(|roof| y > roof - 1.5).reduce(js::max)
}
/// 굴의 바로 위나 안에서 `room`만큼 안인가. 땅의 풀과 덤불은 지붕을 뚫거나 굴 바닥에 나므로 심지 않는다.
pub fn on_roof(c: &Course, x: f64, z: f64, room: f64) -> bool {
    let Some((k, stop)) = branch(c) else { return false };
    let middle = k.frame(stop + (BORE[0] + BORE[1]) / 2. * k.dir);
    js::hypot(&[x - middle.x, z - middle.z]) < 80.
        && place(k, stop, x, z).is_some_and(|(t, side)| t > BORE[0] - room && t < BORE[1] + room && js::abs(side) < INNER + room)
}
/// 굴 위를 건너는 경부선의 레일 높이. 굴의 가까이가 아니면 없다.
pub fn crossed(c: &Course, x: f64, z: f64) -> Option<f64> {
    // 신창행의 장면에서는 그 선로들이 이 열차의 선로다.
    let (k, stop) = branch(c).filter(|_| &*c.line.code == "K1D")?;
    let (t, off) = beside(k, stop, x, z)?;
    (off < 12. && t > BORE[0] - 3. && t < BORE[1] + 3.).then(|| k.frame(stop + t * k.dir).y)
}
/// 땅을 비우는 자리: 위치, 진행 방향, 레일의 높이. 양 끝은 레일이 노반의 두께만큼 내려간 곳이다.
pub fn trench(c: &Course) -> Vec<Frame> {
    let Some((k, stop)) = branch(c) else { return vec![] };
    let at = |t: f64| {
        let d = stop + t * k.dir;
        k.place(d, gap_at(k, d) * k.layout_sign(d), k.beside(d))
    };
    let turned = |t: f64| {
        let ([p, q], mid) = ([at(t - 1.), at(t + 1.)], at(t));
        let length = js::hypot(&[q.x - p.x, q.z - p.z]);
        Frame { dx: (q.x - p.x) / length, dz: (q.z - p.z) / length, ..mid }
    };
    js::upto(DIVE[0] + 60., DIVE[1] - 50., 8.).into_iter().map(turned).collect()
}
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Level,
    Bank,
    Open,
    Bore,
}
/// `x0`를 지나는 선로의 `a`~`z`를 땅 위, 옹벽 앞의 둑, 옹벽 사이, 굴로 나눈다. 내려가는 선로가 아니면 없다.
fn parts(c: &Course, a: f64, z: f64, x0: Axis) -> Option<Vec<(f64, f64, Part)>> {
    let (k, stop) = branch(c)?;
    let first = first_wall(k, stop);
    let part = |d: f64| {
        let p = c.place(d, x0(d) * c.layout_sign(d), 0.);
        match foot(k, stop, p.x, p.z).filter(|(_, side)| js::abs(*side) < 0.8) {
            Some((t, _)) if (BORE[0]..BORE[1]).contains(&t) => Part::Bore,
            Some((t, _)) if t >= first && t < DIVE[1] => Part::Open,
            Some((t, _)) if t > LINK_PARTS && t < first => Part::Bank,
            _ => Part::Level,
        }
    };
    // 조각의 끝은 어귀에 맞닿을 수 있으므로 그 안쪽에서 묻는다.
    let inside = |d: f64| part(js::max(a + 0.01, js::min(z - 0.01, d)));
    let n = js::max(1., js::ceil((z - a) / 6.));
    let mut out: Vec<(f64, f64, Part)> = vec![];
    let mut now = inside(a);
    let mut from = a;
    for i in 0..n as usize {
        let (u, v) = (a + (z - a) * i as f64 / n, a + (z - a) * (i + 1) as f64 / n);
        let next = inside(v);
        if next == now {
            continue;
        }
        let (mut lo, mut hi) = (u, v);
        for _ in 0..16 {
            let mid = (lo + hi) / 2.;
            if inside(mid) == now { lo = mid } else { hi = mid }
        }
        out.push((from, hi, now));
        (from, now) = (hi, next);
    }
    out.push((from, z, now));
    out.retain(|p| p.1 - p.0 > 0.02);
    out.iter().any(|p| p.2 != Part::Level).then_some(out)
}
/// 하행의 레일에서 이 선로의 레일까지 내려간 깊이.
fn depth(c: &Course, x0: Axis, a: f64, z: f64) -> impl Fn(f64) -> f64 {
    move |d: f64| {
        let d = js::max(a + 0.01, js::min(z - 0.01, d));
        let p = c.place(d, x0(d) * c.layout_sign(d), 0.);
        branch(c).and_then(|(k, stop)| along(k, stop, p.x, p.z)).map_or(0., |t| -dive(t))
    }
}
/// 이 선로의 레일에서, 바로 위를 건너는 경부선의 레일까지의 높이. 가지의 하행은 굴 옆에서 경부선보다 0.5 m까지 높으므로
/// 그 레일로 대신하지 않는다.
fn overhead(c: &Course, x0: Axis, a: f64, z: f64) -> impl Fn(f64) -> f64 {
    move |d: f64| {
        let d = js::max(a + 0.01, js::min(z - 0.01, d));
        let p = c.place(d, x0(d) * c.layout_sign(d), 0.);
        let height = || {
            let ((k, stop), (s, from)) = (branch(c)?, gyeongbu(c)?);
            let t = along(k, stop, p.x, p.z)?;
            let at = stop + t * k.dir;
            Some(s.frame(settle(s, from + t * s.dir, p.x, p.z)).y - k.frame(at).y - k.beside(at))
        };
        height().unwrap_or(0.)
    }
}
/// 지금 그리는 선로의 레일이 내려가는 상행의 높이인가. 굴 위를 비스듬히 건너는 경부선의 선로도 엇갈리는 4 m쯤에서는 옆 자리가
/// 상행과 같아 `parts`가 굴로 본다. 거기서 지으면 굴의 상자와 옆의 땅이 경부선의 레일 위에 선다.
fn down_there(b: &Batch, c: &Course, d: f64, x0: Axis) -> bool {
    /// 상행 자신은 몇 cm 안이고, 경부선은 6 m 넘게 위다.
    const NEAR: f64 = 3.;
    let p = c.place(d, x0(d) * c.layout_sign(d), 0.);
    let level = || {
        let (k, stop) = branch(c)?;
        let (t, _) = foot(k, stop, p.x, p.z)?;
        let at = stop + t * k.dir;
        Some(k.frame(at).y + k.beside(at))
    };
    level().is_some_and(|y| js::abs(b.frame(d).y - y) < NEAR)
}
/// 옹벽 사이의 길과 굴. 내려간 레일의 높이에 맞춘 `Batch::raised` 안에서 부른다. 옆 선로마다 부르므로 굴 위를 건너는 선로는 거른다.
pub fn way(b: &Batch, a: f64, z: f64, x0: Axis) {
    let c = b.course.clone();
    let Some(list) = parts(&c, a, z, x0) else { return };
    for (u, v, part) in list {
        if !down_there(b, &c, (u + v) / 2., x0) {
            continue;
        }
        match part {
            Part::Level => {}
            Part::Bank => bank(b, u, v, x0),
            Part::Open => {
                open(b, &c, u, v, x0);
                apron(b, &c, u, v, x0);
            }
            Part::Bore => {
                bore(b, &c, u, v, x0);
                apron(b, &c, u, v, x0);
            }
        }
    }
}
/// 대피선에서 갈라진 상행이 옹벽 사이로 들기까지 그 밑을 받치는 둑. 없으면 자갈이 땅 위에 뜬다. 대피선 쪽은 그 둑의 밑으로 옹벽의
/// 자리까지 들어가, 멀어지는 두 둑 사이에 틈이 없다.
fn bank(b: &Batch, a: f64, z: f64, x0: Axis) {
    const DEEP: f64 = 3.32;
    // 자갈의 가장자리(-0.414 m)의 바로 밑. 대피선의 둑(-0.53 m) 속에서 시작해 그 높이로 오른다. 오르는 길이는 추정이다.
    const TOP: f64 = -0.43;
    const EASE: f64 = 10.;
    let c = b.course.clone();
    let (left, right) = if x0((a + z) / 2.) > 0. { (OUTER, BANK) } else { (BANK, OUTER) };
    let (stone, tone) = shoulder_stone(&b.kit, 0x8b8069);
    let below = bank_foot(b, x0, None, DEEP);
    let started = |d: f64| {
        let p = c.place(d, x0(d) * c.layout_sign(d), 0.);
        branch(&c).and_then(|(k, stop)| foot(k, stop, p.x, p.z)).map_or(1., |(t, _)| smoothstep(0., EASE, t - LINK_PARTS))
    };
    let level = |d: f64, x: f64, y: f64| if y == TOP { TOP - 0.12 * (1. - started(d)) } else { below(d, x, y) };
    let sides = [P(-left, -DEEP), P(-left, TOP), P(right, TOP), P(right, -DEEP)];
    b.sweep_with(stone, a, z, &sides, tone, 1.54, 1.6, Sweep { shift: Some(x0), height: Some(&level), ..Sweep::default() });
}
/// 옹벽의 윗면. 얕은 끝에서는 자갈 옆의 낮은 턱이 된다. 경부선의 둑을 벗어나면 땅의 높이까지 낮아진다.
fn coping(c: &Course, x0: Axis, d: f64, side: f64, deep: f64) -> f64 {
    let full = deep + 0.15 - 0.4 * (1. - smoothstep(0., 1.4, deep));
    let p = c.place(d, x0(d) * c.layout_sign(d), 0.);
    let Some(t) = branch(c).and_then(|(k, stop)| self::along(k, stop, p.x, p.z)) else { return full };
    let street = rail_street(c, d, x0(d) + side * 4., -deep) + deep + 0.7;
    let low = js::min(full, js::max(-0.25, street));
    low + (full - low) * (1. - smoothstep(12., 45., js::max(BORE[0] - t, t - BORE[1])))
}
fn open(b: &Batch, c: &Course, a: f64, z: f64, x0: Axis) {
    const TOP: f64 = 50.;
    const LOW: f64 = -2.;
    let deep = depth(c, x0, a, z);
    let along = || Sweep { shift: Some(x0), ..Sweep::default() };
    let brim = |d: f64, side: f64| coping(c, x0, js::max(a + 0.01, js::min(z - 0.01, d)), side, deep(d));
    let walls = [
        P(-OUTER, LOW), P(-OUTER, TOP), P(-INNER, TOP), P(-INNER, FLOOR), P(INNER, FLOOR), P(INNER, TOP), P(OUTER, TOP), P(OUTER, LOW),
    ];
    // 다 올라오기 앞의 밑으로 구목포지하차도가 지난다. 거기서는 벽의 뿌리가 굴 안으로 내려가지 않는다.
    let bores = WallFoot::new(b, a, z);
    let outer = |d: f64, side: f64| x0(d) + side * OUTER;
    for (u, v) in bores.parts(a, z, &|d| [-1., 1.].map(|side| [d, outer(d, side)])) {
        let mid = (u + v) / 2.;
        let over = [-1., 1.].map(|side| bores.over(mid, outer(mid, side)));
        let high = |d: f64, x: f64, y: f64| {
            if y == TOP {
                brim(d, js::sign(x))
            } else if y == LOW && over[usize::from(x > 0.)] {
                js::max(LOW, bores.level(d, outer(d, js::sign(x))))
            } else {
                y
            }
        };
        b.sweep_with(Mat::CEMENT, u, v, &walls, CONCRETE, 2., 2.5, Sweep { height: Some(&high), ..along() });
    }
    // 이어 친 자리의 줄눈과 바닥 옆의 물길.
    interval(
        a,
        z,
        10.,
        &mut |d, _| {
            for side in [-1., 1.] {
                let top = brim(d, side);
                b.box_(Mat::BASE, d, x0(d) + side * (INNER - 0.005), (top + FLOOR) / 2., 0.02, top - FLOOR, 0.04, 0x77736a);
            }
        },
        0.,
    );
    for side in [-1., 1.] {
        let x = side * (INNER - 0.22);
        b.sweep_with(Mat::BASE, a, z, &[P(x - 0.13, FLOOR + 0.015), P(x + 0.13, FLOOR + 0.015)], 0x4c4b45, 1., 2., along());
    }
    // 사람이 떨어질 만큼 깊은 곳에는 옹벽 위에 난간이 선다.
    let fenced = |d: f64, side: f64| brim(d, side) > 1.5;
    interval(
        a,
        z,
        2.,
        &mut |d, _| {
            for side in [-1., 1.].into_iter().filter(|side| fenced(d, *side)) {
                let top = brim(d, side);
                b.box_(Mat::STEEL, d, x0(d) + side * 2.9, top + 0.55, 0.05, 1.1, 0.05, 0x8b9091);
                for y in [0.55, 1.08] {
                    let next = js::min(z, d + 2.);
                    if next - d > 0.05 {
                        let [p, q] = [d, next].map(|d| b.coord(d, x0(d) + side * 2.9, brim(d, side) + y));
                        b.rod(Mat::STEEL, p, q, 0.02, 0x9aa0a1, 0.04);
                    }
                }
            }
        },
        0.,
    );
    // 옹벽이 시작하는 끝의 마구리. 단면이 비어 있어 막지 않으면 벽의 속이 보인다.
    if let Some((k, stop)) = branch(c) {
        let first = first_wall(k, stop);
        for (d, out) in [(a, 1.), (z, -1.)] {
            let [t, next] = [d, d + out * 0.3].map(|d| {
                let p = c.place(d, x0(d) * c.layout_sign(d), 0.);
                self::along(k, stop, p.x, p.z).unwrap_or(f64::NAN)
            });
            if js::abs(t - first) < 0.05 && next > t {
                // 둑은 바깥쪽에서 옹벽의 안쪽 면보다 0.31 m 좁다. 바닥의 밑도 막지 않으면 그 사이로 속이 보인다.
                const SILL: f64 = -0.43;
                b.box_(Mat::CEMENT, d + out * 0.01, x0(d), (SILL - 2.) / 2., 2. * INNER, SILL + 1.996, 0.02, CONCRETE);
                for side in [-1., 1.] {
                    let top = brim(d, side);
                    b.box_(Mat::CEMENT, d + out * 0.01, x0(d) + side * (INNER + OUTER) / 2., (top - 2.) / 2., OUTER - INNER - 0.004, top + 1.996, 0.02, CONCRETE);
                }
            }
        }
    }
    // 굴의 머리벽. 어귀는 언제나 이 조각의 끝이다.
    for (d, out) in [(a, 1.), (z, -1.)] {
        let p = c.place(d, x0(d) * c.layout_sign(d), 0.);
        let inside = c.place(d - out * 0.3, x0(d) * c.layout_sign(d), 0.);
        let Some((k, stop)) = branch(c) else { return };
        let at = |x: f64, z: f64| self::along(k, stop, x, z);
        let mouth = at(p.x, p.z).is_some_and(|t| BORE.iter().any(|m| js::abs(m - t) < 0.2));
        if !mouth || !at(inside.x, inside.z).is_some_and(|t| t > BORE[0] && t < BORE[1]) {
            continue;
        }
        let top = js::max(brim(d, -1.), brim(d, 1.)) + 0.25;
        b.box_(Mat::CEMENT, d + out * 0.15, x0(d), (SOFFIT + top) / 2., 2. * INNER, top - SOFFIT, 0.3, 0xbfbcb2);
        b.box_(Mat::CEMENT, d + out * 0.17, x0(d), top + 0.06, 2. * OUTER + 0.2, 0.12, 0.44, 0xc9c6bc);
    }
}
/// 옹벽 바깥의 땅. 땅의 격자는 32 m라 굽은 길을 비운 자리가 옹벽보다 조금 넓다. 그 틈을 땅의 바로 밑에서 메운다.
fn apron(b: &Batch, c: &Course, a: f64, z: f64, x0: Axis) {
    const WIDE: f64 = 2.6;
    let deep = depth(c, x0, a, z);
    let level = |d: f64, x: f64, _: f64| rail_street(c, d, x0(d) + x, -deep(d)) + deep(d) - 0.05;
    for side in [-1., 1.] {
        let mut strip = [P(side * (OUTER - 0.02), 0.), P(side * (OUTER + WIDE / 2.), 0.), P(side * (OUTER + WIDE), 0.)];
        if side < 0. {
            strip.reverse();
        }
        b.sweep_with(bank_surface(b), a, z, &strip, 0xffffff, 23., 2.5, Sweep { shift: Some(x0), height: Some(&level), ..Sweep::default() });
    }
}
fn bore(b: &Batch, c: &Course, a: f64, z: f64, x0: Axis) {
    // 경부선의 레일에서 지붕의 자갈까지. 선로의 자갈 가장자리(-0.41 m)보다 낮고 둑(-0.53 m)보다 조금 높다. 추정.
    const BED: f64 = 0.5;
    let along = || Sweep { shift: Some(x0), ..Sweep::default() };
    let inside = [P(INNER, FLOOR), P(INNER, SOFFIT), P(-INNER, SOFFIT), P(-INNER, FLOOR), P(INNER, FLOOR)];
    b.sweep_with(Mat::CEMENT, a, z, &inside, 0x8f8c84, 2., 2.5, along());
    let outside = [P(-OUTER, -1.), P(-OUTER, ROOF), P(OUTER, ROOF), P(OUTER, -1.)];
    b.sweep_with(Mat::CEMENT, a, z, &outside, CONCRETE, 2., 2.5, along());
    // 지붕을 덮은 자갈. 그 위로 경부선이 지난다.
    let over = overhead(c, x0, a, z);
    let cover = |d: f64, x: f64, _: f64| if js::abs(x) > 3. { ROOF } else { js::max(ROOF + 0.02, over(d) - BED) };
    let fill = [P(-OUTER, 0.), P(-2.9, 0.), P(2.9, 0.), P(OUTER, 0.)];
    b.sweep_with(ballast(&b.kit), a, z, &fill, 0xb9b2a4, 1.48, 2., Sweep { height: Some(&cover), ..along() });
    interval(
        a,
        z,
        12.,
        &mut |d, _| {
            for side in [-1., 1.] {
                b.box_(Mat::BASE, d, x0(d) + side * (INNER - 0.005), (SOFFIT + FLOOR) / 2., 0.02, SOFFIT - FLOOR, 0.04, 0x5d5a53);
            }
            b.box_(Mat::BASE, d, x0(d), SOFFIT - 0.005, 2. * INNER, 0.02, 0.04, 0x5d5a53);
        },
        0.,
    );
}
/// 내려가는 선로의 전차선. 굴에는 조가선이 들어갈 높이가 없어 천장에 매단 강체 전차선을 둔다. 다른
/// 선로이면 그리지 않고 거짓을 돌려준다.
pub fn wires(b: &Batch, a: f64, z: f64, x0: Axis) -> bool {
    let c = b.course.clone();
    let Some(list) = parts(&c, a, z, x0) else { return false };
    // 굴 위를 건너는 경부선의 전선은 끊기지 않는다.
    if !list.iter().any(|&(u, v, part)| part == Part::Bore && down_there(b, &c, (u + v) / 2., x0)) {
        return false;
    }
    let h = wire_height(&c, (a + z) / 2.);
    for (u, v, part) in list {
        if part != Part::Bore {
            aerial(b, u, v, x0);
            continue;
        }
        let bar = [P(-0.03, h + 0.11), P(-0.012, h), P(0.012, h), P(0.03, h + 0.11), P(-0.03, h + 0.11)];
        b.sweep_with(Mat::STEEL, u, v, &bar, 0xb9b7ae, 1., 2., Sweep { shift: Some(x0), ..Sweep::default() });
        interval(
            u,
            v,
            8.,
            &mut |d, _| b.box_(Mat::STEEL, d, x0(d), (h + 0.11 + SOFFIT) / 2., 0.07, SOFFIT - h - 0.11, 0.07, 0x7d7f7d),
            4.,
        );
    }
    true
}
