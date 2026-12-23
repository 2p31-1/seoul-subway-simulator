//! `src/scene/arex-road.ts`.
use super::road_network::Road;
use crate::course::Course;

// Jangje-ro (OSM 309944035, layer 2) crosses over the airport railway and the
// expressway beside it, about 250 m on the Seoul side of Gyeyang: photos of
// trains leaving the crossover show its deck above the overhead line. The
// railway itself stands on an embankment there, so the bridge rows beside the
// tracks have to be lifted over them.
pub fn gyeyang_overpass(c: &Course, r: &Road) -> bool {
    if !c.line.code.starts_with("Ke") || !r.bridge || r.width != 20. {
        return false;
    }
    let (x, z) = ((r.x + r.u) * 0.5, (r.z + r.v) * 0.5);
    x > -21165. && x < -21055. && z > -790. && z < -510.
}
