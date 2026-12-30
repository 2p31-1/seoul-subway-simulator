//! Where the props of the street stand. The models are in `street_kr`, and the
//! hosts (roads, poles) only call in here with the site they have built.
//! Positions are estimates from the habits seen in street photographs, not
//! surveyed objects.
use super::alley::{self, Alley};
use super::weathered::{add_dry, add_open};
use super::{Batch, Lod, Vector3, add_detail, v3};
use crate::js;
use crate::material::WEB_LOOK;
use crate::scene::subway_entrances::at_entrance;
#[cfg(test)]
use crate::scene::subway_entrances::entrances;

mod barred_railing;
mod braced_railing;
mod brown_railing;
mod channel;
mod chuncheon;
mod clipped;
mod cross_railing;
mod crossing;
mod crossing_motion;
mod cut_fence;
#[cfg(test)]
mod cut_out;
mod cycles;
mod deck_cases;
mod distance;
mod foot;
mod foot_room;
mod forecourt;
mod four_roads;
mod guideway;
mod jungnang;
#[cfg(test)]
mod kept;
mod kerb;
mod left_cycles;
mod lineside;
mod local;
mod loose;
mod mast;
mod mast_plate;
#[cfg(test)]
mod masts_room;
#[cfg(test)]
mod off_the_piers;
#[cfg(test)]
mod off_the_rails;
mod pale_kerb;
mod paving;
mod pier_feet;
mod pier_walk;
mod plate_girder;
pub(crate) mod platform;
mod pole;
mod portal_faces;
mod railing;
mod railing_parts;
#[cfg(test)]
mod seated;
pub(crate) mod seobinggo;
#[cfg(test)]
mod shared_ground;
mod shop;
mod sites;
mod sites_b;
mod sites_fittings;
mod sites_gyeongui;
mod sites_l1;
mod sites_left;
mod sites_metro;
mod sites_metro_b;
mod sites_metro_c;
mod sites_metro_d;
mod sites_metro_e;
mod sites_metro_f;
mod sites_metro_g;
mod sites_metro_h;
mod sites_more;
mod sites_outer;
mod sites_rest;
mod sites_street;
mod sites_suin;
mod sites_turned;
mod sites_under;
mod sites_viaduct;
mod sites_viaduct_b;
mod surface;
mod taxi;
mod track;
mod track_end;
mod track_gear;
mod twin_railing;
mod under_between;
mod under_viaduct;
mod unlike;
mod verge;
mod viaduct;
mod walk_steps;
mod wash_house;
mod water_towers;
#[cfg(test)]
mod whole_trees;
mod yanghwa;
mod yard;
#[cfg(test)]
use sites::listed;
use loose::{askew, sway};
use sites::nearest as site;
/// The top of the paving that the exits around `e` lay, for what `forecourt_kr` puts there.
pub(super) fn exit_paving(b: &Batch, land: &dyn crate::scene::land::Land, e: &crate::scene::subway_entrances::Entry) -> impl Fn(f64, f64) -> Option<f64> + use<> {
    let laid = paving::Aprons::around(b, land, e);
    move |x, z| laid.top(x, z)
}
pub(crate) use barred_railing::{barred_parts, barred_railing};
pub(crate) use braced_railing::braced_railing;
pub(crate) use brown_railing::brown_railing;
pub(crate) use chuncheon::{chuncheon_ground, chuncheon_square};
pub(crate) use clipped::clipped_shrubs;
pub(crate) use cross_railing::open_railing;
pub(crate) use crossing::level_crossing;
pub(crate) use crossing_motion::CrossingBarriers;
#[cfg(test)]
pub(crate) use cut_fence::fence_at;
pub(crate) use cut_fence::{cut_fence, cut_fenced, slope_fence};
pub(crate) use deck_cases::deck_cases;
pub(crate) use distance::{LOW_PLATE, distance_places, distance_post, low_plates, off_bush};
pub(crate) use foot::foot;
pub(crate) use forecourt::{LowRoof, low_roofs, square, street_doors, taken};
pub(crate) use guideway::guideway_things;
pub(crate) use jungnang::{jungnang_ground, jungnang_paths};
pub(crate) use kerb::{along, crossing, on_crossing};
pub(crate) use lineside::{crossing_head, crossing_signs, grass_in_cases, scrub_cases};
pub(crate) use local::kerb_room;
pub(crate) use mast::mast_fittings;
pub(crate) use mast_plate::{blue_headed, mast_plates, plate_side, warned};
pub(crate) use pale_kerb::pale_kerb;
#[cfg(test)]
pub(crate) use pale_kerb::strip_at;
pub(crate) use paving::{Paving, paving};
pub(crate) use pier_feet::{guideway_foot, in_columns, storey_feet};
pub(crate) use pier_walk::{over_walk, set_walk};
pub(crate) use pole::{board, dress, jacket};
pub(crate) use portal_faces::{front_reach, mouth_shelter, portal_faced, portal_faces};
pub(crate) use railing::bowed_railing;
pub(crate) use shop::{Wall, front, open_front};
pub(crate) use railing_parts::{POSTS, THIN, thinned, two_forms};
pub(crate) use surface::{drain, guide, lids, on_strip, warn};
pub(crate) use track::{curve_post, ducted, point_machine, shoulder, siding_stop, speed_post};
pub(crate) use track_end::{incheon_stop, stones_before, track_ends};
pub(crate) use track_gear::{gear, gear_beside, lay, replaced, starting_coils};
pub(crate) use twin_railing::twin_railing;
pub(crate) use under_between::{under_between, under_between_ground};
pub(crate) use under_viaduct::{changdong_island, gojan_railway_park, under_viaduct_ground};
pub(crate) use verge::{toe_drain, wall_door, wall_trough};
pub(crate) use viaduct::{ROUND, arch, junction_bent, pier, round_color, round_pier};
pub(crate) use walk_steps::walk_steps;
pub(crate) use water_towers::{WATER_TOWERS, water_towers};
pub(crate) use yanghwa::{yanghwa_ground, yanghwa_parking};
// Called from the turnouts of the other lane once both are together.
#[allow(unused_imports)]
pub(crate) use yard::clearance;
pub(crate) use yard::ring_masts;
pub(crate) use yard::heap_stop;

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
/// How far from an exit.
const REACH: f64 = 350.;

fn covered(p: Vector3) -> bool {
    site(p).is_some()
}

/// Meters, condensers, pots and bags of one house, about `center`. A tile of
/// the town does not know how far away it is seen and takes the plain forms.
/// Around the stations of the list they are drawn closely instead.
pub(crate) fn at_house(b: &Batch, center: Vector3, things: &[(Vector3, f64, u32, Alley)]) {
    let draw = |b: &Batch, lod: Lod| {
        for &(p, yaw, seed, kind) in things {
            let placed = if WEB_LOOK { Some((p, yaw, seed)) } else { loose::house(p, yaw, seed, kind) };
            if let Some((p, yaw, seed)) = placed {
                alley::model(b, p, yaw, seed, lod, kind);
            }
        }
    };
    if things.is_empty() {
    } else if covered(center) {
        add_open(b, center, "House fittings", draw);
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

/// Where the seed falls between 0 and 1. Another `salt` draws it anew.
fn share(seed: u32, salt: u32) -> f64 {
    let n = (seed ^ salt.wrapping_mul(0x9e37_79b1)).wrapping_mul(0x85eb_ca6b);
    f64::from((n ^ (n >> 13)).wrapping_mul(0xc2b2_ae35) >> 16) / 65536.
}
/// Draws a share `p` of the seeds.
fn chance(seed: u32, salt: u32, p: f64) -> bool {
    share(seed, salt) < p
}

#[cfg(test)]
mod tests;
