//! Side tracks that are fed from a covered rail beside them, without wires.
use crate::geom::{Vector3, v3};
use crate::material::Mat;

// Incheon Line 2, the Gimpo Goldline and EverLine: the middle of the depot
// and how far its tracks reach.
const DEPOTS: [[f64; 3]; 3] = [[-19379., 14490., 1200.], [-31978., -8120., 1300.], [16335., 35843., 1000.]];
/// From the middle of the track to the fed rail, as on the main line.
const BESIDE: f64 = 1.15;

pub fn third_rail_yard(x: f64, z: f64) -> bool {
    DEPOTS.iter().any(|[a, b, reach]| (x - a).hypot(z - b) < *reach)
}
/// The rail on one side of a piece of track, where nothing else lies.
/// `clear` tells whether a place that many metres beside the middle is free,
/// and `block` draws at a distance along the piece, beside it and above it.
/// The cover follows a photograph of the depot at Yangchon. Its height and
/// the side it lies on are estimates.
pub fn third_rail(span: f64, clear: &dyn Fn(f64) -> bool, block: &dyn Fn(Mat, f64, f64, f64, Vector3, u32)) {
    let Some(q) = [BESIDE, -BESIDE].into_iter().find(|q| clear(*q)) else { return };
    let long = span + 0.03;
    block(Mat::STEEL, 0., q, 0.7, v3(0.07, 0.09, long), 0x8d8a84);
    block(Mat::BASE, 0., q, 0.79, v3(0.17, 0.05, long), 0xc9cac5);
    block(Mat::BASE, 0., q + 0.075 * q.signum(), 0.71, v3(0.02, 0.15, long), 0xbfc0bb);
    let posts = (span / 2.5).round().max(1.);
    for n in 0..posts as i32 {
        let t = ((f64::from(n) + 0.5) / posts - 0.5) * span;
        block(Mat::BASE, t, q + 0.11 * q.signum(), 0.58, v3(0.05, 0.42, 0.09), 0xa9aaa5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn the_rail_keeps_to_the_free_side() {
        let side = |clear: &dyn Fn(f64) -> bool| {
            let seen = RefCell::new(vec![]);
            third_rail(10., clear, &|_, t, q, _, _, _| {
                assert!(t.abs() < 5.);
                seen.borrow_mut().push(q);
            });
            seen.into_inner()
        };
        assert!(side(&|_| true).iter().all(|q| *q > 1.));
        assert!(side(&|q| q < 0.).iter().all(|q| *q < -1.));
        assert!(side(&|_| false).is_empty());
        assert!(third_rail_yard(-31950., -8110.) && !third_rail_yard(-20777., -310.));
    }
}
