//! A material that is cut out by a picture needs a mesh with a place in that picture. The
//! meshes of `form` have all their corners at one point of it, where there may be a hole, and
//! then nothing of them is drawn. So no mesh with such a material may be like that.
use super::clipped::clipped_shrubs;
use super::forecourt::{square, street_doors};
use super::shared_ground::courses;
use crate::material::{Material, Surfaces, WEB_LOOK};
use crate::model::{Model, Shape};
use crate::scene::clipped_leaves::{LEAVES, NEEDLES};
use crate::scene::geometry::Batch;
use crate::scene::land::{Land, Surface};
use crate::scene::props::Lod;
use crate::scene::props::street_more_kr::More;
use crate::scene::seoul_facades::load_seoul_trees;
use crate::scene::storefronts::testing::batch;
use crate::scene::subway_entrances::entrances;
use crate::scene::way::track_section;
use crate::seoul::city;
use crate::seoul::network::Database;
use crate::texture::Texture;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Level ground, all of it free.
struct Plain;
impl Surface for Plain {
    fn ground(&self, _: f64, _: f64) -> f64 {
        5.0_f64
    }
}
impl Land for Plain {
    fn water(&self, _: f64, _: f64) -> bool {
        false
    }
    fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
        false
    }
    fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
        true
    }
}

/// How many meshes have a material that is cut out, and the materials of those that lie at
/// one point of its picture.
fn cut_out(model: &Model, kit: &Surfaces) -> (usize, BTreeSet<String>) {
    let (mut seen, mut lost) = (0_usize, BTreeSet::new());
    for draw in &model.draws {
        let Shape::Standard(shape) = &draw.shape else { continue };
        let m = if draw.vertex_colors { kit.vertex_material(draw.material) } else { kit.material(draw.material) };
        let Some(first) = shape.vertices.first() else { continue };
        if m.alpha_test <= 0.0_f64 || m.map.is_none() {
            continue;
        }
        seen += 1;
        if shape.vertices.iter().all(|v| v.uv == first.uv) {
            lost.insert(m.name.clone());
        }
    }
    (seen, lost)
}
fn planted() -> Batch {
    let b = batch();
    load_seoul_trees(&b.kit);
    b
}

/// The check below finds a shrub in leaves with a picture.
#[test]
fn a_shrub_with_a_picture_is_found() {
    let b = planted();
    let map = Arc::new(Texture::file("art/riverside-trees.png"));
    let key = b.kit.set("Leaves with a picture", Material { map: Some(map), alpha_test: 0.5, ..Material::standard() });
    super::super::street_more_kr::mesh(More::Pot, Lod::Near).clad(&b, Default::default(), 0.0_f64, key);
    let kit = b.kit.clone();
    let (seen, lost) = cut_out(&b.finish(), &kit);
    assert!(seen > 0_usize && lost.len() == 1_usize, "{seen} {lost:?}");
}

#[test]
fn nothing_before_the_stations_lies_in_a_hole_of_its_picture() {
    let (mut wrong, mut flowers) = (BTreeSet::new(), 0_usize);
    let mut look = |name: &str, b: Batch| {
        let kit = b.kit.clone();
        let model = b.finish();
        flowers += model.draws.iter().filter(|d| d.material == LEAVES).count();
        wrong.extend(cut_out(&model, &kit).1.into_iter().map(|material| format!("{name}: {material}")));
    };
    for lod in [Lod::Near, Lod::Mid] {
        let b = planted();
        for (i, thing) in More::ALL.into_iter().enumerate() {
            thing.draw(&b, crate::geom::v3(4.0_f64 * i as f64, 0.0_f64, 0.0_f64), 0.3_f64, 5, lod);
        }
        look("things of the street", b);
    }
    let base = planted();
    for e in entrances() {
        let b = Batch::new(&base.course, &base.kit, "");
        square(&b, &Plain, e);
        street_doors(&b, &Plain, e);
        look(&format!("{} {}", e.station, e.exit), b);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(flowers > 0_usize, !WEB_LOOK);
}

#[test]
fn nothing_beside_the_tracks_lies_in_a_hole_of_its_picture() {
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let (mut wrong, mut seen, mut shrubs) = (BTreeSet::new(), 0_usize, 0_usize);
    // Metres down the line from a station: the shrubs of Sangnoksu, the plants north of
    // Doksan and Seoksu, and the ivy between Eungbong and Wangsimni.
    let places = [("K4", "448", [-60.0_f64, 180.0_f64]), ("K1", "159", [-180.0_f64, 180.0_f64]), ("K1S", "P153", [-180.0_f64, 180.0_f64])];
    for (line, code, span) in places.into_iter().chain([("Kc", "K115", [170.0_f64, 330.0_f64])]) {
        for c in [1.0_f64, -1.0_f64].into_iter().flat_map(|dir| courses(&data, line, dir)) {
            let mut models = vec![];
            // All that `clipped` and `four_roads` plant on this line.
            let b = Batch::new(&c, &kit, "");
            clipped_shrubs(&b, 0.0_f64, c.length);
            models.push(b.finish());
            let at: f64 = c.stations.iter().find(|s| s.stop.code == code).unwrap_or_else(|| panic!("no {code}")).d;
            let ends = span.map(|t| at + c.dir * t);
            let (mut a, z) = (ends[0].min(ends[1]).max(0.0_f64), ends[0].max(ends[1]).min(c.length));
            while a < z - 0.01_f64 {
                let next: f64 = (a + 60.0_f64).min(z);
                models.push(track_section(&c, &kit, a, next).model);
                a = next;
            }
            for model in &models {
                let (some, lost) = cut_out(model, &kit);
                seen += some;
                shrubs += model.draws.iter().filter(|d| d.material == NEEDLES).count();
                wrong.extend(lost.into_iter().map(|material| format!("{line} {:+}: {material}", c.dir)));
            }
        }
    }
    println!("{seen} meshes with a picture, {shrubs} of shrubs");
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(seen > 0_usize);
    assert_eq!(shrubs > 0_usize, !WEB_LOOK);
}
