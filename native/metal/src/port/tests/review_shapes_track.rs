//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::shapes::{compare_cells, compare_shapes};
use seoul_port::js;
use seoul_port::scene::verge::{VergeLand, set_verge_land};
use seoul_port::scene::way::track_section;

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn track_sections() {
    compare_shapes("track", |c, kit, a| track_section(c, kit, a, a + 60.).model);
}
#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn track_section_edges() {
    compare_cells("edges", |c, kit, a, length| track_section(c, kit, a, a + length).model);
}
/// `land` in scripts/port/review/shapes.mjs.
#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn track_sections_on_land() {
    compare_shapes("land", |c, kit, a| {
        set_verge_land(
            c,
            VergeLand {
                roof_at: None,
                street: None,
                yard: None,
                ground: Some(Box::new(|x, z| 14. + 17. * js::sin(x * 0.004) * js::cos(z * 0.0053))),
                planting_clear: Box::new(|x, z, w| js::abs(x * 0.13 + z * 0.31) % 61. > w * 0.5),
                rail_pier_clear: Some(Box::new(|x, z, _| (js::abs(js::floor(x / 9.)) + js::abs(js::floor(z / 7.))) % 3. != 0.)),
                water: None,
                joins: None,
            },
        );
        track_section(c, kit, a, a + 60.).model
    });
}
