//! Jungnang: low lamps with a wide hood. Two stand at the wall of the station
//! to either side of exit 1, at the back of the narrow pavement (#3694, one of
//! them in #27015). That more of them stand along the streets around, between
//! the ordinary ones, is an estimate.
use super::*;
use crate::scene::props::street_kr::Street;

pub(super) const RULE: Rule = Rule { station: "중랑", host: Host::Back, share: 0.8, beside: 9., half: [0.3, 0.3], draw };

fn draw(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    model(b, p, yaw, seed, lod, Street::LampHood);
}
