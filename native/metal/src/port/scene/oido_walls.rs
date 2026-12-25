//! The two walls before Oido on lines fixed on the map, for a course that keeps rails of its
//! own: the cast wall below the hill, north of all four roads (26463, 28901), and the creeper
//! over a fence south of them (25681). Off the shared map a course knows its own two roads
//! only, and the map lays the outer ones of the other line beside them. The points are 5.6 m
//! beyond the road of Line 4 from Oido and 3.16 m beyond the one to Oido (`seoul.json`).
use super::wayside::cross_section;
use crate::course::Course;
use crate::material::WEB_LOOK;

const HILL: [[f64; 2]; 16] = [
    [-21269.7, 22956.5],
    [-21262.3, 22933.6],
    [-21254.1, 22910.2],
    [-21244.3, 22887.9],
    [-21234.4, 22865.7],
    [-21224.5, 22843.2],
    [-21214.6, 22820.9],
    [-21206.5, 22800.9],
    [-21197.9, 22778.5],
    [-21189.8, 22755.9],
    [-21181.7, 22733.3],
    [-21173.7, 22710.6],
    [-21165.8, 22688.0],
    [-21157.8, 22665.4],
    [-21149.8, 22642.7],
    [-21141.9, 22620.1],
];
const CREEPER: [[f64; 2]; 16] = [
    [-21282.8, 22951.9],
    [-21274.9, 22929.2],
    [-21267.2, 22906.8],
    [-21261.2, 22883.5],
    [-21255.1, 22860.3],
    [-21249.2, 22837.1],
    [-21243.5, 22813.8],
    [-21237.2, 22790.3],
    [-21229.4, 22767.6],
    [-21221.7, 22744.9],
    [-21213.9, 22722.2],
    [-21206.1, 22699.5],
    [-21198.3, 22676.8],
    [-21190.5, 22654.1],
    [-21182.7, 22631.4],
    [-21175.0, 22608.7],
];

/// Distance along the course and offset, in the order of the course.
struct Pins([Vec<[f64; 2]>; 2]);
fn pins(c: &Course) -> Pins {
    let own = !WEB_LOOK && !c.line.shared && matches!(&*c.line.code, "K4" | "Kd");
    let Some(st) = c.stations.iter().find(|s| own && s.stop.name == "오이도") else { return Pins([vec![], vec![]]) };
    Pins([HILL, CREEPER].map(|row| {
        let mut out: Vec<[f64; 2]> = row.iter().map(|[x, z]| cross_section(c, *x, *z, st.d).into()).collect();
        out.sort_by(|a, b| a[0].total_cmp(&b[0]));
        out
    }))
}
/// Where the foot of a barrier of this style stands at `d`, if it is one of the two.
pub(super) fn beyond_all(c: &Course, style: &str, d: f64) -> Option<f64> {
    let row = match style {
        "hillWall" => 0,
        "ivyBank" => 1,
        _ => return None,
    };
    let pins = &c.memo.peek(|| pins(c)).0[row];
    if d < pins.first()?[0] || d > pins.last()?[0] {
        return None;
    }
    let i = pins.partition_point(|p| p[0] < d).clamp(1, pins.len() - 1);
    let ([a, p], [z, q]) = (pins[i - 1], pins[i]);
    Some(p + (q - p) * (d - a) / (z - a))
}
