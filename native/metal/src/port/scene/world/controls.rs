//! What `Game` asks of the scene, passed on to the world and the renderer
//! it is drawn by.
use super::RailWorld;
use super::view::{Mode, Post};
use crate::drive::wiper::Speed;
use crate::game::Scene;
use crate::model::SceneSink;
use crate::scene::person::Controls;
use crate::seoul::environment::Preferences;
use crate::simulation::{Cause, Simulation};

pub struct Stagehand<'a> {
    pub world: &'a mut RailWorld,
    pub sink: &'a mut dyn SceneSink,
    /// Wait for everything that comes into view.
    pub complete: bool,
}
impl Scene for Stagehand<'_> {
    fn paused_trains(&self) -> Option<&super::trains::OtherTrains> {
        Some(&self.world.others)
    }
    fn mode(&self) -> Mode {
        self.world.view.mode
    }
    fn car(&self) -> usize {
        self.world.view.car
    }
    fn sitting(&self) -> bool {
        self.world.view.sitting
    }
    fn switch_to(&mut self, sim: &Simulation, mode: Mode) {
        self.world.switch_to(sim, mode, self.sink);
    }
    fn reset(&mut self, sim: &Simulation) {
        self.world.reset(sim);
    }
    fn passenger_choice(&mut self, sim: &Simulation, car: usize, sitting: bool) {
        self.world.passenger_choice(sim, car, sitting, self.sink);
    }
    fn focus_dispatch(&mut self, _: &Simulation) {
        self.world.focus_dispatch();
    }
    fn move_flight(&mut self, dt: f64, held: Controls) {
        self.world.move_flight(dt, held);
        self.world.board(self.sink);
    }
    fn set_flight(&mut self, times: f64) {
        self.world.view.flight.person.set_flight(times);
    }
    fn move_cab(&mut self, metres: f64) {
        self.world.move_cab(metres);
    }
    fn turn_head(&mut self, left: f64, up: f64) {
        self.world.view.turn_head(left, up);
    }
    fn zoom(&mut self, amount: f64) {
        self.world.zoom(amount);
    }
    fn walk(&mut self, forward: f64, across: f64) {
        self.world.walk(forward, across);
    }
    fn walkable(&self) -> bool {
        self.world.view.mode.riding()
    }
    fn stroll(&mut self, dt: f64, forward: f64, right: f64, fast: bool) {
        self.world.stroll(dt, forward, right, fast, self.sink);
    }
    fn pace(&mut self, dt: f64, forward: f64, right: f64, fast: bool) {
        self.world.pace_about(dt, forward, right, fast);
    }
    fn sit_down(&mut self) {
        self.world.sit_down();
    }
    fn sit_anew(&mut self) -> bool {
        self.world.sit_anew()
    }
    fn post(&self) -> Post {
        self.world.view.post()
    }
    fn take_post(&mut self, post: Post) {
        self.world.take_post(post);
    }
    fn settle(&mut self) -> Option<bool> {
        Some(self.world.settle())
    }
    fn whereabouts(&self) -> Option<[f64; 2]> {
        self.world.view.whereabouts()
    }
    fn put(&mut self, at: [f64; 2]) {
        self.world.put(at);
    }
    fn land(&mut self, sim: &Simulation) {
        self.world.land(sim);
    }
    fn wiper(&mut self, turn: bool) -> Speed {
        self.world.wiper(turn)
    }
    fn render(&mut self, sim: &Simulation, preferences: &Preferences, now: f64, unloading: f64) {
        self.world.render(sim, preferences, now, unloading, self.complete, self.sink);
    }
    fn check_contact(&mut self, sim: &mut Simulation) {
        if let Some(hit) = self.world.contact(sim) {
            sim.derail(Cause::Collision, hit.car, hit.side);
        }
    }
    fn crash(&mut self, sim: &mut Simulation) {
        self.world.crash(sim, self.sink);
    }
    fn restore(&mut self) {
        self.world.restore(self.sink);
    }
    fn update_settings(&mut self) {
        self.world.update_settings();
    }
}
