//! 맨땅에 선 지하 출구에서 가장 가까운 보도까지의 길. 실제 출구는 모두 보도나 광장에 붙어 있는데, 지도의
//! 도로가 실제보다 좁거나 출구가 도로에서 떨어져 있으면 앞바닥만 풀밭에 떠 있었다. 앞이나 옆으로 곧게
//! 가서 처음 만나는 보도까지 블록을 깐다. 길의 폭과 닿는 거리는 추정이다.
use super::exit_shape::{Shape, exit_shape};
use super::geometry::Batch;
use super::land::Land;
use super::stations::exit_court::court_ground;
use super::subway_entrances::{Entry, entrances_near, pave, threshold_on_ground};
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use std::collections::HashMap;
use std::sync::Mutex;

const HALF: f64 = 1.5;
const REACH: f64 = 22.;
const STEP: f64 = 0.5;
/// 한 걸음에 땅이 이보다 더 오르내리면 걸을 수 없는 비탈이다.
const RISE: f64 = 0.14;
/// 땅과 보도의 높이가 이보다 더 다르면 잇지 않는다.
const KERB: f64 = 0.45;
/// 땅에서 블록까지. 출구의 앞바닥과 같다.
const LIFT: f64 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Path {
    /// 앞바닥의 가장자리. 출구를 가운데로 한 `u`와 `v`.
    from: [f64; 2],
    out: [f64; 2],
    reach: f64,
    /// 만나는 보도의 윗면.
    top: f64,
}
fn place(e: &Entry, u: f64, v: f64) -> [f64; 2] {
    let (s, c) = js::sin_cos(e.yaw);
    [e.x + c * u + s * v, e.z - s * u + c * v]
}
impl Path {
    /// 길을 따라 `d`, 옆으로 `q`.
    fn at(&self, d: f64, q: f64) -> [f64; 2] {
        let ([u, v], [a, b]) = (self.from, self.out);
        [u + a * d - b * q, v + b * d + a * q]
    }
}
fn floor(land: &(impl Land + ?Sized), [x, z]: [f64; 2]) -> f64 {
    js::max(land.ground(x, z), land.covering(x, z))
}
/// 이미 보도에 닿은 출구와 스스로 앞마당을 까는 출구에는 없다.
pub fn path(land: &(impl Land + ?Sized), e: &Entry) -> Option<Path> {
    let own = matches!(exit_shape(e).shape, Shape::Lean(_));
    let [x, z] = place(e, 0., -e.length / 2. - 1.);
    if WEB_LOOK || own || court_ground(x, z, 0.) || !threshold_on_ground(land, e) {
        return None;
    }
    let ([right, left, ahead, _], half, front) = (e.apron, e.width / 2., -e.length / 2.);
    // 문 앞에서 앞으로, 그리고 앞바닥의 두 옆으로.
    let aside = front - js::min(ahead, HALF);
    let ways = [([0., front - ahead], [0., -1.]), ([half + left, aside], [1., 0.]), ([-half - right, aside], [-1., 0.])];
    let found = ways.into_iter().filter(|_| ahead > 1.).filter_map(|(from, out)| {
        let mut path = Path { from, out, reach: 0., top: 0. };
        let mut last: Option<[f64; 3]> = None;
        for d in js::upto(0., REACH, STEP) {
            let spots = [-HALF, 0., HALF].map(|q| {
                let [u, v] = path.at(d, q);
                place(e, u, v)
            });
            let y = spots.map(|p| floor(land, p));
            let [x, z] = spots[1];
            let paved = land.paving(x, z);
            if paved.is_finite() {
                (path.reach, path.top) = (d, paved);
                return (d > 0. && js::abs(paved - y[1]) < KERB).then_some(path);
            }
            let blocked = spots.iter().any(|[x, z]| land.water(*x, *z) || land.on_track(*x, *z, 1., 1., 0.) || land.roof_at(*x, *z) != f64::NEG_INFINITY);
            let steep = last.is_some_and(|last| (0..3).any(|i| js::abs(y[i] - last[i]) > RISE));
            if blocked || steep || y.iter().any(|y| !y.is_finite()) {
                return None;
            }
            last = Some(y);
        }
        None
    });
    found.min_by(|a, b| a.reach.total_cmp(&b.reach))
}
pub fn draw(b: &Batch, land: &dyn Land, e: &Entry) {
    let Some(path) = path(land, e) else { return };
    let n = js::ceil(path.reach);
    let point = |i: f64, q: f64, up: f64| {
        let d = path.reach * i / n;
        let [u, v] = path.at(d, q);
        let p = place(e, u, v);
        // 끝은 보도의 윗면에 닿는다.
        let y = if i == n { path.top + 0.01 } else { floor(land, p) + LIFT };
        v3(p[0], y + up, p[1])
    };
    let tone = super::props::placing::paving(point(0., 0., 0.)).blocks;
    for i in js::range(0., n) {
        for [p, q] in [[-HALF, 0.], [0., HALF]] {
            pave(b, tone, [point(i, p, 0.), point(i + 1., p, 0.), point(i + 1., q, 0.), point(i, q, 0.)]);
        }
        let [p, q, r, s] = [(i, -0.15), (i + 1., -0.15), (i + 1., 0.15), (i, 0.15)].map(|(i, q)| point(i, q, 0.018));
        b.quad(Mat::PAINT, p, q, r, s, 0xf1c046, 1.);
    }
}

#[derive(Default)]
struct Paths(Mutex<HashMap<[u64; 2], Option<Path>>>);
/// 나무를 심지 않을 자리인가.
pub fn taken(c: &Course, land: &dyn Land, x: f64, z: f64, width: f64) -> bool {
    let margin = HALF + js::min(width * 0.35, 3.);
    entrances_near(x, z).filter(|e| js::hypot(&[e.x - x, e.z - z]) < REACH + 12.).any(|e| {
        let known = c.memo.get(Paths::default);
        let key = [e.x.to_bits(), e.z.to_bits()];
        let seen = known.0.lock().unwrap().get(&key).copied();
        let way = seen.unwrap_or_else(|| {
            let way = path(land, e);
            known.0.lock().unwrap().insert(key, way);
            way
        });
        way.is_some_and(|w| {
            let (s, co) = js::sin_cos(e.yaw);
            let (dx, dz) = (x - e.x, z - e.z);
            let (u, v) = (dx * co - dz * s - w.from[0], dx * s + dz * co - w.from[1]);
            let (d, q) = (u * w.out[0] + v * w.out[1], v * w.out[0] - u * w.out[1]);
            d > -margin && d < w.reach + margin && js::abs(q) < margin
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::land::Surface;
    use crate::scene::subway_entrances::entrances;

    /// 평평한 땅. 출구에서 앞으로 `far` m 밖은 모두 보도다.
    struct Field {
        e: &'static Entry,
        far: f64,
        slope: f64,
    }
    impl Field {
        fn ahead(&self, x: f64, z: f64) -> f64 {
            let (s, c) = js::sin_cos(self.e.yaw);
            -((x - self.e.x) * s + (z - self.e.z) * c)
        }
    }
    impl Surface for Field {
        fn ground(&self, x: f64, z: f64) -> f64 {
            10. + js::max(0., self.ahead(x, z) - 9.) * self.slope
        }
    }
    impl Land for Field {
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn paving(&self, x: f64, z: f64) -> f64 {
            if self.ahead(x, z) > self.far { self.ground(x, z) + 0.2 } else { f64::NEG_INFINITY }
        }
    }
    #[test]
    fn a_path_runs_to_the_nearest_pavement_over_even_ground() {
        if WEB_LOOK {
            return;
        }
        let e = entrances().find(|e| e.station == "어린이대공원" && e.exit == "2").unwrap();
        let edge = e.length / 2. + e.apron[2];
        let way = path(&Field { e, far: edge + 10., slope: 0. }, e).unwrap();
        assert_eq!(way.out, [0., -1.]);
        assert!((10. ..=10.5).contains(&way.reach) && js::abs(way.top - 10.2) < 1e-9, "{way:?}");
        // 이미 닿았거나 너무 멀거나 비탈이 가파르면 놓지 않는다.
        assert_eq!(path(&Field { e, far: edge - 1., slope: 0. }, e), None);
        assert_eq!(path(&Field { e, far: edge + REACH + 1., slope: 0. }, e), None);
        assert_eq!(path(&Field { e, far: edge + 10., slope: 0.6 }, e), None);
    }
}
