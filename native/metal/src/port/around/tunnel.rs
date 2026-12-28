//! The tunnel about a listener, as far as one hears it: read from the same
//! sections that are drawn.
use crate::course::Course;
use crate::scene::bores::{BoreForm, bore_form};
use crate::scene::byeollae_bore;
use crate::scene::seoul_tunnel::{shared_arch, two_levels};
use crate::scene::way::{gap_at, is_tube, proportions, siding_at};
use std::f64::consts::PI;

/// Shares are from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tunnel {
    /// How much of the track beside the listener lies below ground.
    pub share: f64,
    /// 0 for the 80 m² of a wide tunnel for two roads, 1 for a quarter of that.
    pub narrow: f64,
    /// A round bore.
    pub round: f64,
    /// A wall stands between this road and the opposite one.
    pub walled: f64,
    /// The front of the train is below ground.
    pub nose: bool,
}

/// Sound reaches the listener from the wheels this far ahead and behind.
const REACH: f64 = 16.;

/// `front`: of the train, where `d` is the listener's place.
pub fn tunnel(c: &Course, d: f64, front: f64) -> Tunnel {
    let share = (-4..=4).filter(|i| c.tunnel(d + f64::from(*i) * REACH / 4.)).count() as f64 / 9.;
    let nose = c.tunnel(front);
    if share == 0. {
        return Tunnel { nose, ..Tunnel::default() };
    }
    // At a portal the section is that of the side which lies below ground.
    let at = [0., 0.5, -0.5, 1., -1.].map(|k| d + k * REACH).into_iter().find(|d| c.tunnel(*d)).unwrap_or(d);
    let (area, round, walled) = section(c, at);
    Tunnel { share, narrow: ((80. / area).log2() / 2.).clamp(0., 1.), round: f64::from(round), walled: f64::from(walled), nose }
}

/// Square metres around the listener's road, whether round, and whether the
/// other road runs elsewhere.
fn section(c: &Course, d: f64) -> (f64, bool, bool) {
    let p = proportions(c);
    let own = 2. * p.side * p.roof;
    if is_tube(c, d) {
        let boxed = c.nearest(d).layout.as_deref() == Some("stacked");
        return if boxed { (own, false, true) } else { (PI * p.tube_r * p.tube_r, true, true) };
    }
    let arch = shared_arch(c, d);
    let split = !arch && two_levels(c, d) || bore_form(c, d) == Some(BoreForm::Divided) || byeollae_bore::walled(c, d);
    if split {
        return (own, false, true);
    }
    // The piers between the roads of a box let the sound through.
    let more = gap_at(c, d).abs() + siding_at(c, d).abs();
    ((2. * p.side + more) * p.roof * if arch { 0.9 } else { 1. }, false, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::Journey;
    use crate::seoul::network::{Database, departure};

    fn course(key: &str) -> Course {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks): (Journey, _) = departure(&db, key, 2, 1., None, None);
        Course::new(&plan.line, 1., &tracks)
    }
    /// Halfway between two stations.
    fn between(c: &Course, a: &str, b: &str) -> Tunnel {
        let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap_or_else(|| panic!("{name}")).d;
        let d = (at(a) + at(b)) / 2.;
        tunnel(c, d, d + 100.)
    }

    #[test]
    fn bores_boxes_and_vaults_are_told_apart() {
        // A shield for each road, a box with piers, one vault for both.
        let seven = course("K7");
        let ring = between(&seven, "춘의", "신중동");
        assert_eq!((ring.share, ring.round, ring.walled), (1., 1., 1.));
        let boxed = between(&course("K3"), "신사", "잠원");
        assert_eq!((boxed.share, boxed.round, boxed.walled), (1., 0., 0.));
        let vault = between(&course("Kg"), "강남", "양재");
        assert_eq!((vault.share, vault.walled), (1., 0.));
        println!("{ring:?}\n{boxed:?}\n{vault:?}");
        assert!(ring.narrow > boxed.narrow + 0.3 && ring.narrow > vault.narrow + 0.3);
    }

    #[test]
    fn a_portal_is_passed_step_by_step() {
        let c = course("K4");
        let mut seen = [0; 3];
        let mut last = tunnel(&c, 0., 0.).share;
        for d in 1..c.length as usize {
            let d = d as f64;
            let t = tunnel(&c, d, d);
            assert!((t.share - last).abs() < 0.24, "{d}: {last} {}", t.share);
            assert!((0. ..=1.).contains(&t.narrow) && t.nose == c.tunnel(d));
            seen[if t.share == 0. { 0 } else if t.share == 1. { 2 } else { 1 }] += 1;
            last = t.share;
        }
        println!("open, portals, below: {seen:?} m");
        assert!(seen.iter().all(|n| *n > 50));
    }
}
