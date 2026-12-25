//! Colours of the pavements. The pattern of the blocks stays that of the road
//! builder. Only stations where two photographs or more agree on something
//! else than its grey are listed.
use super::*;

/// What the road builder lays beside a road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Paving {
    /// Over the texture of the blocks.
    pub blocks: u32,
    /// The tactile strip along the street.
    pub strip: u32,
    /// Over the texture of its ribs, which are drawn close by.
    pub(super) ribs: u32,
}
const PLAIN: Paving = Paving { blocks: 0xffffff, strip: 0xd4a545, ribs: 0xffffff };
/// Grey-green blocks. Between them lie paler ones, which are left out.
const GREEN: Paving = Paving { blocks: 0xcedcda, ..PLAIN };
/// The same with a strip faded to a dull brown.
const FADED: Paving = Paving { strip: 0xa58a70, ribs: 0xbdc2ff, ..GREEN };
const LOOKS: [(&str, Paving); 6] = [
    // Dull red-brown: #42050, #42055, #42057, #42078, at three exits.
    ("석계", Paving { blocks: 0xd8c6c6, ..PLAIN }),
    // Red and ochre bricks in turn: #27844, #29161, #34216, #53668.
    ("주안", Paving { blocks: 0xf6cbbc, ..PLAIN }),
    // #19728, #19730, #28572. Exit 1 has other blocks (#28558).
    ("이촌", FADED),
    // #23361, #23363, #34487.
    ("옥수", FADED),
    // Along the kerb #44230, #44239, #44240, #44244. The red ones lie behind.
    ("수리산", GREEN),
    // #3666, #31278, #34276.
    ("신이문", GREEN),
];

/// Of the pavement at `p`. A road asks once, at its middle.
pub(crate) fn paving(p: Vector3) -> Paving {
    #[cfg(test)]
    if super::super::BARE.get() {
        return PLAIN;
    }
    let Some(here) = site(p) else { return PLAIN };
    LOOKS.iter().find(|(station, _)| *station == here.station).map_or(PLAIN, |(_, look)| *look)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Color;
    use crate::scene::road_corner::{self, Corner};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::street_materials;

    fn exits() -> impl Iterator<Item = (&'static str, Vector3)> {
        entrances().filter_map(|e| {
            let p = v3(e.x, 0., e.z);
            Some((site(p)?.station, p))
        })
    }

    #[test]
    fn the_other_stations_keep_their_pavement() {
        // As the road builder had them before this table.
        assert_eq!(PLAIN, Paving { blocks: 0xffffff, strip: 0xd4a545, ribs: 0xffffff });
        assert_eq!(paving(v3(0., 0., 0.)), PLAIN);
        let mut seen = std::collections::BTreeSet::new();
        for (station, p) in exits() {
            let look = LOOKS.iter().find(|l| l.0 == station);
            assert_eq!(paving(p), look.map_or(PLAIN, |l| l.1), "{station}");
            seen.extend(look.map(|l| l.0));
        }
        assert_eq!(seen.len(), LOOKS.len(), "{seen:?}");
        assert!(LOOKS.iter().all(|l| l.1 != PLAIN));
        super::super::super::BARE.set(true);
        let bare = exits().all(|(_, p)| paving(p) == PLAIN);
        super::super::super::BARE.set(false);
        assert!(bare);
    }

    #[test]
    fn corners_and_ribs_follow_the_pavement() {
        let tint = |c: u32| Color::of(c).to_array().map(|v| v as f32);
        for name in ["옥수", "석계", "상봉"] {
            let (_, p) = exits().find(|e| e.0 == name).unwrap();
            let look = paving(p);
            let (ground, street) = (batch(), batch());
            street_materials(&ground.kit);
            street_materials(&street.kit);
            let corner = Corner { at: [p.x, p.z], arms: [[1., 0.], [0., 1.]], size: 6., level: [0.; 3], side: [2.56; 2] };
            road_corner::place(&ground, &street, &corner);
            let colors: Vec<_> = street.finish().draws.iter().flat_map(|d| d.instances.iter().map(|i| i.color)).collect();
            assert_eq!(colors.len(), 2, "{name}");
            assert!(colors.contains(&tint(look.blocks)) && colors.contains(&tint(0xc6c4bd)), "{name} {colors:?}");
            let b = batch();
            street_materials(&b.kit);
            guide(&b, 0., 0., 9., &look, &|t, q, y| v3(p.x + q, y, p.z + t));
            let ribs = b.finish();
            assert!(!ribs.draws.is_empty());
            assert!(ribs.draws.iter().flat_map(|d| &d.instances).all(|i| i.color == tint(look.ribs)), "{name}");
        }
    }
}
