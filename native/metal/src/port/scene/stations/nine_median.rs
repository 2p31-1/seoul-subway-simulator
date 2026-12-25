//! Concrete piers between the two middle roads at the stations of Line 9.
//!
//! The side platforms filmed from the cab have them, close enough together to
//! read as one wall from a passing train: rgWF_vBONXU (Yeouido and Saetgang),
//! 0FrT1wnaKPY (Sinbanpo to Yeouido), E-UYelvslIA (Airport Market to Yeomchang)
//! and the rear view WzyIQzoJ_NM (Bongeunsa to Sinnonhyeon), where the screens
//! of the other platform show through the gaps. So they do from the side window
//! at Samjeon (mcuojZeYzNI, 1038 s). The remaining stations take the same row.
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::way::{gap_at, side_roads};

/// Read off WzyIQzoJ_NM at 153 s and rgWF_vBONXU at 126 s against the rails and
/// the sleepers. The row is about 0.6 m thick there. The roads of the model lie
/// 4.3 m apart, which leaves room for less.
const PITCH: f64 = 4.3;
const LENGTH: f64 = 1.9;
const THICK: f64 = 0.44;
/// Left free between a passing car and a pier.
const ROOM: f64 = 0.05;
/// Top of the trough the roads lie in, and of the darker foot of the piers.
const BED: f64 = -0.41;
const FOOT: f64 = 0.85;

/// Middle of the piers between `a` and `z`, counted from the stop at `mid`.
fn spots(mid: f64, a: f64, z: f64) -> impl Iterator<Item = f64> {
    let first = js::ceil((a + LENGTH / 2. + 0.1 - mid) / PITCH);
    js::upto(mid + first * PITCH, z - LENGTH / 2. - 0.1, PITCH)
}

/// The piers are thinner on a sharp bend, where the ends and the middle of a
/// car swing out over the rails. `reach` is half the way to the next road.
fn thickness(c: &Course, d: f64, reach: f64) -> f64 {
    let (long, pivot) = (c.length_of_car, c.length_of_car * 0.348);
    let swing = js::max(pivot * pivot, long * long / 4. - pivot * pivot) / 2. * js::abs(c.curvature(d));
    js::min(THICK, js::max(0.2, 2. * (reach - c.line.train.width / 2. - swing - ROOM)))
}

/// `y` is the underside of the slab over the roads and `taken` tells where the
/// platforms are.
pub fn nine_median(b: &Batch, mid: f64, [a, z]: [f64; 2], y: f64, taken: impl Fn(f64) -> bool) {
    let c = &b.course;
    for d in spots(mid, a, z) {
        let gap = gap_at(c, d);
        let x = gap / 2.;
        let room = side_roads(c, d).chain([0., gap]).map(|road| js::abs(road - x)).fold(f64::INFINITY, js::min);
        if room < 1.9 || taken(x) {
            continue;
        }
        let thick = thickness(c, d, room);
        b.box_(Mat::CEMENT, d, x, (FOOT + y) / 2., thick, y - FOOT, LENGTH, 0xb4b1a8);
        b.box_(Mat::CEMENT, d, x, (BED + FOOT) / 2., thick + 0.012, FOOT - BED, LENGTH + 0.012, 0x7b7973);
        // The number of the pier, on both ends.
        for e in [-1., 1.] {
            b.box_(Mat::RUBBER, d + e * (LENGTH / 2. + 0.004), x, 2., 0.17, 0.1, 0.008, 0x26282a);
        }
        // Cables run along the head of the row.
        for e in [-1., 1.] {
            b.box_(Mat::RUBBER, d, x + e * (thick / 2. + 0.03), y - 0.42, 0.06, 0.08, js::min(PITCH, 2. * (z - d)), 0x2c2e2f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piers_stand_clear_of_the_ends() {
        let all: Vec<_> = spots(1000., 900., 1101.).collect();
        // The steps add up, so the middle is met but for a rounding error.
        assert!(all.iter().any(|d| js::abs(d - 1000.) < 1e-6) && all.len() > 40);
        assert!(all.iter().all(|d| d - LENGTH / 2. > 900. && d + LENGTH / 2. < 1101.));
        assert!(all.windows(2).all(|w| js::abs(w[1] - w[0] - PITCH) < 1e-6));
    }
}
