//! Where the props of the street stand. The models are in `street_kr`, and the
//! hosts (roads, poles) only call in here with the site they have built.
//! Positions are estimates from the habits seen in street photographs, not
//! surveyed objects.
use super::{Batch, Lod, Vector3, add_detail, v3};
use crate::js;
use crate::scene::subway_entrances::entrances;
use std::sync::LazyLock;

mod kerb;
mod pole;
mod shop;
mod track;
pub(crate) use kerb::along;
pub(crate) use pole::dress;
pub(crate) use shop::{Wall, front};
pub(crate) use track::{curve_post, point_machine, shoulder, siding_stop, speed_post};

/// Stations whose surroundings are dressed so far, and how far from an exit.
const STATIONS: [&str; 2] = ["한양대", "용산"];
const REACH: f64 = 350.;

/// Whether the props are laid out around this place.
fn covered(p: Vector3) -> bool {
    static EXITS: LazyLock<Vec<[f64; 2]>> =
        LazyLock::new(|| entrances().filter(|e| STATIONS.contains(&e.station)).map(|e| [e.x, e.z]).collect());
    EXITS.iter().any(|[x, z]| js::hypot(&[p.x - x, p.z - z]) < REACH)
}

/// The same number for the same place, whatever is built around it.
fn seed(p: Vector3) -> u32 {
    let [x, z] = [p.x, p.z].map(|v| js::round(v * 10.) as i64 as u32);
    let n = x.wrapping_mul(0x9e37_79b1) ^ z.wrapping_mul(0x85eb_ca77);
    (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d) >> 8
}

#[cfg(test)]
mod tests;
