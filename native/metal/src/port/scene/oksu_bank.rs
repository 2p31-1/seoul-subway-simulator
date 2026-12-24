//! src/scene/oksu-bank.ts
use super::oksu_station::oksu_cut;
use super::road_network::Road;
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use std::sync::LazyLock;

// Local metres (east, south). OSM ways 925101288, 630100814,
// 925101292, 925101291, 919400908 and 689266487. Keep the Oksu pier access and
// underpass nodes when simplifying the 3 m asphalt path.
pub const OKSU_CYCLE: &[[f64; 2]] = &[
    [2850., 4033.],
    [2881., 4005.],
    [2912., 3984.],
    [2949., 3948.],
    [3004., 3881.],
    [3045., 3821.],
    [3072., 3771.],
    [3115., 3676.],
    [3134., 3643.],
    [3149., 3604.],
    [3196., 3515.],
    [3215., 3476.],
    [3227., 3443.],
    [3315., 3267.],
    [3387., 3130.],
    [3415., 3082.],
    [3443., 3027.],
    [3451., 3014.],
    [3472., 2989.],
    [3506., 2950.],
    [3523., 2922.],
    [3542., 2902.],
    [3566., 2881.],
    [3579., 2873.],
    [3591., 2866.],
    [3618., 2853.],
    [3638., 2839.],
    [3737., 2774.],
    [3869., 2676.],
    [4008., 2559.],
    [4065., 2515.],
    [4102., 2469.],
    [4144., 2416.],
    [4153., 2408.],
    [4401., 2296.],
    [4420., 2290.],
    [4441., 2287.],
    [4458., 2281.],
    [4562., 2225.],
    [4604., 2219.],
    [4617., 2220.],
    [4627., 2225.],
    [4641., 2216.],
    [4707., 2146.],
    [4781., 2112.],
    [4834., 2066.],
    [4891., 2001.],
    [4982., 1888.],
    [5018., 1813.],
    [5044., 1770.],
    [5123., 1700.],
];
// Banks of the Han and Jungnangcheon, OSM 967550720 and 729244032,
// with the two concealed runs beneath Dumo from scripts/seoul/han-water.py.
const BANK: &[[f64; 2]] = &[
    [2826., 4089.],
    [2853., 4070.],
    [2867., 4050.],
    [2902., 4012.],
    [2940., 3984.],
    [3003., 3927.],
    [3040., 3905.],
    [3047., 3898.],
    [3053., 3891.],
    [3078., 3851.],
    [3100., 3806.],
    [3117., 3765.],
    [3119., 3750.],
    [3138., 3671.],
    [3153., 3629.],
    [3217., 3503.],
    [3235., 3456.],
    [3308., 3308.],
    [3383., 3168.],
    [3404., 3138.],
    [3422., 3120.],
    [3455., 3102.],
    [3476., 3062.],
    [3492., 3034.],
    [3539., 2969.],
    [3567., 2940.],
    [3784., 2764.],
    [3800., 2763.],
    [3800., 2753.],
    [3887., 2689.],
    [4076., 2530.],
    [4109., 2551.],
    [4134., 2540.],
    [4137., 2529.],
    [4180., 2488.],
    [4208., 2515.],
    [4214., 2479.],
    [4259., 2523.],
    [4262., 2516.],
    [4330., 2453.],
    [4336., 2439.],
    [4379., 2399.],
    [4388., 2375.],
    [4419., 2349.],
    [4444., 2334.],
    [4531., 2306.],
    [4566., 2279.],
    [4599., 2274.],
    [4647., 2251.],
    [4655., 2257.],
    [4704., 2223.],
    [4884., 2042.],
    [5164., 1715.],
];
// Cross sections parallel to (1,1) remain ordered through the reverse
// bends at Dumo Bridge. The two axes are shared by the DEM and park mesh.
fn section(line: &[[f64; 2]], t: f64) -> f64 {
    let mut i = 0;
    let mut j = line.len() - 1;
    while j - i > 1 {
        let k = (i + j) >> 1;
        if line[k][0] - line[k][1] <= t {
            i = k;
        } else {
            j = k;
        }
    }
    let [x, z] = line[i];
    let [u, v] = line[j];
    js::SQRT1_2 * mix(x + z, u + v, (t - x + z) / (u - v - x + z))
}
// Retain all centreline and shore knots to match the two meshes at tile seams.
pub static OKSU_KNOTS: LazyLock<Vec<f64>> = LazyLock::new(|| {
    let mut knots: Vec<f64> = BANK.iter().chain(OKSU_CYCLE).map(|[x, z]| x - z).filter(|t| (-1183. ..=3423.).contains(t)).collect();
    knots.sort_by(f64::total_cmp);
    knots.dedup();
    knots
});
pub fn oksu_axis(t: f64) -> f64 {
    section(OKSU_CYCLE, t)
}
pub fn oksu_width(t: f64) -> f64 {
    section(BANK, t) - oksu_axis(t)
}
pub fn oksu_offset(x: f64, z: f64) -> f64 {
    js::SQRT1_2 * (x + z) - oksu_axis(x - z)
}
fn in_course(c: &Course) -> bool {
    c.line.code == "Kc" || c.line.code == "K3"
}
// Carry the two scenery beds over the last terrain triangle before
// Oksu. Keep the exact joint levels used by oksu-station and limit
// the two short approaches to 34.5‰ (0.744 m per unit of x-z).
pub fn oksu_rail_level(c: &Course, x: f64, z: f64, y: f64) -> f64 {
    let t = x - z;
    if c.line.code != "K3" || x < 3190. || x > 3316. || z < 3226. || z > 3490. || t < -177. || t > 85. {
        return y;
    }
    let q = oksu_offset(x, z);
    if q < -31. || q > -10. {
        return y;
    }
    let approach = if q < -20. { 10.565 + (85.7 - t) * 0.0256 } else { 9.7845 + (86.9 - t) * 0.0256 };
    js::max(y, js::min(js::min(11.16, approach), 7.46 + 0.023 * (t + 177.)))
}
// Avoid planting generic trees on the asphalt, paved approaches or
// along the two trails where this scene places its own riparian growth.
pub fn oksu_path(x: f64, z: f64) -> bool {
    if (2308. ..2765.).contains(&x)
        && z > 4070.
        && z < 4444.
        && (approach(x, z, 2760., 4080., 2626., 4154.) < 7.
            || approach(x, z, 2626., 4154., 2591., 4182.) < 7.
            || approach(x, z, 2591., 4182., 2521., 4248.) < 7.
            || approach(x, z, 2521., 4248., 2454., 4326.) < 8.
            || approach(x, z, 2454., 4326., 2395., 4381.) < 7.
            || approach(x, z, 2395., 4381., 2314., 4437.) < 9.)
    {
        return true;
    }
    if (2754. ..2851.).contains(&x)
        && z > 4026.
        && z < 4086.
        && (approach(x, z, 2850., 4033., 2826., 4047.) < 5. || approach(x, z, 2826., 4047., 2760., 4080.) < 5.)
    {
        return true;
    }
    if (5120. ..5250.).contains(&x) && z > 1610. && z < 1703. && approach(x, z, 5123., 1700., 5245., 1619.) < 6. {
        return true;
    }
    if x < 2840. || x > 5140. || z < 1680. || z > 4050. {
        return false;
    }
    if x > 4440.
        && x < 5040.
        && z > 2340.
        && z < 2840.
        && (approach(x, z, 4778., 2366., 4525., 2595.) < 19.
            || approach(x, z, 4670., 2507., 4661., 2575.) < 15.
            || js::abs(js::hypot(&[x - 4562., z - 2649.]) - 53.) < 13.
            || approach(x, z, 4572., 2709., 4676., 2680.) < 10.
            || approach(x, z, 4668., 2680., 4900., 2778.) < 12.
            || approach(x, z, 4900., 2778., 5014., 2817.) < 9.
            || approach(x, z, 4664., 2580., 4889., 2718.) < 13.)
    {
        return true;
    }
    let t = x - z;
    if t < -1183. || t > 3423. {
        return false;
    }
    let q = oksu_offset(x, z);
    q >= -5. && q <= oksu_width(t) + 4.
}
fn approach(x: f64, z: f64, a: f64, b: f64, u: f64, v: f64) -> f64 {
    let dx = u - a;
    let dz = v - b;
    let f = js::min(1., js::max(0., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
    js::hypot(&[x - a - f * dx, z - b - f * dz])
}
// The local DEM sees the upper carriageway instead of the paths beneath
// it. Keep the existing water mask and railway cut, lowering only the
// flood terrace. The last strip of grass rises into the back slope.
pub fn oksu_ground(c: &Course, x: f64, z: f64, mut y: f64) -> f64 {
    if !in_course(c) || x < 2740. || x > 5240. || z < 1550. || z > 4170. || y <= 7.5 {
        return y;
    }
    y = oksu_cut(c, x, z, y);
    // Both loop ramps pass below the highway at the south end of Yongbi.
    // Remove deck elevation captured in the coarse DEM, leaving the wooded
    // centre of Seoul Forest to the east of the motorway untouched.
    if x > 4420. && x < 4990. && z > 2330. && z < 2840. && y > 10.1 {
        let d = js::min(
            js::min(
                js::min(approach(x, z, 4780., 2375., 4530., 2594.), approach(x, z, 4570., 2632., 4780., 2698.)),
                approach(x, z, 4664., 2507., 4675., 2590.),
            ),
            approach(x, z, 4533., 2609., 4557., 2672.),
        );
        let grade = 10.1 + 6.25 * smoothstep(4590., 4830., x) * smoothstep(2480., 2620., z);
        y = js::min(y, mix(grade, y, smoothstep(54., 98., d)));
    }
    // Match line 3's street elevation at the northern station entrance.
    // In the Gyeongui–Jungang scene the DEM includes the elevated station.
    if c.line.code == "Kc" && x > 3390. && x < 3584. && z > 2545. && z < 2850. && y > 13.2 {
        let d = js::min(approach(x, z, 3446., 2601., 3480., 2701.), approach(x, z, 3480., 2701., 3528., 2794.));
        y = mix(13.2, y, smoothstep(22., 55., d));
    }
    let t = x - z;
    if t < -1260. || t > 3510. {
        return y;
    }
    let q = oksu_offset(x, z);
    // The ridge behind Seobinggo-ro rises 50 m in a single DEM cell.
    // Blend the foothill back to the upper contour, leaving the railway
    // formation and station untouched on both routes.
    if q < -54. && q > -210. && t > -1070. && t < 340. {
        let weight =
            smoothstep(-1070., -710., t) * (1. - smoothstep(105., 340., t)) * smoothstep(54., 65., -q) * (1. - smoothstep(150., 210., -q));
        y = mix(y, js::min(y, 15. + 0.43 * (-q - 54.)), weight);
    }
    // A full 32 m grid cell behind the two background tracks prevents
    // the interpolated hillside from crossing their sleeper tops.
    let pad = if c.line.code == "K3" { smoothstep(-1160., -910., t) * (1. - smoothstep(-120., 25., t)) } else { 0. };
    let edge = js::max(
        js::max(
            js::max(
                smoothstep(if c.line.code == "K3" { 29. + 21. * pad } else { 18.5 }, 42. + 24. * pad, -q),
                smoothstep(0., 28., q - oksu_width(t)),
            ),
            smoothstep(1210., 1260., -t),
        ),
        smoothstep(3450., 3510., t),
    );
    mix(7.5, y, edge)
}
// Match the profile of Ttukseom-ro on the active and background routes.
pub fn ttukseom_link_level(c: &Course, x: f64) -> f64 {
    if c.line.code == "K3" {
        16.8 + 3.5 * smoothstep(3900., 4033., x)
    } else {
        11.34 + 0.42 * smoothstep(3900., 4042., x)
    }
}

/// Seobinggo-ro between Hannam and Oksu: chains 1250 and 3779 run towards
/// Oksu inside the box (OSM 921806374), 5232 and 1077 back on top of it (OSM
/// 175357600 and 1491915091, layers 1 and 2).
/// https://www.hankookilbo.com/News/Read/200305290089902908
const GALLERY: [f64; 4] = [1250., 3779., 5232., 1077.];
/// A piece of either road inside or on top of the box. The box brings its own
/// slabs, walls, parapets and lamps, so the street lays only its pavement.
pub fn in_gallery(road: &Road) -> bool {
    let x = (road.x + road.u) / 2.;
    GALLERY.contains(&road.salt) && (2980. ..=3363.).contains(&x) && road.z > 3040. && road.z < 3880.
}
/// The lower and the upper roadway at this easting. The decks lie 6.05 m apart
/// where they are stacked. All levels are estimates: the article gives none.
pub fn gallery(x: f64) -> [f64; 2] {
    let lower = 17.95 - 2.1 * smoothstep(2700., 2980., x) - 2.5 * smoothstep(3270., 3360., x) - 1.12 * smoothstep(3400., 3480., x);
    [lower, lower + (1.4 + 4.65 * smoothstep(2905., 2992., x)) * (1. - smoothstep(3369., 3480., x))]
}

// On Line 3 the hillside streets were sampled before the background
// railway cut. Keep them near the terrace instead of elevating the
// roads to apartment-roof height. Chain numbers come from seoul-streets.
pub fn oksu_street_grade(c: &Course, road: &Road, x: f64, z: f64) -> Option<f64> {
    if c.line.code != "K3" || x < 2700. || x > 3916. || z < 2530. || z > 4100. {
        return None;
    }
    let chain = road.salt;
    if GALLERY.contains(&chain) && (chain == 5232. || chain == 1077. || !road.bridge) {
        let [lower, upper] = gallery(x);
        return Some(if chain == 1250. || chain == 3779. { lower } else { upper });
    }
    if !road.bridge && (chain == 2058. || chain == 401.) {
        return Some(12.23 + 4.57 * smoothstep(3672., 3810., x));
    }
    None
}
// Two one-way viaducts from Hannam to the Jungnangcheon confluence.
// OSM 37395728, 524280031, 1193124016/7, 59059281 and 47072620.
// These local heights are estimates from the train window view, with
// clearance under Dongho Bridge and a smooth rise over the confluence.
pub fn oksu_road_level(c: &Course, road: &Road, x: f64, z: f64) -> Option<f64> {
    if !in_course(c) {
        return None;
    }
    // Both decks of the stacked street keep one level on every line, so
    // that a bus fits between them. It starts east of Hannam station.
    if c.line.code == "Kc" && GALLERY.contains(&road.salt) && x >= 2905. && x <= 3480. && z > 2850. && z < 3960. {
        let [lower, upper] = gallery(x);
        return Some(if road.salt == 1250. || road.salt == 3779. { lower } else { upper });
    }
    // Ttukseom-ro splits here. Grade the two carriageways to the same
    // junction, including the narrow OSM 83339292 connecting lane.
    if x >= 3915. && x <= 4027. && z >= 2420. && z <= 2550. && (road.salt == 2058. || road.salt == 3236. || road.salt == 4876.) {
        return Some(ttukseom_link_level(c, x));
    }
    if !road.freeway {
        return oksu_street_grade(c, road, x, z);
    }
    if !road.bridge || x < 2780. || x > 4581. || z < 2400. || z > 4110. {
        return None;
    }
    if x < 4104. && (road.width != 14. || js::abs(oksu_offset(x, z)) > 65.) {
        return None;
    }
    if x >= 4104. && (z > 2585. || z < 2468.) {
        return None;
    }
    return Some(16.75 + 1.55 * smoothstep(40., 1100., z - x) + 2.2 * smoothstep(3720., 4270., x));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::PlaneGeometry;
    use crate::oracle::{check, course, Value};
    use crate::scene::hanyang_seoul::*;
    use crate::scene::oksu_station::oksu_mapped;
    use crate::scene::ttukseom::*;

    #[test]
    fn east_terrain_is_the_same_as_the_web() {
        let flag = |v: bool| if v { 1. } else { 0. };
        let each = |input: &Value, f: &dyn Fn(f64, f64, f64) -> Vec<f64>| {
            let points = input["points"].nums();
            Value::F64(points.chunks_exact(2).enumerate().flat_map(|(i, p)| f(p[0], p[1], i as f64)).collect())
        };
        check("scene/east", |case, input| match case {
            "axis" => {
                let t = input["t"].nums();
                let all = |f: &dyn Fn(f64) -> f64| Value::F64(t.iter().map(|v| f(*v)).collect());
                Value::object([
                    ("knots", Value::F64(OKSU_KNOTS.clone())),
                    ("axis", all(&oksu_axis)),
                    ("width", all(&oksu_width)),
                    ("offset", all(&|v| oksu_offset(3000. + v, 2900. - v * 0.37))),
                ])
            }
            "hanyang" => each(input, &|x, z, i| vec![flag(on_hanyang_hill(x, z)), campus_offset(x, z), hill_level(x, z, 9. + i % 31.)]),
            "refine" => {
                let g = refine_hanyang(PlaneGeometry(&[8192., 8192., 256., 256.]).rotate_x(-js::PI / 2.));
                (&g).into()
            }
            "ttukseom" => each(input, &|x, z, i| {
                let shore = if i % 11. == 0. { f64::INFINITY } else { i * 0.71 % 320. };
                vec![ttukseom_ground(x, z, 5. + i % 29., shore), flag(ttukseom_park(x, z)), flag(ttukseom_paved(x, z))]
            }),
            _ => {
                let c = course(input);
                each(input, &|x, z, i| {
                    let y = 7. + i % 37.;
                    vec![
                        oksu_ground(&c, x, z, y),
                        oksu_rail_level(&c, x, z, y - 6.),
                        flag(oksu_path(x, z)),
                        ttukseom_link_level(&c, x),
                        oksu_cut(&c, x, z, y),
                        flag(oksu_mapped(&c, x, z)),
                    ]
                })
            }
        });
    }
}
