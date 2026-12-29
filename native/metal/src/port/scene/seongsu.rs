//! src/scene/seongsu.ts
use super::geometry::*;
use super::props::placing::over_walk;
use super::seongsu_beds;
use super::seoul_facades::{tree, FOLIAGE};
use super::verge::{Barrier, Place, barrier, barriers, verge_land};
use crate::course::Course;
use crate::geom::{v3, Vector3};
use crate::js;
use crate::lines::smoothstep;
use crate::scene::ballast::beside::{self, Edge};
use crate::material::{Mat, Surfaces, WEB_LOOK};
use crate::seoul::noise::SECTIONS;
use crate::seoul::seongsu::{Junction, Link, main_beside, seongsu_cell, yard_cell};
use std::sync::Arc;

// The four roads at Seongsu lie on their own deck, so the ordinary edge of
// the viaduct never reaches its screens. Front views between Ttukseom and
// Konkuk (gPu-4oOsXZc, 66 s and 90 s; 8NF0WlI, 1845 s and 1935 s) show them
// outside all tracks first and against the main pair once a branch has
// dropped below its deck.
struct ScreenLine<'a> {
    c: &'a Course,
    junction: &'a Junction,
    branch: usize,
    main: usize,
    /// Row from which the screen follows the main instead of the branch.
    split: usize,
}
impl<'a> ScreenLine<'a> {
    fn new(c: &'a Course, junction: &'a Junction, side: f64) -> Self {
        let mut line = Self { c, junction, branch: 0, main: 1, split: junction.rows.len() - 1 };
        line.branch = if side * line.lateral(0, 0) > 0. { 0 } else { 3 };
        line.main = if side * line.lateral(1, 0) > side * line.lateral(2, 0) { 1 } else { 2 };
        if junction.yard.is_none() {
            if let Some(i) = junction.rows.iter().position(|row| row[line.branch][1] < row[line.main][1] - 1.) {
                line.split = i;
            }
        }
        line
    }
    fn chainage(&self, i: usize) -> f64 {
        self.junction.start + self.junction.sign * i as f64 * 5.
    }
    fn lateral(&self, k: usize, i: usize) -> f64 {
        let (c, d) = (self.c, self.chainage(i));
        let p = c.frame(d);
        let [x, _, z, _] = self.junction.rows[i][k];
        p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d)
    }
    /// The branch train still passes close by on its ramp, so the screen of
    /// the mains stands nearer to them until the branch is underneath.
    fn inset(&self, d: f64) -> f64 {
        if self.junction.yard.is_some() { 0. } else { 0.86 * (1. - smoothstep(60., 72., (d - self.junction.start) * self.junction.sign / 5.)) }
    }
    /// Offset and level of road `k`.
    fn at(&self, k: usize, d: f64) -> [f64; 2] {
        let rows = &self.junction.rows;
        let u = js::max(0., js::min(rows.len() as f64 - 1.001, (d - self.junction.start) * self.junction.sign / 5.));
        let i = js::floor(u);
        let (t, i) = (u - i, i as usize);
        let base = |n: usize| rows[n][k][1] - self.c.frame(self.chainage(n)).y;
        [self.lateral(k, i) * (1. - t) + self.lateral(k, i + 1) * t, base(i) * (1. - t) + base(i + 1) * t]
    }
}
/// Where the screens of the two junctions stand, every metre: the distance
/// along the course, and the point of the wall nearest to the tracks with the
/// level of the rail beside it.
pub fn junction_faces(c: &Course) -> Vec<(f64, [f64; 3])> {
    let mut out = vec![];
    for junction in [seongsu_cell(c, 0., c.length), yard_cell(c, 0., c.length)].into_iter().flatten() {
        if junction.branch {
            continue;
        }
        let end = junction.start + junction.sign * (junction.rows.len() as f64 - 1.) * 5.;
        for side in [-1., 1.] {
            let line = ScreenLine::new(c, &junction, side);
            let cut = line.chainage(line.split);
            for run in barriers(c, js::min(junction.start, end), js::max(junction.start, end)) {
                if js::truthy(run.side) && run.side != side {
                    continue;
                }
                let setback = SECTIONS.iter().find(|s| s.0 == run.style).unwrap().1.setback;
                for d in js::range(js::ceil(run.a), js::floor(run.z) + 1.) {
                    let main = cut != end && (d - cut) * junction.sign >= 0.;
                    let [x, y] = line.at(if main { line.main } else { line.branch }, d);
                    let u = (x + side * (setback - 0.12 - if main { line.inset(d) } else { 0. })) * c.layout_sign(d);
                    let f = c.frame(d);
                    out.push((d, [f.x - f.dz * f.onto(u), f.y + y, f.z + f.dx * f.onto(u)]));
                }
            }
        }
    }
    out
}
/// 표의 벽 하나가 갈림목이나 구내에서 서는 자리.
#[cfg(test)]
pub(super) struct Screen {
    /// 제 선로에서 오른쪽으로.
    pub x: f64,
    /// 제 레일에서 잰 가장 낮은 점과 가장 높은 점.
    pub reach: [f64; 2],
    /// 벽이 따라 서는 선로.
    pub road: f64,
    /// 네 선로의 옆 자리와 레일의 높이.
    pub roads: [[f64; 2]; 4],
}
/// `junction_screens`가 `d`에 벽을 세우는 자리. 그 밖의 곳에서는 None이다.
#[cfg(test)]
pub(super) fn screen_at(c: &Course, run: &Barrier, side: f64, d: f64) -> Option<Screen> {
    let junction = [seongsu_cell(c, d, d), yard_cell(c, d, d)].into_iter().flatten().find(|j| !j.branch)?;
    let line = ScreenLine::new(c, &junction, side);
    let (cut, end) = (line.chainage(line.split), line.chainage(junction.rows.len() - 1));
    let main = cut != end && (d - cut) * junction.sign >= 0.;
    let [road, up] = line.at(if main { line.main } else { line.branch }, d);
    let section = &SECTIONS.iter().find(|s| s.0 == run.style).unwrap().1;
    let x = road + side * (section.setback - if main { line.inset(d) } else { 0. });
    let deep = if main { 0.55 } else { 1.58 };
    Some(Screen { x, reach: [up - deep, up + section.top], road, roads: std::array::from_fn(|k| line.at(k, d)) })
}
/// 성수지선의 장면에 본선의 방음벽을 세운다. 벽의 표와 자리는 본선의 것이라 어느 열차에서 보아도 같다.
pub fn screens_of_the_main(c: &Course, kit: &Arc<Surfaces>, a: f64, z: f64) -> Option<Batch> {
    if WEB_LOOK || !c.line.shared {
        return None;
    }
    let (main, [from, to]) = main_beside(c, a, z)?;
    let junction = seongsu_cell(&main, from, to)?;
    let b = Batch::new(&main, kit, "Screens beside");
    junction_screens(&b, &junction, from, to);
    Some(b)
}
fn junction_screens(b: &Batch, junction: &Junction, a: f64, z: f64) {
    let Junction { start, sign, ref rows, .. } = *junction;
    let end = start + sign * (rows.len() as f64 - 1.) * 5.;
    let (lo, hi) = (js::max(a, js::min(start, end)), js::min(z, js::max(start, end)));
    if hi <= lo {
        return;
    }
    for side in [-1., 1.] {
        let line = ScreenLine::new(&b.course, junction, side);
        let cut = line.chainage(line.split);
        for run in barriers(&b.course, lo, hi) {
            if js::truthy(run.side) && run.side != side {
                continue;
            }
            let offset = side * SECTIONS.iter().find(|s| s.0 == run.style).unwrap().1.setback;
            for (k, p, q) in [(line.branch, start, cut), (line.main, cut, end)] {
                let (from, to) = (js::max(run.a, js::min(p, q)), js::min(run.z, js::max(p, q)));
                if to - from > 0.01 {
                    let main = k == line.main;
                    let x = |d: f64| line.at(k, d)[0] + offset - if main { side * line.inset(d) } else { 0. };
                    let place = Place { x: &x, lift: &|d| line.at(k, d)[1], deep: if main { 0.55 } else { 1.58 }, free: [false; 2] };
                    barrier(b, &Barrier { a: from, z: to, ..run }, side, &|_| 0., Some(place));
                }
            }
        }
    }
}

/// Whether a pier stands under track `k` at row `i`.
pub(super) fn stands(junction: &Junction, k: usize, i: usize) -> bool {
    if i % 6 != 0 {
        return false;
    }
    let main = k == 1 || k == 2;
    match &junction.yard {
        Some(yard) => main == (i >= yard.buffers),
        // A clear span over the curved road; no pier through its wire.
        None => !(main && (54..=66).contains(&i)),
    }
}
/// Feet of the piers between two distances along the course.
pub fn junction_piers(c: &Course, a: f64, z: f64) -> Vec<[f64; 2]> {
    let mut out = vec![];
    for junction in [seongsu_cell(c, a, z), yard_cell(c, a, z)].into_iter().flatten() {
        for (i, row) in junction.rows[..junction.rows.len() - 1].iter().enumerate() {
            out.extend((0..4).filter(|&k| stands(&junction, k, i)).map(|k| [row[k][0], row[k][2]]));
        }
    }
    out
}

// Use world sections, not offsets on the player track: beyond the flyunder
// the adjacent formation turns through almost a right angle.
/// 성수 동쪽 구내의 네 선로를 한 번에 넘는 흰 격자 문형(영상 gPu-4oOsXZc 3915~3954초).
/// 서쪽 네 선로에는 없다(같은 영상 51~90초). 보와 기둥의 굵기, 높이는 영상에서 잰 어림값.
/// `ends`는 두 기둥 자리의 레일 높이, `roads`는 전차선을 매다는 선로들의 가운데.
fn yard_portal(b: &Batch, ends: [Vector3; 2], roads: &[Vector3]) {
    const WHITE: u32 = 0xd3d6d6;
    let [p, q] = ends;
    let span = q.clone().sub(p).length();
    let along = *q.clone().sub(p).multiply_scalar(1. / span);
    // 보의 두께 방향.
    let deep = *v3(along.z, 0., -along.x).normalize();
    let at = |from: Vector3, u: f64, h: f64, w: f64| {
        let mut o = *from.clone().add_scaled_vector(along, u).add_scaled_vector(deep, w);
        o.y += h;
        o
    };
    let (low, high, half) = (7.35, 8.05, 0.25);
    let bays = js::round(span / 1.1);
    for w in [-half, half] {
        for h in [low, high] {
            b.rod(Mat::PAINT, at(p, 0., h, w), at(p, span, h, w), 0.04, WHITE, 0.08);
        }
        for i in js::range(0., bays) {
            let (u, v) = (span * i / bays, span * (i + 1.) / bays);
            let mid = (u + v) / 2.;
            b.rod(Mat::PAINT, at(p, u, low, w), at(p, mid, high, w), 0.025, WHITE, 0.05);
            b.rod(Mat::PAINT, at(p, mid, high, w), at(p, v, low, w), 0.025, WHITE, 0.05);
        }
    }
    for i in js::range_to(0., bays) {
        let u = span * i / bays;
        b.rod(Mat::PAINT, at(p, u, low, -half), at(p, u, low, half), 0.025, WHITE, 0.05);
    }
    for end in [p, q] {
        let posts = [[-0.2, -half], [0.2, -half], [0.2, half], [-0.2, half]];
        for j in 0..4 {
            let ([u, w], [v, x]) = (posts[j], posts[(j + 1) % 4]);
            b.rod(Mat::PAINT, at(end, u, -0.45, w), at(end, u, high, w), 0.035, WHITE, 0.07);
            for n in js::range(0., 14.) {
                let h = |i: f64| -0.4 + (low + 0.4) * i / 14.;
                let (from, to) = if n % 2. == 0. { ([u, w], [v, x]) } else { ([v, x], [u, w]) };
                b.rod(Mat::PAINT, at(end, from[0], h(n), from[1]), at(end, to[0], h(n + 1.), to[1]), 0.018, WHITE, 0.036);
            }
        }
        // 보와 기둥이 만나는 자리를 감싼 판.
        b.rod(Mat::PAINT, at(end, -0.38, (low + high) / 2., 0.), at(end, 0.38, (low + high) / 2., 0.), 0.35, WHITE, 0.7);
    }
    for road in roads {
        let hang = at(*road, 0., 6.42, 0.);
        for u in [-0.5, 0.5] {
            b.rod(Mat::PAINT, at(*road, u, low, 0.), hang, 0.03, WHITE, 0.);
        }
        b.rod(Mat::PAINT, hang, at(*road, 0., 6.26, 0.), 0.05, 0x6d4a38, 0.);
    }
}

pub fn junction_tracks(b: &Batch, junction: &Junction, mut a: f64, mut z: f64) {
    let Junction { start, sign, ref rows, .. } = *junction;
    let yard = junction.yard.is_some();
    let buffers = junction.yard.as_ref().map_or(f64::INFINITY, |y| y.buffers as f64);
    // The shuttle terminates at 211: its final cell owns the whole yard,
    // not the extrapolated player tangent beyond the stop.
    if yard && junction.branch {
        if start < a || start >= z {
            return;
        }
        a = -f64::INFINITY;
        z = f64::INFINITY;
    }
    let land = verge_land(&b.course);
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    let screened = if junction.branch { vec![] } else { [-1., 1.].map(|side| ScreenLine::new(&b.course, junction, side)).into() };
    if !junction.branch {
        junction_screens(b, junction, a, z);
    }
    // The first west junction bay is present once even on the short shuttle stub.
    let bay = start + sign * 2.5;
    if !yard && a <= bay && bay < z {
        if let Some(level) = ground {
            seongsu_street(b, level.as_ref());
        }
    }
    for k in js::range(0., 4.) {
        let outside = (if k < 2. { -1. } else { 1. }) * (if yard { -1. } else { 1. });
        let last = if yard && (k == 0. || k == 3.) { buffers } else { (rows.len() as f64) - 1. };
        let section = |i: f64| {
            let [x, y, v, roll] = rows[i as usize][k as usize];
            let p = rows[(js::max(0., i - 1.)) as usize][k as usize];
            let q = rows[(js::min(last, i + 1.)) as usize][k as usize];
            let right = *v3(p[2] - q[2], 0., q[0] - p[0]).normalize();
            move |r: f64, h: f64| {
                let offset = r * js::cos(roll) - h * js::sin(roll);
                return v3(x + right.x * offset, y + h * js::cos(roll) + r * js::sin(roll), v + right.z * offset);
            }
        };
        // 전선을 잡는 줄은 급한 곡선에서 20 m마다, 구내의 빔에서는 30 m마다다. 20 m는 추정이다.
        let bay = if yard { 6. } else { 4. };
        let pulled = |i: f64| {
            let row = |i: f64| rows[js::max(0., js::min(last, i)) as usize][k as usize];
            let (o, p, q) = (row(i), row(i - 2.), row(i + 2.));
            let right = *v3(p[2] - q[2], 0., q[0] - p[0]).normalize();
            let bow = ((p[0] + q[0]) / 2. - o[0]) * right.x + ((p[2] + q[2]) / 2. - o[2]) * right.z;
            if js::abs(bow) > 100. / 3200. { -0.2 * js::sign(bow) } else if (i / bay) % 2. == 0. { 0.2 } else { -0.2 }
        };
        // 잡은 줄 사이를 곧게 지나는 전선의 점.
        let strung = |i: f64, h: f64| {
            let u = js::floor(i / bay) * bay;
            let v = js::min(u + bay, last);
            let t = if v > u { (i - u) / (v - u) } else { 0. };
            *section(u)(pulled(u), h).lerp(section(v)(pulled(v), h), t)
        };
        for i in js::range(0., last) {
            let extension = yard && i >= buffers;
            let outer = if extension { k == 1. || k == 2. } else { k == 0. || k == 3. };
            let d = start + sign * i * 5.;
            // A cell owns an entire bay by midpoint, including at a loop seam.
            if d + sign * 2.5 < a || d + sign * 2.5 >= z {
                continue;
            }
            let p = section(i);
            let q = section(i + 1.);
            let strip =
                |material: Mat, x: f64, y: f64, u: f64, v: f64, color: u32| b.quad(material, p(x, y), q(x, y), q(u, v), p(u, v), color, 1.);
            if yard && k == (if extension { 1. } else { 0. }) {
                let opposite = |j: f64, h: f64| {
                    let [x, y, z, _] = rows[j as usize][(if extension { 2. } else { 3. }) as usize];
                    return v3(x, y + h, z);
                };
                for h in [-0.45, -1.53] {
                    b.quad(Mat::CEMENT, p(0., h), q(0., h), opposite(i + 1., h), opposite(i, h), 0x928f85, 1.);
                }
            }
            if !yard || outer {
                let inner = if yard { 0. } else { -2.45 * outside };
                strip(Mat::CEMENT, inner, -0.45, 2.45 * outside, -0.45, 0xb5afa0);
                strip(Mat::CEMENT, 2.45 * outside, -1.53, inner, -1.53, 0x817e76);
            }
            if !WEB_LOOK {
                beside::piece(b, [p(-0.751, 0.), p(0.751, 0.)], [q(-0.751, 0.), q(0.751, 0.)], [Edge::Deck; 2]);
            } else {
                strip(Mat::STONE, -1.76, -0.29, 1.76, -0.29, 0xb1a698);
            }
            for s in [-1., 1.] {
                if !yard || (outer && s == outside) {
                    strip(Mat::CEMENT, s * 2.45, -0.45, s * 2.45, -1.53, 0x99978e);
                }
                if !WEB_LOOK {
                    continue;
                }
                let r = s * 0.751;
                strip(Mat::RAIL_WEB, r, -0.15, r, -0.025, 0x754a32);
                strip(Mat::CHROME, r - 0.034, 0., r + 0.034, 0., 0xd9cec0);
            }
            let n = js::round(p(0., 0.).distance_to(q(0., 0.)) / 0.625);
            for j in js::range(0., if WEB_LOOK { n } else { 0. }) {
                let tie = |r: f64| *p(r, -0.22).lerp(q(r, -0.22), j / n);
                b.rod(Mat::SLEEPER, tie(-1.24), tie(1.24), 0.07, 0x938c81, 0.24);
            }
            for h in [5.5, 6.26] {
                b.rod(Mat::STEEL, strung(i, h), strung(i + 1., h), 0.018, 0x70523d, 0.);
            }
            b.rod(Mat::STEEL, strung(i, 5.5), strung(i, 6.26), 0.015, 0x70523d, 0.);
            if yard && !outer {
                continue;
            }
            if yard && i == buffers - 1. {
                // The road ends 498 m east of the centre, 2 m before the edge of the slab.
                let stop = |r: f64, h: f64| *p(r, h).lerp(q(r, h), 0.6);
                for s in [-1., 1.] {
                    b.rod(Mat::STEEL, stop(s * 0.75, 0.), stop(s * 0.75, 1.), 0.1, 0x454746, 0.);
                }
                b.rod(Mat::PAINT, stop(-1.25, 1.), stop(1.25, 1.), 0.17, 0xe7e2db, 0.24);
                for r in [-1., 0., 1.] {
                    b.rod(Mat::PAINT, stop(r - 0.2, 1.), stop(r + 0.2, 1.), 0.18, 0xaa3029, 0.25);
                }
            }
            let edge = outside * 2.32;
            // The deck carries on to the foot of the screen in place of a railing.
            let beside = |s: &ScreenLine| k as usize == if (i as usize) < s.split { s.branch } else { s.main };
            let walled = |[s, t]: [f64; 2]| {
                // Where the screen of the mains steps in from the branch below, so does its foot.
                let main = k == 1. || k == 2.;
                let [u, v] = [s, t].map(|t| {
                    let inset = screened.iter().filter(|s| main && beside(s)).map(|s| s.inset(d + sign * 5. * t)).fold(0., js::max);
                    (3.5 - inset) * outside
                });
                let x = 2.45 * outside;
                let at = |t: f64, r: f64| *p(r, -0.46).lerp(q(r, -0.46), t);
                b.quad(Mat::CEMENT, at(s, x), at(t, x), at(t, v), at(s, u), 0xa8a398, 1.);
            };
            let railed = |[s, t]: [f64; 2]| {
                let at = |t: f64, h: f64| *p(edge, h).lerp(q(edge, h), t);
                b.quad(Mat::CEMENT, at(s, -0.45), at(t, -0.45), at(t, 0.25), at(s, 0.25), 0x98968b, 1.);
                b.rod(Mat::STEEL, at(s, 0.93), at(t, 0.93), 0.04, 0x707571, 0.);
                b.rod(Mat::STEEL, at(s, 0.24), at(s, 0.93), 0.04, 0x707571, 0.);
            };
            if !screened.iter().any(beside) {
                railed([0., 1.]);
            } else if WEB_LOOK {
                if barriers(&b.course, d, d + 0.1).is_empty() { railed([0., 1.]) } else { walled([0., 1.]) }
            } else {
                // 벽이 칸의 중간에서 시작하거나 끝나면 난간도 거기까지만 놓는다. 구내의 어귀에서 난간이 벽 앞으로 2.7 m 더 나갔다.
                let far = d + sign * 5.;
                let runs = barriers(&b.course, js::min(d, far), js::max(d, far));
                let mut cuts: Vec<f64> = runs.iter().flat_map(|r| [r.a, r.z]).map(|e| (e - d) * sign / 5.).chain([0., 1.]).collect();
                js::sort_by(&mut cuts, |s, t| s - t);
                for part in cuts.windows(2).map(|w| [w[0], w[1]]).filter(|w| w[1] - w[0] > 1e-3) {
                    let mid = d + sign * 2.5 * (part[0] + part[1]);
                    if runs.iter().any(|r| r.a < mid && r.z > mid) { walled(part) } else { railed(part) }
                }
            }
            if !yard && i % bay == 0. {
                let x = pulled(i);
                b.rod(Mat::STEEL, p(edge, -0.4), p(edge, 6.7), 0.118, 0x878885, 0.);
                b.rod(Mat::STEEL, p(edge, 6.5), p(x, 6.5), 0.091, 0x878885, 0.);
                b.rod(Mat::STEEL, p(x, 6.5), p(x, 6.26), 0.058, 0x454341, 0.);
                // 전차선을 잡는 당김쇠.
                b.rod(Mat::STEEL, p(edge, 5.75), p(x, 5.53), 0.03, 0x878885, 0.);
            }
            if i % 6. != 0. {
                continue;
            }
            if yard && k < 2. {
                let road = |k: usize| {
                    let [x, y, z, _] = rows[i as usize][k];
                    v3(x, y, z)
                };
                let (near, far) = if extension { (1, 2) } else { (0, 3) };
                let (u, v) = (road(near), road(far));
                let out = *v.clone().sub(u).normalize();
                let foot = [*u.clone().add_scaled_vector(out, -2.32), *v.clone().add_scaled_vector(out, 2.32)];
                yard_portal(b, foot, &(near..=far).map(road).collect::<Vec<_>>());
            }
            if !stands(junction, k as usize, i as usize) {
                continue;
            }
            if super::props::placing::junction_bent(b, junction, k as usize, i as usize, &|k| stands(junction, k, i as usize)) {
                continue;
            }
            let cap = p(0., -1.85);
            let mut foot = cap.clone();
            foot.y = ground.map_or_else(|| b.course.surface_level(d), |g| g(cap.x, cap.z)) - 1.;
            b.rod(Mat::CEMENT, cap, foot, 0.86, 0x97958e, 0.);
            b.rod(Mat::CEMENT, p(-2.32, -1.9), p(2.32, -1.9), 0.48, 0xada99f, 2.);
            if yard && k < 2. {
                let [x, y, v, _] = rows[i as usize][(if extension { 2. } else { 3. }) as usize];
                b.rod(Mat::CEMENT, p(0., -1.9), v3(x, y - 1.9, v), 0.48, 0xada99f, 2.);
            }
        }
    }
    if let Some(yard) = &junction.yard {
        for Link { i, path } in &yard.links {
            for j in 1..path.len() {
                let d = start + sign * 5. * ((i + j) as f64 - 0.5);
                if d < a || d >= z {
                    continue;
                }
                let mut p = *Vector3::default().from_array(&path[j - 1], 0);
                let mut q = *Vector3::default().from_array(&path[j], 0);
                let normal = *q.clone().sub(p).cross(v3(0., 1., 0.)).normalize();
                for n in js::range(0., if WEB_LOOK { 8. } else { 0. }) {
                    let mut tie = *p.clone().lerp(q, n / 8.);
                    tie.y -= 0.22;
                    b.rod(
                        Mat::SLEEPER,
                        *tie.clone().add_scaled_vector(normal, -1.24),
                        *tie.add_scaled_vector(normal, 1.24),
                        0.07,
                        0x938c81,
                        0.24,
                    );
                }
                // The rails of two pieces meet in the cross section of the row between them.
                let across = |n: usize| {
                    let [[ax, _, az, _], [bx, _, bz, _]] = [rows[n.saturating_sub(1)][1], rows[(n + 1).min(rows.len() - 1)][1]];
                    let right = *v3(az - bz, 0., bx - ax).normalize();
                    if right.dot(normal) < 0. { v3(-right.x, 0., -right.z) } else { right }
                };
                let ends = [across(i + j - 1), across(i + j)];
                if !WEB_LOOK {
                    let [u, v] = [(p, ends[0]), (q, ends[1])].map(|(at, out)| [-0.751, 0.751].map(|r| *at.clone().add_scaled_vector(out, r)));
                    (0..2).for_each(|k| beside::rail(b, u[k], v[k]));
                    beside::sleepers(b, u, v);
                }
                for r in if WEB_LOOK { &[-0.751, 0.751][..] } else { &[] } {
                    let r = *r;
                    let mut u = *p.clone().add_scaled_vector(ends[0], r);
                    let mut v = *q.clone().add_scaled_vector(ends[1], r);
                    u.y -= 0.07;
                    v.y -= 0.07;
                    b.rod(Mat::RAIL_WEB, u, v, 0.07, 0x76543c, 0.055);
                    u.y += 0.06;
                    v.y += 0.06;
                    b.rod(Mat::CHROME, u, v, 0.012, 0xcdc6b9, 0.067);
                }
                p.y += 5.5;
                q.y += 5.5;
                b.rod(Mat::STEEL, p, q, 0.018, 0x70523d, 0.);
            }
        }
    }
}

// Seongsu, north shopping arcade and the opposite open colonnade.
// https://data.si.re.kr/photo/06P01706Dd30000 and /photo/05P02403Dd3000
// South pavement and piers: youtube.com/watch?v=B_aemPKmk_0&t=765s
// Estimated dimensions. One fixed Achasan-ro axis for all four approaches.
// u increases towards Konkuk, v south. Stop short of Seongsui-ro and exit 2.
fn seongsu_street(b: &Batch, ground: &dyn Fn(f64, f64) -> f64) {
    let c = js::cos(0.365);
    let s = js::sin(0.365);
    let point = |u: f64, y: f64, v: f64| v3(6904. + c * u - s * v, y, 2379. + s * u + c * v);
    let block = |mat: Mat, u: f64, y: f64, v: f64, w: f64, h: f64, l: f64, color: u32| {
        let p = point(u, y, v);
        b.block(mat, p.x, y, p.z, w, h, l, color, -0.365);
    };
    let plaza = |u: f64, v: f64| {
        let p = point(u, 0., v);
        ground(p.x, p.z) + 0.22
    };
    let (north, south, soffit) = (plaza(0., -19.), plaza(0., 16.), 24.7 - 4.93);
    let (frame, dark) = (0xb6b3a9, 0x20282c);
    let paving = |a: f64, z: f64, y: f64, v: f64, w: f64| {
        block(Mat::CEMENT, (a + z) / 2., y - 0.39, (v + w) / 2., z - a, 0.74, w - v, 0xb4afa6);
        b.quad(Mat::GRANITE, point(a, y, v), point(a, y, w), point(z, y, w), point(z, y, v), 0xbdbab1, 1.94);
    };
    paving(-40., 40., north, -23.48, -13.27);
    block(Mat::CEMENT, 0., soffit, -14.63, 78., 0.46, 7.52, frame);
    for i in 0..8 {
        let u = 9.6 * (i as f64 - 3.5);
        let y = north;
        // Brick infill and recessed, paired windows between shallow concrete arches.
        block(Mat::BASE, u, (soffit + y) / 2., -15.48, 9.6, soffit - y, 4.64, 0xa65e3d);
        block(Mat::CEMENT, u - 4.8, soffit - 1.52, -17.58, 1.16, 3.1, 0.88, frame);
        for j in -3..3 {
            let arch = |n: i32, h: f64| {
                let n = n as f64;
                point(u + n * 1.42, soffit - h * (0.49 + 0.058 * n * n), -18.01)
            };
            b.quad(Mat::CEMENT, arch(j, 0.), arch(j + 1, 0.), arch(j + 1, 1.), arch(j, 1.), frame, 1.);
        }
        for k in [-1., 1.] {
            let x = u + k * 2.4;
            block(Mat::BASE, x, soffit - 1.68, -17.84, 3.02, 1.12, 0.12, 0xc5b8a2);
            block(Mat::STEEL, x, soffit - 1.68, -17.915, 2.87, 0.99, 0.05, 0x42504f);
            for h in [-0.72, 0., 0.72] {
                block(Mat::BASE, x + h, soffit - 1.68, -17.95, 0.045, 0.99, 0.05, 0xa19c8f);
            }
        }
        if i % 3 == 0 {
            block(Mat::BASE, u + 1.62, soffit - 2.49, -18.03, 0.84, 0.47, 0.42, 0xbab9ad);
        }
        // Bronze fins above the dark shop frames, red fabric with a pale edge.
        block(Mat::BASE, u, y + 2.56, -17.95, 9.6, 5.12, 0.36, dark);
        for j in -5..5 {
            block(Mat::STEEL, u + j as f64 * 0.96, y + 4.18, -18.18, 0.054, 1.86, 0.16, 0x987750);
        }
        let warm = i == 2 || i == 5;
        block(Mat::STEEL, u, y + 1.27, -18.16, 8.3, 2.46, 0.09, if warm { 0xcc945a } else { 0x384043 });
        for j in -4..=4 {
            block(Mat::BASE, u + j as f64 * 1.03, y + 1.27, -18.24, 0.083, 2.54, 0.12, dark);
        }
        if i == 0 {
            continue;
        }
        let sail = |k: f64, h: f64| point(u + 4.18 * k, y + 2.85 - 0.26 * h, -18.08 - 1.2 * h);
        b.quad(Mat::PAINT, sail(-1., 0.), sail(1., 0.), sail(1., 1.), sail(-1., 1.), 0xe5dfcf, 1.);
        block(Mat::PAINT, u, y + 2.5, -19.28, 8.36, 0.2, 0.065, 0xb21f2d);
    }
    block(Mat::CEMENT, 38.4, soffit - 1.52, -17.58, 1.16, 3.1, 0.88, frame);
    // South side remains open to traffic. The existing viaduct supplies the piers.
    paving(-54., 32., south, 12.5, 20.1);
    block(Mat::PAINT, -11., south + 0.012, 16.85, 86., 0.024, 0.31, 0xe1b747);
    let rng = random(21104.);
    for u in [-31., -15., 1., 17., 33., -6., 26.] {
        let brick = u == -6. || u == 26.;
        let (y, v) = if brick { (south, 18.64) } else { (north, -20.95) };
        let tint = if brick { 0x965743 } else { 0xb3ab99 };
        block(Mat::GRANITE, u, y + 0.29, v, 5.78, 0.58, 1.94, tint);
        block(Mat::GRANITE, u, y + 0.59, v, 5.96, 0.09, 2.07, tint);
        block(Mat::BASE, u, y + 0.64, v, 5.53, 0.04, 1.62, 0x5a4b3c);
        if !brick {
            block(Mat::GRANITE, u + 1.76, y + 0.18, v - 1.56, 2.24, 0.36, 1.15, tint);
            block(Mat::BASE, u + 1.76, y + 0.38, v - 1.56, 2.03, 0.04, 1.01, 0x5a4b3c);
        }
        if !b.kit.has(FOLIAGE) {
            continue;
        }
        if !brick && !WEB_LOOK {
            seongsu_beds::grow(b, &point, [u, y + 0.66, v], -0.365);
            continue;
        }
        if !brick {
            for d in [1.2, 2.24] {
                let p = point(u + d, y + 0.4, v - 1.56);
                tree(b, p.x, p.y, p.z, 0.93, &rng, 1.69, true);
            }
        }
        for d in [-2., -1., 0., 1., 2.] {
            let p = point(u + d, y + 0.65, v);
            tree(b, p.x, p.y, p.z, 1.08, &rng, 1.64, true);
        }
        for d in [-1.63, 1.63] {
            let p = point(u + d, y + 0.65, v);
            tree(b, p.x, p.y, p.z, 4.8 + rng.next(), &rng, if brick { 2.5 } else { 4.3 }, false);
        }
    }
}

// Wrap the existing south-side pier. Its offset can change with the road grid.
pub fn seongsu_bands(b: &Batch, d: f64, post: f64) {
    let p = b.coord(d, post, 0.);
    let Some(land) = verge_land(&b.course) else { return };
    let Some(ground) = land.ground.as_ref() else { return };
    if 0.934 * (p.z - 2379.) - 0.357 * (p.x - 6904.) < 8. {
        return;
    }
    let foot = ground(p.x, p.z);
    let y = foot + over_walk(&b.course, p.x, p.z, foot) - p.y + 1.39;
    b.box_(Mat::PAINT, d, post, y, 2.36, 1.92, 1.96, 0xedbe3e);
    for k in [-1., 1.] {
        for side in [true, false] {
            for j in -3..=2 {
                let stripe = |h: f64, top: bool| {
                    let r = if side { 1.18 } else { 0.98 };
                    let x = (if top { 0.96 + h } else { h - 0.96 }).clamp(-r, r);
                    b.coord(d + if side { k * 0.993 } else { x }, post + if side { x } else { k * 1.193 }, y + x - h)
                };
                let h = j as f64 * 0.56;
                b.quad(Mat::PAINT, stripe(h, false), stripe(h, true), stripe(h + 0.24, true), stripe(h + 0.24, false), 0x20282c, 1.);
            }
        }
    }
}
