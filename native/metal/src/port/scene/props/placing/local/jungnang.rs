//! Jungnang: the low lamps with a wide hood of the market streets, between
//! the ordinary ones. Photographs have them 15 to 20 m apart.
use super::*;
use crate::scene::props::street_kr::Street;

pub(super) const RULE: Rule = Rule { station: "중랑", host: Host::Kerb(9.), share: 0.8, beside: 9., half: [0.3, 0.3], draw };

fn draw(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    model(b, p, yaw, seed, lod, Street::LampHood);
}
