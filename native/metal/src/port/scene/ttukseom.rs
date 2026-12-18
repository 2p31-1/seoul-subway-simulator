//! src/scene/ttukseom.ts
use crate::js;
use crate::lines::{mix, smoothstep};
use std::sync::LazyLock;

// The 64 m raster includes the top of the ramps as well as the water.
// Lower the park below the ramps, keeping the bank, the swimming pools
// and the riverside plaza on a common terrace. Its height is an estimate.
pub fn ttukseom_ground(x: f64, z: f64, h: f64, shore: f64) -> f64 {
    if x < 7000. || x > 8450. || z < 3620. || z > 4340. || shore <= 8. || !shore.is_finite() {
        return h;
    }
    // Start the fall to the terrace at the park access lane, not at the
    // expressway. Otherwise a five-metre air gap opens below road 85960686.
    let north = 3659. + (x - 7100.) * 0.302;
    let inside = smoothstep(7000., 7190., x)
        * (1. - smoothstep(8260., 8450., x))
        * smoothstep(north, north + 45., z)
        * (1. - smoothstep(246., 298., shore));
    let rise = js::min(1., (shore - 8.) / 22.);
    mix(h, 6.5 + 3.5 * rise, inside)
}
// The bank facing follows the open water edge of OSM relation 152336.
// Keep the lower paved promenade inside this line, away from the ferries.
const BANK: &[[f64; 2]] = &[
    [7140., 3720.2],
    [7397., 3890.9],
    [7419.7, 3901.5],
    [7598.8, 4004.4],
    [7653.2, 4030.8],
    [7741.5, 4068.],
    [7779.3, 4088.4],
    [8029.2, 4180.4],
    [8142.4, 4214.3],
    [8314.4, 4258.1],
    [8360., 4268.6],
];
// Western part of OSM park 172203046, trimmed to the photographed
// bank. Some WorldCover crop pixels here would add paddy embankments.
static LAWN: LazyLock<Vec<[f64; 2]>> = LazyLock::new(|| {
    let mut line = vec![
        [7141., 3716.],
        [7177., 3640.],
        [7447., 3744.],
        [7561., 3783.],
        [7711., 3835.],
        [7767., 3836.],
        [7850., 3871.],
        [8031., 3932.],
        [8116., 3965.],
        [8197., 3981.],
        [8360., 4039.],
    ];
    line.extend(BANK.iter().rev().map(|[x, z]| [*x, z - 3.]));
    line
});
pub fn ttukseom_park(x: f64, z: f64) -> bool {
    if x < 7140. || x > 8360. || z < 3640. || z > 4266. {
        return false;
    }
    let lawn = &*LAWN;
    let mut inside = false;
    let mut j = lawn.len() - 1;
    for i in 0..lawn.len() {
        let [a, b] = lawn[i];
        let [u, w] = lawn[j];
        if (b > z) != (w > z) && x < a + (z - b) * (u - a) / (w - b) {
            inside = !inside;
        }
        j = i;
    }
    inside
}
// The general cover raster marks a few of these basins as grass. Leave
// deliberate tree pits to planting() and keep automatic shrubs off paving.
pub fn ttukseom_paved(x: f64, z: f64) -> bool {
    if x < 7728. || x > 8182. || z < 3860. || z > 4208. {
        return false;
    }
    if (8060. ..=8162.).contains(&x) && (3996. ..=4184.).contains(&z) {
        return true;
    }
    if (7818. ..=7855.).contains(&x) && (4071. ..=4107.).contains(&z) {
        return true;
    }
    let east = x - 7837. + (z - 3950.) * 0.38;
    let south = z - 3950. - (x - 7837.) * 0.38;
    (-63. ..=195.).contains(&east) && (-9. ..=133.).contains(&south)
}
