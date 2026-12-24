//! src/scene/park-bikes.ts
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use std::sync::{Arc, LazyLock};

static TIRE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(TorusGeometry(&[0.33, 0.026, 4., 14.]).bound()));
static RIM: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(TorusGeometry(&[0.3, 0.017, 3., 14.]).bound()));
// The tyre is a 14-sided ring, so its lowest edge sits below the drawn
// radius. Each bike is raised by this much; the docks stay on the ground.
const SETTLE: f64 = 0.007074336737;

// Nine Seoul Bike docks. p is the centre at grade; the front basket
// faces the local +x direction, and the row follows the local z axis.
pub fn bike_rack(b: &Batch, p: Vector3, yaw: f64) {
    let (tire, rim) = (&*TIRE, &*RIM);
    let (u, v) = (js::sin(yaw), js::cos(yaw));
    let at = |w: f64, h: f64, l: f64| v3(p.x + v * w + u * l, p.y + h, p.z - u * w + v * l);
    let block = |w: f64, h: f64, l: f64, width: f64, height: f64, length: f64, color: u32| {
        let q = at(w, h, l);
        b.block(Mat::BASE, q.x, q.y, q.z, width, height, length, color, yaw);
    };
    let phase = js::abs(js::round(p.x + p.z)) % 3.;
    for i in -4..=4 {
        let i = i as f64;
        let q = i * 0.88;
        let empty = i == phase - 3. || i == phase + 2.;
        // Keep the post beside the wheel, with a latch reaching the fork.
        block(0.52, 0.32, q + 0.19, 0.14, 0.64, 0.14, 0x227960);
        block(0.52, 0.62, q + 0.11, 0.16, 0.08, 0.32, if empty { 0xa4db52 } else { 0xd7dfd4 });
        if empty {
            continue;
        }
        let at = |w: f64, h: f64, l: f64| at(w, h + SETTLE, l);
        let block = |w: f64, h: f64, l: f64, width: f64, height: f64, length: f64, color: u32| {
            block(w, h + SETTLE, l, width, height, length, color)
        };
        let fit = (i + 4. + phase) % 3.;
        let green = [0x76b641, 0x92c83e, 0x59b665][fit as usize];
        for s in [-1., 1.] {
            let hub = at(0.52 * s, 0.34, q);
            let wheel = *Matrix4::new().make_rotation_y(yaw).set_position(hub.x, hub.y, hub.z);
            b.add(tire, Mat::BASE, &wheel, 0x24282c);
            b.add(rim, Mat::BASE, &wheel, green);
            for j in 0..3 {
                let angle = j as f64 * js::PI / 3. + i * 0.4;
                let (dx, dy) = (0.30 * js::cos(angle), 0.30 * js::sin(angle));
                b.rod(Mat::BASE, at(0.52 * s + dx, 0.34 + dy, q), at(0.52 * s - dx, 0.34 - dy, q), 0.005, 0x8c9491, 0.);
            }
            b.rod(Mat::BASE, at(0.52 * s, 0.34, q), at(0.38 * s, 0.82, q), 0.026, 0xe4e2d1, 0.);
            b.rod(Mat::BASE, at(0.38 * s, 0.82, q), at(0., 0.31, q), 0.027, 0xe4e2d1, 0.);
        }
        b.rod(Mat::BASE, at(-0.52, 0.34, q), at(0., 0.31, q), 0.034, green, 0.);
        block(-0.52, 0.71, q, 0.44, 0.085, 0.11, green);
        block(-0.75, 0.70, q, 0.026, 0.06, 0.085, 0xd94837);
        let seat = 0.87 + fit * 0.065;
        block(-0.38, (0.8 + seat) / 2., q, 0.04, seat - 0.8, 0.04, 0x909b99);
        block(-0.4, seat, q, 0.25, 0.077, 0.14, 0x354444);
        block(0.38, 0.92, q, 0.045, 0.22, 0.045, 0xbfc7c3);
        block(0.38, 1.02, q, 0.035, 0.035, 0.55, 0xbfc7c3);
        for side in [-1., 1.] {
            block(0.35, 1.02, q + side * 0.25, 0.115, 0.052, 0.12, 0x32403e);
        }
        // A dark inset suggests an open basket without modelling the mesh.
        block(0.55, 0.855, q, 0.31, 0.19, 0.35, 0x425d58);
        block(0.55, 0.95, q, 0.266, 0.01, 0.306, 0x1f302f);
    }
}
