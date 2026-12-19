//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::*;

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn course_frames() {
    compare("course", |c, web| {
        let mut out = vec![];
        for d in rows(&web["at"]) {
            let (f, k) = (c.frame(d), c.coach(d));
            out.extend(cells([d, f.x, f.y, f.z, f.dx, f.dz, f.yaw, f.pitch, f.roll, k.x, k.y, k.z, k.yaw, k.pitch, k.roll]));
            out.extend(cells([c.limit(d), c.suggested(d), c.curvature(d), c.grade(d), c.tunnel(d) as u8 as f64, c.layout_sign(d)]));
            out.extend(cells(if d >= 0. && d <= c.length { [c.surface_level(d), c.chainage(d)] } else { [0., 0.] }));
        }
        for s in &c.stations {
            out.extend(cells([s.half, s.edge, s.outside as u8 as f64]));
        }
        out
    });
}
