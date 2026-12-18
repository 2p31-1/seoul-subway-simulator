//! Fingers on the page. A browser turns them into pointer events or into
//! scrolling before the page sees them; this does the same for the native
//! page. It knows the laid-out page only, not what runs it.
use super::{
    css::Pseudo,
    dom::Id,
    event::Event,
    page::Page,
    style::Overflow,
    view::View,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
    Cancel,
}

/// CSS pixels a finger may wander before it scrolls, as in UIScrollView.
const SLOP: f32 = 10.;
/// UIScrollView.DecelerationRate.normal, per millisecond.
const DECAY: f32 = 0.998;
/// Pixels per millisecond.
const REST: f32 = 0.02;
/// Only the last part of a drag decides how fast the content is thrown.
const RECENT: f64 = 0.1;

struct Finger {
    id: u32,
    start: [f32; 2],
    at: [f32; 2],
    /// Scroll container and the directions it can move in.
    area: Option<(Id, [bool; 2])>,
    scrolling: bool,
    /// It only stopped moving content.
    consumed: bool,
    trace: Vec<(f64, [f32; 2])>,
}

#[derive(Default)]
pub struct Touches {
    fingers: Vec<Finger>,
    /// Content which still moves: container and velocity.
    thrown: Option<(Id, [f32; 2])>,
}

/// Nearest container a finger can scroll. `touch-action: none` on the way
/// there leaves the gesture to the page.
fn area(page: &Page, id: Id) -> Option<(Id, [bool; 2])> {
    let mut at = Some(id);
    while let Some(n) = at {
        if let Some(&i) = page.tree.by_node.get(&(n, Pseudo::None)) {
            let style = &page.tree.boxes[i].style;
            let range = page.scroll_range(i);
            let can = [
                style.overflow[0] == Overflow::Scroll && range.0 > 0.5,
                style.overflow[1] == Overflow::Scroll && range.1 > 0.5,
            ];
            if style.no_pan {
                return None;
            }
            if can[0] || can[1] {
                return Some((n, can));
            }
        }
        at = page.dom.parent(n);
    }
    None
}

/// Whether anything moved.
fn shift(page: &mut Page, id: Id, by: [f32; 2]) -> bool {
    let offset = |p: &Page| p.dom.as_element(id).map_or((0., 0.), |e| e.scroll);
    let before = offset(page);
    page.scroll_to(id, Some(before.0 + by[0]), Some(before.1 + by[1]));
    offset(page) != before
}

impl Touches {
    fn pointer(event: &'static str, id: u32, [x, y]: [f32; 2]) -> Event {
        Event::Pointer {
            event,
            x: f64::from(x),
            y: f64::from(y),
            buttons: u8::from(matches!(event, "pointerdown" | "pointermove")),
            id,
            kind: "touch",
        }
    }

    /// Events for the page, after scrolling what a finger moves.
    pub fn touch(&mut self, view: &mut View, phase: Phase, id: u32, at: [f32; 2], seconds: f64) -> Vec<Event> {
        let found = self.fingers.iter().position(|f| f.id == id);
        match (phase, found) {
            (Phase::Down, None) => {
                let hit = view.hit(at[0], at[1]);
                let area = hit.and_then(|hit| area(&view.page, hit));
                // Touching moving content stops it and does nothing else.
                let consumed = self.thrown.take().is_some_and(|t| area.is_some_and(|a| a.0 == t.0));
                self.fingers.push(Finger {
                    id,
                    start: at,
                    at,
                    area,
                    scrolling: consumed,
                    consumed,
                    trace: vec![(seconds, at)],
                });
                if consumed { Vec::new() } else { vec![Self::pointer("pointerdown", id, at)] }
            }
            (Phase::Move, Some(i)) => {
                let finger = &mut self.fingers[i];
                let last = std::mem::replace(&mut finger.at, at);
                finger.trace.push((seconds, at));
                finger.trace.retain(|t| seconds - t.0 <= RECENT);
                let Some((area, can)) = finger.area else {
                    return vec![Self::pointer("pointermove", id, at)];
                };
                let mut out = Vec::new();
                let mut from = last;
                if !finger.scrolling {
                    let way = [at[0] - finger.start[0], at[1] - finger.start[1]].map(f32::abs);
                    let axis = usize::from(way[1] >= way[0]);
                    if way[axis] <= SLOP || !can[axis] {
                        return vec![Self::pointer("pointermove", id, at)];
                    }
                    // The browser takes the gesture over.
                    finger.scrolling = true;
                    from = at;
                    out.push(Self::pointer("pointercancel", id, at));
                }
                let by = [0, 1].map(|k| if can[k] { from[k] - at[k] } else { 0. });
                shift(&mut view.page, area, by);
                out
            }
            (Phase::Up | Phase::Cancel, Some(i)) => {
                let finger = self.fingers.remove(i);
                if !finger.scrolling {
                    let event = if phase == Phase::Up { "pointerup" } else { "pointercancel" };
                    return vec![Self::pointer(event, id, at)];
                }
                if phase == Phase::Up && let Some((area, can)) = finger.area {
                    let first = finger.trace.iter().find(|t| seconds - t.0 <= RECENT);
                    if let Some(&(t, from)) = first
                        && seconds - t > 0.004
                    {
                        let ms = ((seconds - t) * 1e3) as f32;
                        let speed = [0, 1].map(|k| if can[k] { (from[k] - at[k]) / ms } else { 0. });
                        let moved = !finger.consumed || from != at;
                        self.thrown = (moved && speed.iter().any(|v| v.abs() > REST)).then_some((area, speed));
                    }
                }
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Let go of everything, e.g. when the app is left.
    pub fn cancel(&mut self) -> Vec<Event> {
        self.thrown = None;
        let held = std::mem::take(&mut self.fingers);
        let held = held.into_iter().filter(|f| !f.scrolling);
        held.map(|f| Self::pointer("pointercancel", f.id, f.at)).collect()
    }

    /// Content which was thrown moves on.
    pub fn step(&mut self, view: &mut View, seconds: f64) {
        let Some((area, speed)) = &mut self.thrown else { return };
        let ms = (seconds * 1e3) as f32;
        // Integral of v * DECAY^t over the step.
        let fade = DECAY.powf(ms);
        let way = speed.map(|v| v * (fade - 1.) / DECAY.ln());
        *speed = speed.map(|v| v * fade);
        let moved = shift(&mut view.page, *area, way);
        if !moved && way.iter().any(|v| v.abs() > 0.01) || speed.iter().all(|v| v.abs() <= REST) {
            self.thrown = None;
        }
    }

    pub fn moving(&self) -> bool {
        self.thrown.is_some()
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    fn view() -> View {
        let mut v = View::new(300, 400, 1., true, Default::default());
        v.page.add_style(
            "#list{position:absolute;left:0;top:0;width:300px;height:200px;overflow:auto}\
             #list button{display:block;width:300px;height:50px}\
             #map{position:absolute;left:0;top:200px;width:300px;height:200px;touch-action:none}",
            "",
        );
        let rows: String = (0..20).map(|i| format!("<button id='b{i}'>{i}</button>")).collect();
        let body = v.page.dom.body;
        v.page.dom.parse_into(body, None, &format!("<div id='list'>{rows}</div><div id='map'></div>"));
        v.page.update();
        v
    }
    fn names(events: &[Event]) -> Vec<&str> {
        events
            .iter()
            .map(|e| match e {
                Event::Pointer { event, .. } => *event,
                _ => "?",
            })
            .collect()
    }
    fn top(v: &View) -> f32 {
        let list = v.page.query(v.page.dom.body, "#list", false)[0];
        v.page.dom.as_element(list).unwrap().scroll.1
    }

    #[test]
    fn a_tap_reaches_the_page_and_a_drag_scrolls() {
        let mut v = view();
        let mut t = Touches::default();
        assert_eq!(names(&t.touch(&mut v, Phase::Down, 1, [50., 120.], 0.)), ["pointerdown"]);
        assert_eq!(names(&t.touch(&mut v, Phase::Move, 1, [52., 116.], 0.01)), ["pointermove"]);
        assert_eq!(names(&t.touch(&mut v, Phase::Up, 1, [52., 116.], 0.02)), ["pointerup"]);
        assert_eq!(top(&v), 0.);

        t.touch(&mut v, Phase::Down, 2, [50., 150.], 1.);
        assert_eq!(names(&t.touch(&mut v, Phase::Move, 2, [50., 135.], 1.016)), ["pointercancel"]);
        assert!(t.touch(&mut v, Phase::Move, 2, [50., 105.], 1.032).is_empty());
        assert_eq!(top(&v), 30.);
        assert!(t.touch(&mut v, Phase::Up, 2, [50., 105.], 1.04).is_empty());
        // Thrown: it goes on, slows down and comes to rest.
        assert!(t.moving());
        t.step(&mut v, 1. / 60.);
        let first = top(&v) - 30.;
        assert!(first > 10., "{first}");
        for _ in 0..600 {
            t.step(&mut v, 1. / 60.);
        }
        assert!(!t.moving());
        assert!(top(&v) > 100. && top(&v) <= 800.);
    }

    #[test]
    fn touching_thrown_content_only_stops_it() {
        let mut v = view();
        let mut t = Touches::default();
        t.touch(&mut v, Phase::Down, 1, [50., 150.], 0.);
        t.touch(&mut v, Phase::Move, 1, [50., 130.], 0.016);
        t.touch(&mut v, Phase::Move, 1, [50., 110.], 0.032);
        t.touch(&mut v, Phase::Up, 1, [50., 100.], 0.04);
        assert!(t.moving());
        assert!(t.touch(&mut v, Phase::Down, 2, [50., 100.], 0.1).is_empty());
        assert!(t.touch(&mut v, Phase::Up, 2, [50., 100.], 0.2).is_empty());
        assert!(!t.moving());
    }

    #[test]
    fn the_map_and_two_fingers_keep_their_events() {
        let mut v = view();
        let mut t = Touches::default();
        t.touch(&mut v, Phase::Down, 1, [50., 300.], 0.);
        t.touch(&mut v, Phase::Down, 2, [150., 300.], 0.);
        assert_eq!(names(&t.touch(&mut v, Phase::Move, 1, [50., 200.], 0.02)), ["pointermove"]);
        assert_eq!(names(&t.touch(&mut v, Phase::Move, 2, [150., 390.], 0.02)), ["pointermove"]);
        assert_eq!(names(&t.cancel()), ["pointercancel", "pointercancel"]);
        assert!(t.touch(&mut v, Phase::Up, 1, [50., 200.], 0.03).is_empty());
    }
}
