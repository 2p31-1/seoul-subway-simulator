//! The box of the car the eye is in. Motion blur leaves alone what is inside:
//! the desk, its instruments and the frames of the windows. Not from the web.
use super::view::Body;
use crate::geom::Matrix4;

/// The front window, its wipers and the bow of the walls reach beyond the nominal size. Estimated.
const SIDE: f64 = 0.1;
const END: f64 = 0.35;
const BELOW: f64 = 0.2;
const ROOF: f64 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cabin {
    /// From the car to the world.
    pub car: Matrix4,
    /// Corners of the box in the car.
    pub low: [f64; 3],
    pub high: [f64; 3],
}
impl Cabin {
    pub fn new(car: Matrix4, body: &Body) -> Self {
        let (x, z) = (body.width / 2. + SIDE, body.length / 2. + END);
        Self { car, low: [-x, -BELOW, -z], high: [x, body.height + ROOF, z] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;

    #[test]
    fn the_desk_is_inside_and_the_platform_is_not() {
        let body = Body {
            cars: 10,
            length: 19.5,
            width: 3.12,
            height: 3.75,
            floor: 1.1,
            cab: v3(-0.6, 2.4, -8.7),
            passenger: v3(0., 2.6, 6.),
            last_doors: [7., 7.],
            reach: [-0.4, 0.3],
        };
        let cabin = Cabin::new(Matrix4::new(), &body);
        let holds = |p: [f64; 3]| (0..3).all(|k| p[k] > cabin.low[k] && p[k] < cabin.high[k]);
        // The eye, the desk before it, the wipers and the far end of the saloon.
        for p in [[-0.6, 2.4, -8.7], [-0.6, 1.9, -9.4], [0.3, 2.2, -9.95], [0., 1.1, 9.7]] {
            assert!(holds(p), "{p:?}");
        }
        // The screen doors, the track ahead and a signal beside it.
        for p in [[1.85, 2., 0.], [0., 0., -12.], [2.2, 3., -11.]] {
            assert!(!holds(p), "{p:?}");
        }
    }
}
