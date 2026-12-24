use super::*;
use crate::scene::storefronts::testing::batch;
use crate::scene::street_walkers::Side;

fn exit(name: &str) -> Vector3 {
    let e = entrances().find(|e| e.station == name).unwrap();
    v3(e.x, 10., e.z)
}

#[test]
fn only_the_chosen_stations_are_dressed() {
    for name in STATIONS {
        assert!(covered(exit(name)), "{name}");
    }
    assert!(!covered(v3(0., 0., 0.)));
}

#[test]
fn heaps_leave_the_tactile_strip_and_the_road_free() {
    let start = exit("용산");
    let mut heaps = 0;
    for i in 0..60 {
        let at = |t: f64, q: f64, y: f64| v3(start.x + q, start.y + y, start.z + i as f64 * 3.7 + t);
        for (open, sign) in [(true, 1.), (true, -1.), (false, 1.)] {
            let b = batch();
            let edge = sign * 6.;
            along(&b, &Side {
                at: &at, footpath: false, edge, sign, side: 2.56, from: 0., to: 30., width: 12., yaw: 0.,
                lamp_at: 15., crossing_at: f64::INFINITY, blocked: &|_, _| false, clear: &|_, _| open,
            });
            let m = b.finish();
            assert!(open || m.draws.is_empty());
            heaps += usize::from(!m.draws.is_empty());
            for d in &m.draws {
                let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                for (i, v) in d.instances.iter().flat_map(|i| shape.vertices.iter().map(move |v| (i, v))) {
                    let axis = |k: usize| (0..3).map(|c| f64::from(i.columns[c][k]) * f64::from(v.position[c])).sum::<f64>() + f64::from(i.columns[3][k]);
                    let q = (axis(0) - start.x) * sign - 6.;
                    assert!(q > 0.1 && q < 1.475, "{q}");
                    assert!(axis(1) > start.y + PAVING_FLOOR);
                }
            }
        }
    }
    assert!((5..60).contains(&heaps), "{heaps}");
}
const PAVING_FLOOR: f64 = 0.12;
