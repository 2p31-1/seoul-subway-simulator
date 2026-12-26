//! Ticket halls whose floor changes colour at the gates. Yangpyeong is grey
//! outside them (photograph 29825) and ochre inside, with dark fields and a few
//! pale slabs (29826). That the change falls on the line of the gates is read
//! from what stands in the two photographs; the places of the fields are an
//! estimate.
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;

const DARK: u32 = 0x5d5a5e;
const PALE: u32 = 0xd6c4ab;
/// Fields in metres from the start of each 7.2 m of floor and from the left
/// wall: distance, side, length, width.
const FIELDS: [([f64; 4], u32); 6] = [
    ([0.6, 1.2, 0.6, 0.6], DARK),
    ([1.2, 1.8, 0.6, 0.6], DARK),
    ([1.8, 3.6, 0.6, 1.2], PALE),
    ([3., 5.4, 1.8, 2.4], DARK),
    ([4.8, 0.6, 1.8, 1.2], DARK),
    ([5.4, 3.6, 0.6, 0.6], PALE),
];

/// Colour of the floor inside the gates.
pub fn inner_floor(route: &str, id: &str) -> Option<u32> {
    matches!((route, id), ("K5" | "K5M", "522")).then_some(0xb6966b)
}
/// Fields between the stairs and the gates.
pub fn inner_fields(b: &Batch, hall: &Hall, landing: f64, stone: Mat, slabs: f64) {
    let &Hall { y, gate, left, right, .. } = hall;
    let [from, to] = [landing + 0.6, gate - 1.4];
    for d in js::upto(from, to, 7.2) {
        for x in js::upto(left + 0.4, right - 0.4, 8.4) {
            for ([u, v, long, wide], color) in FIELDS {
                let (u, v) = (d + u, x + v);
                if u + long <= to && v + wide <= right - 0.4 {
                    b.sweep(stone, u, u + long, &[P(v, y + 0.004), P(v + wide, y + 0.004)], color, slabs, 3.2);
                }
            }
        }
    }
}
