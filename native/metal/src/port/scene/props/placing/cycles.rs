//! How much of the cycles on a square is drawn. Some rows have more than forty
//! of them, and a full cycle costs more than four thousand triangles. The ones
//! nearest to the door are drawn in full, up to five or one bay, and the others
//! as from further away. Long rows get a plain cycle there.
use super::super::form::{Form, MATTE, Made};
use super::super::street_kr::{Street, mesh, mesh_of};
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
    /// Detail of the cycles there, none for the plain ones.
    pub(super) fn detail(&self, off: f64, lod: Lod) -> Option<Lod> {
        if self.close(off) {
            Some(lod)
        } else if self.plain {
            None
        } else {
            Some(Lod::Mid)
        }
    }
}

/// The cycle of the streets in this detail, or the plain one.
pub(super) fn model(detail: Option<Lod>) -> Arc<Made> {
    match detail {
        Some(lod) => mesh(Street::Cycle, lod),
        None => mesh_of("plain cycle", Lod::Mid, |f, _| plain(f)),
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
        let full = (0..16).filter(|i| open.detail(3. + f64::from(*i), Lod::Near) == Some(Lod::Near)).count();
        assert_eq!((full, open.detail(9., Lod::Near)), (5, Some(Lod::Mid)));
        // Nine bays: one in full, the others plain.
        let long = row(9, BAY);
        assert!(long.close(3.) && !long.close(4.) && long.detail(4., Lod::Near).is_none());
        // Things without cycles have no say.
        assert!(!Plan::new(vec![(1., 0)]).close(1.));
    }

    /// Its wheels are on the ground at the same places, and it is cheap.
    #[test]
    fn the_plain_cycle_stands_in_for_the_other() {
        let (plain, whole) = (model(None), model(Some(Lod::Mid)));
        assert!(plain.triangles() <= 180, "{}", plain.triangles());
        let ([low, high], [least, most]) = (plain.bounds(), whole.bounds());
        assert!(low[1] > -0.01 && low[1] < 0.03, "{low:?}");
        for i in [0, 2] {
            assert!(low[i] >= least[i] - 0.01 && high[i] <= most[i] + 0.01, "{low:?} {high:?} {least:?} {most:?}");
        }
    }
}
