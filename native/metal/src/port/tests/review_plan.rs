//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::*;
use seoul_port::scene::{buffer_stop, turnout};

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn turnouts_and_buffers() {
    compare("turnout", |c, _| {
        let mut out = vec![];
        for st in &c.stations {
            for k in [-1., 1.] {
                out.extend(cells([turnout::platform_reach(c, st, k), turnout::platform_end(c, st, k), turnout::turnout_end(c, st, k)]));
            }
            out.push(turnout::platform_access(c, st).into());
        }
        let site = buffer_stop::buffer_site(c);
        out.extend(cells([
            buffer_stop::buffer_stop(c).unwrap_or(-1e9),
            site.map_or(-1e9, |s| s.face),
            site.map_or(0., |s| s.dir),
        ]));
        out
    });
}
