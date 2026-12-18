//! src/scene/board.ts
use super::materials::Surfaces;
use super::platform_screens::PlatformScreen;
use crate::course::{Course, Platform};
use crate::three::CanvasRenderingContext2D as Ctx;
use std::rc::Rc;

pub struct StationBoard {
    screen: PlatformScreen,
}
impl StationBoard {
    pub fn new(course: &Rc<Course>, st: &Platform, korail: bool) -> Self {
        Self { screen: PlatformScreen::new(course, st, korail) }
    }
    pub fn paint(&self, _p: &Ctx) {
        todo!()
    }
    pub fn update(&self, _sim: &BoardInput, _kit: &Surfaces, _key: &str) {
        todo!()
    }
}
/// What the board reads from the simulation.
pub struct BoardInput {}
