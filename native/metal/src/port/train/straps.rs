//! Where the straps of a car can be held. The places are those that the
//! saloons themselves hang their straps from.
use crate::train::fleet::TrainSpec;
use crate::train::geometry::SIDES;
use crate::train::interior::plain_straps;
use crate::train::new_metro::{broken_rails, broken_straps};
use crate::train::partition::ceiling_start;
use crate::train::saloon_profile::saloon_profile;
use crate::train::seoul_saloon::{korail, korail_straps, long_straps};
use crate::train::shell::CarSpace;

/// A strap on either side of a car.
#[derive(Clone, Copy, Debug)]
pub struct Strap {
    /// Along the car.
    pub z: f64,
    /// The top of the loop, and how far below it the bar is that one holds.
    pub low: f64,
    pub bar: f64,
}

/// The middle of the bar at the foot of every loop, in the space of a car
/// whose cab, if any, is ahead.
pub fn straps(f: &TrainSpec, g: &CarSpace) -> Vec<[f64; 3]> {
    // Loops of another make, and none at all between the seats of the express.
    if f.code == "Ke" || f.code == "KeX" {
        return vec![];
    }
    let Some(plan) = saloon_profile(f) else { return plain_straps(f, g) };
    let (a, b) = (ceiling_start(f, g) + 0.035, g.back - 0.04);
    let list = if broken_rails(&f.code, plan.trim) {
        broken_straps(f, a, b)
    } else if korail(f) {
        korail_straps(f, a, b)
    } else {
        long_straps(f, a, b)
    };
    SIDES.iter().flat_map(|s| list.iter().map(move |t| [s * 0.726, t.low - t.bar, t.z])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;
    use crate::train::geometry::{CoachMesh, Finish, LOOP, PANE};
    use crate::train::interior::passenger_space;
    use crate::train::shell::car_space;

    /// Everything but the loops goes with the glass.
    fn loops(f: Finish) -> Finish {
        if f == LOOP { f } else { PANE }
    }
    #[test]
    fn every_strap_is_where_the_car_has_it() {
        let codes = ["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "Ka", "Kb", "Kc", "Kd", "Kf", "Kg", "Kh", "Ki", "Kj", "Kl", "Km", "Kn", "Kp", "Kt", "Kx"];
        let known = codes.iter().filter_map(|c| std::panic::catch_unwind(|| get_train_spec(c, None)).ok());
        let (mut cars, mut wrong) = (0, vec![]);
        for f in known {
            for cab in [false, true] {
                let g = car_space(&f, cab);
                let m = CoachMesh::new(true, false, false);
                m.surface.set(Some(loops));
                passenger_space(&m, &f, &g, cab);
                let body = m.take().body;
                let all = straps(&f, &g);
                assert!(!all.is_empty(), "{}", f.code);
                let mut missing = vec![];
                for [x, y, z] in &all {
                    // The bar is 2 cm thick, and seen from its middle it goes
                    // on to both sides.
                    let near = body.vertices.iter().map(|v| v.position.map(f64::from)).filter(|p| (p[1] - y).abs() < 0.014 && (p[2] - z).abs() < 0.035 && (p[0] - x).abs() < 0.085);
                    let (mut low, mut high) = (f64::MAX, f64::MIN);
                    near.for_each(|p| (low, high) = (low.min(p[0] - x), high.max(p[0] - x)));
                    if low > -0.03 || high < 0.03 {
                        missing.push(format!("{x:.3} {y:.3} {z:.3}"));
                    }
                }
                if !missing.is_empty() {
                    wrong.push(format!("{} cab {cab}: no loop at {} of {} places, first {}", f.code, missing.len(), all.len(), missing[0]));
                }
                cars += 1;
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert!(cars > 20, "only {cars}");
    }
}
