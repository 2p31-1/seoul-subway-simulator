//! Sindorim: shared cycles left outside their racks beside the kerb, one or
//! two together, and many more cycles than elsewhere.
use super::*;
use crate::scene::props::street_kr::Street;

pub(super) const RULE: Rule = Rule { station: "신도림", host: Host::Kerb(40.), share: 0.4, beside: 3.4, half: [0.95, 0.65], draw };

fn draw(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let quarter = js::PI / 2.;
    let count = if chance(seed, 11, 0.35) { 2 } else { 1 };
    for i in 0..count {
        let z = if count == 1 { -0.1 } else { -0.32 + 0.64 * f64::from(i) };
        // Some look the other way. Two together have no room to stand askew.
        let way = if chance(seed, 46 + i, 0.4) { -quarter } else { quarter };
        let turn = if count == 1 { sway(seed, 45, 0.05) } else { 0. };
        model(b, f.at(0., 0., z), yaw + way + turn, seed + i, lod, Street::Cycle);
    }
}
