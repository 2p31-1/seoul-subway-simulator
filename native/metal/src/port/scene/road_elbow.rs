//! 큰길 둘만 만나 크게 꺾이는 마디의 바깥쪽 모퉁이.
//!
//! 토막은 네모난 포장이라 꺾인 마디의 바깥쪽에 쐐기가 빈다. 지도에서 한 줄기인 길은 꺾이는 각이 적혀 있어 보도를
//! 이웃까지 늘이지만(`walk_past`), 그 길이에 한도가 있어 크게 꺾이면 두 보도가 벌어진다. 줄기가 바뀌는 마디에는 각도 적혀
//! 있지 않다. 신도림 옆 공원로의 유턴 길에서는 아스팔트의 네모난 귀퉁이가 연석 없이 풀밭에 끝나고 보도가 끊겼다. 그런
//! 마디에는 두 길의 폭 그대로 도는 부채꼴의 포장과 연석과 보도를 놓고, 곧은 연석과 보도는 마디에서 끝낸다.
//!
//! 실제의 모퉁이 모양을 잰 것은 아니다. 여기서 꺾임으로 보는 각의 두 한도도 어림이다.
use super::base_crossing;
use super::geometry::Batch;
use super::oksu_bank::in_gallery;
use super::road_bank::{Banks, Brink, TOP};
use super::road_corner::{footway, miter, sheet};
use super::road_grade::{Grade, RoadGrade};
use super::road_meet::{Meets, Way};
use super::road_network::RoadId;
use super::road_walk::parted;
use super::seoul_roads::TRAINS;
use super::street_finish::{ASPHALT, SIDEWALK};
use super::subway_entrances::at_entrance;
use crate::geom::v3;
use crate::material::Mat;

/// 줄기가 바뀌는 마디에서 이보다 덜 꺾이면 틈이 보이지 않는다(라디안).
const LEAST: f64 = 0.1;
/// 이보다 더 꺾이면 되돌아가는 길이라 두 포장이 서로 덮는다.
const MOST: f64 = 1.75;
const STEPS: usize = 8;
/// 곧은 토막의 연석과 같은 자리와 높이: 가장자리에서 안팎으로, 도로면에서 위아래로.
const KERB: [f64; 2] = [-0.024, 0.174];
const KERB_TOP: f64 = 0.188;
const KERB_FOOT: f64 = -0.25;
/// 가장자리에서 보도의 안쪽까지.
const NEAR: f64 = 0.1;
/// 도로면에서 보도 옆면의 밑까지.
const FOOT: f64 = -0.5;
/// 곧은 토막의 끝과 겹치는 데서 두 면이 다투지 않게 이만큼 낮게 깐다.
const LAID: f64 = 0.004;

type Face = [[f64; 3]; 3];

/// 마디를 중심으로 도는 바깥쪽 모퉁이. 도로면은 마디의 높이로 평평하다.
#[derive(Clone, Debug)]
pub struct Elbow {
    pub at: [f64; 2],
    pub level: f64,
    /// 도로 폭의 반과 보도의 폭.
    pub half: f64,
    pub side: f64,
    /// 물어본 토막의 끝에서 바깥을 보는 방향과, 거기서 이웃의 끝까지 도는 각.
    from: [f64; 2],
    angle: f64,
    /// 물어본 토막에서 바깥이 오른쪽(1)인가 왼쪽(-1)인가.
    pub sign: f64,
    /// 물어본 토막이 그리는가. 한 모퉁이는 번호가 작은 토막이 맡는다.
    pub own: bool,
    pair: [RoadId; 2],
}
impl Elbow {
    /// 마디에서 보도의 바깥까지.
    pub fn reach(&self) -> f64 {
        self.half + self.side + 0.1
    }
    /// 바깥을 보는 방향을 `k`(0~1)만큼 돌린 것.
    fn toward(&self, k: f64) -> [f64; 2] {
        let ([x, z], (s, c)) = (self.from, (self.angle * k).sin_cos());
        [x * c - z * s, x * s + z * c]
    }
    /// 부채꼴 안이면 마디까지의 거리.
    fn away(&self, [x, z]: [f64; 2]) -> Option<f64> {
        let ([a, b], x, z) = (self.from, x - self.at[0], z - self.at[1]);
        let turned = (a * z - b * x).atan2(a * x + b * z) * self.angle.signum();
        (0. ..=self.angle.abs()).contains(&turned).then(|| x.hypot(z))
    }
    /// 아스팔트나 연석 위인가.
    pub fn covers(&self, at: [f64; 2]) -> bool {
        self.away(at).is_some_and(|r| r < self.half + NEAR)
    }
    /// 이 점에 보도가 깔렸으면 그 밑의 도로면.
    pub fn walk(&self, at: [f64; 2]) -> Option<f64> {
        self.away(at).filter(|r| (self.half + NEAR..=self.reach()).contains(r)).map(|_| self.level)
    }
    /// 보도의 바깥 가장자리를 따라가는 선분들. x, z와 도로면이다.
    pub fn rim(&self) -> Vec<[[f64; 3]; 2]> {
        let point = |i: usize| {
            let [x, z] = self.toward(i as f64 / STEPS as f64);
            [self.at[0] + x * self.reach(), self.at[1] + z * self.reach(), self.level]
        };
        (0..STEPS).map(|i| [point(i), point(i + 1)]).collect()
    }
    /// 아스팔트, 연석, 보도의 세모들.
    fn faces(&self) -> [Vec<Face>; 3] {
        const UP: [f64; 3] = [0., 1., 0.];
        let on = |[x, z]: [f64; 2], r: f64, y: f64| [self.at[0] + x * r, self.level + y, self.at[1] + z * r];
        let mut out: [Vec<Face>; 3] = [vec![], vec![], vec![]];
        for i in 0..STEPS {
            let [a, m, b] = [0., 0.5, 1.].map(|k| self.toward((i as f64 + k) / STEPS as f64));
            out[0].push(facing([on(a, 0., -LAID), on(a, self.half, -LAID), on(b, self.half, -LAID)], UP));
            let bands = [(1, KERB, [KERB_TOP, KERB_FOOT]), (2, [NEAR, self.side + 0.1], [TOP - LAID, FOOT])];
            for (k, [near, far], [top, foot]) in bands {
                let (near, far) = (self.half + near, self.half + far);
                let mut quad = |p: [f64; 3], q: [f64; 3], r: [f64; 3], s: [f64; 3], toward: [f64; 3]| {
                    out[k].extend([facing([p, q, r], toward), facing([p, r, s], toward)]);
                };
                quad(on(a, near, top), on(b, near, top), on(b, far, top), on(a, far, top), UP);
                quad(on(a, far, foot), on(b, far, foot), on(b, far, top), on(a, far, top), [m[0], 0., m[1]]);
                // 보도의 안쪽 옆면은 연석 속에 묻혀 있다.
                if k == 1 {
                    quad(on(a, near, foot), on(b, near, foot), on(b, near, top), on(a, near, top), [-m[0], 0., -m[1]]);
                }
            }
        }
        out
    }
    /// 차도의 가장자리 밑을 땅속까지 막는 옆면. 부채꼴의 아스팔트는 얇은 판이라, 비탈을 놓지 못하는 곳에서는 밑이 비어
    /// 보인다. 곧은 차도의 상자도 땅까지 내려간다.
    fn skirt(&self, ground: &dyn Fn(f64, f64) -> f64) -> Vec<Face> {
        let mut out = vec![];
        for i in 0..STEPS {
            let [a, m, b] = [0., 0.5, 1.].map(|k| self.toward((i as f64 + k) / STEPS as f64));
            let [[p, q], [r, s]] = [a, b].map(|[x, z]| {
                let (x, z) = (self.at[0] + x * self.half, self.at[1] + z * self.half);
                let foot = (self.level - 0.7).min(ground(x, z) - 0.3);
                [[x, self.level - LAID, z], [x, foot, z]]
            });
            let toward = [m[0], 0., m[1]];
            out.extend([facing([p, q, s], toward), facing([p, s, r], toward)]);
        }
        out
    }
    /// 보도의 바깥 가장자리에서 땅까지 비탈을 놓는다. 곧은 보도의 바깥에 놓는 것과 같고(road_bank.rs), 두 끝에서 그 비탈과
    /// 만난다.
    pub fn bank(&self, banks: &mut Banks, ground: &dyn Fn(f64, f64) -> f64, taken: &dyn Fn(f64, f64) -> bool) {
        // 도는 쪽으로 걸으면 바깥은 오른쪽으로 돌 때 왼쪽이다.
        let sign = -self.angle.signum();
        for (i, [a, b]) in self.rim().into_iter().enumerate() {
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            // 옆으로는 마디에서 멀어지는 쪽으로 재어, 이웃한 두 조각의 비탈이 벌어지지 않는다.
            let at = |t: f64, q: f64, y: f64| {
                let k = t / long;
                let [x, z] = self.toward((i as f64 + k) / STEPS as f64);
                v3(a[0] + (b[0] - a[0]) * k + x * q * sign, self.level + y, a[1] + (b[1] - a[1]) * k + z * q * sign)
            };
            banks.add(&Brink { at: &at, edge: 0., sign, top: TOP - 0.01, ground, taken }, 0., long);
        }
    }
    pub fn place(&self, pavement: &Batch, street: &Batch, ground: &dyn Fn(f64, f64) -> f64) {
        let walk = super::props::placing::paving(v3(self.at[0], 0., self.at[1])).blocks;
        let [mut asphalt, kerb, blocks] = self.faces();
        asphalt.extend(self.skirt(ground));
        for (batch, key, faces, tone) in [(pavement, ASPHALT, asphalt, 0xe6e6e5), (street, Mat::BASE, kerb, 0xc6c4bd), (street, SIDEWALK, blocks, walk)] {
            for face in faces {
                sheet(batch, key, face.map(|[x, y, z]| v3(x, y, z)), tone);
            }
        }
    }
}
/// 앞면이 `toward` 쪽을 보게 꼭짓점의 차례를 맞춘다.
fn facing([a, b, c]: Face, toward: [f64; 3]) -> Face {
    let ([u, v, w], [p, q, r]) = ([0, 1, 2].map(|n| b[n] - a[n]), [0, 1, 2].map(|n| c[n] - a[n]));
    let normal = [v * r - w * q, w * p - u * r, u * q - v * p];
    let ahead = (0..3).map(|n| normal[n] * toward[n]).sum::<f64>();
    if ahead < 0. { [a, c, b] } else { [a, b, c] }
}

/// 토막의 시작(`last`가 거짓)이나 끝에 둘 모퉁이. 평면과 두 길의 높이만 본다.
fn bend(meets: &Meets, way: u32, last: bool) -> Option<Elbow> {
    let r = &meets.ways[way as usize];
    let kerbed = |w: &Way| w.main && !w.bridge && !w.freeway;
    let tip = |w: &Way, last: bool| w.at(if last { w.length } else { 0. }, 0.);
    let level = |w: &Way, last: bool| if last { w.b } else { w.a };
    if !kerbed(r) {
        return None;
    }
    let (at, y) = (tip(r, last), level(r, last));
    let mut mate = None;
    for i in meets.around(way) {
        let w = &meets.ways[i as usize];
        for end in [false, true] {
            let [x, z] = tip(w, end);
            if (x - at[0]).hypot(z - at[1]) > 0.05 || (level(w, end) - y).abs() > 1.6 {
                continue;
            }
            // 셋이 만나면 네거리다. 거기의 모서리는 road_corner.rs가 맡는다.
            if !kerbed(w) || mate.is_some() {
                return None;
            }
            mate = Some((i, end));
        }
    }
    let (i, end) = mate?;
    let o = &meets.ways[i as usize];
    if (o.width - r.width).abs() > 0.01 || (level(o, end) - y).abs() > 0.05 {
        return None;
    }
    // 이 토막에서 마디로 나가는 방향과, 이웃을 따라 마디를 떠나는 방향.
    let e = if last { [r.dx, r.dz] } else { [-r.dx, -r.dz] };
    let f = if end { [-o.dx, -o.dz] } else { [o.dx, o.dz] };
    let angle = (e[0] * f[1] - e[1] * f[0]).atan2(e[0] * f[0] + e[1] * f[1]);
    let (half, side) = (r.width / 2., footway(r.width));
    let reach = half + side + 0.1;
    let needed = if o.salt == r.salt {
        // 늘인 보도가 한도에 걸리지 않으면 지금처럼 곧은 끝끼리 만난다.
        (reach * (angle / 2.).tan()).abs() > miter(angle, reach).abs() + 1e-6
    } else {
        angle.abs() > LEAST
    };
    if !needed || angle.abs() > MOST {
        return None;
    }
    // 오른쪽으로 돌면 바깥은 왼쪽이다.
    let outward = |[x, z]: [f64; 2]| [z * angle.signum(), -x * angle.signum()];
    let hand = |w: &Way, [x, z]: [f64; 2]| (z * w.dx - x * w.dz).signum();
    let (from, to) = (outward(e), outward(f));
    // 가운데 띠에는 보도가 없다.
    let median = |w: &Way, i: u32, sign: f64| sign < 0. && (w.divided || w.back == 0. && parted(meets, i));
    let sign = hand(r, from);
    if median(r, way, sign) || median(o, i, hand(o, to)) {
        return None;
    }
    let elbow = Elbow { at, level: y, half, side, from, angle, sign, own: r.id < o.id, pair: [r.id, o.id] };
    // 다른 길이 마디나 부채꼴에 닿으면 그 길의 모서리가 여기에 있다.
    let spots = [0.1, 0.3, 0.5, 0.7, 0.9].map(|k| elbow.toward(k)).into_iter().flat_map(|[x, z]| [half + 0.5, reach].map(|d| [at[0] + x * d, at[1] + z * d]));
    let spots: Vec<[f64; 2]> = spots.collect();
    let free = meets.around(way).filter(|n| *n != i).all(|n| {
        let w = &meets.ways[n as usize];
        let on = |p: [f64; 2], gap: f64| {
            let [s, q] = w.local(p);
            (-gap..=w.length + gap).contains(&s) && q.abs() < w.width / 2. + gap && (w.level(s) - y).abs() < 1.6
        };
        !on(at, 0.5) && !spots.iter().any(|p| on(*p, 0.3))
    });
    free.then_some(elbow)
}
/// 꺾인 마디로 이어질 연석과 보도가 땅 위에 깔리는 토막인가. 그리는 쪽(seoul_roads.rs)과 땅 쪽(seoul_land.rs)이 함께 쓴다. 둘이
/// 다르면 그리지 않은 모퉁이를 밟거나, 그린 모퉁이에 보도가 없다고 답한다.
pub fn grounded(grade: &RoadGrade, id: RoadId, ground: &dyn Fn(f64, f64) -> f64, water: &dyn Fn(f64, f64) -> bool) -> bool {
    let r = &grade.roads[id];
    let Grade { a, b, roof, .. } = grade.drawn(id);
    let (h, x, z) = ((a + b) * 0.5, (r.x + r.u) * 0.5, (r.z + r.v) * 0.5);
    let ground = ground(x, z);
    let raised = r.bridge || h - ground > 3.25 || roof != f64::NEG_INFINITY && h > roof && roof > ground;
    !raised && !in_gallery(r) && !grade.trenches.contains_key(&id) && !(h < 6.3 && water(x, z))
}
/// 토막의 두 끝에 놓을 모퉁이. `stands`는 그 토막의 연석과 보도가 땅 위에 깔리는지 답한다. 선로와 지하 출구의 둘레에는
/// 놓지 않는다.
pub fn elbows(grade: &RoadGrade, meets: &Meets, way: u32, stands: &dyn Fn(RoadId) -> bool) -> [Option<Elbow>; 2] {
    [false, true].map(|last| {
        let e = bend(meets, way, last).filter(|e| e.pair.iter().all(|id| stands(*id)))?;
        let ([x, z], wide) = (e.at, e.reach() * 2.);
        let roof = (grade.clearance)(x, z, wide, wide, 0.);
        let trains = e.level < roof && e.level + 1.3 > roof - TRAINS;
        let yard = (grade.tracks.below(x, z, wide, wide, 0.) - e.level).abs() < 3.;
        (!trains && !yard && !at_entrance(x, z, e.reach()) && !base_crossing::near(x, z)).then_some(e)
    })
}
/// `sign`쪽의 연석과 보도가 마디에서 끝나 모퉁이로 이어지는가: 토막의 시작과 끝.
pub fn held(elbows: &[Option<Elbow>; 2], sign: f64) -> [bool; 2] {
    [0, 1].map(|k| elbows[k].as_ref().is_some_and(|e| e.sign == sign))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_meet::tests::meets;

    /// 지하철 출구가 없는 먼 자리.
    const O: f64 = 90000.;
    /// `meets`는 두 토막씩 한 줄기로 묶는다. 줄기를 바꾸려고 사이에 끼우는 먼 토막.
    const FAR: [f64; 7] = [O + 900., O, O + 930., O, 7., 1., 1.];

    /// 오른쪽으로 직각으로 꺾이는 두 길의 바깥 모퉁이가 두 토막에서 같고, 곧은 보도의 끝에서 끝까지 이어진다.
    #[test]
    fn the_walk_goes_round_where_two_roads_turn() {
        let (a, b) = ([O - 30., O, O, O, 14., 2., 2.], [O, O, O, O + 30., 14., 2., 2.]);
        let back = [O, O + 30., O, O, 14., 2., 2.];
        for (rows, ends) in [([a, FAR, b], [true, false]), ([a, FAR, back], [true, true])] {
            let m = meets(&rows);
            let seen = [(0, ends[0]), (2, ends[1])].map(|(way, last)| bend(&m, way, last).unwrap());
            assert!(seen[0].own && !seen[1].own);
            assert_eq!(seen[0].sign, -1.);
            assert_eq!(seen[1].sign, if ends[1] { 1. } else { -1. });
            for e in &seen {
                // 바깥은 두 길의 반대쪽인 +x, -z이다.
                for k in [0.01, 0.25, 0.5, 0.75, 0.99_f64] {
                    let (s, c) = (k * std::f64::consts::FRAC_PI_2).sin_cos();
                    let on = |r: f64| [O + s * r, O - c * r];
                    assert!(e.covers(on(6.9)) && e.walk(on(6.9)).is_none(), "{k}");
                    assert!(!e.covers(on(8.)) && e.walk(on(8.)) == Some(0.) && e.walk(on(9.6)) == Some(0.), "{k}");
                    assert!(e.walk(on(9.8)).is_none());
                }
                assert!(!e.covers([O - 1., O - 1.]) && !e.covers([O + 1., O + 1.]));
                assert!(e.rim().iter().flatten().all(|p| ((p[0] - O).hypot(p[1] - O) - 9.66).abs() < 1e-9));
            }
            // 다른 끝에는 이웃이 없다.
            assert!(bend(&m, 0, !ends[0]).is_none());
        }
    }
    /// 곧거나 조금 꺾인 길, 세 길이 만나는 마디, 폭이 바뀌는 마디에는 놓지 않는다.
    #[test]
    fn other_joints_stay_as_they_are() {
        let a = [O - 30., O, O, O, 14., 2., 2.];
        let on = |turn: f64, width: f64| [O, O, O + 30. * turn.cos(), O + 30. * turn.sin(), width, 2., 2.];
        assert!(bend(&meets(&[a, FAR, on(0.05, 14.)]), 0, true).is_none());
        assert!(bend(&meets(&[a, FAR, on(1.2, 14.)]), 0, true).is_some());
        assert!(bend(&meets(&[a, FAR, on(1.2, 10.)]), 0, true).is_none());
        assert!(bend(&meets(&[a, FAR, on(2.4, 14.)]), 0, true).is_none());
        assert!(bend(&meets(&[a, FAR, on(1.2, 14.), on(-1.2, 14.)]), 0, true).is_none());
        // 한 줄기는 늘인 보도가 만나지 못할 때만 놓는다.
        assert!(bend(&meets(&[a, on(0.3, 14.)]), 0, true).is_none());
        assert!(bend(&meets(&[a, on(-0.86, 14.)]), 0, true).is_some_and(|e| e.sign == 1.));
    }
    /// 비탈이 보도의 바깥에서 시작해 땅에서 끝나고, 어느 쪽으로 돌아도 위를 본다. 차도의 옆면은 땅속까지 내려간다.
    #[test]
    fn an_elbow_is_banked_down_to_the_ground() {
        for turn in [1.2, -1.2_f64] {
            let m = meets(&[[O - 30., O, O, O, 14., 2., 2.], FAR, [O, O, O + 30. * turn.cos(), O + 30. * turn.sin(), 14., 2., 2.]]);
            let e = bend(&m, 0, true).unwrap();
            let mut banks = Banks::default();
            e.bank(&mut banks, &|_, _| -0.5, &|_, _| false);
            let points = banks.points();
            assert!(!points.is_empty());
            let (high, low) = points.iter().fold((f64::NEG_INFINITY, f64::INFINITY), |(h, l), p| (h.max(p.y), l.min(p.y)));
            assert!((high - TOP + 0.01).abs() < 1e-3 && (low + 0.55).abs() < 1e-3, "{low} {high}");
            assert!(points.iter().all(|p| (p.x - O).hypot(p.z - O) > e.reach() - 1e-2));
            for [a, b, c] in points.as_chunks::<3>().0 {
                assert!((b.z - a.z) * (c.x - a.x) - (b.x - a.x) * (c.z - a.z) > 0., "{turn}");
            }
            let skirt = e.skirt(&|_, _| -2.);
            assert!(skirt.iter().flatten().any(|p| (p[1] + 2.3).abs() < 1e-9));
        }
    }
    /// 면이 모두 위나 바깥을 보고, 보도의 윗면이 곧은 보도와 같은 높이다.
    #[test]
    fn the_pieces_of_an_elbow_face_out() {
        for turn in [1.2, -1.2_f64] {
            let m = meets(&[[O - 30., O, O, O, 14., 2., 2.], FAR, [O, O, O + 30. * turn.cos(), O + 30. * turn.sin(), 14., 2., 2.]]);
            let e = bend(&m, 0, true).unwrap();
            let [asphalt, kerb, walk] = e.faces();
            let normal = |[a, b, c]: &Face| {
                let ([u, v, w], [p, q, r]) = ([0, 1, 2].map(|n| b[n] - a[n]), [0, 1, 2].map(|n| c[n] - a[n]));
                [v * r - w * q, w * p - u * r, u * q - v * p]
            };
            assert!(asphalt.len() == STEPS && asphalt.iter().all(|f| normal(f)[1] > 0.));
            let flat = |f: &&Face| f.iter().all(|p| p[1] == f[0][1]);
            assert!(kerb.iter().chain(&walk).filter(flat).all(|f| normal(f)[1] > 0.));
            assert!(walk.iter().filter(flat).all(|f| (f[0][1] - TOP + LAID).abs() < 1e-9));
            for f in walk.iter().filter(|f| !flat(f)) {
                let n = normal(f);
                assert!(n[0] * (f[0][0] - O) + n[2] * (f[0][2] - O) > 0.);
            }
        }
    }
}
