//! 운전실에서 걸을 수 있는 바닥. 물건의 자리를 따로 적지 않고, 그려진 운전실의 면에서 바로 얻는다.
//! 그래서 운전대나 의자를 고치면 걷는 자리도 따라 바뀐다. 좌표는 앞차의 것이다(앞이 -z, 오른쪽이 +x).
use super::cab::cab_position;
use super::crew_window::crew_limits;
use super::fleet::TrainSpec;
use super::index::{Role, build_coach};
use super::shell::car_space;
use crate::model::CoachGeometry;

/// 칸 하나의 너비.
pub const CELL: f64 = 0.05;
/// 사람의 반지름. 좁은 운전실을 옆으로 지나는 몸이라 객실에서보다 작게 잡았다(추정).
pub const BODY: f64 = 0.15;
/// 이보다 낮은 문턱은 넘고, 이보다 높은 것(손잡이 고리, 차양)은 비켜 지난다(추정).
const HEIGHTS: [f64; 2] = [0.10, 1.55];

/// 이만한 칸(0.2 m²)이면 걸을 만한 곳으로 본다.
const ROOMY: usize = 80;

#[derive(Clone, Debug)]
pub struct CabRoom {
    /// 바닥의 높이.
    pub floor: f64,
    /// 벽 안쪽의 네모. 문은 닫힌 것으로 본다.
    pub x: [f64; 2],
    pub z: [f64; 2],
    /// 운전석에서 일어나 처음 서는 자리.
    pub stand: [f64; 2],
    across: usize,
    /// 칸마다 물건의 맨 위(바닥에서). 비었으면 0.
    tops: Vec<f64>,
    /// `stand`에서 걸어서 갈 수 있는 칸.
    reach: Vec<bool>,
}
impl CabRoom {
    /// 만드는 데 차 한 칸을 짓는 만큼 걸리므로, 운행을 준비할 때 한 번만 부른다.
    pub fn new(f: &TrainSpec) -> Option<Self> {
        let parts = build_coach(f, Role::Lead, true, false);
        Self::within(f, [&parts.body, &parts.glass, &parts.atlas, &parts.screen])
    }
    fn within(f: &TrainSpec, parts: [&CoachGeometry; 4]) -> Option<Self> {
        let g = car_space(f, true);
        let half = g.half - 0.112;
        // 운전실 벽이 없는 차에서는 첫 문 앞까지다.
        let z = [g.front, if g.cab_back > g.front + 0.5 { g.cab_back } else { crew_limits(f).cab_back }];
        let count = |[a, b]: [f64; 2]| ((b - a) / CELL).ceil() as usize;
        let across = count([-half, half]);
        let mut room = Self { floor: f.floor, x: [-half, half], z, stand: [0.; 2], across, tops: vec![0.; across * count(z)], reach: vec![] };
        for part in parts {
            for t in part.indices.chunks_exact(3) {
                room.block([0, 1, 2].map(|k| part.vertices[t[k] as usize].position.map(f64::from)));
            }
        }
        let eye = cab_position(f);
        let clear: Vec<bool> = (0..room.tops.len()).map(|i| room.clear(room.centre(i))).collect();
        // 운전석에서 가까운 자리부터 본다. 한 걸음도 못 떼는 틈은 건너뛰되, 그런 틈뿐이면 가장 넓은 곳에 선다.
        let mut order: Vec<usize> = (0..clear.len()).filter(|i| clear[*i]).collect();
        let far = |i: &usize| (room.centre(*i)[0] - eye.x).hypot(room.centre(*i)[1] - eye.z);
        order.sort_by(|a, b| far(a).total_cmp(&far(b)));
        let (mut stand, mut reach, mut most) = (None, vec![false; clear.len()], 0);
        let mut seen = reach.clone();
        for i in order {
            if seen[i] {
                continue;
            }
            let part = room.flood(&clear, i);
            part.iter().zip(&mut seen).for_each(|(p, s)| *s |= p);
            let count = part.iter().filter(|v| **v).count();
            if count > most {
                (stand, reach, most) = (Some(i), part, count);
            }
            if most >= ROOMY {
                break;
            }
        }
        let stand = stand?;
        room.stand = room.centre(stand);
        room.reach = reach;
        Some(room)
    }
    fn centre(&self, i: usize) -> [f64; 2] {
        [self.x[0] + ((i % self.across) as f64 + 0.5) * CELL, self.z[0] + ((i / self.across) as f64 + 0.5) * CELL]
    }
    fn cell(&self, [x, z]: [f64; 2]) -> Option<usize> {
        let [i, k] = [(x - self.x[0]) / CELL, (z - self.z[0]) / CELL].map(f64::floor);
        let i = (i >= 0. && k >= 0. && i < self.across as f64).then_some(k as usize * self.across + i as usize)?;
        (i < self.tops.len()).then_some(i)
    }
    /// 면이 지나는 칸을 막는다.
    fn block(&mut self, corners: [[f64; 3]; 3]) {
        let [low, high] = HEIGHTS.map(|h| self.floor + h);
        let band = cut(cut(corners.to_vec(), 1, low, 1.), 1, high, -1.);
        let span = |face: &[[f64; 3]], k: usize| face.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [a.min(p[k]), b.max(p[k])]);
        if band.is_empty() {
            return;
        }
        let deep = self.tops.len() / self.across;
        let run = |[a, b]: [f64; 2], from: f64, most: usize| {
            let k = |v: f64| ((v - from) / CELL).floor().clamp(-1., most as f64) as isize;
            k(a).max(0) as usize..(k(b) + 1).clamp(0, most as isize) as usize
        };
        for k in run(span(&band, 2), self.z[0], deep) {
            let near = self.z[0] + k as f64 * CELL;
            let row = cut(cut(band.clone(), 2, near, 1.), 2, near + CELL, -1.);
            if row.is_empty() {
                continue;
            }
            for i in run(span(&row, 0), self.x[0], self.across) {
                let left = self.x[0] + i as f64 * CELL;
                let piece = cut(cut(row.clone(), 0, left, 1.), 0, left + CELL, -1.);
                if !piece.is_empty() {
                    let top = &mut self.tops[k * self.across + i];
                    *top = top.max(span(&piece, 1)[1] - self.floor);
                }
            }
        }
    }
    /// 이 자리에 섰을 때 몸이 벽과 물건에 닿지 않는지.
    pub fn clear(&self, [x, z]: [f64; 2]) -> bool {
        let inside = |v: f64, [a, b]: [f64; 2]| v >= a + BODY && v <= b - BODY;
        let reach = (BODY / CELL).ceil() as isize + 1;
        inside(x, self.x)
            && inside(z, self.z)
            && (-reach..=reach).all(|i| {
                (-reach..=reach).all(|k| {
                    let Some(n) = self.cell([x + i as f64 * CELL, z + k as f64 * CELL]) else { return true };
                    let [cx, cz] = self.centre(n);
                    let gap = |d: f64| (d.abs() - CELL / 2.).max(0.);
                    self.tops[n] == 0. || gap(cx - x).hypot(gap(cz - z)) >= BODY
                })
            })
    }
    /// 이 자리에 설 수 있고, 운전석에서 걸어서 올 수 있는지. 되살린 자리를 살필 때도 쓴다.
    pub fn open(&self, at: [f64; 2]) -> bool {
        self.clear(at) && self.cell(at).is_some_and(|i| self.reach[i] || self.beside(i).any(|k| self.reach[k]))
    }
    /// 물건의 맨 위. 바닥에서 잰 높이이고, 빈 칸은 `None`이다.
    pub fn top(&self, at: [f64; 2]) -> Option<f64> {
        self.cell(at).map(|i| self.tops[i]).filter(|v| *v > 0.)
    }
    /// `from`에서 `by`만큼 걷는다. 막히면 벽이나 물건을 따라 미끄러진다.
    pub fn walk(&self, from: [f64; 2], by: [f64; 2]) -> [f64; 2] {
        let steps = (by[0].hypot(by[1]) / (CELL / 2.)).ceil().max(1.);
        let [dx, dz] = by.map(|v| v / steps);
        (0..steps as usize).fold(from, |[x, z], _| {
            [[x + dx, z + dz], [x + dx, z], [x, z + dz]].into_iter().find(|p| self.open(*p)).unwrap_or([x, z])
        })
    }
    fn beside(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (x, across, count) = (i % self.across, self.across, self.tops.len());
        [(x > 0).then(|| i - 1), (x + 1 < across).then(|| i + 1), i.checked_sub(across), Some(i + across).filter(|k| *k < count)].into_iter().flatten()
    }
    fn flood(&self, clear: &[bool], from: usize) -> Vec<bool> {
        let mut seen = vec![false; clear.len()];
        let mut next = vec![from];
        seen[from] = true;
        while let Some(i) = next.pop() {
            for k in self.beside(i) {
                if clear[k] && !seen[k] {
                    seen[k] = true;
                    next.push(k);
                }
            }
        }
        seen
    }
}
/// 볼록한 면에서 `axis`의 값이 `at`보다 `side` 쪽인 곳만 남긴다.
fn cut(face: Vec<[f64; 3]>, axis: usize, at: f64, side: f64) -> Vec<[f64; 3]> {
    let depth = |p: &[f64; 3]| (p[axis] - at) * side;
    let mut out = Vec::with_capacity(face.len() + 1);
    for (i, p) in face.iter().enumerate() {
        let q = &face[(i + 1) % face.len()];
        let (a, b) = (depth(p), depth(q));
        if a >= 0. {
            out.push(*p);
        }
        if (a > 0. && b < 0.) || (a < 0. && b > 0.) {
            out.push([0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * a / (a - b)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::{LINE_ONE_CARS, get_train_spec};
    use crate::train::geometry::finish_bytes;
    use crate::train::photo::COATS;
    use std::collections::BTreeMap;

    /// 서 있는 사람의 눈높이. scene/world/stroll.rs의 `UPRIGHT`와 같다.
    const EYE: f64 = 1.58;

    /// 노선이 쓰는 모든 차종을 한 번씩.
    fn every_kind() -> BTreeMap<String, TrainSpec> {
        let mut kinds = BTreeMap::new();
        let railway = crate::session::Railway::open().unwrap();
        let own = railway.network.iter().map(|l| (&*l.train.code, &*l.train.number));
        for (code, number) in own.chain(LINE_ONE_CARS.map(|n| ("K1", n))).chain([("K5", "5001")]) {
            let f = get_train_spec(code, Some(number));
            kinds.entry(format!("{} {}", f.code, f.number)).or_insert(f);
        }
        kinds
    }
    #[test]
    fn every_cab_can_be_walked_and_nothing_is_passed_through() {
        for (name, f) in every_kind() {
            let Some(room) = CabRoom::new(&f) else { panic!("{name}: 설 자리가 없음") };
            let area = room.reach.iter().filter(|v| **v).count() as f64 * CELL * CELL;
            let eye = cab_position(&f);
            println!("\n{name}: 바닥 {:.2}, x {:.2?}, z {:.2?}, 눈 [{:.2}, {:.2}], 서는 자리 {:.2?}, 걷는 넓이 {area:.2} m²", room.floor, room.x, room.z, eye.x, eye.z, room.stand);
            for row in 0..room.tops.len() / room.across {
                let mark = |i| if room.reach[i] { '.' } else if room.tops[i] > 1.3 { '#' } else if room.tops[i] > 0. { 'o' } else { ' ' };
                println!("|{}|", (0..room.across).map(|k| mark(row * room.across + k)).collect::<String>());
            }
            assert!(area > 0.2, "{name}: {area}");
            // 여덟 방향으로 오래 걸어도 몸이 물건에 들어가지 않고, 서던 자리로 돌아올 수 있다.
            let mut at = room.stand;
            for lap in 0..4 {
                for k in 0..8 {
                    let a = f64::from(k + lap) * std::f64::consts::FRAC_PI_4;
                    at = room.walk(at, [a.sin() * 3., a.cos() * 3.]);
                    assert!(room.clear(at) && room.open(at), "{name}: {at:?}");
                }
            }
        }
    }
    /// 눈에서 `d` 쪽으로 가다가 면에 닿는 곳. `d`의 몇 배인지로 낸다.
    fn meets([a, b, c]: &[[f64; 3]; 3], from: [f64; 3], d: [f64; 3]) -> Option<f64> {
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let less = |a: &[f64; 3], b: &[f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let (e, g) = (less(b, a), less(c, a));
        let p = cross(d, g);
        let k = dot(e, p);
        if k.abs() < 1e-12 {
            return None;
        }
        let s = less(&from, a);
        let q = cross(s, e);
        let (u, v, t) = (dot(s, p) / k, dot(d, q) / k, dot(g, q) / k);
        (u >= 0. && v >= 0. && u + v <= 1. && t > 1e-6).then_some(t)
    }
    /// 4호선에서 천장이 굽은 앞벽보다 뒤에서 시작해, 일어서면 그 사이로 차체의 도장 안쪽이 보였다.
    #[test]
    fn the_outer_shell_never_shows_above_the_ceiling() {
        let coats = COATS.map(finish_bytes);
        let mut faults = vec![];
        for (name, f) in every_kind() {
            let g = car_space(&f, true);
            let parts = build_coach(&f, Role::Lead, true, false).parts();
            let Some(room) = CabRoom::within(&f, parts.each_ref()) else { panic!("{name}: 설 자리가 없음") };
            let height = f.floor + EYE;
            // 눈보다 높고 운전실 쪽에 있는 면만 남긴다. 뒤의 두 값은 도장인지, 유리인지다.
            let mut faces: Vec<([[f64; 3]; 3], bool, bool)> = vec![];
            for (kind, part) in parts.iter().enumerate() {
                for t in part.indices.chunks_exact(3) {
                    let corners = [0, 1, 2].map(|k| &part.vertices[t[k] as usize]);
                    let at = corners.map(|v| v.position.map(f64::from));
                    if at.iter().any(|p| p[1] > height) && at.iter().any(|p| p[2] < room.z[1]) {
                        faces.push((at, coats.contains(&corners[0].finish), kind == 1));
                    }
                }
            }
            // 처음 서는 자리와, 걸어갈 수 있는 곳의 왼쪽, 오른쪽, 뒤쪽 끝.
            let open: Vec<[f64; 2]> = (0..room.reach.len()).filter(|i| room.reach[*i]).map(|i| room.centre(i)).collect();
            let far = |k: usize, sign: f64| *open.iter().max_by(|a, b| (a[k] * sign).total_cmp(&(b[k] * sign))).unwrap();
            let mut seen: Vec<([f64; 2], [f64; 3], &str)> = vec![];
            for [x, z] in [room.stand, far(0, -1.), far(0, 1.), far(1, 1.)] {
                let eye = [x, height, z];
                for i in 0..=44 {
                    for k in 0..=30 {
                        let to = [room.x[0] + (room.x[1] - room.x[0]) * f64::from(i) / 44., g.ceiling - 0.015, g.front - 0.4 + 0.025 * f64::from(k)];
                        let d = [0, 1, 2].map(|n| to[n] - eye[n]);
                        let near = faces.iter().filter_map(|(at, coat, glass)| Some((meets(at, eye, d)?, *coat, *glass))).min_by(|a, b| a.0.total_cmp(&b.0));
                        let Some((t, coat, glass)) = near else {
                            seen.push(([x, z], to, "바깥"));
                            continue;
                        };
                        if coat && !glass && eye[1] + d[1] * t > g.ceiling + 0.002 {
                            seen.push(([x, z], [0, 1, 2].map(|n| eye[n] + d[n] * t), "도장"));
                        }
                    }
                }
            }
            if let Some((eye, at, what)) = seen.first() {
                faults.push(format!("{name}: {}곳, 눈 {eye:.2?}에서 {at:.2?}에 {what}", seen.len()));
            }
        }
        assert!(faults.is_empty(), "\n{}", faults.join("\n"));
    }
    #[test]
    fn a_face_blocks_the_cells_it_crosses_and_no_others() {
        let mut room = CabRoom { floor: 1., x: [-1., 1.], z: [0., 2.], stand: [0.; 2], across: 40, tops: vec![0.; 1600], reach: vec![] };
        // 바닥과 머리 위의 면은 막지 않는다.
        for y in [1.02, 2.9] {
            room.block([[-1., y, 0.], [1., y, 0.], [0., y, 2.]]);
        }
        assert!(room.tops.iter().all(|v| *v == 0.));
        room.block([[0.12, 1., 1.01], [0.12, 3., 1.01], [0.12, 1., 1.24]]);
        let blocked: Vec<_> = (0..1600).filter(|i| room.tops[*i] > 0.).map(|i| (i % 40, i / 40)).collect();
        assert_eq!(blocked, [(22, 20), (22, 21), (22, 22), (22, 23), (22, 24)]);
        // 머리보다 높은 곳은 잘라 낸다.
        assert!(room.top([0.12, 1.02]).is_some_and(|v| (v - HEIGHTS[1]).abs() < 1e-9));
        assert!(!room.clear([0.12 + BODY, 1.1]) && room.clear([0.15 + BODY + 0.01, 1.1]));
    }
}
