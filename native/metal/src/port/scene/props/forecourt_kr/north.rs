//! The three unnumbered entries use the settled doors of the station houses.
//! The second door at Goksan uses the frame of the existing bicycle roof.
//! Distances estimated in metres from each door, +u right and -v out.

use super::*;

// stations/houses.rs lays the existing square this far above the terrain.
const COURT_RISE: f64 = 0.09;

// Only the straight part between the aisle turns. The two rows share a back
// edge. The open ends (+Z) point to opposite aisles, never at another bay.
fn bays(s: &Site<'_>, start: f64, back: f64, count: i32) {
    for i in 0..count {
        let u = start + (f64::from(i) + 0.5) * 2.5;
        s.put(u, back - 2.5, PI, Mobility::ParkingBay);
        s.put(u, back + 2.5, 0., Mobility::ParkingBay);
    }
}

pub(super) fn place(s: &Site<'_>) {
    match (s.station, s.exit) {
        ("곡산", "") => {
            // Exit 1, #34287 and #31314. Square cuts among grey slabs in
            // front of the three existing flagpoles, inside the bollard line.
            for u in [-5.8, -11.8, -17.8] {
                s.raised(u, -10.9, 0., COURT_RISE, Ground::TreePit);
            }
            // #42266, #42271. Inside the service loop (way 998696932).
            bays(s, 30.8, -0.2, 5);
        }
        ("곡산", "2") => {
            // #52884. Leave 2 m between the runs along the approach and
            // retain the rack, planted edge and conifer in sites_outer.
            for u in [-2.5, 2.5] {
                for v in [-1.9, -4.9] {
                    s.put(u, v, 0., Ground::Band);
                }
            }
            // Continue the existing 6 m bed on its far side. Keep both the
            // stakes and crown outside the conifer and the striped paving.
            s.put(-14.4, -2.2, 0., Ground::TreeGuard);
        }
        ("문산", "") => {
            // #19021 (2014). Dark arched rank facing the road beyond the
            // ramp. The bicycle roof behind it is already in forecourts.
            s.raised(-18.5, -6.9, PI, COURT_RISE, Mobility::TaxiArch);
            // Paju completion photos, p. 50. Keep the transverse aisle
            // (1456854110) between the one-way aisles 1456852636 and 37 open.
            bays(s, 70., 3.24, 3);
        }
        ("춘천", "") => {
            // #24141, exit 1. The gable is 7 m left of the settled centre.
            // Two scooters stand along the glazing past the escalator. The
            // kerb stones, paving and taxi rank belong to placing/chuncheon.
            for u in [-13.6, -15.] {
                s.raised(u, -1.4, FRAC_PI_2, COURT_RISE, Mobility::Kickboard);
            }
        }
        _ => {}
    }
}
