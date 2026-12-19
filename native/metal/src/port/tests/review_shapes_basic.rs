//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::shapes::compare_shapes;
use seoul_port::js;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::{ballast, buffer_stop, buffer_stop_model, guideway, turnout};

fn sway(d: f64) -> f64 {
    1.4 * js::sin(d * 0.013)
}
#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn bed_and_guideway() {
    compare_shapes("basic", |c, kit, a| {
        let b = Batch::new(c, kit, "");
        let z = a + 60.;
        turnout::junction(&b, a + 3., a + 131., &|_| 0., &|d| 4.15 * js::min(1., js::max(0., (d - a - 3.) / 110.)));
        guideway::tyre_guide(&b, a, z, &sway);
        guideway::linear_motor(&b, a, z, &sway);
        let site = buffer_stop::buffer_site(c).unwrap_or(buffer_stop::BufferSite { face: a + 30., dir: c.dir });
        buffer_stop_model::end_of_track(&b, site, 4.2);
        ballast::track_bed(&b, a, z, &sway, true, 1.);
        ballast::track_bed(&b, a + 0.3, z, &|d| 5. + sway(d), false, 0.54);
        for d in js::upto(a, z, 0.625) {
            ballast::line_one_sleeper(&b, d, 0., if d < a + 20. { 1.2 } else { 0. }, 0.751);
        }
        b.finish()
    });
}
