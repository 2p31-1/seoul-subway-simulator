//! The controls on top of the page thread, as long as the trip itself still
//! runs in the web code. It reads the trip as JSON, hides the controls of
//! the page and puts the native ones below what else the page shows. All of
//! this goes away with the page; nothing in `touch` knows of it.
use super::touch::{
    Command, Fly, Haptic, Kind, Part, Pointer, Screen, TouchHud, Way, haptic,
    trip::{self, Journey, Scene, Trip},
};
use crate::{
    canvas::surface::Surface,
    sim::page::Page,
    ui::{
        access::Element,
        event::{Comfort, Event},
        gesture,
        view::{self, Patch},
    },
};
use serde::Deserialize;

const SCRIPT: &str = include_str!("touch_link.js");
/// Numbers of elements beyond those of the document.
const ELEMENTS: u32 = 1 << 30;

#[derive(Deserialize)]
struct Read {
    version: u32,
    journey: Option<Journey>,
    trip: Trip,
    show: Scene,
    dialog: bool,
    /// The step of the controller which a finger has just reached.
    felt: Option<i32>,
}
pub struct Link {
    hud: TouchHud,
    surface: Surface,
    read: Option<(Read, Journey)>,
    /// A dialog or a menu of the page is open, or no trip runs.
    covered: bool,
    time: f64,
    size: (u32, u32),
    mouse: Option<(f32, f32)>,
    comfort: Comfort,
    felt: Option<Haptic>,
}

impl Link {
    /// None where the page keeps its own large controls.
    pub fn new(page: &Page, (width, height): (u32, u32), scale: f64, insets: Option<[f32; 4]>, comfort: Comfort) -> Result<Option<Self>, String> {
        let k = scale as f32;
        let (w, h) = (width as f32 / k, height as f32 / k);
        if insets.is_none() && !Screen::small(w, h) {
            return Ok(None);
        }
        page.run(SCRIPT)?;
        let screen = Screen { contrast: comfort.contrast, ..Screen::new(w, h, k, insets.unwrap_or_default()) };
        Ok(Some(Self {
            hud: TouchHud::new(screen, 0.),
            comfort,
            felt: None,
            surface: Surface::new(width as usize, height as usize),
            read: None,
            covered: true,
            time: 0.,
            size: (width, height),
            mouse: None,
        }))
    }
    /// The page shows its own controls again.
    pub fn close(self, page: &Page) -> Result<(), String> {
        page.run("for(const q of ['#heads-up','#hud-return']){const e=document.querySelector(q);if(e)e.style.visibility=''}")
    }

    /// Input in points. Returns whether the controls took it.
    pub fn event(&mut self, page: &Page, event: &Event) -> Result<bool, String> {
        let (kind, id, x, y) = match event {
            Event::Touch { phase, id, x, y, .. } => {
                let kind = match phase {
                    gesture::Phase::Down => Kind::Down,
                    gesture::Phase::Move => Kind::Move,
                    gesture::Phase::Up => Kind::Up,
                    gesture::Phase::Cancel => Kind::Cancel,
                };
                (kind, u64::from(*id) + 1, *x, *y)
            }
            Event::Pointer { event, x, y, .. } => {
                let at = (*x as f32, *y as f32);
                self.mouse = (*event != "pointerleave").then_some(at);
                let kind = match *event {
                    "pointerdown" => Kind::Down,
                    "pointermove" => Kind::Move,
                    "pointerup" => Kind::Up,
                    "pointercancel" => Kind::Cancel,
                    _ => return Ok(false),
                };
                (kind, 0, at.0, at.1)
            }
            Event::Blur | Event::Visible(false) => {
                self.hud.cancel();
                self.carry_out(page)?;
                return Ok(false);
            }
            _ => return Ok(false),
        };
        if self.covered && kind == Kind::Down {
            return Ok(false);
        }
        let Some((read, _)) = &self.read else {
            return Ok(false);
        };
        let taken = self.hud.pointer(&Pointer { kind, id, x, y, time: self.time }, &read.trip);
        self.carry_out(page)?;
        // The next event must see what this one did.
        self.refresh(page)?;
        Ok(taken)
    }
    fn carry_out(&mut self, page: &Page) -> Result<(), String> {
        for c in std::mem::take(&mut self.hud.commands) {
            let way = |w| if w == Way::Power { "'power'" } else { "'brake'" };
            let call = match c {
                Command::Notch(n) => format!("handle('notch',{n})"),
                Command::Hold(w) => format!("handle('press',{})", way(w)),
                Command::Step(w) => format!("handle('step',{})", way(w)),
                Command::Release => "handle('release')".into(),
                Command::EmergencyHint => "handle('hint','비상제동은 길게 누르거나 레버를 끝까지 당기세요.')".into(),
                Command::Fly(m, down) => {
                    let name = match m {
                        Fly::Forward => "forward",
                        Fly::Back => "back",
                        Fly::Left => "left",
                        Fly::Right => "right",
                        Fly::Up => "up",
                        Fly::Down => "down",
                        Fly::Crouch => "crouch",
                        Fly::Run => "fast",
                    };
                    format!("fly('{name}',{down})")
                }
                Command::Steer { key, x, y, left, back } => format!("steer({},{x},{y},{left:?},{back:?})", key as u32),
                Command::Tap(part) => match request(part) {
                    Some(call) => call,
                    None => continue,
                },
            };
            page.run(&format!("touchLink.run.{call}"))?;
        }
        Ok(())
    }
    fn refresh(&mut self, page: &Page) -> Result<(), String> {
        let known = self.read.as_ref().map_or(0, |r| r.0.version);
        let text = page.eval(&format!("touchLink.frame({known})"))?;
        if text.is_empty() {
            self.covered = true;
            return Ok(());
        }
        let mut read: Read = serde_json::from_str(&text).map_err(|e| format!("운행 값: {e}"))?;
        let journey = match read.journey.take() {
            Some(j) => {
                if known / 2 != read.version / 2 {
                    self.hud = TouchHud::new(self.hud.screen(), self.time);
                }
                j
            }
            None => self.read.take().expect("a known trip").1,
        };
        self.covered = read.dialog;
        self.felt = read.felt.map(haptic).or(self.felt);
        (self.hud.still, self.hud.steady) = (self.comfort.still, self.comfort.steady);
        self.hud.follow(read.trip.phase);
        self.hud.update(&journey, &read.trip, &read.show, self.time);
        self.read = Some((read, journey));
        Ok(())
    }

    /// After a step of the page: the parts of the picture which changed,
    /// in the order in which they belong on the texture.
    pub fn tick(&mut self, page: &Page, dt: f64, mut whole: Option<Patch>) -> Result<(Option<Patch>, Vec<Patch>), String> {
        self.time += dt * 1000.;
        self.refresh(page)?;
        self.carry_out(page)?;
        if self.covered && self.read.as_ref().is_none_or(|r| !r.0.dialog) {
            self.hud.blank();
        }
        let parts = self.hud.paint(&mut self.surface);
        if let Some(p) = &mut whole {
            below(&self.surface, p.rect, &mut p.pixels);
        }
        let more = view::with(|v| {
            let glass = v.glass().to_vec();
            let cut = |rect: &[i32; 4]| {
                let stride = v.surface.width * 4;
                let (a, b) = (rect[0] as usize * 4, rect[2] as usize * 4);
                let rows = rect[1] as usize..rect[3] as usize;
                let mut pixels: Vec<u8> = rows.flat_map(|y| &v.surface.pixels()[y * stride + a..y * stride + b]).copied().collect();
                below(&self.surface, *rect, &mut pixels);
                Patch { size: self.size, rect: *rect, pixels, glass: glass.clone() }
            };
            parts.iter().map(cut).collect()
        });
        Ok((whole, more))
    }
    pub fn set_comfort(&mut self, comfort: Comfort) {
        if comfort.contrast != self.comfort.contrast {
            self.hud.resize(Screen { contrast: comfort.contrast, ..self.hud.screen() });
        }
        self.comfort = comfort;
    }
    /// What the finger on the lever should feel, once.
    pub fn haptic(&mut self) -> Option<Haptic> {
        self.felt.take()
    }
    /// The mouse is over a button of the controls.
    pub fn points(&self) -> bool {
        let spot = self.mouse.filter(|_| !self.covered).and_then(|(x, y)| self.hud.at(x, y));
        spot.is_some_and(|s| s.enabled && s.part != Part::Panel)
    }
    pub fn elements(&self, out: &mut Vec<Element>) {
        if self.covered {
            return;
        }
        let spots = self.hud.spots().iter().filter(|s| !s.name.is_empty());
        out.extend(spots.map(|s| Element {
            id: ELEMENTS + s.number() % ELEMENTS,
            kind: "button",
            label: s.name.clone(),
            value: String::new(),
            rect: [s.area.x, s.area.y, s.area.w, s.area.h],
            disabled: !s.enabled,
            on: s.on == Some(true),
            hidden: false,
        }));
    }
}

/// Premultiplied pixels with the controls behind them.
fn below(controls: &Surface, rect: [i32; 4], pixels: &mut [u8]) {
    let stride = controls.width * 4;
    let wide = (rect[2] - rect[0]) as usize * 4;
    if wide == 0 {
        return;
    }
    for (i, row) in pixels.chunks_exact_mut(wide).enumerate() {
        let start = (rect[1] as usize + i) * stride + rect[0] as usize * 4;
        let under = &controls.pixels()[start..start + wide];
        for (p, q) in row.chunks_exact_mut(4).zip(under.chunks_exact(4)) {
            if q[3] == 0 || p[3] == 255 {
                continue;
            }
            let rest = 255 - u32::from(p[3]);
            for (a, b) in p.iter_mut().zip(q) {
                *a += ((u32::from(*b) * rest + 127) / 255) as u8;
            }
        }
    }
}

/// What the web game calls the function of a button.
fn request(part: Part) -> Option<String> {
    use Part::*;
    let name = match part {
        Stops => "line",
        Reverser(1) => "forward",
        Reverser(0) => "direction-neutral",
        Reverser(_) => "reverse",
        SwitchPower => "switch-power",
        SwitchSignal => "switch-signal",
        Door => "door",
        Ato => "ato",
        PreviousCar => "prev-car",
        NextCar => "next-car",
        Seat => "seat",
        Dispatch => "dispatch",
        SwapMode => "swap",
        AutoDoors => "door-auto",
        Headlight => "headlight",
        Foglight => "foglight",
        Wiper => "wiper",
        Assist => "assist",
        Regen => "regen",
        Pause => "pause",
        Rate => "speed",
        Map => "chart",
        Settings => "settings",
        Help => "help",
        Fullscreen => "full",
        HideInstruments | ShowInstruments => "hide",
        Sound => return Some("sound()".into()),
        ResetCamera => return Some("reset()".into()),
        Branch(i) => return Some(format!("branch({i})")),
        Part::View(v) => {
            let mode = match v {
                trip::View::Cab => "cab",
                trip::View::Passenger => "passenger",
                trip::View::Window => "window",
                trip::View::Exterior => "exterior",
                trip::View::Front => "front",
                trip::View::Drone => "drone",
                trip::View::Free => "free",
                trip::View::Glide => "glide",
                trip::View::Side => "side",
                trip::View::Top => "top",
                trip::View::Scene => "scene",
            };
            return Some(format!("view('{mode}')"));
        }
        Toggle(_) | Lever | Handle(_) | Fly(_) | Pace(_) | Panel => return None,
    };
    Some(format!("action('{name}')"))
}
