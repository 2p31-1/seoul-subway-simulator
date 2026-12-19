//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::*;
use seoul_port::scene::{mountain_tunnel, seoul_tunnel};

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn tunnel_sections() {
    compare("tunnel", |c, web| {
        let mut out = vec![];
        for d in rows(&web["at"]) {
            let flag = |v: bool| v as u8 as f64;
            out.extend(cells([
                d,
                flag(seoul_tunnel::line_nine_shield(c, d)),
                flag(seoul_tunnel::line_nine_arch(c, d)),
                seoul_tunnel::bore_spacing(c, d, 4.1),
                flag(mountain_tunnel::mountain_section(c, d)),
            ]));
        }
        for p in seoul_tunnel::early_bores(c).iter() {
            out.extend(cells([p.a, p.z, p.from, p.to, p.partition as u8 as f64]));
        }
        out.extend(seoul_tunnel::saetgang_cuts(c).into_iter().flatten().map(Cell::N));
        out
    });
}
