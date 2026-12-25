//! Where the props of the street stand. The models are in `street_kr`, and the
//! hosts (roads, poles) only call in here with the site they have built.
//! Positions are estimates from the habits seen in street photographs, not
//! surveyed objects.
use super::alley::{self, Alley};
use super::{Batch, Lod, Vector3, add_detail, v3};
use crate::js;
use crate::scene::subway_entrances::{at_entrance, entrances};
use std::sync::LazyLock;

mod foot;
mod kerb;
mod local;
pub(crate) mod platform;
mod pole;
mod shop;
mod surface;
mod track;
pub(crate) use foot::foot;
pub(crate) use kerb::{along, crossing};
pub(crate) use pole::{board, dress, jacket};
pub(crate) use shop::{Wall, front};
pub(crate) use surface::{drain, guide, lids, warn};
pub(crate) use track::{curve_post, point_machine, shoulder, siding_stop, speed_post};

/// A station whose surroundings are dressed. The numbers are estimates from
/// photographs of its streets (props.md), 1 being the common amount.
struct Site {
    station: &'static str,
    /// Bundles of telecom cable on the poles.
    cables: f64,
    /// Heaps of refuse, and the share of them that are food waste bins.
    refuse: f64,
    bins: f64,
    /// Posts at the ends of the crossings.
    posts: f64,
}
const fn site_of(station: &'static str, cables: f64, refuse: f64, bins: f64, posts: f64) -> Site {
    Site { station, cables, refuse, bins, posts }
}
static SITES: [Site; 10] = [
    site_of("한양대", 0.7, 0.8, 0.15, 1.),
    site_of("용산", 0.6, 0.6, 0.4, 1.3),
    // Walls and hedges of apartments. Wheeled bins at the market.
    site_of("이촌", 0.4, 0.3, 0.5, 0.3),
    // Restaurant lanes with tangled lines.
    site_of("왕십리", 1.3, 1., 0.15, 1.3),
    site_of("청량리", 1., 1., 0.15, 1.),
    // Ironworks, not restaurants.
    site_of("신도림", 1.2, 0.3, 0., 0.8),
    site_of("상봉", 1.3, 1., 0.15, 0.6),
    // No photographs of the lanes. As at Sangbong, a little less.
    site_of("망우", 1.2, 0.8, 0.15, 0.6),
    site_of("중랑", 1.1, 0.9, 0.15, 1.),
    // Pajeon lane.
    site_of("회기", 1.4, 1.5, 0.4, 0.4),
];
/// How far from an exit.
const REACH: f64 = 350.;

/// The station with the nearest exit, if the props are laid out around here.
fn site(p: Vector3) -> Option<&'static Site> {
    static EXITS: LazyLock<Vec<([f64; 2], &Site)>> = LazyLock::new(|| {
        entrances().filter_map(|e| Some(([e.x, e.z], SITES.iter().find(|s| s.station == e.station)?))).collect()
    });
    let far = |[x, z]: [f64; 2]| js::hypot(&[p.x - x, p.z - z]);
    let near = EXITS.iter().map(|(at, site)| (far(*at), *site)).filter(|(d, _)| *d < REACH);
    near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, site)| site)
}
fn covered(p: Vector3) -> bool {
    site(p).is_some()
}

/// Meters, condensers, pots and bags of one house, about `center`. A tile of
/// the town does not know how far away it is seen and takes the plain forms.
/// Around the stations of the list they are drawn closely instead.
pub(crate) fn at_house(b: &Batch, center: Vector3, things: &[(Vector3, f64, u32, Alley)]) {
    let draw = |b: &Batch, lod: Lod| {
        for &(p, yaw, seed, kind) in things {
            alley::model(b, p, yaw, seed, lod, kind);
        }
    };
    if things.is_empty() {
    } else if covered(center) {
        add_detail(b, center, "House fittings", draw);
    } else {
        draw(b, Lod::Mid);
    }
}

/// The same number for the same place, whatever is built around it.
fn seed(p: Vector3) -> u32 {
    let [x, z] = [p.x, p.z].map(|v| js::round(v * 10.) as i64 as u32);
    let n = x.wrapping_mul(0x9e37_79b1) ^ z.wrapping_mul(0x85eb_ca77);
    (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d) >> 8
}

/// Draws a share `p` of the seeds. Another `salt` draws them anew.
fn chance(seed: u32, salt: u32, p: f64) -> bool {
    let n = (seed ^ salt.wrapping_mul(0x9e37_79b1)).wrapping_mul(0x85eb_ca6b);
    f64::from((n ^ (n >> 13)).wrapping_mul(0xc2b2_ae35) >> 16) < p * 65536.
}

#[cfg(test)]
mod tests;
