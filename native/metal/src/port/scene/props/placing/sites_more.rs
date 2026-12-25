//! More stations in the open, on line 2 and between Oksu and Wangsimni. Only
//! those with a photograph or a film of a lane are listed. The amounts are
//! estimates from them, not counts.
use super::{Site, site_of};

/// Cables, refuse, bins and posts, as in `sites`.
pub(super) const MORE: &[Site] = &[
    // Line 2, east. Loaded poles, a collector's heap of cartons in a lane.
    site_of("뚝섬", 1.2, 1., 0.1, 0.4),
    // Workshops and coffee shops, little refuse in the lanes.
    site_of("성수", 1., 0.5, 0.1, 0.7),
    // Restaurant lanes with tangled lines, posts at the crossing.
    site_of("건대입구", 1.2, 0.8, 0.15, 1.2),
    // Pole with striped sleeve in a lane of shops, posts at its mouth.
    site_of("구의", 0.9, 0.6, 0.1, 0.8),
    // Lanes of shops with loaded poles, hardly any refuse.
    site_of("신대방", 1.2, 0.4, 0.1, 0.8),
    // Restaurant lane with loaded poles.
    site_of("구로디지털단지", 1.2, 0.6, 0.1, 0.5),
    // Market lanes. Posts along the main street.
    site_of("대림", 1.1, 0.8, 0.1, 0.8),
    // Brick houses and shutters, a few bins.
    site_of("당산", 1., 0.5, 0.2, 0.6),
    // Branch to Sinseol-dong. Market lane at the exit, bags at a wall.
    site_of("용답", 1.2, 0.8, 0.1, 0.3),
    // Houses on a slope. Loaded poles, bins by a wall, no heaps seen.
    site_of("응봉", 1.1, 0.4, 0.2, 0.3),
];
