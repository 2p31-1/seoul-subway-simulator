//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::shapes::{compare_cells, compare_shapes};
use seoul_port::scene::way::track_section;

#[test]
fn track_sections() {
    compare_shapes("track", |c, kit, a| track_section(c, kit, a, a + 60.).model);
}
#[test]
fn track_section_edges() {
    compare_cells("edges", |c, kit, a, length| track_section(c, kit, a, a + length).model);
}
