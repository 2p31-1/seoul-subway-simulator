//! 움직임 흐림에서 흐리지 않고 붙잡아 두는 재질. 달리며 읽어야 하는 신호기, 선로 옆의 표지, 역의 표지와 전광판이다.
//!
//! 값은 표시를 그릴 때 물체를 제자리에서 키우는 배율이고, 0이면 흐린다. 신호기의 몸통은 다른 소품과 재질을 함께 써
//! 이름으로 가를 수 없으므로 렌즈를 키워 그린 원이 등갓과 배경판을 덮게 한다. 배율은 어림이다.
//! 음수([`PAIRED`])는 프레임 보간과 함께 켰을 때만 붙잡는다. 흐림을 끄면 아무 데도 쓰이지 않는다.
const LAMPS: [(&str, f64); 3] = [
    // 유리의 반지름은 4~10 cm이고 배경판의 절반 너비는 23 cm다(`rail_signals/models/layout.rs`).
    ("kr-way-lens", 4.),
    ("Road signals", 2.2),
    // 작은 발광점이 촘촘히 놓인다.
    ("Pedestrian signals", 2.),
];
/// 선로 옆의 표지, 노선마다 다른 표지, 신호기의 이름판, 정지 위치 표지.
const BOARDS: [&str; 4] = ["kr-way-", "kr-line-", "kr-rail-", "kr-stop-"];
/// 프레임 보간과 함께 켰을 때만 붙잡는 글자. 흐림만 켠 그림은 바꾸지 않는다.
pub const PAIRED: f64 = -1.;
/// 간선열차의 행선기와 번호, 승강장의 정지 위치와 타는 곳 표지. 모두 그림이 있는 면만 따로 그린다.
const PRINTS: [&str; 12] = [
    "express print", "sancheon print", "srt print", "eum labels", "cheongryong labels", "itx labels", "368 print", "maeum numbers", "mugunghwa labels",
    "express guide screen", "props-stop-", "props-boarding-",
];

pub fn steady(name: &str) -> f64 {
    if let Some(lamp) = LAMPS.iter().find(|l| l.0 == name) {
        return lamp.1;
    }
    // 열차의 행선기와 객실 표시기.
    let screen = name.starts_with("Rolling stock ") && name.ends_with(" / screen");
    if screen || BOARDS.iter().any(|b| name.starts_with(b)) {
        return 1.;
    }
    if PRINTS.iter().any(|p| name.starts_with(p)) { PAIRED } else { 0. }
}

/// 칠한 글자판(`scene/painted.rs`). 이름으로 이미 붙잡는 것이 아니면 보간과 함께일 때만 붙잡는다.
pub fn painted(name: &str) -> f64 {
    let known = steady(name);
    if known == 0. { PAIRED } else { known }
}

/// `Surfaces::sign`으로 만든 그림판. 역명판, 안내판, 전광판처럼 글자가 있다. 광고는 벽과 함께 흐린다.
pub fn sign(name: &str) -> f64 {
    let lamp = steady(name);
    if lamp > 0. { lamp } else { f64::from(u8::from(!name.contains("poster"))) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Mat, Material, Surfaces};

    #[test]
    fn signals_and_boards_stay_sharp() {
        for name in ["kr-way-lens", "Road signals", "Pedestrian signals"] {
            assert!(steady(name) > 1., "{name}");
        }
        for name in ["kr-way-speed-65", "kr-line-limit-80", "kr-rail-Disc-dark-3", "kr-stop-number-10", "Rolling stock K2 / screen"] {
            assert_eq!(steady(name), 1., "{name}");
        }
        for name in ["base", "tile", "lamp", "tunnel-lamp", "ad0", "Rolling stock K2 / body", "Street LEDs", "props-matte"] {
            assert_eq!(steady(name), 0., "{name}");
        }
    }
    #[test]
    fn displays_and_names_of_a_station_are_signs() {
        for name in ["209_9_led", "209_9_lane_led", "209_9_name", "209_9_header", "platform-monitor-3-None"] {
            assert_eq!(sign(name), 1., "{name}");
        }
        assert_eq!(sign("209_9_poster0"), 0.);
    }
    /// 보간 없이 흐림만 켰을 때 붙잡는 것(양수)은 늘지 않는다.
    #[test]
    fn letters_wait_for_a_made_picture() {
        for name in ["express print dark", "srt print", "eum labels", "368 print", "maeum numbers", "props-stop-Wall-10"] {
            assert_eq!(steady(name), PAIRED, "{name}");
        }
        assert_eq!([painted("km-board"), painted("kr-stop-number-10")], [PAIRED, 1.]);
        // 불이 드는 판은 이름이 겹쳐도 전처럼 늘 붙잡는다.
        assert_eq!(sign("props-boarding-Display-10"), 1.);
    }
    /// 재질을 등록하거나 정점 색을 쓰는 사본을 만들어도 남는다.
    #[test]
    fn materials_carry_it() {
        let kit = Surfaces::open();
        let lens = kit.set("kr-way-lens", Material::basic());
        assert_eq!([kit.material(lens).steady, kit.vertex_material(lens).steady], [4.; 2]);
        assert_eq!(kit.material(Mat::LIGHT).steady, 0.);
    }
}
