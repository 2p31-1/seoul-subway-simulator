//! The place where the circle of Line 2 closes. Distances start again there,
//! so what stands around the viewer is built under its other distances before
//! the train or the viewer gets there, and put on screen in one frame.
use super::stream::{Change, SECTION, Stream};
use super::work::{Key, Piece};
use crate::course::Course;
use std::collections::HashSet;

/// How long before the seam the building starts: for a train, and for
/// somebody in the air. Somebody on foot goes round it further on.
const TRAIN: f64 = 650.;
const AIR: f64 = 400.;
const FOOT: f64 = -105.;
/// Whoever flies or walks past an end of the circle by this much goes on from
/// its other end.
pub const PAST: f64 = 170.;

/// Who comes to the seam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Viewer {
    /// The train stops there and goes on.
    Train { flying: bool },
    Air,
    Foot,
}

#[derive(Default)]
pub struct Seam {
    /// The place beyond the seam that is being built for.
    beyond: Option<f64>,
    keys: HashSet<Key>,
    pieces: Vec<(Key, Piece)>,
    /// Where the viewer was in the last frame.
    last: Option<f64>,
}
impl Seam {
    /// Where a viewer at `d` will be after the seam, when that is near.
    pub fn ahead(c: &Course, d: f64, viewer: Viewer) -> Option<f64> {
        if !c.closed_circuit() {
            return None;
        }
        match viewer {
            Viewer::Train { .. } => (d > c.length - TRAIN).then_some(0.),
            Viewer::Air | Viewer::Foot => {
                let reach = if viewer == Viewer::Air { AIR } else { FOOT };
                if d > c.length - reach {
                    Some(PAST)
                } else {
                    (d < reach).then_some(c.length - PAST)
                }
            }
        }
    }
    /// Whether the viewer has come round since the last frame.
    pub fn passed(&mut self, c: &Course, d: f64) -> bool {
        let last = self.last.replace(d);
        c.closed_circuit() && last.is_some_and(|last| ((d - last).abs() - c.length).abs() < 100.)
    }
    /// What to ask for now, for a viewer who will be at `to`.
    pub fn expect(&mut self, c: &Course, to: f64, flying: bool) -> Vec<Key> {
        if self.beyond == Some(to) {
            return vec![];
        }
        self.beyond = Some(to);
        // The train may stop on either side of the seam.
        let mut around = Stream::default();
        let changes = [to - SECTION / 2., to + SECTION / 2.].map(|d| around.update(c, d, flying));
        let keys: Vec<Key> = changes.iter().flatten().flat_map(added).filter(|k| !self.keys.contains(k)).collect();
        self.keys.extend(&keys);
        keys
    }
    pub fn expects(&self) -> Option<f64> {
        self.beyond
    }
    /// Whether this was asked for by `expect`.
    pub fn holds(&self, key: &Key) -> bool {
        self.keys.contains(key)
    }
    pub fn keep(&mut self, key: Key, piece: Piece) {
        self.pieces.push((key, piece));
    }
    /// Everything asked for so far, and what of it has been built.
    pub fn take(&mut self) -> (HashSet<Key>, Vec<(Key, Piece)>) {
        self.beyond = None;
        (std::mem::take(&mut self.keys), std::mem::take(&mut self.pieces))
    }
}
/// The keys of what a change adds.
pub fn added(change: &Change) -> impl Iterator<Item = Key> + '_ {
    change.add_sections.iter().map(|i| Key::Section(*i)).chain(change.add_stations.iter().map(|i| Key::Station(*i)))
}
