//! src/scene/han-crossings.ts
use super::road_network::Road;
use crate::course::Course;
use crate::js;
use std::collections::HashMap;
use std::sync::LazyLock;

/// `[x, z, y]`.
type Anchor = [f64; 3];

// Lateral offsets of the carriageway centre from the end-to-end chord.
// These bends keep the independent road tiles aligned with the long deck
// without generating a separate box for every OSM vertex.
const BENDS: &[(&str, &[(f64, f64)])] = &[
    ("방화대교", &[(0., 18.), (0.11, 1.), (0.244, 1.), (0.756, 1.), (0.85, 1.), (1., 22.)]),
    ("가양대교", &[(0., 3.), (0.64, -14.), (1., -17.)]),
    ("월드컵대교", &[(0., -6.), (0.18, 8.), (0.83, 34.), (1., 19.)]),
    ("양화대교 북단", &[(0., -15.), (0.36, -5.), (1., 0.)]),
    ("양화대교 남단", &[(0., 0.), (0.17, 16.), (0.44, 12.), (1., 0.)]),
    ("서강대교", &[(0., 0.), (0.11, -7.), (1., 8.)]),
    ("원효대교", &[(0., 6.), (0.81, 20.), (0.92, 14.), (1., 4.)]),
    ("동작대교", &[(0., 0.), (0.125, -29.), (0.2, -39.), (1., 0.)]),
    ("광진교", &[(0., 0.), (1., -11.)]),
];

#[derive(Clone, Copy, Debug)]
pub struct Bend {
    pub d: f64,
    pub q: f64,
}
#[derive(Clone, Debug)]
pub struct HanSpan {
    pub name: &'static str,
    pub way: u64,
    pub a: Anchor,
    pub b: Anchor,
    pub width: f64,
    pub spans: i32,
    pub colour: u32,
    pub light: u32,
    pub rail: Option<&'static str>,
    pub length: f64,
    pub dx: f64,
    pub dz: f64,
    pub curve: Option<Vec<Bend>>,
    pub x: f64,
    pub z: f64,
}

// The plan follows OSM bridge polygons and, on divided crossings, the
// centre between the two roadways. End elevations, widths, pier counts
// outside Hangang and the colours sampled from photographs are estimates.
// Coordinates are in the same projected metres as seoul-streets.bin.
// Seoul night lighting photographs: https://news.seoul.go.kr/safe/archives/852
// Olympic pylon and cable count: https://culture.seoul.go.kr/night/sub/viewSpot/view.do?viewId=69
// World Cup pylon: https://encykorea.aks.ac.kr/Article/E0081089
// Hannam and Dongho underside: https://ipbg1.tistory.com/6882402
#[allow(clippy::too_many_arguments)]
fn crossing(name: &'static str, way: u64, a: Anchor, b: Anchor, width: f64, spans: i32, colour: u32, light: u32, rail: Option<&'static str>) -> HanSpan {
    let length = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
    let (dx, dz) = ((b[0] - a[0]) / length, (b[1] - a[1]) / length);
    let curve = BENDS.iter().find(|v| v.0 == name).map(|v| v.1.iter().map(|&(f, q)| Bend { d: length * f, q }).collect());
    HanSpan { name, way, a, b, width, spans, colour, light, rail, length, dx, dz, curve, x: (a[0] + b[0]) / 2., z: (a[1] + b[1]) / 2. }
}
pub fn deck_offset(s: &HanSpan, d: f64) -> f64 {
    let Some(points) = &s.curve else { return 0. };
    for i in 1..points.len() {
        let (a, b) = (points[i - 1], points[i]);
        if d <= b.d {
            return a.q + (b.q - a.q) * js::max(0., (d - a.d) / (b.d - a.d));
        }
    }
    points[points.len() - 1].q
}

/// A rail code denotes a crossing with a separate full-detail model when
/// actually driving that route. The Banghwa arch is part of the Magok model.
pub static HAN_SPANS: LazyLock<Vec<HanSpan>> = LazyLock::new(|| {
    vec![
        crossing("행주대교", 972539088, [-14435., -4150., 21.], [-15305., -2976., 21.], 37., 20, 0x61726e, 0xffc269, None),
        crossing("방화대교", 915373633, [-12981., -2852., 22.], [-13846., -2007., 22.], 30., 15, 0xc84627, 0xff6921, Some("Ke")),
        crossing("마곡대교", 1025707743, [-11479., -2680., 20.2], [-12565., -1098., 16.], 12., 19, 0x5d7884, 0x9fbbdb, Some("Ke")),
        crossing("가양대교", 972539089, [-9886., -1127., 22.], [-10814., 396., 21.], 38., 21, 0x748371, 0xffaf57, None),
        crossing("월드컵대교", 153042830, [-7980., 552., 22.], [-8465., 1845., 24.], 39., 16, 0x677779, 0xa8d3ee, None),
        crossing("성산대교", 972539091, [-7371., 916., 20.], [-7982., 2185., 20.], 28., 17, 0xaf492d, 0xfb8e39, None),
        crossing("양화대교 북단", 872068120, [-6140., 2087., 21.], [-6577., 2552., 19.], 37., 9, 0x809195, 0xbee5ff, None),
        crossing("양화대교 남단", 872068120, [-6577., 2552., 19.], [-7045., 3275., 22.], 37., 13, 0x758983, 0xb8e8fc, None),
        crossing("당산철교", 1025707744, [-5820., 2119., 13.], [-6601., 3367., 21.], 12., 27, 0x758b8a, 0xffb259, Some("K2")),
        crossing("서강대교", 875036744, [-4136., 2152., 22.], [-4940., 3722., 22.], 34., 19, 0x748689, 0x3b4343, None),
        crossing("마포대교", 872068121, [-3127., 3174., 21.], [-4243., 4046., 21.], 44., 24, 0x69767b, 0xffcf7c, None),
        crossing("원효대교", 875036745, [-2304., 3969., 20.], [-3732., 4925., 20.], 21., 18, 0x9f9e8d, 0xffce80, None),
        crossing("한강철교", 880050988, [-1910., 4696., 23.5], [-2644., 5530., 24.9], 58., 18, 0x667e77, 0xffdfb4, Some("K1")),
        // The 2024 Seoul repair drawing separates the 19 Gerber spans from
        // the six tied arch spans. Keep the dry land on Nodeulseom between them.
        // https://www.g2b.go.kr/pn/pnp/pnpe/UntyAtchFile/downloadFile.do?bidPbancNo=20240220878&bidPbancOrd=000&fileSeq=24&fileType=&prcmBsneSeCd=07#page=3
        crossing("한강대교 북단", 65370732, [-1458., 4890., 20.], [-1655., 5308., 19.], 42., 19, 0x5e6e6d, 0xffc98b, None),
        crossing("한강대교 남단", 65370689, [-1735., 5451., 19.], [-1923., 5783., 20.], 45., 6, 0x546b73, 0xffcf82, None),
        crossing("동작대교", 870733632, [467., 5310., 16.], [215., 6712., 23.6], 41., 32, 0x3688ac, 0xb2e8ff, Some("K4")),
        crossing("반포대교", 1085504592, [1444., 5220., 22.], [1790., 6113., 22.], 29., 20, 0x68818a, 0xb6ddfd, None),
        crossing("한남대교", 870733633, [2835., 3963., 30.4], [3417., 4750., 23.], 50., 27, 0x659747, 0xffc16b, None),
        crossing("동호대교", 972539092, [3535.37, 2807.03, 28.4], [4146., 3914., 17.2], 32., 21, 0x6ea4b5, 0xffbd68, Some("K3")),
        crossing("성수대교", 1042090895, [5119., 2604., 24.], [4970., 3758., 23.], 36., 11, 0x9b422b, 0xff7526, None),
        crossing("영동대교", 842101798, [7190., 3561., 22.], [6802., 4422., 21.], 27., 19, 0x497e76, 0x46b4ff, None),
        crossing("청담대교", 1042090896, [7813., 3907., 28.2], [7468., 4840., 22.6], 26., 21, 0x658c7c, 0x71d494, Some("K7")),
        crossing("잠실대교", 724657098, [9748., 4137., 22.], [10424., 5232., 22.], 36., 26, 0x587f72, 0x83d689, None),
        crossing("잠실철교", 1025707747, [10398., 3581., 24.6], [10967., 4698., 22.4], 23., 30, 0x557b78, 0xebd6ac, Some("K2")),
        crossing("올림픽대교", 1050460798, [10773., 3109., 23.], [11565., 4081., 23.], 36., 18, 0x848985, 0xf4fcff, None),
        crossing("천호대교", 872068122, [11400., 2400., 23.], [12490., 2785., 23.], 39., 21, 0x71817d, 0xb0d4ff, None),
        crossing("광진교", 1081790248, [11563., 2203., 24.], [12449., 2560., 24.], 23., 20, 0x6a9484, 0x89cf60, None),
        crossing("구리암사대교", 875036747, [13282., -812., 23.], [13931., 120., 24.], 37., 16, 0x858985, 0xc4e3ff, None),
    ]
});

// Only major roads over the river. In particular, keep underpasses and
// waterfront ramps crossing the bridge at an oblique angle.
fn key(i: f64, j: f64) -> i64 {
    (i * 512. + j) as i64
}
static CELLS: LazyLock<HashMap<i64, Vec<usize>>> = LazyLock::new(|| {
    let mut cells = HashMap::<i64, Vec<usize>>::new();
    for (n, span) in HAN_SPANS.iter().enumerate() {
        if ["한강철교", "마곡대교", "당산철교"].contains(&span.name) {
            continue;
        }
        let (a, b) = (span.a, span.b);
        let range = |k: usize| {
            let (lo, hi) = (js::min(a[k], b[k]) - 76., js::max(a[k], b[k]) + 76.);
            (lo / 512.).floor() as i64..=(hi / 512.).floor() as i64
        };
        for i in range(0) {
            for j in range(1) {
                cells.entry(key(i as f64, j as f64)).or_default().push(n);
            }
        }
    }
    cells
});
fn road_span(row: &Road, c: &Course) -> Option<&'static HanSpan> {
    let &Road { x, z, u, v, width, bridge, .. } = row;
    if !bridge || width < 5. {
        return None;
    }
    let (cx, cz) = ((x + u) / 2., (z + v) / 2.);
    let candidates = CELLS.get(&key((cx / 512.).floor(), (cz / 512.).floor()))?;
    let length = js::hypot(&[u - x, v - z]);
    for &n in candidates {
        let s = &HAN_SPANS[n];
        if s.rail == Some(&*c.line.code) {
            continue;
        }
        if ((u - x) * s.dx + (v - z) * s.dz).abs() < length * 0.973 {
            continue;
        }
        let a = (cx - s.x) * s.dx + (cz - s.z) * s.dz;
        let q = (cz - s.z) * s.dx - (cx - s.x) * s.dz;
        if a.abs() > s.length / 2. || (q - deck_offset(s, a + s.length / 2.)).abs() > s.width * 0.5 + 1. {
            continue;
        }
        return Some(s);
    }
    None
}

pub fn far_bridge_deck(row: &Road, c: &Course) -> bool {
    road_span(row, c).is_some()
}

pub fn deck_level(span: &HanSpan, t: f64) -> f64 {
    // Match the dedicated motorway profile on AREX, even where an
    // adjacent line loads the same approaches without its bridge model.
    if span.name == "방화대교" {
        return 22. - js::max(0., (t - 0.5).abs() * span.length - 310.) * 0.018;
    }
    span.a[2] + (span.b[2] - span.a[2]) * t
}

/// The riverbed DEM has no deck height. Preserve it for land and use the
/// projected deck as a lower bound for traffic in the bridge corridor.
/// Existing road-grade propagation runs on both banks of each crossing.
pub fn han_deck_floor(c: &Course, row: &Road, x: f64, z: f64) -> Option<f64> {
    let span = road_span(row, c)?;
    // Magok handles Banghwa traffic in RoadGrade. The far silhouette
    // must not propagate its motorway lift through unrelated courses.
    if span.name == "방화대교" {
        return None;
    }
    let t = ((x - span.a[0]) * span.dx + (z - span.a[1]) * span.dz) / span.length;
    Some(deck_level(span, js::min(1., js::max(0., t))))
}

// The flanking Dongho-ro carriageways along Oksu station have to stay
// level with the Line 3 concourse. Use the OSM 97537663/97537665 nodes,
// excluding the Gangbyeon expressway and its ramps below.
const OKSU: [(f64, f64); 16] = [
    (3429., 2587.), (3435., 2612.), (3444., 2639.), (3453., 2666.), (3466., 2704.), (3484., 2745.),
    (3502., 2777.), (3519., 2810.), (3548., 2808.), (3527., 2770.), (3505., 2728.), (3491., 2697.),
    (3486., 2684.), (3472., 2645.), (3465., 2622.), (3456., 2584.),
];
pub fn dongho_approach(c: &Course, row: &Road, x: f64, z: f64) -> Option<f64> {
    if x < 3420. || x > 3620. || z < 2580. || z > 2910. || !row.bridge {
        return None;
    }
    if OKSU.contains(&(x, z)) {
        return Some(28.4);
    }
    if c.line.code == "Kc" && road_span(row, c).is_some_and(|s| s.name == "동호대교") {
        return han_deck_floor(c, row, x, z);
    }
    None
}

/// OSM roads either side of the Oksu stairs. The raw DEM also includes
/// the station overhead, especially when seen from the Gyeongwon line.
/// Tie all four street ends to the modelled entrance apron and ease the
/// approach from the west. The 13.3 m level is a visual estimate.
pub fn hallim_level(row: &Road, x: f64, z: f64) -> Option<f64> {
    if row.bridge || x < 3405. || x > 3588. || z < 2686. || z > 2738. {
        return None;
    }
    let levels = [
        (3435., 2738., 15.35), (3405., 2688., 15.5), (3435., 2708., 14.), (3448., 2686., 13.65),
        (3455., 2703., 13.3), (3461., 2719., 13.3), (3468., 2731., 13.3), (3507., 2723., 13.3),
        (3548., 2717., 13.), (3588., 2711., 12.8),
    ];
    levels.into_iter().find(|v| v.0 == x && v.1 == z).map(|v| v.2)
}

/// The two 14 m carriageways on Ttukseom-ro occupy the full short span
/// on the west. Support it from the shoulder and the Dongho abutment.
/// Measure along the approach from the station end. Line 3 moves the
/// other end by up to 13 m to align with the active bridge.
pub fn dongho_pier(row: &Road, length: f64) -> Option<f64> {
    let &Road { x, z, u, v, .. } = row;
    if x == 3466. && z == 2704. && u == 3484. && v == 2745. {
        return Some(13.5);
    }
    if x == 3519. && z == 2810. && v > 2820. {
        return None;
    }
    if x == 3502. && z == 2777. && u == 3519. && v == 2810. {
        return Some(28.);
    }
    if u == 3527. && v == 2770. && x > 3545. && z > 2800. {
        return Some(length - 12.);
    }
    Some(length * 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course};

    #[test]
    fn same_as_web() {
        check("scene/han-crossings", |case, input| {
            if case == "spans" {
                let span = |s: &HanSpan| {
                    let numbers = [s.width, s.spans as f64, s.colour as f64, s.light as f64, s.length, s.dx, s.dz, s.x, s.z];
                    let along = |i: i32| [deck_offset(s, s.length * i as f64 / 40.), deck_level(s, i as f64 / 40.)];
                    Value::List(vec![s.name.into(), numbers.into(), (0..41).map(along).collect::<Vec<_>>().into()])
                };
                return HAN_SPANS.iter().map(span).collect::<Vec<_>>().into();
            }
            let c = &course(input);
            let judge = |v: &Value| {
                let r = v.nums();
                let r = &Road { x: r[0], z: r[1], u: r[2], v: r[3], width: r[4], bridge: r[5] != 0., ..Road::default() };
                let mut out: Vec<Value> = vec![far_bridge_deck(r, c).into(), dongho_pier(r, 18.4).into()];
                for (x, z) in [(r.x, r.z), (r.u, r.v)] {
                    out.extend([han_deck_floor(c, r, x, z).into(), dongho_approach(c, r, x, z).into(), hallim_level(r, x, z).into()]);
                }
                Value::List(out)
            };
            input["rows"].list().iter().map(judge).collect::<Vec<_>>().into()
        });
    }
}
