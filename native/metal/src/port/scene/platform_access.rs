//! src/scene/platform-access.ts
use super::geometry::{Batch, BoxCall};
use super::open_station::Apron;
use crate::course::{Course, Platform};
use crate::js;
use crate::memo::Memo;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// Absolute chainage, c.place lateral coordinates, rail-relative floor heights.
// A level connection (steps === 0) leads into a concourse or an exit passage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlatformExit {
    pub d: f64,
    pub x: f64,
    pub y: f64,
    pub end_d: f64,
    pub end_x: f64,
    pub end_y: f64,
    pub width: f64,
    pub steps: f64,
}
/// By platform index: the web keys a `WeakMap` with the platform object.
#[derive(Default)]
struct Paths(RefCell<HashMap<usize, Rc<Vec<PlatformExit>>>>);
fn paths(memo: &Memo) -> Rc<Paths> {
    memo.get(Paths::default)
}
pub fn platform_exits(c: &Course, st: &Platform) -> Rc<Vec<PlatformExit>> {
    paths(&c.memo).0.borrow().get(&(st.index as usize)).cloned().unwrap_or_default()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tread {
    d: f64,
    x: f64,
    y: f64,
    w: f64,
    l: f64,
}

// The existing 14 m opening has guard rails and tactile paving at d-7.
// Use two flights with a level landing, down to the underpass.
const STEP_COUNT: f64 = 38.;
const RISER: f64 = 0.156;
pub const UNDERPASS_DROP: f64 = STEP_COUNT * RISER;
pub fn underpass_steps(b: &Batch, d: f64, x: f64, f: f64) {
    b.box_("rubber", d, x, f - 6.17, 2.16, 0.039, 14.02, 0x202423);
    for i in 0..STEP_COUNT as usize {
        let i = i as f64;
        let landing = if i == 18. { 1.14 } else { 0. };
        let at = d - 7. + (i + 0.5) * 0.32 + (if i > 18. { 1.14 } else { 0. }) + landing / 2.;
        let top = f - (i + 1.) * RISER;
        b.box_("granite", at, x, top - 0.115, 2.12, 0.23, 0.322 + landing, 0xb7b7b2);
        b.box_("steel", at - 0.137 - landing / 2., x, top + 0.002, 2.1, 0.008, 0.04, 0xd6d4d0);
    }
    b.box_("rubber", d + 6.65, x, f - UNDERPASS_DROP - 0.066, 2.14, 0.132, 0.7, 0x313339);
    for side in [-1., 1.] {
        b.box_("cement", d, x + side * 1.08, f - 3., 0.052, 6., 14., 0xa9adab);
    }
}

/// Captures the same treads used by the station meshes, before Batch
/// converts them to world matrices. This covers custom stair locations and
/// handedness without maintaining a second station-by-station set of
/// coordinates.
pub struct PlatformBatch {
    pub batch: Batch,
    treads: Rc<RefCell<Vec<Tread>>>,
}
impl PlatformBatch {
    /// Listens to the boxes of `batch` from now on.
    pub fn new(batch: Batch) -> Self {
        let treads = Rc::<RefCell<Vec<Tread>>>::default();
        let list = treads.clone();
        *batch.on_box.borrow_mut() = Some(Rc::new(move |b: &Batch, call: &BoxCall| {
            b.base_box(call);
            let &BoxCall { key, d, x, y, w, h, l, ry, rx, rz, .. } = call;
            if js::truthy(ry) || js::truthy(rx) || js::truthy(rz) || w < 0.97 || w > 5.6 || h < 0.065 || l < 0.21 || l > 1.55 {
                return;
            }
            if matches!(key, "granite" | "cement" | "base" | "steel" | "paint" | "tile" | "rubber") {
                list.borrow_mut().push(Tread { d, x, y: y + h / 2., w, l });
            }
        }));
        Self { batch, treads }
    }
    pub fn register_exits(&self, st: &Platform, gap: f64, aprons: &[Apron]) {
        let c = &self.batch.course;
        let f = c.line.train.floor - 0.026;
        let side = st.side;
        let mut routes: Vec<PlatformExit> = vec![];
        let mut treads = self.treads.take();
        treads.retain(|t| side * t.x >= st.edge + t.w / 2. - 0.14 && js::abs(t.d - st.d) < st.half + 30.);
        for &start in &treads {
            if js::abs(start.y - f) > 0.24 || start.l > 0.6 {
                continue;
            }
            for dir in [-1., 1.] {
                let (mut last, mut steps, mut slope) = (start, 1., 0.);
                while steps < 80. {
                    let prev = last;
                    let next = treads.iter().find(|t| {
                        let delta = t.y - prev.y;
                        js::abs((t.d - prev.d) * dir - (prev.l + t.l) / 2.) < 0.047
                            && js::abs(t.x - prev.x) < 0.065
                            && js::abs(t.w - prev.w) < 0.045
                            && js::abs(delta) > 0.07
                            && js::abs(delta) < 0.23
                            && (!js::truthy(slope) || js::abs(delta - slope) < 0.018)
                    });
                    let Some(&next) = next else { break };
                    slope = next.y - last.y;
                    last = next;
                    steps += 1.;
                }
                if steps >= 6. && js::abs(last.y - f) > 0.8 {
                    let dir = js::sign(last.d - start.d);
                    let d = start.d - dir * start.l * 0.5;
                    let end_d = last.d + dir * last.l * 0.5;
                    if routes.iter().any(|r| js::abs(r.d - d) < 1. && js::abs(r.x - start.x * c.layout_sign(d)) < 0.6) {
                        continue;
                    }
                    routes.push(PlatformExit {
                        d,
                        x: start.x * c.layout_sign(d),
                        y: f,
                        end_d,
                        end_x: last.x * c.layout_sign(end_d),
                        end_y: last.y,
                        width: start.w,
                        steps,
                    });
                }
            }
        }
        if routes.is_empty() && st.siding.as_deref() != Some("bypass") {
            // Terminal hall behind Incheon's staggered buffer stops, the west
            // elevator lobby at Guil, and the flat Namwirye ticket hall.
            let dir = c.dir;
            let sign = c.layout_sign(st.d);
            let mut level = |d: f64, x: f64, end_d: f64, end_x: f64, width: f64| {
                routes.push(PlatformExit { d, x: x * sign, y: f, end_d, end_x: end_x * sign, end_y: f, width, steps: 0. });
            };
            match (&*c.line.code, &*st.stop.code) {
                ("K1", "161") => {
                    let base = st.d + if dir < 0. { 64.3 } else { 0. };
                    let x = if dir > 0. { 4.06 } else { gap - 4.06 };
                    level(base + dir * 121., x, base + dir * 130.6, if dir > 0. { 1.42 } else { gap - 1.42 }, 1.8);
                }
                ("K1", "142") => {
                    let x = side * (st.edge + 2.56);
                    level(st.d + dir * 89., x, st.d + dir * 92.6, x, 1.8);
                }
                ("K8", "821") => {
                    let outer = aprons[1].right - gap / 2.;
                    let hall = gap / 2. + dir * outer;
                    level(st.d + 0.55, hall - dir * 1.38, st.d + 0.55, hall + dir * 2.45, 0.77);
                }
                ("K7", "709") => {
                    let hall = st.d - dir * 23.6;
                    let back = if dir > 0. { aprons[0].right } else { aprons[0].left };
                    level(hall, back - dir * 0.7, hall, dir * 28.95, 3.2);
                }
                ("K9", "901") => {
                    for lane in [-0.485, 0.485] {
                        level(st.d - dir * 39., gap / 2. + lane, st.d - dir * 52., gap / 2. + lane, 0.65);
                    }
                }
                _ => {}
            }
        }
        // Keep the face next to the running track, excluding the opposite
        // platform and parallel islands in the same station batch.
        let nearest = js::min_of(routes.iter().map(|r| js::abs(r.x)));
        routes.retain(|r| js::abs(r.x) < nearest + 2.6);
        paths(&c.memo).0.borrow_mut().insert(st.index as usize, Rc::new(routes));
    }
}
