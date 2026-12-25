//! src/scene/nine-loop.ts
//!
//! Sinnonhyeon and VHS Medical Center: two through tracks between a side
//! platform and an island whose outer face serves a third track, on the side
//! of the trains to Gaehwa. OSM ways around stop_positions 925 and 938, the
//! signature PRRPS / PLXPL in the track diagrams, photos 28940 and 39124.
//! The island width is an estimate from the photographs.
use super::geometry::{Batch, P, Sweep};
use super::open_station::Apron;
use super::turnout::{junction, rail_centre};
use super::way::{gap_at, rails};
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::clamp;
use crate::material::Mat;
use std::sync::Arc;

pub struct LoopPlan {
    pub aprons: Vec<Apron>,
    pub wall: f64,
    pub far_wall: f64,
    /// Axis of the third road in the local track frame.
    road: f64,
}

const ISLAND: f64 = 9.;
const OPEN: f64 = 2.48;
fn reach_of(st: &Platform) -> f64 {
    st.edge + ISLAND + st.edge
}
/// Local track frame: the player's road at zero, the other one at `gap`.
pub fn loop_plan(c: &Course, st: &Platform, gap: f64) -> Option<LoopPlan> {
    if !c.line.code.starts_with("K9") || !matches!(&*st.stop.code, "925" | "938") {
        return None;
    }
    let e = st.edge;
    let side = clamp(js::or(st.width.unwrap_or(0.), 5.3), 4.1, 7.7);
    let reach = reach_of(st);
    let apron = |left, right, fence| Apron { left, right, fence };
    Some(if c.dir < 0. {
        LoopPlan {
            aprons: vec![apron(-e - ISLAND, -e, 0.), apron(gap + e, gap + e + side, 1.)],
            wall: -reach - OPEN,
            far_wall: gap + e + side,
            road: -reach,
        }
    } else {
        LoopPlan {
            aprons: vec![apron(-e - side, -e, -1.), apron(gap + e, gap + e + ISLAND, 0.)],
            wall: -e - side,
            far_wall: gap + reach + OPEN,
            road: gap + reach,
        }
    })
}

// Where the third road joins the road for Gaehwa, in metres from the stop
// towards VHS Medical Center. OSM ways 379091106 and 379091132 put the points
// at Sinnonhyeon some 160 m either side of the stop. Cab footage looking back
// from a train for Gaehwa (WzyIQzoJ_NM, 6:24 to 6:36) passes a striped buffer
// stop on that side about 200 m out, where the vault steps from two roads to
// three, so the points are set by the running time. The west end follows the
// map and is an estimate. At VHS Medical Center way 650568203 gives the west
// end; the roads beyond the terminus are not modelled.
fn leads(code: &str) -> &'static [(f64, Option<f64>)] {
    match code {
        "925" => &[(-205., None), (212., Some(206.))],
        "938" => &[(-271., None)],
        _ => &[],
    }
}
// Clear of the running road, the stub runs beside it at the usual spacing.
const BESIDE: f64 = 4.25;
const PARTING: f64 = 6.;
/// Short stub straight on to a buffer stop. It leaves the curve on its tangent
/// and eases out parallel to the main road.
struct Stub {
    from: f64,
    end: f64,
    out: f64,
    slope: f64,
    run: f64,
}
impl Stub {
    fn wide(&self, d: f64) -> f64 {
        let x = clamp((d - self.from) * self.out, 0., self.run);
        PARTING + self.slope * x - self.slope * x * x / (2. * self.run)
    }
}
struct LoopLead {
    /// Points on the running road, the platform end and the side of the station.
    toe: f64,
    from: f64,
    out: f64,
    low: f64,
    high: f64,
    /// Distance of the third road at the platforms, and the side it lies on.
    reach: f64,
    side: f64,
    stub: Option<Stub>,
}
impl LoopLead {
    fn main(&self, c: &Course, d: f64) -> f64 {
        // The road for Gaehwa is the player's own on the way there.
        if c.dir < 0. { 0. } else { gap_at(c, d) }
    }
    fn offset(&self, d: f64) -> f64 {
        let v = clamp((d - self.from) / (self.toe - self.from), 0., 1.);
        self.reach * (1. - v * v * (3. - 2. * v))
    }
    fn axis(&self, c: &Course, d: f64) -> f64 {
        self.main(c, d) + self.side * self.offset(d)
    }
    fn stub_axis(&self, c: &Course, stub: &Stub, d: f64) -> f64 {
        self.main(c, d) + self.side * stub.wide(d)
    }
    fn covers(&self, d: f64) -> bool {
        d >= self.low && d <= self.high
    }
    /// Extra width of the tunnel on the side of the third road.
    fn extra(&self, d: f64) -> f64 {
        if d < self.low || d > self.high {
            return 0.;
        }
        let beside = |stub: &&Stub| (d - stub.from) * self.out >= 0. && (d - stub.end) * self.out <= 0.;
        match self.stub.as_ref().filter(beside) {
            Some(stub) => js::max(self.offset(d), stub.wide(d)),
            None => self.offset(d),
        }
    }
    /// Distance at which the third road is x metres from the running road.
    fn place(&self, c: &Course, x: f64) -> f64 {
        bisect(self.from, self.toe, |m| js::abs(self.axis(c, m) - self.main(c, m)) > x)
    }
}
/// Thirty halvings between `a`, where the test holds, and `z`, where it fails.
fn bisect(mut a: f64, mut z: f64, holds: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..30 {
        let m = (a + z) / 2.;
        if holds(m) {
            a = m;
        } else {
            z = m;
        }
    }
    (a + z) / 2.
}
struct Leads(Vec<LoopLead>);
fn loop_leads(c: &Course) -> Arc<Leads> {
    c.memo.get(|| {
        if !c.line.code.starts_with("K9") {
            return Leads(vec![]);
        }
        let side = if c.dir < 0. { -1. } else { 1. };
        let lead = |st: &Platform, &(t, buffer): &(f64, Option<f64>)| {
            let toe = st.d + c.dir * t;
            let out = if toe < st.d { -1. } else { 1. };
            let from = st.d + out * (st.half + 3.);
            let (low, high) = (js::min(toe, from), js::max(toe, from));
            let mut lead = LoopLead { toe, from, out, low, high, reach: reach_of(st), side, stub: None };
            lead.stub = buffer.map(|buffer| {
                let mut ends = [from, toe];
                for _ in 0..30 {
                    let m = (ends[0] + ends[1]) / 2.;
                    ends[(lead.offset(m) <= PARTING) as usize] = m;
                }
                let start = ends[0];
                let slope = lead.offset(start + out * 0.5) - lead.offset(start - out * 0.5);
                Stub { from: start, end: st.d + c.dir * buffer, out, slope, run: 2. * (BESIDE - PARTING) / slope }
            });
            lead
        };
        Leads(c.stations.iter().flat_map(|st| leads(&st.stop.code).iter().map(move |l| (st, l))).map(|(st, l)| lead(st, l)).collect())
    })
}
/// Signed width the third road adds beside the two running ones, the platforms included.
pub fn loop_width(c: &Course, d: f64) -> f64 {
    if !c.line.code.starts_with("K9") {
        return 0.;
    }
    let side = if c.dir < 0. { -1. } else { 1. };
    if let Some(lead) = loop_leads(c).0.iter().find(|l| l.covers(d)) {
        return side * lead.extra(d);
    }
    let st = c.nearest(d);
    if !leads(&st.stop.code).is_empty() && js::abs(d - st.d) <= st.half + 3. { side * reach_of(st) } else { 0. }
}
/// Offsets of the third road, for the sound of the points.
pub fn loop_axes(c: &Course, d: f64) -> Vec<f64> {
    loop_leads(c).0.iter().filter(|l| l.covers(d)).map(|l| l.axis(c, d)).collect()
}
/// Whether the bearers under the points of the third road also carry the
/// running road at `x`, see `draw_loop_leads`.
pub fn loop_bearer(c: &Course, d: f64, x: f64) -> bool {
    loop_leads(c).0.iter().filter(|l| l.covers(d)).any(|l| js::abs(l.main(c, d) - x) < 0.01 && (d - l.place(c, 2.6)) * l.out >= 0.)
}
/// The third road and its stub, for what has to stand clear of both.
pub fn loop_roads(c: &Course, d: f64) -> Vec<f64> {
    let mut out = vec![];
    for l in loop_leads(c).0.iter().filter(|l| l.covers(d)) {
        out.push(l.axis(c, d));
        if let Some(stub) = l.stub.as_ref().filter(|s| (d - s.from) * l.out >= 0. && (d - s.end) * l.out <= 0.) {
            out.push(l.stub_axis(c, stub, d));
        }
    }
    out
}
fn heads(b: &Batch, a: f64, z: f64, axis: &dyn Fn(f64) -> f64) {
    if z <= a {
        return;
    }
    let w = rail_centre(b.course.line.train.gauge);
    let along = || Sweep { shift: Some(axis), banked: true, ..Sweep::default() };
    for x in [-w, w] {
        let web = [
            P(x - 0.061, -0.157), P(x - 0.031, -0.09), P(x - 0.031, -0.02),
            P(x + 0.031, -0.02), P(x + 0.031, -0.09), P(x + 0.061, -0.157),
        ];
        b.sweep_with(Mat::STEEL, a, z, &web, 0x86563b, 1., 1., along());
        let head = [P(x - 0.034, -0.02), P(x - 0.033, -0.002), P(x + 0.033, -0.002), P(x + 0.034, -0.02)];
        b.sweep_with(Mat::CHROME, a, z, &head, 0xb5aca0, 1., 1., along());
    }
}
/// The third road between the platforms and the points.
pub fn draw_loop_leads(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    // Bearers stand on the same grid all along the line.
    let bearers = |u: f64, v: f64| js::upto(js::ceil(js::max(a, js::min(u, v)) / 0.625) * 0.625, js::min(z, js::max(u, v)), 0.625);
    let clip = |u: f64, v: f64| (js::max(a, js::min(u, v)), js::min(z, js::max(u, v)));
    for l in loop_leads(c).0.iter().filter(|l| l.high > a && l.low < z) {
        let &LoopLead { toe, from, out, side, .. } = l;
        let main = |d: f64| l.main(c, d);
        let axis = |d: f64| l.axis(c, d);
        // Its own sleepers until the bearers have to reach under both roads.
        let free = l.place(c, 2.6);
        let (p, q) = clip(from, free);
        if q > p {
            rails(b, p, q, true, 0, Some(&axis));
        }
        let (p, q) = clip(free, toe - out * 4.);
        heads(b, p, q, &axis);
        for d in bearers(free, toe) {
            let (x, m) = (axis(d), main(d));
            b.box_(Mat::SLEEPER, d, (x + m) / 2., -0.263, js::abs(x - m) + 2.4, 0.23, 0.24, 0x6d5a49);
        }
        if toe >= a && toe < z {
            junction(b, toe, from, &main, &axis);
        }
        let Some(stub) = &l.stub else { continue };
        let spur = |d: f64| l.stub_axis(c, stub, d);
        let inside = |d: f64| d >= a && d < z;
        if inside(stub.from) {
            junction(b, stub.from, stub.end, &axis, &spur);
        }
        // Rails of the stub, once it is clear of the curve.
        let clear = stub.from + out * 4.;
        let (p, q) = clip(clear, stub.end);
        heads(b, p, q, &spur);
        for d in bearers(clear, stub.end) {
            let (x, y) = (spur(d), axis(d));
            let shared = js::abs(x - y) < 2.6;
            let (mid, more) = if shared { ((x + y) / 2., js::abs(x - y)) } else { (x, 0.) };
            b.box_(Mat::SLEEPER, d, mid, -0.263, 2.4 + more, 0.23, 0.24, 0x6d5a49);
        }
        if !inside(stub.end) {
            continue;
        }
        // Striped boards on a braced frame, and the end wall behind them.
        let d = stub.end - out * 0.9;
        let x = spur(d);
        for s in [-0.75, 0.75] {
            b.box_(Mat::STEEL, d, x + s, 0.42, 0.14, 1.2, 0.16, 0x6b6d6c);
            b.rod(Mat::STEEL, b.coord(d, x + s, 0.95), b.coord(d - out * 1.3, x + s, -0.12), 0.05, 0x6b6d6c, 0.);
        }
        b.box_(Mat::PAINT, d - out * 0.12, x, 0.9, 2.5, 0.62, 0.07, 0xe2a634);
        for i in js::range(0., 7.) {
            // Slanted bars, kept inside the edges of the board.
            let (q, o) = (x - 1.05 + i * 0.35, d - out * 0.16);
            let p = |x: f64, y: f64| b.coord(o, q + x, y);
            b.quad(Mat::PAINT, p(-0.17, 0.6), p(-0.01, 0.6), p(0.17, 1.2), p(0.01, 1.2), 0x24221f, 1.);
        }
        b.pole(Mat::LIGHT, d - out * 0.18, x, 1.36, 0.09, 0.07, 0xff3a30);
        let (inner, far) = (main(stub.end) + side * 2.94, spur(stub.end) + side * 3.4);
        b.box_(Mat::CEMENT, stub.end + out * 0.2, (inner + far) / 2., 3.1, js::abs(far - inner), 7.2, 0.4, 0x8a8881);
    }
}

/// The third road through the station. Where no points are laid beyond the
/// platforms, a short bore ends in the dark.
pub fn loop_road(b: &Batch, st: &Platform, plan: &LoopPlan, a: f64, z: f64, roof: f64) {
    let axis = |_: f64| plan.road;
    let along = || Sweep { shift: Some(&axis), ..Sweep::default() };
    rails(b, a, z, true, 0, Some(&axis));
    for (start, end, far) in [(a - 46., a, a - 46.), (z, z + 46., z + 46.)] {
        // Past the platforms the lead carries on where there is one.
        let out = if far < st.d { -1. } else { 1. };
        let carries = |lead: &LoopLead| {
            let (c, from) = (&*b.course, lead.from);
            lead.out == out && js::abs(from - st.d - out * (st.half + 3.)) < 0.1 && c.nearest(from).index == st.index
        };
        if loop_leads(&b.course).0.iter().any(carries) {
            continue;
        }
        // Plain rails without the hangers, which are cut to the main bores.
        for x in [-0.75, 0.75] {
            let foot = [P(x - 0.06, -0.15), P(x - 0.03, -0.013), P(x + 0.03, -0.013), P(x + 0.06, -0.15)];
            b.sweep_with(Mat::GRIME, start, end, &foot, 0x724c36, 0.65, 2.2, along());
            let head = [P(x - 0.033, -0.013), P(x - 0.03, 0.), P(x + 0.03, 0.), P(x + 0.033, -0.013)];
            b.sweep_with(Mat::CHROME, start, end, &head, 0xd7c9b5, 1., 2., along());
        }
        let mouth = if far == start { end } else { start };
        let bore = [P(-OPEN, -0.41), P(-OPEN, 5.1), P(OPEN, 5.1), P(OPEN, -0.41)];
        let fade = |d: f64, _: f64, _: f64| 0.5 * (1. - 0.8 * js::abs(d - mouth) / 46.);
        b.sweep_with(Mat::CEMENT, start, end, &bore, 0x8d8a83, 4.8, 1.5, Sweep { lum: Some(&fade), ..along() });
        b.sweep_with(Mat::BED, start, end, &[P(-OPEN, -0.4), P(OPEN, -0.4)], 0x454648, 3., 1.5, along());
        let p = |x: f64, y: f64| b.coord(far, plan.road + x * if far == start { 1. } else { -1. }, y);
        b.quad(Mat::RUBBER, p(-OPEN, -0.41), p(OPEN, -0.41), p(OPEN, 5.1), p(-OPEN, 5.1), 0x0b0c0d, 1.);
        // Head wall above the portal, up to the slab of the track box.
        if roof > 5.1 {
            b.box_(Mat::CEMENT, mouth, plan.road, (roof + 5.1) / 2., 2. * OPEN, roof - 5.1, 0.24, 0x878580);
        }
    }
}
