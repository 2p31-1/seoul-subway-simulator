//! Controls of phones, tablets and small windows: the scene fills the
//! display, readings are outlined text, and switches live in sheets which
//! open on demand. Behaviour and numbers are those of src/touch-hud.ts and
//! src/touch-hud.css; docs/mobile-immersive-ui.md explains the design.
//!
//! The application passes pointers to [`TouchHud::pointer`], calls
//! [`TouchHud::update`] after the simulation has moved, and carries out
//! [`TouchHud::commands`] in order. Times are in milliseconds of any clock
//! that never runs back.
mod draw;
pub mod frame;
pub(crate) mod guide;
mod icons;
pub mod lever;
pub(crate) mod orders;
pub mod pad;
pub mod reading;
#[cfg(all(test, target_os = "macos"))]
mod tests;
pub mod trip;

use crate::{
    canvas::{color::Color, surface::Surface},
    core::{
        motion::{SECONDS, Tints, bezier},
        pan::{self, Pan, Trace, pulls},
    },
};
pub use draw::Area;
pub use frame::{Cue, Fly, Part, Press, Screen, Sheet, Spot};
use frame::{Frame, Pose};
pub use lever::{EMERGENCY, Fit, Lever};
use lever::{BOTTOM, Pull};
use reading::Reading;
use std::collections::HashMap;
use trip::{Journey, Mode, Phase, Scene, Trip};

const LONG_PRESS: f64 = 300.;
/// Seconds for another colour of the knob.
const KNOB_TINT: f32 = 0.12;
const DETENT_HOLD: f64 = 180.;
const IDLE_AFTER: f64 = 4000.;
const SHEET_IDLE: f64 = 9000.;
/// Movement which still counts as a tap.
const SLACK: f32 = 8.;
const KNOB_GLIDE: f64 = 90.;
const PRESS: f64 = 160.;
/// Forward twice within this time runs, as with the key.
const TWICE: f64 = 320.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Power,
    Brake,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Move the controller to this step.
    Notch(i32),
    /// One step now, then repeat every 135 ms until `Release`.
    Hold(Way),
    Step(Way),
    Release,
    /// Explain that the emergency brake wants a long press.
    EmergencyHint,
    /// A button was tapped.
    Tap(Part),
    /// A key of the flying camera went down or up.
    Fly(Fly, bool),
    /// The finger which has pressed `key` on the pad of a person slides.
    /// `left` and `back` are those buttons: left, top, right and bottom.
    Steer { key: Fly, x: f32, y: f32, left: [f32; 4], back: [f32; 4] },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Down,
    Move,
    Up,
    Cancel,
}
#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    pub kind: Kind,
    pub id: u64,
    /// Points from the top left corner.
    pub x: f32,
    pub y: f32,
    pub time: f64,
}
/// Feedback for a new position of the controller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haptic {
    Step,
    Neutral,
    Emergency,
}
pub fn haptic(notch: i32) -> Haptic {
    match notch {
        EMERGENCY => Haptic::Emergency,
        0 => Haptic::Neutral,
        _ => Haptic::Step,
    }
}

struct Grip {
    id: u64,
    /// Where it came down, and where it is. See `TouchHud::along`.
    y: f32,
    last: f32,
    pull: Pull,
    press: Option<Press>,
    moved: bool,
    held: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum Due {
    Hold(Way),
    Emergency { held: bool },
}
/// A finger which is not on the lever.
struct Touch {
    id: u64,
    part: Option<Part>,
    x: f32,
    y: f32,
    /// It no longer taps.
    far: bool,
    /// Has the sheet, and whether it already pulls that along.
    holds: bool,
    pulls: bool,
    last: f32,
    trace: Trace,
}

pub struct TouchHud {
    screen: Screen,
    pose: Pose,
    frame: Frame,
    reading: Option<Reading>,
    painter: draw::Painter,
    grip: Option<Grip>,
    touches: Vec<Touch>,
    /// The open sheet while it is pulled or thrown.
    pan: Option<Pan>,
    /// When it last moved.
    moved: Option<f64>,
    /// Where and when the scene was last touched, until a finger leaves it.
    scene: Option<(f32, f32, f64)>,
    timer: Option<(f64, Due)>,
    idle: Option<f64>,
    closing: Option<f64>,
    /// Start and duration of the filling of the emergency button.
    arming: Option<f64>,
    /// Start of the knob's glide and where it began.
    glide: Option<(f64, f32)>,
    notch: f32,
    phase: Option<Phase>,
    /// Start of a button's way down or up, and how deep it was then.
    press: Option<(f64, f32, bool)>,
    /// Without animation, for people who asked the system for that.
    pub still: bool,
    /// Keep the labels: a screen reader is running.
    pub steady: bool,
    pub commands: Vec<Command>,
    /// When forward was last pressed.
    strode: f64,
    /// Colours of the buttons on their way: backgrounds, borders and ink.
    /// A part may be there twice, as the stops above and in the menu: the
    /// number tells which one it is.
    tints: Tints<(Part, usize, u8)>,
    last: f64,
}

impl TouchHud {
    pub fn new(screen: Screen, now: f64) -> Self {
        let mut hud = Self {
            screen,
            pose: Pose::default(),
            frame: Frame::default(),
            reading: None,
            painter: draw::Painter::default(),
            tints: Tints::default(),
            last: now,
            grip: None,
            touches: Vec::new(),
            pan: None,
            moved: None,
            scene: None,
            timer: None,
            idle: None,
            closing: None,
            arming: None,
            glide: None,
            notch: 0.,
            phase: None,
            press: None,
            still: false,
            steady: false,
            commands: Vec::new(),
            strode: f64::NEG_INFINITY,
        };
        // The first labels stand in for an introduction.
        hud.wake(now, 8000.);
        hud
    }
    /// Controls as new for the next trip. What is on the screen stays known,
    /// so that the next drawing removes it.
    pub fn renew(&mut self, now: f64) {
        let painter = std::mem::take(&mut self.painter);
        *self = Self { painter, still: self.still, steady: self.steady, ..Self::new(self.screen, now) };
    }
    pub fn resize(&mut self, screen: Screen) {
        self.screen = screen;
        self.painter.reset();
    }
    pub fn screen(&self) -> Screen {
        self.screen
    }
    /// The size and the place of the lever, and the size of the buttons to
    /// walk and fly.
    pub fn fit(&mut self, lever: Fit, pad: f32) {
        if lever.pull_power != self.screen.lever.pull_power && self.grip.is_some() {
            // What the finger does would mean something else.
            self.cancel();
        }
        (self.screen.lever, self.screen.pad) = (lever, pad);
    }
    /// Show names and secondary readings for a moment after a tap.
    fn wake(&mut self, now: f64, ms: f64) {
        self.pose.awake = true;
        self.idle = Some(now + ms);
    }
    /// A finger came down on something that lies over the controls, such as
    /// the list of the stops. It wakes them as well.
    pub fn touched(&mut self, now: f64) {
        self.wake(now, IDLE_AFTER);
        if self.closing.is_some() {
            self.closing = Some(now + SHEET_IDLE);
        }
    }
    /// Everything which can be touched, the topmost last.
    pub fn spots(&self) -> &[Spot] {
        &self.frame.spots
    }
    /// The lines outside of the buttons.
    pub fn texts(&self) -> Vec<(String, draw::Area)> {
        self.frame.texts()
    }
    /// Where buttons and words are, for what is drawn around them.
    pub fn taken(&self) -> impl Iterator<Item = draw::Area> {
        self.frame.spots.iter().map(|s| s.area).chain(self.frame.draws.iter().filter_map(|d| d.line()))
    }
    /// The topmost of them at a point.
    pub fn at(&self, x: f32, y: f32) -> Option<&Spot> {
        self.frame.at(x, y)
    }
    /// The names and secondary readings are shown.
    pub fn awake(&self) -> bool {
        self.pose.awake
    }
    /// Whether a finger has the lever and whether the emergency brake waits
    /// for it, for comparisons.
    pub fn grip(&self) -> [bool; 2] {
        [self.pose.gripped, self.arming.is_some()]
    }
    pub fn sheet(&self) -> Option<Sheet> {
        self.pose.sheet
    }
    /// Next time at which `update` has work without any new input.
    pub fn due(&self, now: f64) -> Option<f64> {
        let moving = !self.still && (self.arming.is_some() || self.glide.is_some() || self.press.is_some());
        let soon = (moving || self.pan.is_some() || self.moved.is_some()).then_some(now);
        [self.timer.map(|t| t.0), self.idle, self.closing, soon].into_iter().flatten().reduce(f64::min)
    }

    /// Returns whether the controls use this pointer. All others move the
    /// camera. A pointer keeps its owner from press to release.
    pub fn pointer(&mut self, e: &Pointer, t: &Trip) -> bool {
        // Held for long enough before this, though no frame has come since.
        if e.kind != Kind::Cancel && self.grip.as_ref().is_some_and(|g| g.id == e.id) {
            self.run_hold(e.time);
        }
        match e.kind {
            Kind::Down => self.down(e, t),
            Kind::Move => {
                if self.grip.as_ref().is_some_and(|g| g.id == e.id) {
                    self.drag(e, t);
                    return true;
                }
                self.slide(e)
            }
            Kind::Up | Kind::Cancel => {
                if self.grip.as_ref().is_some_and(|g| g.id == e.id) {
                    if e.kind == Kind::Up { self.drop() } else { self.cancel() }
                    return true;
                }
                self.lift(e)
            }
        }
    }
    fn down(&mut self, e: &Pointer, t: &Trip) -> bool {
        // A lost release must not leave an old finger behind.
        self.touches.retain(|f| f.id != e.id);
        let spot = self.frame.at(e.x, e.y).map(|s| (s.part, s.enabled, s.sheet));
        let part = spot.map(|s| s.0);
        let mut finger = Touch { id: e.id, part, x: e.x, y: e.y, far: false, holds: false, pulls: false, last: e.y, trace: Trace::new(e.time, e.y) };
        let room = self.frame.room();
        if let Some(pan) = self.pan.as_mut().filter(|_| spot.is_some_and(|s| s.2 || s.0 == Part::Panel)) {
            // Touching a sheet which moves stops it, and presses nothing.
            (finger.holds, finger.far) = (true, true);
            if !pan.held() {
                pan.catch(room);
            }
            self.touches.iter_mut().for_each(|f| (f.holds, f.pulls) = (false, false));
        }
        let Some((part, enabled, inside)) = spot else {
            self.open(None, e.time, SHEET_IDLE);
            self.touches.push(finger);
            self.scene = Some((e.x, e.y, e.time));
            return false;
        };
        // Waking adds a line above these. Do not move one out from under a
        // tap.
        // In a sheet the same buttons stay where they are.
        if inside || !Self::loose(part) {
            self.wake(e.time, IDLE_AFTER);
        }
        if self.closing.is_some() {
            self.closing = Some(e.time + SHEET_IDLE);
        }
        match part {
            Part::Lever | Part::Handle(_) => {
                if self.grip.is_none() {
                    self.grab(e, part, t);
                } else {
                    // A second finger on the lever does nothing.
                    self.touches.push(Touch { part: Some(Part::Panel), ..finger });
                }
                return true;
            }
            Part::Fly(Fly::Run) => self.run(!self.pose.running),
            Part::Fly(m) => {
                self.commands.push(Command::Fly(m, true));
                if m == Fly::Forward {
                    if e.time - self.strode < TWICE {
                        self.run(true);
                    }
                    self.strode = e.time;
                }
            }
            _ => (),
        }
        if enabled && !finger.far {
            let deep = if self.pose.pressed == Some(part) { self.pose.sink } else { 0. };
            self.pose.pressed = Some(part);
            self.press = Some((e.time, deep, true));
        }
        self.touches.push(finger);
        true
    }
    fn run(&mut self, on: bool) {
        if std::mem::replace(&mut self.pose.running, on) != on {
            self.commands.push(Command::Fly(Fly::Run, on));
        }
    }
    /// Something lies over the controls or takes the window, and the trip
    /// forgets what was held.
    pub fn halt(&mut self) {
        self.run(false);
    }
    /// Buttons of the column which grows with the labels.
    fn loose(part: Part) -> bool {
        use Part::*;
        matches!(
            part,
            Reverser(_) | SwitchPower | SwitchSignal | Door | Ato | Fly(_) | Pace(_) | ResetCamera | Branch(_)
                | PreviousCar | NextCar | Seat | Panel
        )
    }
    fn slide(&mut self, e: &Pointer) -> bool {
        let inside = self.frame.spots.iter().find(|s| s.part == Part::Panel).map(|s| s.area);
        let Some(f) = self.touches.iter_mut().find(|f| f.id == e.id) else {
            return false;
        };
        if f.part.is_none() {
            return false;
        }
        if let Some(Part::Fly(key)) = f.part.filter(|p| matches!(p, Part::Fly(m) if walks(*m))) {
            let edges = |key| {
                let a = self.frame.spots.iter().find(|s| s.part == Part::Fly(key))?.area;
                Some([a.x, a.y, a.x + a.w, a.y + a.h])
            };
            if let (Some(left), Some(back)) = (edges(Fly::Left), edges(Fly::Back)) {
                self.commands.push(Command::Steer { key, x: e.x, y: e.y, left, back });
            }
            return true;
        }
        let in_sheet = self.pose.sheet.is_some() && inside.is_some_and(|a| a.contains(f.x, f.y));
        let room = self.frame.room();
        f.trace.add(e.time, e.y);
        if f.pulls {
            if let Some(pan) = &mut self.pan {
                pan.drag(f.last - e.y, room);
                self.pose.scroll = pan.at();
            }
            self.closing = Some(e.time + SHEET_IDLE);
        } else if let Some(by) = pulls(e.x - f.x, e.y - f.y).filter(|_| in_sheet && room.range > 0.) {
            (f.far, f.holds, f.pulls, f.last) = (true, true, true, e.y);
            self.closing = Some(e.time + SHEET_IDLE);
            self.press = Some((e.time, self.pose.sink, false));
            let id = f.id;
            let pan = self.pan.get_or_insert_with(|| Pan::hold(self.pose.scroll, room));
            if !pan.held() {
                pan.catch(room);
            }
            pan.drag(-by, room);
            self.pose.scroll = pan.at();
            for f in self.touches.iter_mut().filter(|f| f.id != id) {
                (f.holds, f.pulls) = (false, false);
            }
            return true;
        }
        f.last = e.y;
        true
    }
    fn lift(&mut self, e: &Pointer) -> bool {
        let Some(i) = self.touches.iter().position(|f| f.id == e.id) else {
            return false;
        };
        let f = self.touches.remove(i);
        if let Some(pan) = self.pan.as_mut().filter(|_| f.holds) {
            let speed = if e.kind == Kind::Up && f.pulls { f.trace.speed() } else { 0. };
            pan.throw(speed, self.frame.room());
        }
        if self.pose.pressed == f.part && f.part.is_some() {
            self.press = Some((e.time, self.pose.sink, false));
        }
        let Some(part) = f.part else {
            // The last one which came tells whether it was a tap, also if
            // another one leaves.
            if e.kind == Kind::Up
                && let Some((x, y, time)) = self.scene.take()
                && (e.x - x).hypot(e.y - y) < 9.
                && e.time - time < 300.
            {
                self.wake(e.time, IDLE_AFTER);
            }
            return false;
        };
        if let Part::Fly(m) = part {
            if m == Fly::Run {
                return true;
            }
            self.commands.push(Command::Fly(m, false));
            // Whoever stops walks the next time.
            if walks(m) && !self.touches.iter().any(|f| matches!(f.part, Some(Part::Fly(m)) if walks(m))) {
                self.run(false);
            }
            return true;
        }
        let hit = self.frame.at(e.x, e.y).filter(|s| s.part == part && s.enabled).map(|s| s.sheet);
        if let Some(inside) = hit.filter(|_| e.kind == Kind::Up && !f.far) {
            self.activate(part, inside, e.time);
        }
        true
    }
    /// Activate a button, by a finger, a key or assistive technology.
    pub fn tap(&mut self, part: Part, now: f64) {
        let inside = self.frame.spots.iter().any(|s| s.part == part && s.sheet);
        self.activate(part, inside, now);
    }
    /// `inside`: it is in the open sheet.
    fn activate(&mut self, part: Part, inside: bool, now: f64) {
        match part {
            Part::Toggle(sheet) => {
                let open = self.pose.sheet == Some(sheet);
                self.open((!open).then_some(sheet), now, SHEET_IDLE);
                return;
            }
            Part::TopicPage => {
                self.turn(now);
                return;
            }
            Part::Fly(Fly::Run) => {
                self.run(!self.pose.running);
                return;
            }
            Part::Panel | Part::Lever => return,
            Part::Handle(press) => {
                // Without a finger on the lever each activation is one step.
                self.commands.push(match press {
                    Press::Power => Command::Step(Way::Power),
                    Press::Brake => Command::Step(Way::Brake),
                    Press::Neutral => Command::Notch(0),
                    Press::Emergency => Command::Notch(EMERGENCY),
                });
                return;
            }
            Part::View(_) | Part::Dispatch => self.open(Some(Sheet::Views), now, 3200.),
            Part::Sound | Part::Rate => (),
            _ if inside && matches!(self.pose.sheet, Some(Sheet::Menu | Sheet::Radio)) => self.open(None, now, SHEET_IDLE),
            _ => (),
        }
        self.commands.push(Command::Tap(part));
    }
    /// Which page of the list for the control room is open: that of the
    /// reports, or not.
    pub fn talking(&self) -> Option<bool> {
        (self.pose.sheet == Some(Sheet::Radio)).then_some(self.pose.reports)
    }
    /// To the other page of that list.
    pub fn turn(&mut self, now: f64) {
        let reports = !self.pose.reports;
        self.open(Some(Sheet::Radio), now, SHEET_IDLE);
        (self.pose.reports, self.pose.scroll, self.pan) = (reports, 0., None);
    }
    fn open(&mut self, sheet: Option<Sheet>, now: f64, ms: f64) {
        if self.pose.sheet != sheet {
            (self.pose.scroll, self.pan, self.moved) = (0., None, None);
            self.pose.reports = false;
        }
        self.pose.sheet = sheet;
        self.closing = sheet.map(|_| now + ms);
    }

    /// The height of a finger, which grows toward the brake.
    fn along(&self, e: &Pointer) -> f32 {
        if self.screen.lever.pull_power { -e.y } else { e.y }
    }
    fn grab(&mut self, e: &Pointer, part: Part, t: &Trip) {
        let press = if let Part::Handle(p) = part { Some(p) } else { None };
        let y = self.along(e);
        self.grip = Some(Grip {
            id: e.id,
            y,
            last: y,
            pull: Pull::new(if t.ato { 0 } else { t.notch }, y),
            press,
            moved: false,
            held: false,
        });
        self.pose.gripped = true;
        let due = match press {
            Some(Press::Power) => Due::Hold(Way::Power),
            Some(Press::Brake) => Due::Hold(Way::Brake),
            Some(Press::Emergency) => {
                self.arming = Some(e.time);
                Due::Emergency { held: true }
            }
            _ => return,
        };
        self.timer = Some((e.time + LONG_PRESS, due));
    }
    fn drag(&mut self, e: &Pointer, t: &Trip) {
        let step = Lever::new(&self.screen, false).step;
        let y = self.along(e);
        let grip = self.grip.as_mut().unwrap();
        grip.last = y;
        let dy = y - grip.y;
        if grip.held {
            // A thumb that rested first can still pull. Stop repeating and
            // carry on from the step it reached.
            if dy.abs() < SLACK {
                return;
            }
            (grip.held, grip.moved) = (false, true);
            grip.pull = Pull::new(t.notch, y);
            self.commands.push(Command::Release);
            return;
        }
        if !grip.moved {
            if dy.abs() < SLACK {
                return;
            }
            grip.moved = true;
            self.timer = None;
            self.arming = None;
        }
        let before = grip.pull.past;
        grip.pull.to(y, e.time, step);
        let (next, past) = (grip.pull.notch, grip.pull.past);
        if past != before {
            self.arming = past.then_some(e.time);
            self.timer = past.then_some((e.time + DETENT_HOLD, Due::Emergency { held: false }));
        }
        if next != t.notch {
            self.commands.push(Command::Notch(next));
        }
    }
    fn drop(&mut self) {
        let Some(grip) = &self.grip else { return };
        let (press, tap) = (grip.press, !grip.moved && !grip.held);
        self.cancel();
        if !tap {
            return;
        }
        match press {
            Some(Press::Power) => self.commands.push(Command::Step(Way::Power)),
            Some(Press::Brake) => self.commands.push(Command::Step(Way::Brake)),
            Some(Press::Neutral) => self.commands.push(Command::Notch(0)),
            Some(Press::Emergency) => self.commands.push(Command::EmergencyHint),
            None => (),
        }
    }
    /// Let go of the lever where it is, as when the application becomes
    /// inactive.
    pub fn cancel(&mut self) {
        self.timer = None;
        self.grip = None;
        self.arming = None;
        self.pose.gripped = false;
        self.commands.push(Command::Release);
    }
    /// An arrival, a missed stop and locked doors end what a finger was doing.
    /// For trips which tell only their phase. Others call [`Self::cancel`] at
    /// these events: back behind the mark a train comes to the same phase
    /// without one.
    pub fn follow(&mut self, phase: Phase) {
        let ends = matches!(phase, Phase::Stopped | Phase::Missed | Phase::Closed);
        if self.phase.replace(phase).is_some_and(|p| p != phase) && ends {
            self.cancel();
        }
    }
    /// Run what is due before the next update. Returns when the lever asked
    /// for something.
    pub fn elapse(&mut self, now: f64) -> Option<f64> {
        let at = self.timer.map(|t| t.0).filter(|&at| at <= now);
        self.run_timers(now);
        at
    }
    fn run_hold(&mut self, now: f64) {
        if let Some((at, due)) = self.timer
            && at <= now
        {
            self.timer = None;
            let held = !matches!(due, Due::Emergency { held: false });
            if let Some(g) = self.grip.as_mut().filter(|_| held) {
                g.held = true;
            }
            match due {
                Due::Hold(way) => self.commands.push(Command::Hold(way)),
                Due::Emergency { .. } => {
                    self.arming = None;
                    if let Some(g) = &mut self.grip {
                        g.pull.stop(g.last);
                    }
                    self.commands.push(Command::Notch(EMERGENCY));
                }
            }
        }
    }
    fn run_timers(&mut self, now: f64) {
        self.run_hold(now);
        if self.idle.is_some_and(|at| at <= now) && !self.steady {
            self.idle = None;
            self.pose.awake = false;
        }
        if self.closing.is_some_and(|at| at <= now) {
            self.open(None, now, SHEET_IDLE);
        }
    }

    /// Read the trip, run the timers and lay everything out again.
    pub fn update(&mut self, j: &Journey, t: &Trip, scene: &Scene, now: f64) {
        self.run_timers(now);
        if self.pose.sheet == Some(Sheet::Radio) && t.talk.is_none() {
            self.open(None, now, SHEET_IDLE);
        }
        // An open cab sheet holds every switch, so nothing is left beneath.
        let cab = self.pose.sheet == Some(Sheet::Cab);
        for cue in Cue::ALL {
            let here = self.pose.cues.contains(&cue);
            let due = !cab && cue.due(t, scene);
            if due && !here {
                self.pose.cues.push(cue);
            } else if here && !due {
                self.pose.cues.retain(|&c| c != cue);
            }
        }
        if !scene.view.person() {
            self.halt();
        }
        if t.mode == Mode::Ride && self.grip.is_some() {
            self.cancel();
        }
        self.pose.arming = self.arming.map(|from| if self.still { 1. } else { ((now - from) / 300.).clamp(0., 1.) as f32 });
        let notch = if t.notch == EMERGENCY { BOTTOM - 2 } else { t.notch } as f32;
        if self.reading.is_none() || self.still {
            (self.pose.knob, self.glide) = (notch, None);
        } else if notch != self.notch {
            self.glide = Some((now, self.pose.knob));
        }
        self.notch = notch;
        if let Some((from, start)) = self.glide {
            let p = ((now - from) / KNOB_GLIDE).min(1.) as f32;
            self.pose.knob = start + (notch - start) * ease_out(p);
            if p >= 1. {
                self.glide = None;
            }
        }
        if let Some((from, deep, down)) = self.press {
            let p = if self.still { 1. } else { ((now - from) / PRESS).clamp(0., 1.) as f32 };
            let to = if down { 1. } else { 0. };
            self.pose.sink = deep + (to - deep) * ease(p);
            if p >= 1. {
                self.press = None;
                self.pose.pressed = self.pose.pressed.filter(|_| down);
            }
        }
        if let Some(pan) = &mut self.pan {
            let goes_on = pan.step((now - self.last).clamp(0., 100.), self.frame.room());
            self.pose.scroll = pan.at();
            self.pan = self.pan.take().filter(|_| goes_on);
            self.moved = Some(now);
        }
        self.pose.bar = self.moved.map_or(0., |t| pan::bar_fades(now - t));
        self.moved = self.moved.filter(|_| self.pose.bar > 0.);
        let reading = reading::read(j, t, scene);
        self.frame = frame::build(&self.screen, j, t, scene, &reading, &self.pose);
        self.tint(now);
        if self.pan.is_none() {
            self.pose.scroll = self.pose.scroll.min(self.frame.overflow);
        }
        self.reading = Some(reading);
    }
    /// Buttons and the knob take the colours of a new state within a moment.
    fn tint(&mut self, now: f64) {
        let seconds = ((now - self.last) / 1000.).clamp(0., 0.1) as f32;
        self.last = now;
        if self.still {
            return self.tints.clear();
        }
        self.tints.step(seconds);
        self.tints.begin();
        let Frame { draws, spots, knob, .. } = &mut self.frame;
        if let Some((_, _, c)) = knob.and_then(|k| ink(&mut draws[k]))
            && let Some(now) = self.tints.follow((Part::Lever, 0, 0), vec![*c], KNOB_TINT)
        {
            *c = now[0];
        }
        // Whatever has its middle in a button belongs to it.
        let mut owned: Vec<Vec<usize>> = vec![Vec::new(); spots.len()];
        for (k, d) in draws.iter_mut().enumerate() {
            if let Some((_, (x, y), _)) = ink(d)
                && let Some(i) = spots.iter().rposition(|s| s.area.contains(x, y))
            {
                owned[i].push(k);
            }
        }
        let mut count: HashMap<Part, usize> = HashMap::new();
        for (spot, owned) in spots.iter().zip(owned) {
            let nth = count.entry(spot.part).or_default();
            let which = *nth;
            *nth += 1;
            // The next stop never changes the colours of its button. What it
            // shows does, and has no transition.
            if matches!(spot.part, Part::Panel | Part::Lever | Part::Handle(_) | Part::Stops) {
                continue;
            }
            // Icons of the colour of the letters follow these, others change
            // at once.
            let mut wanted: [Option<Color>; 3] = [None; 3];
            let mut letters = false;
            for &k in &owned {
                let text = matches!(draws[k], draw::Draw::Text { .. });
                // Small boxes are signs and bars in the button, not its own
                // background.
                let small = match &draws[k] {
                    draw::Draw::Fill(a, ..) | draw::Draw::Ring(a, ..) => a.w < spot.area.w / 2. || a.h < spot.area.h / 2.,
                    _ => false,
                };
                if small {
                    continue;
                }
                if let Some((kind, _, c)) = ink(&mut draws[k]) {
                    if kind == 2 && text && !letters {
                        (letters, wanted[2]) = (true, Some(*c));
                    }
                    wanted[kind].get_or_insert(*c);
                }
            }
            for (kind, wanted) in wanted.into_iter().enumerate() {
                let Some(wanted) = wanted else { continue };
                let Some(now) = self.tints.follow((spot.part, which, kind as u8), vec![wanted], SECONDS) else { continue };
                for &k in &owned {
                    if let Some((of, _, c)) = ink(&mut draws[k])
                        && of == kind
                        && *c == wanted
                    {
                        *c = now[0];
                    }
                }
            }
        }
        self.tints.end();
    }
    /// Show nothing until the next update.
    pub fn blank(&mut self) {
        self.frame = Frame::default();
    }
    /// Draw what changed. Returns the parts in pixels: left, top, right,
    /// bottom.
    pub fn paint(&mut self, surface: &mut Surface) -> Vec<[i32; 4]> {
        self.painter.paint(&self.frame.draws, (self.screen.scale, self.screen.grid()), surface)
    }
}

/// The four directions of the pad.
fn walks(m: Fly) -> bool {
    matches!(m, Fly::Forward | Fly::Back | Fly::Left | Fly::Right)
}
/// Colour of a background (0), a border (1), or a text or icon (2), with the
/// middle of the drawing.
fn ink(d: &mut draw::Draw) -> Option<(usize, (f32, f32), &mut Color)> {
    let middle = |a: &draw::Area| (a.x + a.w / 2., a.y + a.h / 2.);
    Some(match d {
        draw::Draw::Fill(a, _, c) => (0, middle(a), c),
        draw::Draw::Ring(a, _, _, c) => (1, middle(a), c),
        draw::Draw::Icon { area, color, .. } => (2, middle(area), color),
        draw::Draw::Text { label, x, y, color, .. } => (2, (*x + label.width / 2., *y - label.ascent + label.height / 2.), color),
        _ => return None,
    })
}

fn ease_out(x: f32) -> f32 {
    bezier([0., 0., 0.58, 1.], x)
}
fn ease(x: f32) -> f32 {
    bezier([0.25, 0.1, 0.25, 1.], x)
}

/// Share of the display in which the scene can be seen: the mean
/// transparency, as scripts/seoul/check-immersion.mjs measures it.
pub fn visible_share(surface: &Surface) -> f64 {
    let pixels = surface.pixels().chunks_exact(4);
    let n = pixels.len() as f64;
    1. - pixels.map(|p| f64::from(p[3])).sum::<f64>() / 255. / n
}
