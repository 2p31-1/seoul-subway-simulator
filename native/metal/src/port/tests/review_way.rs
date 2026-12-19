//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::*;
use seoul_port::scene::{rail_ground, verge, way};

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn track_spacing() {
    compare("way", |c, web| {
        let mut out = vec![];
        for d in rows(web) {
            let tube = way::is_tube(c, d) as u8 as f64;
            out.extend(cells([d, way::gap_at(c, d), way::siding_at(c, d), way::outer_axis(c, d, -1.), way::outer_axis(c, d, 1.), tube]));
        }
        out
    });
}
#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn bridge_decks() {
    compare("decks", |c, _| rail_ground::rail_decks(c).iter().flat_map(|p| cells([p.a, p.z, p.span.unwrap_or(-1.)])).collect());
}
#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn noise_barriers() {
    compare("noise", |c, _| {
        let runs = verge::route_barriers(c);
        runs.iter().flat_map(|r| [r.first.into(), r.last.into(), r.side.into(), r.style.into()]).collect()
    });
}
