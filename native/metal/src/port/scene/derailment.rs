//! Port of `src/scene/derailment.ts`.
use crate::geom::{Quaternion, Vector3, v3};
use crate::js;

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

/// Where a coach stands: its origin on the rail and its attitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub position: Vector3,
    pub rotation: Quaternion,
}
impl Pose {
    /// Move along one of the coach's own axes.
    fn shift(&mut self, axis: Vector3, distance: f64) {
        let step = *axis.clone().apply_quaternion(self.rotation).multiply_scalar(distance);
        self.position.add(step);
    }
    /// Turn about one of the coach's own axes.
    fn turn(&mut self, axis: Vector3, angle: f64) {
        self.rotation.multiply(*Quaternion::default().set_from_axis_angle(axis, angle));
    }
    fn point(&self, y: f64, z: f64) -> Vector3 {
        *v3(0., y, z).apply_quaternion(self.rotation).add(self.position)
    }
}
const X: Vector3 = v3(1., 0., 0.);
const Y: Vector3 = v3(0., 1., 0.);
const Z: Vector3 = v3(0., 0., 1.);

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

/// The pose of coach `i`, given its pose on the rail and the final pose of
/// the coach ahead. Applies a rigid coach displacement in its own track frame (forward is -Z).
/// The same clearance setting covers the entire consist, including trains
/// straddling a portal.
pub fn derail_car(mut car: Pose, i: usize, length: f64, incident: &Derailment, tunnel: bool, ahead: Option<&Pose>) -> Pose {
    let &Derailment {
        elapsed,
        duration,
        side,
        speed,
        limit,
        cause,
        car: first,
    } = incident;
    if elapsed <= 0. || duration <= 0. {
        return car;
    }
    let t = unit(elapsed / duration);
    let curve = cause == Cause::Overspeed;
    let force = if curve {
        unit((speed - limit) / 50. + speed / 240.)
    } else {
        unit(speed / 85.)
    };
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
            car.shift(X, (front.x + back.x) / 2.);
            car.shift(Y, PIVOT + (front.y + back.y) / 2.);
            car.shift(Z, z - shortening / 2.);
            car.turn(Y, js::atan2(-dx, span));
            car.turn(X, js::asin(dy / length));
            car.turn(Z, (front.roll + back.roll) / 2.);
            car.shift(Y, -PIVOT);
            // Adjacent rail tangents differ on a bend. Ease the leading coupler
            // onto the preceding coach as the disturbance reaches this joint.
            if let Some(ahead) = ahead
                && !tunnel
                && front.progress > 0.
            {
                let mut target = ahead.point(PIVOT, length / 2.);
                let nose = car.point(PIVOT, -length / 2.);
                car.position.add_scaled_vector(*target.sub(nose), front.progress);
            }
        }
        z -= shortening;
        front = back;
    }
    car
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::Value;

    #[test]
    fn trains_leave_the_track_like_the_web() {
        crate::oracle::check("scene/derailment", |_, input| {
            let poses = |row: &Value| {
                let incident = Derailment {
                    cause: match row["cause"].text() {
                        "overspeed" => Cause::Overspeed,
                        "collision" => Cause::Collision,
                        _ => Cause::Buffer,
                    },
                    speed: row["speed"].num(),
                    limit: row["limit"].num(),
                    side: row["side"].num(),
                    elapsed: row["elapsed"].num(),
                    duration: row["duration"].num(),
                    car: row["car"].num(),
                };
                let mut ahead = None;
                let mut out = vec![];
                for (i, rail) in row["rail"].list().iter().enumerate() {
                    let q = rail[1].nums();
                    let rail = Pose {
                        position: rail[0].vec3(),
                        rotation: Quaternion::new(q[0], q[1], q[2], q[3]),
                    };
                    let pose = derail_car(rail, i, row["length"].num(), &incident, row["tunnel"].bool(), ahead.as_ref());
                    out.push(Value::List(vec![pose.position.into(), pose.rotation.into()]));
                    ahead = Some(pose);
                }
                Value::List(out)
            };
            Value::List(input.list().iter().map(poses).collect())
        });
    }
}
