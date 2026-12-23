//! src/scene/stations/ui-tunnel.ts
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js::{self, PI};
use crate::lines::smoothstep;
use crate::material::Mat;
use crate::scene::catenary_types::number;
use crate::scene::geometry::*;
use crate::scene::way::{Proportions, gap_at, proportions};
use std::sync::{Arc, OnceLock};

// Ui-Sinseol Line running tunnels, from a full cab ride listed in
// docs/seoul-station-survey.md. Two shield bores run from Sinseol-dong to a
// point just past the middle of Samyang–Hwagye. North of it, and around the
// stations and ventilation shafts, the line is a box with close wall piers.
// Fractions come from the running time between stations. Sizes are estimates
// against the 2.65 m wide cars.
/// Fractions of the shafts, and of the end of the bores where they stop
/// between the stations. The key is the lower number of the pair.
fn pair(code: f64) -> Option<(&'static [f64], Option<f64>)> {
    Some(match code as i32 {
        114 => (&[], Some(0.55)),
        115 => (&[0.45], None),
        116 => (&[0.35], None),
        118 => (&[0.6], None),
        117 | 119..=121 => (&[], None),
        _ => return None,
    })
}
const THROAT: f64 = 60.;
const SEPARATION: f64 = 7.2;
const SHAFT: f64 = 14.;
struct Bore {
    from: f64,
    to: f64,
    bores: Vec<[f64; 2]>,
}
struct Plan(Vec<Bore>);
fn plan(c: &Course) -> &[Bore] {
    &c.memo.peek(|| Plan(if c.line.code == "Kl" { c.stations.windows(2).filter_map(|w| bore(&w[0], &w[1])).collect() } else { vec![] })).0
}
fn bore(p: &Platform, q: &Platform) -> Option<Bore> {
    let code = |s: &Platform| number(&s.stop.code[1..]);
    let (shafts, end) = pair(js::min(code(p), code(q)))?;
    // Fractions are measured from the southern station of the pair.
    let south = code(p) > code(q);
    let from = p.d + p.half;
    let to = q.d - q.half;
    let at = |t: f64| if south { p.d + (q.d - p.d) * t } else { q.d - (q.d - p.d) * t };
    let mut a = from + THROAT;
    let mut z = to - THROAT;
    if let Some(end) = end {
        if south {
            z = js::min(z, at(end));
        } else {
            a = js::max(a, at(end));
        }
    }
    if z - a < 40. {
        return None;
    }
    let mut bores = vec![];
    let mut start = a;
    // No pair has two shafts, so their order needs no sorting.
    for &t in shafts {
        let d = at(t);
        bores.push([start, d - SHAFT]);
        start = d + SHAFT;
    }
    bores.push([start, z]);
    Some(Bore { from: a - THROAT, to: z + THROAT, bores })
}
pub fn ui_bore(c: &Course, d: f64) -> bool {
    plan(c).iter().any(|p| p.bores.iter().any(|&[a, z]| d >= a && d < z))
}
/// Every mouth of a bore, with the direction that leads into it.
pub fn ui_mouths(c: &Course) -> impl Iterator<Item = (f64, f64)> {
    plan(c).iter().flat_map(|p| p.bores.iter().flat_map(|&[a, z]| [(a, 1.), (z, -1.)]))
}
/// The tracks part before the bores, which need ground between them.
pub fn ui_spacing(c: &Course, d: f64, base: f64) -> f64 {
    let Some(p) = plan(c).iter().find(|v| v.from < d && d < v.to) else { return base };
    base + (SEPARATION - base) * smoothstep(p.from, p.from + THROAT, d) * (1. - smoothstep(p.to - THROAT, p.to, d))
}

/// Free half-width of a bore at a height above the rails.
pub fn ui_reach(y: f64) -> f64 {
    let (r, cy) = (2.85, 2.1);
    js::sqrt(js::max(0., r * r - js::pow(y - cy, 2.)))
}
fn ring(tube_r: f64, cy: f64) -> &'static Arc<Geometry> {
    static RING: OnceLock<Arc<Geometry>> = OnceLock::new();
    RING.get_or_init(|| {
        let half = SEPARATION / 2.;
        let q = js::acos((cy + 0.45) / tube_r);
        let mut face = Shape::new();
        face.move_to(-half, -0.45);
        face.absarc(0., cy, tube_r, -PI / 2. - q, -PI / 2. + q, true);
        face.line_to(half, -0.45);
        face.line_to(half, 5.6);
        face.line_to(-half, 5.6);
        face.close_path();
        let options = Extrude { depth: 0.5, curve_segments: 24, bevel_enabled: false, ..Default::default() };
        Arc::new(ExtrudeGeometry(&face, options).translate(0., 0., -0.25).bound())
    })
}
pub fn ui_mouth(b: &Batch, d: f64, into: f64) {
    let Proportions { tube_r, cy, .. } = proportions(&b.course);
    let ring = ring(tube_r, cy);
    for x in [0., SEPARATION] {
        b.place(ring, Mat::CEMENT, d, x, 0., 1., 1., 1., 0x89897f);
    }
    b.box_(Mat::RUBBER, d + into * 0.5, SEPARATION, cy, tube_r * 2., tube_r * 2., 0.1, 0x08090a);
    // Steps from the box floor up to the walkway.
    for i in js::range(0., 4.) {
        b.box_(Mat::STEEL, d - into * (0.42 + 0.28 * (3. - i)), 2.1, 0.02 + 0.2 * i, 0.62, 0.05, 0.28, 0x8d9191);
    }
}
fn repeat(a: f64, z: f64, pitch: f64, offset: f64, draw: impl Fn(f64)) {
    for i in js::upto(js::ceil((a - offset) / pitch), f64::INFINITY, 1.).take_while(|i| i * pitch + offset < z - 1e-5) {
        draw(i * pitch + offset);
    }
}
pub fn ui_tunnel(b: &Batch, a: f64, z: f64, tube: bool) {
    let c = &b.course;
    let Proportions { roof, side, tube_r, cy, .. } = proportions(c);
    let gap = |d: f64| gap_at(c, d);
    let glow = |d: f64, _x: f64, y: f64| {
        let pool = 0.5 + 0.5 * js::cos(2. * PI * (d - 1.25) / 12.);
        (1.05 + 1.5 * pool * pool) * (0.62 + 0.38 * js::min(1., js::max(0., y) / 1.5))
    };
    let bench = -1.86;
    let shelf = 1.;
    if tube {
        let profile: Vec<_> = js::range_to(0., 24.)
            .map(|i| {
                let t = PI * (1.32 - 1.64 * i / 24.);
                P(tube_r * js::cos(t), cy + tube_r * js::sin(t))
            })
            .collect();
        b.sweep_with(Mat::LINER, a, z, &profile, 0xb8b6b0, 4.8, 1.5, Sweep { lum: Some(&glow), ..Sweep::default() });
        b.sweep(Mat::BED, a, z, &[P(-2., -0.38), P(2., -0.38)], 0x4a4a4c, 3., 1.5);
        // Segment rings catch the lamps all the way down the bore.
        let joint = profile.iter().map(|&[x, y, _]| P(x * 0.995, cy + (y - cy) * 0.995)).collect::<Vec<_>>();
        repeat(a, z - 0.04, 1.5, 0., |d| b.sweep(Mat::BASE, d, d + 0.035, &joint, 0x6f6f6c, 1., 1.5));
        // Walkway towards the other bore, with a galvanised railing.
        let edge = 1.76;
        let deck = 0.8;
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P(edge, -0.4), P(edge, deck), P(js::sqrt(js::pow(tube_r, 2.) - js::pow(deck - cy, 2.)), deck)],
            0x8f8e8a,
            3.,
            1.5,
            Sweep { lum: Some(&glow), ..Sweep::default() },
        );
        for y in [1.32, 1.86] {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(edge + 0.03, y - 0.022), P(edge + 0.03, y + 0.022), P(edge + 0.075, y + 0.022), P(edge + 0.075, y - 0.022)],
                0xd3d6d6,
                1.,
                1.5,
            );
        }
        repeat(a, z, 1., 0.5, |d| b.box_(Mat::STEEL, d, edge + 0.052, (deck + 1.86) / 2., 0.045, 1.86 - deck, 0.045, 0xd3d6d6));
    } else {
        let middle = |d: f64| gap(d) / 2.;
        let span = |d: f64| (middle(d) + side) / side;
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[
                P3(-side, -0.4, 0.55),
                P(-side, 1.),
                P(-side, roof - 0.55),
                P3(-side + 0.41, roof, 0.8),
                P3(side - 0.41, roof, 0.8),
                P(side, roof - 0.55),
                P(side, 1.),
                P3(side, -0.4, 0.55),
            ],
            0xb3b1ab,
            4.8,
            1.5,
            Sweep { shift: Some(&middle), lum: Some(&glow), stretch: Some(&span), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::BED,
            a,
            z,
            &[P(-side, -0.38), P(side, -0.38)],
            0x4a4a4c,
            3.,
            1.5,
            Sweep { shift: Some(&middle), stretch: Some(&span), ..Sweep::default() },
        );
        // Narrow piers stand close to both tracks. They part with the tracks.
        repeat(a, z, 3., 1.5, |d| {
            let m = gap(d) / 2.;
            let pair = if m > 2.35 { [Some(1.95), Some(2. * m - 1.95)] } else { [Some(m), None] };
            for x in pair.into_iter().flatten() {
                b.box_(Mat::COLUMN, d, x, (roof - 0.38) / 2., 0.3, roof + 0.38, 0.82, 0xa5a39d);
            }
        });
    }
    for &s in if tube { &[-1.][..] } else { &[-1., 1.] } {
        // Concrete bench with the power cables lying on it.
        let axis = |d: f64| if s < 0. { 0. } else { gap(d) };
        let wall = if tube { js::sqrt(js::pow(tube_r, 2.) - js::pow(shelf - cy, 2.)) } else { side };
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P(s * wall, shelf), P(-s * bench, shelf), P(-s * bench, -0.4)],
            0xa09f9a,
            3.,
            1.5,
            Sweep { shift: Some(&axis), lum: Some(&glow), ..Sweep::default() },
        );
        for [q, y, r] in [[2.05, 1.08, 0.07], [2.24, 1.08, 0.07], [2.43, 1.07, 0.055], [2.56, 1.42, 0.03]] {
            b.sweep_with(
                Mat::RUBBER,
                a,
                z,
                &[P(s * q - r, y - r * 0.6), P(s * q - r * 0.6, y + r), P(s * q + r * 0.6, y + r), P(s * q + r, y - r * 0.6)],
                0x2c2d2f,
                1.,
                3.,
                Sweep { shift: Some(&axis), ..Sweep::default() },
            );
        }
        repeat(a, z, 24., 7., |d| b.box_(Mat::LAMP, d, axis(d) + s * 1.845, 0.62, 0.04, 0.24, 0.12, 0xdfe9e2));
    }
    let y = if tube { 2.95 } else { 2.9 };
    repeat(a, z, 12., 1.25, |d| {
        for s in [-1., 1.] {
            let x = (if s < 0. { 0. } else { if tube { 0. } else { gap(d) } })
                + s * ((if tube { js::sqrt(js::pow(tube_r, 2.) - js::pow(y - cy, 2.)) } else { side }) - 0.12);
            b.box_(Mat::STEEL, d, x, y, 0.14, 0.2, 1.3, 0x5a5c5e);
            b.box_(Mat::LAMP, d, x - s * 0.09, y, 0.06, 0.11, 1.2, 0xe6f0f5);
        }
    });
}
