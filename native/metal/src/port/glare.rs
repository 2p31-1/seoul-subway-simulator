//! 스스로 빛나는 재질을 HDR 화면에서 흰색 위로 얼마나 올리는지. 1이면 화면이 낼 수 있는 끝까지 간다.
//!
//! 밝기만 보고는 가를 수 없다. 전조등이 비춘 흰 판과 천장등 밑의 흰 벽이 낮의 신호등보다 밝다.
//! 조명을 받지 않는 재질만 이 값을 쓴다. 열차와 자동차의 등은 셰이더가 스스로 내는 빛에서 셈한다
//! (`render/web/shaders/look.rs`). HDR을 끄면 아무 데도 쓰이지 않는다. 값은 모두 추정이다.
const TABLE: [(&str, f64); 12] = [
    // 철도 신호기와 도로 신호등, 긴급차의 경광등.
    ("kr-way-lens", 1.),
    ("Road signals", 1.),
    ("Pedestrian signals", 0.6),
    ("emergency-beacon", 1.),
    ("Vehicle brake lamps", 0.6),
    ("red", 0.6),
    // 굴의 벽등과 가로등.
    ("tunnel-lamp", 0.4),
    ("Street LEDs", 0.4),
    // 역의 등은 넓게 보이므로 눈부시지 않게 조금만 올린다.
    ("lamp", 0.25),
    ("canopy-lamp", 0.25),
    ("strip", 0.12),
    ("Stairwell lamps", 0.12),
];
/// 승강장 전광판. 바탕이 어두워 글자와 그림만 밝아진다.
const BOARD: f64 = 0.25;

pub fn glare(name: &str) -> f64 {
    if name.ends_with("_led") || name.ends_with("_led-back") {
        return BOARD;
    }
    TABLE.iter().find(|p| p.0 == name).map_or(0., |p| p.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::materials::LightMode;
    use crate::{
        material::{Mat, Material, Surfaces},
        scene::street_finish::{LED, street_lighting, street_materials},
    };

    #[test]
    fn only_lamps_and_displays_go_beyond_white() {
        for name in ["light", "dim", "paint", "base", "ad0", "screen-glass", "exit-lamp", "209_9_name", "209_9_header", "arex-skylight"] {
            assert_eq!(glare(name), 0., "{name}");
        }
        for name in ["209_9_led", "209_9_lane_led", "209_9_led-back"] {
            assert_eq!(glare(name), BOARD, "{name}");
        }
        assert!(glare("kr-way-lens") > glare("tunnel-lamp") && glare("tunnel-lamp") > glare("strip"));
        assert!(TABLE.iter().all(|p| (0. ..=1.).contains(&p.1)));
    }

    /// 재질을 등록하거나 값을 바꾸거나 정점 색을 쓰는 사본을 만들어도 남는다.
    #[test]
    fn materials_carry_their_glare() {
        let kit = Surfaces::open();
        for (key, name) in [(Mat::LAMP, "lamp"), (Mat::STRIP, "strip"), (Mat::RED, "red")] {
            assert_eq!(kit.material(key).glare, glare(name));
            assert_eq!(kit.vertex_material(key).glare, glare(name));
        }
        assert_eq!(kit.material(Mat::LIGHT).glare, 0.);
        // 다른 이름으로 베낀 등은 제 이름의 값을 받는다.
        let copy = kit.set("copied lamp", Material { ..(*kit.material(Mat::LAMP)).clone() });
        assert_eq!(kit.material(copy).glare, 0.);
        street_materials(&kit);
        street_lighting(&kit, LightMode::Night, 0.);
        assert_eq!(kit.material(LED).glare, glare("Street LEDs"));
    }
}
