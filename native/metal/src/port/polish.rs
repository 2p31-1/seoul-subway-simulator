//! 재질의 광택. 0이면 주변이 비치지 않고 1이면 유리나 거울이다.
//!
//! 렌더러는 이 값으로 바닥에 비친 조명, 유약 타일의 번들거림, 안전문 유리에 비친 맞은편
//! 벽을 그린다(`render/web/gloss.rs`). 값은 역 사진에서 비친 등이 얼마나 또렷한지를 보고
//! 어림했다. 거친 테라초와 벽돌은 넣지 않는다.
const TABLE: [(&str, f64); 46] = [
    // 승강장 바닥. 닦은 화강석과 인조석.
    ("paving", 0.55),
    ("paving-gloss", 0.94),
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
    ("wall-course", 0.55),
    ("wall-upright", 0.55),
    ("wall-panel", 0.42),
    ("wall-marble", 0.6),
    ("wall-folded", 0.74),
    ("wall-granite", 0.45),
    ("wall-speckle", 0.38),
    ("wall-board", 0.4),
    ("wall-clay", 0.3),
    ("ceiling-board", 0.36),
    ("post-tile", 0.45),
    ("post-tile-flat", 0.5),
    ("post-small", 0.45),
    ("post-brick", 0.45),
    ("post-marble", 0.6),
    ("post-stone", 0.45),
    ("post-reed", 0.4),
    ("post-clay", 0.3),
    ("post-enamel", 0.45),
    ("locker", 0.4),
    // 안전문 위의 법랑 판. 강남·홍대입구·사당 사진에서 천장등이 긴 띠로 비친다.
    ("door-head", 0.5),
    // 금속 천장판. 사당·홍대입구 사진에서 등 옆이 넓게 빛난다.
    ("ceiling-panel", 0.2),
    ("screen-glass", 1.),
    ("dark-glass", 1.),
    ("street-print", 0.5),
    ("ad0", 0.6),
    ("ad1", 0.6),
    ("ad2", 0.6),
];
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
        assert_eq!(polish("screen-glass"), 1.);
        assert!(TABLE.iter().all(|p| (0. ..=1.).contains(&p.1)));
    }
}
