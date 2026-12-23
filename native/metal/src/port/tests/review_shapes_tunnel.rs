//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::shapes::compare_shapes;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::{mountain_tunnel, seoul_tunnel, way};

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn tunnel_linings() {
    compare_shapes("tunnel", |c, kit, a| {
        let b = Batch::new(c, kit, "");
        if c.line.code.starts_with('K') && c.tunnel(a + 30.) {
            seoul_tunnel::seoul_tunnel(&b, a, a + 60., way::is_tube(c, a + 30.));
        }
        mountain_tunnel::mountain_lining(&b, a, a + 60., &|d| way::gap_at(c, d));
        for d in seoul_tunnel::saetgang_cuts(c).into_iter().flatten() {
            if d >= a && d < a + 60. {
                seoul_tunnel::saetgang_portal(&b, d, 1.);
            }
        }
        if a % 360. == 0. {
            seoul_tunnel::bore_portal(&b, a + 10.);
        }
        b.finish()
    });
}
