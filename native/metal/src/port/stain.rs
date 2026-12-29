//! 넓은 면의 얼룩. 같은 무늬를 되풀이하는 바닥과 벽이 멀리서 바둑판처럼 보이지 않게, 땅에 고정된
//! 넓고 옅은 밝기의 변화를 더한다. 셰이더는 `render/web/shaders/look.rs`에 있다.
//!
//! 값은 넓은 변화와 작은 변화의 길이(m), 밝기를 바꾸는 폭이다. 사진에서 잰 것이 아니라 어림이다.
//! 자동차와 사람, 표지, 유리, 여러 부품이 함께 쓰는 도장에는 넣지 않는다.
//!
//! 터널과 구조물의 콘크리트는 그을음과 물때로 더 고르지 않다. `wear`가 벽을 타고 흘러내린 자국의
//! 짙기와, 그 자리가 젖어 덜 거칠어지는 폭을 정한다. 이 값도 어림이다.

const FLOOR: [f64; 3] = [16., 7., 0.040];
const DAPPLED: [f64; 3] = [16., 7., 0.035];
const WALL: [f64; 3] = [8., 3., 0.030];
const CONCRETE: [f64; 3] = [9., 3.3, 0.11];

pub fn stain(name: &str) -> [f64; 3] {
    match name {
        "paving" | "paving-worn" | "paving-soft" | "paving-matt" | "paving-open" | "paving-block" => FLOOR,
        "paving-gloss" => [16., 7., 0.026],
        "paving-grain" | "paving-fleck" | "paving-fleck-bond" | "paving-plank" | "paving-slate" => DAPPLED,
        "wall-square" | "wall-mosaic" | "wall-hex" | "wall-brick" | "wall-slim" | "wall-course" | "wall-upright" | "wall-stave" | "wall-wide" => WALL,
        "acoustic-slots" | "acoustic-folds" | "acoustic-ashlar" => FLOOR,
        "Street paving" => DAPPLED,
        "Sidewalk pavers" => WALL,
        "cement" | "cement-open" | "liner" | "bed" => CONCRETE,
        "column" => [5., 1.7, 0.08],
        _ => [0.; 3],
    }
}

/// 흘러내린 자국의 짙기와 거칠기가 줄어드는 폭.
pub fn wear(name: &str) -> [f64; 2] {
    match name {
        "cement" | "liner" => [0.30, 0.22],
        "cement-open" => [0.20, 0.10],
        "column" => [0.24, 0.16],
        "bed" => [0., 0.20],
        _ => [0.; 2],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_wide_surfaces_are_stained() {
        for name in ["paving", "wall-square", "acoustic-folds", "Street paving", "Sidewalk pavers"] {
            let [wide, small, depth] = stain(name);
            assert!(wide > small && small >= 3. && (0.02..=0.04).contains(&depth), "{name}");
        }
        for name in ["paint", "base", "steel", "screen-glass", "Street markings", "Street signage", "bumps", "rail-v3-body"] {
            assert_eq!(stain(name), [0.; 3], "{name}");
            assert_eq!(wear(name), [0.; 2], "{name}");
        }
        // 자국은 얼룩이 있는 재질에서만 셈한다.
        for name in ["cement", "cement-open", "liner", "bed", "column"] {
            assert!(stain(name)[2] > 0. && wear(name)[1] > 0., "{name}");
        }
    }
}
