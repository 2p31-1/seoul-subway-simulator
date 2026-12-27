//! Setting out on trips: `play` of src/seoul/main.ts without the page.
use crate::course::Course;
use crate::game::Game;
use crate::lines::{Dir, Journey, Line, Network, terminal};
use crate::seoul::branches::{Branch, branch_options};
use crate::seoul::city;
use crate::seoul::environment::Preferences;
use crate::seoul::network::{Database, boardable, departure, seoul_network};
use crate::seoul::service::{Booking, EUNGAM, Runs, departures, read_runs, runs_file};
use crate::simulation::saved::Look;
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

/// The train that takes a passenger to a station.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// The one of the trip.
    Same,
    /// The one of the trip passes it, a local train stops there. Ask first.
    Local,
    /// The one of the trip does not go there or ends there. The next train of
    /// the line does it, or the one back.
    Next,
}
/// A station a passenger can go straight to, see `Railway::go_to`.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    /// What `go_to` takes.
    pub index: usize,
    pub name: String,
    /// The train stands there now.
    pub here: bool,
    pub by: By,
}
/// The station in the timetable for a stop of the trip's line.
fn stop_number(pick: &Pick, i: usize) -> usize {
    match pick.key.as_str() {
        "K9X" => i + 1,
        _ => network_index(pick, i),
    }
}
/// The place in `Line::stops` of the network for a stop of the trip's line.
fn network_index(pick: &Pick, i: usize) -> usize {
    // The loop of Line 2 is cut open at the station of departure.
    if pick.key == "K2" { (pick.index + i) % 43 } else { i }
}
/// The train of the trip as it runs now: around Line 2 it takes over another
/// run on every lap.
fn booking<'a>(pick: &'a Pick, sim: &'a Simulation) -> Option<&'a Booking> {
    pick.booking.as_ref().map(|b| sim.plan.service.as_ref().and_then(|s| s.booking.as_ref()).unwrap_or(b))
}
/// The same train at another station where it stops and goes on.
fn at_station(b: &Booking, station: usize) -> Option<Booking> {
    let on = |b: &Booking| calls_at(b, station).map(|at| Booking { at, ..b.clone() });
    let follower = || b.follower().filter(|_| b.run.key == "K2").map(|run| Booking { run, at: 0, ..b.clone() });
    // Those that it has left before it was boarded come again on the next run.
    on(b).filter(|x| x.at >= b.at).or_else(|| on(&follower()?)).or_else(|| on(b))
}
/// The train to Eungam at a station of the loop there, which it goes round
/// under the number of its next run.
fn round_loop(pick: &Pick, b: &Booking, i: usize) -> Option<Booking> {
    if pick.key != "K6" || pick.dir > 0. || i >= EUNGAM {
        return None;
    }
    let run = b.follower()?;
    let next = Booking { run, at: 0, ..b.clone() };
    calls_at(&next, EUNGAM - i).map(|at| Booking { at, ..next })
}
/// Where in its run a train stops at a station and goes on to another.
fn calls_at(b: &Booking, station: usize) -> Option<usize> {
    let calls = &b.run.calls;
    let stops = |j: usize| (j == 0 || calls[j].arr != 0.) && calls[j].dep != 0.;
    (0..calls.len().saturating_sub(1)).find(|&j| calls[j].station == station as f64 && stops(j) && calls[j + 1..].iter().any(|c| c.arr != 0.))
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
    /// The stations of the trip's line in the order of travel, for a passenger
    /// who wants to be at one of them at once. None at the controls.
    pub fn stations(&self, pick: &Pick, sim: &Simulation) -> Vec<Station> {
        if sim.mode != Mode::Ride || sim.derailment.is_some() {
            return vec![];
        }
        let c = &sim.course;
        let here = |k: usize| sim.stopped() && k == sim.current;
        // The loop ends where it began.
        let round = usize::from(pick.key == "K2");
        c.stations[..c.stations.len() - round]
            .iter()
            .enumerate()
            .map(|(k, st)| Station { index: st.i, name: st.stop.name.clone(), here: here(k), by: self.by(pick, sim, st.i) })
            .collect()
    }
    fn by(&self, pick: &Pick, sim: &Simulation, i: usize) -> By {
        let name = &sim.plan.line.stops[i].name;
        let Some(b) = booking(pick, sim) else {
            let last = pick.key != "K2" && i == terminal(&sim.plan.line, pick.dir);
            return if !boardable(&pick.key, name) { By::Local } else if last { By::Next } else { By::Same };
        };
        if at_station(b, stop_number(pick, i)).is_some() || round_loop(pick, b, i).is_some() {
            return By::Same;
        }
        let passes = b.run.calls.iter().enumerate().any(|(j, c)| j > 0 && c.station == stop_number(pick, i) as f64 && c.arr == 0.);
        if passes || !boardable(&pick.key, name) { By::Local } else { By::Next }
    }
    /// The trip of a passenger who goes straight to the station with this
    /// `Station::index`: the train stands there with its doors open. It is the
    /// same train where that stops there, otherwise the next one of the line
    /// that does, and the one back from a terminus. `look` is what the
    /// passenger looks at now. None at the controls, or without such a train.
    pub fn go_to(&self, pick: &Pick, sim: &Simulation, index: usize, look: Look, preferences: Preferences, wall: f64) -> Option<(Pick, Game)> {
        if sim.mode != Mode::Ride || sim.derailment.is_some() || index >= sim.plan.line.stops.len() {
            return None;
        }
        let by = self.by(pick, sim, index);
        let mut to = Pick { index: network_index(pick, index), booking: None, ..pick.clone() };
        if by == By::Local && pick.key == "K9X" {
            // The local trains start one station farther out.
            to = Pick { key: "K9".into(), index: index + 1, ..to };
        }
        // The loop at Eungam is one way. Its stations have their numbers in the
        // network from a train that sets out from there.
        let turned = pick.key == "K6" && pick.dir < 0. && index < 6;
        if turned {
            to = Pick { index: 6 - index, dir: 1., ..to };
        }
        let ways = [to.dir, -to.dir];
        let mut found = vec![];
        if let Some(b) = booking(pick, sim) {
            let number = stop_number(pick, index);
            if let Some(same) = round_loop(pick, b, index) {
                found.push(Pick { booking: Some(same), ..to.clone() });
            }
            if let Some(same) = at_station(b, number).filter(|_| !turned) {
                found.push(Pick { booking: Some(same), ..to.clone() });
            }
            let when = b.run.calls.iter().find(|c| c.station == number as f64).map_or_else(|| sim.service_time() + sim.until(sim.course.travel_index(index)), |c| c.dep.max(c.arr));
            for dir in ways {
                let all = departures(&b.runs, &to.key, to.index, dir, b.day);
                let leaves = |b: &Booking| b.run.calls[b.at].dep;
                let goes = |b: &&Booking| calls_at(b, b.run.calls[b.at].station as usize) == Some(b.at);
                // The next one, or late in the evening the last one.
                let next = all.iter().filter(goes).find(|b| leaves(b) >= when).or_else(|| all.iter().filter(goes).next_back());
                found.extend(next.map(|b| Pick { dir, booking: Some(b.clone()), ..to.clone() }));
            }
        }
        // Without a timetable the way back starts at the terminus.
        found.extend(ways.map(|dir| Pick { dir, ..to.clone() }));
        let later = |game: &Game| match (&game.sim.plan.service, &sim.plan.service) {
            (Some(new), Some(_)) => new.start - sim.service_time(),
            _ => sim.until(sim.course.travel_index(index)),
        };
        found.into_iter().find_map(|to| {
            let mut game = self.depart(&to, Mode::Ride, preferences.clone(), wall, None).ok()?;
            let later = later(&game);
            game.take_over(sim, later, look);
            Some((to, game))
        })
    }
    /// The trip after one that has gone round the loop at Eungam: the same
    /// train is back at Eungam and leaves for Sinnae. None for any other end,
    /// and for a driver, whose trip ends there with its result.
    pub fn onward(&self, pick: &Pick, sim: &Simulation, look: Look, preferences: Preferences, wall: f64) -> Option<(Pick, Game)> {
        let round = pick.key == "K6" && pick.dir < 0. && sim.phase == Phase::End && sim.current_platform().i == 0;
        if !round || sim.mode != Mode::Ride || sim.derailment.is_some() {
            return None;
        }
        let booking = match &pick.booking {
            None => None,
            Some(b) => {
                let next = Booking { run: b.follower()?, at: 0, ..b.clone() };
                Some(calls_at(&next, EUNGAM).map(|at| Booking { at, ..next })?)
            }
        };
        let to = Pick { index: EUNGAM, dir: 1., booking, ..pick.clone() };
        let mut game = self.depart(&to, sim.mode, preferences, wall, None).ok()?;
        let wait = game.sim.plan.service.as_ref().map_or(0., |s| s.start - sim.service_time());
        if wait < 0. {
            game.sim.start_at(sim.service_time());
        }
        game.take_over(sim, wait.max(0.), look);
        // It is the same train, and still the same trip.
        game.sim.distance_travelled = sim.distance_travelled;
        game.sim.results = sim.results.clone();
        Some((to, game))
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
    use crate::game::{Action, Scene};
    use crate::scene::person::Controls;
    use crate::scene::world::view::Mode as View;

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
    fn going_back_keeps_the_settings_of_now() {
        let railway = Railway::open().unwrap();
        let mut game = depart(&railway, &pick(&railway, "K5", "광화문", 1.), None);
        game.stage = crate::game::Stage::On;
        game.sim.use_door();
        game.sim.step(4.5);
        game.sim.step(1.);
        game.sim.set_notch(3);
        for i in 1..=60 * 20 {
            game.frame(&mut Nowhere, f64::from(i) * 1000. / 60.);
        }
        let old = game.sim.environment_start;
        game.sim.derail(crate::simulation::Cause::Collision, 0, 1.);
        assert!(game.sim.derailment.is_some());
        let changed = Preferences { assist: true, time: "22:00".into(), ..game.preferences.clone() };
        game.apply_settings(&mut Nowhere, changed, 1.7e12);
        let start = game.sim.environment_start;
        assert_ne!(start, old);
        game.act(&mut Nowhere, Action::Rewind);
        assert!(game.sim.derailment.is_none() && game.sim.driver_assist);
        assert_eq!(game.sim.environment_start, start);
    }
    #[test]
    fn branching_off_is_neither_late_nor_a_new_trip_for_the_radio() {
        let railway = Railway::open().unwrap();
        let first = pick(&railway, "K1", "구로", 1.);
        let mut trip = depart(&railway, &first, None);
        trip.sim.elapsed = 1800.;
        trip.sim.radio.as_mut().unwrap().marks.answered = 4;
        let options = railway.branches(&first, &trip.sim);
        let to = options.iter().find(|b| b.key == "K1S").unwrap();
        let mut next = depart(&railway, &first.branch(to), Some(&trip.sim));
        assert_eq!(next.sim.timing().unwrap().late, Some(0.));
        next.sim.step(60.);
        let radio = next.sim.radio.as_ref().unwrap();
        assert_eq!(radio.marks.answered, 4);
        assert!(radio.log.iter().all(|l| l.kind != crate::drive::radio::Kind::Check));
    }
    #[test]
    fn branching_off_in_the_rain_counts_the_cars_of_the_new_train() {
        let railway = Railway::open().unwrap();
        let wet = Preferences { weather: crate::seoul::environment::Weather::Rain, ..Preferences::default() };
        let first = pick(&railway, "K2", "성수", 1.);
        let mut trip = railway.depart(&first, Mode::Drive, wet.clone(), 1.7e12, None).unwrap();
        trip.sim.adhesion.as_mut().unwrap().fallen = 3.25;
        let options = railway.branches(&first, &trip.sim);
        let to = options.iter().find(|b| b.key == "K2S").unwrap();
        let next = railway.depart(&first.branch(to), Mode::Drive, wet, 1.7e12, Some(&trip.sim)).unwrap();
        let rails = next.sim.adhesion.as_ref().unwrap();
        assert_eq!(rails.cars.len(), next.sim.course.line.train.count as usize);
        assert_eq!(rails.fallen, 3.25);
    }
    #[test]
    fn intercity_trains_follow_a_clock_set_on_the_way() {
        let railway = Railway::open().unwrap();
        let choice = pick(&railway, "Kc", "용산", 1.);
        let evening = Preferences { time: "20:00".into(), ..Preferences::default() };
        let mut set = depart(&railway, &choice, None);
        set.stage = crate::game::Stage::On;
        set.apply_settings(&mut Nowhere, evening.clone(), 1.7e12);
        let mut fresh = railway.depart(&choice, Mode::Drive, evening, 1.7e12, None).unwrap();
        let seen = |game: &mut Game| {
            let mut all = vec![];
            for _ in 0..60 {
                game.sim.step(30.);
                all.extend(game.sim.signals.as_ref().unwrap().guests(game.sim.service_time()));
            }
            all
        };
        assert_eq!(seen(&mut set), seen(&mut fresh));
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
