//! src/scene/stations/platform-lift.ts
//!
//! Glazed lift shafts against the rear wall of a side platform. Sources and
//! what is estimated in docs/seoul-platform-form.md.
use crate::material::Mat;
use crate::scene::geometry::{Batch, P};
use crate::scene::platform_finish::TACTILE_TINT;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

/// `at` is the distance from the middle of the platform, clear of the stairs,
/// benches and lockers. `width` runs across the platform, `depth` along it.
#[derive(Clone, Copy)]
pub struct PlatformLift {
    pub at: f64,
    pub width: f64,
    pub depth: f64,
    glass: u32,
    frame: u32,
    /// Plain panels take the place of the glass on the platform side.
    flank: Option<u32>,
}
#[derive(Deserialize)]
struct Row<'a> {
    route: &'a str,
    id: &'a str,
    at: f64,
    width: f64,
    depth: f64,
    glass: &'a str,
    frame: &'a str,
    flank: Option<&'a str>,
}
fn color(s: &str) -> u32 {
    u32::from_str_radix(&s[1..], 16).unwrap()
}
static LIFTS: LazyLock<HashMap<(&str, &str), PlatformLift>> = LazyLock::new(|| {
    let rows: Vec<Row> = serde_json::from_str(include_str!("../../data/platform-lift.json")).unwrap();
    let lift = |r: Row<'static>| {
        let lift = PlatformLift {
            at: r.at,
            width: r.width,
            depth: r.depth,
            glass: color(r.glass),
            frame: color(r.frame),
            flank: r.flank.map(color),
        };
        ((r.route, r.id), lift)
    };
    rows.into_iter().map(lift).collect()
});
pub fn platform_lift(route: &str, id: &str) -> Option<PlatformLift> {
    LIFTS.get(&(route, id)).copied()
}
/// `wall` is the face of the wall and s points away from it, to the tracks.
/// The door faces the stairs.
pub fn lift_shaft(b: &Batch, o: &PlatformLift, d: f64, wall: f64, s: f64, f: f64, height: f64) {
    let w = o.width;
    let l = o.depth;
    let glass = o.glass;
    let frame = o.frame;
    let x = wall + s * (w / 2. + 0.06);
    let near = d - l / 2.;
    let far = d + l / 2.;
    let head = 2.42;
    let top = f + height;
    for u in [near, far] {
        for v in [-1., 1.] {
            b.box_(Mat::STEEL, u, x + v * (w / 2. - 0.05), f + height / 2., 0.1, height, 0.1, frame);
        }
    }
    // The header closes the shaft up to the ceiling.
    b.box_(Mat::STEEL, d, x, (f + head + top) / 2., w + 0.03, height - head, l + 0.13, frame);
    b.box_(Mat::STEEL, d, x, f + 0.07, w + 0.02, 0.14, l + 0.12, frame);
    let out = x + s * (w / 2. - 0.01);
    let pane = |q: f64, m: f64, h: f64, u: f64, t: f64, v: f64| b.box_(Mat::GLASS, q, m, f + h, u, t, v, glass);
    if let Some(flank) = o.flank {
        b.box_(Mat::PAINT, d, out, f + 1.28, 0.03, 2.28, l - 0.1, flank);
    } else {
        pane(d, out, 1.28, 0.02, 2.28, l - 0.1);
        b.box_(Mat::STEEL, d, out, f + 1.05, 0.05, 0.07, l - 0.1, frame);
    }
    pane(far, x, 1.28, w - 0.2, 2.28, 0.02);
    b.box_(Mat::STEEL, far, x, f + 1.05, w - 0.2, 0.07, 0.05, frame);
    // Two leaves, their jambs and lintel, and a call plate next to them.
    let door = 1.06;
    let side = (w - 0.2 - door) / 2.;
    for v in [-1., 1.] {
        pane(near, x + v * (door / 2. + side / 2.), 1.28, side - 0.04, 2.28, 0.02);
        b.box_(Mat::STEEL, near, x + v * (door / 2. + 0.03), f + 1.2, 0.07, 2.12, 0.12, frame);
        pane(near + 0.02, x + v * door / 4., 1.17, door / 2. - 0.03, 2.04, 0.02);
    }
    b.box_(Mat::STEEL, near, x, f + 2.28, door + 0.13, 0.12, 0.12, frame);
    b.box_(Mat::RUBBER, near - 0.02, x, f + 2.52, 0.5, 0.12, 0.1, 0x1b1e20);
    b.box_(Mat::STEEL, near - 0.03, x + s * (door / 2. + side / 2. + 0.02), f + 1.05, 0.14, 0.3, 0.03, 0xc9cccb);
    // Cabin that waits behind the doors: a dark back and a lit ceiling.
    b.box_(Mat::PAINT, far - 0.12, x, f + 1.2, w - 0.36, 2.2, 0.03, 0x6d7675);
    b.box_(Mat::LAMP, d, x, f + 2.36, w * 0.5, 0.03, l * 0.4, 0xe8f0ff);
}

/// Width across the island and depth along it of the lifts in its middle.
pub const ISLAND_LIFT: [f64; 2] = [2.2, 2.1];
/// A shaft in the middle of an island, glazed all round, with its door along the
/// platform (26232). `x` is the axis of the island. The colours of the lines
/// follow the lifts in their halls.
pub fn island_lift(b: &Batch, nine: bool, d: f64, x: f64, f: f64, height: f64) {
    let [width, depth] = ISLAND_LIFT;
    let (glass, frame) = if nine { (0x9fb2b2, 0xb4b8b8) } else { (0x3f8a78, 0xb9bebe) };
    let own = PlatformLift { at: 0., width, depth, glass, frame, flank: None };
    // As at a wall just behind the shaft, whose other side is glass too.
    lift_shaft(b, &own, d, x - width / 2. - 0.06, 1., f, height);
    let back = x - width / 2. + 0.01;
    b.box_(Mat::GLASS, d, back, f + 1.28, 0.02, 2.28, depth - 0.1, glass);
    b.box_(Mat::STEEL, d, back, f + 1.05, 0.05, 0.07, depth - 0.1, frame);
    // Studs before the button beside the door.
    let (near, call) = (d - depth / 2., x + 0.8);
    b.sweep(Mat::BUMPS, near - 0.66, near - 0.36, &[P(call - 0.3, f + 0.0105), P(call + 0.3, f + 0.0105)], TACTILE_TINT, 0.3, 3.2);
    b.box_(Mat::RUBBER, near - 0.04, call, f + 1.13, 0.14, 0.05, 0.05, 0x1b1e20);
}
