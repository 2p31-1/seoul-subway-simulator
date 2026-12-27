//! The mouse and the trackpad as a browser hands them to the page. The
//! window and the replays share it.
use crate::sim::native::Native;
use seoul_ui::interface::{Event, Phase};
use std::time::Instant;
use winit::event::{MouseButton, MouseScrollDelta};

/// Points for a notch of a wheel without fine steps, as in Chrome and Safari
/// on macOS (`kScrollbarPixelsPerCocoaTick`).
const NOTCH: f32 = 40.;

#[derive(Default)]
pub(super) struct Mouse {
    at: [f32; 2],
    /// Buttons which are down. Only the first of them begins something.
    held: Vec<MouseButton>,
    /// The last click on the scene, for a second one.
    clicked: Option<(Instant, [f32; 2])>,
    /// The pointer is not seen, so that nothing under it is meant.
    blind: bool,
    /// The view turns also without a button.
    free: bool,
}
/// Outside of everything.
const NOWHERE: [f32; 2] = [-1.; 2];
impl Mouse {
    fn point(&self, phase: Phase) -> Event {
        let [x, y] = self.at;
        Event::Point { phase, id: 1, x, y, touch: false }
    }
    pub fn moved(&mut self, game: &mut Native, at: [f32; 2]) {
        let from = std::mem::replace(&mut self.at, at);
        if !self.blind {
            game.event(self.point(Phase::Move));
        } else if self.free || !self.held.is_empty() {
            game.turn([at[0] - from[0], at[1] - from[1]].map(f64::from));
        }
    }
    /// The pointer is seen or not from now on, perhaps at another place.
    /// `free`: its way turns the view.
    pub fn seen(&mut self, game: &mut Native, seen: bool, free: bool, at: Option<[f32; 2]>) {
        self.at = at.unwrap_or(self.at);
        self.forget(game);
        self.clicked = None;
        (self.blind, self.free) = (!seen, free);
        game.event(if seen { self.point(Phase::Move) } else { Event::Leave });
    }
    pub fn down(&self) -> bool {
        !self.held.is_empty()
    }
    pub fn button(&mut self, game: &mut Native, button: MouseButton, down: bool) {
        let first = self.held.is_empty();
        self.held.retain(|b| *b != button);
        if down {
            self.held.push(button);
        }
        game.pressed = !self.held.is_empty();
        if self.blind {
            if button == MouseButton::Left && down && first {
                self.twice(game);
            }
            return;
        }
        match (button, down) {
            // Every button turns the view and moves the map, but only the
            // left one clicks.
            (MouseButton::Left, true) if first || game.over() => self.click(game),
            (_, true) if first => game.grasp(1, self.at),
            (MouseButton::Left, false) if game.over() => _ = game.event(self.point(Phase::Up)),
            (_, false) if !game.pressed => _ = game.event(self.point(Phase::Up)),
            _ => (),
        }
    }
    fn click(&mut self, game: &mut Native) {
        if game.event(self.point(Phase::Down)) {
            return;
        }
        self.twice(game);
    }
    /// The second click on the scene faces ahead again.
    fn twice(&mut self, game: &mut Native) {
        let [x, y] = self.at;
        let near = |p: [f32; 2]| (p[0] - x).hypot(p[1] - y) < 4.;
        if self.clicked.take().is_some_and(|(at, p)| at.elapsed().as_millis() < 500 && near(p)) {
            game.reset_view();
        } else {
            self.clicked = Some((Instant::now(), self.at));
        }
    }
    /// The window is no longer in front, and may not hear of a release.
    pub fn forget(&mut self, game: &mut Native) {
        self.held.clear();
        game.pressed = false;
    }
    fn aim(&self) -> [f32; 2] {
        if self.blind { NOWHERE } else { self.at }
    }
    pub fn wheel(&self, game: &mut Native, delta: MouseScrollDelta, scale: f64, shift: bool) {
        let [dx, dy] = match delta {
            MouseScrollDelta::LineDelta(x, y) => [x * NOTCH, y * NOTCH],
            MouseScrollDelta::PixelDelta(p) => {
                let p = p.to_logical::<f32>(scale);
                [p.x, p.y]
            }
        };
        // Down is positive in the interface and negative here.
        game.wheel(self.aim(), [-dx, -dy], shift);
    }
    /// Two fingers on the trackpad have grown apart by a share of their
    /// distance. Chrome makes 100 ln(scale) of it and calls it a wheel.
    pub fn pinch(&self, game: &mut Native, share: f64) {
        let scale = 1. + share;
        if scale > 0. {
            game.pinch(self.aim(), (-100. * scale.ln()) as f32);
        }
    }
}
