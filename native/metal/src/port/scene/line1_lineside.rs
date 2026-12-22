//! `src/scene/line1-lineside.ts`.
use super::geometry::{Batch, random};
use super::seoul_facades::tree;
use super::verge::{Barrier, FOLIAGE, Place, VergeLand, barrier, verge_land};
use crate::course::Course;
use crate::js;
use crate::seoul::line1_lineside::LINESIDE;
use std::sync::{Arc, Mutex};

// Mapped and filmed walls which stand clear of the tracks, often beyond
// the sidings. Their lines are fixed in the world, so both directions and
// every service of Line 1 see the same wall.
fn style(finish: &str) -> &'static str {
    match finish {
        "block" | "retaining" => "blockWall",
        "low" => "low",
        "tall" => "upright",
        "panel" => "greenPanel",
        "grey" => "grey",
        "pastel" => "pastel",
        "foldedPale" => "foldedPale",
        "greenMesh" => "greenMesh",
        _ => unreachable!("lineside finish {finish}"),
    }
}
/// Chainage, distance to the right and level above the rail.
pub type Pin = [f64; 3];
#[derive(Clone, Debug, PartialEq)]
pub struct Wall {
    pub style: &'static str,
    pub shrubs: f64,
    pub seed: f64,
    pub pins: Vec<Pin>,
}

fn locate(c: &Course, coarse: &[[f64; 3]], x: f64, z: f64) -> Option<Pin> {
    let (mut best, mut d) = (f64::INFINITY, 0.);
    for [s, u, v] in coarse {
        let q = (x - u) * (x - u) + (z - v) * (z - v);
        if q < best {
            (best, d) = (q, *s);
        }
    }
    if best > 90. * 90. {
        return None;
    }
    let mut f = c.frame(d);
    for _ in 0..4 {
        d = js::max(0., js::min(c.length, d + (x - f.x) * f.dx + (z - f.z) * f.dz));
        f = c.frame(d);
    }
    let right = (z - f.z) * f.dx - (x - f.x) * f.dz;
    if js::abs(right) > 75. || js::abs((x - f.x) * f.dx + (z - f.z) * f.dz) > 1. {
        return None;
    }
    Some([d, right, f.y])
}

type Saved = (Option<Arc<VergeLand>>, Arc<Vec<Wall>>);
/// The walls of a course and the land they were set on.
#[derive(Default)]
struct Cache(Mutex<Option<Saved>>);

pub fn lineside_walls(c: &Course) -> Arc<Vec<Wall>> {
    if !matches!(c.line.code.as_str(), "K1" | "K1S" | "K1D" | "K1G") {
        return Arc::default();
    }
    let land = verge_land(c);
    let cache = c.memo.get(Cache::default);
    let mut saved = cache.0.lock().unwrap();
    if let Some((at, walls)) = &*saved {
        if at.as_ref().map(Arc::as_ptr) == land.as_ref().map(Arc::as_ptr) {
            return walls.clone();
        }
    }
    let walls = Arc::new(find(c, land.as_deref()));
    *saved = Some((land, walls.clone()));
    walls
}
fn find(c: &Course, land: Option<&VergeLand>) -> Vec<Wall> {
    let mut walls = vec![];
    let coarse: Vec<[f64; 3]> = js::through(0., c.length, 40.)
        .map(|d| {
            let f = c.frame(d);
            [d, f.x, f.z]
        })
        .collect();
    let blocked = |x: f64, z: f64| {
        land.is_some_and(|l| l.water.as_ref().is_some_and(|f| f(x, z)) || l.rail_pier_clear.as_ref().is_some_and(|f| !f(x, z, 0.25)))
    };
    for (seed, &(_, finish, shrubs, xz)) in LINESIDE.iter().enumerate() {
        let mut flush = |pins: &mut Vec<Pin>| {
            let mut pins = std::mem::take(pins);
            if pins.len() < 2 {
                return;
            }
            if pins[0][0] > pins[pins.len() - 1][0] {
                pins.reverse();
            }
            // Drop the few pins which double back on a tight bend.
            let mut far = f64::NEG_INFINITY;
            pins.retain(|p| {
                let ahead = p[0] > far + 0.5;
                far = js::max(far, p[0]);
                ahead
            });
            if pins.len() > 1 && pins[pins.len() - 1][0] - pins[0][0] > 12. {
                walls.push(Wall { style: style(finish), shrubs, seed: seed as f64, pins });
            }
        };
        let mut pins: Vec<Pin> = vec![];
        for (i, leg) in xz.windows(4).step_by(2).enumerate() {
            let [a, b, u, v] = [leg[0], leg[1], leg[2], leg[3]];
            let n = js::max(1., js::ceil(js::hypot(&[u - a, v - b]) / 9.));
            for j in js::range_to(if i > 0 { 1. } else { 0. }, n) {
                let (x, z) = (a + (u - a) * j / n, b + (v - b) * j / n);
                // Streets pass through the line of the wall.
                let Some([d, right, y]) = locate(c, &coarse, x, z).filter(|p| !c.tunnel(p[0]) && !blocked(x, z)) else {
                    flush(&mut pins);
                    continue;
                };
                // They stand on the formation, or higher where the ground does. The
                // footing reaches down the bank.
                let rise = land.and_then(|l| l.ground.as_ref()).map_or(-0.6, |ground| ground(x, z) - y);
                pins.push([d, right, js::max(-0.6, js::min(2.4, rise))]);
            }
        }
        flush(&mut pins);
    }
    walls
}

fn along(pins: &[Pin], k: usize) -> impl Fn(f64) -> f64 + '_ {
    move |d| {
        let mut i = 1;
        while i < pins.len() - 1 && pins[i][0] < d {
            i += 1;
        }
        let (p, q) = (pins[i - 1], pins[i]);
        let t = js::max(0., js::min(1., (d - p[0]) / (q[0] - p[0])));
        p[k] + (q[k] - p[k]) * t
    }
}

pub fn line1_lineside(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let land = verge_land(c);
    for wall in lineside_walls(c).iter() {
        let (pins, shrubs) = (&wall.pins, wall.shrubs);
        let (first, last) = (pins[0][0], pins[pins.len() - 1][0]);
        if first >= z || last <= a {
            continue;
        }
        let (x, lift) = (along(pins, 1), along(pins, 2));
        let side = if x((first + last) / 2.) < 0. { -1. } else { 1. };
        let run = Barrier { first, last, side, style: wall.style, a: js::max(a, first), z: js::min(z, last) };
        barrier(b, &run, side, &x, Some(Place { x: &x, lift: &lift, deep: 7. }));
        if shrubs == 0. || !b.kit.has(FOLIAGE) {
            continue;
        }
        let dense = shrubs > 1.;
        // Slots are counted from the same end in both directions.
        let pitch = if dense { 1.7 } else { 4.3 };
        let origin = if c.dir > 0. { first } else { last };
        for i in (0..).map(f64::from).take_while(|i| i * pitch < last - first) {
            let rng = random(js::imul(wall.seed as i32 + 1, 7919) as f64 + i * 104729.);
            let d = origin + c.dir * (i + rng.next() * 0.8) * pitch;
            if d < a || d >= z || d < first || d > last || rng.next() < if dense { 0.08 } else { 0.3 } {
                continue;
            }
            let width = 1.7 + rng.next() * 1.1;
            let p = b.coord(d, x(d) - side * (1.35 + rng.next() * 0.5), lift(d) - 0.1);
            if land.as_ref().is_some_and(|l| !(l.planting_clear)(p.x, p.z, width)) {
                continue;
            }
            tree(b, p.x, p.y, p.z, if dense { 1.7 } else { 1.1 } + rng.next() * 1.1, &rng, width, true);
        }
    }
}
