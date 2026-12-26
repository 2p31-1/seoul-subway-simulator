//! Street vehicles, +Z forward. Estimated curves, no badges or real plates.
//! Janghanpyeong (06P02607Db60000, 06P02611Db60000): the thin pillars,
//! projecting lamps and sill. Junggok (06F03404Dd70000) and Gubeundari
//! (06B03304Da80000): quarter lights and reflections across the screen.
use super::*;
use crate::geom::ExtraData;

type Row = [f64; 6];
const HEAD: i32 = 0xe9f7ff;
const STOP: i32 = 0xd62328;

// Y, half width, back, nose, side window rear and front Z. The roof
// uses just the first four. Keep the centre exactly on the given Z,
// easing the ends inwards before the shell's own pressings are applied.
#[derive(Clone, Copy)]
struct Section {
    row: Row,
    roof: bool,
}

impl Section {
    fn corner(self, face: f64) -> (f64, f64, f64) {
        let [_, _, rear, nose, a, b] = self.row;
        let (z, gap, setback) = if face < 0. {
            (rear, a - rear, 0.016_f64)
        } else {
            (nose, nose - b, 0.024)
        };
        let radius = if self.roof {
            0.12
        } else {
            (gap * 0.72).min(0.16)
        };
        (z, radius, setback.min(radius * 0.4))
    }

    fn screen(self, face: f64, i: usize, n: usize) -> Point {
        let (z, _, recess) = self.corner(face);
        let t = (2. * i as f64 - n as f64) / n as f64;
        let centre = 1. / (n * n) as f64;
        [
            0.87 * self.row[1] * t,
            self.row[0],
            z - face * recess * (t * t - centre) / (1. - centre),
        ]
    }

    fn post(self, face: f64, side: f64, t: f64) -> Point {
        let (z, radius, recess) = self.corner(face);
        let (s, c) = (t * std::f64::consts::FRAC_PI_2).sin_cos();
        [
            side * self.row[1] * (0.87 + 0.13 * s),
            self.row[0],
            z - face * (radius - c * (radius - recess)),
        ]
    }

    fn edge(self, side: f64, z: f64) -> Point {
        [side * self.row[1], self.row[0], z]
    }
}

// A whole pane of the fleet atlas, never one set of seat backs per facet.
// V is supplied by the height of each boundary. RoadKit::panel always
// spans a full cell in U. Stitch only connected transverse runs of glass
// crossing the centre, before the kit's four-corner records are welded.
pub(super) fn uv(g: &mut Geometry) {
    let ExtraData::F32(data) = &g.extra[0].data else {
        return;
    };
    let v = &mut g.vertices;
    let pane = |i: usize| data[2 * i + 1] == -1.;
    let mut i = 0;
    while i + 4 <= v.len() {
        let mut end = i + 4;
        if pane(i) && v[i].position[0] != v[i + 1].position[0] && v[i].uv[1] < v[i + 3].uv[1] {
            while end + 4 <= v.len()
                && pane(end)
                && v[end - 3].position == v[end].position
                && v[end - 2].position == v[end + 3].position
                && v[end - 3].uv[1] == v[end].uv[1]
                && v[end - 2].uv[1] == v[end + 3].uv[1]
            {
                end += 4;
            }
            let n = (end - i) / 4;
            if matches!(n, 3 | 5) && v[i].position[0] * v[end - 3].position[0] < 0. {
                for (j, q) in v[i..end].chunks_exact_mut(4).enumerate() {
                    for (k, vertex) in q.iter_mut().enumerate() {
                        let u = j + usize::from(k == 1 || k == 2);
                        vertex.uv[0] = 0.01 + 0.98 * u as f32 / n as f32;
                    }
                }
            }
        }
        i = end;
    }
}

fn screens(k: &RoadKit, [a, b]: [Section; 2], n: usize, [low, high]: [f64; 2], arc: &[f64]) {
    let paint = if b.roof { PAINT } else { WINDOW };
    for face in [-1., 1.] {
        // Left to right as viewed from outside, on either end of the car.
        let at = |s: Section, i| s.screen(face, if face > 0. { i } else { n - i }, n);
        for i in 0..n {
            k.panel(
                at(a, i),
                at(a, i + 1),
                at(b, i + 1),
                at(b, i),
                paint,
                0.,
                0.,
                low,
                high,
            );
        }
        for side in [-1., 1.] {
            for step in arc.windows(2) {
                let tint = if !b.roof && step[1] < 0.12 {
                    TRIM
                } else {
                    PAINT
                };
                let p = |s: Section, i| s.post(face, side, step[i]);
                common::quad(
                    k,
                    tint,
                    [p(a, 0), p(a, 1), p(b, 1), p(b, 0)],
                    [side, 0., face],
                );
            }
        }
    }
}

fn flank(
    k: &RoadKit,
    [a, b]: [Section; 2],
    side: f64,
    [low, high]: [f64; 2],
    pillars: &[f64],
    distant: bool,
) {
    let ends = |face| [a, b].map(|s| s.post(face, side, 1.)[2]);
    let strip = |l: [f64; 2], r: [f64; 2], color| {
        let ([u, v], [w, z]) = if side < 0. { (l, r) } else { (r, l) };
        k.panel(
            a.edge(side, u),
            a.edge(side, w),
            b.edge(side, z),
            b.edge(side, v),
            color,
            0.,
            0.,
            low,
            high,
        );
    };
    if b.roof {
        strip(ends(-1.), ends(1.), PAINT);
        return;
    }
    let opening = |i| [a.row[i], b.row[i]];
    let mut prev = opening(4);
    strip(ends(-1.), prev, PAINT);
    for &z in pillars {
        let left = [z - 0.041; 2];
        let right = [z + 0.041; 2];
        strip(prev, left, WINDOW);
        if distant {
            strip(left, right, TRIM);
        } else {
            // Slightly lighter edge returns flank a dark centre post.
            strip(left, [z - 0.034; 2], 0x657079);
            strip([z - 0.034; 2], [z + 0.034; 2], 0x10171f);
            strip([z + 0.034; 2], right, 0x3e4955);
        }
        prev = right;
    }
    strip(prev, opening(5), WINDOW);
    strip(opening(5), ends(1.), PAINT);
}

fn sill(k: &RoadKit, a: Row, b: Row) {
    let t = (0.014 / (b[0] - a[0])).min(0.4);
    for side in [-1., 1.] {
        let p = |z: usize, f: f64| {
            let at = |i: usize| a[i] + (b[i] - a[i]) * f;
            [side * (at(1) + 0.003), at(0), at(z)]
        };
        common::quad(
            k,
            CHROME,
            [p(4, 0.), p(5, 0.), p(5, t), p(4, t)],
            [side, 0., 0.],
        );
    }
}

pub(super) fn cabin(k: &RoadKit, distant: bool, rows: &[Row], pillars: &[f64]) {
    if rows.len() < 3 {
        return;
    }
    let end = rows.len() - 2;
    let n = if distant { 3 } else { 5 };
    // Share the glass seal's endpoint with the roof and its cap. A single
    // chord to 0.54 would miss the point at 0.085, even before pressing.
    let arc: &[f64] = if distant {
        &[0., 1.]
    } else {
        &[0., 0.085, 0.54, 1.]
    };
    let section = |i| Section {
        row: rows[i],
        roof: i > end,
    };
    let uv_y =
        |i: usize| 0.97 - 0.94 * (rows[i.min(end)][0] - rows[0][0]) / (rows[end][0] - rows[0][0]);
    let mut i = 0;
    while i <= end {
        let j = if distant && i < end {
            if i == 0 { (end / 2).max(1) } else { end }
        } else {
            i + 1
        };
        let pair = [section(i), section(j)];
        let y = [uv_y(i), uv_y(j)];
        screens(k, pair, n, y, arc);
        for side in [-1., 1.] {
            flank(k, pair, side, y, pillars, distant);
        }
        i = j;
    }
    // Match every edge of the last curved section. Avoid a fan of skinny
    // triangles by running the cap strips along the length of the roof.
    let top = section(end + 1);
    let cover =
        |p: Point, q: Point, r: Point, s: Point| common::quad(k, PAINT, [p, q, r, s], [0., 1., 0.]);
    for i in 0..n {
        let p = |face, j| top.screen(face, j, n);
        cover(p(1., i), p(1., i + 1), p(-1., i + 1), p(-1., i));
    }
    for side in [-1., 1.] {
        for step in arc.windows(2) {
            let p = |face, i| top.post(face, side, step[i]);
            cover(p(1., 0), p(1., 1), p(-1., 1), p(-1., 0));
        }
    }
    if !distant {
        sill(k, rows[0], rows[1]);
    }
}

// Lamp coordinates: u towards the wing (up on a tall lamp), v towards
// the brow (outboard on a tall lamp). All optics fit within the stated
// envelope. Centre of the red strip stays on the brake overlay datum.
fn lamp(k: &RoadKit, distant: bool, [x, y, z]: Point, w: f64, h: f64, front: bool) {
    let (color, power) = if front { (HEAD, 1.43) } else { (STOP, 0.84) };
    if distant {
        let (width, height) = if front { (w * 0.6, h * 0.55) } else { (w, h) };
        k.end(z, x, y - height * 0.5, width, height, color, power, 0.);
        return;
    }
    let [long, short] = [w.max(h), w.min(h)];
    let (sign, s) = (z.signum(), x.signum());
    let at = |u: f64, v: f64, d: f64| {
        let (a, b) = if w >= h { (u, v) } else { (v, u) };
        [x + s * w * (a - 0.5), y + h * (b - 0.5), z - sign * d]
    };
    let centred = x == 0.;
    let mut outline = [
        [0.10, 0.],
        [0.84, 0.],
        [1., 0.24],
        [1., 0.73],
        [0.92, 1.],
        [0.12, 1.],
        [0., 0.73],
        [0., 0.24],
    ];
    if centred {
        // Both optics are in one housing on the scooter.
        outline[1][0] = 0.90;
        outline[4][0] = 0.88;
    }
    let rim = (0.072 * short).min(0.008);
    let inner = |u: f64, v: f64, d| {
        at(
            u + (1. - 2. * u) * rim / long,
            v + (1. - 2. * v) * rim / short,
            d,
        )
    };
    let depth = if front { 0.004 } else { 0. };
    let seat = outline.map(|[u, v]| at(u, v, 0.020));
    let lip = outline.map(|[u, v]| at(u, v, 0.009));
    let face = outline.map(|[u, v]| inner(u, v, depth));
    for i in 0..8 {
        let j = (i + 1) % 8;
        let outward = [
            (seat[i][0] + seat[j][0]) * 0.5 - x,
            (seat[i][1] + seat[j][1]) * 0.5 - y,
            sign * 0.01,
        ];
        common::quad(k, RUBBER, [seat[i], seat[j], lip[j], lip[i]], outward);
        let tone = if front { CHROME } else { 0x721e27 };
        common::quad(k, tone, [lip[i], lip[j], face[j], face[i]], outward);
    }
    let panel = |[a, b, c, d]: [Point; 4], tint, light| {
        let facing = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]);
        if facing * sign > 0. {
            k.panel(a, b, c, d, tint, light, 0., 0.97, 0.03);
        } else {
            k.panel(b, a, d, c, tint, light, 0., 0.97, 0.03);
        }
    };
    let band = |left, right, lower, upper, d, tint, light| {
        let p = |u, v| inner(u, v, d);
        panel(
            [
                p(left, lower),
                p(right, lower),
                p(right, upper),
                p(left, upper),
            ],
            tint,
            light,
        );
    };
    let octagon = |q: [Point; 8], tint, light| {
        for [a, b, c, d] in [[0, 1, 2, 7], [7, 2, 3, 6], [6, 3, 4, 5]] {
            panel([q[a], q[b], q[c], q[d]], tint, light);
        }
    };
    if front {
        octagon(face, 0x232d38, -1.);
        // Round projector and smaller reflector behind the running strip.
        let (a, b) = (long - 2. * rim, short - 2. * rim);
        let lens = |u: f64, r: f64, d, tint, light| {
            let ring = std::array::from_fn(|i| {
                let angle = (i as f64 - 1.5) * std::f64::consts::FRAC_PI_4;
                inner(u + angle.cos() * r / a, 0.446 + angle.sin() * r / b, d)
            });
            octagon(ring, tint, light);
        };
        let r = (a * 0.155).min(b * 0.31);
        let bulbs = if centred {
            [(0.275, r), (0.725, r)]
        } else {
            [(0.26, r), (0.63, r * 0.82)]
        };
        for (u, radius) in bulbs {
            lens(u, radius * 1.19, 0.002, 0xa6b1bc, 0.);
            lens(u, radius, 0., color, power);
        }
        band(0.13, 0.87, 0.835, 0.931, 0.001, 0xfff9e7, 0.95);
        if centred {
            band(0.471, 0.529, 0.15, 0.74, 0.002, CHROME, 0.);
        } else {
            band(0.858, 0.966, 0.26, 0.715, 0.002, 0xdb8531, 0.);
        }
    } else {
        panel([face[0], face[1], face[2], face[7]], 0x9b1e26, 0.42);
        let cells = if centred {
            [
                (0., 0.12, 0xd7712e, 0.),
                (0.12, 0.15, 0x641627, 0.),
                (0.15, 0.5, color, power),
                (0.5, 0.85, color, power),
                (0.85, 0.88, 0x641627, 0.),
                (0.88, 1., 0xd7712e, 0.),
            ]
        } else {
            [
                (0., 0.28, color, power),
                (0.28, 0.31, 0x641627, 0.),
                (0.31, 0.70, color, power),
                (0.70, 0.73, 0x641627, 0.),
                (0.73, 0.88, 0xd4d9db, 0.),
                (0.88, 1., 0xd7712e, 0.),
            ]
        };
        for (l, r, tint, light) in cells {
            band(l, r, 0.24, 0.73, 0., tint, light);
        }
        panel([face[6], face[3], face[4], face[5]], 0xff4941, 0.76);
    }
}

pub(super) fn head(k: &RoadKit, distant: bool, center: Point, w: f64, h: f64) {
    lamp(k, distant, center, w, h, true);
}

pub(super) fn tail(k: &RoadKit, distant: bool, center: Point, w: f64, h: f64) {
    lamp(k, distant, center, w, h, false);
}

/// Reuse the fleet's synthetic plate classes. Keep the UVs and front
/// surface at the same location even on the distant single-panel plate.
pub(super) fn plate(k: &RoadKit, distant: bool, [x, y, z]: Point, tile: f64, w: f64, h: f64) {
    let sign = z.signum();
    let edge = (h.min(w) * 0.06).min(0.006);
    if !distant {
        let profile = |shrink: f64, depth| {
            let p = |u, v| {
                [
                    x + u * sign * (w * 0.5 - shrink),
                    y + v * (h * 0.5 - shrink),
                    z - depth * sign,
                ]
            };
            [p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)]
        };
        let base = profile(0., 0.010);
        let lip = profile(0., 0.003);
        let face = profile(edge, 0.);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let normal = [
                [0., -1., sign],
                [sign, 0., sign],
                [0., 1., sign],
                [-sign, 0., sign],
            ][i];
            common::quad(k, RUBBER, [base[i], base[j], lip[j], lip[i]], normal);
            common::quad(k, 0x4e555b, [lip[i], lip[j], face[j], face[i]], normal);
        }
    }
    k.end(
        z,
        x,
        y - h * 0.5 + edge,
        w - 2. * edge,
        h - 2. * edge,
        0xffffff,
        0.,
        tile,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_faces(g: &Geometry) {
        assert!(
            g.vertices
                .iter()
                .all(|v| (v.n().length_sq() - 1.).abs() < 1e-4)
        );
        for t in g.indices.chunks_exact(3) {
            let [a, b, c] = [0_usize, 1, 2].map(|i| g.vertices[t[i] as usize].p());
            assert!((b - a).cross(c - a).length() > 1e-10);
        }
    }

    #[test]
    fn one_atlas_cell_per_curved_screen() {
        let rows = [
            [1.02, 0.873, -2.15, 1.21, -1.99, 1.03],
            [1.22, 0.840, -2.05, 1.02, -1.87, 0.84],
            [1.46, 0.790, -1.96, 0.74, -1.68, 0.56],
            [1.62, 0.740, -1.89, 0.52, -1.49, 0.31],
            [1.71, 0.660, -1.72, 0.33, 0., 0.],
        ];
        for (far, segments, bands, count) in [(false, 5, 3, 338), (true, 3, 2, 130)] {
            let k = road_kit(far, false);
            cabin(&k, far, &rows, &[-1.15, -0.08]);
            let mut g = k.complete();
            uv(&mut g);
            assert_eq!(g.indices.len(), count * 3);
            check_faces(&g);
            let ExtraData::F32(data) = &g.extra[0].data else {
                panic!()
            };
            let mut panes = [0; 2];
            let mut prev = [[0_f32; 2]; 2];
            let mut side = [0; 2];
            for (q, m) in g.vertices.chunks_exact(4).zip(data.chunks_exact(8)) {
                if m[1] != -1. {
                    continue;
                }
                assert!(m.chunks_exact(2).all(|a| a == [0., -1.]));
                let [a, b, c, d] = [0_usize, 1, 2, 3].map(|i| q[i].p());
                assert!(q[0].uv[1] < q[3].uv[1]);
                if a.x == b.x {
                    assert!(q[0].n().x * a.x > 0.);
                    assert_eq!([q[0].uv[0], q[1].uv[0]], [0.01, 0.99]);
                    side[usize::from(a.x > 0.)] += 1;
                    continue;
                }
                assert!(q[0].n().z * a.z > 0.);
                let f = usize::from(a.z > 0.);
                let j = panes[f] % segments;
                if j > 0 {
                    assert_eq!(q[0].uv, prev[f]);
                } else if panes[f] > 0 {
                    assert_eq!(q[0].uv[1], prev[f][1]);
                }
                assert_eq!(q[0].uv[0], q[3].uv[0]);
                assert_eq!(q[1].uv[0], q[2].uv[0]);
                assert!(((q[1].uv[0] - q[0].uv[0]) * segments as f32 - 0.98).abs() < 1e-6);
                assert_eq!(c.y, d.y);
                prev[f] = if j + 1 == segments { q[2].uv } else { q[1].uv };
                panes[f] += 1;
            }
            assert_eq!(panes, [segments * bands; 2]);
            assert_eq!(side, [3 * bands; 2]);
            // Check each actual post edge, not just the extent. Each
            // horizontal chord belongs to one lower and one upper panel.
            for (row, roof) in [(rows[3], false), (rows[4], true)] {
                let s = Section { row, roof };
                let arc: &[f64] = if far {
                    &[0., 1.]
                } else {
                    &[0., 0.085, 0.54, 1.]
                };
                for face in [-1., 1.] {
                    for side in [-1., 1.] {
                        for step in arc.windows(2) {
                            let p = |i| s.post(face, side, step[i]).map(|x| x as f32);
                            let (l, r) = (p(0), p(1));
                            let mut hits = [0; 2];
                            for q in g.vertices.chunks_exact(4) {
                                for i in 0..4 {
                                    let edge = [q[i].position, q[(i + 1) % 4].position];
                                    hits[0] += usize::from(edge == [l, r]);
                                    hits[1] += usize::from(edge == [r, l]);
                                }
                            }
                            assert_eq!(hits, [1, 1]);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn both_sides_and_centre_keep_lamps_and_plate_on_their_datums() {
        for far in [false, true] {
            for x in [-0.65, 0., 0.65] {
                for (w, h) in [(0.46, 0.095), (0.096, 0.42), (0.208, 0.062)] {
                    let k = road_kit(far, false);
                    head(&k, far, [x, 0.70, 2.4], w, h);
                    tail(&k, far, [x, 0.70, -2.4], w, h);
                    plate(&k, far, [0., 0.41, 2.4], 11., 0.52, 0.11);
                    plate(&k, far, [0., 0.41, -2.4], 13., 0.52, 0.11);
                    let mut g = k.complete();
                    uv(&mut g);
                    check_faces(&g);
                    assert_eq!(g.indices.len(), 3 * if far { 8 } else { 150 });
                    let ExtraData::F32(data) = &g.extra[0].data else {
                        panic!()
                    };
                    for (power, sign) in [(1.43, 1.), (0.84, -1.), (-11., 1.), (-13., -1.)] {
                        let mut n = 0;
                        for (v, f) in g.vertices.iter().zip(data.chunks_exact(2)) {
                            if f[1] != power {
                                continue;
                            }
                            n += 1;
                            assert_eq!(f[0], 0.);
                            let p = v.p();
                            assert!((p.z * sign - 2.4).abs() < 1e-6 && v.n().z * sign > 0.99);
                            if power > 0. {
                                assert!((p.x - x).abs() <= w * 0.5 + 1e-6);
                                assert!((p.y - 0.70).abs() <= h * 0.5 + 1e-6);
                            }
                        }
                        assert!(n >= 4);
                    }
                }
            }
        }
    }
}
