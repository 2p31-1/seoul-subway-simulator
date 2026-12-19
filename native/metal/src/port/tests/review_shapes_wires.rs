//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::shapes::compare_shapes;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::{catenary, rigid_ocs};

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn contact_lines() {
    compare_shapes("wires", |c, kit, a| {
        let b = Batch::new(c, kit, "");
        let z = a + 60.;
        catenary::aerial(&b, a, z, &|_| 0.);
        catenary::aerial(&b, a + 1.7, z, &|_| 4.15);
        catenary::supports(a, z, |d, _| catenary::support(&b, d, &[0., 4.15], -2.4, 6.55));
        rigid_ocs::rigid_ocs(&b, a, z, &|_| 0., 5.86);
        rigid_ocs::rigid_ocs(&b, a, z, &|_| 4.15, 5.86);
        rigid_ocs::tunnel_ocs(&b, a, z, &|_| 0., 5.86, &|_, _| 5.86);
        b.finish()
    });
}
