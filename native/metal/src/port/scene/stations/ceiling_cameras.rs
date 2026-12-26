//! The shapes of the cameras over the platforms below ground. White housings with a dark
//! ball under a pole: Garak Market (#20115), Byeollae (#18526), Guri (#18527) and Suwon City
//! Hall (#19370), close to the ceiling at Isu (#19). Pale boxes under a pole: Sookmyung
//! Women's University (#20128), Seonjeongneung (#364) and Dogok (#18821). Barrels: Cheonho
//! (#861) and Gasan Digital Complex (#301). Sizes and heights are estimates.
use super::globe_lamp::BALL;
use crate::material::Mat;
use crate::scene::geometry::Batch;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Eye {
    /// A white housing over a dark ball, so far below the ceiling.
    Dome(f64),
    Case,
}
/// The shape a photograph shows at a station.
pub fn eye_of(line: &str, stop: &str) -> Option<Eye> {
    Some(match (line, stop) {
        ("K3", "350") | ("Kd", "K243") => Eye::Dome(0.3),
        ("K8", "804" | "807") => Eye::Dome(0.34),
        ("K7", "736") => Eye::Dome(0.),
        // Hongik University, airport railway: #971.
        ("Ke", "A03") => Eye::Dome(0.34),
        ("K4", "427") | ("Kd", "K214" | "K217") => Eye::Case,
        _ => return None,
    })
}
/// `h` is the ceiling and `way` where a box looks along the platform.
pub fn hang(b: &Batch, eye: Eye, [d, x]: [f64; 2], h: f64, way: f64) {
    match eye {
        Eye::Dome(drop) => {
            if drop > 0. {
                b.pole(Mat::PAINT, d, x, h - drop / 2., 0.02, drop, 0xd2d1cc);
            }
            let top = h - drop;
            b.pole(Mat::PAINT, d, x, top - 0.02, 0.07, 0.04, 0xe6e6e2);
            b.pole(Mat::PAINT, d, x, top - 0.1, 0.09, 0.13, 0xe9e9e5);
            b.place(&BALL, Mat::RUBBER, d, x, top - 0.17, 0.15, 0.15, 0.15, 0x121417);
        }
        Eye::Case => {
            b.pole(Mat::PAINT, d, x, h - 0.17, 0.02, 0.34, 0xd2d1cc);
            b.box_(Mat::PAINT, d, x, h - 0.355, 0.07, 0.04, 0.1, 0xc9c8c2);
            b.box_(Mat::PAINT, d, x, h - 0.43, 0.12, 0.11, 0.32, 0xdcdbd4);
            b.box_(Mat::PAINT, d + way * 0.02, x, h - 0.368, 0.145, 0.012, 0.4, 0xe4e3dd);
            b.box_(Mat::RUBBER, d + way * 0.162, x, h - 0.43, 0.09, 0.08, 0.006, 0x15171a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::js;
    use crate::material::Surfaces;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// Every shape is drawn under its ceiling and stays over the heads of the people.
    #[test]
    fn a_camera_hangs_close_under_its_ceiling() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K8", 0, 1_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1_f64, &tracks));
        let kit = Surfaces::open();
        let mut seen = 0_usize;
        for (line, stop) in [("K3", "350"), ("K4", "427"), ("K7", "736"), ("K8", "804"), ("K8", "807"), ("Ke", "A03"), ("Kd", "K214"), ("Kd", "K217"), ("Kd", "K243")] {
            let eye = eye_of(line, stop).unwrap();
            for way in [1_f64, -1_f64] {
                let b = Batch::new(&c, &kit, "Ceiling camera");
                let d = c.stations[1].d;
                hang(&b, eye, [d, 3_f64], 4_f64, way);
                let p = b.coord(d, 3_f64, 4_f64);
                let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
                for q in b.around(&[[p.x, p.y, p.z]], [2_f64, 2_f64, 2_f64]).iter().flat_map(|(_, t)| t) {
                    low = js::min(low, q[1]);
                    high = js::max(high, q[1]);
                }
                // From the ceiling down: the track here is not at height 0.
                let (low, high) = (low - p.y, high - p.y);
                assert!(js::abs(high) < 0.01_f64, "{line} {stop}: {high}");
                assert!(low > -0.6_f64 && low < -0.1_f64, "{line} {stop}: {low}");
                seen += 1_usize;
            }
        }
        assert_eq!(seen, 18_usize);
        assert_eq!(eye_of("K5", "547"), None);
    }
}
