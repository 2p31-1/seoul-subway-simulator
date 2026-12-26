//! Every row of the tables is there when the app draws it. A part on a road, a
//! tactile strip, a side track or water, in an entrance or under a roof is left
//! out without a word, and the ten cycles of Sanggye and the sixteen of Saemal
//! were gone that way. This asks the land and the houses of each line in both
//! directions. The lines are in three parts, which can run side by side.
use super::forecourt::{grounds, kept};
use super::off_the_rails::each_course;
use crate::material::{Surfaces, WEB_LOOK};
use crate::scene::cityscape::{Blocks, City};
use crate::scene::clearance::Clearance;
use crate::scene::geometry::Batch;
use crate::scene::land::Land;
use crate::scene::seoul_land::{LandData, SeoulLand};
use crate::scene::town::Town;
use crate::seoul::network::ROUTES;
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

pub(super) const FIRST: [&str; 8] = ["K1", "K1S", "K1D", "K1G", "K2", "K2S", "K2D", "K3"];
pub(super) const SECOND: [&str; 9] = ["K4", "K5", "K5M", "K6", "K7", "K8", "K9", "Ka", "Kb"];

/// The land and the houses of the lines whose key is asked for, in both
/// directions, with the stations of the tables that no line before had.
pub(super) fn each_land(mine: impl Fn(&str) -> bool, mut look: impl FnMut(&str, &Batch, &SeoulLand, &BTreeSet<&str>)) {
    let listed: BTreeSet<&str> = grounds().into_iter().map(|(station, _)| station).collect();
    let (maps, kit, blocks) = (LandData::load().unwrap(), Surfaces::open(), Blocks::load().unwrap());
    let mut done = HashSet::new();
    each_course(|key, c| {
        if !mine(key) {
            return;
        }
        let c = Arc::new(c);
        // Services of one line share its land.
        let names = c.stations.iter().map(|st| &*st.stop.name).filter(|name| listed.contains(name));
        let new: BTreeSet<&str> = names.filter(|name| done.insert((c.line.code.to_string(), c.dir > 0_f64, name.to_string()))).collect();
        if new.is_empty() {
            return;
        }
        let envelope = Arc::new(Clearance::new(&c));
        let land = SeoulLand::new(&c, &maps, &envelope);
        land.attach_verges();
        let city = Arc::new(
            City::new(
                c.clone(),
                kit.clone(),
                land.clone(),
                Box::new(move |x, z, w, l, yaw| envelope.floor(x, z, w, l, yaw)),
                land.roads.clone(),
                blocks.clone(),
                Box::new(|_, _, _, _| ()),
                |_, _, _, _, _, _, _| (),
            )
            .with_town(Town::open()),
        );
        let roofs = Arc::downgrade(&city);
        land.set_roofs(move |x, z| roofs.upgrade().map_or(f64::NEG_INFINITY, |city| city.roof(x, z)));
        look(key, &Batch::new(&c, &kit, ""), &land, &new);
    });
}
/// Lines are taken by their key. No row may lose all of its parts, or more than
/// half of them.
fn look(mine: impl Fn(&str) -> bool) {
    if WEB_LOOK {
        return;
    }
    let (mut wrong, mut less) = (BTreeSet::new(), BTreeSet::new());
    let mut rows = 0_usize;
    each_land(mine, |key, b, land, new| {
        // The cycles of Saemal are inside the record of the station above them.
        assert!(!new.contains("새말") || land.roof_at(7587_f64, -20289.3_f64).is_finite());
        for (station, row, [room, all]) in kept(b, land, |station| new.contains(station)) {
            rows += 1_usize;
            let told = format!("{station} {row}: {room} of {all} from {key} {:+}", b.course.dir);
            if room == 0_usize || room * 2_usize < all {
                wrong.insert(told);
            } else if room < all {
                less.insert(told);
            }
        }
    });
    println!("{rows} rows, some parts gone: {less:#?}");
    assert!(rows > 60_usize, "{rows}");
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

#[test]
fn rows_of_the_first_lines_are_there() {
    look(|key| FIRST.contains(&key));
}
#[test]
fn rows_of_the_second_lines_are_there() {
    look(|key| SECOND.contains(&key));
}
#[test]
fn rows_of_the_other_lines_are_there() {
    look(|key| !FIRST.contains(&key) && !SECOND.contains(&key));
}

/// The three parts leave out no key and no station of the tables.
#[test]
fn every_station_of_the_tables_is_on_a_line() {
    let known = |key: &&str| ROUTES.iter().any(|r| r.0 == *key);
    assert!(FIRST.iter().chain(&SECOND).all(known) && FIRST.iter().all(|key| !SECOND.contains(key)));
    let mut left: BTreeSet<&str> = grounds().into_iter().map(|(station, _)| station).collect();
    each_course(|_, c| left.retain(|name| !c.stations.iter().any(|st| *st.stop.name == **name)));
    assert!(left.is_empty(), "{left:?}");
}
