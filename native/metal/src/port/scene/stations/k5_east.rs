//! Line 5 from Jongno 3-ga to Majang: what its boards say, which halls hang
//! white beams and which dark ones, two kinds of seats, and what sets the halls
//! apart. The tools are those of k5_survey.rs and k5_west.rs.
//! What the parts are is read off the photographs named at each of them. Sizes
//! and where they stand are estimates.
use super::k5_survey::{BANGHWA, Board, GANGDONG, GIMPO, HANAM, MACHEON};
use super::k5_west::{GUNJA, beside_columns, octagon};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;

const DDP: (&str, &str) = ("동대문역사문화공원", "Dongdaemun History & Culture Park");
const CHEONHO: (&str, &str) = ("천호", "Cheonho");

/// `east` is the way to Hanam and Macheon: 4771 (Euljiro 4-ga), 4761
/// (Wangsimni) and 4743 (Majang). No board towards Banghwa could be read, they
/// are taken to match. Haengdang is in k5_west.rs. Jongno 3-ga (41380, 41381),
/// Cheonggu (41221, 41223) and Singeumho (4510) have dark ones.
pub(super) fn board_of(id: &str, east: bool) -> Option<Board> {
    let names: &[(&str, &str)] = match (id, east) {
        ("535", true) => &[DDP, HANAM, MACHEON],
        ("540", true) => &[GUNJA, CHEONHO, GANGDONG, HANAM, MACHEON],
        ("541", true) => &[GUNJA, CHEONHO, HANAM, MACHEON],
        ("535" | "540" | "541", false) => &[GIMPO, BANGHWA],
        _ => return super::k5_river::board_of(id, east),
    };
    Some(Board { names, disc: id != "540", number: None })
}
/// Halls with white beams over the gates: 32833 (Euljiro 4-ga), 29710, 31659
/// and 34932 (Haengdang), 30491 and 35374 (Wangsimni), 30424, 35332 and 39880
/// (Majang).
pub(super) fn white_beam(id: &str) -> bool {
    matches!(id, "535" | "539" | "540" | "541") || super::k5_river::white_beam(id)
}
/// Halls with charcoal ones: 41379 and 41386 (Jongno 3-ga), 26692, 28368 from
/// 2025 and 30539 (Dongdaemun History & Culture Park), 41218 and 41221
/// (Cheonggu), 26803 and 31663 (Singeumho).
pub(super) fn dark_beam(id: &str) -> bool {
    matches!(id, "534" | "536" | "537" | "538") || super::k5_river::dark_beam(id)
}

/// Seats of the platforms that are not of wood. `at` is the place along the
/// track, the place across it and the floor.
pub fn bench(b: &Batch, (route, id): (&str, &str), at: [f64; 3]) -> bool {
    if WEB_LOOK || !route.starts_with("K5") {
        return false;
    }
    match id {
        "536" => stools(b, at),
        "538" => cubes(b, at),
        _ => return super::k5_macheon::bench(b, id, at),
    }
    true
}
/// Grey moulded stools in a row, open at the front (35394).
fn stools(b: &Batch, [d, x, f]: [f64; 3]) {
    const GREY: u32 = 0x9b9ea3;
    for i in js::range(0., 4.) {
        let at = d + (i - 1.5) * 0.52;
        b.box_(Mat::PAINT, at, x, f + 0.425, 0.4, 0.05, 0.46, GREY);
        for q in [-1., 1.] {
            // The seat bends down into the sides.
            b.box_r(Mat::PAINT, at, x + q * 0.205, f + 0.41, 0.06, 0.05, 0.46, GREY, 0., 0., -q * 0.8);
            b.box_(Mat::PAINT, at, x + q * 0.215, f + 0.2, 0.035, 0.4, 0.46, 0x8d9095);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1., 2.6, 0., WHITE, -js::PI / 2.);
}
/// Three cubes of polished black stone against the wall (29715, 34938). In 2018
/// steel benches stood there (28371).
pub(super) fn cubes(b: &Batch, [d, x, f]: [f64; 3]) {
    for i in js::range(0., 3.) {
        let at = d + (i - 1.) * 0.52;
        b.box_(Mat::STEEL, at, x, f + 0.2, 0.45, 0.4, 0.45, 0x1d1e20);
        b.box_(Mat::STEEL, at, x, f + 0.41, 0.4, 0.02, 0.4, 0x2a2b2e);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1., 2.1, 0., WHITE, -js::PI / 2.);
}

/// Called when the common hall stands, not where it has windows or doors.
pub(super) fn hall(b: &Batch, id: &str, upper: &Upper) {
    // 34933 (Haengdang), 35333 (Majang).
    if matches!(id, "539" | "541") {
        for [d, x] in beside_columns(upper, 1.1) {
            octagon(b, d, x, upper.hall.y);
        }
    }
    if id == "541" {
        violet(b, upper);
        model(b, upper);
    }
    super::k5_river::hall(b, id, upper);
}
/// Violet panels over a white foot on the wall outside the gates of Majang
/// (30424, 39878, 39879, 39880).
fn violet(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let (u, v) = (hall.gate + 1., hall.gate + 4.2);
    let mid = (u + v) / 2.;
    if !(upper.bare)(mid, (v - u) / 2., 1) {
        return;
    }
    let (x, y) = (hall.right - 0.03, hall.y);
    b.box_(Mat::PAINT, mid, x, y + 0.55, 0.06, 1.1, v - u, 0xe9ebec);
    b.box_(Mat::PAINT, mid, x, y + 1.66, 0.05, 1.1, v - u, 0x5b3a9c);
    for h in [1.11, 2.22] {
        b.box_(Mat::STEEL, mid, x, y + h, 0.08, 0.05, v - u, 0xa7abad);
    }
    for i in js::range(0., 4.) {
        b.box_(Mat::STEEL, u + (v - u) * i / 3., x, y + 1.66, 0.07, 1.1, 0.05, 0xa7abad);
    }
}
/// Model of the quarter under glass on a dark table at Majang (39881). It
/// stands past a column of the right row.
fn model(b: &Batch, upper: &Upper) {
    const LONG: f64 = 2.6;
    const WIDE: f64 = 1.3;
    let hall = upper.hall;
    let row = js::max_of(upper.posts.iter().map(|p| p[1]));
    let after = |p: &&[f64; 4]| js::abs(p[1] - row) < 0.05 && p[0] > hall.gate + 1. && p[0] + 4.2 < hall.z - 2.4;
    let Some(post) = upper.posts.iter().filter(after).min_by(|p, q| p[0].total_cmp(&q[0])) else { return };
    let (d, x, y) = (post[0] + 2.6, row, hall.y);
    let blocked = |p: &[f64; 4]| js::abs(p[0] - d) < LONG / 2. + p[2] + 0.1 && js::abs(p[1] - x) < WIDE / 2. + p[2] + 0.1;
    if x + WIDE / 2. > hall.right - 1.2 || upper.posts.iter().any(blocked) {
        return;
    }
    b.box_(Mat::PAINT, d, x, y + 0.28, WIDE - 0.16, 0.56, LONG - 0.16, 0xc3c5c4);
    for i in js::range(0., 7.) {
        b.box_(Mat::PAINT, d, x, y + 0.05 + i * 0.08, WIDE - 0.14, 0.015, LONG - 0.14, 0x8f9392);
    }
    b.box_(Mat::PAINT, d, x, y + 0.66, WIDE, 0.2, LONG, 0x25262a);
    let ground = y + 0.77;
    b.box_(Mat::BASE, d, x, ground, WIDE - 0.1, 0.02, LONG - 0.1, 0x59664f);
    // Blocks of houses between streets, a few of them towers.
    let rng = random(541.);
    for i in js::range(0., 14.) {
        for j in js::range(0., 7.) {
            let tall = if rng.next() < 0.15 { 0.1 + rng.next() * 0.05 } else { 0.02 + rng.next() * 0.035 };
            let shade = [0xb9bbb6, 0x9fa39f, 0xcfcfca, 0x8b7f74][(rng.next() * 4.) as usize % 4];
            let (at, across) = (d + (i - 6.5) * 0.172, x + (j - 3.) * 0.162);
            b.box_(Mat::BASE, at, across, ground + 0.01 + tall / 2., 0.1 + rng.next() * 0.03, tall, 0.11 + rng.next() * 0.03, shade);
        }
    }
    b.box_(Mat::GLASS, d, x, y + 0.96, WIDE - 0.04, 0.38, LONG - 0.04, 0xdfe9ea);
    b.face(Mat::SHADOW, d, x, y + 0.016, WIDE + 0.6, LONG + 0.6, 0., WHITE, -js::PI / 2.);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_name_the_ways_apart() {
        for id in ["535", "540", "541"] {
            assert_eq!(board_of(id, true).unwrap().names.last(), Some(&MACHEON), "{id}");
            assert_eq!(board_of(id, false).unwrap().names.last(), Some(&BANGHWA), "{id}");
        }
        assert_eq!(board_of("537", true), None);
    }
    #[test]
    fn every_hall_has_one_kind_of_beam() {
        for id in 534..=541 {
            let id = id.to_string();
            assert!(white_beam(&id) != dark_beam(&id), "{id}");
        }
    }
}
