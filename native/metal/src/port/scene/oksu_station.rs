//! src/scene/oksu-station.ts
use crate::course::Course;
use crate::js;
use crate::lines::smoothstep;

// Centre points sampled from the two running alignments. The outer
// approaches blend into background tracks. Dongho Bridge takes over
// at [3535.4,2807]. The active route always uses its own profile.
const UPPER: &[[f64; 3]] = &[
    [3420., 2367.8, 24.98],
    [3421.6, 2388.8, 25.28],
    [3424.8, 2428.6, 25.85],
    [3428., 2468.5, 26.42],
    [3431.5, 2508.3, 26.99],
    [3435.7, 2543., 27.47],
    [3440.7, 2572.4, 27.72],
    [3446.8, 2601.7, 27.79],
    [3453.8, 2625.5, 27.79],
    [3459.8, 2644.6, 27.79],
    [3466.2, 2663.4, 27.79],
    [3473.2, 2682.1, 27.79],
    [3480.4, 2700.8, 27.79],
    [3488.4, 2718.9, 27.79],
    [3497.5, 2736.6, 27.79],
    [3506.8, 2754.3, 27.79],
    [3516.1, 2772., 27.79],
    [3528., 2794., 27.79],
    [3535.4, 2807., 27.78],
];
const LOWER: &[[f64; 3]] = &[
    [3314., 3227.65, 10.8],
    [3340.7, 3173., 12.1],
    [3375.9, 3101.2, 14.25],
    [3393.8, 3065.5, 15.18],
    [3412.5, 3030.2, 15.85],
    [3432.6, 2995.8, 16.08],
    [3455.7, 2963.5, 16.17],
    [3475.3, 2941.1, 16.13],
    [3495.9, 2919.4, 16.11],
    [3517.4, 2898.7, 16.1],
    [3532.5, 2885.6, 16.1],
    [3551.7, 2869.7, 16.1],
    [3571.3, 2854.2, 16.1],
    [3586.9, 2841.7, 16.1],
    [3618.2, 2816.7, 16.1],
    [3641.6, 2798., 16.1],
    [3665.1, 2779.3, 16.1],
    [3688.5, 2760.6, 16.1],
    [3711.9, 2741.8, 16.1],
    [3743.2, 2716.8, 16.11],
    [3774.3, 2691.8, 16.12],
    [3805.4, 2666.5, 16.14],
    [3835.8, 2640.5, 16.26],
    [3865.9, 2614.1, 16.49],
    [3895.4, 2587., 16.85],
    [3953.9, 2532.4, 17.46],
    [4012.3, 2477.7, 17.96],
    [4048.35, 2444., 18.1],
];

// The inactive railway replaces the two coarse background tracks only
// between matching OSM nodes. On Line 3 the outer ends descend/rise to
// the existing scenery grade, without changing the playable alignment.
struct Near {
    offset: f64,
    level: f64,
}
fn nearest(c: &Course, x: f64, z: f64) -> Option<Near> {
    let main = c.line.code == "K3";
    if if main {
        x < 3240. || x > 4110. || z < 2380. || z > 3290.
    } else {
        c.line.code != "Kc" || x < 3360. || x > 3600. || z < 2310. || z > 2860.
    } {
        return None;
    }
    let path = if main { LOWER } else { UPPER };
    let mut best = 60. * 60.;
    let mut level = 0.;
    for i in 1..path.len() {
        let [a, b, y] = path[i - 1];
        let [v, w, h] = path[i];
        let (dx, dz) = (v - a, w - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
        let r = js::pow(a + t * dx - x, 2.) + js::pow(b + t * dz - z, 2.);
        if r < best {
            best = r;
            level = y + t * (h - y);
        }
    }
    (level != 0.).then(|| Near { offset: best.sqrt(), level })
}

pub fn oksu_mapped(c: &Course, x: f64, z: f64) -> bool {
    nearest(c, x, z).is_some_and(|p| p.offset < 5.)
}

// The DEM contains roofs, highway decks and the hill above the Line 3
// tunnel portal. Trim only the protruding part of the adjacent slope.
pub fn oksu_cut(c: &Course, x: f64, z: f64, mut y: f64) -> f64 {
    let main = c.line.code == "K3";
    // Under the stacked viaducts the 32 m raster picks up Dongho-ro on
    // one course and the railway cutting on the other. Tie the six nodes
    // below the exposed stairs to the shared Hallimmal-gil pavement.
    if (main || c.line.code == "Kc") && x > 3432. && x < 3512. && z > 2680. && z < 2776. {
        let weight = (1. - smoothstep(16., 40., js::abs(x - 3472.))) * smoothstep(2680., 2688., z) * (1. - smoothstep(2752., 2776., z));
        y += (13.14 - y) * weight;
    }
    let Some(p) = nearest(c, x, z) else { return y };
    let end = if main {
        js::min(smoothstep(0., 90., 3228. - z), smoothstep(0., 90., 4048. - x))
    } else {
        js::min(smoothstep(2365., 2415., z), smoothstep(2645., 2550., z))
    };
    let blend = end * (1. - smoothstep(22., 58., p.offset));
    y - js::max(0., y - p.level + 1.74) * blend
}
