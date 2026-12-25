//! How much of the cycles on a square is drawn. Some rows have more than forty
//! of them, and a full cycle costs more than four thousand triangles. The ones
//! nearest to the door are drawn in full, up to five or one bay, and the others
//! with less. Long rows get a plain cycle there. From 25 m on all of them are
//! drawn as from far away.
use super::super::form::{Form, MATTE, Made};
use super::super::street_kr::{Street, in_a_row, mesh, mesh_of};
use super::Lod;
use crate::js;
use std::sync::Arc;

/// Places under one bay of a roof.
pub(super) const BAY: usize = 5;
/// Cycles drawn in full before one door.
const CLOSE: usize = 5;
/// The most places before a door where the others are not plain. A bay counts
/// for one more, as its roof and its rack cost about as much as a cycle.
const FEW: usize = 16;

/// How a cycle or a rack is drawn.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Detail {
    Full,
    /// Behind the first ones, but close enough to be walked up to.
    Row,
    /// From where the second band of `add_detail` begins.
    Far,
    /// The stand-in for the cycles of long rows.
    Plain,
}
pub(super) struct Plan {
    /// Metres from the door to the last full one.
    reach: f64,
    plain: bool,
}
impl Plan {
    /// From the distance and the number of places of every part.
    pub(super) fn new(mut parts: Vec<(f64, usize)>) -> Self {
        parts.retain(|(_, n)| *n > 0);
        parts.sort_by(|p, q| p.0.total_cmp(&q.0));
        let (mut reach, mut full) = (0., 0);
        for (off, n) in &parts {
            if full + n > CLOSE {
                break;
            }
            (reach, full) = (*off, full + n);
        }
        let cost: usize = parts.iter().map(|(_, n)| if *n == BAY { n + 1 } else { *n }).sum();
        Self { reach, plain: cost > FEW }
    }
    /// Whether a part this far from the door is one of the first.
    pub(super) fn close(&self, off: f64) -> bool {
        off <= self.reach
    }
    /// Detail of the cycles there in one of the two bands of `add_detail`.
    pub(super) fn detail(&self, off: f64, lod: Lod) -> Detail {
        if self.plain && !self.close(off) { Detail::Plain } else { self.rack(off, lod) }
    }
    /// Detail of their rack.
    pub(super) fn rack(&self, off: f64, lod: Lod) -> Detail {
        match lod {
            Lod::Mid => Detail::Far,
            Lod::Near if self.close(off) => Detail::Full,
            Lod::Near => Detail::Row,
        }
    }
}

/// The cycle of the streets in this detail, or the plain one.
pub(super) fn model(detail: Detail) -> Arc<Made> {
    match detail {
        Detail::Plain => mesh_of("plain cycle", Lod::Mid, |f, _| plain(f)),
        _ => made(Street::Cycle, detail),
    }
}
/// The rack in this detail. No rack is plain.
pub(super) fn rack(detail: Detail) -> Arc<Made> {
    made(Street::CycleRack, detail)
}
fn made(kind: Street, detail: Detail) -> Arc<Made> {
    match detail {
        Detail::Full => mesh(kind, Lod::Near),
        Detail::Row => in_a_row(kind),
        Detail::Far | Detail::Plain => mesh(kind, Lod::Mid),
    }
}
/// Wheels, frame, bar and saddle where the cycle of `street_kr` has them.
fn plain(f: &mut Form) {
    let (black, white) = (0x232425, 0xd9dbd8);
    for z in [-0.55, 0.53] {
        let wheel: Vec<[f64; 3]> = (0..=8)
            .map(|i| {
                let (s, c) = js::sin_cos(f64::from(i) / 8. * 2. * js::PI);
                [0., 0.305 - 0.281 * c, z + 0.281 * s]
            })
            .collect();
        f.tube(MATTE, black, &wheel, [0.024; 2], 3);
    }
    let (crank, seat, head) = ([0., 0.29, -0.09], [0., 0.84, -0.31], [0., 0.76, 0.34]);
    f.tube(MATTE, white, &[crank, [0., 0.42, 0.17], head], [0.032, 0.028], 3);
    for (a, b, r) in [(crank, seat, 0.02), (crank, [0., 0.305, -0.55], 0.018), (head, [0., 0.305, 0.53], 0.022)] {
        f.rod(MATTE, white, a, b, r, 3);
    }
    f.rod(MATTE, white, head, [0., 1.04, 0.29], 0.016, 3);
    f.rod(MATTE, black, [-0.28, 1.05, 0.24], [0.28, 1.05, 0.24], 0.016, 3);
    f.block(MATTE, black, [0., 0.89, -0.32], [0.13, 0.06, 0.25], 0.);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_places_are_drawn_in_full() {
        let row = |n: usize, each: usize| Plan::new((0..n).map(|i| (3. + i as f64, each)).collect());
        // Sixteen in the open: five in full, the others as from further away.
        let open = row(16, 1);
        let full = (0..16).filter(|i| open.detail(3. + f64::from(*i), Lod::Near) == Detail::Full).count();
        assert_eq!((full, open.detail(9., Lod::Near)), (5, Detail::Row));
        assert!([3., 9.].iter().all(|off| open.detail(*off, Lod::Mid) == Detail::Far));
        // Nine bays: one in full, the others plain.
        let long = row(9, BAY);
        assert!(long.close(3.) && !long.close(4.) && long.detail(4., Lod::Near) == Detail::Plain);
        assert!(long.rack(4., Lod::Near) == Detail::Row && long.rack(3., Lod::Mid) == Detail::Far);
        // Things without cycles have no say.
        assert!(!Plan::new(vec![(1., 0)]).close(1.));
    }

    /// Its wheels are on the ground at the same places, and it is cheap.
    #[test]
    fn the_plain_cycle_stands_in_for_the_other() {
        let (plain, whole) = (model(Detail::Plain), model(Detail::Far));
        assert!(plain.triangles() <= 180, "{}", plain.triangles());
        // Every step costs less than the one before it, and all are alike in size.
        let steps = [Detail::Full, Detail::Row, Detail::Far].map(model);
        assert!(steps.windows(2).all(|w| w[1].triangles() * 2 < w[0].triangles() * 3 / 2), "{:?}", steps.map(|m| m.triangles()));
        let boxes = [Detail::Full, Detail::Row, Detail::Far].map(|detail| model(detail).bounds());
        for (a, b) in boxes.iter().flatten().zip(boxes.iter().skip(1).flatten()) {
            assert!((0..3).all(|i| js::abs(a[i] - b[i]) < 0.03), "{boxes:?}");
        }
        let ([low, high], [least, most]) = (plain.bounds(), whole.bounds());
        assert!(low[1] > -0.01 && low[1] < 0.03, "{low:?}");
        for i in [0, 2] {
            assert!(low[i] >= least[i] - 0.01 && high[i] <= most[i] + 0.01, "{low:?} {high:?} {least:?} {most:?}");
        }
    }
}
