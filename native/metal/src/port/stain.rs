//! 넓은 면의 얼룩. 같은 무늬를 되풀이하는 바닥과 벽이 멀리서 바둑판처럼 보이지 않게, 땅에 고정된
//! 넓고 옅은 밝기의 변화를 더한다. 셰이더는 `render/web/shaders/look.rs`에 있다.
//!
//! 값은 넓은 변화와 작은 변화의 길이(m), 밝기를 바꾸는 폭이다. 사진에서 잰 것이 아니라 어림이다.
//! 자동차와 사람, 표지, 유리, 여러 부품이 함께 쓰는 도장과 콘크리트에는 넣지 않는다.

const FLOOR: [f64; 3] = [16., 7., 0.040];
const DAPPLED: [f64; 3] = [16., 7., 0.035];
const WALL: [f64; 3] = [8., 3., 0.030];

pub fn stain(name: &str) -> [f64; 3] {
    match name {
        "paving" | "paving-worn" | "paving-soft" | "paving-matt" | "paving-open" | "paving-block" => FLOOR,
        "paving-gloss" => [16., 7., 0.026],
        "paving-grain" | "paving-fleck" | "paving-fleck-bond" | "paving-plank" | "paving-slate" => DAPPLED,
        "wall-square" | "wall-mosaic" | "wall-hex" | "wall-brick" | "wall-slim" | "wall-course" | "wall-upright" | "wall-stave" | "wall-wide" => WALL,
        "acoustic-slots" | "acoustic-folds" | "acoustic-ashlar" => FLOOR,
        "Street paving" => DAPPLED,
        "Sidewalk pavers" => WALL,
        _ => [0.; 3],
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
        for name in ["paint", "base", "steel", "cement", "screen-glass", "Street markings", "Street signage", "bumps", "rail-v3-body"] {
            assert_eq!(stain(name), [0.; 3], "{name}");
        }
    }
}
