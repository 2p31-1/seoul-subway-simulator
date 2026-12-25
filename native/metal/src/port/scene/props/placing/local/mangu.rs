//! Mangu: a yellow pipe barrier with a cone, as at the mouth of the market
//! street. That is more than 350 m from the station and no photograph shows
//! the lanes nearby, so it is rare here.
use super::sangbong::cone;
use super::*;
use crate::scene::props::street_kr::Street;

pub(super) const RULE: Rule = Rule { station: "망우", host: Host::Pole, share: 0.15, beside: 1.75, half: [1.05, 0.3], draw };

fn draw(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    model(b, f.at(-0.35, 0., 0.), yaw, seed, lod, Street::Barrier);
    mesh_of("parking cone", lod, cone).put(b, f.at(0.8, 0., 0.), yaw);
}
