//! The river section of Cheongdam Bridge: steel V legs on wall piers carry
//! the road, and the railway deck hangs from the road between them.
//!
//! 치수는 서울시 누리집의 「복층교량 청담대교를 바라보며」(정동순)에 실린
//! 단면도와 종평면도에서 읽었다. 경간 60 + 90 x 6 + 60 = 660 m, 도로 거더 폭
//! 3 m와 안쪽 간격 9 m, 다리 폭은 위 3.0 m와 발 1.73 m, 교각 어깨 폭 17 m와
//! 아래 15 m, 어깨 위 가운데 벽 8 m, 케이블 길이 11.5 m.
//! 레일에서 도로면까지는 도면이 9.5 m이지만 뚝섬 램프가 8.85 m로 이어져 있어
//! 도로 아래 높이만 거기에 맞췄다. 다리의 두께, 교각의 두께, 받침과 점검
//! 발판의 크기는 사진(뚝섬 야경, 서울경관기록 05F01310Ba2000)의 눈대중이다.
use super::geometry::*;
use crate::geom::*;
use crate::js;
use crate::material::Mat;

/// Joints at both ends of the 660 m frame, from the south end of Jayang. The
/// first one stands just inside the north bank, clear of the riverside path.
pub const JOINTS: [f64; 2] = [95., 755.];
/// The seven V piers.
pub const PIERS: [f64; 7] = [155., 245., 335., 425., 515., 605., 695.];
/// Underside of the road girders above the rails.
pub const SOFFIT: f64 = 6.44;
/// Middle of a road girder beside the axis of the bridge.
pub const GIRDER: f64 = 6.;
/// Pier shoulder and railway box girder.
const SHOULDER: f64 = -7.62;
const BOX_FOOT: f64 = -3.2;
/// Where the legs meet their bearing and where they vanish in the girder.
const FOOT: f64 = -6.6;
const HEAD: f64 = SOFFIT + 0.5;

/// Finishes that follow the flood lights.
#[derive(Clone, Copy)]
pub struct Finish {
    pub leg: Mat,
    pub pier: Mat,
    pub led: Mat,
}

/// A frame of the bridge: distances run south from Jayang.
pub struct Deck<'a> {
    pub b: &'a Batch,
    pub at: &'a dyn Fn(f64) -> f64,
    pub middle: f64,
    pub finish: Finish,
}
impl Deck<'_> {
    fn point(&self, d: f64, m: f64, x: f64, y: f64) -> Vector3 {
        // Everything of one pier hangs on the frame of its middle, so the
        // sides of a leg stay flat on the bend as well.
        let along = (self.at)(m) - d;
        let p = self.b.frame(d);
        let mut v = self.b.coord(d, self.middle + x, y);
        v.x += p.dx * along;
        v.z += p.dz * along;
        v
    }
    /// A face seen from the side away from `inside`.
    fn face(&self, key: Mat, mut p: [(Vector3, [f64; 2]); 4], inside: Vector3, color: u32) {
        let u = *p[1].0.clone().sub(p[0].0);
        let v = *p[3].0.clone().sub(p[0].0);
        let normal = *Vector3::default().cross_vectors(u, v);
        let out = *p[0].0.clone().add(p[2].0).multiply_scalar(0.5).sub(inside);
        if normal.x * out.x + normal.y * out.y + normal.z * out.z < 0. {
            p.reverse();
        }
        self.b.quad_uv(key, p, color);
    }
    /// One tapering box leg, cut level at both ends.
    fn leg(&self, m: f64, side: f64, way: f64) {
        let d = (self.at)(m);
        let level = |y: f64| {
            let t = (y - FOOT) / (HEAD - FOOT);
            // (middle and half length along the bridge, middle and half width)
            (0.4 + 22.6 * t, 1.6 + 0.9 * t, 6.1 - 0.1 * t, 0.865 + 0.635 * t, t)
        };
        let rows = [FOOT, HEAD].map(level);
        let corner = |r: usize, s: f64, q: f64| {
            let (run, long, x, half, t) = rows[r];
            let y = FOOT + (HEAD - FOOT) * t;
            self.point(d, m + way * (run + s * long), side * (x + q * half), y)
        };
        let inside = *corner(0, 0., 0.).lerp(corner(1, 0., 0.), 0.5);
        for [(s, q), (s2, q2)] in [[(-1., -1.), (1., -1.)], [(1., -1.), (1., 1.)], [(1., 1.), (-1., 1.)], [(-1., 1.), (-1., -1.)]] {
            let ring =
                [(corner(0, s, q), [0., 0.]), (corner(0, s2, q2), [1., 0.]), (corner(1, s2, q2), [1., 1.]), (corner(1, s, q), [0., 1.])];
            self.face(self.finish.leg, ring, inside, 0x838f8a);
        }
    }
    /// A wall with round ends between two levels: (level, width, thickness).
    fn drum(&self, m: f64, low: (f64, f64, f64), high: (f64, f64, f64), wall: Mat, ends: Mat, color: u32) {
        const STEPS: usize = 8;
        let d = (self.at)(m);
        let half = |(_, w, t): (f64, f64, f64), i: usize, side: f64| {
            let a = PI * (i as f64 / STEPS as f64 - 0.5);
            (side * (w / 2. - t / 2. + t / 2. * js::cos(a)), t / 2. * js::sin(a))
        };
        let at = |r: (f64, f64, f64), i: usize, side: f64| {
            let (x, run) = half(r, i, side);
            self.point(d, m + run, x, r.0)
        };
        let inside = *self.point(d, m, 0., low.0).lerp(self.point(d, m, 0., high.0), 0.5);
        for side in [-1., 1.] {
            for i in 0..STEPS {
                let u = i as f64 / STEPS as f64;
                let v = u + 1. / STEPS as f64;
                let end = [
                    (at(low, i, side), [u, 0.]),
                    (at(low, i + 1, side), [v, 0.]),
                    (at(high, i + 1, side), [v, 1.]),
                    (at(high, i, side), [u, 1.]),
                ];
                self.face(ends, end, inside, color);
            }
        }
        for i in [0, STEPS] {
            let (w, h) = (low.1 - low.2, high.0 - low.0);
            let side = [
                (at(low, i, -1.), [0., 0.]),
                (at(low, i, 1.), [w / 3., 0.]),
                (at(high, i, 1.), [w / 3., h / 3.]),
                (at(high, i, -1.), [0., h / 3.]),
            ];
            self.face(wall, side, inside, color);
        }
        for i in 0..STEPS {
            let lid = [at(high, i, -1.), at(high, i, 1.), at(high, i + 1, 1.), at(high, i + 1, -1.)];
            let uv = |k: usize| [if k == 0 || k == 3 { 0. } else { high.1 / 3. }, (i + usize::from(k > 1)) as f64 / 5.];
            self.face(wall, std::array::from_fn(|k| (lid[k], uv(k))), inside, color);
        }
    }
    /// A pier in the river with its four legs and the hangers beside them.
    fn v_pier(&self, m: f64, water: f64) {
        let (b, d, x) = (self.b, (self.at)(m), self.middle);
        let base = water - b.frame(d).y;
        let bend = js::max(SHOULDER - 4.2, base + 1.);
        let Finish { pier, led, .. } = self.finish;
        self.drum(m, (bend, 17., 5.), (SHOULDER, 17., 5.), Mat::CEMENT, pier, 0xaca795);
        self.drum(m, (base, 15., 4.6), (bend, 17., 5.), Mat::CEMENT, pier, 0xaca795);
        self.drum(m, (base - 1.4, 18., 7.6), (base + 0.55, 18., 7.6), Mat::CEMENT, Mat::CEMENT, 0x716d64);
        // The wall between the legs carries the railway girders.
        b.box_(Mat::CEMENT, d, x, (SHOULDER + BOX_FOOT) / 2. - 0.2, 8.08, BOX_FOOT - SHOULDER, 3.4, 0xaaa497);
        for s in [-2.55, 2.55] {
            b.box_(Mat::STEEL, d, x + s, BOX_FOOT - 0.1, 1.5, 0.2, 1.5, 0x454b49);
        }
        for side in [-1., 1.] {
            let foot = x + side * 6.1;
            b.box_(Mat::CEMENT, d, foot, SHOULDER + 0.18, 2.9, 0.4, 3.7, 0x9b978b);
            b.pole(Mat::STEEL, d, foot, (SHOULDER + 0.38 + FOOT) / 2., 0.74, FOOT - SHOULDER - 0.38, 0x3c4241);
            b.box_(Mat::PAINT, d, foot, FOOT - 0.02, 1.9, 0.12, 4.2, 0x596865);
            for way in [-1., 1.] {
                self.leg(m, side, way);
                b.box_(led, d + way * 2.35, x + side * 7.6, SHOULDER + 0.24, 0.62, 0.2, 0.3, 0xf6d6a5);
                self.hanger(m + way * 26.4, side);
            }
            // Inspection walk around the end of the pier.
            b.box_(Mat::STEEL, d, x + side * 7.3, SHOULDER - 0.55, 4.1, 0.1, 6.7, 0x7c827c);
            for rise in [0.5, 1.05] {
                let y = SHOULDER - 0.5 + rise;
                b.box_(Mat::STEEL, d, x + side * 9.33, y, 0.05, 0.05, 6.7, 0xa9a997);
                for end in [-3.33, 3.33] {
                    b.box_(Mat::STEEL, d + end, x + side * 7.3, y, 4.1, 0.05, 0.05, 0xa9a997);
                }
            }
            for run in [-3.33, -1.11, 1.11, 3.33] {
                b.box_(Mat::STEEL, d + run, x + side * 9.33, SHOULDER + 0.02, 0.06, 1.1, 0.06, 0xa9a997);
            }
        }
    }
    /// Two cables of 187 wires from the road girder to the railway deck.
    fn hanger(&self, m: f64, side: f64) {
        let (b, x) = (self.b, self.middle + side * 5.05);
        let d = (self.at)(m);
        b.box_(Mat::PAINT, d, x - side * 0.12, -1.22, 0.62, 0.86, 3., 0x5b6d68);
        for run in [-0.85, 0.85] {
            b.pole(Mat::PAINT, d + run, x, (SOFFIT - 0.6) / 2., 0.07, SOFFIT + 1., 0x3d4544);
            b.pole(Mat::STEEL, d + run, x, -0.62, 0.13, 0.42, 0x7f8884);
        }
    }
    /// Tall round columns at the ends of the frame, with a beam for the rails.
    fn joint(&self, m: f64, water: f64) {
        let (b, d, x) = (self.b, (self.at)(m), self.middle);
        let base = water - 1.2 - b.frame(d).y;
        for side in [-1., 1.] {
            b.pole(Mat::COLUMN, d, x + side * 6.5, (base + SOFFIT) / 2., 1.1, SOFFIT - base, 0xb3afa3);
            b.box_(Mat::CEMENT, d, x + side * 2.55, BOX_FOOT + 0.75, 2., 1.5, 1.7, 0x8f8b80);
        }
        b.box_(Mat::CEMENT, d, x, BOX_FOOT - 0.85, 13., 1.7, 2.3, 0xaaa497);
    }
    /// The whole frame. `water` is the level of the river.
    pub fn build(&self, water: f64) {
        let b = self.b;
        for m in JOINTS {
            self.joint(m, water);
        }
        for m in PIERS {
            self.v_pier(m, water);
        }
        let ends = JOINTS.map(self.at);
        let (lo, hi) = (js::min(ends[0], ends[1]), js::max(ends[0], ends[1]));
        for side in [-1., 1.] {
            let rail = self.middle + side * 2.55;
            let points = [P(-1.4, -1.6), P(-1.4, BOX_FOOT), P(1.4, BOX_FOOT), P(1.4, -1.6)];
            b.sweep_with(Mat::PAINT, lo, hi, &points, 0x5f726d, 2., 3., Sweep { shift: Some(&|_| rail), ..Default::default() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spans_are_those_of_the_drawing() {
        let mut stations = vec![JOINTS[0]];
        stations.extend(PIERS);
        stations.push(JOINTS[1]);
        let spans: Vec<f64> = stations.windows(2).map(|w| w[1] - w[0]).collect();
        assert_eq!(spans, [60., 90., 90., 90., 90., 90., 90., 60.]);
    }
}
