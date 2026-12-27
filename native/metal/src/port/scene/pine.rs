//! 철길 옆 소나무 한 그루.
use super::avenue_trees;
use super::props::trees_kr::Species;
use super::geometry::{Batch, Random, tint};
use super::seoul_facades::{BARK, CROWNS, FOLIAGE};
use crate::geom::{Matrix4, v3};
use crate::js::PI;

// A Korean pine by the railway: a bare trunk, then crowns that grow narrower
// upwards with gaps between them, and a thin leader above the last one.
// Cab view NRUz2h4sTOs 00:06 to 00:29. The proportions are estimates.
const TONES: [u32; 4] = [0x7d9a86, 0x6f8f78, 0x8aa08a, 0x64826e];
/// Foot, height and width of each crown, as shares of the tree.
const TIERS: [[f64; 3]; 3] = [[0.04, 0.5, 0.8], [0.34, 0.42, 0.55], [0.6, 0.4, 0.36]];

pub fn pine(b: &Batch, x: f64, y: f64, z: f64, height: f64, rng: &Random) {
    if b.kit.has(avenue_trees::WOOD) {
        // 뒤에 오는 것들의 자리가 그대로이도록 아래의 그림판과 같은 수를 쓴다.
        let chance: [f64; 18] = std::array::from_fn(|_| rng.next());
        avenue_trees::stand(b, Species::Pine, v3(x, y, z), [height * (0.58 + 0.16 * chance[2]), height, 1.], [chance[0], chance[1]]);
        return;
    }
    let tone = TONES[(rng.next() * 4.) as usize];
    let tone = tint(tone, 0.5 + rng.next() * 0.3);
    let lean = (rng.next() - 0.5) * height * 0.06;
    for [foot, tall, wide] in TIERS {
        let reach = height * wide * (0.8 + rng.next() * 0.45);
        let mut matrix = Matrix4::new();
        matrix.make_rotation_y(rng.next() * PI);
        matrix.scale(v3(reach, height * tall, reach * 0.95));
        let px = x + lean * foot + (rng.next() - 0.5) * height * 0.05;
        let pz = z + (rng.next() - 0.5) * height * 0.05;
        matrix.set_position(px, y + height * foot, pz);
        b.add(&CROWNS[if rng.next() < 0.6 { 0 } else { 2 }], FOLIAGE, &matrix, tone);
    }
    if b.kit.has(BARK) {
        b.rod(BARK, v3(x, y - 0.5, z), v3(x + lean * 0.7, y + height * 0.74, z), height * 0.011, 0x4d4238, 0.);
    }
}
