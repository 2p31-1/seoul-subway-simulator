//! `src/scene/open-bank.ts`.
use crate::course::{Course, Platform};
use crate::geom::Color;
use crate::js;
use crate::lines::smoothstep;

/// Metro lines whose track beyond the city runs on a ballasted bank with
/// open grass shoulders. A concrete parapet belongs to their bridges only.
/// Cab view yHWBW80aEOk 96–111 s, 198–243 s, 453–486 s and 588–621 s,
/// and w82nya1_t0c 9–39 s and 84–141 s. Other parts of Line 4 are not listed
/// because no cab view of them has been compared yet.
///
/// True between two stations of the listed section, in both directions.
pub fn open_bank_at(c: &Course, d: f64) -> bool {
    let range = match &*c.line.code {
        "K3" => 313. ..=319.,
        "K4" => 447. ..=448.,
        _ => return false,
    };
    let at = c.before(d);
    let next = c.stations.get(at.index + 1).unwrap_or(at);
    [at, next].iter().all(|s| s.stop.code.parse().is_ok_and(|n: f64| range.contains(&n)))
}
/// Banks with no other line on them where the two roads part all the same, over
/// one bed of ballast: before Sangnoksu, and from Omokcheon to Sari, where the
/// cab view 9Ea7jFvnkZQ shows it level from road to road at 18-36 s and 45-66 s.
pub fn parting_at(c: &Course, d: f64) -> bool {
    let at = c.before(d);
    let next = c.stations.get(at.index + 1).unwrap_or(at);
    let suin = |s: &Platform| matches!(s.stop.code.as_bytes(), [b'K', b'2', b'4', b'7'..=b'9'] | [b'K', b'2', b'5', b'0']);
    c.line.code == "K4" || c.line.code == "Kd" && suin(at) && suin(next)
}
/// Stations and the part of the way between them, from the lower number.
const OPEN: [(f64, f64, f64, f64); 4] = [(313., 314., 0., 1.), (314., 315., 0., 1.), (315., 316., 0.66, 1.), (316., 317., 0.1, 1.)];
/// No lineside fence stands on the bank out of the cutting past Baekseok, across
/// the fields between Daegok and Hwajeong, on the grass before Wondang and up
/// to the hill beyond it. Cab view yHWBW80aEOk 96–111 s, 207 s, 234 s,
/// 483–501 s and 600–615 s.
pub fn unfenced_at(c: &Course, d: f64) -> bool {
    match &*c.line.code {
        // w82nya1_t0c 12-15 s, 87-93 s, 108 s and 141-144 s: grass and creepers only.
        "K4" => return open_bank_at(c, d),
        "K3" => {}
        _ => return false,
    }
    let at = c.before(d);
    let next = c.stations.get(at.index + 1).unwrap_or(at);
    let number = |code: &str| code.parse().unwrap_or(f64::NAN);
    let (p, q) = (number(&at.stop.code), number(&next.stop.code));
    let t = (d - at.d) / js::max(1., next.d - at.d);
    let (low, high) = (js::min(p, q), js::max(p, q));
    let u = if p < q { t } else { 1. - t };
    OPEN.iter().any(|&(from, to, start, end)| low == from && high == to && u >= start && u <= end)
}
/// Retaining wall and coping of a cutting on such a section. The concrete
/// texture is dark brown. A linear tint above 1 brings the walls to the pale
/// beige of the video, which an sRGB hex colour cannot reach.
pub const CUTTING_WALL: Color = Color { r: 1.5, g: 1.4, b: 1.2 };
pub const CUTTING_CAP: Color = Color { r: 1.02, g: 0.96, b: 0.84 };
pub const CUTTING_RECESS: Color = Color { r: 0.62, g: 0.58, b: 0.5 };
/// The low end of the cutting between Baekseok and Daegok has a ribbed parapet
/// on both sides. Cab view yHWBW80aEOk, the frame before the green road bridge.
/// It starts where the wall top is below this height above the rail.
pub const RIB_TOP: f64 = 2.8;
pub fn ribbed_at(c: &Course, d: f64) -> bool {
    if c.line.code != "K3" {
        return false;
    }
    let at = c.before(d);
    let next = c.stations.get(at.index + 1).unwrap_or(at);
    matches!((&*at.stop.code, &*next.stop.code), ("313", "314") | ("314", "313"))
}

/// The roads north of Gyeyang and beside its platforms lie among grass, without
/// a parapet: a photograph from the platform end towards Ara, linked from
/// docs/seoul-elevated-platforms.md. Metres are along the line from Gyeyang
/// towards Songdo. The mouth of the tunnel ends it on one side. How far it goes
/// on towards Gyulhyeon is an estimate.
pub fn grass_edge_at(c: &Course, d: f64) -> bool {
    let at = past_gyeyang(c, d);
    at > -640. && at < 130.
}
/// Width of the level grass between the ballast and the slope there.
pub fn grass_edge(c: &Course, d: f64) -> f64 {
    let at = past_gyeyang(c, d);
    3.2 * smoothstep(-640., -610., at) * (1. - smoothstep(100., 130., at))
}
fn past_gyeyang(c: &Course, d: f64) -> f64 {
    if c.line.code != "Ka" {
        return f64::INFINITY;
    }
    let st = c.nearest(d);
    if st.stop.code == "I110" { (d - st.d) * c.dir } else { f64::INFINITY }
}
