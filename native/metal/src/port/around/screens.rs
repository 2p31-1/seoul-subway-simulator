//! The screen doors of a station, between the trains and the people on its
//! platforms.
use crate::course::{Course, Platform};
use crate::scene::konkuk::konkuk;
use crate::scene::stations::line2_finish::line_two_look;

/// What gets past the leaves when they are shut. A sealed station keeps
/// everything but what comes through the glass, a roofed platform in the open
/// has a gap over the doors, and gates of half height hardly matter.
const ABOVE: f64 = 0.54;
const GATES: f64 = 0.85;
/// What more comes through the open doors of a train.
const OPEN: f64 = 0.39;

/// Sideways positions are those of `Course::place`, times `layout_sign`.
#[derive(Clone, Debug, Default)]
pub struct Screens {
    /// Where the rows of doors stand, the player's own first.
    faces: Vec<f64>,
    from: f64,
    to: f64,
    leak: f64,
}

impl Screens {
    /// `faces`: the edges of the platforms with doors along them.
    pub fn new(c: &Course, st: &Platform, mut faces: Vec<f64>) -> Self {
        let own = st.side * st.edge;
        faces.sort_by(|a, b| (a - own).abs().total_cmp(&(b - own).abs()));
        let gates = konkuk(c, st) || line_two_look(c, st).is_some_and(|look| look.gates);
        let leak = if gates { GATES } else if st.outside { ABOVE } else { 0. };
        Self { faces, from: st.d.min(st.berth) - st.half, to: st.d.max(st.berth) + st.half, leak }
    }

    pub fn faces(&self) -> &[f64] {
        &self.faces
    }
    pub fn beside(&self, d: f64) -> bool {
        !self.faces.is_empty() && (self.from..=self.to).contains(&d)
    }

    /// The share of a sound that has to go through the glass, from one place
    /// across the track to another. `open`: how far the doors of the player's
    /// train are open, if that is the one heard.
    pub fn wall(&self, from: f64, to: f64, open: f64) -> f64 {
        let (low, high) = (from.min(to), from.max(to));
        let between = |x: &f64| low < *x && *x < high;
        if !self.faces.iter().any(between) {
            return 0.;
        }
        let open = if self.faces.first().is_some_and(between) { open } else { 0. };
        (1. - self.leak) * (1. - OPEN * open)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::around::{Around, around};
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::scene::world::view::{Mode, View};
    use crate::seoul::city::read;
    use crate::drive::fall::Fall;
    use crate::seoul::network::{Database, departure, seoul_network};
    use crate::simulation::{self, Simulation};
    use std::sync::Arc;

    #[test]
    fn doors_stand_between_the_platform_and_the_train() {
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        for (key, dir, name, kind) in [
            ("K4", 1., "명동", 0.),
            ("K4", -1., "명동", 0.),
            ("K2", 1., "강남", 0.),
            ("K9", 1., "동작", 0.),
            ("K9", -1., "가양", 0.),
            ("K7", 1., "이수", 0.),
            ("K4", 1., "동작", ABOVE),
            ("K1", 1., "신도림", ABOVE),
            ("K1", -1., "인천", ABOVE),
            ("K2", 1., "건대입구", GATES),
        ] {
            let index = net.iter().find(|l| l.code == key).unwrap().stops.iter().position(|s| s.name.starts_with(name)).unwrap();
            let (plan, tracks) = departure(&db, key, index, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let mut sim = Simulation::new(c.clone(), Arc::new(plan), simulation::Mode::Ride).unwrap();
            let kit = Surfaces::open();
            crate::scene::seoul_facades::load_seoul_trees(&kit);
            let st = c.stations[sim.current].clone();
            assert!(st.stop.name.starts_with(name));
            let screens = Station::new(&c, &kit, &st, &net).screens;
            println!("{key} {dir} {name}: side {}, edge {:.2}, doors along {:.2?}, leak {}", st.side, st.edge, screens.faces, screens.leak);
            assert_eq!(screens.leak, kind, "{key} {name}");
            assert!((screens.faces[0] - st.side * st.edge).abs() < 0.3, "{key} {name}");

            // On the platform of the train, and on the track side of its doors.
            let mut view = View::new(&c, Mode::Free, 1.6);
            view.flight.distance = st.d;
            let mut heard = |across: f64, doors: f64| -> Around {
                let p = c.place(st.d, across * c.layout_sign(st.d), 2.7);
                view.eye.position.set(p.x, p.y, p.z);
                view.flight.position.set(p.x, p.y, p.z);
                sim.doors = doors;
                around(&sim, &view, Fall::default(), 0.7, Some(&screens))
            };
            let edge = screens.faces[0];
            let shut = heard(edge + st.side, 0.).wall;
            assert!((shut - (1. - kind)).abs() < 1e-9, "{key} {name} {shut}");
            assert!((heard(edge + st.side, 1.).wall - 0.61 * shut).abs() < 1e-9);
            assert_eq!(heard(edge - 0.3 * st.side, 0.).wall, 0.);
            // Those doors shut after the train and before it is locked. The
            // viewer is still on their track side, 0.3 m away.
            let gate = |sim: &Simulation| around(sim, &view, Fall::default(), 0.7, Some(&screens)).gate;
            assert!(gate(&sim).is_none());
            (sim.phase, sim.stage, sim.doors) = (simulation::Phase::Closing, 2.3, 0.4);
            assert!(sim.screen_doors() > 0.95);
            let near = gate(&sim).expect("beside the doors");
            assert!(near.near > 0.9 && near.note == matches!(key, "K2" | "K3"), "{key} {near:?}");
            sim.stage = 3.59;
            assert!(sim.screen_doors() < 1e-3);
            // Riding along there is nothing in the way.
            view.mode = Mode::Cab;
            view.eye_distance = st.d;
            assert_eq!(around(&sim, &view, Fall::default(), 0.7, Some(&screens)).wall, 0.);
        }
    }
}
