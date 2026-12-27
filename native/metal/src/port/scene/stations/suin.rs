//! src/scene/stations/suin.ts
//!
//! Suin section between Wolgot and Woninjae, and Eocheon. One roof covers both
//! platforms at these stops, with a long central skylight except at Eocheon.
//! Stations with separate canopies are in gyeonggang_canopy.rs. Sources are in
//! docs/seoul-suin-platforms.md. Heights, bays and panel sizes are estimated
//! from people, doors and signs, in metres.
use crate::scene::open_concrete;
use super::cross_beam::cross_beam;
use super::suin_front::{SORAE_HALF, funnel, hall_piers, nonhyeon_front, sorae_front, sorae_yard, wolgot_front};
use super::forecourt::{BRICK, Pavement, SETT, SLAB, bollards, covered_walk, gate_board, letters, pave, pylon, street};
use crate::course::{Course, Platform};
use crate::geom::{Shade, color};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::airport_stations::DAYLIGHT;
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::rail_ground::rail_foot;
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;
use crate::scene::turnout::platform_access;
use crate::scene::way::{gap_at, siding_at};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Truss,
    Gable,
    Shell,
    Tent,
    Wing,
    Vault,
    Hall,
}
use Kind::*;
#[derive(Clone, Copy)]
struct Plan {
    kind: Kind,
    eave: f64,
    crown: f64,
    slit: f64,
    power: f64,
    pitch: f64,
    over: f64,
}

fn plan(code: &str) -> Option<Plan> {
    let (kind, eave, crown, slit, power, pitch, over) = match code {
        // Jukjeon. Pale steel over two islands and four roads. Its edges curve down to the
        // windows, with roof lights along the slopes. See `Step`.
        "K233" => (Hall, 5.3, 9.6, 1.5, 2.5, 7.6, 0.5),
        // Eocheon. Green curved girders over tall arched windows between white piers.
        "K248" => (Vault, 5.6, 9.1, 0., 2., 6.5, 0.9),
        // Wolgot. White fabric over curved white ribs, pointed at the outer edge.
        "K260" => (Tent, 5.7, 9.6, 2.1, 2., 8.2, 0.5),
        // Soraepogu. Curved girders with openings in the web and brown decking.
        "K261" => (Truss, 5.9, 9.7, 1.7, 2.1, 7.2, 0.7),
        // Incheon Nonhyeon. Two straight slopes rise to the light over the tracks.
        "K262" => (Wing, 6.7, 9.3, 2.3, 1., 7.3, 0.3),
        // Hogupo. Low gable on tapered portal frames.
        "K263" => (Gable, 7.1, 9.2, 1.15, 1., 6.5, 0.35),
        // Woninjae. Shallow shell with round openings in the ribs.
        "K265" => (Shell, 5.9, 8.9, 1.9, 2.2, 7.2, 0.6),
        _ => return None,
    };
    Some(Plan { kind, eave, crown, slit, power, pitch, over })
}

/// The roof of Jukjeon has two parts. The higher one over the platforms for Wangsimni
/// ends above the columns of the other island, where a lower one begins and goes down to
/// its wall. Upright panes close the step (948, 25634, 3795, 4752).
#[derive(Clone, Copy)]
struct Step {
    x: f64,
    /// -1 or 1, the side of the lower part.
    low: f64,
}
/// Height of the panes, read against the columns and people.
const STEP: f64 = 1.75;

pub struct SuinRoof {
    plan: Plan,
    mid: f64,
    half: f64,
    step: Option<Step>,
}
impl SuinRoof {
    /// Height over the middle of a platform, or over the lamps `off` beside it if one
    /// row of them hangs below the lower part.
    pub fn over(&self, x: f64, off: f64) -> f64 {
        if self.step.is_none() { self.at(x) } else { js::min(self.at(x - off), self.at(x + off)) }
    }
    /// The slope runs straight and bends down at the wall.
    fn part(&self, step: Step, x: f64, low: bool) -> f64 {
        let p = &self.plan;
        let s = if low { step.low } else { -step.low };
        let top = if low { p.crown - STEP } else { p.crown };
        let t = js::max(0., js::min(1., (x - step.x) * s / js::abs(self.mid + s * self.half - step.x)));
        top - (top - p.eave) * (0.5 * t + 0.5 * js::pow(t, 5.))
    }
    pub fn at(&self, x: f64) -> f64 {
        if let Some(step) = self.step {
            return self.part(step, x, (x - step.x) * step.low > 0.);
        }
        let p = &self.plan;
        p.crown - (p.crown - p.eave) * js::pow(js::min(1., js::abs(x - self.mid) / self.half), p.power)
    }
}
pub fn suin_roof(c: &Course, st: &Platform, lo: f64, hi: f64) -> Option<SuinRoof> {
    if c.line.code != "Kd" {
        return None;
    }
    let plan = plan(&st.stop.code)?;
    let step = (plan.kind == Hall && !WEB_LOOK).then(|| {
        // Trains for Incheon call at the lower side.
        let low = -c.dir;
        let row = st.edge + st.width.unwrap_or(9.) / 2.;
        Step { x: (if low < 0. { -row } else { gap_at(c, st.d) + row }) + low * 0.5, low }
    });
    Some(SuinRoof { plan, mid: (lo + hi) / 2., half: (hi - lo) / 2. + plan.over, step })
}

#[allow(clippy::too_many_arguments)]
pub fn suin_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, a: f64, z: f64, lo: f64, hi: f64, f: f64, roof: &SuinRoof) {
    let &SuinRoof { plan, mid, half, step } = roof;
    let at = |x: f64| roof.at(x);
    let Plan { kind, slit, .. } = plan;
    let tone = station_survey(&b.course.line.code, &st.stop.code);
    let white = kind == Tent;
    let solid = kind == Vault;
    let beam = if white {
        0xe9e9e4
    } else if solid {
        0x2c8a73
    } else {
        tone.beam.unwrap_or(0x8b8986)
    };
    let ceiling: Shade =
        if white { 0xf4cfb8.into() } else { tint(if solid { 0x5f7f76 } else { tone.ceiling.unwrap_or(0x6b6966) }, 1.8).into() };
    let post = tone.post_color.unwrap_or(0xa5a29d);
    let skin = if white {
        0xf0eee8
    } else if solid {
        0xd9dbd8
    } else {
        0x8f9294
    };
    let n = js::round((z - a) / plan.pitch);
    let pitch = (z - a) / n;
    let parts = if plan.power == 1. { 3. } else { 6. };
    // At Incheon Nonhyeon it ends above the platforms. The outer roads lie under the sky, and
    // only slanting struts cross them to the arched wall (3576, 5100, 30131, 38998).
    let short = kind == Wing && !WEB_LOOK;
    let reach = if short { js::max_of(aprons.iter().flat_map(|p| [mid - p.left, p.right - mid])) + 0.3 } else { half };
    let rim = if short { at(mid + reach) } else { plan.eave };
    let cuts: Vec<f64> = js::range_to(0., parts).map(|i| reach - (reach - slit) * i / parts).collect();
    if let Some(step) = step {
        stepped(b, roof, step, a, z, n, beam, skin, ceiling);
    }
    let halves: &[f64] = if step.is_some() { &[] } else { &[-1., 1.] };
    for &s in halves {
        let row: Vec<f64> = cuts.iter().map(|q| mid + s * q).collect();
        let over: Vec<_> = row.iter().map(|&x| P(x, at(x) + 0.3)).collect();
        let under: Vec<_> = row.iter().map(|&x| P(x, at(x))).collect();
        // The fabric of Wolgot sheds the snow, est.
        let key = if white { Mat::BASE } else { open_concrete::sheet(b, &over) };
        b.sweep(key, a - 0.8, z + 0.8, &over, skin, 1.6, 3.2);
        // Daylight comes through the fabric at Wolgot and lights it from behind.
        if white && !b.kit.has(DAYLIGHT) {
            b.kit.set("arex-skylight", crate::material::Material { color: color(0xc5e7ff), ..crate::material::Material::basic() });
        }
        b.sweep(if white { DAYLIGHT } else { Mat::BASE }, a - 0.8, z + 0.8, &under, ceiling, 1.6, 3.2);
        let edge = [
            P(mid + s * reach, rim - 0.12),
            P(mid + s * (reach + 0.1), rim - 0.12),
            P(mid + s * (reach + 0.1), rim + 0.36),
            P(mid + s * reach, rim + 0.36),
        ];
        b.sweep(Mat::PAINT, a - 0.8, z + 0.8, &edge, if solid { 0xe2e3de } else { beam }, 1., 3.2);
        if !solid {
            let curb = [
                P(mid + s * slit, at(mid + slit) - 0.1),
                P(mid + s * slit, at(mid + slit) + 0.5),
                P(mid + s * (slit + 0.13), at(mid + slit) + 0.5),
            ];
            b.sweep(Mat::PAINT, a - 0.8, z + 0.8, &curb, beam, 1., 3.2);
        }
        // Purlins run between the main frames.
        if !white {
            for q in js::upto(slit + 1.2, reach - 0.3, if kind == Truss { 1.55 } else { 1.9 }) {
                let x = mid + s * q;
                let y = at(x);
                b.sweep(Mat::PAINT, a, z, &[P(x - 0.05, y), P(x - 0.05, y - 0.15), P(x + 0.05, y - 0.15), P(x + 0.05, y)], beam, 1., 3.2);
            }
        }
    }
    if kind == Hall && step.is_none() {
        for i in js::range(0., n) {
            for s in [-1., 1.] {
                for q in [0.42, 0.68] {
                    // Flat roof lights between the purlins, read from below as bright panels.
                    let x = mid + s * half * q;
                    let u = x - 0.62;
                    let v = x + 0.62;
                    let d = a + (i + 0.5) * pitch;
                    b.sweep(Mat::LAMP, d - 1.5, d + 1.5, &[P(u, at(u) - 0.012), P(v, at(v) - 0.012)], 0xe2ebee, 1., 3.2);
                }
            }
        }
    }
    let lid = at(mid + slit) + 0.42;
    if !solid && step.is_none() {
        let peak = lid + if kind == Truss { 0.35 } else { 0.12 };
        b.sweep(Mat::GLASS, a - 0.8, z + 0.8, &[P(mid - slit, lid), P(mid, peak), P(mid + slit, lid)], 0xe6eff0, 1., 3.2);
    }
    for i in js::range_to(0., n) {
        let d = if i == 0. {
            a + 0.2
        } else if i == n {
            z - 0.2
        } else {
            a + i * pitch
        };
        if let Some(step) = step {
            for low in [false, true] {
                stepped_beam(b, d, roof, step, low, beam);
            }
        } else {
            frame(b, d, roof, &cuts, beam);
        }
        if i < n && !solid && step.is_none() {
            for k in [1., 2.] {
                b.box_(Mat::PAINT, d + pitch * k / 3., mid, lid - 0.05, 2. * slit, 0.08, 0.07, beam);
            }
        }
        for s in [-1., 1.] {
            let wall = if s < 0. { lo } else { hi };
            let y = plan.eave - 0.2;
            match kind {
                // A row of brown columns between the escalators and a passage along the windows,
                // with a lattice girder at their heads (375, 27749, 27797).
                Truss if !WEB_LOOK => {
                    let x = wall - s * 1.35;
                    let top = at(x) - 0.62;
                    b.box_(Mat::PAINT, d, x, (top + f) / 2., 0.36, top - f, 0.36, 0xa98a78);
                    cross_beam(b, Mat::PAINT, d, x, top - 1.1, wall - s * 0.1, y - 0.2, 0.14, 0.14, beam);
                    if i < n {
                        let next = if i == n - 1. { z - 0.2 } else { a + (i + 1.) * pitch };
                        let (low, high) = (top - 0.75, top - 0.2);
                        for h in [low, high] {
                            b.box_(Mat::PAINT, (d + next) / 2., x, h, 0.1, 0.09, next - d, beam);
                        }
                        for k in js::range(0., 8.) {
                            let (u, v) = (d + (next - d) * k / 8., d + (next - d) * (k + 1.) / 8.);
                            let (p, q) = if k % 2. == 0. { (low, high) } else { (high, low) };
                            b.rod(Mat::PAINT, b.coord(u, x, p), b.coord(v, x, q), 0.03, beam, 0.);
                        }
                    }
                }
                // Painted columns stand clear of the window line.
                Truss => b.box_(Mat::PAINT, d, wall - s * 0.24, (y + f) / 2., 0.36, y - f, 0.36, 0xa98a78),
                Gable => {
                    b.box_(Mat::PAINT, d, wall - s * 0.2, (y + f) / 2., 0.34, y - f, 0.26, beam);
                    cross_beam(b, Mat::PAINT, d, wall - s * 0.3, f + 3.1, wall - s * 1.15, at(wall - s * 1.15) - 0.36, 0.2, 0.24, beam);
                }
                Shell => b.box_(Mat::PAINT, d, wall - s * 0.12, (y + f) / 2., 0.3, y - f, 0.62, post),
                Vault => {
                    // Deep plastered piers stand on both sides of the wall.
                    b.box_(Mat::BASE, d, wall - s * 0.2, (y + f) / 2., 0.78, y - f, 0.72, 0xdcdcd6);
                    b.box_(Mat::BASE, d, wall + s * 0.24, 1.25, 0.36, 8.7, 0.62, 0xd3d0c7);
                    b.rod(
                        Mat::PAINT,
                        b.coord(d, wall + s * 0.3, y - 0.9),
                        b.coord(d, mid + s * (half - 0.1), y + 0.02),
                        0.06,
                        0xd9dad6,
                        0.,
                    );
                }
                Wing => {
                    b.box_(Mat::PAINT, d, wall, (y - 1.) / 2. + 0.5, 0.24, y + 1., 0.24, beam);
                    if short {
                        cross_beam(b, Mat::PAINT, d, mid + s * reach, rim - 0.3, wall, y - 0.12, 0.12, 0.16, beam);
                    }
                }
                Tent | Hall => {
                    let at = js::max(a + pitch * 0.2, js::min(z - pitch * 0.2, d));
                    funnel(b, at, wall, s, plan.over, plan.eave, pitch, f + 1.25);
                }
            }
        }
    }
    for s in [-1., 1.] {
        let wall = if s < 0. { lo } else { hi };
        if solid {
            arches(b, a, z, wall, s, n, f + 1.3, f + 3., f + 3.55, plan.eave, -3.1, 0x7fa3a6);
        } else {
            wall_line(b, a, z, wall, s, f, &plan, st.d);
        }
    }
    // Songdo has doors towards the running lines only. The faces of the loops
    // have a steel railing behind the yellow line.
    if st.stop.code == "K267" {
        for p in aprons {
            let (outer, s) = if p.left + p.right < lo + hi { (p.left, 1.) } else { (p.right, -1.) };
            let x = outer + s * 0.42;
            b.sweep(open_concrete::tactile(b, Mat::RIBS, true), a, z, &[P(x + s * 0.3, f + 0.0105), P(x + s * 0.6, f + 0.0105)], 0xf6ecdc, 0.29, 3.2);
            for h in [0.34, 0.72, 1.12] {
                let rail = [P(x, f + h - 0.022), P(x - s * 0.03, f + h), P(x, f + h + 0.022), P(x + s * 0.03, f + h), P(x, f + h - 0.022)];
                b.sweep(Mat::STEEL, a + 0.4, z - 0.4, &rail, 0xa9aeb0, 1., 3.2);
            }
            let n = js::round((z - a - 0.8) / 2.);
            for i in js::range_to(0., n) {
                b.pole(Mat::STEEL, a + 0.4 + (z - a - 0.8) * i / n, x, f + 0.57, 0.026, 1.14, 0xa9aeb0);
            }
        }
    }
    if !solid {
        columns(b, st, aprons, f, a, z, roof, post, tone.round, tone.base);
    }
    building(b, st, a, z, lo, hi, kind, labels);
}

/// Both parts of a roof with a step and the panes between them.
#[allow(clippy::too_many_arguments)]
fn stepped(b: &Batch, roof: &SuinRoof, step: Step, a: f64, z: f64, n: f64, beam: u32, skin: u32, ceiling: Shade) {
    let &SuinRoof { plan, mid, half, .. } = roof;
    let (from, to) = (a - 0.8, z + 0.8);
    for low in [true, false] {
        let s = if low { step.low } else { -step.low };
        let wall = mid + s * half;
        let y = |x: f64| roof.part(step, x, low);
        let xs = stepped_cuts(roof, step, low);
        let over: Vec<_> = xs.iter().map(|&x| P(x, y(x) + 0.3)).collect();
        let under: Vec<_> = xs.iter().map(|&x| P(x, y(x))).collect();
        b.sweep(open_concrete::sheet(b, &over), from, to, &over, skin, 1.6, 3.2);
        b.sweep(Mat::BASE, from, to, &under, ceiling, 1.6, 3.2);
        let edge = [
            P(wall, plan.eave - 0.12),
            P(wall + s * 0.1, plan.eave - 0.12),
            P(wall + s * 0.1, plan.eave + 0.36),
            P(wall, plan.eave + 0.36),
        ];
        b.sweep(Mat::PAINT, from, to, &edge, beam, 1., 3.2);
        let reach = js::abs(wall - step.x);
        for q in js::upto(1.2, reach - 0.3, 1.9) {
            let x = step.x + s * q;
            let h = y(x);
            b.sweep(Mat::PAINT, a, z, &[P(x - 0.05, h), P(x - 0.05, h - 0.15), P(x + 0.05, h - 0.15), P(x + 0.05, h)], beam, 1., 3.2);
        }
        // Flat roof lights between the purlins (948, 4752).
        for i in js::range(0., n) {
            let d = a + (i + 0.5) * (z - a) / n;
            for t in if low { &[0.4][..] } else { &[0.3, 0.6] } {
                let x = step.x + s * reach * t;
                let (u, v) = (x - 0.62, x + 0.62);
                b.sweep(Mat::LAMP, d - 1.5, d + 1.5, &[P(u, y(u) - 0.012), P(v, y(v) - 0.012)], 0xe2ebee, 1., 3.2);
            }
        }
    }
    let (foot, head) = (plan.crown - STEP + 0.3, plan.crown);
    b.sweep(Mat::GLASS, from, to, &[P(step.x, foot), P(step.x, head)], 0xe6eff0, 1., 3.2);
    for h in [foot - 0.3, foot, head - 0.1] {
        b.box_(Mat::PAINT, (from + to) / 2., step.x, h, 0.12, 0.12, to - from, beam);
    }
    let m = js::round((z - a) / 1.9);
    for i in js::range_to(0., m) {
        b.box_(Mat::PAINT, a + (z - a) * i / m, step.x, (foot + head) / 2., 0.08, head - foot, 0.06, beam);
    }
}
/// Places across one part, from the wall to the step.
fn stepped_cuts(roof: &SuinRoof, step: Step, low: bool) -> Vec<f64> {
    let wall = roof.mid + roof.half * if low { step.low } else { -step.low };
    js::range_to(0., 8.).map(|i| wall + (step.x - wall) * i / 8.).collect()
}
fn stepped_beam(b: &Batch, d: f64, roof: &SuinRoof, step: Step, low: bool, color: u32) {
    for w in stepped_cuts(roof, step, low).windows(2) {
        cross_beam(b, Mat::PAINT, d, w[0], roof.part(step, w[0], low) - 0.3, w[1], roof.part(step, w[1], low) - 0.3, 0.2, 0.5, color);
    }
}

/// Plastered wall with one flat-arched window in every bay.
#[allow(clippy::too_many_arguments)]
fn arches(b: &Batch, a: f64, z: f64, x: f64, s: f64, n: f64, sill: f64, spring: f64, head: f64, top: f64, foot: f64, glass: u32) {
    let w = (z - a) / n;
    let r = w / 2. - 0.42;
    let wall = 0xd6d2c9;
    b.sweep(Mat::BASE, a, z, &[P(x + s * 0.07, foot), P(x + s * 0.07, sill), P(x - s * 0.09, sill), P(x - s * 0.09, foot)], wall, 1.6, 3.2);
    b.sweep(Mat::GLASS, a, z, &[P(x, sill), P(x, head)], glass, 1., 3.2);
    b.sweep(Mat::BASE, a, z, &[P(x + s * 0.07, head), P(x + s * 0.07, top)], wall, 1.6, 3.2);
    b.sweep(Mat::BASE, a, z, &[P(x - s * 0.09, top), P(x - s * 0.09, head)], 0xe0e0da, 1.6, 3.2);
    for y in [sill + 0.03, sill + 0.55] {
        b.sweep(Mat::PAINT, a, z, &[P(x - s * 0.05, y), P(x - s * 0.05, y + 0.06), P(x + s * 0.05, y + 0.06)], 0x5d686b, 1., 3.2);
    }
    let arc = |u: f64| spring + (head - spring) * (1. - js::pow(u / r, 2.));
    for i in js::range(0., n) {
        let d = a + (i + 0.5) * w;
        for k in [-1., -0.5, 0., 0.5, 1.] {
            let y = arc(k * r * 0.98);
            b.box_(Mat::PAINT, d + k * r * 0.98, x, (sill + y) / 2., 0.1, y - sill, 0.06, 0x5d686b);
        }
        for o in [-1., 1.] {
            b.box_(Mat::BASE, d + o * (w / 2. - 0.21), x, (sill + head) / 2., 0.15, head - sill, 0.42, wall);
        }
        // Infill between the arch and the wall above it.
        for j in js::range(0., 6.) {
            let u = -r + 2. * r * j / 6.;
            let v = -r + 2. * r * (j + 1.) / 6.;
            for q in [x - s * 0.085, x + s * 0.065] {
                let p = [b.coord(d + u, q, arc(u)), b.coord(d + v, q, arc(v)), b.coord(d + v, q, head), b.coord(d + u, q, head)];
                b.quad(Mat::BASE, p[0], p[1], p[2], p[3], wall, 1.);
                b.quad(Mat::BASE, p[3], p[2], p[1], p[0], wall, 1.);
            }
        }
    }
}

/// Main frame. The pierced girders have two chords with short webs.
fn frame(b: &Batch, d: f64, roof: &SuinRoof, cuts: &[f64], color: u32) {
    let &SuinRoof { plan, mid, .. } = roof;
    let xs: Vec<f64> = cuts.iter().map(|q| mid - q).chain(cuts.iter().rev().map(|q| mid + q)).collect();
    let pierced = plan.kind == Truss || plan.kind == Shell;
    for w in xs.windows(2) {
        let (u, v) = (w[0], w[1]);
        let y = roof.at(u);
        let h = roof.at(v);
        if pierced {
            cross_beam(b, Mat::PAINT, d, u, y - 0.2, v, h - 0.2, 0.15, 0.13, color);
            cross_beam(b, Mat::PAINT, d, u, y - 0.58, v, h - 0.58, 0.15, 0.13, color);
            let web = js::max(1., js::round(js::abs(v - u) / 0.95));
            for k in js::range(0., web) {
                let t = k / web;
                b.box_(Mat::PAINT, d, u + (v - u) * t, y + (h - y) * t - 0.39, 0.34, 0.34, 0.05, color);
            }
        } else {
            cross_beam(b, Mat::PAINT, d, u, y - 0.3, v, h - 0.3, 0.2, if plan.kind == Tent { 0.26 } else { 0.5 }, color);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn wall_line(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64, plan: &Plan, centre: f64) {
    let &Plan { kind, eave, .. } = plan;
    let panel = match kind {
        Hall => 0xcdc8ba,
        Truss => 0xe3e0d8,
        Gable => 0xa7a49b,
        Shell => 0xc6bcae,
        Tent => 0xd9d8d2,
        Wing => 0xdcdbd7,
        Vault => 0xd6d2c9,
    };
    let pane = if kind == Truss { 0xb6d6d6 } else { 0x9fcfc6 };
    let metal = if kind == Gable { 0x7b7d7e } else { 0xd2d4d2 };
    let sill = f + match kind {
        Shell | Hall => 1.15,
        Gable => 0.95,
        Truss => 0.5,
        _ => 1.25,
    };
    let head = match kind {
        Tent => f + 3.1,
        Wing => f + 3.2,
        Gable => f + 2.35,
        _ => eave,
    };
    // The panels lie outside the edge of the deck and its parapet.
    b.sweep(Mat::BASE, a, z, &[P(x + s * 0.05, -3.1), P(x + s * 0.05, sill), P(x - s * 0.15, sill), P(x - s * 0.15, f - 0.1)], panel, 1.6, 3.2);
    b.sweep(Mat::GLASS, a, z, &[P(x, sill), P(x, head)], pane, 1., 3.2);
    if kind == Gable {
        b.sweep(Mat::BASE, a, z, &[P(x, head), P(x, eave), P(x - s * 0.12, eave), P(x - s * 0.12, head)], panel, 1.6, 3.2);
        for y in js::upto(head + 0.5, eave, 0.5) {
            b.sweep(Mat::BASE, a, z, &[P(x + s * 0.012, y), P(x + s * 0.012, y + 0.03)], 0x7d7a74, 1., 3.2);
        }
        for y in js::upto(-2.7, sill - 0.1, 0.5) {
            b.sweep(Mat::BASE, a, z, &[P(x + s * 0.056, y), P(x + s * 0.056, y + 0.03)], 0x7d7a74, 1., 3.2);
        }
    }
    let rows = match kind {
        Shell | Hall => vec![sill, f + 1.95, f + 3.5, head - 0.06],
        Truss => vec![sill, f + 1.35, f + 2.6, f + 3.9, head - 0.06],
        _ => vec![sill, (sill + head) / 2., head - 0.06],
    };
    for y in rows {
        b.sweep(Mat::PAINT, a, z, &[P(x - s * 0.06, y), P(x - s * 0.06, y + 0.07), P(x + s * 0.05, y + 0.07)], metal, 1., 3.2);
    }
    let n = js::round((z - a) / 1.8);
    for i in js::range_to(0., n) {
        b.box_(Mat::PAINT, a + (z - a) * i / n, x, (sill + head) / 2., 0.12, head - sill, 0.07, metal);
    }
    if kind == Gable {
        // Leaning strips of glass cut through the closed upper wall.
        for d in js::upto(a + 3., z - 3., 9.4) {
            for t in [0., 1.5] {
                let i = |p: f64, y: f64| b.coord(p, x - s * 0.14, y);
                b.quad(
                    Mat::GLASS,
                    i(d + t, head),
                    i(d + t + 0.34, head),
                    i(d + t + 1.5, eave - 0.3),
                    i(d + t + 1.16, eave - 0.3),
                    0xa9d6c8,
                    1.,
                );
                let o = |p: f64, y: f64| b.coord(p, x + s * 0.03, y);
                b.quad(
                    Mat::GLASS,
                    o(d + t, head),
                    o(d + t + 0.34, head),
                    o(d + t + 1.5, eave - 0.3),
                    o(d + t + 1.16, eave - 0.3),
                    0x86b7ab,
                    1.,
                );
                // Outside, the strip goes on down to the soffit of the hall (25055, 38984).
                let g = |y: f64| d + t + 1.16 * (y - head) / (eave - 0.3 - head);
                let e = |p: f64, y: f64| b.coord(p, x + s * 0.07, y);
                b.quad(Mat::STEEL, e(g(-3.1), -3.1), e(g(-3.1) + 0.34, -3.1), e(g(sill) + 0.34, sill), e(g(sill), sill), 0x4f8a82, 1.);
            }
        }
    }
    if kind == Wing {
        // Row of half-round frames above the windows.
        let m = js::round((z - a) / 5.4);
        let w = (z - a) / m;
        let r = w / 2. - 0.25;
        for i in js::range(0., m) {
            let d = a + (i + 0.5) * w;
            if js::abs(d - centre) < w {
                continue;
            }
            for j in js::range(0., 8.) {
                let u = PI * j / 8.;
                let v = PI * (j + 1.) / 8.;
                let p = b.coord(d + r * js::cos(u), x, head + 0.72 * r * js::sin(u));
                let q = b.coord(d + r * js::cos(v), x, head + 0.72 * r * js::sin(v));
                b.rod(Mat::PAINT, p, q, 0.075, 0x9a9c9b, 0.2);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn columns(
    b: &Batch,
    st: &Platform,
    aprons: &[Apron],
    f: f64,
    a: f64,
    z: f64,
    roof: &SuinRoof,
    post: u32,
    round: Option<bool>,
    base: Option<u32>,
) {
    let plan = &roof.plan;
    let access = platform_access(&b.course, st);
    let n = js::ceil((z - a) / plan.pitch);
    let pitch = (z - a) / n;
    let island = st.layout.as_deref() == Some("island") || st.siding.as_deref() == Some("inner");
    let square = round == Some(false);
    // Where only every other bay has a column, they are counted from the start of the
    // line, so that trains of both directions see them at the same places.
    let odd = if !WEB_LOOK && b.course.dir < 0. { (n - 1.) % 2. } else { 0. };
    for p in aprons {
        let s = if p.left > 0. { 1. } else { -1. };
        let w = p.right - p.left;
        let x = (p.left + p.right) / 2. + if island { 0. } else { s * (w / 2. - 2.15) };
        for i in js::range(0., n) {
            let d = a + (i + 0.5) * pitch;
            if js::abs(d - access) < 8.6 {
                // Beside the walls of the escalators of Incheon Nonhyeon (6024, 3576).
                if plan.kind == Wing && !WEB_LOOK {
                    for q in [x - 2.1, x + 2.1] {
                        let h = roof.at(q) - 0.3;
                        b.upright(d, q, 0.33, f);
                        b.pole(Mat::PAINT, d, q, (h + f) / 2., 0.33, h - f, post);
                        b.pole(Mat::STEEL, d, q, f + 0.08, 0.355, 0.16, base.unwrap_or(0x3b3836));
                    }
                }
                continue;
            }
            if plan.kind == Truss || plan.kind == Gable {
                // Four tubes above a stainless casing carry signs, not the roof.
                if i % 2. != odd {
                    continue;
                }
                b.upright(d, x, 0.2, f);
                b.box_(Mat::STEEL, d, x, f + 0.46, 0.4, 0.92, 0.4, 0xa3a19d);
                for u in [-1., 1.] {
                    for v in [-1., 1.] {
                        b.pole(Mat::PAINT, d + u * 0.13, x + v * 0.13, f + 2.3, 0.045, 2.76, 0xb9b8b4);
                    }
                }
                b.box_(Mat::STEEL, d, x, f + 3.7, 0.36, 0.07, 0.36, 0xa3a19d);
                continue;
            }
            let h = roof.at(x) - 0.3;
            if plan.kind == Hall {
                // White columns stand on a waist-high olive base.
                b.upright(d, x, 0.375, f);
                b.pole(Mat::PAINT, d, x, (h + f) / 2., 0.36, h - f, post);
                b.pole(Mat::BASE, d, x, f + 0.7, 0.375, 1.4, base.unwrap_or(0xaba58f));
                b.pole(Mat::STEEL, d, x, f + 0.06, 0.4, 0.12, 0x4a4642);
                continue;
            }
            let r = if plan.kind == Wing { 0.33 } else { 0.24 };
            if plan.kind == Shell && i % 2. != odd {
                continue;
            }
            b.upright(d, x, if square { r * 0.85 } else { r }, f);
            if square {
                b.box_(Mat::PAINT, d, x, (h + f) / 2., r * 1.7, h - f, r * 1.7, post);
                b.box_(Mat::STEEL, d, x, f + 0.08, r * 1.7 + 0.05, 0.16, r * 1.7 + 0.05, base.unwrap_or(0x55524f));
            } else {
                b.pole(Mat::PAINT, d, x, (h + f) / 2., r, h - f, post);
                b.pole(Mat::STEEL, d, x, f + 0.08, r + 0.025, 0.16, base.unwrap_or(0x3b3836));
            }
            if plan.kind == Wing {
                // Thin terracotta joints between the curved panels (photographs 3576, 6024 and 33751).
                for y in [1.2, 2.5, 3.8] {
                    if f + y < h {
                        b.pole(Mat::PAINT, d, x, f + y, r + 0.004, 0.016, 0xb07a62);
                    }
                }
                for k in js::range(0., 4.) {
                    let t = (k + 0.5) * PI / 2.;
                    let (q, m, l) = (x + js::sin(t) * r, (h + f + 0.16) / 2., h - f - 0.16);
                    b.box_(Mat::PAINT, d + js::cos(t) * r, q, m, 0.016, l, 0.016, 0xb07a62);
                }
                for k in [-1., 1.] {
                    let q = x + k * 2.1;
                    b.rod(Mat::PAINT, b.coord(d, x, h - 1.5), b.coord(d, q, roof.at(q) - 0.34), 0.07, 0xb9bab6, 0.14);
                }
            }
        }
    }
}

/// The pavement on one side of Incheon Nonhyeon, before a wall at `x`: from and
/// to along the line, then across it.
fn wing_paving(st: &Platform, x: f64, s: f64) -> [f64; 4] {
    [st.d - 25., st.d + 25., x + s * 0.1, x + s * 14.]
}
/// The same for a place outside the station. The walls stand outside the inner
/// roads there.
pub fn nonhyeon_paving(c: &Course, st: &Platform, s: f64) -> [f64; 4] {
    let reach = 2.36 + SKIRT - siding_at(c, st.d);
    wing_paving(st, if s < 0. { -reach } else { gap_at(c, st.d) + reach }, s)
}
/// And before the hall of Soraepogu, whose walls follow the platforms.
pub fn sorae_paving(c: &Course, st: &Platform, s: f64) -> [f64; 4] {
    let reach = st.edge + st.width.unwrap_or(5.8) + SKIRT;
    sorae_yard(st, if s < 0. { -reach } else { gap_at(c, st.d) + reach }, s, SORAE_HALF)
}

/// How far the walls stand outside the platforms and the outer roads.
const SKIRT: f64 = 0.12;
/// The hall stands on the street below the platforms. Side skirts follow the
/// whole deck, and the enclosed part is limited to the middle of the station.
#[allow(clippy::too_many_arguments)]
fn building(b: &Batch, st: &Platform, a: f64, z: f64, lo: f64, hi: f64, kind: Kind, labels: &Signs) {
    let l = lo - SKIRT;
    let r = hi + SKIRT;
    let mid = (l + r) / 2.;
    let span = match kind {
        Vault => z - a,
        Gable => 40.,
        _ => 46.,
    };
    // The hall for people on foot lies towards one end of the building. Incheon
    // Nonhyeon hangs above a street, so its building goes on to the end of it.
    let room = station_hall(&b.course, st).filter(|room| room.under);
    let hung = room.as_ref().filter(|_| kind == Wing);
    let u = js::max(a, st.d - span / 2.);
    let v = js::min(z, hung.map_or(st.d + span / 2., |room| room.z + 1.9));
    let foot = js::min_of([u, st.d, v].map(|d| rail_foot(&b.course, d, mid, -30., r - l, 1.)));
    if foot > -4.6 {
        return;
    }
    let (wall, trim) = match kind {
        Hall => (0xcac5b7, 0x6d7a78),
        Truss => (0xe2dfd7, 0x6ea3a4),
        Gable => (0xa7a49b, 0x5f7f7c),
        Shell => (0xcfc5b7, 0x9b8f82),
        Tent => (0x9fb4bd, 0x7d9fa8),
        Wing => (0xe0dfdb, 0x5d7f72),
        Vault => (0xd6d2c9, 0x5a4338),
    };
    // An end wall, left open where the hall passes through it.
    let end = |d: f64, low: f64| {
        let (top, p, q) = (-1.36, l + 0.15, r - 0.15);
        let part = |m: f64, n: f64, y: f64, h: f64| {
            if n - m > 0.02 && h - y > 0.02 {
                b.box_(Mat::BASE, d, (m + n) / 2., (y + h) / 2., n - m, h - y, 0.12, wall);
            }
        };
        match &room {
            Some(room) if d >= room.a - 0.3 && d <= room.z + 2. => {
                let (m, n) = (room.left - 0.13, room.right + 0.13);
                part(p, m, low, top);
                part(n, q, low, top);
                part(m, n, low, room.y - 0.36);
            }
            _ => part(p, q, low, top),
        }
    };
    if matches!(kind, Truss | Tent | Wing) {
        // The hall under Incheon Nonhyeon hangs above the street.
        let hall = match hung {
            Some(room) => room.y - 0.36,
            None if kind == Wing => js::min(-3.6, js::max(foot + 4.2, -5.)),
            None => foot,
        };
        for s in [-1., 1.] {
            let x = if s < 0. { l } else { r };
            if kind == Tent {
                wolgot_front(b, st, labels, x, s, u, v, (v - u) / 6., -3.1);
                continue;
            }
            b.sweep(Mat::BASE, u, v, &[P(x, hall), P(x, -3.1)], wall, 1.6, 3.2);
            if kind == Truss {
                sorae_front(b, st, labels, x, s, js::min_of([SORAE_HALF, st.d - a - 2., z - st.d - 2.]), 5.7);
            } else {
                nonhyeon_front(b, st, labels, x, s, hall);
                letters(b, labels.exterior, st.d, x + s * 0.4, 3.1, 1.05, s);
                let [a, z, near, far] = wing_paving(st, x, s);
                pave(b, a, z, near, far, &BRICK);
            }
        }
        for d in [u, v] {
            end(d, hall);
        }
        if kind == Wing {
            hall_piers(b, u, v, l, r, hall);
        }
        return;
    }
    for s in [-1., 1.] {
        let x = if s < 0. { l } else { r };
        if kind == Vault {
            // The arcade continues below the whole length of the platforms.
            let n = js::round((v - u) / 6.5);
            arches(b, u, v, x, s, n, foot + 0.5, foot + 2.4, foot + 3.3, -3.1, foot, 0x4fb0ac);
            for i in js::range_to(0., n) {
                b.box_(Mat::BASE, u + (v - u) * i / n, x + s * 0.14, (foot - 3.1) / 2., 0.36, -3.1 - foot, 0.62, 0xd3d0c7);
            }
        } else {
            b.sweep(Mat::BASE, u, v, &[P(x, foot), P(x, -3.1)], wall, 1.6, 3.2);
        }
        for y in js::upto(foot + 1.3, -3.2, 1.3) {
            b.sweep(Mat::BASE, u, v, &[P(x + s * 0.006, y), P(x + s * 0.006, y + 0.025)], 0x9b9890, 1., 3.2);
        }
        // Dark teal glazing on both sides of the doors at Hogupo.
        if kind == Gable {
            for o in [-1., 1.] {
                let w = span / 2. - 11.;
                let d = st.d + o * (11. + w / 2.);
                let n = js::round(w / 1.5);
                let mid = (foot - 3.4) / 2. + 0.1;
                b.box_(Mat::STEEL, d, x + s * 0.03, mid, 0.05, -3.6 - foot, w, 0x2f5f5c);
                for i in js::range_to(0., n) {
                    b.box_(Mat::PAINT, d - w / 2. + w * i / n, x + s * 0.07, mid, 0.05, -3.6 - foot, 0.07, 0x8fa09d);
                }
                for y in js::upto(foot + 1.5, -3.8, 1.5) {
                    b.box_(Mat::PAINT, d, x + s * 0.07, y, 0.05, 0.07, w, 0x8fa09d);
                }
            }
        }
        entrance(b, st, kind, labels, x, s, foot, trim);
    }
    for d in [u, v] {
        end(d, foot);
    }
}

/// Width of the glazed entrance, letter height and the level of the letters.
/// Read against doors 2.1 m high in the photographs of each station.
struct Front {
    glass: f64,
    canopy: f64,
    letter: f64,
    y: f64,
    paving: &'static Pavement,
    depth: f64,
}
fn front(kind: Kind) -> Front {
    let plain = Front { glass: 14.4, canopy: 0.5, letter: 1., y: -1.75, paving: &SLAB, depth: 0. };
    match kind {
        Hall => plain,
        Vault => Front { glass: 5.8, canopy: 0.34, letter: 1.55, y: -0.4, depth: 22., ..plain },
        Truss => Front { glass: 34., canopy: 1.05, letter: 1.6, y: -1.62, paving: &SETT, depth: 15. },
        Tent => Front { glass: 30., canopy: 0.9, letter: 1.5, y: 2.5, depth: 20., ..plain },
        Gable => Front { glass: 20., letter: 1.1, depth: 9., ..plain },
        Wing => Front { letter: 1.05, y: -1.6, depth: 8., ..plain },
        Shell => Front { letter: 0.95, depth: 9., ..plain },
    }
}
#[allow(clippy::too_many_arguments)]
fn entrance(b: &Batch, st: &Platform, kind: Kind, labels: &Signs, x: f64, s: f64, foot: f64, trim: u32) {
    let Front { glass, canopy, letter, y, paving, depth } = front(kind);
    let d = st.d;
    let dir = b.course.dir;
    let brown = 0x4f3a34;
    b.box_(Mat::GLASS, d, x + s * 0.03, foot + 1.75, 0.05, 3.3, glass, 0x40605f);
    let n = js::round(glass / 1.8);
    for i in js::range_to(0., n) {
        b.box_(Mat::PAINT, d - glass / 2. + i * glass / n, x + s * 0.06, foot + 1.75, 0.08, 3.3, 0.09, 0xcfd2d0);
    }
    b.box_(Mat::PAINT, d, x + s * 0.05, foot + 2.45, 0.1, 0.08, glass, 0xcfd2d0);
    let reach = match kind {
        Vault => 2.6,
        Truss | Tent => 1.7,
        _ => 1.1,
    };
    let beam = if kind == Vault { brown } else { trim };
    b.box_(Mat::PAINT, d, x + s * reach / 2., foot + 3.4 + canopy / 2., reach, canopy, glass + 4.6, beam);
    if kind == Vault {
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d + k * (glass / 2. + 1.6), x + s * (reach - 0.25), foot + 1.7, 0.22, 3.4, 0.22, brown);
        }
    } else {
        let (posts, pitch, r) = match kind {
            Truss => (&[-1.5, -0.5, 0.5, 1.5][..], 9., 0.6),
            Tent => (&[-1., 1.][..], 11., 0.42),
            _ => (&[-1., 1.][..], 7.9, 0.42),
        };
        for k in posts {
            b.pole(Mat::BASE, d + k * pitch, x + s * (reach - 0.5), foot + 1.7, r, 3.4, trim);
        }
    }
    gate_board(b, labels.entrance, d, x + s * (reach + 0.08), foot + 3.4 + canopy / 2., if canopy > 0.8 { 7.4 } else { 5.2 }, s);
    if kind == Shell {
        b.face(labels.exterior, d, x + s * 0.05, y, 8.2, 1.64, s * HALF, WHITE, 0.);
    } else if kind != Gable {
        letters(b, labels.exterior, d, x + s * if matches!(kind, Vault | Tent) { 0.42 } else { 0.06 }, y, letter, s);
    }
    if depth != 0. {
        pave(b, d - 25., d + 25., x + s * 0.1, x + s * depth, paving);
    }
    if kind == Vault {
        pylon(b, labels.pylon, d + s * 7.5, x + s * 9., 8.2);
        covered_walk(b, d - s * 3.6, -s * 7., x + s * 3., x + s * 22., brown);
        bollards(b, d + s * 0.6, x + s * 15., 3., 2.6);
    }
    // Hogupo. The lift tower rises well above the ridge beside the entrance.
    if kind == Gable && s == dir {
        lift_tower(b, d + s * 16., x + s * 2.3, labels, s);
    }
}

fn lift_tower(b: &Batch, d: f64, x: f64, labels: &Signs, s: f64) {
    let y = street(b, d, x);
    let top = y + 21.;
    let (w, l, h) = (4.4, 5.8, top - y);
    b.box_(Mat::BASE, d, x, (y + top) / 2., w, h, l, 0xdcdcd4);
    b.box_(Mat::BASE, d, x, top + 0.1, w + 0.2, 0.2, l + 0.2, 0xb6b8b4);
    for o in [-1., 1.] {
        b.box_(Mat::GLASS, d + o * (l / 2. + 0.03), x - s * 0.5, (y + top) / 2., 2.5, h - 1., 0.08, 0x3e7f80);
        for q in js::upto(y + 1.5, top - 0.6, 1.5) {
            b.box_(Mat::STEEL, d + o * (l / 2. + 0.08), x - s * 0.5, q, 2.5, 0.07, 0.06, 0xb9c6c5);
        }
    }
    let face = x + s * (w / 2. + 0.004);
    for q in js::upto(y + 1.2, top, 1.2) {
        b.box_(Mat::STEEL, d, face, q, 0.01, 0.025, l, 0xaaaaa3);
    }
    for o in [-1., 0., 1.] {
        b.box_(Mat::STEEL, d + o * l / 4., face, (y + top) / 2., 0.01, h, 0.025, 0xaaaaa3);
    }
    // Coloured panels are scattered on the grid of the cladding.
    for (o, i, n, c) in [
        (-1., 1., 4., 0xd9b272),
        (1., 2., 2., 0x86a34f),
        (-0.33, 5., 3., 0xaeb4ab),
        (0.33, 7., 3., 0xd9b272),
        (-1., 8., 3., 0xd9b272),
        (1., 9., 2., 0xaeb4ab),
        (-0.33, 11., 2., 0x86a34f),
        (0.33, 12., 2., 0x9aa89a),
    ] {
        b.box_(Mat::PAINT, d + o * l * 0.375, x + s * (w / 2. + 0.012), y + 1.2 * (i + n / 2.), 0.012, 1.2 * n - 0.04, l / 4. - 0.05, c);
    }
    letters(b, labels.exterior, d, x + s * (w / 2. + 0.05), top - 2.3, 0.95, s);
}
