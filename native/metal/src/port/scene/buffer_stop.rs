//! `src/scene/buffer-stop.ts`.
use crate::course::Course;
use crate::js;
use crate::seoul::map::l1::bay_end;

// Distances from each stop_position to the end of its own running road,
// projected from OSM. The figures describe the simplified game alignment.
// A scheduled short turn or the end of timetable data is not a track end.
pub fn buffer_stop(c: &Course) -> Option<f64> {
    let last = c.stations.last()?;
    let reach = match (c.line.code.as_str(), c.dir, last.stop.code.as_str()) {
        ("K1", 1., "161") => 118.2,  // Track 1 after centring the formation, node 2394400586
        ("K9", -1., "901") => 103.1, // Gaehwa, way 551414364 to node 2351052961
        ("Kd", 1., "K272") => 121.1, // Incheon underground, way 846867974 to 5910775270
        ("Kk", -1., "Y110") => 13.2, // Giheung, way 1026259145 to 5892827672
        ("KjD", 1., "임시") => 22.3, // U Line temporary platform, ways 1026054237/43 to 6385356935
        _ => return None,
    };
    let overrun = reach - c.half_train;
    (overrun > 0. && overrun < js::min(120., c.half_train + 20.)).then_some(last.d + overrun)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BufferSite {
    pub face: f64,
    pub dir: f64,
}
// The buffers behind a departing train at Gaehwa are scenery only.
// The return alignment starts at the other platform (OSM 1162781117).
pub fn buffer_site(c: &Course) -> Option<BufferSite> {
    if let Some(hit) = buffer_stop(c) {
        return Some(BufferSite { face: hit + c.half_train, dir: 1. });
    }
    if let Some([face, dir]) = bay_end(c) {
        return Some(BufferSite { face, dir });
    }
    let first = c.stations.first();
    if c.line.code == "K9" && c.dir == 1. {
        if let Some(first) = first.filter(|s| s.stop.code == "901") {
            return Some(BufferSite { face: first.d - 105., dir: -1. });
        }
    }
    None
}
