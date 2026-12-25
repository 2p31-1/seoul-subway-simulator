//! src/scene/wreck-view.ts: cameras outside the train during and after a
//! derailment.
use super::derailment::{Embankment, Surroundings, Wreck};
use crate::course::Course;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::lines::{clamp, mix, smoothstep};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WreckMode {
    Exterior,
    Side,
    Top,
    Scene,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WreckEye {
    pub eye: Vector3,
    pub focus: Vector3,
    pub up: Vector3,
    pub fov: f64,
    /// Along the track.
    pub distance: f64,
    pub sky: bool,
}
/// The start of the incident, as the cameras need it.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub start: f64,
    pub side: f64,
    pub car: usize,
}
/// What the viewer has chosen, and the shape of the picture.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    /// Radians by dragging.
    pub turn: f64,
    pub tilt: f64,
    pub small: f64,
    /// The middle of the emergency services, and the angle to see them from.
    pub place: Option<Vector3>,
    pub angle: f64,
}

fn along(c: &Course, from: f64, to: Vector3, steps: usize) -> f64 {
    (0..steps).fold(from, |at, _| {
        let q = c.frame(at);
        at + ((to.x - q.x) * q.dx + (to.z - q.z) * q.dz)
    })
}

/// `after`: the seconds since everything stopped.
pub fn wreck_eye(mode: WreckMode, c: &Course, wreck: &Wreck, site: Site, t: f64, after: f64, look: Look, around: &dyn Surroundings) -> WreckEye {
    let Site { start, side, car } = site;
    let Look { turn, tilt, small, place, angle } = look;
    let train = &c.line.train;
    let (count, width, height) = (train.count as usize, train.width, train.height);
    let middle = |i: usize, at: f64| wreck.pose(i.min(count - 1), at, width).point(0., height * 0.45, 0.);
    let nose = start + c.half_train - car as f64 * c.length_of_car;
    let first = c.frame(nose);
    // Eased over a few moments, or every blow would jolt the lens.
    let mut focus = Vector3::default();
    for k in 0..4 {
        for i in [car, car + 1] {
            focus.add(middle(i, js::max(0., t - k as f64 * 0.12)));
        }
    }
    focus.multiply_scalar(1. / 8.);
    // Once a car has broken in two, that is where to look.
    if let Some(broken) = wreck.broken.filter(|_| !wreck.closed) {
        let share = if mode == WreckMode::Side { 0.5 } else { 0.85 };
        focus.lerp(middle(broken, t), share * smoothstep(wreck.breaks - 0.2, wreck.breaks + 1.6, t));
    }
    let distance = nose + ((focus.x - first.x) * first.dx + (focus.z - first.z) * first.dz);
    let up = v3(0., 1., 0.);
    let lift = |mut eye: Vector3| {
        let (land, roof) = (around.ground(eye.x, eye.z), around.roof(eye.x, eye.z));
        if land.is_finite() {
            eye.y = js::max(eye.y, land + 1.7);
        }
        if roof > eye.y - 2. {
            eye.y = roof + 4.;
        }
        eye
    };
    if let (WreckMode::Scene, Some(place)) = (mode, place) {
        let p = c.frame(distance);
        let last = middle(car + 3, t);
        // Look across the vehicles at the train, and move slowly round them.
        // The train may be far away, as on a bridge with the vehicles on the
        // bank.
        let gap = js::hypot(&[place.x - focus.x, place.z - focus.z]);
        let mut target = place;
        if !wreck.closed {
            target.lerp(*focus.clone().lerp(last, 0.12), js::min(0.34, 15. / js::max(gap, 1.)));
            // The train may stand high above them.
            target.y = js::min(target.y, place.y + 2.);
        }
        let base = if wreck.closed { p.yaw } else { js::atan2(place.x - focus.x, place.z - focus.z) };
        let yaw = base + angle - turn + 0.03 * js::min(after, 60.);
        let flat = if wreck.closed { 21. } else { clamp(gap * 0.2 + 26., 28., 40.) };
        let rise = clamp(0.37 - tilt * 0.8, 0.06, 1.3);
        let eye = lift(v3(
            target.x + js::sin(yaw) * flat * js::cos(rise),
            target.y + flat * js::sin(rise) + 1.,
            target.z + js::cos(yaw) * flat * js::cos(rise),
        ));
        // The report stands on the right, or at the bottom of an upright phone.
        if small > 0.4 {
            target.y -= flat * 0.3;
        } else {
            target.x += js::cos(yaw) * flat * 0.25;
            target.z -= js::sin(yaw) * flat * 0.25;
        }
        return WreckEye { eye, focus: target, up, fov: 52. + small * 14., distance, sky: true };
    }
    if wreck.closed {
        // Between the walls: from the roof of the tunnel, or beside the track.
        // No farther round than to the side, where the way would turn back.
        let turn = clamp(turn, -js::PI / 2., js::PI / 2.);
        // The front of the train, now or where it will stop.
        let front = |moment: f64| wreck.pose(0, moment, width).point(0., height * 0.5, -c.length_of_car / 2.);
        let now = front(t);
        let to = if mode == WreckMode::Side { front(99.) } else { now };
        let head = c.frame(start + c.half_train);
        // Along the bend of the track, not along the first tangent.
        let mut at = start + c.half_train + (to.x - head.x) * head.dx + (to.z - head.z) * head.dz;
        at = along(c, at, to, 4);
        let (ahead, lateral) = match mode {
            WreckMode::Top => (5.5, side * 0.9),
            WreckMode::Side => (9., -side * 1.5),
            _ => (7.5, -side * 1.05),
        };
        at += ahead - js::sin(turn / 2.).abs() * 2.5;
        let height = if mode == WreckMode::Top { 4.3 } else { clamp(2.4 - tilt * 1.6, 1., 3.9) };
        let q = c.place(at, clamp(lateral + js::sin(turn) * 1.2, -1.55, 1.55), height);
        let fov = if mode == WreckMode::Side { 66. } else { 78. } + small * 8.;
        return WreckEye { eye: v3(q.x, q.y, q.z), focus: now, up, fov, distance: at, sky: false };
    }
    let p = c.frame(distance);
    let from = |yaw: f64, rise: f64, far: f64| {
        lift(v3(
            focus.x + js::sin(yaw) * far * js::cos(rise),
            focus.y + far * js::sin(rise),
            focus.z + js::cos(yaw) * far * js::cos(rise),
        ))
    };
    match mode {
        WreckMode::Top => {
            let yaw = p.yaw - turn;
            let rise = clamp(44. - tilt * 26., 9., 90.);
            let eye = lift(v3(focus.x + js::sin(yaw) * rise * 0.16, focus.y + rise, focus.z + js::cos(yaw) * rise * 0.16));
            WreckEye {
                eye,
                focus: v3(focus.x + p.dx * -9., focus.y, focus.z + p.dz * -9.),
                up: v3(-js::sin(yaw), 0., -js::cos(yaw)),
                fov: 60. + small * 10.,
                distance,
                sky: true,
            }
        }
        WreckMode::Side => {
            // Stands still beside the line and lets the train come past.
            let end = *middle(car, 99.).add(middle(car + 2, 99.)).multiply_scalar(0.5);
            let at = along(c, nose, end, 6) + 7.;
            let q = c.place(at, -side * 21., 3.6);
            let eye = lift(v3(q.x, q.y, q.z));
            let to = v3(focus.x - eye.x, focus.y - eye.y, focus.z - eye.z);
            let far = to.length();
            let yaw = js::atan2(to.x, to.z) - turn;
            let pitch = clamp(js::asin(clamp(to.y / far, -1., 1.)) + tilt * 0.8, -1.3, 1.3);
            let aim = v3(
                eye.x + js::sin(yaw) * js::cos(pitch) * far,
                eye.y + js::sin(pitch) * far,
                eye.z + js::cos(yaw) * js::cos(pitch) * far,
            );
            WreckEye { eye, focus: aim, up, fov: mix(58., 34., smoothstep(25., 95., far)) + small * 9., distance: at, sky: true }
        }
        _ => {
            let eye = from(p.yaw + js::PI + side * 1.05 - turn, clamp(0.32 - tilt * 0.8, 0.04, 1.35), 25.);
            WreckEye { eye, focus, up, fov: 55. + small * 12., distance, sky: true }
        }
    }
}

/// The angle from which both the vehicles and the wreck are in plain sight.
pub fn scene_angle(c: &Course, wreck: &Wreck, site: Site, place: Vector3, around: &dyn Surroundings, spots: &[Vector3]) -> f64 {
    let mut best = f64::NEG_INFINITY;
    let mut out = 0.62 * site.side;
    let bodies = if wreck.closed { 0 } else { wreck.bodies() };
    let cars: Vec<(Vector3, Vector3)> = (0..bodies)
        .map(|i| {
            let p = wreck.pose(i, 99., 3.);
            (p.position, *v3(0., 0., 1.).apply_quaternion(p.rotation))
        })
        .collect();
    let at = along(c, site.start + c.half_train, place, 6);
    let line = c.frame(at);
    let bank = (!wreck.closed).then(|| Embankment::new(c, at));
    let leaves = |x: f64, z: f64| [-4., 4.].iter().any(|u| around.woods(x + u, z) || around.woods(x, z + u));
    // Behind the viaduct or a pier of it, in the bank below the tracks or the
    // bed of others, or behind a car: half its length and width from the
    // middle.
    let hidden = |x: f64, y: f64, z: f64| {
        !wreck.closed && y < line.y + 0.4 && ((x - line.x) * line.dz - (z - line.z) * line.dx).abs() < 4.6
            || bank.as_ref().is_some_and(|b| y < b.top(x, y, z))
            || !wreck.closed && y < line.y - 0.2 && around.yard(x, z)
            || cars.iter().any(|(p, a)| {
            let (dx, dz) = (x - p.x, z - p.z);
            y < p.y + 4.2 && (dx * a.x + dz * a.z).abs() < c.length_of_car / 2. && (dx * a.z - dz * a.x).abs() < 2.
        })
    };
    let car = wreck.pose(wreck.broken.unwrap_or(site.car), 99., 3.).position;
    let near = !wreck.closed && js::hypot(&[place.x - car.x, place.z - car.z]) < 190.;
    for i in 0..14 {
        let angle = if i % 2 == 1 { -1. } else { 1. } * ((i / 2) as f64 * 0.45 + 0.4) * site.side;
        let look = Look { place: Some(place), angle, ..Default::default() };
        let WreckEye { eye, focus, .. } = wreck_eye(WreckMode::Scene, c, wreck, site, wreck.duration, 0., look, around);
        // The rest of the picture counts for less than the way it is seen.
        let mut score = -angle.abs() * 0.7 - js::max(0., eye.y - place.y - 16.) * 0.08;
        // Left of the report in a picture of 16 by 9, by the tangents of its
        // half.
        let (fx, fy, fz) = (focus.x - eye.x, focus.y - eye.y, focus.z - eye.z);
        let flat = (fx * fx + fz * fz).sqrt();
        let far = (flat * flat + fy * fy).sqrt();
        for s in spots {
            let (x, y, z) = (s.x - eye.x, s.y - eye.y, s.z - eye.z);
            let level = (x * fx + z * fz) / flat;
            let depth = js::max(0.1, (level * flat + y * fy) / far);
            let right = (z * fx - x * fz) / flat / depth / 0.867;
            let rise = (y * flat - level * fy) / far / depth / 0.488;
            if !(-0.9..=0.12).contains(&right) {
                score -= 1.5;
            }
            if !(-0.88..=0.8).contains(&rise) {
                score -= 1.5;
            }
        }
        for (to, weight) in spots.iter().map(|&s| (s, 0.5)).chain(near.then_some((car, 0.4))) {
            for k in 1..20 {
                let u = k as f64 / 20.;
                let (x, y, z) = (mix(eye.x, to.x, u), mix(eye.y, to.y + 1., u), mix(eye.z, to.z, u));
                if around.roof(x, z) > y {
                    score -= 1.2 * weight;
                }
                if around.ground(x, z) > y {
                    score -= 0.8 * weight;
                }
                if weight == 0.5 && hidden(x, y, z) {
                    score -= 0.6;
                }
                if weight == 0.5 && y < around.ground(x, z) + 10. && leaves(x, z) {
                    score -= 0.3;
                }
            }
        }
        if score > best {
            best = score;
            out = angle;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course};
    use crate::scene::derailment::tests::{Country, incident};

    #[test]
    fn the_wreck_is_seen_like_on_the_web() {
        check("scene/wreck-view", |_, input| {
            let c = course(input);
            let country = Country(true);
            let mut out = vec![];
            for r in input["runs"].list() {
                let i = incident(r);
                let wreck = Wreck::new(&c, &i, &country);
                let site = Site { start: i.position, side: i.side, car: i.car };
                let place = r["place"].vec3();
                let angle = scene_angle(&c, &wreck, site, place, &country, &[place, v3(place.x + 9., place.y, place.z - 4.)]);
                out.push(Value::F64(vec![angle]));
                for look in r["looks"].list() {
                    let n = look.nums();
                    for mode in [WreckMode::Exterior, WreckMode::Side, WreckMode::Top, WreckMode::Scene] {
                        let look = Look { turn: n[2], tilt: n[3], small: n[4], place: (n[5] != 0.).then_some(place), angle };
                        let e = wreck_eye(mode, &c, &wreck, site, n[0], n[1], look, &country);
                        out.push(Value::F64(vec![
                            e.eye.x, e.eye.y, e.eye.z, e.focus.x, e.focus.y, e.focus.z, e.up.x, e.up.y, e.up.z, e.fov, e.distance, e.sky.into(),
                        ]));
                    }
                }
            }
            Value::List(out)
        });
    }
}
