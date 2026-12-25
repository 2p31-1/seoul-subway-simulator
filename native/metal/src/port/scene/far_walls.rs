//! Walls that stand well away from the tracks, on lines fixed on the map.
//! - Beside Line 1 between Yeongdeungpo and Sindorim, as the shuttle to Gwangmyeong
//!   passes them. The points are those where the tables of Line 1 put them beside its
//!   outer track. They begin 475 m from Yeongdeungpo, where the model of the station ends,
//!   which has walls of its own. On the shared map the shuttle has the scenery of Line 1,
//!   whose tables have them, except where it brings its own.
//! - At the edge of the yard between Sangbong and Mangu, right of a train to Seoul: grey
//!   sheets on pale concrete (xd6NO3G6Lh8 2856-2871 s). The film has them along the street
//!   beside the yard, so they stand 0.8 m before its mapped edge. By that distance they are
//!   about 2.6 m high.
use super::geometry::Batch;
use super::verge::{Barrier, Place, barrier};
use super::wayside::cross_section;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;

struct Row {
    line: &'static str,
    /// Two stations with the wall between them.
    between: [&'static str; 2],
    style: &'static str,
    points: &'static [[f64; 2]],
}
const YEONGDEUNGPO: [&str; 2] = ["영등포", "신도림"];
const ROWS: [Row; 3] = [
    Row {
        line: "K1G",
        between: YEONGDEUNGPO,
        style: "copedWall",
        points: &[
            [-6683.3, 5809.0],
            [-6712.6, 5824.9],
            [-6746.7, 5843.4],
            [-6781.1, 5861.8],
            [-6815.4, 5880.1],
            [-6849.7, 5898.4],
            [-6884.1, 5916.7],
            [-6918.4, 5935.1],
            [-6952.9, 5952.7],
            [-6987.7, 5970.1],
            [-7022.5, 5987.5],
        ],
    },
    Row { line: "K1G", between: YEONGDEUNGPO, style: "bluePale", points: &[[-7022.5, 5987.5], [-7062.0, 6007.3], [-7101.5, 6027.1]] },
    Row {
        line: "Kf",
        between: ["상봉", "망우"],
        style: "yardFence",
        points: &[
            [9742.3, -3609.2],
            [9757.5, -3622.1],
            [9772.1, -3635.1],
            [9787.2, -3648.8],
            [9802.2, -3662.5],
            [9816.4, -3675.5],
            [9833.0, -3689.3],
            [9850.2, -3702.0],
            [9867.8, -3715.0],
            [9885.3, -3725.5],
            [9903.6, -3733.7],
            [9921.7, -3742.0],
        ],
    },
];
/// Reach of the plinth below the rail.
const DEEP: f64 = 1.58;

struct Wall {
    style: &'static str,
    /// Distance along the course and offset, in the order of the course.
    pins: Vec<[f64; 2]>,
}
impl Wall {
    fn ends(&self) -> [f64; 2] {
        [self.pins[0][0], self.pins[self.pins.len() - 1][0]]
    }
    fn x(&self, d: f64) -> f64 {
        let i = self.pins.partition_point(|p| p[0] < d).clamp(1, self.pins.len() - 1);
        let ([a, p], [z, q]) = (self.pins[i - 1], self.pins[i]);
        p + (q - p) * js::max(0., js::min(1., (d - a) / (z - a)))
    }
}
struct Walls(Vec<Wall>);
fn walls(c: &Course) -> &[Wall] {
    let find = |row: &Row| {
        let [p, q] = row.between.map(|name| c.stations.iter().find(|s| s.stop.name == name).map(|s| s.d));
        let mut near = (p? + q?) / 2.;
        let pin = |&[x, z]: &[f64; 2]| {
            let (d, x) = cross_section(c, x, z, near);
            near = d;
            [d, x]
        };
        let mut pins: Vec<[f64; 2]> = row.points.iter().map(pin).collect();
        pins.sort_by(|a, b| a[0].total_cmp(&b[0]));
        Some(Wall { style: row.style, pins })
    };
    // Only the course that builds a section is asked, so on the shared map they come once as well.
    &c.memo.peek(|| Walls(ROWS.iter().filter(|row| *c.line.code == *row.line).filter_map(find).collect())).0
}

pub fn far_walls(b: &Batch, a: f64, z: f64) {
    if !WEB_LOOK {
        build(b, a, z);
    }
}
fn build(b: &Batch, a: f64, z: f64) {
    for wall in walls(&b.course) {
        let [first, last] = wall.ends();
        if first >= z || last <= a {
            continue;
        }
        let side = js::sign(wall.x((first + last) / 2.));
        let run = Barrier { first, last, side, style: wall.style, a: js::max(a, first), z: js::min(z, last) };
        let x = |d: f64| wall.x(d);
        barrier(b, &run, side, &x, Some(Place { x: &x, lift: &|_| 0., deep: DEEP, free: [false; 2] }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::rail_signals::places::rails;
    use crate::seoul::city;
    use crate::seoul::network::{Database, make_departure};
    use std::sync::Arc;

    /// Each wall stands on one side, as long and as far away for both directions, clear
    /// of every train, and is drawn there once.
    #[test]
    fn far_walls_stand_on_the_map() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        // Line, whether on the shared map, number of walls, metres of them all, and the least and
        // greatest offset. The crossover of the shuttle lies elsewhere on the shared map.
        let rows: [(&str, bool, usize, f64, [f64; 2]); 3] = [
            ("K1G", false, 2_usize, 472.0_f64, [11.0_f64, 30.0_f64]),
            ("K1G", true, 2_usize, 472.0_f64, [2.55_f64, 40.0_f64]),
            ("Kf", true, 1_usize, 225.0_f64, [11.0_f64, 34.0_f64]),
        ];
        for (line, shared, count, long, [least, most]) in rows {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = make_departure(&data, line, start, dir, None, None, shared);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let all = walls(&c);
                let sum: f64 = all.iter().map(|w| w.ends()[1] - w.ends()[0]).sum::<f64>();
                println!("{line} shared {shared} {dir}: {} walls, {sum:.0} m", all.len());
                if all.len() != count || (sum - long).abs() > 40.0_f64 {
                    wrong.push(format!("{line} shared {shared} {dir}: {} walls, {sum:.0} m", all.len()));
                }
                for wall in all {
                    let [first, last] = wall.ends();
                    // The model of Yeongdeungpo draws its own walls up to 475 m.
                    let model =
                        c.stations.iter().filter(|s| s.stop.code == "139").map(|s| js::min((first - s.d).abs(), (last - s.d).abs()));
                    if !shared && model.fold(f64::INFINITY, f64::min) < 474.0_f64 {
                        wrong.push(format!("{line} shared {shared} {dir} {}: inside the model of the station", wall.style));
                    }
                    for i in 0_i32..=20_i32 {
                        let d: f64 = first + (last - first) * f64::from(i) / 20.0_f64;
                        let x: f64 = wall.x(d);
                        let near: f64 = rails(&c, d).into_iter().map(|r| (r - x).abs()).fold(f64::INFINITY, f64::min);
                        if near < 2.35_f64 + 0.2_f64 || !(least..most).contains(&x.abs()) || x * wall.x(first) < 0.0_f64 {
                            wrong.push(format!("{line} shared {shared} {dir} {} at {d:.0}: {x:.1}, {near:.1} from a track", wall.style));
                        }
                    }
                    let b = Batch::new(&c, &kit, "");
                    build(&b, first, js::min(last, first + 60.0_f64));
                    if b.finish().draws.is_empty() {
                        wrong.push(format!("{line} shared {shared} {dir} {}: nothing is drawn", wall.style));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
