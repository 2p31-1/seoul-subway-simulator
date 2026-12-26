//! Ends of the line that photographs show as a heap of ballast under a
//! striped bar. `yard` has the model. Other termini keep what they have:
//! their ends were not seen.
use super::super::board_kr::{END, end_board};
use super::yard::heap_stop;
use super::*;
use crate::js::PI;
use crate::material::Mat;
use crate::scene::buffer_stop_model::finish;
#[cfg(test)]
use crate::scene::buffer_stop_model::stop;
use crate::scene::geometry::{P, Sweep, WHITE};

/// Ends of the two tracks 0.57 km past Yeoju and the way back along each,
/// from the line ends in OSM. A photograph from the platform (19802) shows
/// two heaps side by side there. Their bars, 2.7 m wide, are 4.2 m apart in
/// it and the mapped tracks 4.35 m. Above either bar is a board with four
/// black wedges on a post of its own.
const YEOJU: [[f64; 4]; 2] = [[58069.3, 31509.4, -0.988, -0.155], [58070.6, 31505.2, -0.988, -0.154]];
/// 서울역(지상) 1번과 2번 승강장 쪽에서 북쪽으로 끝나는 선로 여섯(OSM의 선로 끝과 되돌아가는 방향). 그 서쪽의
/// 선로들은 북쪽으로 이어진다. 끝의 실제 꼴은 보지 못했다. 다른 끝에서 본 자갈 무더기로 추정한다.
const SEOUL: [[f64; 4]; 6] = [
    [-580.4, 1334.2, 0.0032, 1.], [-576.5, 1333.7, 0.0065, 1.], [-573., 1333.9, 0.0124, 0.9999],
    [-562.6, 1331.6, 0.01, 0.9999], [-558.8, 1331.5, 0.0138, 0.9999], [-554.6, 1330.2, 0.0187, 0.9998],
];
/// How far the rails run on under the stones, est. As at Incheon, where they
/// are drawn 2.26 m past the face.
const UNDER: f64 = 2.3;

/// The heaps in one 250 m cell of the map. `level` is the rail level of the
/// drawn side track; where none is drawn there is no heap.
pub(crate) fn track_ends(b: &Batch, (i, j): (i32, i32), level: impl Fn(f64, f64) -> Option<f64>) {
    for [x, z, u, v] in YEOJU.into_iter().chain(SEOUL) {
        let (x, z) = (x + u * UNDER, z + v * UNDER);
        if ((x / 250.).floor() as i32, (z / 250.).floor() as i32) != (i, j) {
            continue;
        }
        let Some(rail) = level(x, z) else { continue };
        let (p, yaw) = (v3(x, rail, z), js::atan2(u, v));
        heap_stop(b, p, yaw);
        end_board(b, v3(x - u * BOARD, rail, z - v * BOARD), yaw, p);
    }
}

/// From the toe of the heap to the post of the board, in front of the bar.
const BOARD: f64 = 1.7;
/// Middle of the board above the rail.
const HIGH: f64 = END;

/// The end of a road at Incheon on line 1: stones over the rails, a striped
/// bar and the board with four black wedges on a post of its own. No frame
/// and no pads were seen on any of the roads (geophotos ko28247, indoor
/// 84522f15 and 3d36252f). `d` is where the stones begin.
pub(crate) fn incheon_stop(b: &Batch, d: f64, x: f64, dir: f64) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return stop(b, d, x, dir);
    }
    let turn = if dir < 0. { PI } else { 0. };
    heap_stop(b, b.coord(d, x, 0.), b.frame(d).yaw + turn);
    let at = |a: f64| d + dir * a;
    // The foot stands in the stones, whose crest is 0.35 m above the rail.
    b.pole(Mat::STEEL, at(BOARD), x, HIGH / 2. + 0.05, 0.025, HIGH - 0.1, 0x3a3e3d);
    b.box_(Mat::BASE, at(BOARD - 0.045), x, HIGH, 0.42, 0.42, 0.03, 0x3a3e3d);
    b.face(finish(b, false), at(BOARD - 0.065), x, HIGH, 0.4, 0.4, turn, WHITE, 0.);
}

/// How far the flat stones reach before the heap on the left one of the two roads side by
/// side at Incheon. In geophoto ko28247 its rails go under some 9 m before the bar, by the
/// gauge of the rails and the pitch of the sleepers, 0.6 m. The bar of the heap stands 2 m
/// behind its toe. On the right road they go under 3 m before it, which the heap alone shows.
const LAP: f64 = 7.;
/// Top of these stones above the rail, est.
const OVER: f64 = 0.03;

/// The flat stones over the rails before the heap of `incheon_stop`.
pub(crate) fn stones_before(b: &Batch, d: f64, x: f64, dir: f64) {
    let toe = d - dir * LAP;
    // Under the slope of the heap, which reaches the rail head 0.5 m behind its toe.
    let end = d + dir * 0.7;
    let bed = [P(-1.75, -0.5), P(-1.3, OVER), P(1.3, OVER), P(1.75, -0.5)];
    // They rise out of the sleepers.
    let height = |q: f64, _: f64, y: f64| y - 0.3 * js::max(0., 1. - js::abs(q - toe) / 0.7);
    let axis = |_: f64| x;
    let line = Sweep { shift: Some(&axis), height: Some(&height), ..Sweep::default() };
    b.sweep_with(Mat::STONE, js::min(toe, end), js::max(toe, end), &bed, 0xafa99c, 1.7, 0.7, line);
}

#[cfg(test)]
mod tests {
    use super::super::super::yard_kr::{HEAP, Yard, mesh};
    use super::*;
    use crate::course::Course;
    use crate::scene::buffer_stop::buffer_stop;
    use crate::scene::clearance::Clearance;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::{Arc, LazyLock};

    /// No part comes nearer to another track, as in `yard`.
    const GAUGE: f64 = 2.35;
    static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&city::read("data/seoul.json").unwrap()).unwrap());

    fn course(line: &str, dir: f64) -> Arc<Course> {
        let (plan, tracks) = departure(&DATA, line, 0, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    }
    fn cell(x: f64, z: f64) -> (i32, i32) {
        ((x / 250.).floor() as i32, (z / 250.).floor() as i32)
    }
    /// Places of the things that `draw` builds, without repeats.
    fn places(b: Batch) -> Vec<Vector3> {
        let mut out: Vec<Vector3> = vec![];
        for draw in b.finish().draws {
            let Some(p) = draw.range.as_ref().map(|r| r.center) else { continue };
            if !out.iter().any(|q| js::hypot(&[p.x - q.x, p.z - q.z]) < 0.01) {
                out.push(p);
            }
        }
        out
    }

    /// The rails end inside the stones, and the heap only lies behind its toe.
    #[test]
    fn the_heap_covers_the_ends_of_the_rails() {
        for lod in [Lod::Near, Lod::Mid] {
            let [low, high] = mesh(Yard::BallastStop, lod).bounds();
            assert!(high[2] <= 1e-6 && -low[2] > UNDER + 0.5, "{lod:?} {low:?} {high:?}");
            assert!(-low[2] > BOARD + 0.3);
        }
    }
    /// 4.35 m between the roads at Yeoju and 4.32 m between two at Incheon.
    #[test]
    fn each_heap_leaves_the_other_road_free() {
        let [[x, z, u, v], [p, q, ..]] = YEOJU;
        let apart = js::abs((p - x) * v - (q - z) * u);
        assert!(js::abs(apart - 4.35) < 0.05, "{apart}");
        assert!(js::min(apart, 4.32) - HEAP >= GAUGE);
        for [_, _, u, v] in YEOJU {
            assert!(js::abs(js::hypot(&[u, v]) - 1.) < 1e-3);
        }
    }
    /// Both trains stop at one place, and both heaps lie on drawn rails more
    /// than half a kilometre further on.
    #[test]
    fn yeoju_ends_in_two_heaps_far_from_the_trains() {
        let maps = LandData::load().unwrap();
        for dir in [1., -1.] {
            let c = course("Kh", dir);
            let st = c.stations.iter().find(|s| s.stop.code == "K420").unwrap();
            let stop = c.frame(st.d);
            let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
            let (i, j) = cell(YEOJU[0][0], YEOJU[0][1]);
            let mut all = vec![];
            for cell in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))) {
                let b = Batch::new(&c, &crate::material::Surfaces::open(), "Track ends");
                track_ends(&b, cell, |x, z| land.siding_level(x, z));
                all.extend(places(b));
            }
            assert_eq!(all.len(), 2, "{dir}");
            for p in all {
                let (dx, dz) = (p.x - stop.x, p.z - stop.z);
                let along = (dx * stop.dx + dz * stop.dz) * dir;
                println!("{dir} {along:.1} m past the stop, rail {:.2}, at the stop {:.2}", p.y, stop.y);
                assert!((555. ..575.).contains(&along), "{along}");
                assert!(along - c.half_train > 500.);
                // Clear of the road that the train itself uses, as far as it is drawn.
                let last = c.frame(st.d + dir * 497.);
                assert!(js::hypot(&[p.x - last.x, p.z - last.z]) > 50.);
            }
        }
    }
    #[test]
    fn nothing_lies_where_no_track_is_drawn() {
        let c = course("Kh", 1.);
        let b = Batch::new(&c, &crate::material::Surfaces::open(), "Track ends");
        let here = cell(YEOJU[0][0], YEOJU[0][1]);
        track_ends(&b, here, |_, _| None);
        track_ends(&b, (here.0 + 1, here.1), |_, _| Some(50.));
        assert!(b.finish().draws.is_empty());
    }
    /// The train stops short of the stones, and they begin where it would hit.
    #[test]
    fn incheon_ends_in_stones_ahead_of_the_train() {
        let c = course("K1", 1.);
        let st = c.stations.last().unwrap();
        assert_eq!(st.stop.code, "161");
        let hit = buffer_stop(&c).unwrap();
        let face = hit + c.half_train;
        assert!(hit - st.d > 15., "{}", hit - st.d);
        let b = Batch::new(&c, &crate::material::Surfaces::open(), "Track ends");
        let want = b.coord(face, 0., 0.);
        incheon_stop(&b, face, 0., 1.);
        let (again, f) = (Batch::new(&c, &b.kit, "Track ends"), c.frame(face));
        incheon_stop(&again, face, 0., 1.);
        crate::scene::props::shine::dull("buffer board", &again.finish().draws, &b.kit, Some([f.dx, f.dz]));
        let [p] = places(b)[..] else { panic!("one heap") };
        assert!(js::hypot(&[p.x - want.x, p.y - want.y, p.z - want.z]) < 1e-6);
    }
    /// The flat stones cover the rails, reach under the heap and end well before the train.
    #[test]
    fn stones_cover_the_rails_before_the_heap() {
        let c = course("K1", 1.);
        let st = c.stations.last().unwrap();
        let face: f64 = buffer_stop(&c).unwrap() + c.half_train;
        let b = Batch::new(&c, &crate::material::Surfaces::open(), "Track ends");
        stones_before(&b, face, 0., 1.);
        let f = c.frame(face);
        let (mut near, mut far, mut top): (f64, f64, f64) = (f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for draw in b.finish().draws {
            let crate::model::Shape::Standard(g) = &draw.shape else { continue };
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                let along: f64 = (x - f.x) * f.dx + (z - f.z) * f.dz;
                (near, far, top) = (near.min(along), far.max(along), top.max(y - f.y));
            }
        }
        println!("{near:.2} to {far:.2} m, {top:.3} m over the rail");
        assert!((-9.0_f64..-5.0_f64).contains(&near) && far > 0.5_f64, "{near} {far}");
        assert!((0.0_f64..0.1_f64).contains(&top), "{top}");
        assert!(face + near > st.d + c.half_train + 5.0_f64);
    }
    /// From either direction the stones lie behind the toe, away from the train.
    #[test]
    fn the_heap_looks_at_the_train() {
        let c = course("K1", 1.);
        let d = c.stations.last().unwrap().d;
        let p = c.frame(d);
        for (dir, turn) in [(1., 0.), (-1., PI)] {
            // The heap extends to -Z of its own frame.
            let yaw = p.yaw + turn;
            let back = [-js::sin(yaw), -js::cos(yaw)];
            assert!((back[0] * p.dx + back[1] * p.dz) * dir > 0.999);
        }
        for [.., u, v] in YEOJU {
            let yaw = js::atan2(u, v);
            assert!(js::sin(yaw) * u + js::cos(yaw) * v > 0.999);
        }
    }
}
