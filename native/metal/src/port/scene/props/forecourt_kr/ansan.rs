//! Additions beside the exits at Dalmi, Seonbu and Choji. Photographs give
//! the side and type of fitting. Offsets in metres are estimates. Local +u
//! is right when walking out, and the centre of the entrance is (0, 0).
use super::*;

pub(super) fn place(s: &Site<'_>) {
    let edge = s.width * 0.5;
    let front = -s.length * 0.5;
    match (s.station, s.exit) {
        ("달미", "1") => {
            // 29448, 34278. The dome in exit_shape reaches 7.85 m either
            // side of the escalator. A red walk separates it from the racks.
            for d in [2.65, 6.45] {
                s.put(-11.7, front + d, FRAC_PI_2, Mobility::BikeRoof);
            }
            for d in [1.5, 4.5, 7.5] {
                s.put(-9.25, front + d, 0., Ground::Brick);
            }
            s.put(-5.55, front - 1.80, 0., Amenity::Lid);
            s.put(-13.9, front - 1.10, 0., Ground::TreeGuard);
            // Low shrubs follow the foot of the bank behind the bicycles.
            for (u, v) in [(-14.5, 0.3), (-13.7, 3.4)] {
                s.put(u, v, 104_f64.to_radians(), Ground::Hedge);
            }
        }
        ("선부", "1") => {
            // 19343. Lawn beyond the glass balustrade, not in the open
            // approach to the stairs. The rack's exact side is unknown.
            s.put(-edge - 3.85, 5.8, FRAC_PI_2, Ground::Kerb);
            s.put(-edge - 5.35, 5.8, 0., Ground::TreeGuard);
        }
        ("선부", "3") => {
            // 27270. The two roof bays at (+6.9,-2.15) already belong to
            // sites_metro_c. Only the planting behind the row is missing.
            for u in [4.9, 8.] {
                s.put(u, 0.45, PI, Ground::Bed);
            }
            s.put(6.15, 3.15, 0., Ground::TreeGuard);
        }
        ("선부", "4") => {
            // 42737, 29443, 36728. The covered racks run beside the glass
            // roof. A separate pergola looks across the square towards them.
            for d in [2.65, 6.45] {
                s.put(-9., front + d, FRAC_PI_2, Mobility::BikeRoof);
            }
            s.put(-14.6, 1.4, FRAC_PI_2, Amenity::Pergola);
            s.put(13.5, 2., 0., Ground::TreeGuard);
            // Two contrasting bands on the existing court. OSM way
            // 1583864107 has centre (+20.4,-7.7) and radius about 15.4 m.
            let yaw = -62_f64.to_radians();
            s.put(
                20.4 + 15.4 * yaw.sin(),
                -7.7 + 15.4 * yaw.cos(),
                yaw,
                Ground::Arcs,
            );
        }
        ("선부", "5") => {
            // 27271. Empty bays on the right, trees on the opposite lawn.
            for u in [4.9, 8.7] {
                s.put(u, 2.05, PI, Mobility::BikeEmpty);
            }
            for v in [1.45, 4.55] {
                s.put(-edge - 3.85, v, FRAC_PI_2, Ground::Kerb);
                s.put(-edge - 5.35, v, 0., Ground::TreeGuard);
            }
        }
        ("초지", "1") => {
            // 18719. The forked lamp and shrubs on the left. The loose
            // bicycles in front are not evidence of a fixed rack.
            for u in [-5.95, -9.05] {
                s.put(u, front, PI, Ground::Bed);
            }
            s.put(-7.5, front - 1.15, 0., Amenity::TwinLamp);
        }
        ("초지", "2") => {
            // 44671. A red strip beside the stairs. Omit the temporary wall.
            for d in [1.5, 4.5] {
                s.put(-edge - 3.8, front + d, 0., Ground::Brick);
            }
        }
        ("초지", "3") => {
            // 6759, 6760, 44668. The road is on +u. Keep the railing
            // behind the transverse tactile path and short of the kerb.
            for v in [-4.9, -1.8, 1.3] {
                s.put(10.7, v, -FRAC_PI_2, Amenity::Fence);
            }
        }
        // No roadside furniture at Choji 4. The direction of the mapped
        // entrance disagrees with 18991 and 44662. sites_viaduct_b already
        // supplies the shared bicycles. Revisit after correcting the bearing.
        ("초지", "5") => {
            // 6184, 44672. Staked trees along the walk on the right,
            // a narrow green edge along the far side of the enclosure.
            for v in [-4., 0., 4.] {
                s.put(edge + 3.1, v, 0., Ground::TreeGuard);
            }
            for v in [1.15, 4.25] {
                s.put(-edge - 2.9, v, FRAC_PI_2, Ground::Hedge);
            }
        }
        _ => {}
    }
}
