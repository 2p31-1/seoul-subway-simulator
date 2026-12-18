use super::*;
use crate::hud::route_map::{self, MapView};
use crate::map_data::MapData;
use winit::dpi::PhysicalSize;

// A map is a page of the selector, so it shares the selector's simulation,
// clock, sound and camera interlocks. Only Enter commits a new trip.
pub(crate) struct MapSession {
    pub routes: Arc<Vec<Route>>,
    pub data: &'static MapData,
    pub view: MapView,
    pub train: Option<(usize, f64)>,
    from_menu: bool,
    pub(super) drag_distance: Option<f32>,
}

pub(crate) fn open_map(
    drive: &mut Drive,
    routes: &Arc<Vec<Route>>,
    key: Option<usize>,
    selection: (usize, usize),
) {
    let data = MapData::shared(routes);
    let mut view = MapView::new(data, selection.0, selection.1);
    if !drive.menu {
        drive.menu_digits.clear();
        drive.menu_minutes = drive.departure;
        drive.menu_follow = drive.follow;
        view.locate_train(data, selection.0, drive.position);
    }
    drive.map = Some(MapSession {
        routes: routes.clone(),
        data,
        view,
        train: key.map(|key| (key, drive.position)),
        from_menu: drive.menu,
        drag_distance: None,
    });
    drive.menu = true;
    drive.cursor_target = None;
}

impl Game {
    pub(super) fn map_key(&mut self, key: KeyCode, repeat: bool) {
        use KeyCode::*;
        let Some(map) = &mut self.drive.map else {
            return;
        };
        if repeat
            && !matches!(
                key,
                ArrowUp | ArrowDown | ArrowLeft | ArrowRight | Equal | Minus
            )
        {
            return;
        }
        match key {
            KeyG | Escape | Tab => {
                self.drive.menu = map.from_menu || key == Tab;
                self.drive.map = None;
            }
            KeyM => self.drive.muted = !self.drive.muted,
            Digit0 | Numpad0 => map.view.reset(map.data),
            Equal | NumpadAdd => map.view.zoom_at(1.5, 640., 367.),
            Minus | NumpadSubtract => map.view.zoom_at(1. / 1.5, 640., 367.),
            KeyR => map
                .view
                .locate(map.data, self.selection.0, self.selection.1),
            Enter | NumpadEnter => {
                self.drive.map = None;
                self.selector(key);
            }
            ArrowLeft | ArrowRight | ArrowUp | ArrowDown | KeyV => {
                self.selector(key);
                let map = self.drive.map.as_mut().unwrap();
                let (route, stop) = self.selection;
                if matches!(key, ArrowLeft | ArrowRight) {
                    map.view = MapView::new(map.data, route, stop);
                } else {
                    map.view.locate(map.data, route, stop);
                }
            }
            _ => (),
        }
    }

    pub(super) fn pick_station(&mut self, route: usize, stop: usize) {
        let stops = &self.routes[route].stops;
        if !stops[stop].serve {
            return;
        }
        // A terminus is a valid departure on the opposite service. At a
        // loop seam prefer the same direction's first occurrence.
        let next = if stop + 1 < stops.len() {
            (route, stop)
        } else {
            let Some(origin) = [route, route ^ 1].into_iter().find_map(|k| {
                let calls = &self.routes[k].stops;
                calls[..calls.len() - 1]
                    .iter()
                    .position(|s| s.serve && s.code == stops[stop].code)
                    .map(|i| (k, i))
            }) else {
                return;
            };
            origin
        };
        self.selection = next;
        let map = self.drive.map.as_mut().unwrap();
        map.view.locate(map.data, next.0, next.1);
    }

    pub(super) fn map_dragging(&self) -> bool {
        self.drive
            .map
            .as_ref()
            .is_some_and(|m| m.drag_distance.is_some())
    }

    pub(super) fn map_pointer(
        &mut self,
        event: &WindowEvent,
        size: PhysicalSize<u32>,
        mouse: PhysicalPosition<f64>,
    ) -> bool {
        let Some(map) = &mut self.drive.map else {
            return false;
        };
        let (x, y) = hud::map_point(size.width, size.height, mouse.x, mouse.y);
        let (x, y) = (x as f32, y as f32);
        match event {
            WindowEvent::Focused(false) | WindowEvent::CursorLeft { .. } => {
                map.drag_distance = None
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                if *state == ElementState::Pressed {
                    // Touch hosts hide the control bar and draw their own.
                    let touch = self.drive.touch.is_some();
                    let (top, bottom) = if touch { (0., 720.) } else { (80., 654.) };
                    if let Some(key) = hud::map_control(x, y).filter(|_| !touch) {
                        self.map_key(key, false);
                    } else if (0.0..1280.).contains(&x) && (top..bottom).contains(&y) {
                        map.drag_distance = Some(0.);
                    }
                } else if map.drag_distance.take().is_some_and(|d| d < 6.)
                    && let Some((route, stop)) =
                        route_map::hit(&self.routes, map.data, &map.view, x, y)
                {
                    self.pick_station(route, stop);
                }
                return true;
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(distance) = &mut map.drag_distance {
                    let (next_x, next_y) =
                        hud::map_point(size.width, size.height, position.x, position.y);
                    let dx = next_x as f32 - x;
                    let dy = next_y as f32 - y;
                    *distance += dx.hypot(dy);
                    map.view.pan(dx, dy);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let step = match delta {
                    MouseScrollDelta::LineDelta(_, dy) => dy * 0.18,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 * 0.002,
                };
                map.view.zoom_at(step.clamp(-2., 2.).exp(), x, y);
                return true;
            }
            WindowEvent::PinchGesture { delta, .. } if delta.is_finite() => {
                map.view.zoom_at(delta.clamp(-2., 2.).exp() as f32, x, y);
                return true;
            }
            _ => (),
        }
        false
    }
}
