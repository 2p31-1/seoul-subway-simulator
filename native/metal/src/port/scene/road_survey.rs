//! `src/scene/road-survey.ts`.
//!
//! Local checks against MOLIT's 2026-12-01 MOCT_LINK (EPSG:5186, LANES is
//! directional) https://its.go.kr/nodelink/nodelinkRef, release DF_223.
//! OSM has separate one-way carriageways here, often with no lane count.
//! The old extractor assigned the full road width to EACH carriageway.
//!
//! Retain the OSM bends and crossings. The table gives approximate lateral
//! corrections (metres south, by x) to undo the excessive median separation
//! from roads.py divide(). Interpolating the same shared nodes avoids cracks
//! at tile boundaries. Width uses the simulator's 3.25 m pitch, not a
//! surveyed curb width. Chain salts are local selectors, not OSM way IDs.
use super::road_grade::{Row, RowData};
use crate::js;

struct Check {
    road: &'static str,
    z: [f64; 2],
    lanes: f64,
    original: f64,
    east: bool,
    offsets: &'static [(f64, f64)],
    median: bool,
}
fn check(salt: f64) -> Option<Check> {
    let (road, z, lanes, original, east, offsets, median): (_, _, _, _, _, &'static [(f64, f64)], _) = match salt as i64 {
        // Achasan-ro, Ttukseom to Seongsu: links 10300091xx/92xx,
        // 10300075xx/76xx and 10300067xx/68xx. Stop before the Konkuk flare.
        6461 => (
            "아차산로", [1970., 2660.], 3., 4., true,
            &[(5870.5, 0.), (5990., -2.), (6200., -1.7), (6420., 0.), (6790., -0.7), (7150., -1.5), (7450., -1.2), (7606., 0.)],
            false,
        ),
        4552 => (
            "아차산로", [1970., 2660.], 3., 4., false,
            &[(5870.4, 0.), (6200., 0.5), (6420., 2.1), (6790., 1.6), (7150., 0.8), (7450., 1.1), (7598., 0.)],
            false,
        ),
        // Noryangjin-ro, links 11900057xx–60xx, 63xx/64xx, 51xx/52xx.
        // Seoul's central bus corridor: https://mediahub.seoul.go.kr/archives/162243
        2220 => (
            "노량진로", [5780., 5940.], 3., 5., true,
            &[(-4607.8, -1.3), (-4200., -1.8), (-3800., -2.1), (-3410., -3.1), (-2750., -2.9), (-2310., -2.), (-2158., 0.)],
            true,
        ),
        8025 => (
            "노량진로", [5780., 5940.], 3., 5., false,
            &[(-4076.9, 1.9), (-3820., 2.5), (-3410., 1.5), (-2750., 1.6), (-2310., 2.6), (-2161., 0.)],
            true,
        ),
        6303 => ("노량진로", [5780., 5940.], 3., 3., false, &[(-4643., 0.), (-4077., 0.)], true),
        2613 => ("노량진로", [5780., 5940.], 3., 3., true, &[(-4644., 0.), (-4608., 0.)], true),
        // Nodeul-ro past the fish market. Use the main links 11900067xx/68xx
        // and 11900073xx/74xx, not the ramps to the market and the riverbank.
        2207 => (
            "노들로", [5440., 5730.], 2., 5., true,
            &[(-4275.5, -4.1), (-4110., -2.5), (-3820., -0.8), (-3250., -0.5), (-2730., -1.), (-2199.9, 0.)],
            false,
        ),
        3585 => (
            "노들로", [5440., 5730.], 2., 5., false,
            &[(-4276.4, 4.1), (-4110., 3.5), (-3820., 5.7), (-3250., 6.), (-2730., 4.5), (-2166.1, 0.)],
            false,
        ),
        _ => return None,
    };
    Some(Check { road, z, lanes, original, east, offsets, median })
}
fn shift(check: &Check, x: f64) -> f64 {
    let points = check.offsets;
    for i in 1..points.len() {
        let ((a, start), (b, end)) = (points[i - 1], points[i]);
        if x <= b {
            return start + (end - start) * js::max(0., (x - a) / (b - a));
        }
    }
    points[points.len() - 1].1
}
/// The corrected row, or nothing when the original stands.
fn survey(row: &Row) -> Option<Row> {
    let [x, z, u, v, width, bridge, forward, back, freeway, salt] = row.head();
    // Manyang-ro 14ga-gil merges obliquely into Manyang-ro. Project the
    // outer sidewalk corner too (7 m carriageway + 1.64 m paving, 10 cm lip).
    // Both incoming ways share one crossing node. Give the zebra to the
    // through road alone. Slide its intermediate point south on the straight
    // by 2 m so the signal (2.54 m beyond the zebra) also clears the branch.
    let local = width == 7. && !js::truthy(bridge) && !js::truthy(freeway) && forward == 1. && back == 1.;
    if local && salt == 3826. && x == -2983. && u == x && z == 5852. && v == 5831. {
        let mut out = row.slice();
        out.n[3] += 2.;
        return Some(Row::from(out));
    }
    if local && u == -2983. && v == 5820. && (salt == 2315. && x == -2971. && z == 5827. || salt == 3826. && x == -2983. && z == 5831.) {
        let setback = js::ceil(10. * (3.5 * js::hypot(&[12., 7.]) + 5.24 * 7.) / 12.);
        let centre = if salt == 2315. { 0. } else { 29. };
        if row.at(17) >= setback && row.at(18) == centre {
            return None;
        }
        let mut out = row.slice();
        if out.n.len() < 19 {
            out.n.resize(19, f64::NAN);
        }
        if js::truthy(centre) {
            out.n[1] += 2.;
            out.n[10] -= 20.;
        }
        out.n[17] = js::max(row.or(17, 0.), setback);
        out.n[11] = if js::truthy(centre) { 2. } else { 0. };
        out.n[18] = centre;
        return Some(Row::from(out));
    }
    let check = check(salt)?;
    if js::truthy(bridge)
        || js::truthy(back)
        || js::truthy(freeway)
        || row.at(21) == 2.
        || forward != check.original
        || (u > x) != check.east
        || (!row.name.is_empty() && row.name != check.road)
    {
        return None;
    }
    if js::min(x, u) < check.offsets[0].0
        || js::max(x, u) > check.offsets[check.offsets.len() - 1].0
        || js::min(z, v) < check.z[0]
        || js::max(z, v) > check.z[1]
    {
        return None;
    }
    let mut out: RowData = row.slice();
    out.n[1] = z + shift(&check, x);
    out.n[3] = v + shift(&check, u);
    out.n[4] = check.lanes * 3.25 + 0.62;
    out.n[6] = check.lanes;
    if js::truthy(row.at(18)) {
        let delta = js::hypot(&[u - x, out.n[3] - out.n[1]]) - js::hypot(&[u - x, v - z]);
        out.n[18] = js::max(0., out.n[18] + js::round(delta * 10.));
    }
    if check.median {
        if out.n.len() < 22 {
            out.n.resize(22, f64::NAN);
        }
        out.n[21] = 2.;
    }
    Some(Row::from(out))
}
/// Nothing when no row changes: the web returns the same array then.
pub fn survey_roads(rows: &[Row]) -> Option<Vec<Row>> {
    let mut updated: Option<Vec<Row>> = None;
    for (i, row) in rows.iter().enumerate() {
        if let Some(fixed) = survey(row) {
            updated.get_or_insert_with(|| rows.to_vec())[i] = fixed;
        }
    }
    updated
}
