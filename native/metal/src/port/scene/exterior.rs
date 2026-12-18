//! src/scene/exterior.ts
#![cfg(feature = "world")]
use super::way::{gap_at, is_tube};
use crate::course::Course;
use crate::js;
use crate::lines::{clamp, mix, smoothstep};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exterior {
    pub d: f64,
    pub x: f64,
    pub height: f64,
}

/// Horizontal clearance relative to the track, in metres. Start bringing
/// the lens inboard before the first mast, even when it is panned by hand.
/// No binary change of a lateral limit at a tunnel edge or platform end.
pub fn exterior(c: &Course, front: f64, face: f64, turn: f64, tilt: f64, small: f64) -> Exterior {
    let station = c.nearest(front);
    let off = (front - station.d).abs() - station.half;
    let near = 1. - smoothstep(-3., 12., off);
    let tube = is_tube(c, front);
    let angle = clamp(-face * 0.43 + turn, -1.19, 1.19);
    let length = 5.14 + small * 2.65 + js::max(0., -tilt) * 1.6;
    let d = front + js::cos(angle) * length;
    let mut open = if c.tunnel(d) { 0. } else { 1. };
    let mut headroom = open;
    let zones = &c.track.zones;
    for j in 1..zones.len() {
        let [at, under, _] = zones[j];
        if under == zones[j - 1][1] || (d - at).abs() > 36. {
            continue;
        }
        let distance = (d - at) * if under != 0. { -1. } else { 1. };
        open = smoothstep(-26., 0., distance);
        headroom = smoothstep(0., 25., distance);
    }
    let span = mix(mix(if tube { 1.78 } else { 2.08 }, 3.55, open), 1.96, near);
    let left = if c.line.train.wire != 0. { mix(span, js::min(span, 1.61), open) } else { span };
    // Keep the lens inside the centre-column line of Korean box tunnels.
    // When tracks merge there is no adjacent train to avoid. In particular
    // the camera's right limit must never force it through a left-hand mast.
    let gap = gap_at(c, d);
    let korea = c.line.code.starts_with('K');
    let clearance = if korea { mix(1.59, js::max(1.59, gap - 1.9), smoothstep(2.4, 3.8, gap)) } else { gap - 1.9 };
    let right = if korea {
        js::min(js::min(span, clearance), mix(js::max(1.21, gap * 0.5 - 0.57), span, open))
    } else {
        js::min(span, clearance)
    };
    let wall = smoothstep(0.01, 0.73, near);
    let safe_left = if korea { js::min(left, mix(1.36, span, open)) } else { left };
    let x = clamp(
        js::sin(angle) * length,
        -mix(safe_left, 1.19, if station.side < 0. { wall } else { 0. }),
        mix(right, 1.19, if station.side > 0. { wall } else { 0. }),
    );
    let ceiling = mix(mix(if tube { 2.98 } else { 3.97 }, 4.07, near), 5.66, headroom);
    let height = clamp(mix(1.86, 1.72, near) - tilt * 2.7, 1., ceiling);
    Exterior { d, x, height }
}
