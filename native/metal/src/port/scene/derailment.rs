//! Port of `src/scene/derailment.ts`.
use crate::js;
use crate::three::{Object3D, v3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Overspeed,
    Collision,
    Buffer,
}
/// `Derailment` of `src/simulation.ts`, without the fields the pose ignores.
#[derive(Clone, Copy, Debug)]
pub struct Derailment {
    pub cause: Cause,
    pub speed: f64,
    pub limit: f64,
    pub side: f64,
    pub elapsed: f64,
    pub duration: f64,
    pub car: f64,
}

/// Approximate coupler centre above the rail. The rail pose is restored
/// every frame, so pausing or resampling never accumulates rotation.
const PIVOT: f64 = 0.82;
fn unit(x: f64) -> f64 {
    js::min(1., js::max(0., x))
}

#[derive(Clone, Copy)]
struct Joint {
    x: f64,
    y: f64,
    progress: f64,
    roll: f64,
}

/// Apply a rigid coach displacement in its own track frame (forward is -Z).
/// The same clearance setting covers the entire consist, including trains
/// straddling a portal.
pub fn derail_car(car: &Object3D, i: usize, length: f64, incident: &Derailment, tunnel: bool, ahead: Option<&Object3D>) {
    let &Derailment { elapsed, duration, side, speed, limit, cause, car: first } = incident;
    if elapsed <= 0. || duration <= 0. {
        return;
    }
    let t = unit(elapsed / duration);
    let curve = cause == Cause::Overspeed;
    let force = if curve { unit((speed - limit) / 50. + speed / 240.) } else { unit(speed / 85.) };
    let offset = side
        * if tunnel {
            0.055 + 0.035 * force
        } else if curve {
            1.42 + 1.45 * force
        } else {
            0.48 + 1.15 * force
        };
    let lean = -side * if tunnel { 0.024 + 0.027 * force } else { 0.075 + 0.105 * force };
    let drop = 0.13 + 0.13 * force;

    // The front joint of the affected coach moves first. The same travelling
    // disturbance is sampled at each shared joint, with faster impact onset
    // and a small rebound as the wheels drop off the rail.
    let joint = |j: usize| {
        let distance = j as f64 - first;
        let links = if distance < 0. { -1.35 * distance } else { distance };
        let strength = js::exp(-links * if curve { 0.27 } else { 0.38 });
        let delay = js::min(0.68, links * if curve { 0.065 } else { 0.042 });
        let u = unit((t - delay) / js::min(if curve { 0.54 } else { 0.33 }, 1. - delay));
        let progress = u * u * (3. - 2. * u);
        let bounce = js::sin(progress * js::PI * 2.) * (1. - progress);
        let shift = progress - 0.13 * bounce;
        Joint {
            x: offset * strength * shift,
            y: -drop * strength * (progress + 0.48 * bounce),
            progress,
            roll: lean * strength * (progress - 0.34 * bounce),
        }
    };

    // Project each fixed-length link onto the rail, anchored at the nose.
    // Following coaches take up the lost longitudinal distance as the train
    // bends. Do not add forward travel through a buffer or another train.
    let mut front = joint(0);
    let mut z = 0.;
    for j in 0..=i {
        let back = joint(j + 1);
        let (dx, dy) = (front.x - back.x, front.y - back.y);
        let span = (length * length - dx * dx - dy * dy).sqrt();
        let shortening = length - span;
        if j == i {
            car.translate_x((front.x + back.x) / 2.);
            car.translate_y(PIVOT + (front.y + back.y) / 2.);
            car.translate_z(z - shortening / 2.);
            car.rotate_y(js::atan2(-dx, span));
            car.rotate_x(js::asin(dy / length));
            car.rotate_z((front.roll + back.roll) / 2.);
            car.translate_y(-PIVOT);
            // Adjacent rail tangents differ on a bend. Ease the leading coupler
            // onto the preceding coach as the disturbance reaches this joint.
            if let Some(ahead) = ahead
                && !tunnel
                && front.progress > 0.
            {
                let mut target = *v3(0., PIVOT, length / 2.).apply_quaternion(ahead.quaternion()).add(ahead.position.get());
                let nose = *v3(0., PIVOT, -length / 2.).apply_quaternion(car.quaternion()).add(car.position.get());
                let mut p = car.position.get();
                p.add_scaled_vector(*target.sub(nose), front.progress);
                car.position.set(p);
            }
        }
        z -= shortening;
        front = back;
    }
}
