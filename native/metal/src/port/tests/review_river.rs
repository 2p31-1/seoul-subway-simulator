//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::*;
use seoul_port::scene::{bridges, han, yongsan_tracks};

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn bridge_spans() {
    compare("bridges", |c, web| {
        let mut out = vec![];
        for d in rows(&web["at"]) {
            out.extend(cells([d, bridges::covered_cheongdam(c, d) as u8 as f64, bridges::on_truss(c, d) as u8 as f64]));
        }
        for s in bridges::spans(c).iter() {
            out.extend(cells([s.a, s.b, s.mid, s.truss as u8 as f64]));
        }
        out
    });
}
#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn han_layouts() {
    compare("han", |c, web| {
        let mut out = vec![];
        for d in rows(web) {
            out.extend(cells([d, han::on_han(c, d) as u8 as f64]));
            if let Some(h) = han::han_layout(c, d) {
                out.extend(cells([h.pair as f64, h.gap, h.y]));
                out.extend(h.positions.iter().map(|v| Cell::N(*v)));
            }
            out.extend(han::han_siding(c, d).iter().map(|v| Cell::N(*v)));
        }
        out
    });
}
#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn yongsan_alignments() {
    compare("yongsan", |c, _| {
        let Some(hub) = yongsan_tracks::yongsan_tracks(c) else { return vec![] };
        let mut out: Vec<Cell> = cells([hub.yongsan, hub.from, hub.to]).collect();
        for r in [&hub.ktx, &hub.spur, &hub.down, &hub.up, &hub.one_down, &hub.one_up] {
            for i in 0..160 {
                let p = r.point(-1950. + i as f64 * 12.3);
                out.extend(cells([p.s, p.x, p.y, p.z, p.dx, p.dz, p.yaw, p.pitch]));
            }
        }
        out
    });
}
