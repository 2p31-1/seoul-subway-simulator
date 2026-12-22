//! `src/scene/open-bank.ts`.
use crate::course::Course;
use crate::geom::Color;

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
/// Retaining wall and coping of a cutting on such a section. The concrete
/// texture is dark brown. A linear tint above 1 brings the walls to the pale
/// beige of the video, which an sRGB hex colour cannot reach.
pub const CUTTING_WALL: Color = Color { r: 1.5, g: 1.4, b: 1.2 };
pub const CUTTING_CAP: Color = Color { r: 1.02, g: 0.96, b: 0.84 };
