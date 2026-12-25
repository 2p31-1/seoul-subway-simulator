//! The distance posts of the national railway. The boards of `wayside_boards.rs`
//! follow a figure of a textbook for metros. Beside these lines the plate is
//! low, on a thin post outside of the masts, and there is one on either side:
//! Bubal, Yeoju, Mangu, Daegok and Hoegi, and the film y1SC3C0GhiI from Pangyo
//! to Yeoju (468, 834, 1122, 1134, 1254, 1467 and 2235 s).
use super::track::{BEHIND, LINE, SLOPE, coil_in, free};
use super::*;
use crate::course::Course;
use crate::material::Mat;
use crate::scene::other_lines::line_beside;
use crate::scene::rail_ground::{ground_beside, rail_decks};
use crate::scene::rail_signals::places::{korail, rails};
use crate::scene::verge::{barriers, scrub};
use crate::scene::way::outer_axis;

/// Middle of the plate above the rail, 0.6 to 0.75 m by the frames of the film.
pub(crate) const LOW_PLATE: f64 = 0.65;
/// From the outermost track to the post. The film gives 3.3 to 4.0 m. This is
/// the line of the boxes behind the trough, inside of the fence.
const OUT: f64 = LINE + BEHIND;
/// The post goes this far into the ground, which some banks have lower.
const DEEP: f64 = 0.5;

/// Whether the distance posts of a line have the low plate.
pub(crate) fn low_plates(c: &Course) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    !crate::material::WEB_LOOK && korail(c)
}

/// Places of the posts at `d` on the banks to the left and to the right. A side
/// without a free bank has none, and on the left the caller finds another place.
pub(crate) fn distance_places(b: &Batch, d: f64) -> Vec<f64> {
    if low_plates(&b.course) { places(b, d) } else { vec![] }
}
fn places(b: &Batch, d: f64) -> Vec<f64> {
    [-1., 1.].into_iter().filter(|side| banked(b, d, *side)).map(|side| outer_axis(&b.course, d, side) + side * OUT).collect()
}
fn banked(b: &Batch, d: f64, side: f64) -> bool {
    /// The pipe rail of `track.rs` before a bridge ends 15 m from it.
    const BRIDGE: f64 = 16.;
    /// From any track centre, as for the trough.
    const ROOM: f64 = 2.68;
    let c = &*b.course;
    let outer = |d: f64| outer_axis(c, d, side);
    free(b, d, side, &outer, OUT, SLOPE)
        && !rail_decks(c).iter().any(|s| d > s.a - BRIDGE && d < s.z + BRIDGE)
        && !barriers(c, d - 3., d + 3.).iter().any(|r| r.side == 0. || r.side == side)
        && !line_beside(c, d, outer(d) + side * LINE)
        && !scrub(c, d, side)
        && !coil_in(c, d - 3., d + 3.)
        && !rails(c, d).into_iter().any(|axis| js::abs(axis - outer(d) - side * OUT) < ROOM)
}

/// A plate of `size` with the picture `sign` on its post at `x`.
pub(crate) fn distance_post(b: &Batch, sign: Mat, d: f64, x: f64, [w, h]: [f64; 2]) {
    const POST: f64 = 0.024;
    let foot = ground_beside(&b.course, d, x, POST).unwrap_or(SLOPE) - DEEP;
    let top = LOW_PLATE + h / 2.;
    b.pole(Mat::STEEL, d, x, (foot + top) / 2., POST, top - foot, 0xacafb2);
    b.box_(Mat::BASE, d - 0.030, x, LOW_PLATE, w + 0.01, h + 0.01, 0.010, 0x666d72);
    b.face(sign, d - 0.037, x, LOW_PLATE, w, h, 0., 0xffffff, 0.);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::wayside_boards::kilopost;
    use crate::scene::wayside_plan::{MarkerKind, WaysidePlan, WaysideSite};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// On the banks the posts keep clear of every train, and their low
    /// plates are on posts that reach the ground. Other railways have none.
    /// The places are asked directly, for tests keep the look of the web.
    #[test]
    fn posts_stand_on_the_banks_outside_of_the_masts() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, there) in [("Kh", true), ("Kc", true), ("Kf", true), ("K1", true), ("K2", false)] {
            let (plan, tracks) = departure(&data, line, 0, 1., None, None);
            let c = Arc::new(Course::new(&plan.line, 1., &tracks));
            let kit = Surfaces::open();
            assert_eq!(korail(&c), there, "{line}");
            assert_eq!(low_plates(&c), there && !crate::material::WEB_LOOK, "{line}");
            if !there {
                continue;
            }
            let (mut posts, mut both) = (0, 0);
            for site in &WaysidePlan::of(&c).sites {
                let WaysideSite::Marker(m) = site else { continue };
                if !matches!(m.kind, MarkerKind::Metres { .. }) {
                    continue;
                }
                let d = m.post.unwrap_or(m.d);
                let b = Batch::new(&c, &kit, "");
                let places = places(&b, d);
                posts += places.len();
                both += usize::from(places.len() == 2);
                for x in places {
                    let gap = rails(&c, d).into_iter().map(|axis| (axis - x).abs()).fold(f64::INFINITY, f64::min);
                    assert!(gap > 2.35 + 0.11, "{line} {d}: {gap}");
                    assert!(!c.tunnel(d), "{line} {d}");
                    let b = Batch::new(&c, &kit, "");
                    kilopost(&b, m, x);
                    let heights: Vec<[f64; 2]> = b
                        .finish()
                        .draws
                        .iter()
                        .flat_map(|r| &r.instances)
                        .map(|i| {
                            let (y, half) = (f64::from(i.columns[3][1]) - c.frame(d).y, f64::from(i.columns[1][1]).abs() / 2.);
                            [y - half, y + half]
                        })
                        .collect();
                    let low = heights.iter().map(|h| h[0]).fold(f64::INFINITY, f64::min);
                    let high = heights.iter().map(|h| h[1]).fold(f64::NEG_INFINITY, f64::max);
                    assert!(high < 1.35 && low < SLOPE, "{line} {d}: {low} {high}");
                }
            }
            println!("{line}: {posts} posts, {both} pairs");
            assert!(posts > 0 && both > 0, "{line}");
        }
    }
}
