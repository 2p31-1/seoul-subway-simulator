//! Where the straps of a car can be held. The saloons build them from the
//! same numbers, and the test below looks for each one in the finished mesh.
use crate::js;
use crate::train::automated::open_end;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::{SIDES, mix};
use crate::train::saloon_profile::{Trim, door_monitor, light_rail_profile, saloon_profile};
use crate::train::shell::CarSpace;

/// The middle of the bar at the foot of every loop, in the space of a car
/// whose cab, if any, is ahead.
pub fn straps(f: &TrainSpec, g: &CarSpace) -> Vec<[f64; 3]> {
    match &*f.code {
        // Loops of another make, or none at all.
        "Ke" | "Kk" | "Kj" => vec![],
        _ if saloon_profile(f).is_some() => saloon(f, g),
        _ => plain(f, g),
    }
}

/// Of the cars in `seoul_saloon`.
fn saloon(f: &TrainSpec, g: &CarSpace) -> Vec<[f64; 3]> {
    let trim = saloon_profile(f).unwrap().trim;
    let (a, b) = (g.cab_back + 0.035, g.back - 0.04);
    let rail = f.floor + 1.91;
    let near = |z: f64, clear: f64| f.doors.iter().any(|d| (d - z).abs() < clear);
    let spots: Vec<[f64; 2]> = if matches!(&*f.code, "K1" | "Kc" | "Kd" | "Kf" | "Kh") {
        let uneven = trim == Trim::Bucket || f.code == "Kh";
        let bay = |k: usize| mix(a + 0.02, b - 0.02, k as f64 / 10.);
        let all = (0..50).map(|n| (n % 5, mix(bay(n / 5), bay(n / 5 + 1), ((n % 5) as f64 + 0.5) / 5.)));
        all.filter(|(_, z)| !near(*z, 0.26))
            .map(|(i, z)| [rail - 0.101 - if z.abs() > 7.75 { 0.256 } else if uneven && i % 2 == 1 { 0.216 } else { 0.164 }, z])
            .collect()
    } else {
        let short = trim == Trim::Ic2;
        let clear = if trim == Trim::Gtx { 0.94 } else if door_monitor(f) { 0.44 } else { 0.28 };
        let hung = |end: bool, z: f64| [rail - 0.111 - if end { 0.261 } else { 0.153 }, z];
        if short {
            (0..16).map(|k| hung(matches!(k % 8, 0 | 7), if k < 8 { -0.5 } else { 0.5 } * f.doors[2] + ((k % 8) as f64 - 3.5) * 0.369)).collect()
        } else {
            let all = (0..51).map(|k| (k, mix(a, b, (k as f64 + 0.5) / 51.)));
            all.filter(|(_, z)| !near(*z, clear))
                .map(|(k, z)| {
                    let [y, z] = hung(z.abs() > 7.75, z);
                    [y - if k % 2 == 1 { 0.054 } else { 0. }, z]
                })
                .collect()
        }
    };
    SIDES.iter().flat_map(|s| spots.iter().map(move |[y, z]| [s * 0.726, *y, *z])).collect()
}

/// Of the cars in `interior`.
fn plain(f: &TrainSpec, g: &CarSpace) -> Vec<[f64; 3]> {
    let light = light_rail_profile(&f.code).is_some();
    let lead = if open_end(&f.code) { g.front + 1.686 } else { g.cab_back + if f.code == "K5" { 0.214 } else { 0.099 } };
    let end = g.back - if f.code == "K5" { 0.219 } else { 0.09 };
    let rail = f.floor + if f.code == "E" { 1.842 } else { 1.89 };
    let count = js::round((end - lead) / 0.346);
    let clear = if light { 0.545 } else if matches!(&*f.code, "K5" | "K6") { 0.25 } else { 0. };
    let deep = if f.code == "M" { 0.131 } else { 0.115 };
    let mut out = vec![];
    for s in SIDES {
        let x = s * (js::min(0.571, g.half * 0.455) - 0.054);
        for j in 0..count as usize {
            let id = j as f64;
            let z = mix(lead, end, (id + 0.5) / count);
            if f.doors.iter().any(|d| (d - z).abs() < clear) {
                continue;
            }
            // Each hangs a little differently.
            let stem = rail - 0.162 - 0.006 * js::sin(id * 2.07) - if j < 4 { 0.012 } else { 0. };
            out.push([x - 0.01 * js::sin(z * 14.), stem - deep, z + 0.005 * js::cos(z * 3.9)]);
        }
    }
    out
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
        let codes = ["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "Ka", "Kb", "Kc", "Kd", "Kf", "Kg", "Kh", "Ki", "Kl", "Km", "Kp", "Kt", "Kx"];
        let known = codes.iter().filter_map(|c| std::panic::catch_unwind(|| get_train_spec(c, None)).ok());
        let mut cars = 0;
        for f in known {
            for cab in [false, true] {
                let g = car_space(&f, cab);
                let m = CoachMesh::new(true, false, false);
                m.surface.set(Some(loops));
                passenger_space(&m, &f, &g, cab);
                let body = m.take().body;
                let all = straps(&f, &g);
                assert!(!all.is_empty(), "{}", f.code);
                for [x, y, z] in &all {
                    // The bar is 2 cm thick, and seen from its middle it goes
                    // on to both sides.
                    let near = body.vertices.iter().map(|v| v.position.map(f64::from)).filter(|p| (p[1] - y).abs() < 0.014 && (p[2] - z).abs() < 0.035 && (p[0] - x).abs() < 0.085);
                    let (mut low, mut high) = (f64::MAX, f64::MIN);
                    near.for_each(|p| (low, high) = (low.min(p[0] - x), high.max(p[0] - x)));
                    assert!(low < -0.03 && high > 0.03, "{} cab {cab}: no loop at {x:.3} {y:.3} {z:.3}", f.code);
                }
                cars += 1;
            }
        }
        assert!(cars > 20, "only {cars}");
    }
}
