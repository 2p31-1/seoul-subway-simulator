use super::*;
use crate::audio::rail::parity::web_output;
use serde_json::Value;

#[test]
fn listener_and_brakes_match_the_web_frame() {
    let dir = web_output("drive", &["none"]);
    let json = |name: &str| -> Vec<Vec<Value>> {
        serde_json::from_slice(&std::fs::read(dir.join(name)).unwrap()).unwrap()
    };
    let routes = Route::catalog();
    let places = json("places.json");
    assert!(places.len() > 1000);
    let (mut portals, mut worst, mut total) = (0, 0_f64, 0.);
    for row in &places {
        let n = |i: usize| row[i].as_f64().unwrap();
        let r = routes
            .iter()
            .find(|r| r.code == row[0].as_str().unwrap() && f64::from(r.dir) == n(1))
            .unwrap();
        let camera = if row[3] == "cab" {
            Camera::Cab
        } else {
            Camera::Passenger
        };
        let f = place(r, n(2), 0, camera);
        for (name, native, web, tolerance) in [
            ("position", f.position, n(4), 0.001),
            ("ear", f.ear_offset, n(5), 0.001),
            ("station", f.station, n(7), 0.001),
            ("clearance", f.clearance, n(8), 0.01),
            ("side", f.side, n(11), 0.),
        ] {
            assert!((native - web).abs() <= tolerance, "{row:?} {name} {native}");
        }
        portals += i32::from(f64::from(f.tunnel) != n(9));
        // As heard: flange noise is at full level from a radius of 212 m. The
        // web alone smooths the tighter Jonggak-City Hall arc over 120 m.
        let heard = |curve: f64| (curve * 212.).clamp(-1., 1.);
        let error = (heard(f.curve) - heard(n(10))).abs();
        worst = worst.max(error);
        total += error;
    }
    let mean = total / places.len() as f64;
    println!(
        "{} places, {portals} at a portal, curve error mean {mean:.2e} max {worst:.2e}",
        places.len()
    );
    // Tunnel flags are sampled every 4 m natively and every 2 m on the web.
    assert!(portals * 200 < places.len() as i32);
    assert!(mean < 0.005 && worst < 0.12);
    for row in json("blends.json") {
        let n = |i: usize| row[i].as_f64().unwrap();
        let mut blend = Blend::new(row[0].as_str().unwrap(), n(1) as usize);
        let demand = if n(2) == -9. { 1. } else { -n(2) / 8. };
        blend.update(demand, n(3), n(2) == -9.);
        assert!(
            (blend.regen - n(4)).abs() + (blend.air - n(5)).abs() < 1e-9,
            "{row:?}"
        );
        for (i, (motor, bar)) in blend.motors.iter().zip(&blend.cylinder).enumerate() {
            assert_eq!(f64::from(*motor), row[6][i].as_f64().unwrap(), "{row:?}");
            assert!(
                (bar - row[7][i].as_f64().unwrap()).abs() < 1e-6,
                "{row:?} {i} {bar}"
            );
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
