//! 재질의 광택. 0이면 주변이 비치지 않고 1이면 유리나 거울이다.
//!
//! 렌더러는 이 값으로 바닥에 비친 조명, 유약 타일의 번들거림, 안전문 유리에 비친 맞은편
//! 벽을 그린다(`render/web/gloss.rs`). 값은 역 사진에서 비친 등이 얼마나 또렷한지를 보고
//! 어림했다. 거친 테라초와 벽돌은 넣지 않는다.
//!
//! 벽과 기둥에서는 값이 붙인 방식도 가른다. `TILED` 안이면 장마다 조금씩 기울어 비친 등이
//! 조각나고, 밖이면 평평한 판이라 길게 이어진다. `gloss.wgsl`의 `tiled`와 같은 범위다.
const TABLE: [(&str, f64); 59] = [
    // 승강장 바닥. 닦은 화강석과 인조석.
    ("paving", 0.55),
    ("paving-gloss", 0.94),
    // 1~8호선 대합실의 닳은 돌. 30074·29412·30272 사진에서 등만 흐리게 번지고 기둥은 비치지 않는다.
    ("paving-soft", 0.46),
    // 대합실의 구운 타일과 거친 돌. 29808·30416·24863 사진에서 멀리만 뿌옇게 밝다.
    ("paving-matt", 0.15),
    // 9호선 화강석. 730·737 사진에서 천장등이 또렷한 줄로 비친다.
    ("paving-grain", 0.72),
    ("paving-fleck", 0.72),
    ("paving-fleck-bond", 0.72),
    // 한성백제 대합실의 널돌. 19277·25715 사진에서 천장등이 넓고 흐리게 비친다.
    ("paving-plank", 0.4),
    // 공항철도와 경의선 지하 대합실의 거친 점판암. 24863·26762 사진에서 등이 비치지 않고 멀리만 뿌옇다.
    ("paving-slate", 0.15),
    // 지붕이 덮은 지상 승강장. 신도림·원당 사진에서 창과 안전문의 빛이 넓게 번져 비친다.
    ("paving-open", 0.24),
    ("granite", 0.34),
    ("porcelain", 0.4),
    ("line2-terrazzo", 0.6),
    // 한양대. 천장등이 보는 쪽으로 길게 늘어나 비친다.
    ("line2-campus", 0.6),
    ("line2-slabs", 0.32),
    ("line2-lattice", 0.26),
    ("line2-herringbone", 0.2),
    // 유약 타일과 닦은 돌, 법랑 판.
    ("tile", 0.5),
    ("square-tile", 0.55),
    ("line2-brick", 0.58),
    ("line2-glazed", 0.72),
    ("line2-upright", 0.58),
    ("wall-square", 0.55),
    ("wall-mosaic", 0.5),
    ("wall-brick", 0.55),
    ("wall-slim", 0.55),
    ("wall-course", 0.55),
    ("wall-upright", 0.55),
    ("wall-stave", 0.55),
    ("wall-panel", 0.42),
    ("wall-marble", 0.76),
    ("wall-folded", 0.78),
    ("wall-granite", 0.45),
    ("wall-coarse", 0.74),
    ("wall-speckle", 0.38),
    ("wall-board", 0.4),
    ("wall-clay", 0.3),
    ("ceiling-board", 0.36),
    ("post-tile", 0.49),
    ("post-tile-flat", 0.5),
    ("post-small", 0.49),
    ("post-brick", 0.49),
    ("post-stave", 0.36),
    ("post-marble", 0.76),
    ("post-stone", 0.45),
    ("post-reed", 0.4),
    ("post-rib", 0.3),
    ("post-clay", 0.3),
    ("post-enamel", 0.45),
    ("locker", 0.4),
    // 안전문 위의 법랑 판. 강남·홍대입구·사당 사진에서 천장등이 긴 띠로 비친다.
    ("door-head", 0.46),
    // 금속 천장판. 사당·홍대입구 사진에서 등 옆이 넓게 빛난다.
    ("ceiling-panel", 0.2),
    ("screen-glass", 1.),
    ("dark-glass", 1.),
    ("track-glass", 1.),
    ("street-print", 0.46),
    ("ad0", 0.46),
    ("ad1", 0.46),
    ("ad2", 0.46),
];
#[cfg(test)]
const TILED: std::ops::Range<f64> = 0.475..0.735;
pub fn polish(name: &str) -> f64 {
    TABLE.iter().find(|p| p.0 == name).map_or(0., |p| p.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_platforms_are_duller_than_halls() {
        assert!(polish("paving-open") < polish("paving"));
        assert_eq!(polish("brick"), 0.);
        assert!(polish("paving-gloss") > polish("paving"));
        assert!(polish("paving-soft") < polish("paving") && polish("paving-matt") < polish("paving-soft"));
        assert_eq!(polish("screen-glass"), 1.);
        for name in ["tile", "wall-brick", "line2-glazed", "post-tile"] {
            assert!(TILED.contains(&polish(name)), "{name}");
        }
        for name in ["door-head", "post-enamel", "wall-panel", "wall-marble", "wall-folded", "ad0"] {
            assert!(!TILED.contains(&polish(name)), "{name}");
        }
        assert!(TABLE.iter().all(|p| (0. ..=1.).contains(&p.1)));
    }
}
