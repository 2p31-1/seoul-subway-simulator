//! Stations with exits to a pit, and Gangbyeon, whose lanes or shop fronts are
//! seen in three photographs or more. The amounts are estimates from them, not
//! counts. Bins are hardly ever seen, so most follow Daerim. Where no post is
//! seen, they follow Eungbong.
use super::{Site, site_of};

/// Cables, refuse, bins and posts, as in `sites`.
pub(super) const STREETS: &[Site] = &[
    // The only one in the open. Stalls along the pavement, no lane, posts on
    // the square.
    site_of("강변", 0.1, 0.2, 0.1, 1.),
    // Line 1. Tangled lines and stalls.
    site_of("동묘앞", 1.3, 0.8, 0.1, 0.4),
    // Low shops in a lane, a heap of bags at the kerb.
    site_of("제기동", 0.7, 0.7, 0.1, 0.3),
    // Shutters and cartons, poles only far away.
    site_of("신설동", 0.7, 0.6, 0.1, 0.3),
    // Line 2. Handcarts by a pole, bags at a scrap yard.
    site_of("충정로", 0.8, 0.7, 0.1, 0.4),
    // Many lines over the lanes.
    site_of("신림", 1.1, 0.6, 0.1, 0.4),
    // Lane with two poles, shops on a slope.
    site_of("상왕십리", 1., 0.6, 0.1, 0.3),
    // Market lanes, posts at the main street.
    site_of("신당", 0.8, 0.8, 0.1, 0.7),
    // Shop fronts and a village on the hill, no pole seen close.
    site_of("홍제", 0.8, 0.6, 0.1, 0.3),
    // Scrap and cartons in the lanes.
    site_of("신용산", 0.8, 0.8, 0.1, 0.4),
    // Line 5. Streets full of lines on a slope, no bags seen.
    site_of("신정", 1.1, 0.4, 0.1, 0.4),
    // Streets of shops without poles, posts at the crossings.
    site_of("오목교", 0.4, 0.5, 0.1, 0.8),
    // Market lanes with loaded poles and stacks of cartons.
    site_of("영등포시장", 1.1, 0.7, 0.1, 0.5),
    // Narrow lanes, one with steps.
    site_of("마장", 0.9, 0.6, 0.1, 0.3),
    // Poles with bills in a street of shops.
    site_of("아차산", 1.2, 0.7, 0.1, 0.4),
    // Loaded lane, posts in a row at the exit.
    site_of("천호", 1., 0.6, 0.1, 1.),
    // Lines 2 and 6. Clean lanes with striped sleeves on the poles.
    site_of("합정", 0.9, 0.4, 0.1, 0.3),
    // Poles on both sides, bags under one.
    site_of("영등포구청", 1.2, 0.7, 0.1, 0.3),
    // Line 6. Street of shops, a lane with steps.
    site_of("고려대", 1., 0.6, 0.1, 0.3),
    // Shops and gates, three bins by a wall.
    site_of("월곡", 0.9, 0.6, 0.2, 0.3),
    // Loaded pole at a grocer's with many crates.
    site_of("상월곡", 1.1, 0.6, 0.1, 0.3),
    // Line 7. Market and corner shops, bags and cartons.
    site_of("장승배기", 1., 0.9, 0.1, 0.3),
    // Mostly the main street, striped sleeves, little refuse.
    site_of("신풍", 0.9, 0.4, 0.1, 0.3),
    // Boards and bags in front of shops.
    site_of("남구로", 1.2, 0.8, 0.1, 0.4),
    // Line 8. Shops with lines above, three photographs only.
    site_of("송파", 0.6, 0.3, 0.1, 0.4),
    // Ui line. Loads under covers in a side lane, lines along the street.
    site_of("삼양사거리", 1., 0.6, 0.1, 0.3),
];
