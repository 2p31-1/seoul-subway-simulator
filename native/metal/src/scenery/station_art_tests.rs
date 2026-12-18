//! Coverage of the baked station names by the actual station scenery.
use super::*;
use crate::fonts::{self, LOG, Style};
use std::collections::{BTreeMap, BTreeSet};

type Key = (Option<Style>, u16, String);

#[test]
fn every_signed_station_name_is_baked() {
    let catalog = Route::catalog();
    let names: BTreeSet<&str> = catalog
        .iter()
        .flat_map(|r| r.stops.iter().map(|s| s.name.as_str()))
        .collect();
    // Every station-style label the scenery draws, and where.
    let mut seen: BTreeMap<Key, (bool, BTreeSet<String>)> = BTreeMap::new();
    for route in &catalog {
        for stop in &route.stops {
            LOG.with_borrow_mut(Vec::clear);
            station(&mut Mesh::default(), route, stop);
            for (style, size, text, hit) in LOG.take() {
                let entry = seen.entry((style, (size * 4.) as u16, text)).or_default();
                entry.0 |= hit;
                entry.1.insert(format!("{}/{}", route.code, stop.code));
            }
        }
    }
    let requested: BTreeSet<_> = fonts::requested()
        .map(|(s, z, t)| (Some(s), (z * 4.) as u16, t.to_owned()))
        .chain(
            fonts::requested_leds()
                .iter()
                .map(|t| (None, 0, t.to_string())),
        )
        .collect();
    let mut hits = 0;
    let mut other = BTreeSet::new();
    let mut unselected = Vec::new();
    let mut lacking = Vec::new();
    for (key, (hit, at)) in &seen {
        if *hit {
            hits += 1;
        } else if !names.contains(key.2.as_str()) {
            other.insert(key.2.as_str());
        } else if requested.contains(key) {
            // Selected, but the local face lacks a syllable (or is absent).
            lacking.push(format!("{key:?}"));
        } else {
            unselected.push(format!("{key:?} at {at:?}"));
        }
    }
    let drawn: BTreeSet<_> = seen.iter().filter(|e| e.1.0).map(|e| e.0).collect();
    let idle: Vec<_> = requested.iter().filter(|k| !drawn.contains(k)).collect();
    println!(
        "station art: {hits} labels drawn from artwork; {} selected but not drawn by station(): {idle:?}\n\
         selected, run-time fallback: {lacking:?}\nnon-name texts at run time: {}",
        idle.len(),
        other.len(),
    );
    // A station name drawn in a signage face must have been selected at
    // build time; texts other than names never are.
    assert!(
        unselected.is_empty(),
        "not selected at build time:\n{}",
        unselected.join("\n")
    );
}
