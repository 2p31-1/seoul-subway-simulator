//! Things that the photographs show around one station and not around the
//! others. Each station has a file with its models and one rule. How often
//! they stand is an estimate, and the objects are not surveyed ones.
use super::super::form::Form;
use super::super::street_kr::{model, mesh_of};
use super::super::Frame;
use super::*;
use crate::scene::street_walkers::Side;

mod cheongnyangni;
mod hoegi;
mod ichon;
mod jungnang;
mod mangu;
mod oksu;
mod sangbong;
mod sindorim;
mod wangsimni;

/// Where an object is put.
#[derive(Clone, Copy, PartialEq)]
enum Host {
    /// Beside a pole of a back street, across from the refuse.
    Pole,
    /// Between the kerb and the tactile strip, on streets up to this width.
    Kerb(f64),
}
struct Rule {
    station: &'static str,
    host: Host,
    /// The share of the poles, or of the street lamps.
    share: f64,
    /// From the pole or the lamp to the middle of the object.
    beside: f64,
    /// Half its length along the street and half its depth.
    half: [f64; 2],
    draw: fn(&Batch, Vector3, f64, u32, Lod),
}
static RULES: &[Rule] = &[
    cheongnyangni::RULE,
    hoegi::RULE,
    ichon::RULE,
    jungnang::RULE,
    mangu::RULE,
    oksu::RULE,
    sangbong::RULE,
    sindorim::RULE,
    wangsimni::RULE,
];
/// Middle of the space in front of the tactile strip, 1.475 m from the edge.
const KERB: f64 = 0.7;

fn rule(p: Vector3, host: impl Fn(Host) -> bool) -> Option<&'static Rule> {
    #[cfg(test)]
    if super::super::BARE.get() {
        return None;
    }
    let site = site(p)?;
    RULES.iter().find(|r| r.station == site.station && host(r.host))
}
/// `free(s, half)`: room for something `s` from the pole. `put` gives the
/// ground there and the turn that faces the street. True if it stands.
pub(super) fn by_pole(b: &Batch, pole: Vector3, taken: Option<f64>, free: &dyn Fn(f64, [f64; 2]) -> bool, put: &dyn Fn(f64) -> (Vector3, f64)) -> bool {
    let Some(r) = rule(pole, |h| h == Host::Pole) else { return false };
    let seed = seed(pole);
    if !chance(seed, 9, r.share) {
        return false;
    }
    let first = if seed & 4 == 0 { r.beside } else { -r.beside };
    let sides = [first, -first].into_iter().filter(|s| taken.is_none_or(|t| t * s < 0.));
    let Some(s) = sides.into_iter().find(|s| free(*s, r.half)) else { return false };
    let (p, yaw) = put(s);
    add_detail(b, p, "Local street things", |b, lod: Lod| (r.draw)(b, p, yaw, seed, lod));
    true
}
/// On a pavement beside a lamp, on the side away from the refuse if there is
/// any. `height` is that of the paving over the road.
pub(super) fn by_kerb(b: &Batch, walk: &Side<'_>, height: f64) {
    if walk.footpath || walk.side <= 2. || !walk.lamp_at.is_finite() {
        return;
    }
    let lamp = (walk.at)(walk.lamp_at, walk.edge, 0.);
    let Some(r) = rule(lamp, |h| matches!(h, Host::Kerb(w) if walk.width < w)) else { return };
    let seed = seed(lamp);
    if !chance(seed, 10, r.share) {
        return;
    }
    let half = r.half[0];
    // Heaps stand 1.3 m from the lamp and take 0.95 m to each side of that.
    let free = |t: f64| {
        t - half > walk.from
            && t + half < walk.to
            && js::abs(t - walk.crossing_at) > 3.4 + half
            && !(walk.blocked)(t, half + 0.3)
            && [-half, 0., half].iter().all(|d| (walk.clear)((walk.at)(t + d, walk.edge + walk.sign * KERB, 0.), r.half[1] + 0.1))
    };
    let Some(t) = [r.beside, -r.beside].map(|s| walk.lamp_at + s).into_iter().find(|t| free(*t)) else { return };
    let p = (walk.at)(t, walk.edge + walk.sign * KERB, height);
    let road = (walk.at)(t, walk.edge, height);
    let yaw = js::atan2(road.x - p.x, road.z - p.z);
    add_detail(b, p, "Local street things", |b, lod: Lod| (r.draw)(b, p, yaw, seed, lod));
}

/// The object must fit the room its rule asks for.
#[cfg(test)]
pub(super) fn each(mut check: impl FnMut(&'static str, [f64; 2], &dyn Fn(&Batch, u32, Lod))) {
    for r in RULES {
        check(r.station, r.half, &|b, seed, lod| (r.draw)(b, v3(0., 0., 0.), 0., seed, lod));
    }
}
