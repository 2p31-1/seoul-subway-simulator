//! Concrete that lies under the open sky, for rain and snow. "cement" lines the bores
//! and the halls as well, so the weather cannot lie on that.
use super::geometry::{Batch, ProfilePoint};
use crate::js;
use crate::material::{Mat, Surfaces, WEB_LOOK, mat};

pub const OPEN: Mat = mat("cement-open");
/// Boxes of it are drawn with the copy without vertex colours, as the landing at Gwanggyo and
/// the stones of the Gyeongwon line.
pub(super) const COVER: [(Mat, bool, f64, [f64; 2]); 2] = [(OPEN, false, 0.76, [1., 1.]), (GRANITE, false, 0.76, [1., 1.])];
/// Cut stone on the squares. "granite" itself is a floor of the halls.
const GRANITE: Mat = mat("granite-open");
/// The upper side of the canopies of a station. The rest of "base" stands below them.
pub const ROOF: Mat = mat("roof-open");
/// Tactile paving on platforms in the open. "bumps", "ribs" and "door-studs" lie in halls as well.
pub const BUMPS: Mat = mat("bumps-open");
pub const RIBS: Mat = mat("ribs-open");
pub const STUDS: Mat = mat("studs-open");

/// Called once "cement" itself is there.
pub(super) fn load(kit: &Surfaces) {
    if !WEB_LOOK {
        kit.set("granite-open", kit.material(Mat::GRANITE).plain_copy());
        kit.set("cement-open", kit.material(Mat::CEMENT).plain_copy());
        kit.set("roof-open", kit.material(Mat::BASE).plain_copy());
    }
}
/// The upper side of a folded deck. "roof-deck" itself is the ceiling below it as well.
pub const DECK: Mat = mat("roof-deck-open");
/// 지붕의 위쪽이라, 역의 것이라도 등이 아니라 하늘이 비추는 재질.
pub fn skyward(key: Mat) -> bool {
    key == ROOF || key == DECK
}
/// The material to use in place of "roof-deck" for the sheets of a canopy seen from above.
pub(super) fn deck(b: &Batch) -> Mat {
    if b.kit.has(DECK) { DECK } else { super::platform_finish::ROOF_DECK }
}
/// The material to use in place of "cement" for what is seen from above in the open.
pub(super) fn cement(b: &Batch) -> Mat {
    if b.kit.has(OPEN) { OPEN } else { Mat::CEMENT }
}
/// The material to use in place of "granite" for stones under the sky.
pub(super) fn granite(b: &Batch) -> Mat {
    if b.kit.has(GRANITE) { GRANITE } else { Mat::GRANITE }
}
/// The material to use in place of "base" for the sheets of a canopy seen from above.
pub(super) fn roof(b: &Batch) -> Mat {
    if b.kit.has(ROOF) { ROOF } else { Mat::BASE }
}
/// The same for one sheet of a roof, unless most of it is steeper than 30 degrees. Snow
/// slides off there (est.).
pub(super) fn sheet(b: &Batch, line: &[ProfilePoint]) -> Mat {
    let (mut flat, mut whole) = (0., 0.);
    for pair in line.windows(2) {
        let [run, fall] = [0_usize, 1].map(|i| js::abs(pair[1][i] - pair[0][i]));
        let length = js::hypot(&[run, fall]);
        whole += length;
        flat += if fall <= 0.58 * run { length } else { 0. };
    }
    if flat > 0.5 * whole { roof(b) } else { Mat::BASE }
}
/// The material for tactile paving on a platform. The snow lies on it at the roofless
/// ends; the roofs keep the rest dry.
pub(super) fn tactile(b: &Batch, key: Mat, open: bool) -> Mat {
    let laid = match key {
        Mat::BUMPS => BUMPS,
        Mat::RIBS => RIBS,
        _ if key == mat("door-studs") => STUDS,
        _ => return key,
    };
    if open && b.kit.has(laid) { laid } else { key }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::geom::Color;
    use crate::material::Param;
    use crate::scene::geometry::P;
    use crate::scene::platform_finish::{PAVING, finish_materials, open_paving};
    use crate::scene::rail_ground::bank_surface;
    use crate::scene::season::{dress, season, turf};
    use crate::scene::seoul_facades::load_seoul_trees;
    use crate::scene::weather::{Field, WeatherEffects};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// Snow lies on the yellow paving and the polished stone of open platforms, and not on
    /// the same materials in the halls. Steep sheets of a roof stay bare.
    #[test]
    fn platform_ends_and_flat_roofs_turn_white() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "K1", 0, 1.0_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1.0_f64, &tracks));
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        finish_materials(&kit);
        let b = Batch::new(&c, &kit, "");
        let snow = WeatherEffects { ground: [0., 1.], ..WeatherEffects::default() };
        snow.cover_ground(&kit, std::iter::empty(), None);
        let white = |key: Mat| kit.vertex_material(key).weather.is_some();
        for key in [Mat::BUMPS, Mat::RIBS, mat("door-studs")] {
            assert!(white(tactile(&b, key, true)));
            assert!(tactile(&b, key, false) == key && !white(key));
        }
        assert!(white(open_paving("K1", "102")) && white(open_paving("K1", "103")) && !white(PAVING));
        let [low, high] = [[P(0., 5.), P(4., 5.6)], [P(0., 5.), P(1., 7.)]].map(|line| sheet(&b, &line));
        assert!(low == ROOF && high == Mat::BASE);
        // The fascia at the edge does not count.
        assert!(sheet(&b, &[P(0., 5.), P(4., 5.6), P(4., 5.3)]) == ROOF);
    }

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
