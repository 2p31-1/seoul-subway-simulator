//! Equipment on the roofs of sets whose lines have no overhead wire.
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::shell::CarSpace;
use crate::train::util::*;

/// A cover with sloping ends and rounded shoulders, from `a` to `z`.
pub fn cowl(m: &CoachMesh, color: f64, width: f64, foot: f64, height: f64, [a, z]: UV, slope: UV) {
    let section = move |t: f64, z: f64| {
        move |u: f64| {
            let c = js::cos(js::PI * u);
            let s = js::sin(js::PI * u);
            [-js::sign(c) * js::pow(js::abs(c), 0.42) * width / 2. * (1. - 0.07 * t), foot + height * (1. - t * 0.85) * js::pow(js::max(0., s), 0.42), z]
        }
    };
    let n = if m.distant { 8. } else { 18. };
    // Ends that rise in a curve, then the straight middle.
    let run = [[0., slope[0]], [1., slope[1]]];
    for [end, length] in run {
        if length <= 0. {
            continue;
        }
        m.patch(
            PAINT,
            color,
            &(|u: f64, v: f64| {
                let at = if end == 0. { a + length * v } else { z - length * v };
                section(js::pow(1. - v, 2.2), at)(u)
            }),
            n,
            if m.distant { 2. } else { 6. },
        );
    }
    let [from, to] = [a + slope[0], z - slope[1]];
    m.patch(PAINT, color, &(|u: f64, v: f64| section(0., mix(from, to, v))(u)), n, 1.);
    for (at, open) in [(a, slope[0] > 0.), (z, slope[1] > 0.)] {
        let t = if open { 1. } else { 0. };
        let edge: Vec<V> = js::range_to(0., n).map(|i| section(t, at)(i / n)).collect();
        for pair in edge.windows(2) {
            m.tri(PAINT, color, [0., foot, at], pair[0], pair[1]);
        }
    }
}

/// Dark openings with slats on both shoulders of a cover.
fn louvres(m: &CoachMesh, x: f64, y: f64, height: f64, range: UV, count: f64) {
    for d in SIDES {
        louvres_on(m, d, x, y, height, range, count);
    }
}
fn louvres_on(m: &CoachMesh, d: f64, x: f64, y: f64, height: f64, [a, z]: UV, count: f64) {
    if m.distant {
        return;
    }
    let step = (z - a) / count;
    for i in js::range(0., count) {
        let mid = a + step * (i + 0.5);
        m.box_(RUBBER, rgb(0x1b1f22), [d * x, y, mid], [0.03, height, step * 0.84]);
        for k in js::range(0., 4.) {
            m.box_(TRIM, rgb(0x555b5e), [d * (x + 0.016), y + height * ((k + 0.5) / 4. - 0.5), mid], [0.012, 0.009, step * 0.82]);
        }
    }
}

/// Paint of the cover and of the ribbed half behind it.
pub struct Unit {
    pub cover: f64,
    pub ribs: f64,
    pub width: f64,
    pub height: f64,
}
/// An air conditioner on an ordinary metro roof. The front half is a smooth
/// cover with a curved nose, the rear half has upright slits on both sides
/// and a grille over the fans. Read from the roofs of 312025 and 312014.
/// `y` is the foot, `turn` puts the smooth half towards +z.
pub fn air_conditioner(m: &CoachMesh, unit: &Unit, y: f64, [a, z]: UV, turn: bool) {
    let Unit { cover, ribs, width, height } = *unit;
    let split = if turn { mix(a, z, 0.46) } else { mix(a, z, 0.54) };
    let (smooth, ribbed) = if turn { ([split, z], [a, split]) } else { ([a, split], [split, z]) };
    let nose = js::min(0.42, (smooth[1] - smooth[0]) * 0.5);
    cowl(m, cover, width, y, height, smooth, if turn { [0., nose] } else { [nose, 0.] });
    cowl(m, ribs, width * 0.985, y, height * 0.97, ribbed, if turn { [0.07, 0.] } else { [0., 0.07] });
    if m.distant {
        return;
    }
    let length = ribbed[1] - ribbed[0];
    let count = js::round(length / 0.115);
    let dark = rgb(0x2b2f31);
    let half = width * 0.985 / 2.;
    for i in js::range(0., count) {
        let at = ribbed[0] + length * (i + 0.5) / count;
        for d in SIDES {
            m.box_(RUBBER, dark, [d * (half - 0.004), y + height * 0.42, at], [0.022, height * 0.56, 0.05]);
        }
    }
    // Slats across the crown, and the seam between the two halves.
    let top = y + height * 0.97;
    let rows = if m.detailed { 12. } else { 7. };
    m.box_(RUBBER, dark, [0., top - 0.004, (ribbed[0] + ribbed[1]) / 2.], [width * 0.56, 0.012, length * 0.72]);
    for i in js::range(0., rows) {
        let at = mix(ribbed[0], ribbed[1], 0.14) + length * 0.72 * (i + 0.5) / rows;
        m.box_(TRIM, tint(ribs, 0.86), [0., top + 0.007, at], [width * 0.56, 0.014, length * 0.72 / rows * 0.42]);
    }
    let seam = |u: f64| {
        let (c, s) = (js::cos(js::PI * u), js::sin(js::PI * u));
        let p = |r: f64| js::pow(js::max(0., r), 0.42);
        [-js::sign(c) * p(js::abs(c)) * (width / 2. + 0.002), y + (height + 0.002) * p(s), split]
    };
    let line: Vec<V> = js::range_to(0., 18.).map(|i| seam(i / 18.)).collect();
    m.tube(TRIM, rgb(0x5a5e60), &line, 0.008, 5., false);
}

/// Two flat-topped air conditioners back to back over the rear half of every car, and one
/// over the cab. Read from above on a set of the Seongsu branch and from the front on 2970:
/// https://mediahub.seoul.go.kr/archives/2013959
/// https://commons.wikimedia.org/wiki/File:Seoul_Metro_2000_(2nd-gen),_Line_2,_Gangbyeon_(20250817)_(54776424027).jpg
/// The width of a fan served as the ruler, so the places along the car are estimates.
pub fn line_two_roof(m: &CoachMesh, f: &TrainSpec, cab: bool) {
    let y = f.height - 0.06;
    flat_unit(m, y, [2.7, 5.4], -1.);
    flat_unit(m, y, [5.8, 8.5], 1.);
    if !cab {
        return;
    }
    flat_unit(m, y, [-9.05, -6.4], 0.);
    if m.distant {
        return;
    }
    let grey = rgb(0x8d8f8d);
    m.rod(PAINT, grey, [0., y, -5.95], [0., y + 0.13, -5.95], 0.3, 18., 0.24, true);
    // The aerial between the front edge of the roof and the unit.
    m.rod(TRIM, rgb(0x55585a), [0., y, -9.27], [0., y + 0.17, -9.27], 0.09, 10., 0.03, true);
}

/// Half the width with the height of each corner above the foot, from the outside in.
const FLAT_UNIT: [UV; 3] = [[1.1, 0.], [1.1, 0.24], [0.78, 0.46]];
/// `fans` is the end with the two fans, or 0.
fn flat_unit(m: &CoachMesh, y: f64, [a, z]: UV, fans: f64) {
    let color = rgb(0xa8a59e);
    let dark = rgb(0x24282a);
    let outline: Vec<UV> = FLAT_UNIT.iter().map(|[x, h]| [*x, y + h]).chain(FLAT_UNIT.iter().rev().map(|[x, h]| [-x, y + h])).collect();
    let end = |at: f64| -> Vec<V> { outline.iter().map(|[x, h]| [*x, *h, at]).collect() };
    m.loft(PAINT, color, &end(a), &end(z), false);
    for at in [a, z] {
        m.fill(PAINT, tint(color, 0.94), &flat_at(at), &outline);
    }
    if m.distant {
        return;
    }
    let top = y + FLAT_UNIT[2][1];
    // Seams of the lids.
    let lid = 0.66;
    for x in [-lid, lid] {
        m.box_(TRIM, rgb(0x6d6d69), [x, top, (a + z) / 2.], [0.01, 0.005, z - a]);
    }
    for t in [0.36, 0.68] {
        let at = if fans < 0. { mix(z, a, t) } else { mix(a, z, t) };
        m.box_(TRIM, rgb(0x6d6d69), [0., top, at], [lid * 2., 0.005, 0.01]);
    }
    if fans == 0. {
        return;
    }
    // Along the unit from the end with the fans.
    let from = |d: f64| if fans < 0. { a + d } else { z - d };
    for d in SIDES {
        let hub = [d * 0.38, from(0.42)];
        m.rod(TRIM, tint(color, 0.8), [hub[0], top - 0.004, hub[1]], [hub[0], top + 0.012, hub[1]], 0.3, 24., 0.29, true);
        m.rod(RUBBER, dark, [hub[0], top + 0.012, hub[1]], [hub[0], top + 0.015, hub[1]], 0.27, 24., 0.27, true);
        if m.detailed {
            let disc = |u: f64, v: f64| [hub[0] + u, top + 0.019, hub[1] + v];
            for i in js::range(0., 5.) {
                let t = i * js::PI * 2. / 5. + 0.4;
                let at = |r: f64, turn: f64| [r * js::cos(t + turn), r * js::sin(t + turn)];
                m.fill(TRIM, rgb(0x7f8584), &disc, &[at(0.05, 0.), at(0.255, 0.1), at(0.255, 0.75), at(0.05, 0.9)]);
            }
            m.rod(TRIM, rgb(0x8d9290), [hub[0], top + 0.018, hub[1]], [hub[0], top + 0.03, hub[1]], 0.055, 12., 0.05, true);
        }
        // Slotted panels on the slope and on the side below it.
        let slope = |u: f64, v: f64| {
            let [p, q] = [FLAT_UNIT[1], FLAT_UNIT[2]];
            [d * (mix(p[0], q[0], v) + 0.005), y + mix(p[1], q[1], v) + 0.007, u]
        };
        let side = |u: f64, v: f64| [d * (FLAT_UNIT[1][0] + 0.006), y + FLAT_UNIT[1][1] * v, u];
        for face in [&slope as Surface, &side] {
            for start in [0.12, 0.6] {
                let [p, q] = [from(start), from(start + 0.42)];
                m.sheet(RUBBER, dark, face, js::min(p, q), 0.14, js::max(p, q), 0.86, None);
                if m.detailed {
                    for i in js::range(0., 8.) {
                        let at = js::min(p, q) + 0.42 * (i + 0.5) / 8.;
                        let raised = |u: f64, v: f64| {
                            let [x, h, z] = face(u, v);
                            [x + d * 0.004, h + 0.004, z]
                        };
                        m.sheet(PAINT, color, &raised, at - 0.011, 0.14, at + 0.011, 0.86, None);
                    }
                }
            }
        }
        // Latches of the lid.
        if m.detailed {
            for at in [1.5, 2.2] {
                m.box_(RUBBER, dark, slope(from(at), 0.8), [0.05, 0.02, 0.12]);
            }
        }
    }
}

/// 1204, 1209 and 1109: a rounded air conditioner over the first half of each
/// car, lamps and aerials at the nose, and cables that drop into the gap between
/// the cars. Behind the air conditioner the car with the higher number has two
/// long resistors and a dark blower, the other a flat round fan and one short
/// box on legs. Sizes are estimates.
/// https://2427junction.com/61a-8gp02.jpg https://2427junction.com/61a-8gp04.jpg
fn gimpo(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let nose = -f.length / 2.;
    let y = f.height - 0.05;
    let silver = rgb(0x9c9a9a);
    let unit = [nose + 2.2, nose + 5.75];
    cowl(m, silver, 1.98, y, 0.36, unit, [0.5, 0.6]);
    // The openings are not in the same place on the two sides.
    for (d, from, to, count) in [(1., 0.3, 1.15, 2.), (1., 2.1, 2.4, 1.), (-1., 1.6, 2.4, 2.), (-1., 2.7, 2.95, 1.)] {
        louvres_on(m, d, 0.965, y + 0.17, 0.16, [unit[0] + from, unit[0] + to], count);
    }
    let beige = rgb(0xa89a8b);
    let resistor = |z: f64, long: f64| {
        m.box_(PAINT, beige, [0., y + 0.21, z], [1.5, 0.2, long]);
        for q in SIDES {
            m.box_(TRIM, rgb(0x5d544d), [0., y + 0.07, z + q * long * 0.4], [1.42, 0.12, 0.09]);
        }
        louvres(m, 0.745, y + 0.22, 0.12, [z - long / 2. + 0.07, z + long / 2. - 0.07], 3.);
    };
    if rear {
        resistor(nose + 7.05, 1.75);
        resistor(nose + 8.85, 1.75);
        m.box_(TRIM, rgb(0x2a2c2f), [0., y + 0.09, nose + 10.7], [1.3, 0.14, 1.5]);
        m.rod(TRIM, rgb(0x33363a), [-0.62, y + 0.25, nose + 11.05], [0.62, y + 0.25, nose + 11.05], 0.2, 14., 0.2, true);
        m.box_(PAINT, beige, [0., y + 0.2, nose + 10.1], [1.2, 0.24, 0.34]);
    } else {
        m.rod(TRIM, rgb(0x3a3534), [0., y - 0.02, nose + 7.35], [0., y + 0.09, nose + 7.35], 0.56, 24., 0.56, true);
        m.rod(PAINT, rgb(0xa79f95), [0., y + 0.09, nose + 7.35], [0., y + 0.31, nose + 7.35], 0.62, 24., 0.62, true);
        m.rod(PAINT, rgb(0xb3aba1), [0., y + 0.31, nose + 7.35], [0., y + 0.34, nose + 7.35], 0.62, 24., 0.56, true);
        resistor(nose + 9.3, 1.55);
    }
    if m.distant {
        return;
    }
    for d in SIDES {
        // A round lamp on a foot, and a white dome on a brown base behind it.
        let [x, z] = [d * 0.8, nose + 0.68];
        m.box_(TRIM, rgb(0x8a7d72), [x, y + 0.02, z], [0.2, 0.09, 0.16]);
        m.rod(TRIM, rgb(0xb5a696), [x, y + 0.19, z - 0.07], [x, y + 0.19, z + 0.07], 0.085, 14., 0.085, true);
        m.rod(GEL, rgb(0xdca878), [x, y + 0.19, z - 0.085], [x, y + 0.19, z - 0.07], 0.062, 14., 0.07, true);
        let z = nose + 1.45;
        m.rod(TRIM, rgb(0x6b5648), [x, y - 0.06, z], [x, y + 0.1, z], 0.085, 14., 0.08, true);
        m.rod(PAINT, rgb(0xd5d0c8), [x, y + 0.1, z], [x, y + 0.24, z], 0.066, 14., 0.05, true);
    }
    // The horn over the middle of the front.
    m.rod(TRIM, rgb(0x8d8078), [0., y + 0.12, nose + 0.66], [0., y + 0.12, nose + 0.86], 0.085, 16., 0.06, true);
    m.rod(RUBBER, rgb(0x4b3f39), [0., y + 0.12, nose + 0.656], [0., y + 0.12, nose + 0.66], 0.065, 16., 0.065, true);
    // High-voltage boxes at the inner end.
    let near = g.back - 0.62;
    m.housing(TRIM, rgb(0x2d3236), [0.42, y + 0.12, near], [0.34, 0.2, 0.62], 0.05, 'z', 3.);
    for k in js::range(0., 3.) {
        let x = 0.36 + 0.07 * k;
        let end = f.length / 2.;
        let path = [
            [x, y + 0.13, near + 0.28],
            [x, y + 0.13, g.back - 0.1],
            [x + 0.04, y + 0.02, g.back + 0.07],
            [x + 0.1, y - 0.19 - 0.04 * k, end - 0.03],
            [x + 0.12, y - 0.21 - 0.04 * k, end],
        ];
        m.tube(RUBBER, rgb(0x1a1d1f), &path, 0.027, 7., false);
    }
    // Grey folds between the cars, up to the sides.
    for d in SIDES {
        for k in js::range(0., 5.) {
            let z = g.back + 0.022 + 0.043 * k;
            let x = d * (g.half - 0.03);
            m.rod(RUBBER, rgb(0x747677), [x, f.floor - 0.02, z], [x, f.floor + 1.93, z], 0.022, 7., 0.022, true);
        }
    }
}

/// 1001B: a long low cover in body colour with a raised part over the middle
/// of the car, and a black aerial above the windscreen. Sizes are estimates.
/// https://2427junction.com/61a-8i102.jpg https://2427junction.com/61a-8i105.jpg
fn maglev(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let nose = -f.length / 2.;
    let y = f.height - 0.045;
    let paint = f.body;
    cowl(m, paint, 1.78, y, 0.16, [nose + 1.9, nose + 10.6], [0.6, 0.35]);
    cowl(m, paint, 1.66, y + 0.08, 0.24, [nose + 5.4, nose + 10.3], [0.5, 0.4]);
    louvres(m, 0.812, y + 0.2, 0.09, [nose + 7., nose + 9.7], 6.);
    cowl(m, paint, 1.4, y, 0.2, [g.back - 1.25, g.back - 0.1], [0.12, 0.12]);
    if !m.distant {
        m.housing(RUBBER, rgb(0x16191c), [0., y + 0.09, nose + 1.5], [0.56, 0.17, 0.36], 0.05, 'x', 4.);
        for z in [0.2, 0.55, 0.9] {
            m.box_(TRIM, rgb(0x2b2f32), [0., y + 0.21, g.back - 1.2 + z], [0.5, 0.05, 0.1]);
        }
    }
}

pub fn rooftop(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    match &*f.code {
        "Km" => gimpo(m, f, g, rear),
        "Kp" => maglev(m, f, g),
        _ => {}
    }
}
