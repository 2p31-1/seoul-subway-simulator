//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::shapes::compare_shapes;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::yongsan_flyover::yongsan_flyover;

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn yongsan_flyovers() {
    compare_shapes("flyover", |c, kit, a| {
        let b = Batch::new(c, kit, "");
        yongsan_flyover(&b, a, a + 60.);
        b.finish()
    });
}
