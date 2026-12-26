//! White tower coolers that stand beside the rescue lockers and the columns of
//! Lines 7 and 8: Madeul (#41204), Junggye (#5690), Nonhyeon (#20170), Daerim
//! (#47880), Amsa (#18529) and Munjeong (#20174). The maker's plate is left out.
use crate::js::PI;
use crate::material::Mat;
use crate::scene::geometry::*;

/// Where the cooler stands along the platform, against the middle of the
/// locker. Beside a wall it follows the blue panel, among columns it leans on
/// the far side of the column that the locker follows.
pub fn cooler_beside(line: &str, code: &str, wall: bool) -> Option<f64> {
    match (line, code) {
        ("K7", "712" | "714") if !wall => Some(-2.5),
        ("K7", "732" | "744") | ("K8", "810" | "811" | "814" | "818") if wall => Some(-1.14),
        _ => None,
    }
}
/// The louvres face side s of the platform, both sides for 0.
pub fn tower_cooler(b: &Batch, d: f64, x: f64, s: f64, f: f64, tone: u32) {
    let (deep, high, wide) = (0.4, 1.84, 0.58);
    b.box_(Mat::PAINT, d, x, f + 0.06 + high / 2., deep, high, wide, tone);
    b.box_(Mat::RUBBER, d, x, f + 0.03, deep - 0.04, 0.06, wide - 0.04, 0x33373a);
    for o in if s != 0. { vec![s] } else { vec![-1., 1.] } {
        let front = x + o * (deep / 2. + 0.004);
        // Outlet above, a plain door, and the intake over the lower half.
        b.box_(Mat::RUBBER, d, front, f + 1.66, 0.01, 0.3, 0.48, 0x4a4f52);
        for k in 0..5 {
            b.box_(Mat::PAINT, d, front + o * 0.008, f + 1.55 + f64::from(k) * 0.056, 0.014, 0.02, 0.48, tone);
        }
        b.box_(Mat::RUBBER, d, front, f + 1.36, 0.01, 0.1, 0.2, 0x2a2f33);
        b.box_(Mat::STEEL, d, front, f + 1.27, 0.012, 0.012, wide - 0.02, 0x9ea3a4);
        for k in 0..13 {
            b.box_(Mat::STEEL, d, front, f + 0.24 + f64::from(k) * 0.07, 0.01, 0.018, 0.46, 0xa3a8a9);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.026, 0.9, 1.1, 0., WHITE, -PI / 2.);
}
