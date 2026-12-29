//! 넓은 면의 얼룩. 같은 무늬를 되풀이하는 바닥과 벽이 멀리서 바둑판처럼 보이지 않게, 땅에 고정된
//! 넓고 옅은 밝기의 변화를 더한다. 셰이더는 `render/web/shaders/look.rs`에 있다.
//!
//! 값은 넓은 변화와 작은 변화의 길이(m), 밝기를 바꾸는 폭이다. 사진에서 잰 것이 아니라 어림이다.
//! 자동차와 사람, 표지, 유리, 여러 부품이 함께 쓰는 도장에는 넣지 않는다.
//!
//! 터널과 구조물의 콘크리트는 그을음과 물때로 더 고르지 않다. `wear`가 벽을 타고 흘러내린 자국의
//! 짙기와, 그 자리가 젖어 덜 거칠어지는 폭을 정한다. 이 값도 어림이다.
//!
//! `grime`은 타일 줄눈의 때, 천장의 물 자국과 먼지, 칠한 철의 녹이다. 역은 늘 닦으므로 사람이 다니는
//! 곳은 아주 옅게, 천장과 선로 쪽, 지상의 구조물은 조금 더 짙게 둔다. 이 값도 어림이다.

const FLOOR: [f64; 3] = [16., 7., 0.040];
const DAPPLED: [f64; 3] = [16., 7., 0.035];
const WALL: [f64; 3] = [8., 3., 0.030];
const CONCRETE: [f64; 3] = [9., 3.3, 0.11];
const POST: [f64; 3] = [5., 1.7, 0.022];
const CEILING: [f64; 3] = [9., 3.3, 0.030];

/// 재질의 갈래. 여기 없는 이름에는 `grime`을 넣지 않는다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// 벽의 타일.
    Wall,
    /// 기둥에 두른 타일.
    Post,
    /// 줄눈이 있는 바닥.
    Floor,
    /// 닳았거나 지상에 있는 바닥.
    Worn,
    /// 승강장과 대합실의 천장판.
    Ceiling,
    /// 지상역 지붕의 골판. 밑에서 보이는 면이다.
    Deck,
    /// 콘크리트 천장과 고가의 밑면.
    Concrete,
    /// 지상 구조물의 칠한 철.
    Iron,
}

fn kind(name: &str) -> Option<Kind> {
    Some(match name {
        "wall-square" | "wall-mosaic" | "wall-hex" | "wall-brick" | "wall-slim" | "wall-course" | "wall-upright" | "wall-stave" | "wall-wide" => Kind::Wall,
        "tile" | "square-tile" | "line2-brick" | "line2-upright" | "line2-glazed" | "line2-small" | "line2-square" => Kind::Wall,
        "post-tile" | "post-tile-flat" | "post-tile-pale" | "post-small" | "post-bond" | "post-brick" | "post-brick-flat" => Kind::Post,
        "paving" | "paving-soft" | "paving-matt" | "paving-plank" | "paving-slate" => Kind::Floor,
        "paving-worn" | "paving-open" | "paving-block" => Kind::Worn,
        "ceiling-panel" | "ceiling-board" | "ceiling-boss" | "ceiling-scale" | "ceiling-cushion" | "ceiling-mainline" => Kind::Ceiling,
        "roof-deck" => Kind::Deck,
        "cement" | "cement-open" | "liner" => Kind::Concrete,
        "ironwork" => Kind::Iron,
        _ => return None,
    })
}

pub fn stain(name: &str) -> [f64; 3] {
    match name {
        "paving" | "paving-worn" | "paving-soft" | "paving-matt" | "paving-open" | "paving-block" => FLOOR,
        "paving-gloss" => [16., 7., 0.026],
        "paving-grain" | "paving-fleck" | "paving-fleck-bond" | "paving-plank" | "paving-slate" => DAPPLED,
        "acoustic-slots" | "acoustic-folds" | "acoustic-ashlar" => FLOOR,
        "Street paving" => DAPPLED,
        "Sidewalk pavers" => WALL,
        "cement" | "cement-open" | "liner" | "bed" => CONCRETE,
        "column" | "cast-pier" => [5., 1.7, 0.08],
        // 지붕의 윗면. 비와 먼지가 고인다.
        "roof-open" | "roof-deck-open" => [6., 2.2, 0.06],
        _ => match kind(name) {
            Some(Kind::Wall) => WALL,
            Some(Kind::Post) => POST,
            Some(Kind::Ceiling) => CEILING,
            Some(Kind::Deck | Kind::Iron) => [6., 1.9, 0.05],
            _ => [0.; 3],
        },
    }
}

/// 흘러내린 자국의 짙기와 거칠기가 줄어드는 폭.
pub fn wear(name: &str) -> [f64; 2] {
    match name {
        "cement" | "liner" => [0.50, 0.12],
        "cement-open" => [0.30, 0.06],
        "column" | "cast-pier" => [0.36, 0.05],
        "bed" => [0., 0.12],
        _ => match kind(name) {
            Some(Kind::Wall) => [0.06, 0.],
            Some(Kind::Post) => [0.04, 0.],
            Some(Kind::Iron) => [0.14, 0.],
            _ => [0.; 2],
        },
    }
}

/// 줄눈의 때, 천장의 물 자국과 먼지, 녹의 짙기.
pub fn grime(name: &str) -> [f64; 3] {
    match kind(name) {
        Some(Kind::Wall) => [0.16, 0., 0.],
        Some(Kind::Post) => [0.12, 0., 0.],
        Some(Kind::Floor) => [0.09, 0., 0.],
        Some(Kind::Worn) => [0.16, 0., 0.],
        Some(Kind::Ceiling) => [0., 0.12, 0.],
        Some(Kind::Deck) => [0., 0.22, 0.],
        Some(Kind::Concrete) => [0., 0.22, 0.],
        Some(Kind::Iron) => [0., 0., 0.35],
        None => [0.; 3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Mat, Surfaces, mat};

    /// 표지, 글자, 화면, 유리, 광고, 스크린도어, 열차, 사람과 여럿이 함께 쓰는 도장.
    const CLEAN: [&str; 34] = [
        "paint", "base", "steel", "chrome", "rubber", "glass", "screen-glass", "dark-glass", "track-glass", "door-head", "lamp", "strip",
        "light", "ad0", "ad3", "locker", "bumps", "ribs", "door-studs", "caution-plate", "phone-plate", "hydrant-name", "no-entry",
        "exit-lamp", "gate-arm", "street-print", "Street markings", "Street signage", "rail-v3-body", "rail-v3-glass", "rail-v3-atlas",
        "Stabled trains", "riders", "riders-skin",
    ];

    #[test]
    fn only_wide_surfaces_are_stained() {
        for name in ["paving", "wall-square", "acoustic-folds", "Street paving", "Sidewalk pavers"] {
            let [wide, small, depth] = stain(name);
            assert!(wide > small && small >= 3. && (0.02..=0.04).contains(&depth), "{name}");
        }
        for name in CLEAN {
            assert_eq!(stain(name), [0.; 3], "{name}");
            assert_eq!(wear(name), [0.; 2], "{name}");
            assert_eq!(grime(name), [0.; 3], "{name}");
        }
        // 자국은 얼룩이 있는 재질에서만 셈한다.
        for name in ["cement", "cement-open", "liner", "bed", "column", "cast-pier"] {
            assert!(stain(name)[2] > 0. && wear(name)[1] > 0., "{name}");
        }
    }

    /// 사람이 다니는 곳은 옅고, 천장과 지상, 선로 쪽은 더 짙다.
    #[test]
    fn where_people_walk_is_cleaner() {
        let joint = |name: &str| grime(name)[0];
        assert!(joint("paving") > 0. && joint("paving") < joint("paving-open"));
        assert!(joint("post-tile") > 0. && joint("post-tile") <= joint("wall-square"));
        assert!(grime("ceiling-panel")[1] > 0. && grime("ceiling-panel")[1] < grime("roof-deck")[1]);
        assert!(wear("wall-brick")[0] > 0. && wear("wall-brick")[0] < 0.25 * wear("cast-pier")[0]);
        // 녹은 칠한 철에만 있다. 닦아 광을 낸 돌과 법랑 판에는 줄눈의 때도 넣지 않는다.
        assert!(grime("ironwork")[2] > 0.);
        for name in ["wall-square", "paving", "ceiling-panel", "cement", "cast-pier"] {
            assert_eq!(grime(name)[2], 0., "{name}");
        }
        for name in ["paving-gloss", "paving-grain", "wall-marble", "wall-panel", "post-marble", "post-enamel"] {
            assert_eq!(grime(name), [0.; 3], "{name}");
        }
    }

    /// 실제로 만드는 재질에서 때가 드는 것은 아래뿐이다. 빛이나 투명한 것에는 들지 않고, 셰이더가 읽도록 얼룩이 함께 있다.
    #[test]
    fn the_kit_has_grime_on_these_alone() {
        let kit = Surfaces::open();
        crate::scene::platform_finish::finish_materials(&kit);
        let mut found = 0;
        for name in kit.names() {
            let m = kit.material(mat(&name));
            assert_eq!(m.grime, grime(&name), "{name}");
            if m.grime == [0.; 3] {
                continue;
            }
            found += 1;
            assert!(m.stain[2] > 0. && !m.transparent && m.lighting == crate::material::Lighting::Standard, "{name}");
            assert!(m.grime[0] == 0. || m.map.is_some(), "{name}");
            assert_eq!(kit.vertex_material(mat(&name)).grime, m.grime, "{name}");
        }
        assert!(found >= 25, "{found}");
        // 새 재질은 있던 무늬 하나를 나눠 쓴다.
        for (own, like) in [(Mat::PIER, Mat::BASE), (Mat::IRON, Mat::PAINT)] {
            let (own, like) = (kit.material(own), kit.material(like));
            assert!(own.same_structure(&like) && own.map.is_none(), "{}", own.name);
        }
    }
}
