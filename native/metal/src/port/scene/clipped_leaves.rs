//! Leaves of the shrubs, crowns and flowers that are modelled in full. They have no picture,
//! while the materials of the street trees may have one that is cut out around its leaves:
//! their crowns are made of cards, and a mesh without a place in the picture would be gone.
use super::season::Season;
use super::seoul_facades::FOLIAGE;
use crate::material::{Mat, Material, Param, Program, Surfaces, WEB_LOOK, mat};

/// Those that fall in autumn.
pub const LEAVES: Mat = mat("Clipped leaves");
/// Those that stay.
pub const NEEDLES: Mat = mat("Clipped needles");
/// Nobody bumps into them.
pub const ALL: [Mat; 2] = [LEAVES, NEEDLES];
/// For `weather`. Snow only dusts the hedges in photos 27467 and 27468.
pub const COVER: [(Mat, bool, f64, [f64; 2]); 2] = [(LEAVES, false, 0.55, [0.6, 0.5]), (NEEDLES, false, 0.55, [0.6, 0.5])];

pub fn load(kit: &Surfaces) {
    if WEB_LOOK {
        return;
    }
    let plain = Material { vertex_colors: true, roughness: 1., ..Material::standard() };
    for name in ["Clipped leaves", "Clipped needles"] {
        kit.set(name, plain.clone().with_program(Program("seoul-clipped"), vec![("season", vec![0.; 4].into())]));
    }
}

/// The season of the leaves. The settings hide them together with the trees.
pub fn dress(kit: &Surfaces, now: Season) {
    if ALL.iter().any(|key| !kit.has(*key)) {
        return;
    }
    let shown = kit.material(FOLIAGE).visible;
    let season = Param::from(now.to_vec());
    for (key, want) in [(LEAVES, shown && now[1] < 1.), (NEEDLES, shown)] {
        let old = kit.material(key);
        if old.visible != want || !old.params.iter().any(|p| p.0 == "season" && p.1 == season) {
            kit.edit(key, false, |m| {
                m.visible = want;
                m.set_param("season", season.clone());
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::props::Lod;
    use super::super::props::street_more_kr::More;
    use super::super::season::{dress, season};
    use super::super::seoul_facades::load_seoul_trees;
    use super::super::solids::shells;
    use super::super::storefronts::testing::batch;
    use super::super::weather::WeatherEffects;
    use super::*;

    /// The web has neither of them.
    #[test]
    fn clipped_leaves_have_the_season_and_the_snow() {
        let b = batch();
        load_seoul_trees(&b.kit);
        let kit = b.kit.clone();
        assert_eq!(ALL.map(|key| kit.has(key)), [!WEB_LOOK; 2]);
        if WEB_LOOK {
            return;
        }
        for (day, leaves) in [((1, 15), false), ((5, 20), true), ((7, 15), true), ((10, 20), true)] {
            let now = season(day);
            dress(&kit, std::iter::empty(), now);
            assert_eq!(ALL.map(|key| kit.material(key).visible), [leaves, true], "{day:?}");
            for key in ALL {
                let m = kit.material(key);
                assert!(m.params.iter().any(|p| p.0 == "season" && p.1 == Param::from(now.to_vec())), "{day:?}");
                // No picture to cut anything out with.
                assert!(m.map.is_none() && m.alpha_test == 0.0_f64);
            }
        }
        kit.edit(FOLIAGE, false, |m| m.visible = false);
        dress(&kit, std::iter::empty(), season((7, 15)));
        assert_eq!(ALL.map(|key| kit.material(key).visible), [false; 2]);
        let snow = WeatherEffects { ground: [0.0_f64, 1.0_f64], ..WeatherEffects::default() };
        snow.cover_ground(&kit, std::iter::empty(), None);
        assert!(ALL.iter().all(|key| kit.material(*key).weather.is_some()));

        More::Tub.draw(&b, Default::default(), 0.0_f64, 3, Lod::Near);
        let mut model = b.finish();
        model.draws.retain(|d| d.material == LEAVES);
        assert!(!model.draws.is_empty() && shells(&model).is_empty());
    }
}
