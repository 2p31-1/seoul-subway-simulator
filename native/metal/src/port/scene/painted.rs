//! Boards that are only painted or printed. The web leaves them unlit, so that they keep
//! the brightness of the day through the night. Here they take the light of the sky and of
//! the headlamps. What is lit from within stays with `Surfaces::sign`.
use crate::geom::rgb;
use crate::material::{Mat, Material, Surfaces, WEB_LOOK};
use crate::texture::Texture;
use std::sync::Arc;

/// The paint under `map`. `light` is the brightness of the web, which stands for the
/// daylight on it. White paint is a little lighter than that, as in `props::platform::matte`.
pub fn paint(map: Arc<Texture>, light: f64) -> Material {
    if WEB_LOOK {
        return Material { map: Some(map), color: rgb(light, light, light), ..Material::basic() };
    }
    let day = (light * 1.11).min(1.);
    Material { map: Some(map), color: rgb(day, day, day), roughness: 0.64, ..Material::standard() }
}
/// `Surfaces::sign` for a painted board.
pub fn painted(kit: &Surfaces, name: &str, map: Texture, light: f64) -> Mat {
    kit.set(name, Material { steady: crate::steady::painted(name), ..paint(Arc::new(map), light) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use crate::material::Lighting;
    use crate::scene::buffer_stop_model::finish;
    use crate::scene::props::Lod;
    use crate::scene::props::platform::{Boarding, StopMarker, boarding, stop_marker};
    use crate::scene::storefronts::testing::batch;

    /// Stop plates and the boards of a buffer do not glow. The display of the length of
    /// a train has lamps of its own.
    #[test]
    fn painted_boards_have_no_light_of_their_own() {
        let b = batch();
        let at = v3(0_f64, 0_f64, 0_f64);
        for kind in [StopMarker::Wall, StopMarker::Rail("금천구청"), StopMarker::Floor, StopMarker::Disc] {
            stop_marker(&b, at, 0_f64, 1_u32, Lod::Near, 10_u8, kind);
        }
        boarding(&b, at, 0_f64, 1_u32, Lod::Near, 10_u8, Boarding::Display);
        let boards = [finish(&b, true), finish(&b, false)];
        let unlit = |key: Mat| b.kit.material(key).lighting == Lighting::Basic;
        let mut wrong: Vec<String> = vec![];
        for key in boards {
            if unlit(key) != WEB_LOOK {
                wrong.push(b.kit.material(key).name.to_string());
            }
        }
        let names = b.kit.names();
        let stops: Vec<&String> = names.iter().filter(|n| n.starts_with("props-stop-")).collect();
        assert_eq!(stops.len(), 4_usize, "{stops:?}");
        for name in stops {
            if unlit(crate::material::mat(name)) != WEB_LOOK {
                wrong.push(name.clone());
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        let display = names.iter().find(|n| n.starts_with("props-boarding-Display")).unwrap();
        assert!(unlit(crate::material::mat(display)));
    }

    /// Plates of tunnels, exits and the park are painted too. The corners of the arrows stay
    /// cut out, and the amber plate of a tunnel keeps its own light.
    #[test]
    fn plates_and_wayposts_have_no_light_of_their_own() {
        use crate::scene::stations::{jayang_mouths::stub_word, seohae_exits::shelter_plate};
        use crate::scene::{oksu_park::trail_board, way::plate};
        let kit = Surfaces::open();
        let trails = [trail_board(&kit, -1_f64), trail_board(&kit, 1_f64)];
        let boards = [plate(&kit, "km123", "12.3", false), shelter_plate(&kit), stub_word(&kit), trails[0], trails[1]];
        let mut wrong: Vec<String> = vec![];
        for key in boards {
            let m = kit.material(key);
            if (m.lighting == Lighting::Basic) != WEB_LOOK || m.map.is_none() {
                wrong.push(m.name.to_string());
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        for key in trails {
            assert_eq!(kit.material(key).alpha_test, 0.48_f64);
        }
        let amber = plate(&kit, "amber", "12.3", true);
        assert_eq!(kit.material(amber).lighting, Lighting::Basic);
    }
}
