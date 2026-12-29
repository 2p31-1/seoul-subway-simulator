//! The station, barrier and street builders share one surface table. Exercise
//! their real registrations and vertex-colour copies before and after rain.
#![cfg(feature = "oracle")]

use seoul_port::course::Course;
use seoul_port::material::{Surfaces, mat};
use seoul_port::scene::acoustic_wall::{Reach, UNJEONG, acoustic_wall, look_of};
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::materials::LightMode;
use seoul_port::scene::platform_finish::finish_materials;
use seoul_port::scene::street_finish::{ASPHALT, street_lighting, street_materials};
use seoul_port::seoul::city;
use seoul_port::seoul::network::{Database, departure};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

// Wavelengths in metres and maximum fractional change to diffuse colour.
const VALUES: &[([f64; 3], &[&str])] = &[
    ([16., 7., 0.040], &["paving", "paving-worn", "paving-soft", "paving-matt", "paving-open", "paving-block"]),
    ([16., 7., 0.040], &["acoustic-slots", "acoustic-folds", "acoustic-ashlar"]),
    ([16., 7., 0.026], &["paving-gloss"]),
    ([16., 7., 0.035], &["paving-grain", "paving-fleck", "paving-fleck-bond", "paving-plank", "paving-slate", "Street paving"]),
    ([8., 3., 0.030], &["wall-square", "wall-mosaic", "wall-hex", "wall-brick", "wall-slim", "wall-course"]),
    ([8., 3., 0.030], &["wall-upright", "wall-stave", "wall-wide", "Sidewalk pavers"]),
];

fn check(kit: &Surfaces) -> BTreeMap<String, (u64, u64)> {
    let mut seen = BTreeSet::new();
    let mut pairs = BTreeMap::new();
    for &(expected, names) in VALUES {
        for &name in names {
            let key = mat(name);
            assert!(seen.insert(name) && kit.has(key), "duplicate or missing {name}");
            let m = kit.material(key);
            let vertex = kit.vertex_material(key);
            assert_eq!(m.stain, expected, "{name}");
            assert_eq!(vertex.stain, expected, "{name}");
            let detailed = matches!(
                name,
                "paving" | "paving-worn" | "paving-soft" | "paving-matt" | "wall-square" | "wall-mosaic" | "acoustic-slots" | "acoustic-folds"
            );
            for (a, b) in [(&m.normal_map, &vertex.normal_map), (&m.roughness_map, &vertex.roughness_map)] {
                assert_eq!((a.is_some(), b.is_some()), (detailed, detailed), "{name}");
                if let (Some(a), Some(b)) = (a, b) {
                    assert!(Arc::ptr_eq(a, b), "{name}");
                }
            }
            if detailed {
                let pair = (m.normal_map.as_ref().unwrap().id, m.roughness_map.as_ref().unwrap().id);
                assert_ne!(pair.0, pair.1, "{name}");
                pairs.insert(name.to_owned(), pair);
            }
        }
    }
    assert_eq!(seen.len(), 26);
    assert_eq!(pairs.len(), 8);
    assert_eq!(pairs.values().collect::<BTreeSet<_>>().len(), 5);
    for name in kit.names() {
        if !seen.contains(name.as_str()) {
            assert_eq!(kit.material(mat(&name)).stain, [0.; 3], "{name}");
        }
    }
    pairs
}

#[test]
fn registered_finishes_keep_their_maps_and_values_in_rain() {
    city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets"));
    let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let (plan, tracks) = departure(&db, "K2D", 0, 1., None, None);
    let course = Arc::new(Course::new(&plan.line, 1., &tracks));
    let kit = Surfaces::open();
    finish_materials(&kit);
    street_materials(&kit);

    // A short test strip for the three sheet finishes. Their keys are
    // registered lazily, only when the corresponding wall is actually built.
    let b = Batch::new(&course, &kit, "Barrier");
    for (first, look) in [(100., &UNJEONG), (108., look_of("darkRib").unwrap())] {
        let reach = Reach { first, last: first + 8., step: [false; 2] };
        acoustic_wall(&b, look, reach, [first, reach.last], 1., &|_| 5., &|_| 0.);
    }
    for key in ["acoustic-slots", "acoustic-folds", "acoustic-ashlar"] {
        assert!(b.uses(mat(key)), "{key}");
    }
    street_lighting(&kit, LightMode::Day, 0.);
    let dry = kit.material(ASPHALT);
    let pairs = check(&kit);
    street_lighting(&kit, LightMode::Night, 1.);
    assert_ne!(dry.params, kit.material(ASPHALT).params);
    assert_eq!(pairs, check(&kit));
}
