//! Shared metre-scale car shells. +Z is the nose and +X the driver's side.
//! Keep paint, windows and all other surfaces in the caller's single RoadKit.
//! The dimensions are visual estimates, not sections from a factory mesh.
use super::*;

type Row = [f64; 6];
type Axle = [f64; 3];

fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross([x, y, z]: Point, [a, b, c]: Point) -> Point {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}
fn mix<const N: usize>(a: [f64; N], b: [f64; N], s: f64) -> [f64; N] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

fn surface(k: &RoadKit, paint: i32, [a, b, c, d]: [Point; 4], outward: Point, uv: [f64; 2]) {
    // Keep both lower corners first to preserve the atlas orientation and
    // the paint shader's lower edge shading after mirroring a panel.
    let n = cross(sub(c, a), sub(d, b));
    if dot(n, outward) < 0. {
        k.panel(b, a, d, c, paint, 0., 0., uv[0], uv[1]);
    } else {
        k.panel(a, b, c, d, paint, 0., 0., uv[0], uv[1]);
    }
}

pub(super) fn quad(k: &RoadKit, paint: i32, points: [Point; 4], outward: Point) {
    surface(k, paint, points, outward, [0.97, 0.03]);
}

// Horizontal section, with independently rounded nose and tail. z runs
// aft to front. For cabins the screen width and corner depth are independent.
#[derive(Clone, Copy)]
struct Slice {
    y: f64,
    w: f64,
    rear: f64,
    nose: f64,
    rz: [f64; 2],
    rx: [f64; 2],
}

impl Slice {
    fn hull([y, w, rear, nose, front_r, rear_r]: Row, n: usize) -> Self {
        let cap = (0.47 * (nose - rear)).min(w * 0.78);
        let r = [rear_r, front_r].map(|r| if n == 0 { 0. } else { r.max(0.002).min(cap) });
        Self {
            y,
            w,
            rear,
            nose,
            rz: r,
            rx: r,
        }
    }
    fn glass([y, w, rear, nose, a, b]: Row, roof: bool) -> Self {
        let limit = 0.28 * (nose - rear);
        let rz = [a - rear, nose - b].map(|gap| {
            let radius = if roof { 0.102 } else { gap * 0.65 };
            radius.clamp(0.003, 0.12).min(limit)
        });
        Self {
            y,
            w,
            rear,
            nose,
            rz,
            rx: [0.14 * w; 2],
        }
    }
    fn flank(&self, end: usize) -> f64 {
        if end == 0 { self.rear + self.rz[0] } else { self.nose - self.rz[1] }
    }
    // From the screen to the tangent on the straight flank.
    fn corner(&self, end: usize, side: f64, i: usize, n: usize) -> Point {
        let face = if end == 0 { -1. } else { 1. };
        let angle = if n == 0 { 0. } else { js::PI * 0.5 * i as f64 / n as f64 };
        [
            side * (self.w - self.rx[end] * (1. - js::sin(angle))),
            self.y,
            self.flank(end) + face * self.rz[end] * js::cos(angle),
        ]
    }
}

// A cap is made of a central rectangle and paired strips at each end.
// Paired strips avoid the zero-area fan triangles of a square corner.
fn cap(k: &RoadKit, g: Slice, n: usize, paint: i32, up: f64, holes: &[Axle]) {
    let normal = [0., up, 0.];
    let span = |from: f64, to: f64, width: f64| {
        if to > from + 1e-6 {
            quad(
                k,
                paint,
                [[-width, g.y, from], [width, g.y, from], [width, g.y, to], [-width, g.y, to]],
                normal,
            );
        }
    };
    let mut z = g.flank(0);
    for &[centre, r, inner] in holes {
        let gap = opening(r, g.y);
        if gap > 0. {
            span(z, centre - gap, g.w);
            span(centre - gap, centre + gap, inner);
            z = centre + gap;
        }
    }
    span(z, g.flank(1), g.w);
    for end in 0..2 {
        for i in 0..n {
            let left = |j| g.corner(end, -1., j, n);
            let right = |j| g.corner(end, 1., j, n);
            quad(k, paint, [left(i), right(i), right(i + 1), left(i + 1)], normal);
        }
    }
}

fn ends(k: &RoadKit, a: Slice, b: Slice, n: usize, paint: i32, window: Option<[f64; 2]>) {
    for e in 0..2 {
        let face = if e == 0 { -1. } else { 1. };
        let p = [
            a.corner(e, -1., 0, n),
            a.corner(e, 1., 0, n),
            b.corner(e, 1., 0, n),
            b.corner(e, -1., 0, n),
        ];
        if let Some(uv) = window {
            surface(k, WINDOW, p, [0., 0., face], uv);
        } else {
            quad(k, paint, p, [0., 0., face]);
        }
        for side in [-1., 1.] {
            for i in 0..n {
                let q = [
                    a.corner(e, side, i, n),
                    a.corner(e, side, i + 1, n),
                    b.corner(e, side, i + 1, n),
                    b.corner(e, side, i, n),
                ];
                quad(k, paint, q, [side, 0., face]);
            }
        }
    }
}

fn wall(k: &RoadKit, a: Slice, b: Slice, side: f64, paint: i32) {
    let point = |s: Slice, e| [side * s.w, s.y, s.flank(e)];
    quad(k, paint, [point(a, 0), point(a, 1), point(b, 1), point(b, 0)], [side, 0., 0.]);
}

/// Lower-to-upper rows [height, half width, rear Z, front Z, nose radius,
/// tail radius]. Near uses three facets per corner, far only the four faces.
pub(super) fn body(k: &RoadKit, distant: bool, paint: i32, rows: &[Row]) {
    arched_body(k, distant, paint, rows, &[]);
}

/// Axles are ordered tail to nose: [Z, tyre radius, inner well X]. Include
/// axle-direction clearance in X. The opening adds 45 mm around the tyre.
/// Keep the cutouts within the straight part of every affected section.
pub(super) fn arched_body(k: &RoadKit, distant: bool, paint: i32, rows: &[Row], axles: &[Axle]) {
    if rows.len() < 2 {
        return;
    }
    let n = if distant { 0 } else { 3 };
    let first = Slice::hull(rows[0], n);
    let last = Slice::hull(rows[rows.len() - 1], n);
    cap(k, first, n, RUBBER, -1., axles);
    cap(k, last, n, paint, 1., &[]);
    for pair in rows.windows(2) {
        let a = Slice::hull(pair[0], n);
        let b = Slice::hull(pair[1], n);
        ends(k, a, b, n, paint, None);
        if distant && axles.iter().all(|[_, r, _]| a.y >= 2. * r + CLEARANCE) {
            for s in [-1., 1.] {
                wall(k, a, b, s, paint);
            }
        } else {
            arches(k, a, b, paint, distant, axles);
        }
    }
    for &[z, r, x] in axles {
        let y1 = (2. * r + CLEARANCE).min(last.y);
        if first.y >= y1 {
            continue;
        }
        for s in [-1., 1.] {
            let p = |y, d| [s * x, y, z + d];
            let radius = r + CLEARANCE;
            quad(
                k,
                RUBBER,
                [p(first.y, -radius), p(first.y, radius), p(y1, radius), p(y1, -radius)],
                [s, 0., 0.],
            );
        }
    }
}

const CLEARANCE: f64 = 0.045;
fn opening(r: f64, y: f64) -> f64 {
    let radius = r + CLEARANCE;
    (radius.powi(2) - (y - r).max(0.).powi(2)).max(0.).sqrt()
}

// Subdivide the two flanks only. All other panels, including the nose
// and the deck, retain the designer's original section count.
fn arches(k: &RoadKit, a: Slice, b: Slice, paint: i32, distant: bool, axles: &[Axle]) {
    let mut levels = vec![a.y, b.y];
    let cuts = if distant { 2 } else { 6 };
    for &[_, r, _] in axles {
        for i in 0..=cuts {
            let y = r + (r + CLEARANCE) * js::sin(js::PI * 0.5 * i as f64 / cuts as f64);
            if y > a.y + 0.00001 && y < b.y - 0.00001 {
                levels.push(y);
            }
        }
    }
    levels.sort_by(f64::total_cmp);
    levels.dedup_by(|y, x| (*y - *x).abs() < 0.00001);
    for ys in levels.windows(2) {
        let [lo, hi] = [ys[0], ys[1]];
        let interp = |y| {
            mix(
                [a.w, a.flank(0), a.flank(1)],
                [b.w, b.flank(0), b.flank(1)],
                (y - a.y) / (b.y - a.y),
            )
        };
        let [x0, tail0, nose0] = interp(lo);
        let [x1, tail1, nose1] = interp(hi);
        for side in [-1., 1.] {
            let p = |z| [side * x0, lo, z];
            let q = |z| [side * x1, hi, z];
            let normal = [side, 0., 0.];
            let (mut z0, mut z1) = (tail0, tail1);
            for &[z, r, inner] in axles {
                if lo >= 2. * r + CLEARANCE - 1e-6 {
                    // Divided over the axle all the way up. Strips of other
                    // lengths would bow at other points and gape.
                    if !distant {
                        quad(k, paint, [p(z0), p(z), q(z), q(z1)], normal);
                        (z0, z1) = (z, z);
                    }
                    continue;
                }
                let (u, v) = (opening(r, lo), opening(r, hi));
                quad(k, paint, [p(z0), p(z - u), q(z - v), q(z1)], normal);
                for way in [-1., 1.] {
                    let (s, t) = (z + way * u, z + way * v);
                    quad(
                        k,
                        RUBBER,
                        [p(s), [side * inner, lo, s], [side * inner, hi, t], q(t)],
                        [0., -1., -way],
                    );
                    if !distant {
                        let lift = |[x, y, z]: Point| [x + side * 0.003, y, z];
                        // Inner lips stand clear of the surrounding paint.
                        quad(
                            k,
                            TRIM,
                            [lift(p(s)), lift(p(s + way * 0.015)), lift(q(t + way * 0.015)), lift(q(t))],
                            normal,
                        );
                    }
                }
                z0 = z + u;
                z1 = z + v;
            }
            quad(k, paint, [p(z0), p(nose0), q(nose1), q(z1)], normal);
        }
    }
}

/// An accessory with chamfered vertical edges. X,Y,Z spans are full size.
/// The two ends are closed. Far uses a simple six-face shell.
pub(super) fn bevel(k: &RoadKit, distant: bool, paint: i32, [x, y, z]: Point, [w, h, d]: Point, radius: f64) {
    let r = radius.min(0.42 * w.min(d));
    let edge = |y| {
        let (a, b) = (0.5 * w, 0.5 * d);
        if distant || r <= 0. {
            vec![[x - a, y, z + b], [x + a, y, z + b], [x + a, y, z - b], [x - a, y, z - b]]
        } else {
            vec![
                [x - a + r, y, z + b],
                [x + a - r, y, z + b],
                [x + a, y, z + b - r],
                [x + a, y, z - b + r],
                [x + a - r, y, z - b],
                [x - a + r, y, z - b],
                [x - a, y, z - b + r],
                [x - a, y, z + b - r],
            ]
        }
    };
    let (low, high) = (edge(y - h / 2.), edge(y + h / 2.));
    for i in 0..low.len() {
        let j = (i + 1) % low.len();
        let normal = [low[i][0] + low[j][0] - 2. * x, 0., low[i][2] + low[j][2] - 2. * z];
        quad(k, paint, [low[i], low[j], high[j], high[i]], normal);
    }
    for (row, s) in [(&low, -1.), (&high, 1.)] {
        let cap = |a: usize, b: usize, c: usize, d: usize| quad(k, paint, [row[a], row[b], row[c], row[d]], [0., s, 0.]);
        if row.len() == 4 {
            cap(0, 1, 2, 3);
        } else {
            cap(0, 1, 2, 7);
            cap(7, 2, 3, 6);
            cap(6, 3, 4, 5);
        }
    }
}

// Borders sit just proud of the pane. Top and bottom rebates use the
// actual pitch of the glass instead of projecting onto a vertical box.
fn seal(k: &RoadKit, mut p: [Point; 4], normal: Point, bottom: bool, top: bool) {
    for point in &mut p {
        point[0] += normal[0] * 0.003;
        point[2] += normal[2] * 0.003;
    }
    let [a, b, c, d] = p;
    let step = |p: Point, q: Point, w: f64| {
        let v = sub(q, p);
        mix(p, q, (w / dot(v, v).sqrt()).min(0.33))
    };
    for (l, r, u, v) in [(a, b, d, c), (b, a, c, d)] {
        let (lower, upper) = (step(l, r, 0.014), step(u, v, 0.014));
        if normal[2] > 0. {
            // A narrow cool return along the edge of the windscreen.
            // Split the gasket, keeping both facets on the same seam.
            let ridge = |a: Point, b: Point| {
                let mut p = mix(a, b, 0.32);
                p[2] += 0.002;
                p
            };
            let (b, t) = (ridge(l, lower), ridge(u, upper));
            quad(k, 0x617889, [l, b, t, u], normal);
            quad(k, TRIM, [b, lower, upper, t], normal);
        } else {
            quad(k, TRIM, [l, lower, upper, u], normal);
        }
    }
    if bottom {
        let (l, r) = (step(a, b, 0.014), step(b, a, 0.014));
        let (u, v) = (step(d, c, 0.014), step(c, d, 0.014));
        quad(k, 0x536471, [l, r, step(r, v, 0.014), step(l, u, 0.014)], normal);
    }
    if top {
        let (l, r) = (step(a, b, 0.014), step(b, a, 0.014));
        let (u, v) = (step(d, c, 0.014), step(c, d, 0.014));
        quad(k, TRIM, [step(u, l, 0.014), step(v, r, 0.014), v, u], normal);
    }
}

/// Each row is [Y, half width, rear Z, front Z, side glass rear Z,
/// side glass front Z]. Last row closes the roof, its last two values
/// are ignored. Middle pillar Z values run rear to front. Glass takes
/// its seat silhouettes from the existing fleet atlas, no hidden seats.
pub(super) fn cabin(k: &RoadKit, distant: bool, paint: i32, rows: &[Row], pillars: &[f64]) {
    if rows.len() < 3 {
        return;
    }
    let end = rows.len() - 2;
    let n = if distant { 1 } else { 2 };
    let v = |y: f64| 0.97 - 0.94 * (y - rows[0][0]) / (rows[end][0] - rows[0][0]);
    let mut lower = 0;
    while lower < end {
        let upper = if distant { end } else { lower + 1 };
        let (r, s) = (rows[lower], rows[upper]);
        let (a, b) = (Slice::glass(r, false), Slice::glass(s, false));
        let uv = [v(a.y), v(b.y)];
        ends(k, a, b, n, paint, Some(uv));
        if !distant {
            for e in 0..2 {
                let normal = [0., 0., if e == 0 { -1. } else { 1. }];
                seal(
                    k,
                    [
                        a.corner(e, -1., 0, n),
                        a.corner(e, 1., 0, n),
                        b.corner(e, 1., 0, n),
                        b.corner(e, -1., 0, n),
                    ],
                    normal,
                    lower == 0,
                    upper == end,
                );
            }
        }
        for side in [-1., 1.] {
            let normal = [side, 0., 0.];
            let p = |z| [a.w * side, a.y, z];
            let q = |z| [b.w * side, b.y, z];
            let pane = |start: [f64; 2], stop: [f64; 2]| [p(start[0]), p(stop[0]), q(stop[1]), q(start[1])];
            if distant {
                surface(k, WINDOW, pane([a.flank(0), b.flank(0)], [a.flank(1), b.flank(1)]), normal, uv);
                continue;
            }
            let bounds = |i: usize| [r[i], s[i]];
            quad(k, paint, pane([a.flank(0), b.flank(0)], bounds(4)), normal);
            quad(k, paint, pane(bounds(5), [a.flank(1), b.flank(1)]), normal);
            let mut prev = bounds(4);
            for &z in pillars {
                let (start, stop) = ([z - 0.048; 2], [z + 0.048; 2]);
                surface(k, WINDOW, pane(prev, start), normal, uv);
                quad(k, TRIM, pane(start, stop), normal);
                prev = stop;
            }
            surface(k, WINDOW, pane(prev, bounds(5)), normal, uv);
            seal(k, pane(bounds(4), bounds(5)), normal, lower == 0, upper == end);
        }
        lower = upper;
    }
    let a = Slice::glass(rows[end], false);
    let b = Slice::glass(rows[end + 1], true);
    ends(k, a, b, n, paint, None);
    for side in [-1., 1.] {
        wall(k, a, b, side, paint);
    }
    cap(k, b, n, paint, 1., &[]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tyre_sweep_is_open_both_sides() {
        // Use a radius near the large end of the range. Even the far
        // four-facet arch must clear the rolling circle between vertices.
        let r = 0.49;
        for distant in [false, true] {
            let kit = road_kit(distant, false);
            let rows = [[0.23, 1.18, -2., 2., 0.2, 0.18], [1.2, 1.22, -2., 2., 0.18, 0.18]];
            arched_body(&kit, distant, PAINT, &rows, &[[0., r, 0.67]]);
            let g = kit.complete();
            for tri in g.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| g.vertices[tri[i] as usize].p().to_array());
                // Vertices alone cannot catch a solid side spanning the tyre.
                for i in 0..=12 {
                    for j in 0..=12 - i {
                        let p: Point = std::array::from_fn(|n| (a[n] * i as f64 + b[n] * j as f64 + c[n] * (12 - i - j) as f64) / 12.);
                        if p[0].abs() > 0.69 {
                            assert!((p[1] - r).hypot(p[2]) > r, "tyre obstruction at {p:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn windscreen_does_not_restart_the_atlas_at_each_height() {
        let kit = road_kit(false, false);
        let rows = [
            [0.95, 0.875, -1.82, 1.10, -1.42, 0.91],
            [1.15, 0.820, -1.46, 0.74, -1.21, 0.53],
            [1.40, 0.689, -1.01, 0.38, -0.80, 0.17],
            [1.46, 0.546, -0.80, 0.17, 0., 0.],
        ];
        cabin(&kit, false, PAINT, &rows, &[-0.23]);
        let g = kit.complete();
        let mut spans = vec![];
        for face in g.vertices.chunks_exact(4) {
            let a = face[0].p();
            let b = face[1].p();
            let c = face[2].p();
            if a.z > 0.5 && a.x * b.x < 0. && c.y > a.y + 0.15 {
                spans.push([face[0].uv[1], face[2].uv[1]]);
            }
        }
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0][1], spans[1][0]);
        assert!(spans[0][0] < spans[0][1] && spans[1][0] < spans[1][1]);
    }
}
