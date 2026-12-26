//! Concrete piers beside the platform roads at the stations of Line 9.
//!
//! The side platforms filmed from the cab have them, close enough together to
//! read as one wall from a passing train: rgWF_vBONXU (Yeouido and Saetgang),
//! 0FrT1wnaKPY (Sinbanpo to Yeouido), E-UYelvslIA (Airport Market to Yeomchang)
//! and the rear view WzyIQzoJ_NM (Bongeunsa to Sinnonhyeon), where the screens
//! of the other platform show through the gaps. So they do from the side window
//! at Samjeon (mcuojZeYzNI, 1038 s). The remaining stations take the same row.
//!
//! With passing roads the piers part each of them from the platform road beside it
//! and the middle stays open: WzyIQzoJ_NM at 195 s runs through Samseong Jungang
//! with one row at hand and the other beyond the opposite road, and rgWF_vBONXU at
//! 126 s stands at Saetgang next to a row. Sapyeong is taken to be alike.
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
/// The piers are a pale, nearly neutral grey. The blue makes up for the warm
/// picture of the concrete.
const PALE: u32 = 0xc6cad5;
const DARK: u32 = 0x8c8e92;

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

/// Middles of the rows among `roads`, each with half the way to the next road.
/// Piers part all neighbours without a platform in between, except the inner two
/// of four roads that have none at all between them.
fn rows(roads: impl Iterator<Item = f64>, taken: impl Fn(f64) -> bool) -> Vec<[f64; 2]> {
    let mut all: Vec<f64> = roads.collect();
    js::sort_by(&mut all, |p, q| p - q);
    all.dedup_by(|q, p| *q - *p < 0.5);
    let mut free: Vec<_> = all.windows(2).map(|w| [(w[0] + w[1]) / 2., (w[1] - w[0]) / 2.]).filter(|row| !taken(row[0])).collect();
    if free.len() == 3 {
        free.remove(1);
    }
    free
}

/// `y` is the underside of the slab over the roads and `taken` tells where the
/// platforms are.
pub fn nine_median(b: &Batch, mid: f64, [a, z]: [f64; 2], y: f64, taken: impl Fn(f64) -> bool) {
    let c = &b.course;
    for d in spots(mid, a, z) {
        for [x, room] in rows(side_roads(c, d).chain([0., gap_at(c, d)]), &taken) {
            if room < 1.9 {
                continue;
            }
            let thick = thickness(c, d, room);
            b.box_(Mat::CEMENT, d, x, (FOOT + y) / 2., thick, y - FOOT, LENGTH, PALE);
            b.box_(Mat::CEMENT, d, x, (BED + FOOT) / 2., thick + 0.012, FOOT - BED, LENGTH + 0.012, DARK);
            for e in [-1., 1.] {
                // The number of the pier, on both ends.
                b.box_(Mat::RUBBER, d + e * (LENGTH / 2. + 0.004), x, 2., 0.17, 0.1, 0.008, 0x26282a);
                // Cables run along the head of the row.
                b.box_(Mat::RUBBER, d, x + e * (thick / 2. + 0.03), y - 0.42, 0.06, 0.08, js::min(PITCH, 2. * (z - d)), 0x2c2e2f);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passing_roads_part_the_row() {
        let at = |roads: &[f64], from: f64, to: f64| rows(roads.iter().copied(), |x| x > from && x < to);
        assert_eq!(at(&[0., 4.4, 0., 4.4], 6., 12.), [[2.2, 2.2]]);
        // A local train beside the platform and an express on the passing road.
        assert_eq!(at(&[4., 8., 0., 12.], 14., 20.), [[2., 2.], [10., 2.]]);
        assert_eq!(at(&[-4., 8., 0., 4.], 10., 16.), [[-2., 2.], [6., 2.]]);
        // An island stands between two of the roads.
        assert_eq!(at(&[0., 4., 16.], 6., 14.), [[2., 2.]]);
    }

    #[test]
    fn piers_stand_clear_of_the_ends() {
        let all: Vec<_> = spots(1000., 900., 1101.).collect();
        // The steps add up, so the middle is met but for a rounding error.
        assert!(all.iter().any(|d| js::abs(d - 1000.) < 1e-6) && all.len() > 40);
        assert!(all.iter().all(|d| d - LENGTH / 2. > 900. && d + LENGTH / 2. < 1101.));
        assert!(all.windows(2).all(|w| js::abs(w[1] - w[0] - PITCH) < 1e-6));
    }
}
