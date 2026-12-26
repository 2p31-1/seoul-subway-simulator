//! Street-level additions on the Seohae Line. Distances are estimates from
//! the exit photos. The origin is the stairwell centre, not the last tread.
//! +u is on the right when leaving, and -v leads into the forecourt.
use super::*;

pub(super) fn place(s: &Site<'_>) {
    let edge = s.width * 0.5;
    let front = -s.length * 0.5;
    match (s.station, s.exit) {
        ("시흥대야", "1") => {
            // 4447: shrubs past the existing twin lamp along the open rail.
            s.put(-edge - 1.5, front + 4.1, -FRAC_PI_2, Ground::Bed);
            // Salmon bands run along the outer margin of the upper square.
            // Leave both the existing apron and the lower deck untouched.
            s.put(-edge - 3.01, front - 1.5, 0., Ground::Twin);
        }
        ("신천", "1") => {
            // 34283: covered bikes farther down the glass wall. The first
            // loose bike at the sign is already in sites_metro_c.
            s.put(-edge - 1.5, front + 5.6, -FRAC_PI_2, Mobility::BikeArch);
        }
        ("신천", "2") => {
            // 45639: one tree from the line on the street side. Its pit is
            // 1.32 m across. Keep the larger crown clear of the glass box.
            s.put(edge + 1.92, front + 3.55, 0., Ground::TreePit);
        }
        ("신천", "4") => {
            // 25104, 45629: low strip between the wall and the lift path.
            for d in [2.65, 5.71] {
                s.put(edge + 0.55, front + d, FRAC_PI_2, Ground::Hedge);
            }
        }
        ("신천", "5") => {
            // The shrubs end near the portal. Keep the grass beyond clear.
            s.put(-edge - 1.37, front - 0.25, -FRAC_PI_2, Ground::Hedge);
            for d in [3.15, 7.05] {
                s.put(edge + 2.47, front + d, 0., Ground::TreePit);
            }
        }
        ("신현", "1") => {
            // 3290: supported tree on the right, hedge on the opposite side.
            s.put(edge + 3.30, front + 4.35, 0., Ground::TreeGuard);
            s.put(-edge - 2.75, front + 4.10, -FRAC_PI_2, Ground::Bed);

            // 31302: the brick walk through the lawn between the two exits
            // belongs here only once. Exit 2 is at (-18.81,-1.87) in this
            // frame. Keep to the shared middle, short of the parking area.
            for i in 0..4 {
                s.put(-9.40, front + 1.5 + 3. * f64::from(i), 0., Ground::Brick);
            }
        }
        ("신현", "2") => {
            // 3291: here the tree and the exit pillar are on the left.
            s.put(-edge - 3.40, front + 4.35, 0., Ground::TreeGuard);
            s.put(edge + 2.70, front + 2.4, FRAC_PI_2, Ground::Hedge);
        }
        ("시흥시청", "1") => {
            // 27267: the shelter faces the street. Retain the lamp and
            // leave the strip at the bottom of the stairs open.
            s.put(edge + 2.60, front + 2.25, FRAC_PI_2, Mobility::BusStop);
            s.put(-edge - 4.95, front + 4.35, 0., Ground::TreeGuard);
        }
        ("시흥시청", "2") => {
            // 29460, 34281: the canopy begins beyond the row of loose bikes.
            s.put(-edge - 1.54, front + 9.45, -FRAC_PI_2, Mobility::BikeArch);
            // Far side of the asphalt strip, away from the crossing.
            s.put(-edge - 5.65, front + 6.25, -FRAC_PI_2, Ground::Hedge);
        }
        ("시흥시청", "3") => {
            // 19328: only the low shrubs beside the glass balustrade.
            s.put(-edge - 2.85, front + 4.10, -FRAC_PI_2, Ground::Bed);
        }
        _ => {}
    }
}
