//! src/scene/stations/chowol-viaduct.ts
//!
//! 경강선 고가의 흰 난간과 초월~곤지암 사장교. 운전실 영상 y1SC3C0GhiI
//! 840–861초와 1137–1204초, 수인선 고가의 회색 난간은 9Ea7jFvnkZQ 69–81초의 어림이며 도면 치수가 아니다.
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, P3, Sweep};
use crate::scene::props::placing::{POSTS, bowed_railing, braced_railing, thinned, twin_railing};
use crate::scene::verge::{Barrier, barriers};
use crate::scene::way::gap_at;

const KERB: f64 = 0.3;
const RAILS: [f64; 4] = [0.52, 0.77, 1.02, 1.32];
/// From the axis of the outer road to the outer face of the railing.
pub const RAILING: f64 = 2.78;
/// Low kerb with a white four-bar railing, instead of the tall city parapet.
pub fn viaduct_rail(b: &Batch, a: f64, z: f64, side: f64, x0: &dyn Fn(f64) -> f64) {
    // Leave out the stretches where a noise wall or solid parapet stands.
    let mut runs: Vec<Barrier> = barriers(&b.course, a, z).into_iter().filter(|r| r.side == 0. || r.side == side).collect();
    js::sort_by(&mut runs, |p, q| p.a - q.a);
    let mut from = a;
    for run in runs {
        if run.a - from > 0.05 {
            railing(b, from, run.a, side, x0);
        }
        from = js::max(from, run.z);
    }
    if z - from > 0.05 {
        railing(b, from, z, side, x0);
    }
}
fn railing(b: &Batch, a: f64, z: f64, side: f64, x0: &dyn Fn(f64) -> f64) {
    let st = b.course.nearest((a + z) / 2.);
    let tone =
        if b.course.line.code == "Kh" && matches!(st.stop.code.as_str(), "K412" | "K413" | "K414" | "K415") { 0xe6e9e8 } else { 0xb7bbba };
    let q = side * 2.48;
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &[P3(q, -0.4, 0.7), P(q, KERB), P(q + side * 0.3, KERB), P(q + side * 0.3, -0.4)],
        0xccd3d8,
        2.,
        2.5,
        Sweep { shift: Some(x0), ..Default::default() },
    );
    if bowed_railing(b, a, z, side, x0) || braced_railing(b, a, z, side, x0) || twin_railing(b, a, z, side, x0) {
        return;
    }
    let x = q + side * 0.15;
    for y in RAILS {
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(x - side * 0.03, y - 0.025), P(x - side * 0.03, y + 0.025), P(x + side * 0.03, y + 0.025)],
            tone,
            2.,
            2.5,
            Sweep { shift: Some(x0), ..Default::default() },
        );
    }
    thinned(b, [a, z], &|d| x0(d) + x, POSTS, |b| {
        for d in js::upto(js::ceil(a / 2.) * 2., z, 2.) {
            b.box_(Mat::PAINT, d, x0(d) + x + side * 0.05, (KERB + 1.36) / 2., 0.1, 1.36 - KERB, 0.09, tone);
        }
    });
}
// 초월역에서 곤지암 쪽으로 잰 두 탑의 자리. 영상 속 탑 간격과 화각으로 어림했다.
const TOWERS: [f64; 2] = [1830., 1915.];
const CROWN: f64 = 13.2;
const WALL: f64 = 2.2;
pub fn tower_sites(c: &Course) -> Vec<f64> {
    if c.line.code != "Kh" {
        return vec![];
    }
    c.stations.iter().find(|s| s.stop.code == "K414").map_or(vec![], |st| TOWERS.map(|t| st.d + c.dir * t).to_vec())
}
/// The middle of the tower on one side at `d`, to the right of the course. The parapets run into them.
pub fn tower_line(c: &Course, d: f64, side: f64) -> f64 {
    (if side < 0. { 0. } else { gap_at(c, d) }) + side * 3.55
}
/// Two pairs of short towers that widen at the top, with fans of white stays
/// down to the solid parapets.
pub fn stay_towers(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    for d in tower_sites(c) {
        if d < a || d >= z {
            continue;
        }
        for side in [-1., 1.] {
            let at = |s: f64| tower_line(c, s, side);
            let x = at(d);
            let concrete = 0xe6ecef;
            b.box_(Mat::CEMENT, d, x, (WALL - 1.6) / 2., 1.15, WALL + 1.6, 3.2, concrete);
            b.box_(Mat::CEMENT, d, x, (WALL + 8.4) / 2., 0.95, 8.4 - WALL, 2.1, concrete);
            b.box_(Mat::CEMENT, d, x, (8.4 + CROWN) / 2., 1.35, CROWN - 8.4, 1.7, concrete);
            for way in [-1., 1.] {
                for i in js::range(0., 5.) {
                    let foot = d + way * (15. + i * 5.5);
                    b.rod(
                        Mat::PAINT,
                        b.coord(d, x, 8.7 + i * 0.85),
                        b.coord(foot, at(foot) - side * 0.12, WALL - 0.1),
                        0.075,
                        0xf0f1ee,
                        0.,
                    );
                    b.box_(Mat::CEMENT, foot, at(foot) - side * 0.2, WALL - 0.35, 0.5, 0.9, 1.1, concrete);
                }
            }
        }
    }
}
