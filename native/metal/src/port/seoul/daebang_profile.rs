//! src/seoul/daebang-profile.ts
use crate::course::TrackStop;
use crate::js;
use crate::lines::{Dir, Line};

// The Gyeongbu main pair (Seoul expresses and long-distance trains) runs
// west of the four Line 1 tracks as far as Noryangjin and east of them from
// Daebang. OSM ways 313919150/1 (tunnel, layer -1) take it underneath,
// 175 m long. Rail levels are estimates: Daebang has its platforms on the
// second floor, while Singil is a ground-level station below its concourse.
pub const NORTH: [f64; 2] = [-4338.4, 5811.6];
pub const SOUTH: [f64; 2] = [-4505.5, 5864.6];
pub const UNDERPASS_LEVEL: f64 = 19.9;
const SINGIL_LEVEL: f64 = 22.3;

pub fn fit_daebang(
    line: &Line, dir: Dir, stops: &mut [TrackStop], profile: &mut Vec<[f64; 3]>, zones: &mut Vec<[f64; 3]>, path: &[[f64; 3]], main: bool,
) {
    let at = |code: &str| stops.iter().position(|s| line.stops[s.i].code == code);
    let (Some(noryangjin), Some(daebang), Some(singil)) = (at("136"), at("137"), at("138")) else { return };
    let mut set = |d: f64, y: f64| profile.iter_mut().find(|p| p[0] == d).expect("no level at the station")[1] = y;
    set(stops[singil].d, SINGIL_LEVEL);
    if !main {
        return;
    }
    set(stops[daebang].d, UNDERPASS_LEVEL);
    // Neither station has a platform on this pair.
    stops[daebang].absent = true;
    stops[singil].absent = true;
    let nearest = |[x, z]: [f64; 2]| {
        let (mut best, mut d) = (f64::INFINITY, 0.);
        if line.shared {
            // On the one map the path is that of the local pair, with a single vertex near both mouths.
            for pair in path.windows(2) {
                let ([a, b, from], [u, v, to]) = (pair[0], pair[1]);
                let (dx, dz) = (u - a, v - b);
                let l = dx * dx + dz * dz;
                let t = if l > 0. { js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / l)) } else { 0. };
                let (px, pz) = (a + dx * t - x, b + dz * t - z);
                let r = px * px + pz * pz;
                if r < best {
                    (best, d) = (r, from + (to - from) * t);
                }
            }
            return d;
        }
        for [u, v, s] in path {
            let r = (u - x) * (u - x) + (v - z) * (v - z);
            if r < best {
                (best, d) = (r, *s);
            }
        }
        d
    };
    let (north, south) = (nearest(NORTH), nearest(SOUTH));
    // Leave the level of the other four tracks beyond the shared Noryangjin
    // yard and be down before the north mouth.
    profile.extend([[stops[noryangjin].d + dir * 460., 26.1, 0.], [north - dir * 20., UNDERPASS_LEVEL, 0.]]);
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
    // The one map draws this stretch as open track, and the box around it by itself.
    if line.shared {
        return;
    }
    let (a, b) = (js::min(north, south), js::max(north, south));
    let i = zones.iter().rposition(|z| z[0] < a).expect("no zone before the underpass");
    let after = zones[i][2];
    zones.splice(i + 1..i + 1, [[a, 1., line.max], [b, 0., after]]);
}
