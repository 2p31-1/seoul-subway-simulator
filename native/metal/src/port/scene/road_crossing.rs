//! `src/scene/road-crossing.ts`.
use super::road_flow::{aspect, phase, Aspect, Crossing, Lane, CYCLE, WALK_END, WALK_START};
pub use super::street_signals::fixtures;
use super::street_signals::{countdown, signal_key, signal_layout, Approach, SignalSite, HEAD_HEIGHT, LENS_PITCH};
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{Material, Surfaces};
use crate::model::{Instance, Model};
use crate::scene::road_traffic::{pool_draw, Pool};
use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::Arc;

const CREAM: u32 = 0xe5e2d6;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walking {
    pub q: f64,
    pub s: f64,
    pub walk: bool,
}
/// Wait on the footway, cross with an individual stride, and walk away
/// along the opposite footway. The final walkers clear before traffic
/// moves. Nothing outside the active part of the cycle.
pub fn walking(time: f64, width: f64, id: f64) -> Option<Walking> {
    let t = phase(time);
    let depart = WALK_START + 0.55 + id * 0.74;
    let distance = width + 1.72;
    let speed = js::max(distance / (WALK_END - depart - 0.57), 1.19 + id * 0.11);
    let travel = js::min(distance, js::max(0., (t - depart) * speed));
    if !(t > WALK_START - 18. - id * 5. && t < depart + distance / speed + 5.) {
        return None;
    }
    let along = js::min(0., t - WALK_START + 6. + id * 3.) + js::max(0., t - depart - distance / speed);
    Some(Walking { q: distance * 0.5 - travel, s: along * 0.92, walk: travel > 0. && travel < distance || along != 0. })
}

/// OSM represents busier streets as two one-way carriageways. A short
/// median is a connection between two zebra crossings, not a footway.
/// For every crossing, the index of the one it continues on.
pub fn crossing_pairs(points: &[Crossing]) -> Vec<Option<usize>> {
    let mut result = vec![None; points.len()];
    let one_way: Vec<usize> =
        (0..points.len()).filter(|i| points[*i].forward != 0. && points[*i].back == 0. && !points[*i].is_junction()).collect();
    for &i in &one_way {
        if result[i].is_some() {
            continue;
        }
        let c = &points[i];
        let (mut distance, mut partner) = (f64::INFINITY, None);
        for &k in &one_way {
            let p = &points[k];
            if result[k].is_some() || js::abs(c.y - p.y) > 1.25 || c.dx * p.dx + c.dz * p.dz > -0.985 {
                continue;
            }
            let (x, z) = (p.x - c.x, p.z - c.z);
            let median = c.dz * x - c.dx * z - (c.width + p.width) * 0.5;
            let along = js::abs(c.dx * x + c.dz * z);
            if median < -0.8 || median > 3.3 || along > 4.4 {
                continue;
            }
            let score = along + js::abs(median);
            if score >= distance {
                continue;
            }
            distance = score;
            partner = Some(k);
        }
        if let Some(k) = partner {
            result[i] = Some(k);
            result[k] = Some(i);
            points[k].second_axis.store(c.second_axis.load(Ordering::Relaxed), Ordering::Relaxed);
        }
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub yaw: f64,
    pub walk: bool,
}
pub fn walker_location(c: &SignalSite, next: Option<&SignalSite>, time: f64, id: f64, sign: f64) -> Option<Pose> {
    let other = next.map_or(0., |n| n.width);
    let a = c.width * 0.5 + 0.86;
    // At skewed crossings the two centre lines are offset along the road.
    // Traverse those few metres on the refuge, not across the traffic lanes.
    let s = sign * (0.4 + id * 0.55);
    let (xa, za) = (c.x + c.dx * s + c.dz * c.width * 0.5, c.z + c.dz * s - c.dx * c.width * 0.5);
    let xb = next.map_or(xa, |n| n.x - n.dx * s + n.dz * other * 0.5);
    let zb = next.map_or(za, |n| n.z - n.dz * s - n.dx * other * 0.5);
    let gap = js::hypot(&[xb - xa, zb - za]);
    let width = c.width + other + gap;
    let step = walking(time, width, id)?;
    let d = width * 0.5 + 0.86 - step.q;
    let along = s + sign * step.s;
    let curb = d < 0.83 || d > width + 0.89;
    let extra = if curb { 0.132 } else { 0.055 };
    if let Some(n) = next
        && d > a + c.width * 0.5
        && d < a + c.width * 0.5 + gap
    {
        let t = (d - a - c.width * 0.5) / gap;
        return Some(Pose {
            x: xa + (xb - xa) * t,
            z: za + (zb - za) * t,
            y: (c.y + c.grade * s) * (1. - t) + (n.y - n.grade * s) * t + 0.15,
            yaw: js::atan2(zb - za, xa - xb),
            walk: true,
        });
    }
    let second = next.filter(|_| d >= a + c.width * 0.5 + gap);
    let leg = second.unwrap_or(c);
    let q = if second.is_some() { d - width - 0.86 + other * 0.5 } else { sign * (a - d) };
    let lateral = if second.is_some() { -along } else { along };
    let yaw = js::atan2(c.dx, c.dz);
    let turn = if step.s != 0. {
        sign * PI / 2.
    } else if sign > 0. {
        0.
    } else {
        PI
    };
    Some(Pose {
        x: leg.x + leg.dx * lateral - leg.dz * q,
        z: leg.z + leg.dz * lateral + leg.dx * q,
        y: leg.y + leg.grade * lateral + extra,
        yaw: yaw + turn,
        walk: step.walk,
    })
}

const COATS: [u32; 6] = [0x313341, 0xe3d9cd, 0x637999, 0x944b32, 0x98795a, 0x293746];
/// Seoul's stacked red and green pedestrian figures with a two-digit
/// display below them. The wide-road model follows the city pilot photos
/// (mediahub.seoul.go.kr/archives/2013423), not a surveyed device inventory.
const DIGITS: [u8; 10] = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111];
pub fn seconds_left(t: f64) -> f64 {
    let k = phase(t);
    js::ceil(if k < WALK_START {
        WALK_START - k
    } else if k < WALK_END {
        WALK_END - k
    } else {
        CYCLE + WALK_START - k
    })
}
/// A part turned by pitch, yaw and roll in the order YXZ.
fn part(x: f64, y: f64, z: f64, turn: [f64; 3], size: [f64; 3], color: Color) -> Instance {
    let q = *Quaternion::default().set_from_euler(Euler::ordered(turn[0], turn[1], turn[2], Order::YXZ));
    Instance::new(Matrix4::new().compose(v3(x, y, z), q, v3(size[0], size[1], size[2])), color.to_array())
}
/// Lit aspects and walkers at the crossings on screen. The three pools are
/// the draws of `model`, in this order.
pub struct RoadCrossings {
    pub lights: Pool,
    pub leds: Pool,
    pub walkers: Pool,
    points: Vec<Crossing>,
    layouts: Vec<Vec<Approach>>,
    pairs: Vec<Option<usize>>,
    last: f64,
    enabled: bool,
}
impl RoadCrossings {
    pub fn new() -> Self {
        Self {
            lights: Pool::new(1200),
            leds: Pool::new(5000),
            walkers: Pool::new(4800),
            points: vec![],
            layouts: vec![],
            pairs: vec![],
            last: f64::NAN,
            enabled: false,
        }
    }
    pub fn model(kit: &Surfaces) -> Model {
        let mut out = Model::default();
        let share = |g: Geometry| Arc::new(g.bound());
        let lights = kit.set_apart("Road signals", Material::basic());
        let leds = kit.set_apart("Pedestrian signals", Material::basic());
        let walkers = kit.set_apart("Crosswalk pedestrians", Material { roughness: 0.85, ..Material::standard() });
        out.push(pool_draw(&share(CylinderGeometry(&[0.157, 0.157, 0.085, 18.]).rotate_x(PI / 2.)), lights, 1200));
        out.push(pool_draw(&share(BoxGeometry(&[])), leds, 5000));
        out.push(pool_draw(&share(CylinderGeometry(&[0.426, 0.49, 1., 7.])), walkers, 4800));
        out
    }
    pub fn index(&mut self, lanes: &[Lane]) {
        self.points.clear();
        self.layouts.clear();
        let (mut sites, mut seen) = (HashSet::new(), HashSet::new());
        // Every lane of a street shares the crossing of the last one.
        let mut before = std::ptr::null();
        for c in lanes.iter().flat_map(|lane| lane.gates.iter().filter_map(|g| g.site.as_ref()).chain(&lane.crossing)) {
            if Arc::as_ptr(c) == before || sites.contains(&Arc::as_ptr(c)) {
                continue;
            }
            before = Arc::as_ptr(c);
            let layout = signal_layout(c);
            if !layout.is_empty() && seen.insert(signal_key(c)) {
                sites.insert(Arc::as_ptr(c));
                self.points.push(c.clone());
                self.layouts.push(layout);
            }
        }
        self.pairs = crossing_pairs(&self.points);
        self.last = f64::NAN;
    }
    /// `shown`: whether street fixtures are drawn at all. False when the
    /// pools did not change.
    pub fn update(&mut self, x: f64, z: f64, time: f64, shown: bool) -> bool {
        let enabled = shown && !self.points.is_empty();
        if enabled == self.enabled && (!enabled || self.last == time) {
            return false;
        }
        self.enabled = enabled;
        self.last = time;
        let Self { lights, leds, walkers, points, layouts, pairs, .. } = self;
        for pool in [&mut *lights, &mut *leds, &mut *walkers] {
            pool.clear();
        }
        if !enabled {
            return true;
        }
        let tick = phase(time);
        let green = (WALK_START..WALK_END).contains(&tick);
        for ((c, layout), pair) in points.iter().zip(&*layouts).zip(&*pairs) {
            let dist = (x - c.x) * (x - c.x) + (z - c.z) * (z - c.z);
            let (dx, dz) = (c.dx, c.dz);
            let yaw = js::atan2(dx, dz);
            let light = aspect(time, c.axis());
            for Approach { sign, s, q: kerb, heads, arrow } in layout {
                let (sign, s) = (*sign, *s);
                let base = c.y + c.grade * s;
                for &r in heads {
                    let i = match light {
                        Aspect::Red => 0.,
                        Aspect::Amber => 1.,
                        Aspect::Green => {
                            if *arrow {
                                3.
                            } else {
                                2.
                            }
                        }
                    };
                    let target = r + sign * (i - if *arrow { 1.5 } else { 1. }) * LENS_PITCH;
                    let (d, y) = (s - sign * 0.176, HEAD_HEIGHT + sign * 0.176 * c.grade);
                    let lens = match light {
                        Aspect::Amber => 0xffae1d,
                        Aspect::Red => 0xff2009,
                        Aspect::Green => 0x00e770,
                    };
                    lights.push(|| {
                        let at = (c.x + dx * d - dz * target, c.y + y + c.grade * d, c.z + dz * d + dx * target);
                        part(at.0, at.1, at.2, [0., yaw, 0.], [1., 1., 0.24], *color(lens).multiply_scalar(2.7))
                    });
                    // The game has a shared through/left movement. Do not invent
                    // an extra green phase that the traffic simulation cannot follow.
                    if *arrow && light == Aspect::Green {
                        let tint = *color(0x00eb77).multiply_scalar(2.75);
                        for wing in [0., -1., 1.] {
                            let q = r + sign * (LENS_PITCH * 0.5 - if wing != 0. { 0.061 } else { 0. });
                            let t = s - sign * 0.176;
                            leds.push(|| {
                                part(
                                    c.x + dx * t - dz * q,
                                    base + HEAD_HEIGHT + wing * 0.043,
                                    c.z + dz * t + dx * q,
                                    [0., yaw, -wing * sign * 0.768],
                                    [if wing != 0. { 0.134 } else { 0.241 }, 0.039, 0.013],
                                    tint,
                                )
                            });
                        }
                    }
                }
                if dist > 205. * 205. || c.is_junction() {
                    continue;
                }
                let q = kerb - sign * 0.365;
                let tint = *color(if green { 0x15f686 } else { 0xeb2017 }).multiply_scalar(2.65);
                // Seoul smart crossings repeat the pedestrian phase in the paving.
                // https://mediahub.seoul.go.kr/archives/2000416
                // Use wide marked crossings as a proxy. Leave the median free.
                if c.is_signal() && c.width >= 14. && !(sign < 0. && c.divided) && dist < 150. * 150. {
                    let r = sign * (c.width * 0.5 + 0.266);
                    let tilt = -js::atan(c.grade);
                    for t in [-1.14, -0.38, 0.38, 1.14] {
                        leds.push(|| {
                            let at = (c.x + dx * t - dz * r, c.y + 0.168 + c.grade * t, c.z + dz * t + dx * r);
                            part(at.0, at.1, at.2, [tilt, yaw, 0.], [0.112, 0.022, 0.722], tint)
                        });
                    }
                }
                let mut led = |u: f64, h: f64, w: f64, r: f64, angle: f64| {
                    let t = s - sign * u;
                    leds.push(|| {
                        let at = (c.x + dx * t - dz * q, base + h, c.z + dz * t + dx * q);
                        part(at.0, at.1, at.2, [-sign * angle, yaw, 0.], [0.014, r, w], tint)
                    });
                };
                // 들어서는 시간 7초만 켜져 있고 나머지는 깜빡인다.
                if !green || tick < WALK_START + 7. || tick % 1. < 0.53 {
                    let y = if green { 2.2 } else { 2.6 };
                    let by = |a: f64, b: f64| if green { a } else { b };
                    led(by(0.02, 0.), y + 0.115, 0.053, 0.052, 0.);
                    led(0., y + 0.026, 0.061, 0.117, by(0.17, 0.));
                    for z in [-1., 1.] {
                        led(z * by(0.067, 0.049), y + 0.026, 0.024, 0.115, -z * by(0.85, 0.18));
                        led(z * by(0.047, 0.024), y - 0.083, 0.032, 0.135, -z * by(0.6, 0.16));
                    }
                }
                // 빨간불이 6초 이하로 남으면 미리 건너지 않게 숫자를 끈다.
                // https://mediahub.seoul.go.kr/archives/2013423
                if countdown(c) && dist < 110. * 110. && (green || seconds_left(time) > 6.) {
                    let n = seconds_left(time) as usize;
                    for j in [0, 1] {
                        if j == 0 && n < 10 {
                            continue;
                        }
                        let mask = DIGITS[if j == 1 { n % 10 } else { n / 10 }];
                        let u = if n < 10 {
                            0.
                        } else if j == 1 {
                            0.079
                        } else {
                            -0.079
                        };
                        for (bit, y) in [(1, 0.122), (64, 0.), (8, -0.122)] {
                            if mask & bit != 0 {
                                led(u, 1.78 + y, 0.115, 0.021, 0.);
                            }
                        }
                        for (bit, x, y) in [(2, 1., 1.), (4, 1., -1.), (16, -1., -1.), (32, -1., 1.)] {
                            if mask & bit != 0 {
                                led(u + x * 0.056, 1.78 + y * 0.061, 0.019, 0.105, 0.);
                            }
                        }
                    }
                }
                let next = pair.map(|i| &*points[i]);
                if next.is_some() && sign < 0. || next.is_none() && c.divided {
                    continue;
                }
                let seed = js::abs(js::round(c.x * 137. + c.z * 31. + sign * 5.)) as usize;
                for id in 0..1 + seed % 3 {
                    let Some(pose) = walker_location(c, next, time, id as f64, sign) else { continue };
                    let stride = if pose.walk { js::cos(time * 6.9 + id as f64 * 3.) * 0.45 } else { 0. };
                    walker(walkers, &pose, stride, COATS[(seed + id * 7) % COATS.len()], id);
                }
            }
        }
        true
    }
}
impl Default for RoadCrossings {
    fn default() -> Self {
        Self::new()
    }
}
fn walker(out: &mut Pool, pose: &Pose, stride: f64, jacket: u32, id: usize) {
    let (cs, sn) = (js::cos(pose.yaw), js::sin(pose.yaw));
    let mut add = |s: f64, q: f64, y: f64, w: f64, h: f64, d: f64, col: u32, tilt: f64| {
        out.push(|| {
            let at = (pose.x + sn * s - cs * q, pose.y + y, pose.z + cs * s + sn * q);
            part(at.0, at.1, at.2, [0., pose.yaw, tilt], [w, h, d], color(col))
        });
    };
    let skin = if id % 2 == 1 { 0xc88b62 } else { 0xe2b58d };
    add(0., 0., 0.99, 0.385, 0.659, 0.492, jacket, 0.);
    add(0., 0., 1.46, 0.251, 0.294, 0.268, skin, 0.);
    add(0., 0.013, 1.586, 0.274, 0.145, 0.281, 0x252325, 0.);
    add(0., 0.17, 1.06, 0.14, 0.4, 0.32, 0x393b3f, 0.);
    for side in [-1., 1.] {
        let swing = side * stride;
        add(side * 0.101, swing * 0.32, 0.39, 0.13, 0.74, 0.158, 0x262d39, swing);
        add(side * 0.101, swing * 0.63 - 0.026, 0.065, 0.229, 0.104, 0.159, if id == 1 { CREAM } else { 0x28252a }, 0.);
        add(side * 0.254, -swing * 0.24, 1.036, 0.107, 0.526, 0.116, jacket, -swing);
    }
}
