//! 거리에 심는 나무의 수종. 모형은 `native/flora`가 구운 것이다(`scene/flora.rs`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    /// 은행나무.
    Ginkgo,
    /// 양버즘나무.
    Plane,
    /// 왕벚나무.
    Cherry,
    /// 느티나무.
    Zelkova,
    /// 소나무.
    Pine,
    /// 이팝나무.
    Fringe,
    /// 단풍나무.
    Maple,
    /// 수양버들.
    Willow,
    /// 메타세쿼이아.
    Redwood,
}
impl Species {
    pub const ALL: [Self; 9] = [Self::Ginkgo, Self::Plane, Self::Cherry, Self::Zelkova, Self::Pine, Self::Fringe, Self::Maple, Self::Willow, Self::Redwood];
}
