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
    /// At the back of the narrow pavement of streets of 6 to 9 m, behind the
    /// people, who walk 0.9 m from the edge.
    Back,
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
/// The rule for the lamp of a pavement, with its seed, and where the object
/// stands: the way along the street and from the edge. Trees and refuse leave
/// it free.
fn kerb_place(walk: &Side<'_>) -> Option<(&'static Rule, u32, f64, f64)> {
    if walk.footpath || !walk.lamp_at.is_finite() {
        return None;
    }
    let lamp = (walk.at)(walk.lamp_at, walk.edge, 0.);
    let r = rule(lamp, |h| match h {
        Host::Kerb(w) => walk.side > 2. && walk.width < w,
        Host::Back => walk.side < 2. && (6. ..9.).contains(&walk.width),
        Host::Pole => false,
    })?;
    let seed = seed(lamp);
    if !chance(seed, 10, r.share) {
        return None;
    }
    let half = r.half[0];
    // A deep one keeps 0.15 m from the road, so that the road is clear of it.
    let q = if r.host == Host::Back { walk.side - 0.24 } else { js::max(KERB, r.half[1] + 0.15) };
    // Heaps stand 1.3 m from the lamp and take 0.95 m to each side of that.
    let free = |t: f64| {
        t - half > walk.from
            && t + half < walk.to
            && js::abs(t - walk.crossing_at) > 3.4 + half
            && !(walk.blocked)(t, half + 0.3)
            && [-half, 0., half].iter().all(|d| (walk.clear)((walk.at)(t + d, walk.edge + walk.sign * q, 0.), r.half[1] + 0.1))
    };
    let t = [r.beside, -r.beside].map(|s| walk.lamp_at + s).into_iter().find(|t| free(*t))?;
    Some((r, seed, t, q))
}
/// The middle of that object along the street and half its length, for the
/// trees, which are planted first.
pub(crate) fn kerb_room(walk: &Side<'_>) -> Option<[f64; 2]> {
    kerb_place(walk).map(|(r, _, t, _)| [t, r.half[0]])
}
/// On a pavement beside a lamp, on the side away from the refuse if there is
/// any. `height` is that of the paving over the road.
pub(super) fn by_kerb(b: &Batch, walk: &Side<'_>, height: f64) {
    let Some((r, seed, t, q)) = kerb_place(walk) else { return };
    let p = (walk.at)(t, walk.edge + walk.sign * q, height);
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
