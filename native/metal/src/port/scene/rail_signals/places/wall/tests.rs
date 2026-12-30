//! `cargo test -p seoul-port --release --lib --features app-look -- --nocapture on_the_walls`
//! draws the heads of the app and prints how many hang on a wall.
use super::super::tests::courses;
use super::super::{Kind, Mount, mains, sites};
use super::*;
use crate::material::Surfaces;
use crate::model::Model;
use crate::scene::geometry::Batch;
use crate::scene::pieces::{points, put};
use crate::scene::wayside::wayside;
use std::sync::Arc;

const LINES: [&str; 12] = ["K1", "K1S", "K1D", "K1G", "K4", "Kd", "Kc", "KcS", "Kf", "KfG", "Kh", "Ki"];

/// Every corner of what is drawn at `d`, across the course and above its rails. The
/// receivers between the rails are lower than 0.3 m.
fn corners(c: &Arc<Course>, kit: &Arc<Surfaces>, d: f64) -> Vec<[f64; 2]> {
    let b = Batch::new(c, kit, "");
    wayside(&b, d - 0.01, d + 0.01);
    across(c, &b.finish(), d)
}
fn across(c: &Course, model: &Model, d: f64) -> Vec<[f64; 2]> {
    let (f, sign) = (c.frame(d), c.layout_sign(d));
    let mut out: Vec<[f64; 2]> = points(model).iter().map(|p| [((p.z - f.z) * f.dx - (p.x - f.x) * f.dz) * sign, p.y - f.y]).collect();
    out.retain(|p| p[1] > 0.3);
    out
}
/// How far a corner is inside the room of the coaches on any road.
fn intrusion(c: &Course, d: f64, points: &[[f64; 2]]) -> f64 {
    let train = &c.line.train;
    let roads = roads(c, d);
    let overhang = c.curvature(d).abs() * js::pow(train.length, 2.) * 0.066;
    let (f, sign) = (c.frame(d), c.layout_sign(d));
    let roll = js::sin(f.roll) * sign;
    let inside = |p: &[f64; 2], road: &f64| {
        // 점은 땅에서 잰 것이므로 배치의 선로도 땅의 자리로 옮긴다.
        let q = p[0] - f.onto(road * sign) * sign;
        let lean = js::max(0., -p[1] * roll * js::sign(q));
        train.width / 2. + overhang + lean - q.abs()
    };
    points.iter().flat_map(|p| roads.iter().map(move |r| inside(p, r))).fold(f64::NEG_INFINITY, js::max)
}

/// What hangs on the wall of a tunnel reaches it, does not go through it and leaves the
/// coaches on every road their room.
#[test]
fn signals_on_the_walls_keep_off_the_trains() {
    let kit = Surfaces::open();
    let (mut wrong, mut all, mut gongdeok) = (vec![], 0, 0);
    for pair in courses(&LINES) {
        for c in &pair {
            // On posts and on walls: the signals of the plan, then the repeaters.
            let mut count = [[0, 0], [0, 0]];
            let mut hung = vec![];
            for (h, _) in mains(c).into_iter().filter(|(h, _)| c.tunnel(h.d) && matches!(h.control, Control::Ats | Control::Atp)) {
                let at = holds(c, &h, 2.21);
                count[0][at.is_some() as usize] += 1;
                hung.extend(at.map(|x| (h.d, x)));
                if c.line.code == "Kc" && h.role == SignalRole::Departure && c.stations[h.station].stop.name == "공덕" {
                    assert!(at.is_some(), "{:+} {h:?}", c.dir);
                    gongdeok += 1;
                }
            }
            for site in sites(c, 0., c.length).iter().filter(|s| s.kind == Kind::Repeater && c.tunnel(s.d)) {
                let on = site.mount == Mount::Wall;
                count[1][on as usize] += 1;
                if on {
                    hung.push((site.d, site.x - site.dir * site.top));
                }
            }
            println!("{} {:+}: signals {:?}, repeaters {:?} on posts and on walls", c.line.code, c.dir, count[0], count[1]);
            all += hung.len();
            // A box or a mesh on the track would be seen.
            let blind = |d: f64| put(c, &kit, [d, 0.0_f64, 1.0_f64]).iter().any(|m| intrusion(c, d, &across(c, m, d)) <= 0.0_f64);
            if hung.first().is_some_and(|h| blind(h.0)) {
                wrong.push(format!("{} {:+}: a thing on the track is not seen", c.line.code, c.dir));
            }
            for (d, wall) in hung {
                let points = corners(c, &kit, d);
                let s = js::sign(wall);
                // 벽은 배치의 좌표이므로 땅에서 잰 점을 되돌려 견준다.
                let (f, sign) = (c.frame(d), c.layout_sign(d));
                let out = points.iter().map(|p| f.flat(p[0] * sign) * sign * s).fold(f64::NEG_INFINITY, js::max);
                let deep = intrusion(c, d, &points);
                if deep > 0. || !(-0.01..0.05).contains(&(out - wall.abs())) {
                    wrong.push(format!("{} {:+} {d:.0}: wall {wall:.2}, drawn to {out:.3}, {deep:.3} in the way", c.line.code, c.dir));
                }
            }
        }
    }
    assert!(all > 0 && gongdeok > 0, "{all} on walls, {gongdeok} at Gongdeok");
    assert!(wrong.is_empty(), "{} of {all}: {wrong:#?}", wrong.len());
}
