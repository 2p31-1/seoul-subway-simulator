//! The green net beside Jeongok, which stands on the land beside the bank instead of
//! on its shoulder. Photos 28713 and 28714 show it beyond the scrub on the slope, on the
//! track side of the street north of the station.
use super::rail_ground::rail_street;
use super::wayside::cross_section;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;

/// The slope of `suburban_bank` under it where the land lies deeper.
const SLOPE: f64 = -4.4;
/// Where the land rises beside the track. As for the scrub of `bank_scrub.rs`.
const RISE: f64 = 2.5;

/// Foot of the fence at `x`, above the rail.
pub(super) fn level(c: &Course, d: f64, x: f64) -> f64 {
    let land = c.surface_level(d) - c.frame(d).y;
    js::min(RISE, js::max(SLOPE, rail_street(c, d, x, land)))
}

/// Half a metre before the edge of the lane north of the station, which comes nearer to the
/// track than the net stands. The middle of the lane is on the map, its width is an estimate.
const LANE: [[f64; 2]; 14] = [
    [8224.6, -51100.5],
    [8227.9, -51093.2],
    [8231.3, -51085.9],
    [8234.7, -51078.7],
    [8238.1, -51071.4],
    [8241.5, -51064.2],
    [8244.7, -51056.9],
    [8248.2, -51049.2],
    [8251.5, -51041.9],
    [8254.9, -51034.6],
    [8259.0, -51027.6],
    [8263.0, -51020.6],
    [8266.8, -51013.9],
    [8270.9, -51006.9],
];
struct Lane(Vec<[f64; 2]>);
fn lane(c: &Course) -> Lane {
    let near = c.stations.iter().find(|s| s.stop.code == "100-2").filter(|_| !WEB_LOOK && c.line.code.starts_with("K1"));
    let Some(mut near) = near.map(|s| s.d) else { return Lane(vec![]) };
    let mut pins = vec![];
    for [x, z] in LANE.iter().rev() {
        let (d, x) = cross_section(c, *x, *z, near);
        near = d;
        pins.push([d, x]);
    }
    pins.sort_by(|a, b| a[0].total_cmp(&b[0]));
    Lane(pins)
}
/// The place of the net, which would stand at `x`, where the lane leaves it no room.
pub(super) fn before_lane(c: &Course, d: f64, x: f64) -> f64 {
    let pins = &c.memo.peek(|| lane(c)).0;
    let (Some(first), Some(last)) = (pins.first(), pins.last()) else { return x };
    if d < first[0] || d > last[0] || x * first[1] < 0. {
        return x;
    }
    let i = pins.partition_point(|p| p[0] < d).clamp(1, pins.len() - 1);
    let ([a, p], [z, q]) = (pins[i - 1], pins[i]);
    let edge = p + (q - p) * (d - a) / (z - a);
    if js::abs(x) > js::abs(edge) { edge } else { x }
}

#[cfg(test)]
mod tests {
    use crate::course::Course;
    use crate::js;
    use crate::material::{Mat, Surfaces};
    use crate::model::Model;
    use crate::scene::geometry::Batch;
    use crate::scene::pieces::{pieces, put};
    use crate::scene::verge::{Barrier, VergeLand, barrier, barriers, nearest_face, set_verge_land};
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// It stands as far from the track as the photographs show, and its foot goes into the
    /// ground, whether that lies high or low.
    #[test]
    fn the_net_stands_on_the_land_beside_the_bank() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "K1", 0, 1.0_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1.0_f64, &tracks));
        let (kit, yards) = (Surfaces::open(), crate::seoul::pack::yards());
        let mut wrong: Vec<String> = vec![];
        let at: f64 = c.stations.iter().find(|s| s.stop.name == "전곡").unwrap().d;
        for d in [at - 130.0_f64, at + 130.0_f64] {
            for side in [-1.0_f64, 1.0_f64] {
                let (a, z): (f64, f64) = (d - 3.0_f64, d + 3.0_f64);
                let run = Barrier { first: a, last: z, side, style: "farFence", a, z };
                let x: f64 = nearest_face(&c, &run, side, d);
                // South of the station it stands beyond the yard of the map, on one side only. The
                // line of that one is no place for the other side, where the app must have no net.
                let foot = crate::scene::beyond_sidings::foot(&c, "farFence", d);
                let there: bool = barriers(&c, a, z).iter().any(|r| r.style == "farFence" && r.side == side);
                if foot.is_some_and(|foot| there != (foot * side > 0.0_f64)) {
                    wrong.push(format!("{d:.0} {side}: the net of the app is {there}, its foot at {foot:.1?}"));
                }
                let off: Option<f64> = if let Some(foot) = foot {
                    let p = c.place(d, x * c.layout_sign(d), 0.0_f64);
                    let to = |&[a, b, u, v]: &[f64; 4]| {
                        let (dx, dz) = (u - a, v - b);
                        let t: f64 = (((p.x - a) * dx + (p.z - b) * dz) / js::max(dx * dx + dz * dz, 1e-9_f64)).clamp(0.0_f64, 1.0_f64);
                        js::hypot(&[p.x - a - dx * t, p.z - b - dz * t])
                    };
                    (foot * side > 0.0_f64).then(|| yards.values().flatten().map(to).fold(f64::INFINITY, f64::min))
                } else {
                    Some((x - outer_axis(&c, d, side)) * side)
                };
                if let Some(off) = off.filter(|off| !(6.0_f64..7.7_f64).contains(off)) {
                    wrong.push(format!("{d:.0} {side}: {off:.2} m from the track"));
                }
                for depth in [-3.0_f64, -1.0_f64, 0.5_f64] {
                    let land: f64 = c.frame(d).y + depth;
                    set_verge_land(
                        &c,
                        VergeLand {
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
                        },
                    );
                    let b = Batch::new(&c, &kit, "");
                    barrier(&b, &run, side, &|d| outer_axis(&c, d, side), None);
                    let model = b.finish();
                    // Lowest and highest point of the wires, and the lowest of the kerb.
                    let ends = |key: Mat| {
                        let all = pieces(&model).into_iter().filter(|p| p.draw.material == key).map(|p| p.levels());
                        let all = all.fold([f64::INFINITY, f64::NEG_INFINITY], |out: [f64; 2], y| [out[0].min(y[0]), out[1].max(y[1])]);
                        all.map(|y| y - land)
                    };
                    // The posts stand on the land one by one. The lowest of all would hide one in the air.
                    let floats = |model: &Model| -> Vec<f64> {
                        let feet = pieces(model).into_iter().filter(|p| p.origin.is_some()).map(|p| p.levels()[0] - land);
                        feet.filter(|foot| *foot > 0.15_f64).collect()
                    };
                    let posts: usize = pieces(&model).iter().filter(|p| p.origin.is_some()).count();
                    if posts == 0_usize || !floats(&model).is_empty() {
                        wrong.push(format!("{d:.0} {side} {depth}: {posts} parts of posts, in the air {:.2?}", floats(&model)));
                    }
                    if floats(&put(&c, &kit, [d, x, depth + 1.0_f64])[0]).is_empty() {
                        wrong.push(format!("{d:.0} {side} {depth}: a box in the air is not seen"));
                    }
                    let ([low, high], [deep, _]) = (ends(Mat::STEEL), ends(Mat::CEMENT));
                    println!("{d:.0} {side} {depth}: wires {low:.2} to {high:.2}, kerb {deep:.2}");
                    if low.abs() > 0.15_f64 || (high - 2.02_f64).abs() > 0.15_f64 || deep > -0.5_f64 {
                        wrong.push(format!("{d:.0} {side} {depth}: {low:.2} {high:.2} {deep:.2}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
