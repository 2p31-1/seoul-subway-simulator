//! Sindap, Sinseldong side. Photos 139, 140 and 2053 show a pale last
//! tread followed by rows of red, buff and grey pavers. In 2054 the long
//! edges follow the bend between low stones. The radii and the narrowing
//! beyond the entrance fit the space reserved here and are estimates.
use super::{DEPTH, Detail, HALF, RUN, Site, TOP, stone};
use crate::geom::Vector3;
use crate::material::Mat;
use crate::scene::geometry::Batch;

pub(super) const END: f64 = 3.;
const LANDING: f64 = RUN + 0.22;
const R: f64 = 1.12;
const SOIL: u32 = 0x88755f;
const GROUT: u32 = 0x706158;
type P = [f64; 2];

fn mix(a: P, b: P, t: f64) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

// A cross-section from the outer to the inner edge of the bend, in
// metres along the garden and out from the platform. Both shoulders
// use exactly these edges so the paving needs no overlaid faces.
#[derive(Clone, Copy)]
struct Row(P, P);
impl Row {
    fn at(self, t: f64) -> P {
        mix(self.0, self.1, t)
    }

    fn bend(theta: f64) -> Self {
        let (s, c) = theta.sin_cos();
        let point = |r: f64| [R - r * c, LANDING + r * s];
        Self(point(R + HALF), point(R - HALF))
    }

    fn straight(t: f64) -> Self {
        let f = ((t - R) / (END - R)).clamp(0., 1.);
        // Bring the inner verge clear of the retained row of shrubs.
        let drift = 0.025 * ((t - END).max(0.) * 0.95).sin();
        Self([t, LANDING + R + HALF + drift], [t, LANDING + R - HALF + 0.48 * f * f * (3. - 2. * f) + drift])
    }

    fn verge(self, inner: bool, width: f64) -> [P; 2] {
        let (a, b) = if inner { (self.1, self.0) } else { (self.0, self.1) };
        let w = (b[0] - a[0]).hypot(b[1] - a[1]);
        [a, mix(a, b, -width / w)]
    }
}

fn walk(detail: Detail, end: f64, mut strip: impl FnMut(usize, Row, Row, bool)) {
    let (bend, splay, spacing) = match detail {
        Detail::Near => (8, 8, 1.),
        Detail::Mid => (6, 4, 3.125),
        Detail::Far => (3, 2, 3.),
    };
    let tail = ((end - END) / spacing).ceil() as usize;
    let mut a = Row([-HALF, LANDING], [HALF, LANDING]);
    for i in 1..=bend + splay + tail {
        let z = if i < bend {
            Row::bend(std::f64::consts::FRAC_PI_2 * i as f64 / bend as f64)
        } else if i <= bend + splay {
            Row::straight(R + (END - R) * (i - bend) as f64 / splay as f64)
        } else {
            Row::straight(END + (end - END) * (i - bend - splay) as f64 / tail as f64)
        };
        strip(i - 1, a, z, i > bend + splay);
        a = z;
    }
}

struct Surface<'a> {
    b: &'a Batch,
    site: Site,
}

impl Surface<'_> {
    fn point(&self, [t, u]: P, y: f64) -> Vector3 {
        self.site.point(self.b, t * self.site.turn, u, y)
    }

    fn flat(&self, mat: Mat, points: [P; 4], color: u32) {
        self.b.floor_quad(mat, points.map(|p| self.point(p, TOP)), color, 1.);
    }

    fn soil(&self, a: Row, z: Row) {
        let Row([t, u], [q, v]) = a;
        let Row([s, w], [r, x]) = z;
        self.flat(Mat::STONE, [[t, u], [s, w], [s, DEPTH], [t, DEPTH]], SOIL);
        self.flat(Mat::STONE, [[q, 0.], [r, 0.], [r, x], [q, v]], SOIL);
    }

    fn bricks(&self, a: Row, z: Row, j: usize, detail: Detail, tail: bool) {
        const CLAY: [u32; 8] = [0x9d7060, 0x938274, 0xa47f6f, 0xb09a82, 0x977b69, 0x8b8378, 0x946358, 0xa48a74];
        let fine = matches!(detail, Detail::Near) && !tail;
        let n = if fine {
            15
        } else if matches!(detail, Detail::Far) {
            1
        } else {
            3
        };
        for i in 0..n {
            let (l, r) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
            let (mut p, mut q, r, s) = (a.at(l), z.at(l), z.at(r), a.at(r));
            if fine {
                // Grout and brick partition one plane. No floating decals.
                let (v, w) = (mix(p, s, 0.055), mix(q, r, 0.055));
                self.flat(Mat::BASE, [p, q, w, v], GROUT);
                p = v;
                q = w;
                let t = 0.007 / (p[0] - q[0]).hypot(p[1] - q[1]);
                let (m, o) = (mix(p, q, t), mix(s, r, t));
                self.flat(Mat::BASE, [p, m, o, s], GROUT);
                p = m;
                let tint = CLAY[(5 * i + 3 * j + i * j) % CLAY.len()];
                self.flat(Mat::BASE, [p, q, r, o], tint);
            } else {
                let tint = [0x9e806f, 0x9b796b, 0x9d8473][(i + 2 * j) % 3];
                self.flat(Mat::BASE, [p, q, r, s], tint);
            }
        }
    }
}

impl Surface<'_> {
    // Along the curve each four-sided fieldstone is narrower at the
    // crown. On the straight extension join the stones end-to-end without
    // internal caps. The last cross stone closes the path on the bed.
    fn rock(&self, foot: [P; 4], index: usize, joined: bool, ends: [bool; 2]) {
        let (grey, [h, l, _, _]) = stone(self.b, self.site, (index % 39) as f64 - 19.);
        let centre = mix(mix(foot[0], foot[1], 0.5), mix(foot[2], foot[3], 0.5), 0.5);
        let base = foot.map(|p| self.point(p, TOP - 0.012));
        let cap = foot.map(|p| if joined { self.point(p, TOP + 0.11) } else { self.point(mix(p, centre, 0.13 + (l - 0.60) * 0.65), TOP + h * 0.52) });
        let [a, b, _, d] = base;
        let flip = (b.z - a.z) * (d.x - a.x) < (b.x - a.x) * (d.z - a.z);
        self.b.floor_quad(Mat::GRANITE, cap, grey, 1.);
        for i in 0..4 {
            if joined && ((i == 1 && !ends[1]) || (i == 3 && !ends[0])) {
                continue;
            }
            let j = (i + 1) % 4;
            let (i, j) = if flip { (j, i) } else { (i, j) };
            self.b.quad(Mat::GRANITE, base[i], base[j], cap[j], cap[i], grey, 1.);
        }
    }

    fn edges(&self, a: Row, z: Row, i: usize, tail: bool, end: f64) {
        for (side, inner) in [false, true].into_iter().enumerate() {
            let width = if tail { 0.17 } else { 0.15 + 0.012 * ((i + side * 2) % 5) as f64 };
            let [p, r] = a.verge(inner, width);
            let [q, s] = z.verge(inner, width);
            self.rock([p, q, s, r], i * 2 + side, tail, [a.0[0] <= END + 1e-8, z.0[0] >= end - 1e-8]);
        }
    }
}

pub(super) fn draw(b: &Batch, site: Site, detail: Detail) {
    let surf = Surface { b, site };
    let [lo, end] = if site.turn > 0. { [site.lo, site.hi] } else { [-site.hi, -site.lo] };
    let n = ((-HALF - lo) / 1.6).ceil() as usize;
    for i in 0..n {
        let t = |j: usize| lo + (-HALF - lo) * j as f64 / n as f64;
        let (a, z) = (t(i), t(i + 1));
        surf.flat(Mat::STONE, [[a, 0.], [z, 0.], [z, DEPTH], [a, DEPTH]], SOIL);
    }
    let slab = [[-HALF, RUN], [HALF, RUN], [HALF, LANDING], [-HALF, LANDING]];
    surf.flat(Mat::GRANITE, slab, 0xbab6ab);
    if detail != Detail::Far {
        surf.edges(Row(slab[0], slab[1]), Row(slab[3], slab[2]), 17, false, end);
    }
    walk(detail, end, |i, a, z, tail| {
        surf.soil(a, z);
        surf.bricks(a, z, i, detail, tail);
        if detail != Detail::Far {
            surf.edges(a, z, i, tail, end);
        }
        if tail && z.0[0] >= end - 1e-8 {
            let f = 0.14 / (z.0[0] - a.0[0]);
            let p = z.at(0.012);
            let q = z.at(0.988);
            surf.rock([mix(p, a.at(0.012), f), p, q, mix(q, a.at(0.988), f)], 38, false, [true, true]);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::fixture;
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    fn area([p, q, r, s]: [P; 4]) -> f64 {
        let det = |a: P, b: P| (a[0] - p[0]) * (b[1] - p[1]) - (b[0] - p[0]) * (a[1] - p[1]);
        let (x, y) = (det(q, r), det(r, s));
        assert!(x * y > 0., "folded or empty patch");
        0.5 * (x + y).abs()
    }

    #[test]
    fn paving_and_soil_partition_the_top_except_the_four_steps() {
        for detail in [Detail::Near, Detail::Mid, Detail::Far] {
            for end in [6., 19., 26.2, 28.] {
                let mut last = Row([-HALF, LANDING], [HALF, LANDING]);
                let mut sum = 2. * HALF * (LANDING - RUN);
                walk(detail, end, |_, a, z, _| {
                    assert_eq!([a.0, a.1], [last.0, last.1]);
                    assert!(z.0[0] > a.0[0] && z.1[0] > a.1[0]);
                    last = z;
                    sum += area([a.0, z.0, z.1, a.1]);
                    sum += area([a.0, z.0, [z.0[0], DEPTH], [a.0[0], DEPTH]]);
                    sum += area([[a.1[0], 0.], [z.1[0], 0.], z.1, a.1]);
                });
                assert!((last.0[0] - end).abs() < 1e-9);
                assert!((sum - ((end + HALF) * DEPTH - 2. * HALF * RUN)).abs() < 1e-8);
            }
        }
    }

    #[test]
    fn the_returns_and_plantings_are_outside_the_bend() {
        for i in 0..=90 {
            let row = Row::bend((i as f64).to_radians());
            let [[t, u], outer] = row.verge(false, 0.198);
            let [[q, v], inner] = row.verge(true, 0.198);
            assert!(outer[0] >= -HALF - 0.199 && outer[1] < DEPTH);
            assert!(inner[0] >= HALF - 1e-9 && inner[1] >= LANDING);
            assert!(((t - q).hypot(u - v) - 2. * HALF).abs() < 1e-9);
        }
        for i in 0..=2500 {
            let row = Row::straight(END + i as f64 * 0.01);
            assert!(row.verge(true, 0.17)[1][1] >= 1.45);
            assert!(row.verge(false, 0.17)[1][1] < DEPTH);
        }
    }

    #[test]
    fn both_track_frames_keep_the_threshold_height_and_triangle_budget() {
        for side in [-1., 1.] {
            let site = Site { s: side, dir: side, lo: -12., hi: 28., ..fixture() };
            for (detail, limit) in [(Detail::Near, 2450), (Detail::Mid, 550), (Detail::Far, 120)] {
                let b = batch();
                let top = site.point(&b, 0., RUN, TOP).y;
                draw(&b, site, detail);
                let mut count = 0;
                let mut paving = false;
                for call in b.finish().draws {
                    let Shape::Standard(g) = &call.shape else { panic!("unexpected garden geometry") };
                    count += g.indices.len() / 3;
                    if call.material == Mat::BASE {
                        paving = true;
                        assert!(g.vertices.iter().all(|p| (f64::from(p.position[1]) - top).abs() < 1e-5));
                    }
                }
                assert!(paving && count > 0 && count <= limit);
            }
        }
    }
}
