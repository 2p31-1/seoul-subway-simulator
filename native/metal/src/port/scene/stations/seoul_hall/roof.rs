//! 서울역 지붕. 서울연구원 경관기록 06U02204Dc12000, 06X03901Dc22000,
//! 05X04806Dc6000, 05X05001Dc6000 및 남단 04X01607db0000.
//! 세 구역의 경계는 기존 역사에 맞췄다. 높이와 세부 간격은 사진 비례로 추정했다.
use super::*;

const FOLDED: u32 = 0xb5babc;
const STEEL: u32 = 0xb9bec1;
const PALE: u32 = 0xd7dad8;
const WEB: u32 = 0x6a747a;
const TRIM: u32 = 0x8a949a;
const SHADOW: u32 = 0x485156;
const TOP: f64 = ROOF + 0.32;
const SHED_START: f64 = 1375.;
const CURVE: f64 = 1515.;

fn lift([x, y, z]: Point, dy: f64) -> Point {
    [x, y + dy, z]
}

fn along(a: Point, b: Point, t: f64) -> Point {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

// Corners run along the western edge first. Show only the top and soffit
// inside a roof. Close its perimeter once, omitting all interior end walls.
fn sheet(s: &Site<'_>, face: [Point; 4], gauge: f64, tint: u32, lining: u32) {
    s.quad(Mat::BASE, face, tint);
    let [a, b, c, d] = face.map(|p| lift(p, -gauge));
    s.quad(Mat::BASE, [d, c, b, a], lining);
}

fn lip(s: &Site<'_>, a: Point, b: Point, gauge: f64, tint: u32) {
    s.quad(Mat::STEEL, [lift(a, -gauge), lift(b, -gauge), b, a], tint);
}

fn cuts(a: f64, b: f64, n: i32, draw: impl Fn(f64, f64)) {
    let at = |i| a + (b - a) * f64::from(i) / f64::from(n);
    for i in 0..n {
        draw(at(i), at(i + 1));
    }
}

fn flat(s: &Site<'_>, [w, e]: [f64; 2], [n, z]: [f64; 2], y: f64, tint: u32) {
    s.quad(Mat::BASE, [[w, y, n], [w, y, z], [e, y, z], [e, y, n]], tint);
}

/// Flat roof above the northern parking decks. The change of colour at
/// the end of the open parking level meets the corresponding facade bay.
fn terrace(s: &Site<'_>, [north, south, west, east]: [f64; 4]) {
    let (w, e) = (west - 0.54, east + 0.54);
    let a = north - 0.54;
    let strip = |n: f64, z: f64| {
        let shade = if n < 1154. { 0x92a99e } else { 0xaaaead };
        cuts(w, e, 8, |l, r| {
            let corners = [[l, TOP, n], [l, TOP, z], [r, TOP, z], [r, TOP, n]];
            sheet(s, corners, TOP - ROOF, shade, 0x8b9092);
            if n == a {
                lip(s, corners[3], corners[0], TOP - ROOF, FOLDED);
            }
        });
        for x in [w, e] {
            let (u, v) = if x == w { (n, z) } else { (z, n) };
            lip(s, [x, TOP, u], [x, TOP, v], TOP - ROOF, FOLDED);
            s.bar(Mat::BASE, [x, TOP + 0.29, n], [x, TOP + 0.29, z], 0.29, 0.66, 0xc5c8c6);
        }
    };
    cuts(a, 1154., 4, strip);
    cuts(1154., south, 6, strip);
}

/// Flat-topped lift houses and metal ventilation cabinets stand above the
/// parking decks. No sign boards or logos on the enclosure.
fn core(s: &Site<'_>, x: f64, z: f64, w: f64, d: f64, h: f64) {
    s.block(Mat::BASE, [x, TOP + h / 2., z], [w, h, d], 0xb4b9b9);
    s.block(Mat::STEEL, [x, TOP + h + 0.09, z], [w + 0.36, 0.18, d + 0.36], 0xcaced0);
    for side in [-1., 1.] {
        let face = z + side * (d / 2. + 0.04);
        s.block(Mat::STEEL, [x, TOP + 0.54 * h, face], [w * 0.53, h * 0.34, 0.12], SHADOW);
        s.detail([x, TOP + h, face], |s| {
            for i in 0..4 {
                let y = TOP + h * (0.398 + f64::from(i) * 0.09);
                s.block(Mat::STEEL, [x, y, face + side * 0.078], [w * 0.53, 0.052, 0.056], TRIM);
            }
        });
    }
}

/// Round cooling equipment seen behind the step in the roof, #1627 and
/// #53182. The neck, lower skirt and the dark opening share one axis.
fn cooler(s: &Site<'_>, x: f64, z: f64) {
    let at = |k: i32, r: f64, y: f64| {
        let (u, v) = (f64::from(k % 10) * std::f64::consts::TAU / 10.).sin_cos();
        [x + r * u, TOP + y, z + r * v]
    };
    let rows = [(1.78, 0.), (2.26, 0.86), (2.20, 2.52), (1.16, 3.35), (1.16, 3.61)];
    for i in 0..10 {
        for (j, row) in rows.windows(2).enumerate() {
            let [(r, y), (q, h)] = [row[0], row[1]];
            let tone = if j == 0 || j == 3 { WEB } else { 0xd2d1ca };
            s.quad(Mat::STEEL, [at(i, r, y), at(i + 1, r, y), at(i + 1, q, h), at(i, q, h)], tone);
        }
        s.quad(Mat::BASE, [at(i, 1.16, 3.61), at(i + 1, 1.16, 3.61), at(i + 1, 0.55, 3.61), at(i, 0.55, 3.61)], 0x363c3e);
    }
    s.block(Mat::STEEL, [x, TOP + 3.54, z], [1.2, 0.10, 1.2], WEB);
}

fn north(s: &Site<'_>) {
    // Stair towers aligned with the projecting bays in the north wall.
    for x in [-670., -610.] {
        s.block(Mat::BASE, [x, ROOF + 0.16, 1089.23], [10., 0.32, 2.46], FOLDED);
        core(s, x, 1093.5, 10., 11., if x < -650. { 4.4 } else { 5.8 });
    }
    core(s, -639., 1104., 12., 9., 7.9);
    for (i, x) in [-692., -677., -662., -647., -632., -617., -602.].into_iter().enumerate() {
        let shade = if i % 2 == 0 { TRIM } else { WEB };
        s.block(Mat::BASE, [x, TOP + 0.39, 1154.], [15., 0.82, 0.34], shade);
    }
    // Continuous service spines, broken into short runs at the expansion joints.
    for x in [-675., -617.] {
        cuts(1161., 1241., 5, |n, z| {
            let m = (n + z) / 2.;
            s.block(Mat::BASE, [x, TOP + 1.63, m], [9., 3.26, z - n], 0xb1b5b4);
            s.block(Mat::STEEL, [x, TOP + 3.42, m], [9.24, 0.32, z - n], 0xcacdca);
            s.block(Mat::STEEL, [x - 5.55, TOP + 0.62, m], [1.67, 1.24, z - n], TRIM);
        });
    }
    for i in 0..5 {
        cooler(s, -658. + f64::from(i) * 5.8, 1134.);
    }
    for (x, z, w, d, h) in [
        (-692., 1126., 7., 12., 3.4),
        (-595., 1138., 7., 9., 3.2),
        (-653., 1174., 8., 16., 5.6),
        (-642., 1237., 10., 14., 5.1),
        (-631., 1265., 14., 11., 3.9),
        (-603., 1275., 9., 12., 5.3),
    ] {
        core(s, x, z, w, d, h);
    }
    // Painted parking lines become a fine texture from the platform views.
    for x in [-697., -652., -639., -600.] {
        cuts(1164., 1234., 5, |n, z| {
            if (x == -652. && n < 1192.) || (x == -639. && z > 1220.) {
                return;
            }
            s.detail([x, TOP, (n + z) / 2.], |s| {
                flat(s, [x - 2.48, x - 2.38], [n, z], TOP + 0.025, 0xe3ded1);
                for i in 0..5 {
                    let a = n + f64::from(i) * 2.8;
                    flat(s, [x - 2.38, x + 2.48], [a, a + 0.105], TOP + 0.025, 0xe3ded1);
                }
            });
        });
    }
}

/// The high hall sweeps towards the south in plan (#21177, #21598,
/// #23221). End points follow the nine bays of each glazed entrance.
/// At the plaza the first three bays sit over the darker part of the wall.
fn wing(x: f64, bay: f64) -> Point {
    let t = ((x + 704.9) / 150.8).clamp(0., 1.);
    let bulge = 4. * t * (1. - t);
    let east = (bay.min(6.) * 6. + (bay - 6.).max(0.) * (16.55 / 3.)) / 52.55;
    let u = bay / 9. * (1. - t) + east * t;
    let z = 1260. + 32. * t + 10.75 * bulge + (50. + 2.55 * t) * u;
    [x, 23.04 + 4.08 * u + bulge * 2.78, z]
}

const WING: f64 = 0.38;
const BOW_DEPTH: f64 = 1.50;

fn axis(i: i32) -> f64 {
    match i {
        -1 => -711.8,
        0 => -704.9,
        13 => -554.1,
        14 => -547.2,
        _ => -706. + f64::from(i) * 153. / 13.,
    }
}

/// The lower roof follows the curved plan of the high hall. Leave the
/// whole space inside its clerestory open up to the exposed bow trusses.
fn shoulders(s: &Site<'_>) {
    let [n, z, w, e] = s.sides[1];
    let at = |x, z| [x, TOP, z];
    let face = |a, b, c, d| sheet(s, [a, b, c, d], TOP - ROOF, 0xadb5b3, 0x8b9092);
    let edge = |a, b| lip(s, a, b, TOP - ROOF, FOLDED);
    // End faces where the two buildings have different widths.
    edge(at(s.sides[0][2] - 0.54, n), at(w - 0.54, n));
    cuts(s.sides[0][3] + 0.54, e + 0.54, 2, |a, b| edge(at(b, n), at(a, n)));
    for i in 0..13 {
        let (l, r) = (axis(i), axis(i + 1));
        let sill = |x, bay| at(x, wing(x, bay)[2]);
        let (a, b, c, d) = (sill(l, 0.), sill(l, 9.), sill(r, 9.), sill(r, 0.));
        cuts(0., 1., 3, |u, v| {
            let p = |t| along(at(l, n), a, t);
            let q = |t| along(at(r, n), d, t);
            face(p(u), p(v), q(v), q(u));
        });
        cuts(0., 1., 2, |u, v| {
            let p = |t| along(b, at(l, z + 0.54), t);
            let q = |t| along(c, at(r, z + 0.54), t);
            face(p(u), p(v), q(v), q(u));
        });
        edge(a, d);
        edge(c, b);
        edge(at(l, z + 0.54), at(r, z + 0.54));
    }
    for (l, r, west) in [(w - 0.54, axis(0), true), (axis(13), e + 0.54, false)] {
        let inside = if west { r } else { l };
        cuts(n, z + 0.54, 5, |u, v| {
            face(at(l, u), at(l, v), at(r, v), at(r, u));
            if west {
                edge(at(l, u), at(l, v));
            } else {
                edge(at(r, v), at(r, u));
            }
        });
        cuts(wing(inside, 0.)[2], wing(inside, 9.)[2], 3, |u, v| {
            let (a, b) = (at(inside, u), at(inside, v));
            if west {
                edge(b, a);
            } else {
                edge(a, b);
            }
        });
        edge(at(l, z + 0.54), at(r, z + 0.54));
    }
}

/// Upper glazing sits back behind the beams. `a,b` follow the outer
/// boundary from above, with the outside of the window to the right.
fn clerestory(s: &Site<'_>, a: Point, b: Point, tint: u32) {
    let sill = |[x, _, z]: Point| [x, TOP, z];
    let lower = |p| lift(p, -WING + 0.04);
    let panes = [sill(a), sill(b), lower(b), lower(a)];
    s.quad(Mat::BASE, panes, tint);
    s.quad(Mat::BASE, [panes[3], panes[2], panes[1], panes[0]], 0x55717b);
    s.bar(Mat::STEEL, sill(a), lower(a), 0.31, 0.31, STEEL);
    s.bar(Mat::STEEL, lower(a), lower(b), 0.28, 0.29, FOLDED);
    s.detail(along(a, b, 0.5), |s| {
        for i in 1..4 {
            let q = along(a, b, f64::from(i) * 0.25);
            s.bar(Mat::STEEL, sill(q), lower(q), 0.085, 0.085, TRIM);
        }
    });
}

/// East and west returns, Y-shaped ends, outriggers and fine ribs under
/// the projecting eaves (#26422, #26424, #19750, #27370).
fn entrance(s: &Site<'_>, sign: f64) {
    let edge = if sign > 0. { -553. } else { -706. };
    let at = |offset: f64, bay| wing(edge + sign * offset, bay);
    for i in 0..=9 {
        let j = f64::from(i);
        let foot = at(0., j);
        let spring = lift(foot, -1.32);
        let tip = lift(at(5.8, j), -0.51);
        s.bar(Mat::STEEL, [foot[0], ROOF, foot[2]], lift(foot, -WING), 0.28, 0.31, PALE);
        s.bar(Mat::STEEL, spring, tip, 0.18, 0.23, STEEL);
        s.bar(Mat::STEEL, lift(at(-1.1, j), -0.49), tip, 0.17, 0.24, PALE);
        if i == 0 || i == 9 {
            let reach = if i == 0 { -0.6 } else { 9.6 };
            s.bar(Mat::STEEL, spring, lift(at(4.8, reach), -0.51), 0.29, 0.32, PALE);
        }
        s.detail(spring, |s| {
            for k in 0..5 {
                let a = along(spring, tip, f64::from(k) / 5.);
                let b = along(spring, tip, f64::from(k + 1) / 5.);
                s.bar(Mat::STEEL, a, [b[0], tip[1], b[2]], 0.07, 0.07, PALE);
            }
        });
        if i < 9 {
            let (a, b) = (at(-1.1, j), at(-1.1, j + 1.));
            let dark = sign > 0. && i < 3;
            let (u, v) = if sign > 0. { (b, a) } else { (a, b) };
            clerestory(s, u, v, if dark { 0x364750 } else { 0x335966 });
            s.detail(foot, |s| {
                for k in 1..9 {
                    let t = j + f64::from(k) / 9.;
                    let rib = |x, q| lift(at(x, q), -WING - 0.04);
                    let [a, b, c, d] = [rib(-1., t), rib(5.8, t), rib(5.8, t + 0.017), rib(-1., t + 0.017)];
                    s.quad(Mat::STEEL, if sign > 0. { [a, b, c, d] } else { [d, c, b, a] }, WEB);
                }
                for x in [1.45, 3.8] {
                    s.bar(Mat::STEEL, lift(at(x, j), -0.51), lift(at(x, j + 1.), -0.51), 0.10, 0.15, STEEL);
                }
            });
        }
    }
}

fn central(s: &Site<'_>) {
    shoulders(s);
    let bay = |j: i32| match j {
        -1 => -0.6,
        10 => 9.6,
        _ => f64::from(j),
    };
    for i in -1..14 {
        let (l, r) = (axis(i), axis(i + 1));
        for j in -1..10 {
            let (n, z) = (bay(j), bay(j + 1));
            let (a, b, c, d) = (wing(l, n), wing(l, z), wing(r, z), wing(r, n));
            let color = [0xd4d6d6, 0xd0d3d3, 0xd2d4d3][(i + 1) as usize % 3];
            sheet(s, [a, b, c, d], WING, color, 0x8b8d8b);
            for (edge, p, q) in [(i == -1, a, b), (i == 13, c, d), (j == -1, d, a), (j == 9, b, c)] {
                if edge {
                    lip(s, p, q, WING, PALE);
                    s.bar(Mat::STEEL, p, q, 0.16, 0.108, STEEL);
                }
            }
            if i >= 0 {
                // Standing seams, following the changing sweep rather than
                // cutting through it with a long straight line.
                s.quad(
                    Mat::STEEL,
                    [lift(a, 0.038), lift(b, 0.038), lift(along(b, c, 0.012), 0.038), lift(along(a, d, 0.012), 0.038)],
                    TRIM,
                );
            }
            if (0..13).contains(&i) && (1..=9).contains(&j) && j % 2 == 1 {
                // The station architect describes a 20 m high waiting hall
                // with exposed bow trusses (AURIC 131952). Place each lower
                // chord inside the glazing and brace it to the roof above.
                s.detail(along(a, d, 0.5), |s| truss(s, a, d, BOW_DEPTH, 0.55));
            }
        }
        if (0..13).contains(&i) {
            clerestory(s, wing(r, 0.), wing(l, 0.), 0x314b53);
            clerestory(s, wing(l, 9.), wing(r, 9.), 0x355661);
        }
    }
    for sign in [-1., 1.] {
        entrance(s, sign);
    }
    // The rounded north return in the east elevation has its own slim
    // coping, lower than the pointed corner of the high roof.
    cuts(1250., 1274., 12, |a, b| {
        let end = |z: f64| {
            let u = (z - 1262.) / 12.;
            [-552.38 - 0.72 * u * u, TOP + 0.38, z]
        };
        let (p, q) = (end(a), end(b));
        let (l, r) = ([-557., p[1], a], [-557., q[1], b]);
        s.quad(Mat::BASE, [l, r, q, p], FOLDED);
        lip(s, q, p, 0.38, PALE);
        lip(s, l, r, 0.38, TRIM);
        if a == 1250. {
            lip(s, p, l, 0.38, PALE);
        }
        if b == 1274. {
            lip(s, r, q, 0.38, PALE);
        }
    });
}

/// Low crosswise roof in front of the glass hall (#23221). Narrow roof
/// lights interrupt the grey field, with each pane between two frame lines.
fn cross_height(z: f64) -> f64 {
    let t = (z - 1345.) / (SHED_START - 1345.);
    17.6 - 0.90 * t
}

fn transverse(s: &Site<'_>) {
    let [north, _, west, east] = s.sides[2];
    cuts(west, east, 14, |l, r| {
        let end = r - 1.45;
        cuts(north, SHED_START, 2, |a, b| {
            let point = |x, z| [x, cross_height(z), z];
            let (p, q, u, v) = (point(l, a), point(l, b), point(r, b), point(r, a));
            let (j, k) = (point(end, a), point(end, b));
            sheet(s, [p, q, k, j], 0.36, 0xa3a29d, 0x909393);
            sheet(s, [j, k, u, v], 0.36, 0x70888d, 0x809599);
            if l == west {
                lip(s, p, q, 0.36, PALE);
            }
            if r == east {
                lip(s, u, v, 0.36, PALE);
            }
            if a == north {
                lip(s, v, p, 0.36, STEEL);
            }
            if b == SHED_START {
                lip(s, q, u, 0.36, PALE);
            }
            s.bar(Mat::STEEL, lift(p, -0.48), lift(q, -0.48), 0.20, 0.28, STEEL);
            s.detail(along(j, k, 0.5), |s| {
                s.bar(Mat::STEEL, j, k, 0.15, 0.16, PALE);
                for i in 1..5 {
                    let t = f64::from(i) / 5.;
                    let strip = [along(j, k, t), along(j, k, t + 0.005), along(v, u, t + 0.005), along(v, u, t)];
                    s.quad(Mat::STEEL, strip.map(|v| lift(v, 0.045)), STEEL);
                }
            });
        });
    });
}

/// Three separate train sheds. Gaps between roofs admit daylight even
/// from a low point on the central tracks (#53598). The two outer roofs
/// rise towards the blue barrel vault. Ten cross seams are visible from
/// the south-west (#1627, #21177). The pitch and rise are estimates.
const SHEDS: [[f64; 2]; 3] = [[-706., -668.], [-667., -617.], [-616., -578.]];
const BAYS: i32 = 10;
const PITCH: f64 = (CURVE - SHED_START) / BAYS as f64;
const GAUGE: f64 = 0.27;

fn arch(span: usize, x: f64, z: f64) -> Point {
    let [a, b] = SHEDS[span];
    let u = (x - a) / (b - a);
    let bend = 4. * u * (1. - u);
    let h = if span == 1 {
        16.08 + 2.24 * bend
    } else {
        let inward = if span == 0 { u } else { 1. - u };
        let fold = 1. - (2. * ((z - SHED_START) / PITCH).fract() - 1.).abs();
        13.85 + 2.04 * inward + 0.64 * bend + 0.28 * fold
    };
    [x, h, z]
}

/// Longitudinal ribs and lower chords are open steel channels. Drop the
/// two end faces where each channel runs straight into the next segment.
fn channel(s: &Site<'_>, a: Point, b: Point, w: f64, h: f64) {
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let t = w * 0.5 / dx.hypot(dz);
    let side = |[x, y, z]: Point, d: f64| [x - dz * t * d, y + h * 0.5, z + dx * t * d];
    let [p, q, u, v] = [side(a, 1.), side(b, 1.), side(b, -1.), side(a, -1.)];
    lip(s, p, q, h, STEEL);
    lip(s, u, v, h, STEEL);
    s.quad(Mat::STEEL, [v, u, q, p].map(|p| lift(p, -h)), TRIM);
}

/// Shallow open web beneath a transverse seam. In the high hall the
/// lower chord is set back, giving the frame depth in the third axis.
fn truss(s: &Site<'_>, a: Point, b: Point, depth: f64, setback: f64) {
    let chord = |[x, y, z]: Point| [x, y - depth, z - setback];
    let (p, q) = (chord(a), chord(b));
    channel(s, p, q, 0.135, 0.164);
    let mid = along(p, q, 0.5);
    for head in [a, b] {
        let end = lift(head, -0.23);
        let web = [lift(end, -0.052), lift(mid, -0.052), lift(mid, 0.052), lift(end, 0.052)];
        s.quad(Mat::STEEL, web, PALE);
        let [a, b, c, d] = web;
        s.quad(Mat::STEEL, [d, c, b, a], PALE);
    }
}

fn shed(s: &Site<'_>, span: usize) {
    let [w, e] = SHEDS[span];
    let glazed = span == 1;
    let panels = if glazed { 10 } else { 6 };
    for i in 0..panels {
        let x = |k| w + (e - w) * f64::from(k) / f64::from(panels);
        let (l, r) = (x(i), x(i + 1));
        for j in 0..2 * BAYS {
            let z = |k| SHED_START + f64::from(k) * PITCH / 2.;
            let (a, b) = (z(j), z(j + 1));
            let (p, q, u, v) = (arch(span, l, a), arch(span, l, b), arch(span, r, b), arch(span, r, a));
            let (top, under) = if glazed {
                // A backed piece of blue glazing keeps the distant silhouette
                // and lets the framing read without stacking translucent faces.
                ([0x79969a, 0x809ea0, 0x819fa3][(i + j) as usize % 3], 0x81989a)
            } else {
                (if j % 2 == 0 { 0xb9b6b0 } else { 0xc6c3bd }, 0x92989b)
            };
            sheet(s, [p, q, u, v], GAUGE, top, under);
            if i == 0 {
                lip(s, p, q, GAUGE, STEEL);
            }
            if i + 1 == panels {
                lip(s, u, v, GAUGE, STEEL);
            }
            if j == 0 {
                lip(s, v, p, GAUGE, TRIM);
            }
            if j + 1 == 2 * BAYS {
                lip(s, q, u, GAUGE, PALE);
                truss(s, q, u, 1.29, 0.);
            }
            if i > 0 {
                let strip = [p, q, along(q, u, 0.031), along(p, v, 0.031)];
                s.quad(Mat::STEEL, strip.map(|p| lift(p, 0.048)), if glazed { FOLDED } else { TRIM });
            }
            if j % 2 == 0 {
                let strip = [p, along(p, q, 0.054), along(v, u, 0.054), v];
                s.quad(Mat::STEEL, strip.map(|p| lift(p, 0.095)), if glazed { PALE } else { WEB });
                s.detail(along(p, v, 0.5), |s| truss(s, p, v, 1.29, 0.));
            }
            if glazed {
                s.detail(along(q, v, 0.5), |s| {
                    let (a, b) = (along(p, v, 0.5), along(q, u, 0.5));
                    channel(s, lift(a, -0.31), lift(b, -0.31), 0.093, 0.119);
                    for t in [0.25, 0.5, 0.75] {
                        s.quad(
                            Mat::STEEL,
                            [along(p, q, t), along(p, q, t + 0.013), along(v, u, t + 0.013), along(v, u, t)].map(|v| lift(v, 0.035)),
                            STEEL,
                        );
                    }
                });
            }
        }
    }
}

fn masts(s: &Site<'_>) {
    for (x, outer) in [(-666., -669.), (-618., -615.)] {
        for i in (1..BAYS).step_by(2) {
            let z = SHED_START + f64::from(i) * PITCH;
            let joint = [x, 15.05, z];
            let top = [x, 23.76, z];
            s.bar(Mat::STEEL, joint, top, 0.32, 0.36, PALE);
            let other = arch(if outer < x { 0 } else { 2 }, outer, z);
            s.bar(Mat::STEEL, joint, lift(other, -0.24), 0.18, 0.23, STEEL);
            for sign in [-1., 1.] {
                let p = arch(1, x, z + sign * PITCH);
                s.bar(Mat::STEEL, lift(top, -0.46), p, 0.069, 0.075, STEEL);
            }
            s.detail(top, |s| {
                for y in [16.6, 23.3] {
                    s.block(Mat::STEEL, [x, y, z], [0.47, 0.15, 0.52], TRIM);
                }
            });
        }
    }
}

fn bearing(span: usize, x: f64, z: f64) -> Point {
    let [a, b] = SHEDS[span];
    let x = x.clamp(a + 0.35, b - 0.35);
    let p = if z < SHED_START { [x, cross_height(z) - 0.36, z] } else { lift(arch(span, x, z), -GAUGE) };
    lift(p, 0.05)
}

fn carry(x: f64, z: f64) -> bool {
    if (BRIDGE[0] - 0.5..=BRIDGE[1] + 0.5).contains(&z) {
        return false;
    }
    // Allow the full section of the column shoe, not only its centre.
    z > BRIDGE[1] || LINKS.iter().all(|[l, r]| x + 0.40 < *l || x - 0.40 > *r)
}

const TIE: f64 = 12.06;

/// Match the steel columns already rising from the six platforms. Across
/// the stair bridge the longitudinal member spans clear above the landings.
fn supports(s: &Site<'_>) {
    for i in 0..6 {
        let span = 2 - i / 2;
        let mut last: Option<Point> = None;
        for [x, z] in s.posts_on(i) {
            if !carry(x, z) {
                continue;
            }
            let top = [x, TIE, z];
            s.bar(Mat::STEEL, [x, SOFFIT, z], top, 0.58, 0.58, STEEL);
            for dx in [-3.35, 3.35] {
                s.bar(Mat::STEEL, [x, 11.82, z], bearing(span, x + dx, z), 0.24, 0.31, FOLDED);
            }
            if let Some(a) = last {
                let n = ((z - a[2]) / 20.).ceil() as i32;
                cuts(0., 1., n, |u, v| s.bar(Mat::STEEL, along(a, top, u), along(a, top, v), 0.22, 0.34, TRIM));
            }
            s.detail(top, |s| {
                // At roads 11/12 the first centre is only 300 mm beyond
                // the south wall. Keep both plates outside the glazing.
                let depth = (2. * (z - s.sides[2][0]) - 0.01).clamp(0.58, 0.80);
                s.block(Mat::STEEL, [x, SOFFIT + 0.16, z], [0.80, 0.32, depth], TRIM);
                s.block(Mat::STEEL, [x, 11.95, z], [0.76, 0.34, depth.min(0.76)], WEB);
            });
            last = Some(top);
        }
    }
}

pub(super) fn draw(s: &Site<'_>) {
    terrace(s, s.sides[0]);
    north(s);
    central(s);
    transverse(s);
    for i in 0..3 {
        shed(s, i);
    }
    masts(s);
    supports(s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bow_follows_the_glazing_and_clears_the_hall() {
        for (x, bay, z) in
            [(-706., 0., 1260.), (-706., 9., 1310.), (-553., 0., 1292.), (-553., 3., 1310.), (-553., 6., 1328.), (-553., 9., 1344.55)]
        {
            assert!((wing(x, bay)[2] - z).abs() < 1e-6);
        }
        for i in 0..=13 {
            let x = axis(i);
            assert!(axis(i + 1) > x);
            assert!(wing(x, 0.)[2] > 1250. && wing(x, 9.)[2] < 1345.54);
            for j in 0..9 {
                let a = wing(x, f64::from(j));
                let b = wing(x, f64::from(j + 1));
                assert!(a[1] - BOW_DEPTH > TOP && b[2] - a[2] > 5.);
            }
        }
        let crown = wing(axis(6), 9.)[1] - BOW_DEPTH - 0.082;
        assert!((crown - DECK - 20.).abs() < 0.02);
    }

    #[test]
    fn shed_branches_meet_faceted_soffits() {
        for (i, [w, e]) in SHEDS.into_iter().enumerate() {
            let count = if i == 1 { 10 } else { 6 };
            let width = (e - w) / f64::from(count);
            for j in 0..count {
                let l = w + f64::from(j) * width;
                for k in 0..=2 * BAYS {
                    let z = SHED_START + f64::from(k) * PITCH * 0.5;
                    let mid = (arch(i, l, z)[1] + arch(i, l + width, z)[1]) * 0.5;
                    let contact = bearing(i, l + width * 0.5, z)[1];
                    assert!(contact > mid - GAUGE && contact < mid);
                    assert!(mid - 1.29 - 0.082 > TIE);
                }
            }
        }
        assert!(arch(1, -642., CURVE)[1] > arch(0, -668., CURVE)[1] + 2.);
        assert!((arch(0, -706., CURVE)[1] - arch(2, -578., CURVE)[1]).abs() < 1e-6);
    }

    #[test]
    fn columns_and_shoes_stay_clear_of_public_walkways() {
        for [w, e] in LINKS {
            for x in [w - 0.39, w, e, e + 0.39] {
                assert!(!carry(x, 1376.));
            }
            assert!(carry(w - 0.5, 1376.) && carry(e + 0.5, 1376.));
        }
        for z in [BRIDGE[0] - 0.49, BRIDGE[0], BRIDGE[1], BRIDGE[1] + 0.49] {
            assert!(!carry(-640., z));
        }
        assert!(carry(-640., BRIDGE[0] - 0.6) && carry(-640., BRIDGE[1] + 0.6));
        assert!(TIE - 0.17 - DECK > 3.5);
    }
}
