//! Arrival boards over the platforms of Korail, one for each track.
//!
//! The boards hang across the platform, where passengers walk towards them. An
//! island has two side by side: 41758 Sangbong, 27775 Yongsan, 28973 Wangsimni,
//! 24723 Deokso, 37987 Yangsu, 28784 Ilsan. A side platform has one, between
//! the columns and the doors: 655 Oksu, 26735 Ichon, 29618 Sangcheon. Numbers
//! are photographs in the ledger. The distances are estimates from the width of
//! the board, 1.34 m, and an eye 1.55 m above the floor.
use super::board_sizes::{hang_board, hold_board};
use super::geometry::Batch;
use super::lane_station::hosts_island;
use super::platform_access::{boarded, served};
use super::signs::{SignKey, Signs};
use super::split_side::same_side;
use super::stations::ansan_line::station_key;
use super::way::gap_at;
use crate::course::{Course, Platform};
use crate::js;

/// Between the columns in the middle and the middle of a board. The boards of
/// Kwangwoon University (29539) all but touch the columns.
const CLEAR: f64 = 0.95;
/// From the edge to the middle of a board, in the open.
const REACH: f64 = 2.1;
/// The same under the station buildings of Yongsan, Cheongnyangni and
/// Wangsimni (26716, 28973).
const COVERED: f64 = 1.3;

/// Middle of the board over one track, and the edge that it serves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f64,
    /// -1 for the left edge and 1 for the right.
    pub way: f64,
}

/// `fence` is the railed side of a platform with one track, or 0.
pub fn spots(left: f64, right: f64, fence: f64, reach: f64) -> impl Iterator<Item = Spot> {
    let (center, half) = ((left + right) / 2., (right - left) / 2.);
    let narrow = half < CLEAR + 0.75;
    [-1., 1.].into_iter().filter(move |&way| way != fence).map(move |way| {
        let off = if fence != 0. {
            js::max(0., half - reach)
        } else if narrow {
            half / 2.
        } else {
            js::max(CLEAR, half - reach)
        };
        Spot { x: center + way * off, way }
    })
}
pub fn board_reach(st: &Platform) -> f64 {
    if matches!(&*st.stop.code, "K110" | "135" | "K116" | "K210" | "K117") { COVERED } else { REACH }
}
/// Whether the name board of a side platform hangs over its middle. The others
/// have windows or a wall to carry it: 33411 Geumgok, 33204 Byeollae, 33642
/// Galmae, 3529 Choji and Cheonmasan. Seoul Station stands it by the fence.
pub fn board_in_middle(line: &str, code: &str) -> bool {
    let (line, code) = station_key(line, code);
    ["K1", "K4", "Kc", "Kf"].iter().any(|l| line.starts_with(l)) && !matches!(code, "P127" | "P124" | "P123" | "P129" | "452" | "P313")
}
/// Whether the edge is that of the reference course and not of the trains back.
/// Both edges of an island between a main and a refuge track serve one way.
pub fn near_edge(c: &Course, st: &Platform, edge: f64) -> bool {
    if hosts_island(c, st) {
        // The far face belongs to the trains of another line.
        return js::abs(edge) < st.edge + 0.5;
    }
    if same_side(c, st) {
        // At Chuncheon the road of platform 3 lies nearer to that of the trains away.
        return if st.side < 0. { edge < st.edge } else { edge < gap_at(c, st.d) };
    }
    js::abs(edge) <= js::abs(edge - gap_at(c, st.d))
}
fn screen(labels: &Signs, near: bool) -> SignKey {
    match labels.far_led {
        Some(led) if !near && !labels.both() => led,
        _ => labels.led_at(near),
    }
}

/// The boards of a platform at `d`. `soffit` gives the underside of the roof.
#[allow(clippy::too_many_arguments)]
pub fn hang_track_boards(
    b: &Batch, st: &Platform, labels: &Signs, d: f64, [left, right, fence]: [f64; 3], f: f64, soffit: &dyn Fn(f64) -> f64, lift: f64,
) {
    let near = |way: f64| near_edge(&b.course, st, if way < 0. { left } else { right });
    hang_boards_of(b, st, labels, d, [left, right, fence], f, soffit, lift, &near);
}
/// The same where other tracks lie between those of the player. `near` tells by
/// the edge whether its trains go the way of the reference course.
#[allow(clippy::too_many_arguments)]
pub fn hang_boards_of(
    b: &Batch, st: &Platform, labels: &Signs, d: f64, [left, right, fence]: [f64; 3], f: f64, soffit: &dyn Fn(f64) -> f64, lift: f64,
    near: &dyn Fn(f64) -> bool,
) {
    for Spot { x, way } in spots(left, right, fence, board_reach(st)) {
        hang_board(b, st, screen(labels, near(way)), d, x, f, soffit(x), lift);
    }
}
/// Whether the boards hang from arms on the columns: platforms 4 to 6 of Yongsan
/// (31866, 31868). Those of the Gyeongui-Jungang Line hang from the ceiling (31863).
pub fn boards_on_columns(st: &Platform) -> bool {
    st.stop.code == "135"
}
/// The boards of an island at the column `post`.
#[allow(clippy::too_many_arguments)]
pub fn hold_track_boards(
    b: &Batch, st: &Platform, labels: &Signs, d: f64, [left, right, fence]: [f64; 3], f: f64, roof: f64, lift: f64, post: f64,
) {
    for Spot { x, way } in spots(left, right, fence, board_reach(st)) {
        let near = near_edge(&b.course, st, if way < 0. { left } else { right });
        if js::abs(x - post) > 0.3 {
            hold_board(b, st, screen(labels, near), d, x, f, roof, lift, post);
        } else {
            hang_board(b, st, screen(labels, near), d, x, f, roof, lift);
        }
    }
}
/// Whether a platform has arrival boards. Those of Korail hang over the platform of
/// the trains back as well, on lines whose two directions have courses of their own.
pub fn has_boards(b: &Batch, st: &Platform, labels: &Signs, left: f64, right: f64) -> bool {
    if labels.both() || labels.korail {
        served(&b.course, st, left, right)
    } else {
        boarded(b, st, left, right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::board_sizes::board_size;

    fn all(left: f64, right: f64, fence: f64, reach: f64) -> Vec<Spot> {
        spots(left, right, fence, reach).collect()
    }

    #[test]
    fn every_track_has_a_board() {
        let island = all(1.7, 10.7, 0., REACH);
        assert_eq!(island.len(), 2);
        assert!(js::abs(island[0].x - 3.8) < 1e-9 && js::abs(island[1].x - 8.6) < 1e-9);
        // The railing is on the right, so the track is on the left.
        let side = all(1.7, 6.7, 1., REACH);
        assert_eq!(side.len(), 1);
        assert!(js::abs(side[0].x - 3.8) < 1e-9 && side[0].way == -1.);
        assert!(js::abs(all(-6.7, -1.7, -1., REACH)[0].x + 3.8) < 1e-9);
    }

    #[test]
    fn boards_keep_apart_and_over_the_platform() {
        let wide = board_size("Kc", "K120", true, true).width;
        for width in [3.4, 4., 5., 6.5, 9., 13.] {
            for reach in [REACH, COVERED] {
                let pair = all(1.7, 1.7 + width, 0., reach);
                assert!(pair[0].x - wide / 2. > 1.7, "{width}");
                assert!(pair[1].x - pair[0].x > wide, "{width}");
                assert!(pair[1].x + wide / 2. < 1.7 + width, "{width}");
            }
        }
    }
}
