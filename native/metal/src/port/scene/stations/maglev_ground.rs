//! src/scene/stations/maglev-ground.ts
//!
//! Block paving around the ways in: grey at Long-term Parking and Government
//! Complex (photos 44116, 44119, 44082), tan with dark red bands at Paradise
//! City, where it runs on under the hall (43805, 43808, 43811), and tan at
//! Water Park and Yongyu (43237, 44044). The extents are estimates.
use super::arex_hall_parts::{ground, mass, spot};
use super::arex_parts::Shed;
use super::arex_unseo_plaza::{court_on, paving};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::random;
use crate::scene::pine::pine;

const RED: u32 = 0x8c4a40;
fn blocks(s: &Shed) -> Mat {
    let (name, tones, joint) = match &*s.st.stop.code {
        "104" | "105" => ("Maglev tan blocks", ["#b39a7c", "#a98e70", "#bda68a", "#9c8265"], "#85705a"),
        "106" => ("Maglev pale blocks", ["#b3a28f", "#a89582", "#c0b09d", "#9c8a78"], "#887868"),
        _ => ("Maglev grey blocks", ["#a59f97", "#9a948c", "#b1aaa1", "#8e8983"], "#7f7a74"),
    };
    paving(s, name, 0.25, &tones, joint)
}
#[allow(clippy::too_many_arguments)]
fn lay(s: &Shed, key: Mat, a: f64, z: f64, from: f64, to: f64, lift: f64, color: u32) {
    court_on(s, key, a, z, from, to, lift, color, ground);
}
/// Paving round one way in, from the end of the hall wall to past the porch.
/// `place` is that of the way in, `near` its edge towards the station.
pub fn exit_court(s: &Shed, place: &dyn Fn(f64, f64) -> [f64; 2], top: f64, porch: f64, near: f64, out: f64) {
    let twin = s.st.stop.code == "104";
    let (a, z) = (porch - 5., top + 2.4);
    let far = out + if twin { 9.1 } else { 7.9 };
    let strip = |key: Mat, a: f64, z: f64, lift: f64, color: u32| {
        let ([t, q], [u, v]) = (place(a, near), place(z, far));
        lay(s, key, js::min(t, u), js::max(t, u), q, v, lift, color);
    };
    strip(blocks(s), a, z, 0.05, 0xffffff);
    if twin {
        for t in [a + 1., porch - 1.6] {
            strip(Mat::CEMENT, t, t + 0.9, 0.062, RED);
        }
    }
}
/// Paving below the hall of Paradise City, and young pines at Water Park.
pub fn maglev_ground(s: &Shed, q: &dyn Fn(f64, f64) -> f64, w: f64, from: f64, to: f64) {
    if s.st.stop.code == "104" {
        lay(s, blocks(s), from, to, q(-1., w + 0.3), q(1., w + 0.3), 0.05, 0xffffff);
        for t in js::upto(from + 8., to - 2., 12.) {
            lay(s, Mat::CEMENT, t, t + 1.5, q(-1., w - 4.), q(1., w - 4.), 0.062, RED);
            lay(s, Mat::CEMENT, t + 2.2, t + 2.45, q(-1., w + 0.3), q(1., w + 0.3), 0.062, 0x5d5a57);
        }
        // Two plain benches face each other: photo 43808.
        for k in [-1., 1.] {
            let t = from + 20.;
            let o = q(k, 2.6);
            let y = ground(s, t, o);
            mass(s, Mat::BASE, t, o, y + 0.45, 0.42, 0.06, 1.5, 0x4a3b30);
            for e in [-0.6, 0.6] {
                mass(s, Mat::STEEL, t + e, o, y + 0.22, 0.38, 0.44, 0.05, 0x2e3133);
            }
        }
    }
    if s.st.stop.code == "105" {
        let rng = random(1053.);
        for k in [-1., 1.] {
            for i in js::range(0., 5.) {
                let l = 4. + i * 4.6 + rng.next() * 1.5;
                // The only way in takes the end of the side towards the road.
                let t = if k * s.b.course.dir > 0. { from + l } else { to - l };
                let o = q(k, w + 5.2 + rng.next() * 2.);
                let p = spot(s, [t, o, ground(s, t, o)]);
                pine(s.b, p.x, p.y, p.z, 2.1 + rng.next() * 1.3, &rng);
            }
        }
    }
}
