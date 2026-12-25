//! The green net beside Jeongok, which stands on the land beside the bank instead of
//! on its shoulder. Photos 28713 and 28714 show it beyond the scrub on the slope.
use super::rail_ground::rail_street;
use crate::course::Course;
use crate::js;

/// The slope of `suburban_bank` under it where the land lies deeper.
const SLOPE: f64 = -4.4;
/// Where the land rises beside the track. As for the scrub of `bank_scrub.rs`.
const RISE: f64 = 2.5;

/// Foot of the fence at `x`, above the rail.
pub(super) fn level(c: &Course, d: f64, x: f64) -> f64 {
    let land = c.surface_level(d) - c.frame(d).y;
    js::min(RISE, js::max(SLOPE, rail_street(c, d, x, land)))
}

#[cfg(test)]
mod tests {
    use crate::course::Course;
    use crate::material::{Mat, Surfaces};
    use crate::model::Shape;
    use crate::scene::geometry::Batch;
    use crate::scene::verge::{Barrier, VergeLand, barrier, nearest_face, set_verge_land};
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
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        let at: f64 = c.stations.iter().find(|s| s.stop.name == "전곡").unwrap().d;
        for d in [at - 130.0_f64, at + 130.0_f64] {
            for side in [-1.0_f64, 1.0_f64] {
                let (a, z): (f64, f64) = (d - 3.0_f64, d + 3.0_f64);
                let run = Barrier { first: a, last: z, side, style: "farFence", a, z };
                let off: f64 = (nearest_face(&c, &run, side, d) - outer_axis(&c, d, side)) * side;
                if !(6.0_f64..7.7_f64).contains(&off) {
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
                            rail_pier_clear: None,
                            water: None,
                            joins: None,
                        },
                    );
                    let b = Batch::new(&c, &kit, "");
                    barrier(&b, &run, side, &|d| outer_axis(&c, d, side), None);
                    let draws = b.finish().draws;
                    // Lowest and highest point of the wires, and the lowest of the kerb.
                    let ends = |key: Mat| {
                        let mut out: [f64; 2] = [f64::INFINITY, f64::NEG_INFINITY];
                        for draw in draws.iter().filter(|r| r.material == key && r.instances.is_empty()) {
                            let Shape::Standard(g) = &draw.shape else { continue };
                            for v in &g.vertices {
                                let y: f64 = f64::from(v.position[1]) - land;
                                out = [out[0].min(y), out[1].max(y)];
                            }
                        }
                        out
                    };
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
