//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::*;
use seoul_port::scene::{catenary, catenary_types, rigid_ocs};

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn overhead_wires() {
    compare("catenary", |c, web| {
        let mut out: Vec<Cell> = vec![];
        for d in rows(web) {
            out.extend([d.into(), catenary_types::support_type(c, d).name().into(), rigid_ocs::rigid_section(c, d).into()]);
            for axis in [0., 4.1] {
                let v = catenary::overhead(c, d, axis);
                out.extend(cells([v.x, v.y, v.top, v.feed, v.height, v.return_x, v.return_y, v.paired as u8 as f64]));
            }
        }
        out
    });
}
