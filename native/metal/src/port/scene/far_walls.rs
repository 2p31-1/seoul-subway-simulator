//! Walls that stand well away from the tracks, on lines fixed on the map.
//! - Beside Line 1 between Yeongdeungpo and Sindorim, as the shuttle to Gwangmyeong
//!   passes them. The points are those where the tables of Line 1 put them beside its
//!   outer track. They begin 475 m from Yeongdeungpo, where the model of the station ends,
//!   which has walls of its own. On the shared map the shuttle has the scenery of Line 1,
//!   whose tables have them, except where it brings its own.
//! - At the edge of the yard between Sangbong and Mangu, right of a train to Seoul: grey
//!   sheets on pale concrete (xd6NO3G6Lh8 2856-2871 s), and turquoise boards nearer to Mangu
//!   (2850-2856 s). The film has them along the street beside the yard, so they stand 0.8 m
//!   before its mapped edge. Behind the platforms of Mangu the boards were not seen.
//! - South of the Jungang Line between Mangu and the bore to Sinnae, left of a train to Seoul,
//!   seen across its tracks (2751-2790 s). It stands where the trains of that line have it.
//! - East of the two roads of Line 1 that run beside the trains from Gwangun University, right of
//!   a train to Sangbong: ribbed sheets, then some with a green band, then creepers (DRWXtPhUCZU
//!   174-228 s). The tables have them, but beside the own road, where the trains of Line 1 run,
//!   so nothing was drawn. By the gauge in the window at 174 s they stand some 5.5 m from the
//!   outer road, est.
//! - Green net along the west edge of the yard of Chuncheon, seen to the south from the end
//!   of the platform (26915). The tracks before it, at their mapped places, and posts taken
//!   to be 2 m apart both put it some 27 m from the camera, 17.5 m from the road to
//!   Chuncheon, give or take 3 m. It begins where the mapped sidings leave room for it, 190 m
//!   from the station. Its far end is an estimate.
//! - Before the house of Wollong, from its platforms (25042): mint sheets under clear ones, right
//!   behind the outermost of the mapped sidings (OSM 402356437 and 402356442 to 402356444), 3.2 m
//!   from it. The photograph shows some 25 m beside the house. The rest is an estimate.
//! - 오류동 구내의 북쪽. 선로를 덮은 공원의 끝에서 개봉 쪽으로 역에서 약 410 m까지, 가장 바깥 측선 너머의 풀띠
//!   뒤에 흰 벽이 길게 선다(1085). 도로 고가보다 앞에서 끝난다. 측선에서 벽 밑까지는 공원 쪽에서 약 6.5 m, 고가 쪽에서 7~9 m다. 구내의 너비를 자로 삼아 사진에서
//!   잰 추정이고 2~3 m는 틀릴 수 있다. 개봉 쪽 끝도 30 m쯤 틀릴 수 있다. 전철주와 견준 높이는 5~8 m로, 있는 꼴 가운데
//!   가장 가까운 5 m 벽을 쓴다.
use super::far_fence::level;
use super::geometry::Batch;
use super::rail_ground::rail_street;
use super::verge::{Barrier, Place, barrier};
use super::wayside::cross_section;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;

struct Row {
    line: &'static str,
    /// Two stations with the wall between them, or one near by twice.
    between: [&'static str; 2],
    style: &'static str,
    points: &'static [[f64; 2]],
}
const YEONGDEUNGPO: [&str; 2] = ["영등포", "신도림"];
const CHUNCHEON: [&str; 2] = ["춘천", "춘천"];
const NET: &[[f64; 2]] =
    &[[65196.4, -35189.5], [65183.5, -35162.4], [65170.5, -35135.4], [65157.6, -35108.0], [65140.9, -35071.7], [65124.1, -35035.3]];
const MANGU_LINE: [&str; 2] = ["광운대", "상봉"];
const ROWS: [Row; 12] = [
    Row {
        line: "K1",
        between: ["오류동", "오류동"],
        style: "tallWhite",
        points: &[[-11626.4, 7860.1], [-11558.0, 7841.0], [-11479.4, 7817.5], [-11409.9, 7795.0]],
    },
    Row {
        line: "Kc",
        between: ["월롱", "월롱"],
        style: "mintSlots",
        points: &[
            [-16378.2, -25682.7],
            [-16382.5, -25671.5],
            [-16386.9, -25660.3],
            [-16391.5, -25649.2],
            [-16396.1, -25638.1],
            [-16399.9, -25626.7],
            [-16403.6, -25615.3],
            [-16414.7, -25581.0],
            [-16425.7, -25546.7],
            [-16436.7, -25512.5],
            [-16447.7, -25478.2],
            [-16455.1, -25455.3],
            [-16458.4, -25443.8],
            [-16460.9, -25432.0],
            [-16462.8, -25420.0],
            [-16464.9, -25408.1],
            [-16467.2, -25396.2],
            [-16469.9, -25384.5],
            [-16472.9, -25372.9],
            [-16476.3, -25361.3],
            [-16479.8, -25349.9],
            [-16490.9, -25315.6],
            [-16498.4, -25292.8],
            [-16505.4, -25269.8],
            [-16512.3, -25246.9],
            [-16515.2, -25235.2],
            [-16517.6, -25223.4],
            [-16520.1, -25211.6],
            [-16522.9, -25199.9],
        ],
    },
    Row { line: "Kf", between: CHUNCHEON, style: "farFence", points: NET },
    Row { line: "KfG", between: CHUNCHEON, style: "farFence", points: NET },
    Row {
        line: "K1G",
        between: YEONGDEUNGPO,
        style: "copedWall",
        points: &[
            [-6684.4, 5809.6],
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
    Row {
        line: "Kf",
        between: ["상봉", "망우"],
        style: "yardMint",
        points: &[
            [9921.7, -3742.0],
            [9941.4, -3751.0],
            [9966.4, -3763.0],
            [9993.4, -3776.0],
        ],
    },
    Row {
        line: "Kf",
        between: ["망우", "신내"],
        style: "ribWall",
        points: &[
            [10506.3, -3892.4],
            [10540.7, -3908.9],
            [10575.1, -3925.1],
            [10609.3, -3941.6],
            [10643.7, -3958.0],
            [10678.0, -3974.6],
            [10712.3, -3990.8],
            [10747.0, -4006.9],
            [10780.9, -4024.3],
            [10814.6, -4042.6],
            [10846.7, -4063.1],
            [10878.0, -4085.4],
            [10907.6, -4109.6],
            [10935.7, -4135.7],
            [10962.3, -4163.1],
            [10987.3, -4191.9],
        ],
    },
    Row {
        line: "KfG",
        between: MANGU_LINE,
        style: "plank",
        points: &[
            [7913.1, -4883.1],
            [7918.0, -4844.5],
            [7921.0, -4806.2],
            [7922.5, -4766.9],
            [7923.3, -4727.7],
            [7924.1, -4688.9],
            [7924.9, -4649.6],
            [7925.7, -4610.4],
            [7926.4, -4571.2],
            [7927.2, -4532.0],
        ],
    },
    Row {
        line: "KfG",
        between: MANGU_LINE,
        style: "plankGreen",
        points: &[
            [7927.2, -4532.0],
            [7927.8, -4498.5],
            [7928.4, -4465.1],
            [7929.1, -4431.5],
        ],
    },
    Row {
        line: "KfG",
        between: MANGU_LINE,
        style: "ivy",
        points: &[
            [7929.1, -4431.5],
            [7930.2, -4393.8],
            [7931.3, -4356.0],
            [7932.2, -4318.3],
        ],
    },
];
/// Reach of the plinth below the rail.
const DEEP: f64 = 1.58;
/// The plinth goes this far into land that lies lower, and no deeper than this below the rail.
const INTO: f64 = 0.4;
const LOWEST: f64 = 12.;
/// Foot of the wires of the net below its level.
const WIRES: f64 = 0.42;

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

/// Reach of the plinth of a wall between `a` and `z`, down to the lowest land under it.
fn reach(c: &Course, wall: &Wall, a: f64, z: f64) -> f64 {
    let low = |d: f64| rail_street(c, d, wall.x(d), -DEEP + INTO);
    js::min(LOWEST, js::max(DEEP, INTO - js::min_of(js::through(a, z, 8.).chain([z]).map(low))))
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
        // The net stands on the land, the others at the level of the rails.
        let net = wall.style == "farFence";
        let lift = |d: f64| if net { level(&b.course, d, wall.x(d)) + WIRES } else { 0. };
        let deep = if net { DEEP } else { reach(&b.course, wall, run.a, run.z) };
        barrier(b, &run, side, &x, Some(Place { x: &x, lift: &lift, deep, free: [false; 2] }));
    }
}

/// The walls at `d`: to the right of the course, and their lowest and highest point above the rail.
#[cfg(test)]
pub(super) fn feet(c: &Course, d: f64) -> Vec<(f64, [f64; 2])> {
    let here = walls(c).iter().filter(|w| (w.ends()[0]..=w.ends()[1]).contains(&d));
    here.map(|w| {
        let x = w.x(d);
        let top = crate::seoul::noise::SECTIONS.iter().find(|s| s.0 == w.style).unwrap().1.top;
        if w.style == "farFence" {
            let y = level(c, d, x) + WIRES;
            return (x, [y - DEEP, y + top]);
        }
        let [first, last] = w.ends();
        (x, [-reach(c, w, js::max(first, d - 4.), js::min(last, d + 4.)), top])
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Mat, Surfaces};
    use crate::model::Model;
    use crate::scene::pieces::{pieces, points, put};
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::{VergeLand, set_verge_land};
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
        let rows: [(&str, bool, usize, f64, [f64; 2]); 7] = [
            ("K1", false, 1_usize, 226.0_f64, [28.0_f64, 60.0_f64]),
            ("K1", true, 1_usize, 226.0_f64, [28.0_f64, 60.0_f64]),
            ("Kc", true, 1_usize, 504.0_f64, [14.0_f64, 34.0_f64]),
            ("K1G", false, 2_usize, 472.0_f64, [11.0_f64, 30.0_f64]),
            ("K1G", true, 2_usize, 472.0_f64, [2.55_f64, 40.0_f64]),
            ("Kf", true, 4_usize, 1030.0_f64, [11.0_f64, 34.0_f64]),
            ("KfG", false, 4_usize, 735.0_f64, [11.0_f64, 34.0_f64]),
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

    /// The net of Chuncheon is on the left of the trains that come in and on the right of those
    /// that leave, at one place, and its foot is on the land whether that lies high or low.
    #[test]
    fn the_net_at_chuncheon_stands_on_the_land() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kf").stops.len() - 1 };
            let (plan, tracks) = make_departure(&data, "Kf", start, dir, None, None, true);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let net = walls(&c).iter().find(|w| w.style == "farFence").unwrap();
            let [first, last] = net.ends();
            if net.x(first) * dir * c.layout_sign(first) > 0.0_f64 {
                wrong.push(format!("{dir}: {:.1}, on the side of the station house", net.x(first)));
            }
            for [x, z] in NET {
                let (d, off) = cross_section(&c, *x, *z, first);
                if (net.x(d) - off).abs() > 0.3_f64 {
                    wrong.push(format!("{dir} at {d:.0}: {:.1} for {off:.1}", net.x(d)));
                }
            }
            let mid: f64 = (first + last) / 2.0_f64;
            for depth in [-3.0_f64, -1.0_f64, 0.5_f64] {
                let land: f64 = c.frame(mid).y + depth;
                let ground = VergeLand {
                    roof_at: None,
                    street: None,
                    yard: None,
                    ground: Some(Box::new(move |_, _| land)),
                    planting_clear: Box::new(|_, _, _| true),
                    bores: None,
                    under: None,
                    rail_pier_clear: None,
                    water: None,
                    joins: None,
                };
                set_verge_land(&c, ground);
                let b = Batch::new(&c, &kit, "");
                build(&b, mid - 3.0_f64, mid + 3.0_f64);
                let mut wires: [f64; 2] = [f64::INFINITY, f64::NEG_INFINITY];
                let mut deep: f64 = f64::INFINITY;
                let model = b.finish();
                for piece in pieces(&model) {
                    let [low, high] = piece.levels().map(|y| y - land);
                    deep = deep.min(low);
                    if piece.draw.material == Mat::STEEL {
                        wires = [wires[0].min(low), wires[1].max(high)];
                    }
                }
                // The posts stand on the land one by one. The lowest of all would hide one in the air.
                let floats = |model: &Model| -> Vec<f64> {
                    let feet = pieces(model).into_iter().filter(|p| p.origin.is_some()).map(|p| p.levels()[0] - land);
                    feet.filter(|foot| *foot > 0.15_f64).collect()
                };
                let posts: usize = pieces(&model).iter().filter(|p| p.origin.is_some()).count();
                if posts == 0_usize || !floats(&model).is_empty() {
                    wrong.push(format!("{dir} {depth}: {posts} parts of posts, in the air {:.2?}", floats(&model)));
                }
                if floats(&put(&c, &kit, [mid, net.x(mid), depth + 1.0_f64])[0]).is_empty() {
                    wrong.push(format!("{dir} {depth}: a box in the air is not seen"));
                }
                println!("{dir} {depth}: wires {:.2} to {:.2}, foot {deep:.2}", wires[0], wires[1]);
                if wires[0].abs() > 0.15_f64 || (wires[1] - 2.02_f64).abs() > 0.15_f64 || deep > -0.5_f64 {
                    wrong.push(format!("{dir} {depth}: {wires:.2?} {deep:.2}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The walls at the level of the rails go down to the land beside a high bank.
    #[test]
    fn walls_on_the_level_of_the_rails_reach_the_land() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for (line, dir) in [("Kf", 1.0_f64), ("Kf", -1.0_f64), ("K1G", 1.0_f64), ("K1G", -1.0_f64)] {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = make_departure(&data, line, start, dir, None, None, false);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for wall in walls(&c).iter().filter(|w| w.style != "farFence") {
                let [first, last] = wall.ends();
                let mid: f64 = (first + last) / 2.0_f64;
                for depth in [-7.0_f64, -1.0_f64] {
                    let land: f64 = c.frame(mid).y + depth;
                    let ground = VergeLand {
                        roof_at: None,
                        street: None,
                        yard: None,
                        ground: Some(Box::new(move |_, _| land)),
                        planting_clear: Box::new(|_, _, _| true),
                        bores: None,
                        under: None,
                        rail_pier_clear: None,
                        water: None,
                        joins: None,
                    };
                    set_verge_land(&c, ground);
                    let b = Batch::new(&c, &kit, "");
                    build(&b, mid - 3.0_f64, mid + 3.0_f64);
                    let foot = |model: &Model| points(model).iter().map(|p| p.y - land).fold(f64::INFINITY, f64::min);
                    let deep: f64 = foot(&b.finish());
                    // A box or a mesh too deep in the ground would be seen.
                    if put(&c, &kit, [mid, wall.x(mid), depth - 2.0_f64]).iter().any(|m| foot(m) >= -1.5_f64) {
                        wrong.push(format!("{line} {dir} {} {depth}: a thing in the ground is not seen", wall.style));
                    }
                    println!("{line} {dir} {} {depth}: foot {deep:.2} from the land", wall.style);
                    if !(-1.5_f64..0.0_f64).contains(&deep) {
                        wrong.push(format!("{line} {dir} {} {depth}: {deep:.2}", wall.style));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
