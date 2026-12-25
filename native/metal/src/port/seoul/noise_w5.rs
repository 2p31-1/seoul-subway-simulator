//! `src/seoul/noise-w5.ts`.
use super::noise::NoiseRow;
use super::noise_w3;
use std::sync::LazyLock;

/// Window view on the river side, Yongsan to Eungbong, July 2021. Distances
/// are scaled from the running time and may be 100 m out.
/// See docs/seoul-station-survey.md.
pub static RIVERSIDE: &[NoiseRow] = &[
    ("Kc", "용산", "이촌", 0.215, 0.3, 1., "lowFence"),
    ("Kc", "용산", "이촌", 0.485, 0.59, 1., "ivyWall"),
    ("Kc", "용산", "이촌", 0.895, 0.955, 1., "mint"),
    ("Kc", "이촌", "서빙고", 0.03, 0.075, 1., "concrete"),
    ("Kc", "이촌", "서빙고", 0.08, 0.165, 1., "ivyHung"),
    ("Kc", "이촌", "서빙고", 0.165, 0.235, 1., "ivyHedge"),
    ("Kc", "서빙고", "한남", 0.395, 0.51, 1., "lowFence"),
    ("Kc", "서빙고", "한남", 0.525, 0.68, 1., "ivyBank"),
    ("Kc", "서빙고", "한남", 0.68, 0.755, 1., "ivyFence"),
    ("Kc", "서빙고", "한남", 0.775, 0.855, 1., "concrete"),
    ("Kc", "서빙고", "한남", 0.865, 0.955, 1., "lowFence"),
    ("Kc", "한남", "옥수", 0.085, 0.279, 1., "ivyFence"),
    ("Kc", "한남", "옥수", 0.285, 0.425, 1., "twinRail"),
    ("Kc", "한남", "옥수", 0.548, 0.602, 1., "whiteRail"),
    ("Kc", "한남", "옥수", 0.79, 0.86, 1., "bars"),
    ("Kc", "옥수", "응봉", 0.03, 0.25, 1., "bars"),
    ("Kc", "옥수", "응봉", 0.28, 0.43, 1., "lowFence"),
];

/// Yangwon from the houses west of it, with the hill of the Mangu tunnel
/// behind it (Commons: Jungang_Line_Yangwon_Station_1 and _2): leaning
/// tan boards towards the road, green boards farther out, and creeper over the
/// screen on the other side. How far they run from the station is an estimate.
pub static APPROACH: &[NoiseRow] = &[
    ("Kc", "망우", "양원", 0.72, 0.79, -1., "pale"),
    ("Kc", "망우", "양원", 0.79, 0.95, -1., "tan"),
    ("Kc", "망우", "양원", 0.72, 0.95, 1., "ivy"),
];

/// Gyeongchun trains use the tracks of this line from 600 m past Cheongnyangni
/// to 450 m past Jungnang, so the walls read from their cab view stand here as
/// well. The two lines then part. The southern wall stays beside this one,
/// and the coloured boards in the north are beyond the other tracks.
pub static SHARED: LazyLock<Vec<NoiseRow>> = LazyLock::new(|| {
    let both = noise_w3::ROWS.iter().filter(|r| matches!((r.1, r.2), ("청량리", "회기") | ("회기", "중랑")));
    let mut rows: Vec<NoiseRow> = both.map(|r| ("Kc", r.1, r.2, r.3, r.4, r.5, r.6)).collect();
    rows.extend([
        ("Kc", "중랑", "상봉", 0.113, 0.379, -1., "ribBeige"),
        ("Kc", "중랑", "상봉", 0.113, 0.69, 1., "ribWall"),
        ("Kc", "중랑", "상봉", 0.407, 0.59, -1., "mosaic"),
    ]);
    rows
});

/// Stations of the Gyeongui-Jungang Line whose photographs show a screen on
/// the side of the station house: Wollong 25042, Obin 37944, Jipyeong 37910.
/// The screens at Sinchon are on the map (OSM ways 836894694 and 836894695).
/// How far those of the photographs run is an estimate, and so is the finish
/// of the mapped ones.
pub static STATIONS: &[NoiseRow] = &[
    ("Kc", "파주", "월롱", 0.9, 1., 1., "mintSlots"),
    ("Kc", "월롱", "금촌", 0., 0.07, 1., "mintSlots"),
    ("Kc", "아신", "오빈", 0.87, 1., 1., "mintPanes"),
    ("Kc", "오빈", "양평", 0., 0.16, 1., "mintPanes"),
    ("Kc", "용문", "지평", 0.9, 1., -1., "greenHead"),
    ("KcS", "신촌", "서울역", 0.732, 0.797, 1., "grey"),
    ("KcS", "신촌", "서울역", 0.734, 0.801, -1., "grey"),
];

/// The line runs on ballast at ground level here. Grass and scrub begin at
/// the shoulder without a cable trough or a railing.
pub fn scrub_leg(from: &str, to: &str) -> bool {
    matches!((from, to), ("용산", "이촌") | ("이촌", "서빙고") | ("서빙고", "한남") | ("한남", "옥수") | ("옥수", "응봉"))
}

/// Low banded panels on the Ansan viaduct, from the ground beside it.
/// Commons: Jungang_Station_02, Gojan_Station_13, Gojan_Station_15 and
/// Gojan_Station_16. The photographs show the approaches of both stations on
/// both sides. How far the panels run between them is an estimate.
/// The Suin–Bundang Line uses the same tracks.
pub static VIADUCT: &[NoiseRow] = &[
    ("K4", "한대앞", "중앙", 0.62, 1., 0., "ansanBands"),
    ("K4", "중앙", "고잔", 0., 1., 0., "ansanBands"),
    ("K4", "고잔", "초지", 0., 0.45, 0., "ansanBands"),
    ("Kd", "한대앞", "중앙", 0.62, 1., 0., "ansanBands"),
    ("Kd", "중앙", "고잔", 0., 1., 0., "ansanBands"),
    ("Kd", "고잔", "초지", 0., 0.45, 0., "ansanBands"),
];
