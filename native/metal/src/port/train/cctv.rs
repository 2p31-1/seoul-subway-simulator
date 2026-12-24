//! src/train/cctv.ts. Short-range saloon feed. The monitor is fixed to the
//! lead car. The second camera looks aft from just inside the passenger
//! bulkhead. The renderer draws each `Shot` into one texture.
use super::metro_desk::{Panel, fascia, mount_plane};
use crate::geom::{Euler, Geometry, Matrix4, Order, PlaneGeometry, Quaternion, Vector3};
use crate::js;

/// The lens of both cameras: vertical field of view in degrees, aspect, near, far.
pub const LENS: [f64; 4] = [70., 1.6, 0.06, 18.];

/// One picture to draw. The display itself is hidden meanwhile and the
/// shadow maps are kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// In the frame of the lead car.
    pub camera: Matrix4,
    /// Pixels from the lower left: x, y, width, height. Clear and draw only here.
    pub viewport: [u32; 4],
}
#[derive(Clone, Debug)]
pub struct SaloonMonitor {
    /// The screen, unlit and without tone mapping, and its place in the lead car.
    pub display: Geometry,
    pub place: Matrix4,
    /// Size of the texture.
    pub size: [u32; 2],
    grid: bool,
    floor: f64,
    length: f64,
    last: f64,
    tile: u32,
}
fn pose(position: Vector3, x: f64, y: f64) -> Matrix4 {
    let q = *Quaternion::default().set_from_euler(Euler { x, y, z: 0., order: Order::YXZ });
    *Matrix4::new().compose(position, q, Vector3::new(1., 1., 1.))
}
impl SaloonMonitor {
    /// `grid` is false by default: one picture on KORAIL sets, four on the metro.
    pub fn new(eye: Vector3, floor: f64, length: f64, grid: bool, code: &str) -> Self {
        let (display, place) = if grid {
            let surface = fascia(eye.x, floor, -length / 2., Panel::Cctv, 0.025, code);
            (mount_plane(PlaneGeometry(&[]), &surface, 0.368, 0.23), Matrix4::new())
        } else {
            let at = Vector3::new(eye.x + 0.844, floor + 0.932, -length / 2. + 0.797);
            (PlaneGeometry(&[0.399, 0.249]).bound(), pose(at, -0.195, -0.482))
        };
        Self { display, place, size: if grid { [336, 210] } else { [256, 160] }, grid, floor, length, last: f64::NEG_INFINITY, tile: 0 }
    }
    /// The pictures due at `now` milliseconds, in order. `low` is the low
    /// quality setting.
    pub fn update(&mut self, now: f64, low: bool) -> Vec<Shot> {
        if now - self.last < if low { 850. } else { 245. } {
            return vec![];
        }
        self.last = now;
        if !self.grid {
            let at = Vector3::new(0.67, self.floor + 2.046, -self.length / 2. + 2.385);
            return vec![Shot { camera: pose(at, -0.25, js::PI + 0.22), viewport: [0, 0, self.size[0], self.size[1]] }];
        }
        // Stagger the four live channels after the initial refresh. Scissored
        // writes preserve the other three images between updates.
        let updates = if self.tile == 0 { 4 } else { 1 };
        (0..updates)
            .map(|_| {
                let index = self.tile % 4;
                self.tile += 1;
                let s = if index % 2 == 1 { 1. } else { -1. };
                let far = index >= 2;
                let end = if far { 1. } else { -1. };
                let at = Vector3::new(s * 0.77, self.floor + 2.036, end * (self.length / 2. - 2.62));
                Shot {
                    camera: pose(at, -0.247, (if far { 0. } else { js::PI }) + end * s * 0.231),
                    viewport: [index % 2 * 168 + 1, if far { 105 } else { 0 } + 1, 166, 103],
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::cab::cab_position;
    use super::super::fleet::get_train_spec;
    use super::*;
    use crate::oracle::{Value, check};

    #[test]
    fn same_as_web() {
        check("train/cctv", |_, input| {
            let f = &get_train_spec(input["code"].text(), input["vehicle"].some().map(Value::text));
            let mut monitor = SaloonMonitor::new(cab_position(f), f.floor, f.length, f.code != "K1", &f.code);
            let shots = input["times"].nums().into_iter().map(|t| {
                let list = monitor.update(t, input["low"].bool()).into_iter();
                list.map(|s| Value::object([("camera", s.camera.into()), ("viewport", s.viewport.map(f64::from).into())])).collect::<Vec<_>>()
            });
            let shots: Vec<_> = shots.collect();
            Value::object([
                ("display", (&monitor.display).into()),
                ("sphere", monitor.display.sphere.into()),
                ("place", monitor.place.into()),
                ("size", monitor.size.map(f64::from).into()),
                ("lens", LENS.into()),
                ("shots", shots.into()),
            ])
        });
    }
}
