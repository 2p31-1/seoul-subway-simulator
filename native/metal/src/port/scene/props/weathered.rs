//! Which finish of a prop takes rain and snow. The weather covers the
//! finishes of `form` and `OPEN` wherever they are drawn. What stands under a
//! small roof of its own, and iron in the ground where the snow melts first,
//! takes the copies in `DRY`, which never change. Each copy replaces a finish
//! in a batch, so the draws stay as many as they were.
use super::form::{GLOSSY, MATTE, METAL};
use super::*;
use crate::material::{Material, Surfaces, WEB_LOOK, mat};

/// `base` of what stands in the open. The trains and the halls have `base` too,
/// so the snow cannot lie on that.
pub const OPEN: Mat = mat("props-open");
pub const DRY: [(Mat, Mat, &str); 3] = [
    (MATTE, mat("props-matte-dry"), "props-matte-dry"),
    (GLOSSY, mat("props-glossy-dry"), "props-glossy-dry"),
    (METAL, mat("props-metal-dry"), "props-metal-dry"),
];

/// Called by `form::finishes` once it has set the finishes themselves.
pub(super) fn copies(kit: &Surfaces) {
    // As "base" in materials.rs.
    kit.set("props-open", Material { roughness: 0.64, metalness: 0.08, ..Material::standard() });
    for (from, _, name) in DRY {
        // `plain_copy` leaves out a cover that lies there already.
        kit.set(name, kit.material(from).plain_copy());
    }
}

/// The finish under a roof.
pub(super) fn dry(key: Mat) -> Mat {
    if WEB_LOOK { key } else { DRY.iter().find(|d| d.0 == key).map_or(key, |d| d.1) }
}
/// The finish under the sky.
fn open(key: Mat) -> Mat {
    if !WEB_LOOK && key == Mat::BASE { OPEN } else { key }
}

/// `base` and `steel` for what may stand beyond the end of a roof. The weather
/// leaves them dry where the station covers them.
pub(crate) fn sky(b: &Batch) -> [Mat; 2] {
    if WEB_LOOK {
        return [Mat::BASE, Mat::STEEL];
    }
    form::finishes(&b.kit);
    [OPEN, METAL]
}

/// `add_detail` for things in the open that are drawn with `base`.
pub(super) fn add_open(b: &Batch, center: Vector3, name: &'static str, build: impl Fn(&Batch, Lod)) {
    form::finishes(&b.kit);
    add_changed(b, center, name, open, build);
}
/// `add_detail` for what neither rain nor snow reaches.
pub(super) fn add_dry(b: &Batch, center: Vector3, name: &'static str, build: impl Fn(&Batch, Lod)) {
    add_changed(b, center, name, dry, build);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Color;
    use crate::scene::props::street_kr::{Street, mesh, model};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::weather::{Field, WeatherEffects};

    /// The usual snow in the open, far from any station.
    fn snow() -> WeatherEffects {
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
        WeatherEffects { field: Some(field), ground: [0., 1.], ..WeatherEffects::default() }
    }

    /// The web has no cover on these, so the default run only sees that nothing
    /// changes there. `--features app-look` checks the app.
    #[test]
    fn snow_lies_in_the_open_and_not_under_a_roof() {
        let b = batch();
        form::finishes(&b.kit);
        snow().cover_ground(&b.kit, std::iter::empty(), None);
        let covered = |key: Mat| b.kit.material(key).weather.is_some();
        for key in [MATTE, GLOSSY, METAL, OPEN] {
            assert_eq!(covered(key), !WEB_LOOK, "{key:?}");
        }
        for key in DRY.map(|d| d.1).into_iter().chain([form::LENS, Mat::BASE]) {
            assert!(!covered(key), "{key:?}");
        }
        // Apart from the cover a copy looks like its finish.
        for (from, to, _) in DRY {
            let [a, c] = [from, to].map(|key| b.kit.material(key));
            assert_eq!((a.roughness, a.metalness, a.polish, a.vertex_colors), (c.roughness, c.metalness, c.polish, c.vertex_colors));
        }
    }

    /// Seokgye has 8 m of open platform beyond its roof (#26464). A shed covers
    /// the whole platform, and so do the gulls of Samdong, which go on past the
    /// train of four cars. The railing at the end takes what falls there.
    #[test]
    fn rain_falls_beyond_the_roofs() {
        use crate::course::Course;
        use crate::scene::props::placing::platform::{end_gate, end_steps};
        use crate::scene::stations::gyeongin::roof_ends;
        use crate::scene::turnout::platform_end;
        use crate::seoul::network::{Database, departure};
        use std::sync::Arc;

        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (line, code, sky) in [("K1", "120", 8_f64), ("K1", "107", 0_f64), ("Kh", "K412", 0_f64)] {
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                for (at, way) in roof_ends(&c, st).into_iter().zip([-1_f64, 1_f64]) {
                    let end = if WEB_LOOK { st.d + way * st.half } else { platform_end(&c, st, way) };
                    let open = if WEB_LOOK { 0_f64 } else { sky };
                    assert!(((end - at) * way - open).abs() < 1e-6_f64, "{line} {dir:+} {code}: {at} of {end}");
                }
                let b = Batch::new(&c, &Surfaces::open(), "platform end");
                let kit = b.kit.clone();
                let gate = end_gate(&b, code, st.d + st.half, 1_f64, [-9_f64, -2_f64], 1_f64);
                assert_eq!(gate, code != "107", "{code}");
                end_steps(&b, code, st.d + st.half, 1_f64, [-9_f64, -2_f64], 1_f64);
                snow().cover_ground(&kit, std::iter::empty(), None);
                for draw in b.finish().draws.iter().filter(|d| d.material != Mat::PAINT && d.material != mat("no-entry")) {
                    assert_eq!(kit.material(draw.material).weather.is_some(), !WEB_LOOK, "{code}: {:?}", draw.material);
                }
            }
        }
    }

    #[test]
    fn a_change_of_finish_costs_no_draw() {
        type Add = fn(&Batch, Vector3, &'static str, &dyn Fn(&Batch, Lod));
        let p = v3(0., 0., 0.);
        let made = |add: Add, build: &dyn Fn(&Batch, Lod)| {
            let b = batch();
            add(&b, p, "test", build);
            b.finish().draws
        };
        let plain: Add = |b, p, name, build| add_detail(b, p, name, build);
        // A lid in the road, dry, and a box and a pot by a pole, in the open.
        let lid = |b: &Batch, lod: Lod| mesh(Street::LidSewer, lod).put(b, p, 0.);
        let things = |b: &Batch, lod: Lod| {
            street::litter(b, p, 0., 3, lod, street::Litter::Recycling);
            alley::model(b, p, 0., 3, lod, alley::Alley::Planter);
            model(b, p, 0., 1, lod, Street::Bags);
        };
        let cases: [(Add, &dyn Fn(&Batch, Lod), Mat); 2] = [
            (|b, p, name, build| add_dry(b, p, name, build), &lid, MATTE),
            (|b, p, name, build| add_open(b, p, name, build), &things, Mat::BASE),
        ];
        for (add, build, gone) in cases {
            let (before, after) = (made(plain, build), made(add, build));
            assert_eq!(before.len(), after.len());
            let pieces = |list: &[crate::model::Draw]| list.iter().map(|d| d.instances.len()).sum::<usize>();
            assert_eq!(pieces(&before), pieces(&after));
            assert!(before.iter().any(|d| d.material == gone));
            assert_eq!(after.iter().any(|d| d.material == gone), WEB_LOOK);
        }
    }
}
