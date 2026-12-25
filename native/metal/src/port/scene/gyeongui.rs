//! src/scene/gyeongui.ts
use super::other_lines::pair_beyond;
use crate::course::{Course, Platform};
use crate::geom::Color;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::rail_ground::bank_foot;
use crate::scene::road_rail::level_openings;
use crate::scene::turnout::Axis;

/// The photographs of the crossing north of Baengma (24271, 27186, 41253-41255, 42716,
/// 46462, 2505) show an open track with mesh fences there and under the road bridge 36-47 m
/// before it, and no wall. No picture shows the end of the cutting. On the map two roads
/// pass over the line 911 and 688 m before the crossing, and in the height data the ground
/// comes down to the rails some 600 m before it. The walls end there, est.
const CLEAR: f64 = 600.;
/// Over this length they come down to a tenth of their height, with the ground, est.
const TAPER: f64 = 150.;
/// The footbridge, before the crossing: its place on the leg towards Seoul.
const FOOTBRIDGE: f64 = 455.;
const TOP: f64 = 5.91;

// Bearings and legs are from Munsan towards Seoul. Fractions are estimates
// along each leg; the two directions have independently traced centre lines.
type Interval = (f64, f64, f64, &'static str);
const MARGINS: &[(&str, &[Interval])] = &[
    // OSM 410724968, Munsan depot. The opposite side looks over paddy
    // fields (16 m land cover). K5031 window view 0XOtOw_jRxs 45–205 s.
    ("문산 파주", &[(0.04, 0.49, 1., "yard"), (0.18, 0.68, -1., "field"), (0.69, 0.93, 1., "field")]),
    // Wollong sidings and container stacks: OSM 1158397337, K5031 380 s.
    ("파주 월롱", &[(0.1, 0.72, 1., "field"), (0.76, 0.95, 1., "yard"), (0.59, 0.94, -1., "field")]),
    ("금촌 금릉", &[(0.5, 0.92, 1., "field")]),
    ("금릉 운정", &[(0.15, 0.85, 1., "field")]),
    // KORAIL Rtw5IQgPVdw 210–270 s: a deep, two-sided cutting.
    ("풍산 백마", &[(0.035, 0.79, 0., "cut")]),
    ("백마 곡산", &[(0.08, 0.83, -1., "field")]),
    ("곡산 대곡", &[(0.09, 0.4, -1., "field"), (0.72, 0.95, 1., "yard")]),
    ("대곡 능곡", &[(0.15, 0.96, 1., "yard")]),
    // Goyang depot and the Susaek fan: OSM 375641588, 985768713,
    // 985768712, 985768711 and 1068779325. Tracks come from seoul-yards.
    ("능곡 행신", &[(0.06, 0.95, 1., "yard")]),
    ("행신 강매", &[(0., 1., 1., "yard")]),
    ("강매 한국항공대", &[(0., 0.41, 1., "yard")]),
    ("한국항공대 수색", &[(0.54, 0.97, 1., "yard"), (0.66, 0.96, -1., "yard")]),
];

// The Seoul and Jungang services use different pairs through the yard.
// Project the outermost centreline on each service normal. Values sampled
// from seoul.json at the given percentages, rounded to metres. The first
// and third columns of offsets are towards Seoul, the others to Munsan.
const CORRIDORS: &[(&str, &[[f64; 5]])] = &[
    (
        "대곡 능곡",
        &[
            [0., 0., 28., 0., 28.],
            [11.4, 0., 28., 0., 28.],
            [12.6, 0., 26., 0., 26.],
            [16.8, 0., 17., 0., 17.],
            [20., 0., 15., 0., 15.],
            [59.2, 0., 16., 0., 16.],
            [72., 0., 15., 0., 15.],
            [76.6, 0., 18., 0., 18.],
            [81.4, 0., 32., 0., 32.],
            [83.8, 0., 35., 0., 35.],
            [100., 0., 36., 0., 36.],
        ],
    ),
    (
        "능곡 행신",
        &[
            [0., 0., 36., 0., 36.],
            [8.8, 0., 36., 0., 36.],
            [10., 0., 34., 1., 34.],
            [15.4, 1., 22., 1., 22.],
            [20., 1., 19., 1., 19.],
            [26.8, 0., 20., 1., 20.],
            [32.8, 0., 28., 5., 24.],
            [34.6, 0., 29., 5., 24.],
            [42.2, 0., 28., 5., 23.],
            [54.4, 0., 30., 5., 23.],
            [64.2, 0., 33., 7., 24.],
            [68.8, 0., 33., 7., 21.],
            [74.8, 0., 34., 9., 20.],
            [77.2, 0., 33., 10., 19.],
            [86.2, 0., 31., 12., 17.],
            [100., 0., 30., 13., 18.],
        ],
    ),
    ("행신 강매", &[[0., 0., 30., 13., 18.7], [92.2, 0., 30., 13., 17.6], [100., 0., 30., 14., 18.]]),
    // At Gangmae the outermost service changes on a curve. Sample every
    // 0.2% of the leg, simplify to 0.66 m tolerance and round outwards.
    (
        "강매 한국항공대",
        &[
            [0., 0., 30., 14., 18.],
            [3.4, 0., 30., 13., 17.],
            [6., 0., 27., 12., 16.],
            [8.4, 0., 26., 12., 17.],
            [11.6, 0., 25., 11., 17.],
            [16.6, 0., 24., 11., 18.],
            [18., 0., 26., 12., 18.],
            [19.4, 0., 29., 14., 20.],
            [23., 0., 37., 22., 28.],
            [24.6, 0., 39., 24., 30.],
            [26.8, 0., 40., 25., 31.],
            [28.4, 0., 40., 24., 31.],
            [29.6, 0., 38., 23., 29.],
            [32., 0., 32., 18., 24.],
            [34.2, 0., 24., 11., 16.],
            [36.4, 0., 19., 3., 8.],
            [37., 2., 19., 0., 6.],
            [41.4, 18., 26., 0., 5.],
            [43.2, 23., 30., 0., 6.],
            [46., 28., 36., 0., 6.],
            [48.2, 32., 42., 0., 6.],
            [50.4, 34., 44., 0., 6.],
            [52.2, 33., 43., 0., 6.],
            [58.2, 25., 34., 0., 6.],
            [60.6, 23., 32., 0., 6.],
            [66.6, 28., 35., 0., 6.],
            [74., 31., 37., 0., 7.],
            [78.6, 28., 33., 0., 7.],
            [80.6, 25., 30., 0., 6.],
            [83.8, 22., 27., 0., 5.],
            [86.2, 19., 24., 0., 5.],
            [88.2, 18., 22., 0., 5.],
            [92.4, 16., 21., 0., 5.],
            [100., 17., 21., 0., 5.],
        ],
    ),
];

/// The row of a leg, matched without building its name.
fn leg_row<T: ?Sized>(rows: &'static [(&'static str, &'static T)], from: &str, to: &str) -> Option<&'static (&'static str, &'static T)> {
    rows.iter().find(|(leg, _)| leg.split_once(' ') == Some((from, to)))
}
/// The leg of a distance, ordered from Munsan towards Seoul.
fn leg_at(c: &Course, d: f64) -> (&Platform, &Platform) {
    let p = c.before(d);
    let q = &c.stations[p.index + 1];
    if c.dir > 0. { (p, q) } else { (q, p) }
}

pub fn outer_rail(c: &Course, d: f64, side: f64) -> f64 {
    if (c.line.code != "Kc" && c.line.code != "KcS") || side * c.layout_sign(d) * c.dir != -1. {
        return 0.;
    }
    // On the shared map the other pair stands where OSM has it and brings its own wayside.
    if c.line.shared {
        return 0.;
    }
    let (start, end) = leg_at(c, d);
    let Some((_, samples)) = leg_row(CORRIDORS, &start.stop.name, &end.stop.name) else { return 0. };
    let index = (if c.line.code == "Kc" { 1 } else { 3 }) + usize::from(c.dir < 0.);
    let f = 100. * (d - start.d) / (end.d - start.d);
    if f <= samples[0][0] {
        return samples[0][index];
    }
    for [a, b] in samples.array_windows() {
        if f <= b[0] {
            return a[index] + (b[index] - a[index]) * (f - a[0]) / (b[0] - a[0]);
        }
    }
    samples[samples.len() - 1][index]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Margin {
    pub leg: &'static str,
    /// yard, cut, field or parallel
    pub kind: &'static str,
    pub start: f64,
    pub length: f64,
    pub shore: f64,
}
pub fn gyeongui_margin(c: &Course, d: f64, side: f64) -> Option<Margin> {
    if c.line.code != "Kc" && c.line.code != "KcS" {
        return None;
    }
    let (start, end) = leg_at(c, d);
    let is = |from: &str, to: &str| start.stop.name == from && end.stop.name == to;
    let f = (d - start.d) / (end.d - start.d);
    let shore = side * c.layout_sign(d) * c.dir;
    if pair_beyond(c, d, side) {
        return None;
    }
    if shore < 0. && outer_rail(c, d, side) > 7. {
        let leg = leg_row(CORRIDORS, &start.stop.name, &end.stop.name)?.0;
        return Some(Margin { leg, kind: "parallel", start: start.d, length: end.d - start.d, shore });
    }
    // No sidings lie that near on OSM, only fields. The outbound trains had the
    // wide formation there until both directions shared one map.
    let both = c.line.shared;
    if (c.dir < 0. || both) && shore > 0. && (is("대곡", "능곡") || is("곡산", "대곡") || is("능곡", "행신") && f < 0.61) {
        return None;
    }
    // The formation widens only where a siding lies beside the outer track. Here
    // the nearest one of the depot is 24 m or more away on OSM, past open ground.
    let clear = is("능곡", "행신")
        || is("행신", "강매")
        || is("강매", "한국항공대")
        || is("문산", "파주") && f > 0.19 && f < 0.49
        || is("한국항공대", "수색") && f > 0.67 && f < 0.83;
    if both && shore > 0. && clear {
        return None;
    }
    let (leg, spans) = leg_row(MARGINS, &start.stop.name, &end.stop.name)?;
    let span = spans.iter().find(|(a, z, s, _)| *a <= f && f < *z && (*s == 0. || *s == shore))?;
    if span.3 == "cut" && cutting_end(c).is_some_and(|end| (d - end) * c.dir >= 0.) {
        return None;
    }
    Some(Margin { leg, kind: span.3, start: start.d, length: end.d - start.d, shore })
}

// Centre and heading from the mapped approach to Wollong. Use one fixed
// apron in world metres so the stockpile does not jump between the tracks.
// Stack counts, colours and apron elevation are visual estimates.
fn wollong(b: &Batch) {
    let yaw = -0.322;
    let s = js::sin(yaw);
    let c = js::cos(yaw);
    let rng = random(623829586.);
    let block = |material: Mat, x: f64, y: f64, z: f64, w: f64, h: f64, l: f64, color: Color| {
        b.block(material, -16267. - x * c + z * s, 23.45 + y, -25932. + x * s + z * c, w, h, l, color, yaw)
    };
    block(Mat::CEMENT, 43., -6.5, 0., 23., 13., 192., Color::of(0x837f77));
    let paint = [0x3d6882, 0x276873, 0xa04d36, 0x44689c, 0x9c3d2f, 0x8b958f];
    for i in js::range(0., 14.) {
        for j in js::range(0., 2.) {
            if rng.next() < 0.19 && i != 6. {
                continue;
            }
            let x = 35.5 + j * 8.;
            let z = (i - 6.5) * 12.9;
            let layers = 1. + (rng.next() * 2.35).floor();
            for k in js::range(0., layers) {
                let y = 1.3 + k * 2.6;
                let colour = Color::of(paint[(rng.next() * paint.len() as f64).floor() as usize]);
                block(Mat::PAINT, x, y, z, 2.44, 2.59, 12.1, colour);
                for end in [-1., 1.] {
                    block(Mat::STEEL, x - 1.23, y, z + end * 5.97, 0.083, 2.6, 0.14, Color::of(0x414749));
                    block(Mat::BASE, x - 1.23, y + end * 1.235, z, 0.069, 0.12, 12., Color::of(0x454b4c));
                }
                let rib = tint(colour, 0.71);
                for r in js::range_to(-8., 8.) {
                    block(Mat::PAINT, x - 1.23, y, z + r * 0.65, 0.047, 2.35, 0.14, rib);
                }
                block(Mat::BASE, x - 1.26, y + 0.64, z - 4.88, 0.025, 0.48, 1.44, Color::of(0xd9ddd7));
                block(Mat::BASE, x - 1.26, y + 0.64, z + 5.04, 0.025, 0.21, 0.53, Color::of(0xe5b755));
            }
        }
    }
}

/// Where the walls of the cutting end towards Seoul, before a level crossing.
/// None where the port is compared with the web.
pub fn cutting_end(c: &Course) -> Option<f64> {
    if c.line.code != "Kc" && c.line.code != "KcS" {
        return None;
    }
    level_openings(c).into_iter().find_map(|[d, _]| {
        let (start, end) = leg_at(c, d);
        let (_, spans) = leg_row(MARGINS, &start.stop.name, &end.stop.name)?;
        spans.iter().any(|s| s.3 == "cut").then_some(d - c.dir * CLEAR)
    })
}

/// Where the footbridge stands past the end of the walls. None where the cutting draws it.
pub fn footbridge_at(c: &Course) -> Option<f64> {
    cutting_end(c).map(|end| end + c.dir * (CLEAR - FOOTBRIDGE))
}
/// The footbridge on legs of its own, since no wall carries it there.
pub fn gyeongui_footbridge(b: &Batch, a: f64, z: f64) {
    let Some(d) = footbridge_at(&b.course).filter(|d| *d >= a && *d < z) else { return };
    footbridge(b, d);
    for s in [-1., 1.] {
        // Down past the ground, which lies lower than the rails.
        b.box_(Mat::CEMENT, d, MIDDLE + s * 8.4, -0.6, 1.1, 1.3, 11., 0x989489);
    }
}
/// Between the tracks.
const MIDDLE: f64 = 2.2;
fn footbridge(b: &Batch, d: f64) {
    b.box_(Mat::CEMENT, d, MIDDLE, 7.57, 19., 0.58, 3.72, 0xa6a59c);
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, d + s * 1.81, MIDDLE, 7.67, 19., 0.45, 0.17, 0x53786d);
        b.box_(Mat::STEEL, d + s * 1.81, MIDDLE, 8.99, 19., 0.08, 0.08, 0x4e655d);
        for i in js::range_to(-9., 9.) {
            b.box_(Mat::STEEL, d + s * 1.81, MIDDLE + i, 8.41, 0.05, 1.16, 0.05, 0x54625e);
        }
        b.box_(Mat::CEMENT, d, MIDDLE + s * 8.4, 6.56, 1.3, 1.5, 3.56, 0x989489);
    }
}

/// From the outermost track to the foot of the walls of the cutting.
pub(super) const CUT_FACE: f64 = 5.65;
fn cutting(b: &Batch, a: f64, z: f64, side: f64, axis: Axis, margin: &Margin) {
    let x = |d: f64| axis(d) + side * CUT_FACE;
    let (end, dir) = (cutting_end(&b.course), b.course.dir);
    let share = |d: f64| end.map_or(1., |end| js::max(0.1, js::min(1., 0.1 + 0.9 * (end - d) * dir / TAPER)));
    // How far the top has come down.
    let down = |d: f64| (1. - share(d)) * TOP;
    let lowered = |d: f64, _: f64, y: f64| if y > 0. { y * share(d) } else { y };
    let sunk = |d: f64, _: f64, y: f64| y - down(d);
    let face = [
        P3(0., -0.52, 0.43),
        P3(0., 0.27, 0.62),
        P3(0.17 * side, 1.8, 0.86),
        P(0.46 * side, 5.64),
        P3(0.46 * side, 5.91, 0.69),
        P3(1.5 * side, 5.91, 0.8),
        P3(3.3 * side, -12., 0.54),
    ];
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &face,
        0xc0beb0,
        3.1,
        1.6,
        Sweep {
            shift: Some(&x),
            height: Some(&lowered),
            lum: Some(&|d, _x, y| {
                0.94 + 0.05 * js::cos(d * 0.69) - 0.11 * js::max(0., js::sin(d * 1.36)) * js::exp(-js::max(0., 5.91 - y) * 0.51)
            }),
            ..Sweep::default()
        },
    );
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &[P3(0.32 * side, 5.79, 0.5), P(0.32 * side, 6.), P(0.95 * side, 6.), P(0.95 * side, 5.79)],
        0xb6b6ac,
        1.,
        2.,
        Sweep { shift: Some(&x), height: Some(&sunk), ..Sweep::default() },
    );
    // The last stone closes the hollow end of the wall.
    if let Some(end) = end.filter(|d| *d >= a - 0.01 && *d <= z + 0.01) {
        let top = 6.02 - down(end);
        b.box_(Mat::CEMENT, end - dir * 0.2, x(end) + side * 1., (top - 3.) / 2., 2.1, top + 3., 0.4, 0xb6b6ac);
    }
    // A longitudinal drain at the foot of the wall and a weep course
    // break up the tall faces without placing foliage in the clearance.
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &[P(-0.45 * side, -0.72), P3(-0.45 * side, -0.4, 0.88), P(-0.34 * side, -0.4), P3(-0.31 * side, -0.55, 0.28), P3(0., -0.55, 0.28)],
        0x858274,
        1.,
        2.,
        Sweep { shift: Some(&x), ..Sweep::default() },
    );
    for d in js::upto((a / 4.).ceil() * 4., z, 4.).filter(|d| share(*d) > 0.3) {
        b.box_(Mat::BASE, d, x(d) + side * 0.015, 0.56, 0.067, 0.115, 0.14, 0x514f49);
    }
    for y in [6.44, 6.95] {
        b.sweep_with(
            Mat::STEEL,
            a,
            z,
            &[P(0.57 * side, y), P(0.57 * side, y + 0.038)],
            0x747b74,
            1.,
            2.,
            Sweep { shift: Some(&x), height: Some(&sunk), ..Sweep::default() },
        );
    }
    for d in js::upto((a / 3.).ceil() * 3., z, 3.) {
        b.box_(Mat::STEEL, d, x(d) + side * 0.57, 6.47 - down(d), 0.061, 1.06, 0.052, 0x727877);
        if d % 6. == 0. && share(d) == 1. {
            b.box_r(Mat::BASE, d, x(d) + side * 0.22, 2.7, 0.046, 6.15, 0.04, 0x65645c, 0., 0., -side * 0.075);
        }
    }
    // OSM footbridge 1424788311. Only one bank owns the cross span.
    let d = margin.start + margin.length * 0.503;
    if end.is_none() && side > 0. && d >= a && d < z {
        footbridge(b, d);
    }
}

// Replace the generic sloping shoulder and fence where the mapped siding
// or the foot of a retaining wall shares the main line's formation.
pub fn gyeongui_bank(b: &Batch, a: f64, z: f64, side: f64, axis: Axis, margin: &Margin) {
    let cut = margin.kind == "cut";
    let span = if cut { 5.7 } else { if margin.kind == "parallel" { 10. } else { 14.6 } };
    let profile = [P3(1.72, -0.31, 0.61), P(2.68, -0.42), P3(3.9, -0.51, 0.87), P3(span, -0.75, 0.68), P3(span + 5., -13., 0.36)]
        .map(|[x, y, k]| [x * side, y, k]);
    let profile = if margin.kind == "parallel" { &profile[..4] } else { &profile[..] };
    b.sweep_with(
        Mat::STONE,
        a,
        z,
        profile,
        if cut { 0x988c7d } else { 0x867969 },
        2.1,
        2.5,
        Sweep { shift: Some(axis), height: Some(&bank_foot(b, axis, None, 13.)), ..Sweep::default() },
    );
    if margin.kind == "parallel" {
        let stretch = |d: f64| js::max(3., outer_rail(&b.course, d, side) + 5. - axis(d).abs() - span);
        let shoulder = |d: f64| axis(d) + side * span;
        b.sweep_with(
            Mat::STONE,
            a,
            z,
            &[P3(0., -0.75, 0.68), P3(side * 0.46, -0.88, 0.57), P3(side, -3.2, 0.48), P3(side * 1.25, -13., 0.36)],
            0x867969,
            2.1,
            2.5,
            Sweep {
                shift: Some(&shoulder),
                stretch: Some(&stretch),
                height: Some(&bank_foot(b, &shoulder, Some(&stretch), 13.)),
                ..Sweep::default()
            },
        );
    }
    let q = side * 2.74;
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &[P(q - 0.21, -0.44), P(q - 0.21, -0.25), P(q + 0.21, -0.25), P(q + 0.21, -0.44)],
        0xa8a69c,
        1.,
        2.,
        Sweep { shift: Some(axis), ..Sweep::default() },
    );
    for d in js::upto((a / 1.54).ceil() * 1.54, z, 1.54) {
        b.box_(Mat::BASE, d, axis(d) + q, -0.247, 0.42, 0.017, 0.022, 0x5c5b52);
    }
    if cut {
        cutting(b, a, z, side, axis, margin);
    }
    let yard = margin.start + margin.length * 0.825;
    if margin.leg == "파주 월롱" && margin.shore == 1. && a <= yard && yard < z {
        wollong(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::gyeongwon_yard::fixture::{course, each_chunk, sample};

    #[test]
    fn same_as_web() {
        check("scene/gyeongui", |_, input| {
            let c = course(input);
            let end = |name: &str| c.stations.iter().find(|s| s.stop.name == name).map_or(if c.dir > 0. { 0. } else { c.length }, |s| s.d);
            let ends = [end("문산"), end("수색")];
            let lo = js::max(0., js::min(ends[0], ends[1]));
            let hi = js::min(c.length - 1., js::max(ends[0], ends[1]));
            let probe = |side: f64| {
                sample(lo, hi, 83., |d| {
                    let m = gyeongui_margin(&c, d, side);
                    let m = m.map(|m| -> Vec<Value> { vec![m.leg.into(), m.kind.into(), m.start.into(), m.length.into(), m.shore.into()] });
                    let m: Value = m.into();
                    vec![outer_rail(&c, d, side).into(), m].into()
                })
            };
            let draw = |side: f64| -> Value {
                let mut out: Vec<Value> = vec![];
                let mut last = None;
                let mut d = lo + 30.;
                while d < hi - 60. {
                    if let Some(m) = gyeongui_margin(&c, d + 30., side) {
                        let inside = |q: f64| d <= q && q < d + 60.;
                        let special = m.leg == "파주 월롱" && inside(m.start + m.length * 0.825)
                            || m.kind == "cut" && inside(m.start + m.length * 0.503);
                        if last != Some((m.leg, m.kind)) || special {
                            last = Some((m.leg, m.kind));
                            out.extend(each_chunk(&c, d, d + 60., 60., |b, a, z| {
                                gyeongui_bank(b, a, z, side, &|q| side * 2.1 + q * 1e-5, &m)
                            }));
                        }
                    }
                    d += 60.;
                }
                out.into()
            };
            Value::object([("probe", vec![probe(-1.), probe(1.)].into()), ("bank", vec![draw(-1.), draw(1.)].into())])
        });
    }
}
