//! The plain wire fence beside the track: where it stands, and where not. By itself it keeps 4 m
//! outside the outer track of its line.
//!
//! Between the tracks of two lines there is one fence, in the middle, whichever line the player
//! takes. The line that comes first in `ORDER` measures and draws it. Where the two are far
//! enough apart for a lane between them, each has its own again. That a pair without a
//! photograph has a fence at all is an estimate.
//!
//! In the stretches of `ROWS` photographs show grass or ballast only: 60771 and 60772 east of
//! Cheongnyangni, 3239 and 42307 where Line 1 leaves the Jungang Line at Hoegi, 60758, 60754
//! and 41774 on both sides of Sangbong. Neunggok has a green fence there (25432) and is not in
//! the table. How far each stretch goes is an estimate.
use super::bridges::spans;
use super::geometry::{Batch, P, Sweep};
use super::ground_walls::{clear_of, close_at};
use super::off_road::off_carriageways;
use super::off_tracks::{ROOM, on_siding};
use super::open_bank::unfenced_at;
use super::other_lines::{axis, line_code, lines_beside, nearest_on, other_roads, rise, self_drawn};
use super::props::placing::slope_fence;
use super::rail_ground::{carried, rail_decks};
use super::road_rail::beside_levels;
use super::stations::bubal_arch::open_shoulder;
use super::stations::neighbour::{beside_neighbours, neighbour_roads};
use super::turnout::{Axis, platform_reach};
use super::verge::barriers;
use super::way::{FENCE, FENCE_REACH, interval, off_sidings, outer_axis};
use super::wayside::road_axes;
use crate::course::Course;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use std::sync::Arc;

/// The lines, a station, and metres past it in the order of the stops of these lines.
const ROWS: &[(&[&str], &str, [f64; 2])] = &[
    (&["Kc", "Kf"], "청량리", [0., 520.]),
    (&["K1"], "회기", [-420., 0.]),
    (&["Kc"], "회기", [0., 300.]),
    (&["Kc", "Kf", "KfG"], "상봉", [-260., 200.]),
];
/// A track farther beyond the fence has other land before it.
const ACROSS: f64 = 45.;
/// A track this far above or below lies on a structure of its own.
const LEVEL: f64 = 4.;
const STEP: f64 = 2.;

/// The part of `a` to `z` on one side where no fence stands before the tracks of another line.
pub(super) fn bare(c: &Course, a: f64, z: f64, side: f64) -> Option<[f64; 2]> {
    if WEB_LOOK {
        return None;
    }
    let rows = ROWS.iter().filter(|row| row.0.contains(&&*c.line.code));
    let spans = rows.filter_map(|&(_, name, [from, to])| {
        let d = c.stations.iter().find(|s| s.stop.name == name)?.d;
        let (p, q) = (d + c.dir * from, d + c.dir * to);
        let (p, q) = (js::max(a, js::min(p, q)), js::min(z, js::max(p, q)));
        (q - p > 0.1).then_some([p, q])
    });
    spans.filter_map(|[p, q]| beside(c, p, q, side)).reduce(|u, v| [js::min(u[0], v[0]), js::max(u[1], v[1])])
}
fn beside(c: &Course, a: f64, z: f64, side: f64) -> Option<[f64; 2]> {
    let roads = neighbour_roads(c, a, z);
    let other = |d: f64| {
        let line = outer_axis(c, d, side) + side * FENCE;
        let beyond = |x: f64| (0. ..ACROSS).contains(&((x - line) * side));
        // Off the shared map the land draws the other line as side tracks.
        let mapped = || js::upto(ROOM, ACROSS, 1.5 * ROOM).any(|t| on_siding(c, d, line + side * t));
        roads.iter().any(|r| d >= r.a && d <= r.z && beyond(r.axis(c, d)) && js::abs(r.rise(c, d)) < LEVEL) || !c.line.shared && mapped()
    };
    let n = js::ceil((z - a) / STEP);
    let cell = |i: f64| [a + (z - a) * i / n, a + (z - a) * (i + 1.) / n];
    let open: Vec<[f64; 2]> = js::range(0., n).map(cell).filter(|[u, v]| other((u + v) / 2.)).collect();
    Some([open.first()?[0], open.last()?[1]])
}

/// The first line of a pair measures and draws the fence between the two.
const ORDER: [&str; 14] = ["Kc", "KcS", "Ki", "Kf", "KfG", "K1", "K1S", "K1D", "K1G", "K7", "K4", "Kd", "Ke", "Ka"];
/// Two lines closer than this leave no room for a fence and a train on both sides.
const LEAST: f64 = FENCE + 2.4;
/// Up to this gap the fence stands in the middle.
const MIDDLE: f64 = 10.5;
/// From this gap on both lines have a fence of their own.
const TWO: f64 = 11.5;
/// Farther out the shoulder is too low for the posts.
const OUT: f64 = 4.7;
/// The middle of a post to its outer face.
const HALF: f64 = 0.035;

fn rank(c: &Course) -> Option<usize> {
    ORDER.iter().position(|code| *code == c.line.code)
}
/// The services of Line 1 run on the same tracks.
fn together(c: &Course, o: &Course) -> bool {
    [c, o].iter().all(|c| c.line.code.starts_with("K1")) || c.line.code == o.line.code
}
/// From the outer track to the fence, for the gap to the next line. It never jumps.
fn offset(gap: f64) -> f64 {
    let middle = js::max(LEAST / 2., js::min(OUT, gap / 2.));
    let t = js::max(0., js::min(1., (gap - MIDDLE) / (TWO - MIDDLE)));
    middle + (FENCE - middle) * t
}
/// Whether the line has an open bank of its own at `d`, where it can draw the fence.
fn on_bank(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    let calls = !st.absent && js::abs(d - st.d) < platform_reach(c, st, d - st.d);
    !calls && !c.tunnel(d) && !rail_decks(c).iter().any(|s| d >= s.a && d < s.z) && !spans(c).iter().any(|s| d >= s.a && d < s.b)
}
/// The fences of `verge.rs` that take the place of the plain one.
fn own_run(c: &Course, a: f64, z: f64, side: f64) -> Option<[f64; 2]> {
    let own = c.line.code == "Ke" || !WEB_LOOK && (c.line.code.starts_with("Kf") || c.line.code == "K4");
    let runs = if own { barriers(c, a, z) } else { vec![] };
    let run = runs.into_iter().find(|r| r.side == side && matches!(r.style, "lowFence" | "paleNet" | "fieldWall"));
    run.map(|r| [r.first, r.last])
}

/// Where the fence of one side runs between `a` and `z`.
pub(super) struct Wire<'a> {
    c: &'a Course,
    side: f64,
    x0: Axis<'a>,
    a: f64,
    z: f64,
    /// At every joint of the cells the distance from `x0`, and in every cell whether this line
    /// draws the fence. Empty where no other line runs beside: then it is `FENCE` all along.
    off: Vec<f64>,
    here: Vec<bool>,
}
/// Decides the place of the fence, and which of two lines draws it.
pub(super) fn wire<'a>(c: &'a Course, a: f64, z: f64, side: f64, x0: Axis<'a>) -> Wire<'a> {
    let plain = Wire { c, side, x0, a, z, off: vec![], here: vec![] };
    let (true, Some(own)) = (!WEB_LOOK && c.line.shared && z > a, rank(c)) else { return plain };
    let roads: Vec<(usize, [f64; 2])> = other_roads(c).filter(|(_, [p, q])| *p < z && *q > a).collect();
    if roads.is_empty() {
        return plain;
    }
    // The gap to the next track on this side, if that belongs to another line of `ORDER`.
    let next = |d: f64| {
        let edge = x0(d);
        let gap = |x: f64| (x - edge) * side;
        let there = roads.iter().filter(|(i, [p, q])| (*p..=*q).contains(&d) && js::abs(rise(c, *i, d)) < LEVEL);
        let ahead = there.map(|(i, _)| (*i, gap(axis(c, *i, d)))).filter(|(_, g)| (0.5..ACROSS).contains(g));
        let (i, wide) = ahead.min_by(|p, q| p.1.total_cmp(&q.1))?;
        if road_axes(c, d, false).iter().any(|x| (0.5..wide - 0.5).contains(&gap(*x))) {
            return None;
        }
        let o = lines_beside(c).iter().find(|o| Some(&*o.line.code) == line_code(c, i))?;
        let theirs = rank(o).filter(|_| !together(c, o))?;
        Some((wide, o, theirs))
    };
    let draws = |d: f64| {
        let Some((gap, o, theirs)) = next(d) else { return true };
        if gap < LEAST || gap >= TWO {
            return gap >= TWO;
        }
        let p = c.place(d, x0(d) * c.layout_sign(d), 0.);
        let Some(u) = nearest_on(o, p.x, p.z) else { return true };
        if own > theirs {
            return !on_bank(o, u);
        }
        // The other line may have a fence of another kind there.
        let q = o.frame(u);
        let x = q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * o.layout_sign(u);
        let facing = if x < outer_axis(o, u, -1.) { -1. } else { 1. };
        own_run(o, u - 0.5, u + 0.5, facing).is_none()
    };
    let n = js::ceil((z - a) / STEP - 1e-9);
    let at = |i: f64| a + (z - a) * i / n;
    let off = js::range(0., n + 1.).map(|i| next(at(i)).map_or(FENCE, |(gap, ..)| offset(gap))).collect();
    let here = js::range(0., n).map(|i| draws(at(i + 0.5))).collect();
    Wire { off, here, ..plain }
}
impl Wire<'_> {
    /// From `x0` to the fence.
    pub fn off(&self, d: f64) -> f64 {
        if self.off.is_empty() {
            return FENCE;
        }
        let n = self.here.len();
        let t = js::max(0., js::min(1., (d - self.a) / (self.z - self.a))) * n as f64;
        let i = (t as usize).min(n - 1);
        self.off[i] + (self.off[i + 1] - self.off[i]) * (t - i as f64)
    }
    /// The place of the fence in the course.
    pub fn x(&self, d: f64) -> f64 {
        (self.x0)(d) + self.side * self.off(d)
    }
    /// The parts of `u` to `v` where `keep` says so, asked for every cell with its two ends.
    fn cells(&self, (u, v): (f64, f64), keep: impl Fn(usize, f64, f64) -> bool) -> Vec<(f64, f64)> {
        let n = self.here.len();
        let at = |i: usize| self.a + (self.z - self.a) * i as f64 / n as f64;
        let mut out: Vec<(f64, f64)> = vec![];
        for i in 0..n {
            let (p, q) = (js::max(u, at(i)), js::min(v, at(i + 1)));
            if q - p < 1e-4 || !keep(i, p, q) {
                continue;
            }
            match out.last_mut() {
                Some(last) if p - last.1 < 0.01 => last.1 = q,
                _ => out.push((p, q)),
            }
        }
        out
    }
    /// The parts that this line draws.
    fn drawn(&self, part: (f64, f64)) -> Vec<(f64, f64)> {
        if self.off.is_empty() { vec![part] } else { self.cells(part, |i, _, _| self.here[i]) }
    }
    /// The parts whose posts reach the shoulder. They go down to 1.575 m below the rail.
    fn founded(&self, (u, v): (f64, f64)) -> Vec<(f64, f64)> {
        let foot = |p: f64, q: f64, off: f64| carried(self.c, p, q, self.side, self.x0, off + HALF, FENCE_REACH[0]);
        if self.off.is_empty() {
            return foot(u, v, FENCE);
        }
        self.cells((u, v), |_, p, q| !foot(p, q, js::max(self.off(p), self.off(q))).is_empty())
    }
    /// The pieces that stand, out of those in `left`.
    pub fn pieces(&self, left: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
        let &Wire { c, side, x0, a, z, .. } = self;
        let mid = (a + z) / 2.;
        if unfenced_at(c, mid) || open_shoulder(c, mid) {
            return vec![];
        }
        let other = own_run(c, a, z, side).or_else(|| slope_fence(c, a, z, side));
        let beside = |(u, v): (f64, f64)| other.map_or(vec![(u, v)], |[p, q]| vec![(u, js::min(v, p)), (js::max(u, q), v)]);
        let line = |d: f64| self.x(d);
        let parts = left.into_iter().flat_map(beside).filter(|(u, v)| v > u).flat_map(|(u, v)| beside_levels(c, u, v));
        let parts = parts.flat_map(|part| self.drawn(part)).flat_map(|(u, v)| beside_neighbours(c, u, v, line));
        // A lane beside the bank can come nearer to the track than the fence stands.
        let parts = parts.flat_map(|(u, v)| off_carriageways(c, u, v, line, FENCE_REACH));
        // Nor across a side track of the map, whichever line's road it joins.
        let parts = parts.flat_map(|(u, v)| off_sidings(c, u, v, &line)).flat_map(|part| self.founded(part));
        parts.flat_map(|(u, v)| clear_of(c, u, v, side, x0)).collect()
    }
}
/// Draws the fence. `left` is what a derailed train has left standing between `a` and `z`.
pub(super) fn draw(b: &Batch, a: f64, z: f64, side: f64, x0: Axis, left: Vec<(f64, f64)>) {
    let line = wire(&b.course, a, z, side, x0);
    let b = b.wire.as_deref().unwrap_or(b);
    let shift = |d: f64| x0(d) + side * (line.off(d) - FENCE);
    for (u, v) in line.pieces(left) {
        close_at(b, u, v, side, x0, &|d| line.x(d));
        interval(
            u,
            v,
            3.2,
            &mut |d, _| {
                #[cfg(test)]
                tests::note(b, d, line.x(d));
                // Over the bore at Byeongjeom the posts stand on its roof.
                let p = b.coord(d, line.x(d), 0.);
                let foot = if super::byeongjeom_dive::on_roof(&b.course, p.x, p.z, 0.3) { -0.55 } else { -1.575 };
                b.box_(Mat::STEEL, d, line.x(d), (0.535 + foot) / 2., 0.07, 0.535 - foot, 0.07, 0x767971);
            },
            0.,
        );
        for y in [-0.44, 0.03, 0.48] {
            let x = side * FENCE;
            let rail = [P(x, y - 0.019), P(x, y + 0.019), P(x + 0.032, y + 0.019)];
            b.sweep_with(Mat::STEEL, u, v, &rail, 0x888782, 1., 2., Sweep { shift: Some(&shift), ..Sweep::default() });
        }
    }
}

/// The lines beside this one whose tracks are drawn between `a` and `z` without anything
/// beside them, with the stretches in their own distances. Their fences are drawn along, so
/// that they stand there whichever line the player takes. `along_within` has the others.
pub(super) fn drawn_apart(c: &Course, a: f64, z: f64) -> Vec<(Arc<Course>, [f64; 2])> {
    if WEB_LOOK || !c.line.shared || rank(c).is_none() {
        return vec![];
    }
    let roads: Vec<(usize, [f64; 2])> = other_roads(c).filter(|(_, [p, q])| *p < z && *q > a).collect();
    let mut out = vec![];
    for o in lines_beside(c).iter().filter(|o| rank(o).is_some() && !together(c, o)) {
        let theirs: Vec<_> = roads.iter().filter(|(i, _)| line_code(c, *i) == Some(&*o.line.code)).collect();
        if theirs.is_empty() {
            continue;
        }
        let there = |d: f64| {
            let p = c.frame(d);
            nearest_on(o, p.x, p.z)
        };
        // Both outer tracks have to be there.
        let whole = |d: f64| {
            let Some(u) = there(d).filter(|u| *u >= 0. && *u <= o.length && !o.tunnel(*u)) else { return false };
            let f = c.frame(d);
            [-1., 1.].into_iter().all(|side| {
                let p = o.place(u, outer_axis(o, u, side) * o.layout_sign(u), 0.);
                let x = f.flat((p.z - f.z) * f.dx - (p.x - f.x) * f.dz) * c.layout_sign(d);
                theirs.iter().any(|(i, [p, q])| (*p..=*q).contains(&d) && js::abs(axis(c, *i, d) - x) < 1.5 && !self_drawn(c, *i, d))
            })
        };
        let n = js::ceil((z - a) / STEP - 1e-9);
        let at = |i: f64| a + (z - a) * i / n;
        let mut runs: Vec<[f64; 2]> = vec![];
        for i in js::range(0., n).filter(|i| whole(at(i + 0.5))) {
            match runs.last_mut() {
                Some(last) if at(i) - last[1] < 0.01 => last[1] = at(i + 1.),
                _ => runs.push([at(i), at(i + 1.)]),
            }
        }
        for [p, q] in runs {
            let (Some(u), Some(v)) = (there(p), there(q)) else { continue };
            let (u, v) = (js::max(0., js::min(u, v)), js::min(o.length, js::max(u, v)));
            // On a bend the lengths differ a little.
            if v - u > 0.1 && v - u < 2. * (q - p) + 1. {
                out.push((o.clone(), [u, v]));
            }
        }
    }
    out
}

/// 4호선의 두 선로를 가운데 두고 나란히 나가는 수인분당선의 두 선로와, 둘이 함께 있는 구간.
fn suin_around(c: &Course, a: f64, z: f64) -> Vec<([usize; 2], [f64; 2])> {
    if WEB_LOOK || !c.line.shared || c.line.code != "K4" {
        return vec![];
    }
    let theirs: Vec<_> = other_roads(c).filter(|(i, [p, q])| *p < z && *q > a && line_code(c, *i) == Some("Kd")).collect();
    let mut out = vec![];
    for (i, [p, q]) in &theirs {
        for (j, [u, v]) in &theirs {
            let (from, to) = (js::max(a, js::max(*p, *u)), js::min(z, js::min(*q, *v)));
            let mid = (from + to) / 2.;
            // 오이도 너머에서는 거꾸로 수인분당선이 안쪽이고, 4호선의 노반이 넷을 다 받친다.
            let outside = || axis(c, *i, mid) < outer_axis(c, mid, -1.) - LEAST && axis(c, *j, mid) > outer_axis(c, mid, 1.) + LEAST;
            if to - from > 0.1 && outside() {
                out.push(([*i, *j], [from, to]));
            }
        }
    }
    out
}
/// 4호선의 장면에서 수인분당선의 노반과 난간도 지을 구간. 거리는 그 노선의 것이다. 한대앞의 상록수 쪽에서 역의 네 선로가 끝나면
/// 4호선의 노반은 제 두 선로만큼 좁아지고, 같은 높이로 나란한 수인분당선에는 레일과 자갈만 있어 밑이 비었다. 그 노선의 장면이 짓는
/// 것을 그대로 지으므로 어느 쪽에서 보아도 같은 노반이다.
pub(super) fn bedded_apart(c: &Course, a: f64, z: f64) -> Vec<(Arc<Course>, [f64; 2])> {
    let runs = suin_around(c, a, z);
    let Some(o) = lines_beside(c).iter().find(|o| o.line.code == "Kd").filter(|_| !runs.is_empty()) else { return vec![] };
    let there = |d: f64| {
        let p = c.frame(d);
        nearest_on(o, p.x, p.z)
    };
    let spans = runs.into_iter().filter_map(|(_, [p, q])| {
        let (u, v) = (there(p)?, there(q)?);
        let (u, v) = (js::max(0., js::min(u, v)), js::min(o.length, js::max(u, v)));
        // 굽은 데서는 두 노선의 거리가 조금 다르다.
        (v - u > 0.1 && v - u < 2. * (q - p) + 1.).then(|| (o.clone(), [u, v]))
    });
    spans.collect()
}
/// 그 노반의 윗면이 `x`에 있으면 이 열차의 레일에서 잰 높이. 4호선 둑의 풀과 나무가 그 밑에서 뚫고 올라오지 않게 한다.
pub(super) fn suin_floor(c: &Course, d: f64, x: f64) -> Option<f64> {
    /// 두 선로 사이에 깔린 자갈(`way::gap_floor`).
    const TOP: f64 = -0.39;
    let reference = c.track.lane.is_none();
    suin_around(c, d - 0.1, d + 0.1).into_iter().filter(|_| reference).find_map(|([i, j], _)| {
        let inside = x > axis(c, i, d) && x < axis(c, j, d);
        inside.then(|| js::max(rise(c, i, d), rise(c, j, d)) + TOP)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::model::{Model, Shape};
    use crate::scene::clearance::Clearance;
    use crate::scene::seoul_facades::load_seoul_trees;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::way::{gap_at, track_beside};
    use crate::seoul::city;
    use crate::seoul::map::on;
    use crate::seoul::network::{Database, make_departure};
    use std::cell::RefCell;
    use std::collections::BTreeSet;

    /// Every row finds the other line on one side, in both directions, and the fence between
    /// the two is gone there. On the way from Neunggok to Daegok it stays.
    #[test]
    fn no_fence_stands_between_two_lines_where_none_was_seen() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let maps = LandData::load().unwrap();
        let mut wrong = vec![];
        for dir in [1., -1.] {
            let course = |line: &str| {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = make_departure(&data, line, start, dir, None, None, on(line));
                Arc::new(Course::new(&plan.line, dir, &tracks))
            };
            for (lines, name, [from, to]) in ROWS {
                for line in lines.iter() {
                    let c = course(line);
                    // Without the land no side track is known.
                    let land = (!c.line.shared).then(|| SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c))));
                    land.iter().for_each(|land| land.attach_verges());
                    let st = c.stations.iter().find(|s| s.stop.name == *name).map(|s| s.d);
                    let Some(st) = st else { continue };
                    let ends = [st + dir * from, st + dir * to];
                    let (first, last) = (js::max(0., js::min(ends[0], ends[1])), js::min(c.length, js::max(ends[0], ends[1])));
                    let mut open = 0.;
                    for a in js::upto(js::floor(first / 60.) * 60., last, 60.) {
                        for side in [-1., 1.] {
                            let Some([p, q]) = bare(&c, a, js::min(c.length, a + 60.), side) else { continue };
                            open += q - p;
                            let x0 = |d: f64| outer_axis(&c, d, side);
                            let end = js::min(c.length, a + 60.);
                            for (u, v) in wire(&c, a, end, side, &x0).pieces(vec![(a, end)]) {
                                if u < q - 0.01 && v > p + 0.01 {
                                    wrong.push(format!("{line} {dir:+} {name}: a fence from {u:.0} to {v:.0} m"));
                                }
                            }
                        }
                    }
                    println!("{line} {dir:+} {name}: {open:.0} m without a fence");
                    if open < 20. {
                        wrong.push(format!("{line} {dir:+} {name}: the other line is not found"));
                    }
                }
            }
            let c = course("Kc");
            let st = c.stations.iter().find(|s| s.stop.name == "능곡").unwrap().d;
            assert!([-1., 1.].iter().all(|side| bare(&c, st - 300., st + 300., *side).is_none()), "Neunggok keeps its fence");
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    thread_local! {
        /// Posts of the plain fence that were drawn: the line, the point of the map, and the level
        /// of the rails they stand beside.
        static POSTS: RefCell<Vec<Post>> = const { RefCell::new(vec![]) };
    }
    type Post = (String, [f64; 2], f64);
    pub(super) fn note(b: &Batch, d: f64, x: f64) {
        let p = b.course.place(d, x * b.course.layout_sign(d), 0.);
        let up = js::abs(x - gap_at(&b.course, d)) < js::abs(x);
        let level = b.course.frame(d).y + if up { b.course.beside(d) } else { 0. };
        POSTS.with_borrow_mut(|posts| posts.push((b.course.line.code.to_string(), [p.x, p.z], level)));
    }
    /// The middles of all steel boxes as high as a post of the fence.
    fn boxes(model: &Model) -> Vec<[f64; 2]> {
        let mut out = vec![];
        for draw in model.draws.iter().filter(|d| d.material == Mat::STEEL) {
            let Shape::Standard(shape) = &draw.shape else { continue };
            for i in &draw.instances {
                let turned = shape.vertices.iter().map(|v| *v.p().apply_matrix4(i.matrix()));
                let points: Vec<[f64; 3]> = turned.map(|p| [p.x, p.y, p.z]).collect();
                let ends = |k: usize| {
                    let all = || points.iter().map(|p| p[k]);
                    [all().fold(f64::INFINITY, js::min), all().fold(f64::NEG_INFINITY, js::max)]
                };
                let [[a, b], [low, high], [u, v]] = [0, 1, 2].map(ends);
                if js::abs(high - low - 2.11) < 0.02 && js::hypot(&[b - a, v - u]) < 0.2 {
                    out.push([(a + b) / 2., (u + v) / 2.]);
                }
            }
        }
        out
    }
    fn apart([a, b]: [f64; 2], [u, v]: [f64; 2]) -> f64 {
        js::hypot(&[a - u, b - v])
    }
    /// What the scene of one line has where the tracks of the other run beside.
    struct Scene {
        c: Arc<Course>,
        /// The numbers of the sections of 60 m that were built.
        built: BTreeSet<i64>,
        posts: Vec<Post>,
    }
    impl Scene {
        fn new(data: &Arc<Database>, maps: &Arc<LandData>, kit: &Arc<Surfaces>, [line, mate]: [&str; 2]) -> Self {
            // Pairs of which a line does not run on the shared map yet are asked there as well.
            let (plan, tracks) = make_departure(data, line, 0, 1., None, None, true);
            let c = Arc::new(Course::new(&plan.line, 1., &tracks));
            let land = SeoulLand::new(&c, maps, &Arc::new(Clearance::new(&c)));
            land.attach_verges();
            let (mut built, mut posts) = (BTreeSet::new(), vec![]);
            POSTS.take();
            for a in js::through(0., c.length - 60., 60.) {
                if !js::through(a, a + 60., 10.).any(|d| !c.tunnel(d) && beside_line(&c, d, mate)) {
                    continue;
                }
                let model = track_beside(&c, kit, a, a + 60., None).model;
                let boxes = boxes(&model);
                for (code, p, level) in POSTS.take() {
                    assert!(boxes.iter().any(|q| apart(p, *q) < 0.05), "{line}: no box for the post at {p:?}");
                    if code == line || code == mate {
                        posts.push((code, p, level));
                    }
                }
                built.insert((a / 60.).floor() as i64);
            }
            Self { c, built, posts }
        }
        /// Whether the scene has the section around a point, with the tracks of `line`.
        fn shows(&self, line: &str, [x, z]: [f64; 2]) -> bool {
            let Some(d) = nearest_on(&self.c, x, z) else { return false };
            let whole = [-8., 0., 8.].iter().all(|t| self.built.contains(&(((d + t) / 60.).floor() as i64)));
            whole && (self.c.line.code == line || [-8., 8.].iter().all(|t| beside_line(&self.c, d + t, line)))
        }
        /// The nearest track to a point, of all whose rails lie near `level`. South of Gangmae the
        /// down road of the Jungang Line passes 7 m over the fence of the line from Seoul Station.
        fn nearest_track(&self, [x, z]: [f64; 2], level: f64) -> f64 {
            let c = &*self.c;
            let Some(d) = nearest_on(c, x, z) else { return f64::INFINITY };
            let f = c.frame(d);
            let x = f.flat((z - f.z) * f.dx - (x - f.x) * f.dz) * c.layout_sign(d);
            let others = other_roads(c).filter(|(_, [p, q])| (*p..=*q).contains(&d)).map(|(i, _)| (axis(c, i, d), rise(c, i, d)));
            let own = road_axes(c, d, false).into_iter().map(|r| (r, if js::abs(r - gap_at(c, d)) < js::abs(r) { c.beside(d) } else { 0. }));
            let near = others.chain(own).filter(|(_, up)| js::abs(f.y + up - level) < LEVEL);
            near.map(|(r, _)| js::abs(r - x)).fold(f64::INFINITY, js::min)
        }
    }
    /// Whether tracks of `line` are drawn at `d`, up to `ACROSS` from this one.
    fn beside_line(c: &Course, d: f64, line: &str) -> bool {
        other_roads(c).any(|(i, [p, q])| line_code(c, i) == Some(line) && (p..=q).contains(&d) && js::abs(axis(c, i, d)) < ACROSS)
    }
    /// Builds the ground of a pair from both lines. The fences of the two stand at the same
    /// places in both scenes, no two of them run beside each other within 2.5 m, and a train on
    /// any track passes.
    fn pair(first: &str, second: &str) {
        if WEB_LOOK {
            println!("not in the look of the web");
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (maps, kit) = (LandData::load().unwrap(), Surfaces::open());
        // The app has the trees before any section of the track.
        load_seoul_trees(&kit);
        let scenes = [[first, second], [second, first]].map(|lines| Scene::new(&data, &maps, &kit, lines));
        let mut wrong: Vec<String> = vec![];
        let mut asked = 0_usize;
        for (one, other) in [(&scenes[0], &scenes[1]), (&scenes[1], &scenes[0])] {
            let ridden = &*one.c.line.code;
            let place = |p: [f64; 2]| {
                let d = nearest_on(&one.c, p[0], p[1]).unwrap_or(0.);
                let st = one.c.nearest(d);
                format!("{ridden} {:+.0} m from {}", d - st.d, st.stop.name)
            };
            println!("{ridden}: {} sections, {} posts", one.built.len(), one.posts.len());
            for (i, (code, p, level)) in one.posts.iter().enumerate() {
                if other.shows(code, *p) {
                    asked += 1;
                    let off = other.posts.iter().filter(|q| q.0 == *code).map(|q| apart(*p, q.1)).fold(f64::INFINITY, js::min);
                    // The scenes cut the line at other places, so that the last post before an
                    // opening may be there in one of them only.
                    let last = one.posts.iter().filter(|q| q.0 == *code && apart(*p, q.1) < 3.4).count() < 3;
                    if off > 0.2 && !(last && off < 3.4) {
                        wrong.push(format!("{}: a post of {code} is {off:.1} m off in the other scene", place(*p)));
                    }
                }
                if let Some(q) = one.posts[i + 1..].iter().find(|q| q.0 != *code && apart(*p, q.1) < 2.5) {
                    wrong.push(format!("{}: fences of {code} and {} {:.1} m apart", place(*p), q.0, apart(*p, q.1)));
                }
                let room = one.nearest_track(*p, *level);
                if room < 2.35 {
                    wrong.push(format!("{}: a post of {code} {room:.2} m from a track", place(*p)));
                }
            }
        }
        println!("{first} and {second}: {asked} posts asked in the other scene, {} faults", wrong.len());
        assert!(asked > 0, "no post of the pair was compared");
        assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(60)]);
    }
    #[test]
    fn one_fence_between_the_jungang_line_and_the_line_from_seoul_station() {
        pair("Kc", "KcS");
    }
    #[test]
    fn one_fence_between_the_jungang_and_gyeongchun_lines() {
        pair("Kc", "Kf");
    }
    #[test]
    fn one_fence_between_the_jungang_and_seohae_lines() {
        pair("Kc", "Ki");
    }
    #[test]
    fn one_fence_between_the_jungang_line_and_the_line_from_gwangundae() {
        pair("Kc", "KfG");
    }
    #[test]
    fn one_fence_between_the_seohae_line_and_the_line_from_seoul_station() {
        pair("KcS", "Ki");
    }
    #[test]
    fn one_fence_between_the_airport_and_incheon_lines() {
        pair("Ke", "Ka");
    }
    // Below, one line of the pair or both do not run on the shared map yet.
    #[test]
    fn one_fence_between_the_jungang_and_suin_bundang_lines() {
        pair("Kc", "Kd");
    }
    #[test]
    fn one_fence_between_the_jungang_line_and_line_1() {
        pair("Kc", "K1");
    }
    #[test]
    fn one_fence_between_line_1_and_the_gyeongchun_line() {
        pair("Kf", "K1");
    }
    #[test]
    fn one_fence_between_lines_1_and_4() {
        pair("K1S", "K4");
    }
    #[test]
    fn one_fence_between_line_4_and_the_suin_bundang_line() {
        pair("K4", "Kd");
    }
    #[test]
    fn one_fence_between_lines_1_and_7() {
        pair("K1", "K7");
    }
}
