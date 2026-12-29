//! 밤에 열차의 칸마다 역과 굴의 등이 비추는 몫. 비를 가리는 지붕의 범위와 승강장의 끝, 굴 어귀를 그대로 쓴다.
use super::lighting::Portal;
use crate::course::{Course, Platform};
use crate::geom::Matrix4;
use crate::js;
use crate::lines::smoothstep;
use crate::scene::stations::roof_sky::roofs;
use crate::scene::turnout::platform_end;
use std::cell::RefCell;

/// 역에서 등이 닿는 곳: 선로를 따라 두 끝과, 선로에서 옆으로 닿는 거리.
type Zone = [f64; 3];
/// 승강장 바깥쪽 선로까지 불빛이 닿는 거리와, 거기서 스러지는 거리(m). 추정이다.
const SPILL: [f64; 2] = [4., 8.];
/// 이만큼 떨어진 선로는 같은 굴이 아니고, 높이가 이만큼 다르면 다른 층이다(m).
const BORE: f64 = 15.;
const STOREY: f64 = 6.;

/// 한 프레임 동안 쓴다.
pub struct Shelter<'a> {
    course: &'a Course,
    portals: &'a [Portal],
    /// 눈이 있는 거리. 차의 자리를 찾기 시작하는 곳이다.
    from: f64,
    /// 이번 프레임에 물어본 역.
    zones: RefCell<Vec<(usize, Option<Zone>)>>,
}
impl<'a> Shelter<'a> {
    pub fn new(course: &'a Course, portals: &'a [Portal], from: f64) -> Self {
        Self { course, portals, from, zones: RefCell::default() }
    }
    /// 선로를 따라간 거리와 옆으로 떨어진 거리, 선로의 높이. 선로에서 너무 벗어난 것은 없다.
    fn along(&self, x: f64, z: f64) -> Option<[f64; 3]> {
        let mut d = self.from;
        for _ in 0..10 {
            let p = self.course.frame(d);
            let (u, v) = (x - p.x, z - p.z);
            let step = u * p.dx + v * p.dz;
            if step.abs() < 0.2 {
                return Some([d + step, (v * p.dx - u * p.dz).abs(), p.y]);
            }
            d += step.clamp(-200., 200.);
        }
        None
    }
    fn zone(&self, st: &Platform) -> Option<Zone> {
        if let Some((_, zone)) = self.zones.borrow().iter().find(|z| z.0 == st.index) {
            return *zone;
        }
        let zone = (st.outside || &*st.stop.code == "P144-1").then(|| {
            let [from, to, wide] = roofs(self.course, st, 0.).shelter;
            let [a, z] = [-1., 1.].map(|side| platform_end(self.course, st, side));
            [js::min(from, a), js::max(to, z), wide]
        });
        self.zones.borrow_mut().push((st.index, zone));
        zone
    }
    /// 길이 `length`인 차가 `at`에 있을 때 등 밑에 든 몫. 차가 걸친 만큼 바뀌므로 드나들 때 튀지 않는다.
    pub fn share(&self, at: &Matrix4, length: f64) -> f64 {
        let [x, y, z] = [12, 13, 14].map(|k| at.elements[k]);
        let Some([d, side, level]) = self.along(x, z).filter(|p| (y - p[2]).abs() < STOREY) else { return 0. };
        let half = length / 2.;
        let mouth = || self.portals.iter().map(|p| (d - p.at) * p.out).find(|ray| ray.abs() < half);
        let tunnel = if side > BORE {
            0.
        } else if let Some(ray) = mouth() {
            0.5 - ray / length
        } else {
            f64::from(u8::from(self.course.tunnel(d)))
        };
        let station = self.zone(self.course.nearest(d)).map_or(0., |[from, to, wide]| {
            let within = (js::min(d + half, to) - js::max(d - half, from)) / length;
            within.clamp(0., 1.) * (1. - smoothstep(wide + SPILL[0], wide + SPILL[1], side))
        });
        js::max(tunnel, station)
    }
}

#[cfg(test)]
mod tests {
    use super::super::lighting::portals;
    use super::*;
    use crate::seoul::network::{Database, departure};

    /// 지상역의 승강장에 든 차는 등만, 역과 굴에서 먼 차는 하늘만 받고, 그 사이에서는 조금씩 바뀐다.
    #[test]
    fn cars_pass_between_the_lamps_and_the_sky() {
        const LONG: f64 = 20.;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("K2").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K2", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let gates = portals(&c);
            let share = |from: f64, d: f64, side: f64| {
                let p = c.place(d, side, 0.);
                Shelter::new(&c, &gates, from).share(Matrix4::new().make_translation(p.x, p.y, p.z), LONG)
            };
            let st = c.stations.iter().find(|st| st.outside && !c.tunnel(st.d) && gates.iter().all(|g| (g.at - st.d).abs() > 400.)).unwrap();
            assert!((share(st.d - 150., st.d, 0.) - 1.).abs() < 1e-9 && share(st.d, st.d, 60.) < 1e-9, "{}", st.stop.name);
            let mut last = 1.;
            for k in 0..=400 {
                let now = share(st.d, st.d + f64::from(k), 0.);
                assert!((now - last).abs() < 1.1 / LONG, "{k}: {last} {now}");
                last = now;
                if last <= 0. {
                    break;
                }
            }
            assert!(last <= 0., "{} {last}", st.stop.name);
            // 굴 어귀의 안쪽, 한가운데, 바깥쪽. 어귀에서 먼 역이 겹치지 않는 곳만 본다.
            let gate = gates.iter().find(|g| c.nearest(g.at).away(g.at) > 80. && gates.iter().all(|o| o == *g || (o.at - g.at).abs() > 60.)).unwrap();
            let at = |ray: f64| share(gate.at, gate.at + ray * gate.out, 0.);
            assert!((at(-15.) - 1.).abs() < 1e-9 && (at(0.) - 0.5).abs() < 0.02 && at(15.) < 1e-9, "{gate:?}");
        }
    }
}
