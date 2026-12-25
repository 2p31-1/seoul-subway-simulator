//! The pavement around the feet of the piers. `seoul_roads` lays it at least 0.4 m
//! over the ground that the verges know, so what is measured from the ground alone
//! sinks into it.
use super::*;
use crate::course::Course;
use crate::material::WEB_LOOK;
use std::sync::RwLock;

type Walk = Box<dyn Fn(f64, f64) -> f64 + Send + Sync>;
#[derive(Default)]
struct Slot(RwLock<Option<Walk>>);

/// `walk` is the top of the pavement at a point, -∞ where there is none.
pub(crate) fn set_walk(c: &Course, walk: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) {
    *c.memo.get(Slot::default).0.write().unwrap() = Some(Box::new(walk));
}
fn walk(c: &Course, x: f64, z: f64) -> Option<f64> {
    if WEB_LOOK {
        return None;
    }
    let slot = c.memo.get(Slot::default);
    let top = slot.0.read().unwrap().as_ref().map(|walk| walk(x, z));
    top.filter(|y| y.is_finite())
}
/// How far the pavement lies over the ground `y`.
pub(super) fn over_walk(c: &Course, x: f64, z: f64, y: f64) -> f64 {
    walk(c, x, z).map_or(0., |top| js::max(0., top - y))
}
/// The levels at both ends of a panel whose ends and middle stand on the ground:
/// those of the pavement, or of the ground where it has none. `None` where the
/// pavement ends below it.
pub(super) fn along_walk(c: &Course, panel: [Vector3; 3]) -> Option<[f64; 2]> {
    /// Two streets that meet at an angle leave a gap this wide in the pavement.
    const GAP: f64 = 0.6;
    let [p, _, q] = panel;
    let long = js::hypot(&[q.x - p.x, q.z - p.z]);
    let (u, v) = ((q.x - p.x) / long * GAP, (q.z - p.z) / long * GAP);
    let tops = panel.map(|p| walk(c, p.x, p.z).or_else(|| [-1., 1.].iter().find_map(|s| walk(c, p.x + u * s, p.z + v * s))));
    match tops {
        [None, None, None] => Some([p.y, q.y]),
        [Some(a), Some(_), Some(b)] => Some([js::max(a, p.y), js::max(b, q.y)]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::viaduct::tests::courses;
    use super::*;

    /// A railing stands on the pavement or beside it, and never spans its end.
    #[test]
    fn a_panel_follows_the_pavement() {
        if WEB_LOOK {
            return;
        }
        let [c, _] = courses("K4");
        let panel = |x: f64| [0_f64, 1.1_f64, 2.2_f64].map(|t| v3(x + t, 10_f64, 0_f64));
        assert_eq!(along_walk(&c, panel(0_f64)), Some([10_f64; 2]));
        // It rises to the right, has a narrow gap at 5 m and ends at 10 m.
        set_walk(&c, |x, _| if x > 10_f64 || (x - 5_f64).abs() < 0.2_f64 { f64::NEG_INFINITY } else { 10.5_f64 + x * 0.01_f64 });
        assert_eq!(over_walk(&c, 0_f64, 0_f64, 10_f64), 0.5_f64);
        assert_eq!(over_walk(&c, 11_f64, 0_f64, 10_f64), 0_f64);
        assert_eq!(over_walk(&c, 0_f64, 0_f64, 12_f64), 0_f64);
        for (x, some) in [(0_f64, true), (5_f64, true), (9_f64, false), (12_f64, true)] {
            assert_eq!(along_walk(&c, panel(x)).is_some(), some, "{x}");
        }
        let [from, to] = along_walk(&c, panel(5_f64)).unwrap();
        assert!((from - 10.55_f64).abs() < 0.01_f64 && (to - 10.572_f64).abs() < 0.01_f64, "{from} {to}");
        assert_eq!(along_walk(&c, panel(12_f64)), Some([10_f64; 2]));
    }
}
