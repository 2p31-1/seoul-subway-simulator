//! Concrete that lies under the open sky, for rain and snow. "cement" lines the bores
//! and the halls as well, so the weather cannot lie on that.
use super::geometry::Batch;
use crate::material::{Mat, Surfaces, WEB_LOOK, mat};

pub const OPEN: Mat = mat("cement-open");

/// Called once "cement" itself is there.
pub(super) fn load(kit: &Surfaces) {
    if !WEB_LOOK {
        kit.set("cement-open", kit.material(Mat::CEMENT).plain_copy());
    }
}
/// The material to use in place of "cement" for what is seen from above in the open.
pub(super) fn cement(b: &Batch) -> Mat {
    if b.kit.has(OPEN) { OPEN } else { Mat::CEMENT }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::geom::Color;
    use crate::material::Param;
    use crate::scene::rail_ground::bank_surface;
    use crate::scene::season::{dress, season, turf};
    use crate::scene::seoul_facades::load_seoul_trees;
    use crate::scene::weather::{Field, WeatherEffects};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// Banks, the hills over the bores and the concrete before them take the snow, and what
    /// grows there dries up in January. The web has none of it, so the default run only sees
    /// that nothing changes there. `--features app-look` checks the app.
    #[test]
    fn winter_comes_to_the_lineside() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "K1", 0, 1.0_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1.0_f64, &tracks));
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        let b = Batch::new(&c, &kit, "");
        let (bank, hill, front) = (bank_surface(&b), turf(&b, Mat::STONE), cement(&b));
        let january = season((1, 15));
        dress(&kit, std::iter::empty(), january);
        let field = Field {
            snow: true,
            color: Color::default(),
            amount: 1.,
            dense: 1.,
            speed: 0.,
            roof_y: 4.,
            track: [0., 0., 0., 1.],
            opening: [-40., 40.],
            platform: [900., 1100., 10.],
            sky: [[0.; 4]; 3],
            half_coach: [10., 1.6],
            coaches: [[0., 0., 0., 1.]; 12],
            car_count: 1,
        };
        let snow = WeatherEffects { field: Some(field), ground: [0., 1.], ..WeatherEffects::default() };
        snow.cover_ground(&kit, std::iter::empty(), None);
        let mut wrong: Vec<String> = vec![];
        for (key, name, grows) in [(bank, "bank", true), (hill, "hill", true), (front, "front", false)] {
            let m = kit.vertex_material(key);
            let dry = m.params.iter().any(|p| p.0 == "season" && p.1 == Param::from(january.to_vec()));
            // The web lets rain and snow lie on "stone".
            let white = m.weather.is_some();
            if dry != (grows && !WEB_LOOK) || white != (!WEB_LOOK || key == Mat::STONE) {
                wrong.push(format!("{name}: dry {dry}, white {white}"));
            }
        }
        // The lining of the bores stays as it is.
        if kit.vertex_material(Mat::CEMENT).weather.is_some() {
            wrong.push("cement".into());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
