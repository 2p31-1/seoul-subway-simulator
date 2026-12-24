//! src/scene/onyang-hood.ts
//!
//! Roof over both tracks between Baebang and Onyangoncheon. Cab footage
//! S9hQu2RW5nw, 2:34:00: closed on the left towards Sinchang, open between
//! posts on the right, with cross beams one after another overhead. It ends
//! some 20 s before the road bridge at .70 of the interval. The ends, the
//! height and the pitch are estimates.
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::catenary::suspension;
use crate::scene::geometry::{Batch, P, P3, Sweep, WHITE};
use crate::scene::way::gap_at;
use std::sync::OnceLock;

const FROM: f64 = 0.6;
const TO: f64 = 0.665;
const WALL: f64 = 2.95;
const ROOF: f64 = 7.05;
const PITCH: f64 = 5.;
const CONCRETE: u32 = 0x9b978d;
const SHADE: u32 = 0x77746c;
#[derive(Clone, Copy)]
pub struct Hood {
    pub a: f64,
    pub z: f64,
    /// The side with a wall.
    closed: f64,
}
#[derive(Default)]
struct Found(OnceLock<Option<Hood>>);
pub fn onyang_hood(c: &Course) -> Option<Hood> {
    if !matches!(c.line.code.as_str(), "K1S" | "K1D") {
        return None;
    }
    *c.memo.get(Found::default).0.get_or_init(|| {
        let find = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
        let (p, q) = (find("P174")?, find("P176")?);
        let at = |f: f64| p + (q - p) * f;
        let (a, z) = (js::min(at(FROM), at(TO)), js::max(at(FROM), at(TO)));
        Some(Hood { a, z, closed: -c.dir * c.layout_sign((a + z) / 2.) })
    })
}
/// The wires hang from the roof. No masts stand under it.
pub fn onyang_support(b: &Batch, d: f64) -> bool {
    if onyang_hood(&b.course).is_none_or(|h| d <= h.a || d >= h.z) {
        return false;
    }
    let gap = gap_at(&b.course, d);
    let level = 6.4;
    b.box_(Mat::STEEL, d, gap / 2., level + 0.06, js::abs(gap) + 2. * (WALL - 0.4), 0.13, 0.16, 0x6d706d);
    suspension(b, d, 0., -1., level, None);
    suspension(b, d, gap, 1., level, None);
    true
}
pub fn draw_onyang_hood(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(hood) = onyang_hood(c).filter(|h| z > h.a && a < h.z) else { return };
    let p = js::max(a, hood.a);
    let q = js::min(z, hood.z);
    if q - p < 0.01 {
        return;
    }
    let mid = |d: f64| gap_at(c, d) / 2.;
    let w = js::abs(gap_at(c, (p + q) / 2.)) / 2. + WALL;
    let s = hood.closed;
    // Closed side with its foot, both faces of the slab and the edge beam.
    b.sweep_with(
        Mat::CEMENT,
        p,
        q,
        &[P3(s * w, -1.1, 0.6), P3(s * w, 0.6, 0.8), P(s * w, ROOF)],
        CONCRETE,
        2.6,
        4.,
        Sweep { shift: Some(&mid), ..Default::default() },
    );
    b.sweep_with(
        Mat::CEMENT,
        p,
        q,
        &[P(s * (w + 0.3), ROOF), P(s * (w + 0.3), 0.6), P3(s * (w + 0.3), -1.6, 0.7)],
        CONCRETE,
        2.6,
        4.,
        Sweep { shift: Some(&mid), ..Default::default() },
    );
    b.sweep_with(
        Mat::CEMENT,
        p,
        q,
        &[P(s * w, ROOF), P(-s * (w + 0.3), ROOF)],
        SHADE,
        2.6,
        4.,
        Sweep { shift: Some(&mid), ..Default::default() },
    );
    b.sweep_with(
        Mat::CEMENT,
        p,
        q,
        &[P(-s * (w + 0.3), ROOF - 0.5), P(-s * (w + 0.3), ROOF + 0.45), P(s * (w + 0.3), ROOF + 0.45), P(s * (w + 0.3), ROOF)],
        CONCRETE,
        2.6,
        4.,
        Sweep { shift: Some(&mid), ..Default::default() },
    );
    b.sweep_with(
        Mat::CEMENT,
        p,
        q,
        &[P(-s * w, ROOF), P(-s * w, ROOF - 0.5), P(-s * (w + 0.3), ROOF - 0.5)],
        CONCRETE,
        2.6,
        4.,
        Sweep { shift: Some(&mid), ..Default::default() },
    );
    // Low kerb between the posts of the open side.
    b.sweep_with(
        Mat::CEMENT,
        p,
        q,
        &[P3(-s * w, -1.1, 0.6), P(-s * w, 0.25), P(-s * (w + 0.3), 0.25), P3(-s * (w + 0.3), -1.6, 0.7)],
        CONCRETE,
        2.6,
        4.,
        Sweep { shift: Some(&mid), ..Default::default() },
    );
    for i in js::range(js::ceil((p - hood.a) / PITCH), f64::INFINITY) {
        if hood.a + i * PITCH >= q {
            break;
        }
        let d = hood.a + i * PITCH + 0.3;
        if d >= hood.z {
            break;
        }
        let x = mid(d);
        b.box_(Mat::COLUMN, d, x - s * (w + 0.15), (ROOF - 0.25) / 2., 0.5, ROOF - 0.75, 0.55, WHITE);
        b.box_(Mat::CEMENT, d, x, ROOF - 0.2, 2. * w, 0.4, 0.4, CONCRETE);
    }
    for d in [hood.a, hood.z] {
        if d >= a && d < z || d == z && z == hood.z {
            b.box_(Mat::CEMENT, d, mid(d), ROOF + 0.15, 2. * w + 0.6, 0.95, 0.3, CONCRETE);
        }
    }
}
