//! Yongsan–Noryangjin. The overlapping Warren and variable-depth through
//! trusses are particularly clear in the May 2024 view towards Yeouido:
//! https://commons.wikimedia.org/wiki/File:Cityscape_of_Yeouido_skyscrapers_and_Hangang_Railway_Bridge_20240501113854.jpg
//! Span counts follow src/scene/seoul-bridges.ts. Plate, batten and handrail
//! dimensions are visual estimates from the passenger-window reference.
use super::{Frame, Mesh, Route, Vec3, axis, block, offset, strip, width};

const PAINT: u32 = 0x398869;
const EDGE: u32 = 0x62a887;
const WEB: u32 = 0x204c40;
const RAIL: u32 = 0x728e83;
const TOP: f32 = 8.04;
const PANELS: i32 = 80;
const START: f32 = 1111. * 0.45;
const PITCH: f32 = (1111. - START) / PANELS as f32;

// k starts at 40 on the adjacent decks. The raised shoulders are at the
// two interior supports of each three-span unit, not at every portal.
pub(super) fn height(h: f32, k: i32) -> f32 {
    let i = k - 40;
    if h < TOP || i >= 72 {
        return h;
    }
    let d = (i % 24 - 12).abs();
    h + match (d - 4).abs() {
        0 => 1.95,
        1 => 0.84,
        2 => 0.24,
        _ => 0.,
    }
}

// Three bent faces share a raised crown and a hexagonal footprint. Keep
// the light lip and dark underside even on the shaded side of the train.
fn rivet(m: &mut Mesh, p: Vec3, normal: Vec3) {
    let x = Vec3::Y.cross(normal) * 0.024;
    let y = Vec3::Y * 0.021;
    let rim = [x, x * 0.5 + y, y - x * 0.5, -x, -x * 0.5 - y, x * 0.5 - y];
    let crown = p + normal * 0.016;
    for i in [0, 2, 4] {
        m.tinted_quad(
            [p + rim[i + 1], p + rim[(i + 2) % 6], crown, p + rim[i]],
            [if i == 0 { EDGE } else { WEB }, WEB, 0x93c2a5, WEB],
        );
    }
}

// Local x is across the brace in the side elevation, n points towards
// the train. Do not back the slot with a black quad: at oblique angles
// the dark returns obscure it, but the river is visible straight through.
fn brace(m: &mut Mesh, p: Vec3, q: Vec3, inward: Vec3, detail: bool, scale: f32) {
    let along = q - p;
    let across = along.cross(inward).normalize() * scale;
    let n = across.cross(along).normalize();
    let depth = n * (0.19 * scale);
    for s in [-1., 1.] {
        let inner = across * (s * 0.088);
        let outer = across * (s * 0.247);
        m.quad(p + inner, q + inner, q + outer, p + outer, PAINT);
        m.quad(
            p + inner,
            p + inner - depth,
            q + inner - depth,
            q + inner,
            0x122e29,
        );
        m.quad(
            p + outer,
            p + outer - depth,
            q + outer - depth,
            q + outer,
            WEB,
        );
        if detail {
            let lip = inner + across * (s * 0.018);
            m.quad(
                p + inner,
                q + inner,
                q + lip + n * 0.009,
                p + lip + n * 0.009,
                EDGE,
            );
        }
    }
    let count = if detail { 7 } else { 4 };
    let half = along.normalize() * (0.145 * scale);
    let w = across * 0.24;
    for i in 1..count {
        let c = p.lerp(q, i as f32 / count as f32) + n * 0.017;
        m.quad(
            c - w - half,
            c + w - half,
            c + w + half,
            c - w + half,
            0x478e70,
        );
        if detail {
            let bottom = c - half * along.y.signum();
            m.quad(
                bottom - w,
                bottom + w,
                bottom + w - n * 0.024,
                bottom - w - n * 0.024,
                WEB,
            );
        }
    }
    if detail {
        // Both rows only on the train-facing edges at seated/standing
        // sightlines. No fasteners on the back, upper bays or far decks.
        let pitch = along.length() / count as f32;
        let axis = along.normalize();
        for i in 0..13 {
            let d = 0.225 * (6. + i as f32);
            let on_plate = (d - (d / pitch).round() * pitch).abs() < half.length();
            let c = p + axis * d + n * if on_plate { 0.018 } else { 0.002 };
            for s in [-1., 1.] {
                rivet(m, c + across * (s * 0.19), n);
            }
        }
    }
}

fn node(m: &mut Mesh, f: Frame, x: f32, side: f32, h: f32, detail: bool) {
    block(m, f, [x, h * 0.5, 0.], [0.39, h, 0.32], WEB);
    block(
        m,
        f,
        [x - side * 0.20, h * 0.5, 0.],
        [0.048, h, 0.39],
        PAINT,
    );
    for (y, sign) in [(0.10, 1.), (h, -1.)] {
        let c = f.at(x - side * 0.265, y, 0.);
        let z = f.f;
        let up = f.up * sign;
        let n = -side * f.r;
        let a = c - up * 0.23;
        let b = c + up * 0.77;
        m.quad(
            a - z * 0.99,
            a + z * 0.99,
            b + z * 0.48,
            b - z * 0.48,
            PAINT,
        );
        m.quad(
            b - z * 0.48,
            b + z * 0.48,
            b + z * 0.48 - n * 0.05,
            b - z * 0.48 - n * 0.05,
            EDGE,
        );
        if detail && sign > 0. {
            for row in 0..3 {
                for col in -3..=3 {
                    let pos = c + up * (0.29 + row as f32 * 0.175) + z * (col as f32 * 0.148);
                    rivet(m, pos + n * 0.002, n);
                }
            }
        }
    }
}

// A five-metre running-rail sample owns at most one panel midpoint. Use
// physical north-to-south chainage, not parity of the route sample index.
pub(super) fn segment(m: &mut Mesh, route: &Route, d: f32, crossing: f32, eye: Option<Vec3>) {
    let i = ((crossing - START) / PITCH).floor() as i32;
    let delta = START + (i as f32 + 0.5) * PITCH - crossing;
    if !(0..PANELS).contains(&i) || !(-2.5..2.5).contains(&delta) {
        return;
    }
    let dir = route.dir as f32;
    let sample = |k: i32| route.sample(d + (START + k as f32 * PITCH - crossing) * dir);
    let (a, b) = (sample(i), sample(i + 1));
    let (h, j) = (height(TOP, i + 40), height(TOP, i + 41));
    // Cabin scenery is cached for hundreds of metres (eye=None). Never
    // tie its detail to the moving landscape's build centre.
    let detail = eye.is_none_or(|e| e.distance_squared(axis(a)) < 125. * 125.);
    let edge = |f: Frame, s: f32| offset(f) * 0.5 + s * (width(f) + 0.31);
    for s in [-1., 1.] {
        let (x, y) = (edge(a, s), edge(b, s));
        let inward = -a.r * s;
        let top = a.at(x, h, 0.);
        let end = b.at(y, j, 0.);
        m.beam(top, end, 0.48, 0.46, PAINT);
        m.beam(top, b.at(edge(b, -s), j, 0.), 0.135, 0.15, WEB);
        // Stagger the two webs through the depth of the chord at the X.
        let face = inward * 0.215;
        brace(m, a.at(x, 0.12, 0.) + face, end + face, inward, detail, 1.);
        brace(m, b.at(y, 0.12, 0.), top, inward, detail, 0.79);
        node(m, a, x, s, h, detail);
        if i == PANELS - 1 {
            node(m, b, y, s, j, detail);
        }
    }
    for (k, f, y) in [(i, a, h), (i + 1, b, j)] {
        if k != i && k != PANELS {
            continue;
        }
        let portal = k % 8 == 0;
        // Even the deepest transom stays above the 7.08 m wire support.
        let depth = if portal { 0.89 } else { 0.34 };
        let mid = offset(f) * 0.5;
        let span = width(f) * 2. + 0.62;
        block(m, f, [mid, y - 0.15, 0.], [span, depth, 0.38], PAINT);
        if portal {
            block(m, f, [mid, y - 0.61, 0.], [span, 0.065, 0.56], WEB);
        }
    }
}

pub(super) fn walkway(m: &mut Mesh, a: Frame, b: Frame) {
    for s in [-1., 1.] {
        let x = offset(a) * 0.5 + s * width(a);
        let y = offset(b) * 0.5 + s * width(b);
        strip(
            m,
            a,
            b,
            x - s * 0.81,
            y - s * 0.81,
            -0.14,
            -0.14,
            s * 1.12,
            0.,
            0x979e94,
        );
        strip(
            m,
            a,
            b,
            x - s * 0.81,
            y - s * 0.81,
            -0.65,
            -0.65,
            0.,
            0.51,
            WEB,
        );
        strip(
            m,
            a,
            b,
            x + s * 0.31,
            y + s * 0.31,
            -1.53,
            -1.53,
            0.,
            1.78,
            WEB,
        );
        strip(m, a, b, x, y, -1.53, -1.53, 0.31 * s, 0., WEB);
        strip(m, a, b, x, y, 0.25, 0.25, s * 0.55, 0., PAINT);
        let (x, y) = (x - s * 0.09, y - s * 0.09);
        for (level, radius) in [(0.28, 0.019), (0.62, 0.019), (0.99, 0.028)] {
            let point = |f: Frame, at: f32, i: i32| {
                let (sin, cos) = (std::f32::consts::TAU * i as f32 / 6.).sin_cos();
                f.at(at + radius * cos, level + radius * sin, 0.)
            };
            for i in 0..6 {
                let color = [RAIL, 0x9cb3a6, RAIL, 0x567266, 0x42584f, 0x567266][i as usize];
                m.quad(
                    point(a, x, i),
                    point(b, y, i),
                    point(b, y, i + 1),
                    point(a, x, i + 1),
                    color,
                );
            }
        }
        for t in [0., 0.5] {
            let p = a.at(x, -0.14, 0.).lerp(b.at(y, -0.14, 0.), t);
            m.beam(p, p + a.up * 1.13, 0.047, 0.047, RAIL);
        }
    }
}

// The three neighbouring decks are already sampled north to south.
// Retain the open silhouette but use ribbons for the distant pipework.
pub(super) fn adjacent(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    x: f32,
    y: f32,
    s: f32,
    h: f32,
    k: i32,
    truss: bool,
) {
    strip(
        m,
        a,
        b,
        x - s * 0.53,
        y - s * 0.53,
        -0.24,
        -0.24,
        0.57 * s,
        0.,
        WEB,
    );
    strip(m, a, b, x, y, -1.47, -1.47, 0., 1.61, WEB);
    for level in [0.52, 0.94] {
        strip(m, a, b, x, y, level, level, 0., 0.053, RAIL);
    }
    let posts = if truss { 3 } else { 5 };
    for i in 0..posts {
        let p = a
            .at(x, 0.1, 0.)
            .lerp(b.at(y, 0.1, 0.), i as f32 / posts as f32);
        let up = a.up * 0.88;
        m.quad(p, p + a.f * 0.055, p + a.f * 0.055 + up, p + up, RAIL);
    }
    if !truss {
        return;
    }
    let (ha, hb) = (height(h, k), height(h, k + 1));
    strip(m, a, b, x, y, ha - 0.18, hb - 0.18, 0., 0.39, PAINT);
    let p = a.at(x, 0., 0.);
    let q = b.at(y, 0., 0.);
    let u = a.at(x, ha, 0.);
    let v = b.at(y, hb, 0.);
    let n = -s * a.r;
    if h < TOP {
        let apex = (u + v) * 0.5;
        brace(m, p, apex, n, false, 0.74);
        brace(m, q, apex, n, false, 0.74);
    } else {
        brace(m, p, v, n, false, 0.91);
        brace(m, q - n * 0.19, u - n * 0.19, n, false, 0.71);
        block(m, a, [x, ha * 0.5, 0.], [0.28, ha, 0.28], PAINT);
    }
}

#[test]
fn local_panels_clear_the_wires_in_both_directions() {
    let mut directions = 0;
    for route in Route::catalog().iter().filter(|r| r.code == "K1") {
        let dir = route.dir as f32;
        let north = route.stops.iter().find(|s| s.code == "135").unwrap().d + 995.4 * dir;
        let mut panels = 0;
        let mut vertices = 0;
        for k in -224..=224 {
            let d = ((north / 5.).floor() + k as f32) * 5.;
            let crossing = (d - north) * dir;
            if !(500.0..1111.).contains(&crossing) {
                continue;
            }
            let mut local = Mesh::default();
            segment(&mut local, route, d, crossing, None);
            if local.vertices.is_empty() {
                continue;
            }
            panels += 1;
            vertices += local.vertices.len();
            let f = route.sample(d);
            for v in &local.vertices {
                let p = Vec3::from_array(v.position) - axis(f);
                assert!(p.is_finite());
                assert!(p.dot(f.up) > 7.25 || p.dot(f.r).abs() > f.gap * 0.5 + 2.35);
            }
            let mut far = Mesh::default();
            segment(&mut far, route, d, crossing, Some(f.p + Vec3::Y * 250.));
            assert!(!far.vertices.is_empty() && far.vertices.len() * 2 < local.vertices.len());
        }
        assert_eq!(panels, PANELS);
        assert!(vertices < 210_000, "{vertices} local truss vertices");
        directions += 1;
    }
    assert_eq!(directions, 2);
}
