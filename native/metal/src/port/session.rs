//! Setting out on trips: `play` of src/seoul/main.ts without the page.
use crate::course::Course;
use crate::game::Game;
use crate::lines::{Dir, Journey, Line, Network};
use crate::seoul::branches::{Branch, branch_options};
use crate::seoul::city;
use crate::seoul::environment::Preferences;
use crate::seoul::network::{Database, departure, seoul_network};
use crate::seoul::service::{Booking, Runs, read_runs, runs_file};
use crate::simulation::{AtTerminal, Mode, Phase, Simulation};
use std::sync::Arc;

/// What was chosen on the start screen.
#[derive(Clone, Debug)]
pub struct Pick {
    /// The route, e.g. `K9X`.
    pub key: String,
    /// The station, as a position in `Line::stops` of the network.
    pub index: usize,
    pub dir: Dir,
    /// A train of the timetable, else a free trip.
    pub booking: Option<Booking>,
    /// The leading car, for Line 1.
    pub vehicle: String,
}
impl Pick {
    /// The same train from the start, or the way back, as a `Restart` of
    /// the game asks for.
    pub fn again(&self, plan: &Journey) -> Self {
        Self {
            // The loop of Line 2 is cut open at the station of departure.
            index: if self.key == "K2" { self.index } else { plan.start },
            dir: plan.dir,
            booking: self.booking.clone().filter(|_| plan.service.is_some()),
            ..self.clone()
        }
    }
    pub fn branch(&self, to: &Branch) -> Self {
        Self { key: to.key.clone(), index: to.index, dir: to.dir, booking: None, vehicle: self.vehicle.clone() }
    }
}

/// The lines, read once.
pub struct Railway {
    pub network: Arc<Network>,
    db: Arc<Database>,
}
impl Railway {
    pub fn open() -> Result<Self, String> {
        let db = Database::read(&city::read("data/seoul.json")?).map_err(|e| format!("data/seoul.json: {e}"))?;
        Ok(Self { network: seoul_network(&db).into(), db })
    }
    pub fn line(&self, key: &str) -> Option<&Arc<Line>> {
        self.network.iter().find(|l| l.code == key)
    }
    /// The trains of a kind of day: 0 on weekdays, 1 otherwise.
    pub fn runs(&self, key: &str, day: f64) -> Result<Runs, String> {
        let file = format!("data/{}", runs_file(key, day));
        read_runs(&city::read(&file)?, key).map_err(|e| format!("{file}: {e}"))
    }
    /// `previous` is the trip that goes on here by another branch. `wall` is
    /// the time of day in ms since 1970.
    pub fn depart(
        &self,
        pick: &Pick,
        mode: Mode,
        preferences: Preferences,
        wall: f64,
        previous: Option<&Simulation>,
    ) -> Result<Game, AtTerminal> {
        let (plan, tracks) =
            departure(&self.db, &pick.key, pick.index, pick.dir, pick.booking.as_ref(), Some(&pick.vehicle));
        let course = Course::new(&plan.line, plan.dir, &tracks);
        let mut game = Game::new(course.into(), plan.into(), mode, preferences, wall)?;
        if let Some(previous) = previous {
            game.continue_trip(previous);
        }
        Ok(game)
    }
    /// Other ways the trip may go from the station where it stands.
    pub fn branches(&self, pick: &Pick, sim: &Simulation) -> Vec<Branch> {
        let standing = matches!(sim.phase, Phase::Open | Phase::End) && sim.derailment.is_none();
        if pick.booking.is_some() || !standing {
            return vec![];
        }
        branch_options(&self.network, &pick.key, &sim.current_platform().stop.name, pick.dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Action, Effect, Scene};
    use crate::scene::person::Controls;
    use crate::scene::world::view::Mode as View;
    use crate::oracle::{Value, check};
    use crate::seoul::service::departures;
    use crate::simulation::tests::{control, mode, row};

    /// A trip has no need of a scene here.
    struct Nowhere;
    #[rustfmt::skip]
    impl Scene for Nowhere {
        fn mode(&self) -> View { View::Cab }
        fn car(&self) -> usize { 0 }
        fn sitting(&self) -> bool { false }
        fn switch_to(&mut self, _: &Simulation, _: View) {}
        fn reset(&mut self, _: &Simulation) {}
        fn passenger_choice(&mut self, _: &Simulation, _: usize, _: bool) {}
        fn focus_dispatch(&mut self, _: &Simulation) {}
        fn follow_mouse(&mut self, _: f64, _: f64) {}
        fn release_mouse(&mut self) {}
        fn track_mouse(&mut self, _: f64, _: bool) {}
        fn move_flight(&mut self, _: f64, _: Controls) {}
        fn move_cab(&mut self, _: f64) {}
        fn turn_head(&mut self, _: f64, _: f64) {}
        fn zoom(&mut self, _: f64) {}
        fn walk(&mut self, _: f64, _: f64) {}
        fn render(&mut self, _: &Simulation, _: &Preferences, _: f64, _: f64) {}
        fn check_contact(&mut self, _: &mut Simulation) {}
        fn crash(&mut self, _: &mut Simulation) {}
        fn restore(&mut self) {}
        fn update_settings(&mut self) {}
    }

    fn listed(all: &[Branch]) -> Value {
        all.iter()
            .map(|b| Value::List(vec![(&b.key).into(), b.index.into(), b.dir.into(), (&b.junction).into(), (&b.destination).into()]))
            .collect::<Vec<_>>()
            .into()
    }
    fn travel(railway: &Railway, input: &Value) -> Value {
        let mut mode = mode(&input["mode"]);
        let wall = input["wall"].num();
        let mut pick = Pick {
            key: input["key"].text().into(),
            index: input["index"].num() as usize,
            dir: input["dir"].num(),
            booking: None,
            vehicle: input["vehicle"].text().into(),
        };
        if let Some(n) = input["booked"].some() {
            let runs = railway.runs(&pick.key, 0.).unwrap();
            pick.booking = Some(departures(&runs, &pick.key, pick.index, pick.dir, 0.).swap_remove(n.num() as usize));
        }
        let mut game = railway.depart(&pick, mode, Preferences::default(), wall, None).unwrap();
        game.stage = crate::game::Stage::On;
        let mut legs = vec![];
        for leg in input["legs"].list() {
            let sim = &mut game.sim;
            let from = sim.current_platform().stop.name.clone();
            let mut rows = row(sim).to_vec();
            let mut controls = leg["controls"].list().iter().peekable();
            for tick in 0..leg["ticks"].num() as usize {
                while let Some(c) = controls.next_if(|c| c[0].num() == tick as f64) {
                    control(sim, c[1].text(), &c.list()[2..]);
                }
                sim.step(0.5);
                if tick % 10 == 0 {
                    rows.extend(row(sim));
                }
            }
            rows.extend(row(sim));
            let choices = railway.branches(&pick, &game.sim);
            let sim = &game.sim;
            legs.push(Value::object([
                ("line", (&sim.course.line.code).into()),
                ("from", from.into()),
                ("at", (&sim.current_platform().stop.name).into()),
                ("destination", sim.destination().into()),
                ("choices", listed(&choices)),
                ("results", sim.results.len().into()),
                ("rows", Value::F64(rows)),
            ]));
            let Some(step) = leg["step"].some().map(Value::text) else { break };
            if let Some(n) = step.strip_prefix("branch ") {
                let to = &choices[n.parse::<usize>().unwrap() % choices.len()];
                pick = pick.branch(to);
                game = railway.depart(&pick, sim.mode, Preferences::default(), wall, Some(sim)).unwrap();
            } else {
                game.effects();
                game.act(&mut Nowhere, Action::parse(step).unwrap());
                let asked = game.effects().find_map(|e| if let Effect::Restart(mode, plan) = e { Some((mode, plan)) } else { None });
                let (again, plan) = asked.expect("a restart");
                (mode, pick) = (again, pick.again(&plan));
                game = railway.depart(&pick, mode, Preferences::default(), wall, None).unwrap();
            }
            game.stage = crate::game::Stage::On;
        }
        legs.into()
    }
    #[test]
    fn same_as_web() {
        let railway = Railway::open().unwrap();
        check("session", |case, input| match case {
            "options" => input
                .list()
                .iter()
                .map(|a| listed(&branch_options(&railway.network, a[0].text(), a[1].text(), a[2].num())))
                .collect::<Vec<_>>()
                .into(),
            _ => travel(&railway, input),
        });
    }

    fn pick(railway: &Railway, key: &str, station: &str, dir: Dir) -> Pick {
        let index = railway.line(key).unwrap().stops.iter().position(|s| s.name == station).unwrap();
        Pick { key: key.into(), index, dir, booking: None, vehicle: "312025".into() }
    }
    fn depart(railway: &Railway, pick: &Pick, previous: Option<&Simulation>) -> Game {
        railway.depart(pick, Mode::Drive, Preferences::default(), 1.7e12, previous).unwrap()
    }

    #[test]
    fn branching_off_keeps_the_train() {
        let railway = Railway::open().unwrap();
        let first = pick(&railway, "K1", "구로", 1.);
        let mut trip = depart(&railway, &first, None);
        trip.sim.elapsed = 321.;
        trip.sim.distance_travelled = 4000.;
        trip.sim.auto_doors = true;
        trip.sim.notch = -5;
        let options = railway.branches(&first, &trip.sim);
        let to = options.iter().find(|b| b.key == "K1S").expect("the line to Sinchang leaves at Guro");
        let next = depart(&railway, &first.branch(to), Some(&trip.sim));
        assert_eq!(next.sim.current_platform().stop.name, "구로");
        assert_eq!(next.sim.course.line.code, "K1S");
        assert_eq!((next.sim.elapsed, next.sim.distance_travelled, next.sim.notch), (321., 4000., -5));
        assert!(next.sim.auto_doors);

        trip.sim.phase = Phase::Driving;
        assert!(railway.branches(&first, &trip.sim).is_empty());
    }
    #[test]
    fn the_loop_restarts_where_it_began() {
        let railway = Railway::open().unwrap();
        let first = pick(&railway, "K2", "강남", 1.);
        let trip = depart(&railway, &first, None);
        assert_eq!(trip.sim.current_platform().stop.name, "강남");
        let back = Journey { dir: -1., service: None, ..(*trip.sim.plan).clone() };
        let trip = depart(&railway, &first.again(&back), None);
        assert_eq!((trip.sim.current_platform().stop.name.as_str(), trip.sim.course.dir), ("강남", -1.));
    }
    #[test]
    fn a_booked_train_restarts_with_its_timetable_and_turns_without() {
        let railway = Railway::open().unwrap();
        let mut first = pick(&railway, "K3", "옥수", 1.);
        let runs = railway.runs("K3", 0.).unwrap();
        let station = first.index as f64;
        let (run, at) = runs
            .iter()
            .filter(|r| r.dir == 1.)
            .find_map(|r| Some((r.clone(), r.calls.iter().position(|c| c.station == station && c.arr != 0.)?)))
            .unwrap();
        first.booking = Some(Booking { run, day: 0., at, runs });
        let trip = depart(&railway, &first, None);
        let service = trip.sim.plan.service.as_ref().expect("a timetable");
        assert_eq!(trip.sim.environment_start, (service.start - 32400.) * 1000.);
        assert!(railway.branches(&first, &trip.sim).is_empty());
        assert!(first.again(&trip.sim.plan).booking.is_some());
        let back = Journey { dir: -1., service: None, start: 30, ..(*trip.sim.plan).clone() };
        let turned = first.again(&back);
        assert!(turned.booking.is_none() && turned.index == 30);
    }
}
