//! The floor whose mirror image is worth a picture of its own: that of the
//! station hall the eye is in, or of the platforms of the nearest station.
//! Not from the web.
use super::view::{Eye, View};
use crate::course::{Course, Frame};
use crate::geom::{Vector3, v3};
use crate::js::{self, PI};
use crate::scene::concourse::hall_level;

/// A point of the floor and the way up from it. Platforms follow the grade of
/// their track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloorPlane {
    pub at: Vector3,
    pub normal: Vector3,
}
impl FloorPlane {
    fn new(p: &Frame) -> Self {
        let grade = js::tan(p.pitch);
        Self { at: v3(p.x, p.y, p.z), normal: *v3(-grade * p.dx, 1., -grade * p.dz).normalize() }
    }
}

/// Farther ones show too little of their floor.
const SIGHT: f64 = 60.;
/// Rays of the grid below which have to hit the floor, about a twentieth.
const ENOUGH: usize = 3;

/// The plane to mirror the scene in, if enough of the floor may be in view.
/// What stands before the floor is not looked at.
pub fn floor_in_view(c: &Course, view: &View) -> Option<FloorPlane> {
    // The saloon has a floor at the height of the platform.
    if view.mode.riding() {
        return None;
    }
    let d = if view.flying() { view.flight.distance } else { view.eye_distance };
    let st = c.nearest(d);
    let (p, along, beside, high) = if let Some(p) = hall_level(c, st, view.eye.position, d) {
        (p, [-SIGHT, SIGHT], [0., SIGHT], 6.)
    } else {
        if st.away(d) > SIGHT + 20. {
            return None;
        }
        let (a, z) = (st.d - st.half, st.d + st.half);
        let at = js::max(a, js::min(d, z));
        let mut p = c.frame(at);
        // `floor` of station.rs.
        p.y += c.line.train.floor - 0.026;
        // Nobody sees a platform through the street above it.
        (p, [a - at, z - at], [st.edge, 18.], if st.outside { 30. } else { 6. })
    };
    let plane = FloorPlane::new(&p);
    let above = plane.normal.dot(view.eye.position - plane.at);
    (above > 0.3 && above < high && seen(&view.eye, &p, &plane, along, beside) >= ENOUGH).then_some(plane)
}

/// How many of 56 rays meet the floor within reach, between `along` on the
/// track and `beside` on either side of it.
fn seen(eye: &Eye, p: &Frame, plane: &FloorPlane, along: [f64; 2], beside: [f64; 2]) -> usize {
    let half = js::tan(eye.fov * PI / 360.);
    let above = plane.normal.dot(eye.position - plane.at);
    let rays = (0..7).flat_map(|i| (0..8).map(move |j| [f64::from(j) / 4. - 0.875, (f64::from(i) - 3.) / 3.5]));
    rays.filter(|&[x, y]| {
        let ray = *v3(x * eye.aspect * half, y * half, -1.).apply_quaternion(eye.rotation);
        let fall = -plane.normal.dot(ray);
        if fall <= 0. || above / fall * ray.length() > SIGHT {
            return false;
        }
        let mut hit = eye.position;
        hit.add_scaled_vector(ray, above / fall);
        let [u, v] = [hit.x - p.x, hit.z - p.z];
        let (ahead, side) = (u * p.dx + v * p.dz, (v * p.dx - u * p.dz).abs());
        ahead >= along[0] && ahead <= along[1] && side >= beside[0] && side <= beside[1]
    })
    .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Quaternion;

    fn eye(tilt: f64, height: f64) -> Eye {
        let rotation = *Quaternion::default().set_from_axis_angle(v3(1., 0., 0.), tilt);
        Eye { position: v3(100., 40. + height, -200.), rotation, fov: 60., aspect: 1.8, near: 0.035, far: 13000. }
    }
    /// A track that leads away from the eye.
    fn track(pitch: f64) -> Frame {
        Frame { x: 100., y: 40., z: -200., dx: 0., dz: -1., pitch, ..Frame::default() }
    }

    #[test]
    fn the_plane_climbs_with_the_track() {
        let plane = FloorPlane::new(&track(js::atan(0.03)));
        // 10 m ahead the rails are 0.3 m higher.
        assert!(plane.normal.dot(v3(0., 0.3, -10.)).abs() < 1e-12);
        assert!((plane.normal.length() - 1.).abs() < 1e-12 && plane.normal.y > 0.99);
    }

    #[test]
    fn a_floor_out_of_sight_is_not_mirrored() {
        let p = track(0.);
        let plane = FloorPlane::new(&p);
        let count = |tilt, along, beside| seen(&eye(tilt, 1.6), &p, &plane, along, beside);
        let whole = ([-SIGHT, SIGHT], [0., SIGHT]);
        assert!(count(0., whole.0, whole.1) >= 16);
        // Looking at the ceiling, or with the whole station behind.
        assert_eq!(count(0.9, whole.0, whole.1), 0);
        assert_eq!(count(0., [-90., -1.], whole.1), 0);
        // The bed of the track between the platforms does not count.
        assert!(count(0., whole.0, [1.6, 18.]) < count(0., whole.0, whole.1));
        assert!(count(0., whole.0, [1.6, 18.]) >= ENOUGH);
    }
}
