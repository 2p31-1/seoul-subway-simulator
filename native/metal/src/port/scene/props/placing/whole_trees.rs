//! The trees of `seoul_facades::tree` may bring a close and a distant model with a range each.
//! What wraps them in a range of its own has to leave one of the two, and the roads keep all
//! kinds of trees off.
use super::forecourt::{square, street_doors};
use super::verge::ranged;
use crate::geom::v3;
use crate::model::Model;
use crate::scene::avenue_trees::{LEAVES, NEEDLES};
use crate::scene::geometry::{Batch, random};
use crate::scene::land::{Land, Surface};
use crate::scene::off_road::set_carriageways;
use crate::scene::seoul_facades::{FOLIAGE, load_seoul_trees, tree};
use crate::scene::storefronts::testing::batch;
use crate::scene::subway_entrances::entrances;
use std::collections::BTreeMap;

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

/// How many crowns stand at each place, seen from `away` metres beside it.
fn crowns(model: &Model, away: f64) -> BTreeMap<[i64; 2], usize> {
    let mut out = BTreeMap::new();
    for draw in model.draws.iter().filter(|d| [FOLIAGE, LEAVES, NEEDLES].contains(&d.material)) {
        for i in &draw.instances {
            let [x, y, z] = i.columns[3].map(f64::from);
            let seen = draw.range.is_none_or(|r| (r.near..r.far).contains(&r.center.distance_to(v3(x + away, y, z))));
            *out.entry([x, z].map(|v| (v * 100.0_f64).round() as i64)).or_insert(0_usize) += usize::from(seen);
        }
    }
    out
}

#[test]
fn every_tree_before_a_station_is_drawn_once() {
    let base = batch();
    load_seoul_trees(&base.kit);
    let (mut wrong, mut all): (Vec<String>, usize) = (vec![], 0);
    for e in entrances() {
        let b = Batch::new(&base.course, &base.kit, "");
        square(&b, &Plain, e);
        street_doors(&b, &Plain, e);
        let model = b.finish();
        for away in [5.0_f64, 50.0_f64, 120.0_f64, 200.0_f64] {
            for (at, n) in crowns(&model, away) {
                all += 1;
                if n != 1_usize {
                    wrong.push(format!("{} {} at {at:?} from {away} m: {n}", e.station, e.exit));
                }
            }
        }
    }
    assert!(all > 0_usize);
    assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
}

#[test]
fn every_tree_within_a_range_is_drawn_once() {
    let b = batch();
    load_seoul_trees(&b.kit);
    let rng = random(7.0_f64);
    ranged(&b, v3(0.0_f64, 0.0_f64, 400.0_f64), "trees", [0.0_f64, 420.0_f64], |b| {
        for (i, (height, low)) in [(8.0_f64, false), (3.0_f64, false), (2.0_f64, true)].into_iter().enumerate() {
            tree(b, 0.0_f64, 0.0_f64, 400.0_f64 + 10.0_f64 * i as f64, height, &rng, 2.0_f64, low);
        }
    });
    let model = b.finish();
    for (away, want) in [(5.0_f64, 1_usize), (60.0_f64, 1_usize), (100.0_f64, 1_usize), (380.0_f64, 1_usize), (500.0_f64, 0_usize)] {
        let seen = crowns(&model, away);
        assert!(seen.len() == 3_usize && seen.values().all(|n| *n == want), "{away}: {seen:?}");
    }
}

/// West of the course all is road here. What is left out takes as many numbers as what is not.
#[test]
fn no_kind_of_tree_grows_in_a_road() {
    use crate::material::WEB_LOOK;
    for (height, low) in [(8.0_f64, false), (3.0_f64, false), (2.0_f64, true), (5.0_f64, true)] {
        let mut after: Vec<f64> = vec![];
        for (x, want) in [(-300.0_f64, WEB_LOOK), (300.0_f64, true)] {
            let b = batch();
            load_seoul_trees(&b.kit);
            set_carriageways(&b.course, Box::new(|[x, _]: [f64; 2], _: [f64; 2], _: f64| x < 0.0_f64));
            let rng = random(11.0_f64);
            tree(&b, x, 0.0_f64, 0.0_f64, height, &rng, 2.0_f64, low);
            after.push(rng.next());
            assert_eq!(!crowns(&b.finish(), 5.0_f64).is_empty(), want, "{height} {low} {x}");
        }
        assert_eq!(after[0], after[1], "{height} {low}");
    }
}
