//! `src/scene/verge.ts`.
use super::acoustic_wall::{Look, Reach, acoustic_wall, end_post, look_of, sheets_of, whole_bays};
use super::yard_joins::Join;
use super::concrete_weathering::weather_absorber;
use super::cut_ends::cut_ends;
use super::cut_sides::land_rise;
use super::geometry::{Batch, P, P3, ProfilePoint, Random, Sweep, random, tint};
use super::ground_walls::{self, LAND, ONE_WALL};
use super::hapjeong_hood::hapjeong_hood;
use super::open_concrete::cement;
use super::off_tracks::{ROOM, on_siding};
use super::other_lines::pair_beyond;
use super::gyeongui::{gyeongui_bank, gyeongui_margin, outer_rail};
use super::gyeongwon_yard::gyeongwon_extra;
use super::props::placing::{POSTS, THIN, grass_in_cases, off_bush, thinned, two_forms};
use super::rail_ground::{AIR, clear_of_stairs, rail_decks, shoulder_level};
use super::seoul_facades::tree;
use super::stations::bank_scrub::cut_at;
use super::stations::neighbour::{BESIDE_ROAD, bush_beside, neighbour_roads, on_neighbour, wall_parts};
use super::turnout::Axis;
use super::wall_wear::{Bays, PLINTH, dirt, laid};
use super::way::{gap_at, outer_axis};
use crate::canvas::{canvas_map, hex};
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::model::{Draw, Model, Range, Shape};
use crate::seoul::noise_w5::scrub_leg;
use crate::seoul::seongsu::yard_cell;
use crate::seoul::noise::{ABSORBER, ACRYLIC, CREEPER, DANGSAN_LENGTH, Face, NoiseRun, Run, SECTIONS, SMOKE, Section, centre, dangsan, noise_runs};
use crate::texture::{Filter, Format, Texture};
use std::sync::{Arc, LazyLock, RwLock};

const BLADE: Mat = mat("blade");
/// The foliage of seoul-facades.ts, there once its picture is loaded.
pub(super) const FOLIAGE: Mat = mat("Seoul foliage");

// Track batches can be built before the closest road tile is visible.
/// The parts of `SeoulLand` the track asks, as far as they are known.
pub struct VergeLand {
    pub planting_clear: Box<dyn Fn(f64, f64, f64) -> bool + Send + Sync>,
    pub ground: Option<Box<dyn Fn(f64, f64) -> f64 + Send + Sync>>,
    pub rail_pier_clear: Option<Box<dyn Fn(f64, f64, f64) -> bool + Send + Sync>>,
    /// `under(x, z, level)`. 이 땅의 열차가 달리는 선로가 `level`에 놓인 상판의 밑에서 기둥 자리를 지나는가.
    pub under: Option<Box<dyn Fn(f64, f64, f64) -> bool + Send + Sync>>,
    pub water: Option<Box<dyn Fn(f64, f64) -> bool + Send + Sync>>,
    /// Top of the building over a point, -∞ in the open.
    pub roof_at: Option<Box<dyn Fn(f64, f64) -> f64 + Send + Sync>>,
    /// Whether a street runs over a point.
    pub street: Option<Box<dyn Fn(f64, f64) -> bool + Send + Sync>>,
    /// Whether a mapped side track passes over a point.
    pub yard: Option<Box<dyn Fn(f64, f64) -> bool + Send + Sync>>,
    /// `joins(i, j, near)`. 거리는 묻는 선형의 것이다. 같은 땅을 줄기와 옆 노선이 함께 쓴다.
    pub joins: Option<Box<dyn Fn(&Course, i32, i32, f64) -> Vec<Join> + Send + Sync>>,
    /// 둘레(x, z, 반지름)의 지하차도와 그리로 내려가는 길.
    pub bores: Option<Box<dyn Fn(f64, f64, f64) -> Vec<super::underpass::Bore> + Send + Sync>>,
}
#[derive(Default)]
struct Slot(RwLock<Option<Arc<VergeLand>>>);
/// `vergeLand.get(c)`.
pub fn verge_land(c: &Course) -> Option<Arc<VergeLand>> {
    c.memo.get(Slot::default).0.read().unwrap().clone()
}
/// `vergeLand.set(c, land)`.
pub fn set_verge_land(c: &Course, land: VergeLand) {
    *c.memo.get(Slot::default).0.write().unwrap() = Some(Arc::new(land));
}
/// 같은 장면의 땅인가. 줄기의 선형은 장면이 바뀌어도 그대로이므로, 땅을 보고 셈한 기억은 그 땅을 함께 들고 이것으로 견준다.
pub(crate) fn same_land(a: &Option<Arc<VergeLand>>, b: &Option<Arc<VergeLand>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}
/// 이음만 아는 땅.
#[cfg(test)]
pub(crate) fn land_of_joins(joins: impl Fn(&Course, i32, i32, f64) -> Vec<Join> + Send + Sync + 'static) -> VergeLand {
    VergeLand {
        planting_clear: Box::new(|_, _, _| true),
        ground: None,
        rail_pier_clear: None,
        under: None,
        water: None,
        roof_at: None,
        street: None,
        yard: None,
        joins: Some(Box::new(joins)),
        bores: None,
    }
}

// Distances are estimated fractions of each station interval. Side is relative to a
// train in the order of the two names, never to the driver's choice of local/express
// or direction. 줄 위의 다섯 자리까지의 수는 받아 둔 사진의 번호다.
#[rustfmt::skip]
pub(crate) fn walls(from: &str, to: &str) -> &'static [Run] {
    match (from, to) {
        // 승강장 옆에 벽이 있는 것은 사진(4818)으로 확인, 꼴과 끝은 추정.
        ("인천", "동인천") => &[(0.66, 0.96, -1., "grey")],
        // 승강장 옆에 벽이 있는 것은 사진(24542, 25512, 18747)으로 확인, 꼴과 끝은 추정.
        ("동인천", "도원") => &[(0.2, 0.98, -1., "grey")],
        // Grey sheets over a concrete slope (25512, 18747). How far they go is an estimate.
        // 0.3부터는 추정, 확인하지 못함.
        ("도원", "제물포") if !WEB_LOOK => &[(0., 0.3, -1., "slopeSheets"), (0.3, 0.88, -1., "sand")],
        ("도원", "제물포") => &[(0., 0.88, -1., "sand")],
        // 승강장 옆에 벽이 있는 것은 사진(2043, 30857)으로 확인, 꼴과 끝은 추정.
        ("제물포", "도화") => &[(0.08, 0.87, -1., "sand")],
        // Slotted beige boards with a bent head beside the platform (30857, 4314). The rest is an estimate.
        ("도화", "주안") if !WEB_LOOK => &[(0., 0.1, -1., "beigeHead"), (0.1, 0.84, -1., "grey")],
        ("도화", "주안") => &[(0., 0.84, -1., "grey")],
        // 북쪽: 승강장 옆에 벽이 있는 것은 사진(4820)으로 확인, 꼴과 끝은 추정. 남쪽: 추정, 확인하지 못함.
        ("주안", "간석") => &[(0.26, 0.93, -1., "grey"), (0.36, 0.83, 1., "sand")],
        // 북쪽: 승강장 옆에 벽이 있는 것은 사진(4820)으로 확인, 꼴과 끝은 추정. 남쪽: 추정, 확인하지 못함.
        ("간석", "동암") => &[(0.04, 0.74, -1., "sand"), (0.14, 0.93, 1., "grey")],
        // 추정, 확인하지 못함.
        ("동암", "백운") => &[(0., 0.86, -1., "grey"), (0.34, 0.75, 1., "glass")],
        // 추정, 확인하지 못함.
        ("백운", "부평") => &[(0.1, 0.46, 1., "grey")],
        // Photo 45581 from the platform end towards Bupyeong: brown folds below the towers on
        // the right, a pale wall with milky panes on the left, both with a green head. How far
        // they go is an estimate.
        ("부평", "부개") if !WEB_LOOK => &[(0.71, 0.97, -1., "brownHead"), (0.71, 0.97, 1., "paleHead")],
        ("부평", "부개") => &[(0.71, 0.97, -1., "mint")],
        // Tall ribbed boards on the south from the platform end (45582). Their far end is an estimate.
        // 북쪽: 송내 쪽에 벽이 있는 것은 사진(45582, 7088)으로 확인, 꼴과 끝은 추정.
        ("부개", "송내") if !WEB_LOOK => &[(0.05, 0.86, -1., "grey"), (0.1, 0.4, 1., "brownRibs")],
        ("부개", "송내") => &[(0.05, 0.86, -1., "grey")],
        // 추정, 확인하지 못함.
        ("송내", "중동") => &[(0.05, 0.83, -1., "grey"), (0.37, 0.85, 1., "glass")],
        // 추정, 확인하지 못함.
        ("중동", "부천") => &[(0.1, 0.74, -1., "grey"), (0.22, 0.82, 1., "grey")],
        // 승강장 옆에 벽이 있는 것은 사진(27223, 31187)으로 확인, 꼴과 끝은 추정.
        ("부천", "소사") => &[(0.05, 0.97, 0., "grey")],
        // 북쪽: 승강장 옆에 벽이 있는 것은 사진(31187)으로 확인, 꼴과 끝은 추정. 남쪽: 추정, 확인하지 못함.
        ("소사", "역곡") => &[(0., 0.56, -1., "sand"), (0.31, 0.85, 1., "grey")],
        // Slotted sheets on stones before the platforms (25650). Where they begin is an estimate.
        // 0.75까지의 북쪽: 승강장 옆에 벽이 있는 것은 사진(4827)으로 확인, 꼴과 끝은 추정. 남쪽: 승강장 옆에 벽이 있는 것은 사진(63)으로 확인, 꼴과 끝은 추정.
        ("역곡", "온수") if !WEB_LOOK => &[(0.08, 0.75, -1., "sand"), (0.75, 0.93, -1., "stoneSlots"), (0.52, 0.9, 1., "grey")],
        ("역곡", "온수") => &[(0.08, 0.93, -1., "sand"), (0.52, 0.9, 1., "grey")],
        // Low dark boards by the street on the north, closed grey ones on the south (19583, 1102, 1296). The north past .35 and all ends are estimates.
        ("온수", "오류동") if !WEB_LOOK => &[(0., 0.07, -1., "sand"), (0.07, 0.35, -1., "lowSlate"), (0.35, 0.65, -1., "sand"), (0.06, 0.54, 1., "greyRibs")],
        ("온수", "오류동") => &[(0., 0.65, -1., "sand"), (0.13, 0.54, 1., "glass")],
        // A tall white wall on the north from the end of the park over the tracks (1085, 1067). Its ends are estimates.
        // 오류동 구내(0.416까지)의 바깥에 서는 부분은 far_walls.rs에 있다. 여기의 흰 벽은 그 너머이고 사진에서 확인하지 못함.
        // 남쪽: 구내의 옆은 사진(1085)에서 낮은 담과 주차장, 도로이고 회색 벽은 보이지 않는다. 그 너머는 추정, 확인하지 못함.
        ("오류동", "개봉") if !WEB_LOOK => &[(0.42, 0.72, 1., "grey"), (0.42, 0.8, -1., "tallWhite")],
        ("오류동", "개봉") => &[(0.14, 0.72, 1., "grey"), (0.54, 0.94, -1., "grey")],
        // Tall slotted beige boards beside the platform (4829). The rest is an estimate.
        // 구일의 고가(`guil_track`, 구일에서 855 m까지)에는 난간만 있으므로 그 앞에서 멈춘다. 고가 위의 벽은
        // 받아 둔 사진에서 확인하지 못함.
        ("개봉", "구일") if !WEB_LOOK => &[(0., 0.1, -1., "beigeHead"), (0.1, 0.15, -1., "grey")],
        ("개봉", "구일") => &[(0., 0.36, -1., "grey")],
        // 동쪽에 벽이 있는 것은 항공 사진(1258)으로 확인, 꼴과 끝, 서쪽은 추정.
        ("회기", "외대앞") => &[(0.52, 0.86, 0., "charcoal")],
        // 한쪽에 벽이 있는 것은 항공 사진(20576)으로 확인, 쪽과 꼴, 끝은 추정.
        ("외대앞", "신이문") => &[(0.16, 0.52, 1., "charcoal")],
        // Bright green folds on both sides from the platforms on (19605, 21300). The far end is an estimate.
        ("도봉", "도봉산") if !WEB_LOOK => &[(0.09, 0.5, 0., "limeSlats")],
        ("도봉", "도봉산") => &[(0.12, 0.5, -1., "mint")],
        // Seen south of Ganeung (26459). Where it begins is an estimate.
        ("의정부", "가능") => &[(0.4, 0.88, 1., "greenBand")],
        // Only on the west, from the platforms on (2521). The far end is an estimate.
        ("지행", "동두천중앙") if !WEB_LOOK => &[(0.11, 0.84, -1., "greenBand")],
        ("지행", "동두천중앙") => &[(0.16, 0.84, 0., "greenBand")],
        // Closed boards, grey but for the end at Wolgye, seen from the street (HHntXXnrROc 399 to 651 s).
        ("광운대", "월계") if !WEB_LOOK => &[(0.44, 0.98, -1., "grey")],
        ("광운대", "월계") => &[(0.44, 0.98, -1., "mint")],
        // 추정, 확인하지 못함.
        ("월계", "녹천") => &[(0.12, 0.82, -1., "mint")],
        // 추정, 확인하지 못함.
        ("녹천", "창동") => &[(0.12, 0.74, -1., "grey")],
        // The siding of Changdong runs in before this one starts.
        // A pale grey wall for about the first 250 m from Changdong (20598), the rest is an estimate.
        ("창동", "방학") if !WEB_LOOK => &[(0.088, 0.153, -1., "grey"), (0.153, 0.96, -1., "mint")],
        ("창동", "방학") => &[(0.088, 0.96, -1., "mint")],
        // 21184, 21185 and 21303. The end at Banghak is an estimate.
        ("방학", "도봉") if !WEB_LOOK => &[(0.05, 0.96, 0., "limeSlats")],
        ("방학", "도봉") => &[(0.05, 0.96, 0., "mint")],
        // 추정, 확인하지 못함.
        ("도봉산", "망월사") => &[(0.31, 0.94, 0., "mint")],
        // 추정, 확인하지 못함.
        ("망월사", "회룡") => &[(0.06, 0.82, -1., "mint"), (0.14, 0.74, 1., "glass")],
        // 추정, 확인하지 못함.
        ("회룡", "의정부") => &[(0.16, 0.65, -1., "grey")],
        // 추정, 확인하지 못함.
        ("가능", "녹양") => &[(0.11, 0.94, 1., "mint")],
        // 추정, 확인하지 못함.
        ("녹양", "양주") => &[(0.06, 0.65, -1., "mint")],
        // 추정, 확인하지 못함.
        ("양주", "덕계") => &[(0.54, 0.91, -1., "grey")],
        // 추정, 확인하지 못함.
        ("덕계", "덕정") => &[(0.16, 0.78, -1., "sand"), (0.4, 0.96, 1., "grey")],
        // 추정, 확인하지 못함.
        ("덕정", "지행") => &[(0.18, 0.83, -1., "sand"), (0.26, 0.94, 1., "mint")],
        // 추정, 확인하지 못함.
        ("동두천중앙", "보산") => &[(0.58, 0.96, 0., "mint")],
        // Boards with a green band and a leaning head from the platforms on (19542).
        ("보산", "동두천") if !WEB_LOOK => &[(0.05, 0.58, 0., "curlBoards")],
        ("보산", "동두천") => &[(0.05, 0.58, 0., "mint")],
        // 추정, 확인하지 못함.
        ("동두천", "소요산") => &[(0.12, 0.51, 1., "grey")],
        // 추정, 확인하지 못함.
        ("청산", "전곡") => &[(0.52, 0.94, -1., "glass")],
        // The west is open for some 230 m from Jeongok (28730), the rest is an estimate.
        // 0.796부터의 두 벽: 추정, 확인하지 못함.
        ("전곡", "연천") if !WEB_LOOK => &[(0.027, 0.072, -1., "grey"), (0.796, 0.882, 0., "concrete"), (0.919, 0.979, 1., "glass")],
        ("전곡", "연천") => &[(0.018, 0.072, -1., "grey"), (0.796, 0.882, 0., "concrete"), (0.919, 0.979, 1., "glass")],
        // Gyeongbu and Janghang sections, Kwangwoon Univ. → Sinchang
        // 추정, 확인하지 못함.
        ("의왕", "성균관대") => &[(0.29, 0.66, -1., "grey")],
        // 추정, 확인하지 못함.
        ("성균관대", "화서") => &[(0.14, 0.72, 1., "glass")],
        // 추정, 확인하지 못함.
        ("세류", "병점") => &[(0.61, 0.86, -1., "sand")],
        // Only a pale railing on the viaduct at 730 to 800 m (t-geiZME6lo, 144 to 150 s).
        ("병점", "세마") if WEB_LOOK => &[(0.09, 0.57, -1., "mint")],
        // On the west up to the roof of Sema (52853). Where it begins is an estimate.
        ("병점", "세마") => &[(0.92, 0.95, 1., "paneBoards")],
        // 추정, 확인하지 못함.
        ("세마", "오산대") => &[(0.5, 0.98, -1., "mint")],
        // 추정, 확인하지 못함.
        ("오산대", "오산") => &[(0., 0.27, -1., "mint"), (0.28, 0.79, -1., "grey"), (0.29, 0.73, 1., "sand")],
        // 추정, 확인하지 못함.
        ("오산", "진위") => &[(0.3, 0.5, -1., "glass")],
        // 추정, 확인하지 못함.
        ("진위", "송탄") => &[(0.2, 0.5, -1., "lowSand"), (0.52, 0.88, -1., "tan")],
        // 추정, 확인하지 못함.
        ("송탄", "서정리") => &[(0.2, 0.55, -1., "greenBand"), (0.56, 0.9, -1., "grey")],
        // 추정, 확인하지 못함.
        ("서정리", "평택지제") => &[(0.28, 0.51, -1., "grey"), (0.19, 0.42, 1., "glass")],
        // 추정, 확인하지 못함.
        ("직산", "두정") => &[(0.32, 0.59, -1., "glass")],
        // 추정, 확인하지 못함.
        ("두정", "천안") => &[(0.12, 0.46, -1., "grey")],
        // 추정, 확인하지 못함.
        ("천안", "봉명") => &[(0.07, 0.95, 0., "glass")],
        // 추정, 확인하지 못함.
        ("봉명", "쌍용") => &[(0.18, 0.5, -1., "slate"), (0.5, 0.77, -1., "glass"), (0.2, 0.5, 1., "frostLow"), (0.55, 0.92, 1., "grey")],
        // 추정, 확인하지 못함.
        ("쌍용", "아산") => &[(0.08, 0.63, 0., "glass")],
        // 추정, 확인하지 못함.
        ("탕정", "배방") => &[(0.2, 0.47, 0., "slateGlass")],
        // Blue on both sides from the platforms on, at both ends (26868, 26869).
        ("배방", "온양온천") if !WEB_LOOK => &[(0.72, 1., 0., "blueFold")],
        // 0.04부터는 추정, 확인하지 못함.
        ("온양온천", "신창") if !WEB_LOOK => &[(0., 0.04, 0., "blueFold"), (0.04, 0.16, 0., "lowGlass")],
        ("배방", "온양온천") => &[(0.72, 0.94, 0., "slateGlass")],
        ("온양온천", "신창") => &[(0.04, 0.16, 0., "lowGlass")],
        // The road bridge south of Anyang stands at .65.
        // 추정, 확인하지 못함.
        ("명학", "안양") => &[(0.4, 0.63, -1., "grey"), (0.67, 0.9, 0., "grey")],
        // Tall grey ribs on both sides north of Anyang (26864). Both ends are estimates.
        // 0.55부터의 서쪽 벽: 추정, 확인하지 못함.
        ("안양", "관악") if !WEB_LOOK => &[(0.13, 0.3, 0., "greyRibs"), (0.55, 0.86, -1., "grey")],
        ("안양", "관악") => &[(0.55, 0.86, -1., "grey")],
        // K5031 (0XOtOw_jRxs 560–700 s), right side towards Seoul.
        ("월롱", "금촌") => &[(0.67, 0.94, 1., "glass")],
        ("금촌", "금릉") => &[(0.08, 0.31, 1., "glass")],
        // OSM ways 402146077, 402156756, 402156761 and 407977627.
        // The mapped wall runs are approximate, finish inferred.
        ("야당", "탄현") => &[(0.5, 0.67, -1., "grey")],
        ("탄현", "일산") => &[(0.24, 0.37, -1., "grey"), (0.51, 0.88, -1., "grey")],
        ("대곡", "능곡") => &[(0.58, 0.76, -1., "greyFar")],
        // KORAIL Rtw5IQgPVdw: yellow lower panels with angled glazing at
        // 730 s, cream and teal stripes at 900–1030 s before Korea Aerospace.
        ("능곡", "행신") => &[(0.44, 0.7, -1., "hood")],
        ("행신", "강매") => &[(0.2, 0.79, -1., "sand")],
        ("강매", "한국항공대") => &[(0.08, 0.87, -1., "stripe")],
        // OSM barrier=wall + wall=noise_barrier, projected onto the adjacent tracks.
        ("왕십리", "청량리") => &[(0.22, 0.4, 1., "grey"), (0.22, 0.37, -1., "grey")],
        ("구리", "도농") => &[(0.51, 0.78, -1., "glass"), (0.52, 0.75, 1., "glass")],
        ("김포공항", "계양") => &[(0.81, 0.88, 1., "grey"), (0.79, 0.81, -1., "grey")],
        ("계양", "검암") => &[(0.14, 0.24, 1., "glass")],
        // Grey boards towards the expressway from the platform end up to the first
        // bridge: photos 44823 and 44844. The far end and the height are estimates.
        ("영종", "운서") if !WEB_LOOK => &[(0., 0.052, -1., "grey")],
        _ => &[],
    }
}

pub fn route_barriers(c: &Course) -> Vec<NoiseRun> {
    let mut runs = noise_runs(c, &walls);
    // The outer roads of the yard east of Seongsu stand where the wall of the
    // running lines would begin. It starts behind the end of those rails.
    if let Some(yard) = yard_cell(c, 0., c.length).filter(|j| !j.branch) {
        let (end, on) = (yard.end, yard.end + yard.sign * 2.);
        runs = runs
            .into_iter()
            .flat_map(|r| {
                let both = r.first < js::min(end, on) && r.last > js::max(end, on);
                let parts = if both {
                    vec![NoiseRun { last: js::min(end, on), ..r }, NoiseRun { first: js::max(end, on), ..r }]
                } else {
                    vec![r]
                };
                parts
            })
            .collect();
    }
    // Past the tunnel at Samsong the films show nothing but the retaining walls themselves, pale
    // and smooth and lower towards Jichuk (57272). `ground_walls.rs` has those.
    if !WEB_LOOK && ONE_WALL {
        runs.retain(|r| r.style != "stepped");
    }
    super::street_wall::restyle(c, super::wall_ends::off_platforms(c, runs))
}
/// A wall of the tables where `way.rs` would put a plain retaining wall as well.
struct Front {
    run: Barrier,
    offset: f64,
    /// It stands on the retaining wall and holds the land.
    holds: bool,
}
struct Fronts(Vec<Front>);
/// Closer to each other than this they would be two walls in one place.
const SAME: f64 = 1.;
fn fronts(c: &Course) -> &[Front] {
    if WEB_LOOK || !ONE_WALL {
        return &[];
    }
    let found = c.memo.peek(|| {
        let whole = |NoiseRun { first, last, side, style }: NoiseRun| Barrier { first, last, side, style, a: first, z: last };
        let runs = route_barriers(c).into_iter().map(whole).flat_map(|run| outside_branch(c, run)).flat_map(|run| off_crossings(c, run));
        // 인천 2호선의 옹벽은 촬영 영상에서 옮긴 것이라 표의 벽에 자리를 내주지 않는다.
        if super::incheon2_track::slab_line(c) {
            return Fronts(vec![]);
        }
        let front = |run: Barrier| {
            let Stand { offset, mounted, holds, .. } = stand(c, &run);
            (!mounted && !on_land(run.style) && js::abs(offset - ground_walls::OFF) < SAME).then_some(Front { run, offset, holds })
        };
        Fronts(runs.filter_map(front).collect())
    });
    &found.0
}
/// Those within `SAME` of `x` on one side that have a part between `a` and `z`.
fn fronts_at(c: &Course, [a, z]: [f64; 2], side: f64, x: f64) -> impl Iterator<Item = &Front> {
    let d = (a + z) / 2.;
    let on = move |f: &&Front| f.run.a < z && f.run.z > a && (f.run.side == 0. || f.run.side == side);
    let near = move |f: &&Front| js::abs(foot_line(c, f.run.style, d, side, outer_axis(c, d, side), f.offset) - x) < SAME;
    fronts(c).iter().filter(on).filter(near).filter(move |_| !pair_beyond(c, d, side))
}
/// Whether a wall of the tables stands at `d` in the place of a retaining wall at `x`, or the
/// place is left open for a door.
pub(super) fn in_tables(c: &Course, d: f64, side: f64, x: f64) -> bool {
    let at = [d - 1e-6, d + 1e-6];
    fronts_at(c, at, side, x).next().is_some() || super::wall_ends::open_between(c, at, side).next().is_some()
}
/// The parts between `a` and `z` without such a wall or opening.
pub(super) fn free_of_tables(c: &Course, a: f64, z: f64, side: f64, x: f64) -> Vec<(f64, f64)> {
    let mut out = vec![(a, z)];
    let walls = fronts_at(c, [a, z], side, x).map(|f| [f.run.a, f.run.z]);
    for [lo, hi] in walls.chain(super::wall_ends::open_between(c, [a, z], side)) {
        let rest = |(u, v): (f64, f64)| [(u, js::min(v, lo)), (js::max(u, hi), v)];
        out = out.into_iter().flat_map(rest).filter(|(u, v)| v - u > 0.05).collect();
    }
    out
}
/// Where the land begins at `d` behind a wall of the tables that holds it, from the outer track.
/// The terrain asks every 24 m, so it keeps the place a little beyond the ends.
pub(super) fn holding(c: &Course, d: f64, side: f64) -> Option<f64> {
    const STEP: f64 = 24.;
    let here = |f: &&Front| f.holds && (f.run.side == 0. || f.run.side == side) && d > f.run.a - STEP && d < f.run.z + STEP;
    fronts(c).iter().find(here).map(|f| f.offset)
}
/// Stretches where the estimated land lies higher than a wall of the tables whose foot is at the
/// track. Nothing there holds such land up.
pub(super) fn low_land(c: &Course) -> Vec<(f64, f64)> {
    let over = |f: &&Front| js::through(f.run.a, f.run.z, 10.).chain([f.run.z]).any(|d| c.surface_level(d) - c.frame(d).y > LAND);
    let beside = |f: &&Front| {
        let d = (f.run.a + f.run.z) / 2.;
        let line = |side: f64| outer_axis(c, d, side) + side * ground_walls::OFF;
        let at = |side: f64| fronts_at(c, [d, d + 1e-6], side, line(side)).any(|o| std::ptr::eq(o, *f));
        at(-1.) || at(1.)
    };
    fronts(c).iter().filter(|f| !f.holds).filter(over).filter(beside).map(|f| (f.run.a, f.run.z)).collect()
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Barrier {
    pub first: f64,
    pub last: f64,
    pub side: f64,
    pub style: &'static str,
    pub a: f64,
    pub z: f64,
}
pub fn barriers(c: &Course, a: f64, z: f64) -> Vec<Barrier> {
    route_barriers(c)
        .into_iter()
        .filter(|r| r.first < z && r.last > a && !pair_beyond(c, (a + z) / 2., r.side))
        .map(|NoiseRun { first, last, side, style }| Barrier { first, last, side, style, a: js::max(a, first), z: js::min(z, last) })
        .flat_map(|run| outside_branch(c, run))
        .flat_map(|run| off_crossings(c, run))
        .collect()
}
/// No wall stands across a road that meets the line at the level of its rails. The parts end there.
fn off_crossings(c: &Course, run: Barrier) -> Vec<Barrier> {
    let parts = super::road_rail::beside_levels(c, run.first, run.last);
    if parts.len() == 1 && parts[0] == (run.first, run.last) {
        return vec![run];
    }
    let part = |(first, last): (f64, f64)| Barrier { first, last, a: js::max(run.a, first), z: js::min(run.z, last), ..run };
    parts.into_iter().map(part).filter(|r| r.a < r.z).collect()
}
/// The roads to Sinchang and to Seodongtan run side by side south of Byeongjeom with no
/// wall between them (t-geiZME6lo 72-114 s). The wall stands where the branch has left.
fn outside_branch(c: &Course, run: Barrier) -> Vec<Barrier> {
    const BESIDE: f64 = 15.;
    const PIECE: f64 = 4.;
    if WEB_LOOK || !matches!(&*c.line.code, "K1S" | "K1D") || !c.line.shared || !js::truthy(run.side) || run.z <= run.a {
        return vec![run];
    }
    let roads = neighbour_roads(c, run.a, run.z);
    let between = |d: f64| {
        let edge = if run.side < 0. { 0. } else { gap_at(c, d) };
        roads.iter().any(|r| r.a <= d && d <= r.z && (2. ..BESIDE).contains(&(run.side * (r.axis(c, d) - edge))))
    };
    // Whole pieces counted along the line, so that every stretch cuts the wall at the same places.
    let mut out: Vec<Barrier> = vec![];
    let mut d = run.a;
    while d < run.z - 1e-6 {
        let end = js::min(run.z, ((d / PIECE + 1e-6).floor() + 1.) * PIECE);
        if !between((d + end) / 2.) {
            match out.last_mut() {
                Some(last) if js::abs(last.z - d) < 1e-6 => last.z = end,
                _ => out.push(Barrier { a: d, z: end, ..run }),
            }
        }
        d = end;
    }
    out
}

// Only the approach faces cross the boundary between the regular deck
// and the bridge-specific mesh. The centre keeps its open railings.
pub fn dangsan_wall(b: &Batch, a: f64, z: f64, side: f64, axis: Axis) -> bool {
    let c = &*b.course;
    if c.line.code != "K2" {
        return false;
    }
    let p = c.before((a + z) / 2.);
    let stop = if c.dir > 0. { p } else { &c.stations[p.index + 1] };
    if stop.stop.code != "237" {
        return false;
    }
    let start = centre(c, stop) + c.dir * stop.half;
    let panel = |d: f64| (d - start) * c.dir / 5.;
    let first = panel(if c.dir > 0. { a } else { z });
    let last = panel(if c.dir > 0. { z } else { a });
    let hood = hapjeong_hood(c);
    let mut covered = 0.;
    for n in js::max(0., first.floor()) as usize..DANGSAN_LENGTH - 1 {
        let i = n as f64;
        if i >= last {
            break;
        }
        let ([top, bend, tie], [end, lean, _]) = (dangsan(n), dangsan(n + 1));
        if !js::truthy(top) || !js::truthy(end) {
            continue;
        }
        let (lo, hi) = (js::max(first, i), js::min(last, i + 1.));
        // The tall faces at the north end belong to the hood over both tracks.
        let at = start + 5. * c.dir * (lo + hi) / 2.;
        if hood.as_ref().is_some_and(|h| at > h.a && at < h.z) {
            covered += hi - lo;
            continue;
        }
        let offset = |u: f64, t: f64, x: f64| {
            let d = start + 5. * c.dir * u;
            let f = u - i;
            let over = js::max(0., 5. * t - 4.);
            let inset = (bend + (lean - bend) * f) * (over * over);
            b.coord(d, axis(d) + side * (2.57 - inset + x), 0.28 + (top + (end - top) * f - 0.28) * t)
        };
        let point = |u: f64, t: f64| offset(u, t, 0.);
        let north = n as f64 > DANGSAN_LENGTH as f64 / 2.;
        let rows = if north { 10. } else { 5. };
        for j in 0..rows as usize {
            let j = j as f64;
            let (t, s, v) = (j / rows, (j + 0.06) / rows, (j + 1.) / rows);
            b.quad(Mat::STEEL, point(lo, t), point(hi, t), point(hi, s), point(lo, s), 0x586360, 1.);
            b.quad(Mat::PAINT, point(lo, s), point(hi, s), point(hi, v), point(lo, v), if north { 0x677681 } else { 0xbec6bf }, 1.);
        }
        b.quad(Mat::STEEL, offset(lo, 1., -0.08), offset(hi, 1., -0.08), offset(hi, 1., 0.08), offset(lo, 1., 0.08), 0x798482, 1.);
        if lo == i {
            for [t, v] in [[0., 0.8], [0.8, 0.9], [0.9, 1.]] {
                b.rod(Mat::STEEL, point(i, t), point(i, v), 0.07, 0x657572, 0.16);
            }
            if js::truthy(tie) {
                let d = start + 5. * c.dir * i;
                let x = axis(d) + side * (2.57 - bend);
                b.box_(Mat::STEEL, d, x, (tie + top) / 2., 0.16, tie - top, 0.14, 0x788282);
                if side > 0. {
                    b.box_(Mat::STEEL, d, axis(d) / 2., tie + 0.08, axis(d) + 2. * (2.65 - bend), 0.16, 0.18, 0x788282);
                }
            }
        }
        covered += hi - lo;
    }
    covered >= last - first - 1e-5
}

/// Edge of the square `acoustic_texels` in pixels.
const PANEL_SIZE: usize = 512;
// Staggered perforated facing with rain streaks. UVs follow the wall,
// including on curves. The fine openings merge in the lower mip levels.
/// RGBA (linear), row by row.
pub fn acoustic_texels() -> Vec<u8> {
    const SIZE: usize = PANEL_SIZE;
    let mut texels = vec![0u8; SIZE * SIZE * 4];
    let rng = random(4235.);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let offset = (y * SIZE + x) * 4;
            let (u, v) = (((x + ((y >> 2) % 2) * 2) % 4) as i32 - 1, (y % 4) as i32 - 1);
            let hole = u * u + v * v;
            let value = if hole == 0 {
                101.
            } else if hole == 1 {
                225.
            } else {
                244.
            } + (rng.next() - 0.5) * 21.;
            texels[offset..offset + 3].fill(js::min(255., value) as u8);
            texels[offset + 3] = 255;
        }
    }
    texels
}
static PANEL: LazyLock<Material> = LazyLock::new(|| {
    let map = Texture {
        mipmaps: true,
        min: Filter::LinearMipLinear,
        mag: Filter::Linear,
        anisotropy: 4.,
        ..Texture::pixels(acoustic_texels(), PANEL_SIZE as u32, PANEL_SIZE as u32, Format::Rgba8).repeating()
    };
    Material { map: Some(Arc::new(map)), roughness: 0.79, metalness: 0.13, ..Material::standard() }
});
pub(super) fn acoustic_panel(b: &Batch) -> Mat {
    if !b.kit.has(ABSORBER) {
        b.kit.set("absorber", PANEL.clone());
        weather_absorber(&b.kit);
    }
    ABSORBER
}

/// The same leaves come again every 2.6 m along a fence. How dark they are changes slowly along
/// it, by an eighth or so either way (est.).
fn thickness(along: f64, y: f64) -> f64 {
    0.97 + 0.08 * js::cos(along * 0.53 + y * 0.8) + 0.05 * js::cos(along * 0.31 - y * 1.3)
}
/// Creeper over the screens beside the Gyeongwon Line: overlapping leaves in
/// a few greens, darker where the layer is thin.
pub(super) fn creeper(b: &Batch) {
    if b.kit.has(CREEPER) {
        return;
    }
    let tones = [0x2f4420, 0x3b5526, 0x48662c, 0x557534, 0x66863f, 0x3f5a2c].map(hex);
    let map = canvas_map(512., 512., |c, w, h| {
        c.set_fill_style(hex(0x222e16));
        c.fill_rect(0., 0., w, h);
        let rng = random(7717.);
        for i in js::range(0., 5200.) {
            let (x, y) = (rng.next() * w, rng.next() * h);
            let (r, t) = (4. + rng.next() * 7., rng.next() * js::PI);
            c.set_fill_style(tones[js::min(5., js::floor(rng.next() * 4. + i / 2600.)) as usize]);
            // Repeat leaves that cross an edge, so that the print tiles.
            for u in [x, x - w] {
                for v in [y, y - h] {
                    if u < -12. || v < -12. {
                        continue;
                    }
                    c.begin_path();
                    c.ellipse(u, v, r, r * 0.62, t, 0., js::PI * 2.);
                    c.fill();
                }
            }
        }
    });
    let map = Texture { anisotropy: 4., ..map.repeating() };
    b.kit.set("creeper", super::season::grass(Material { map: Some(Arc::new(map)), roughness: 0.95, ..Material::standard() }));
    if !WEB_LOOK {
        b.kit.edit(CREEPER, true, |m| *m = super::season::grass(m.clone()));
    }
}

/// White railing beside the Bukhan River at Baegyang-ri (xd6NO3G6Lh8 705, 765,
/// 789 s): a double line runs in waves, bars below each crest, nested arcs in
/// each trough and a white half disc on the slope between. One wave is drawn at
/// a time. Its length is taken from the posts, two to a wave.
/// One bay from `from` on, against the distances where `long` is negative.
fn waves(b: &Batch, from: f64, long: f64, axis: &dyn Fn(f64) -> f64) {
    let (white, grey) = (0xe6e7e2, 0xb9bebd);
    let at = |t: f64, y: f64| b.coord(from + t * long, axis(from + t * long), y);
    let strip = |t: f64, y: f64, u: f64, v: f64, h: f64| {
        b.quad(Mat::STEEL, at(t, y - h / 2.), at(u, v - h / 2.), at(u, v + h / 2.), at(t, y + h / 2.), white, 1.);
    };
    let top = |t: f64| 0.88 + 0.38 * js::cos(2. * js::PI * t);
    let n = 14.;
    for i in js::range(0., n) {
        for drop in [0., 0.15] {
            strip(i / n, top(i / n) - drop, (i + 1.) / n, top((i + 1.) / n) - drop, 0.04);
        }
        // Short ties hold the two lines together (774 s).
        let (t, w) = ((i + 0.5) / n, 0.0035);
        b.quad(Mat::STEEL, at(t - w, top(t) - 0.15), at(t + w, top(t) - 0.15), at(t + w, top(t)), at(t - w, top(t)), white, 1.);
    }
    // The crest is at both ends of the drawn wave, the trough in its middle.
    for i in js::range(0., 20.) {
        let t = (i + 0.5) / 20.;
        let y = top(t) - 0.15;
        if y < 0.42 {
            continue;
        }
        b.quad(Mat::STEEL, at(t - 0.002, 0.24), at(t + 0.002, 0.24), at(t + 0.002, y), at(t - 0.002, y), grey, 1.);
    }
    for k in js::range(0., 5.) {
        let (w, y, rise) = (0.235 - 0.038 * k, 0.98 - 0.13 * k, 0.27 - 0.035 * k);
        for i in js::range(0., 6.) {
            let (u, v) = (i / 3. - 1., (i + 1.) / 3. - 1.);
            strip(0.5 + w * u, y + rise * (1. - u * u), 0.5 + w * v, y + rise * (1. - v * v), 0.032);
        }
    }
    for t in [0.25, 0.75] {
        for i in js::range(0., 4.) {
            let (u, v, r) = (js::PI * i / 4., js::PI * (i + 1.) / 4., 0.1);
            let rim = |u: f64| at(t + r * js::cos(u), 0.97 + 0.34 * js::sin(u));
            b.quad(Mat::STEEL, at(t + r * js::cos(u), 0.97), at(t + r * js::cos(v), 0.97), rim(v), rim(u), 0xf4f4f0, 1.);
        }
    }
    for t in [0., 0.5] {
        b.box_(Mat::STEEL, from + t * long, axis(from + t * long), 0.75, 0.07, 1.04, 0.07, 0xd3d6d2);
        b.box_(Mat::BASE, from + t * long, axis(from + t * long), 0.28, 0.24, 0.1, 0.24, 0xe4e2d8);
    }
}
/// Fences on a kerb below the ballast top, open to what grows behind them.
pub(super) fn open_fence(style: &str) -> bool {
    matches!(
        style,
        "lowFence" | "farFence" | "postFence" | "paleNet" | "bars" | "ivyFence" | "ivyBank" | "twinRail" | "whiteRail" | "pipeRail" | "waveRail" | "balustrade" | "barRail" | "crossRail"
    )
}

/// 표의 벽이 다른 선로에 자리를 내주는 거리. 벽의 가운데가 아니라 바깥 면에서 열차의 자리를 잰다. 담쟁이는
/// 가운데에서 0.16 m, 콘크리트 받침은 0.17 m 나온다. 레일 위 0.4 m보다 낮은 것과 전차선보다 높은 처마는 열차에 닿지 않는다.
pub(super) fn room_beyond(style: &str) -> f64 {
    if WEB_LOOK {
        return BESIDE_ROAD;
    }
    /// 열차와 전차선이 차지하는 높이의 아래와 위.
    const REACH: [f64; 2] = [0.4, 6.7];
    /// 받침의 반너비.
    const FOOTING: f64 = 0.17;
    let Section { strips, foot, .. } = &SECTIONS.iter().find(|s| s.0 == style).unwrap().1;
    let footing = if *foot > REACH[0] { FOOTING } else { 0. };
    let out = strips.iter().flat_map(|s| &s.points).filter(|p| p[1] > REACH[0] && p[1] <= REACH[1]).map(|p| p[0]).fold(footing, js::max);
    js::max(BESIDE_ROAD, ROOM + out)
}
/// A wall with its own line and level, instead of one beside the outer rail.
pub(super) struct Place<'a> {
    pub x: &'a dyn Fn(f64) -> f64,
    pub lift: &'a dyn Fn(f64) -> f64,
    /// Reach of the plinth below the rail.
    pub deep: f64,
    /// Whether the wall stops in the open at its first and last end.
    pub free: [bool; 2],
}
/// Whether a run of the tables stops in the open at its two ends: no wall
/// goes on from there on the same side, and no tunnel or platform is near.
fn free_ends(c: &Course, run: &Barrier, side: f64) -> [bool; 2] {
    // 한쪽은 입구 옆의 벽, 다른 쪽은 표의 벽이 잇는다.
    if run.style == super::street_wall::STYLE {
        return [false; 2];
    }
    let others: Vec<NoiseRun> = route_barriers(c)
        .into_iter()
        .filter(|r| (r.side == 0. || r.side == side) && !(r.first == run.first && r.last == run.last) && !open_fence(r.style))
        .collect();
    [run.first, run.last].map(|d| {
        let goes_on = others.iter().any(|r| r.first < d + 6. && r.last > d - 6.);
        let enters = [-8., 8.].into_iter().any(|o| c.tunnel(js::max(0., js::min(c.length, d + o))));
        let stops = c.stations.iter().any(|p| js::abs(d - p.d) < super::wall_ends::reach(c, p, d - p.d) + 12.);
        !(goes_on || enters || stops)
    })
}
/// How a barrier of the tables stands beside the outer rail.
struct Stand {
    offset: f64,
    /// On the retaining wall of a cutting.
    mounted: bool,
    /// One of the pale screens past Gwangun University.
    faced: bool,
    /// Its foot is the retaining wall of a cutting and rises with the land (`climbs`).
    holds: bool,
}
/// Whether a wall `setback` from the track runs on to a tunnel between rising land. The films
/// show it on top of the retaining wall there: before Jamsil (54315, 54316), before Sindorim
/// (54377), and the fences before Yongdu and Geomdan Sageori (54717).
fn climbs(c: &Course, run: &Barrier, setback: f64) -> bool {
    /// From the end of the wall to the tunnel.
    const MOUTH: f64 = 300.;
    if WEB_LOOK || !ONE_WALL || on_land(run.style) || js::abs(setback - ground_walls::OFF) >= SAME {
        return false;
    }
    let mouth = |d: f64, way: f64| js::through(0., MOUTH, 20.).map(|o| d + way * o).any(|p| p > 0. && p < c.length && c.tunnel(p));
    [(run.first, -1.), (run.last, 1.)].into_iter().any(|(d, way)| c.surface_level(d) - c.frame(d).y > LAND && mouth(d, way))
}
fn stand(c: &Course, run: &Barrier) -> Stand {
    let at = (run.first + run.last) / 2.;
    let high = c.surface_level(at) > c.frame(at).y;
    // 인천 2호선의 철망은 굴로 내려가는 옹벽 위에 선다(D0nF5q4J4-s 3048초).
    let on_top = matches!(run.style, "topMesh" | "frost" | "tierPanel" | "wireFence" | "wireCoil");
    let mounted = run.style == "cutting" || high && (on_top || run.style == "barbFence" && super::incheon2_track::slab_line(c));
    // Between Gwangun University and Sangbong the web has the screens on the inner face of the
    // low wall of the cutting, to hide it. Without that wall they stand where all others do.
    let faced = c.line.code == "KfG" && !mounted && c.surface_level(at) > c.frame(at).y - 0.8;
    let setback = SECTIONS.iter().find(|s| s.0 == run.style).unwrap().1.setback;
    let setback = if behind_trough(c, run.style) { BEHIND_TROUGH } else { setback };
    let before = faced && (WEB_LOOK || !ONE_WALL);
    let holds = !mounted && climbs(c, run, setback);
    let offset = if mounted { 2.83 } else if before { 2.42 } else { setback };
    Stand { offset, mounted, faced, holds }
}
/// The green mesh at Geomam and before Yeongjong and the wire past Maseok stand behind the masts
/// with room before them (27891, 42406, 42426, 44510), past Maseok also behind the concrete
/// trough on the shoulder (60690). So does the wire past Banwol, where the trough ends beside it. The trough and the cases reach out to 3.17 m from the track.
const BEHIND_TROUGH: f64 = 3.46;
fn behind_trough(c: &Course, style: &str) -> bool {
    let there = match style {
        "lowFence" => c.line.code == "Ke" || c.line.code.starts_with("Kf"),
        "paleNet" => c.line.code == "K4",
        _ => false,
    };
    !WEB_LOOK && there
}
fn wall_line(c: &Course, d: f64, side: f64, axis: f64, offset: f64) -> f64 {
    side * (js::max(side * axis, outer_rail(c, d, side)) + offset)
}
/// The middle of the foot of a barrier of one `style`, to the right of the course.
fn foot_line(c: &Course, style: &str, d: f64, side: f64, axis: f64, offset: f64) -> f64 {
    if let Some(x) = super::oido_walls::beyond_all(c, style, d).or_else(|| super::beyond_sidings::foot(c, style, d)) {
        return x;
    }
    let x = wall_line(c, d, side, axis, offset);
    if style == "farFence" { super::far_fence::before_lane(c, d, x) } else { x }
}
/// Lowest point of the plinth. One that stands beyond a siding goes down into the bank there.
fn plinth_base(c: &Course, mid: f64, side: f64, offset: f64, style: &str) -> f64 {
    if outer_rail(c, mid, side) > 6. || offset > 7.5 {
        -12.
    } else if style == super::street_wall::STYLE {
        // 비탈이 없는 자리라 옆길의 밑까지 내려간다.
        -super::street_wall::DEEP
    } else if style == "hillWall" && !WEB_LOOK {
        // Down into the slope of the bank, which lies 2.5 m below the rail there.
        -4.
    } else if style == "greyTall" && c.line.code == "K2S" && !WEB_LOOK {
        // It draws back from the shoulder, onto the ground of the depot.
        -4.
    } else if !WEB_LOOK && ONE_WALL && c.surface_level(mid) >= c.frame(mid).y - 0.8 {
        // The bed has no slope there (`rail_ground.rs`), and the terrain beside it lies up to
        // 2.6 m below the rail.
        -4.
    } else {
        -1.58
    }
}
/// How far the foot of a wall that holds the land rises, so that it ends a little above it.
fn held_lift(c: &Course, d: f64, foot: f64) -> f64 {
    js::max(0., land_rise(c, d) + 0.2 - foot)
}
/// Whether the foot of a barrier follows the ground beside the bank.
fn on_land(style: &str) -> bool {
    matches!(style, "farFence" | "postFence" | "fieldWall")
}
/// Height of the sill of a barrier on the retaining wall of a cutting.
fn sill_of(style: &str, foot: f64) -> f64 {
    match style {
        "topMesh" => 2.24,
        "wireFence" | "wireCoil" => 1.02,
        _ => foot,
    }
}
fn mounted_lift(c: &Course, d: f64, sill: f64) -> f64 {
    js::max(0., c.surface_level(d) - c.frame(d).y + 0.86 - sill)
}
/// Where a barrier of the tables stands at `d`: to the right of the course, and its lowest
/// and highest point above the rail.
#[cfg(test)]
pub(super) fn stands_at(c: &Course, run: &Barrier, side: f64, d: f64) -> (f64, [f64; 2]) {
    stands_beside(c, run, side, d, outer_axis(c, d, side))
}
/// The same beside the road at `axis`, for a yard that gives `barrier` a line of its own.
#[cfg(test)]
pub(super) fn stands_beside(c: &Course, run: &Barrier, side: f64, d: f64, axis: f64) -> (f64, [f64; 2]) {
    let section = &SECTIONS.iter().find(|s| s.0 == run.style).unwrap().1;
    let Stand { offset, mounted, holds, .. } = stand(c, run);
    let x = foot_line(c, run.style, d, side, axis, offset);
    if mounted {
        let lift = mounted_lift(c, d, sill_of(run.style, section.foot));
        return (x, [lift + section.foot, lift + section.top]);
    }
    let lift = if on_land(run.style) { super::far_fence::level(c, d, x) - section.foot } else { 0. };
    // The sheets of some walls go deeper than the plinth of the others.
    let base = plinth_base(c, (run.a + run.z) / 2., side, offset, run.style);
    let base = look_of(run.style).map_or(base, |look| js::min(base, look.foot));
    let up = if holds { held_lift(c, d, section.foot) } else { lift };
    (x, [lift + base, up + section.top])
}
/// Where the masts of Line 2 stand behind the wall of the viaduct, as the cab film gPu-4oOsXZc
/// shows from Seongsu to Ttukseom (84 s) and from Daerim to Sindaebang (1914 to 2016 s).
/// From Sindaebang to Sillim they stand behind the wall as far as the bend (2082 to 2103 s) and
/// before it near the cutting (8NF0WlOcXkQ 4248 s). Where that changes is an estimate, and so is
/// the distance from the wall.
pub fn mast_behind(c: &Course, d: f64, side: f64) -> Option<f64> {
    const SEEN: [[&str; 2]; 3] = [["뚝섬", "성수"], ["신대방", "구로디지털단지"], ["구로디지털단지", "대림"]];
    if WEB_LOOK || c.line.code != "K2" {
        return None;
    }
    let (p, q) = (c.before(d), c.stations.get(c.before(d).index + 1)?);
    let names = [&*p.stop.name, &*q.stop.name];
    let share = (d - p.d) / (q.d - p.d);
    let bend = names == ["신림", "신대방"] && share > 0.55 || names == ["신대방", "신림"] && share < 0.45;
    if !bend && !SEEN.iter().any(|pair| *pair == names || [pair[1], pair[0]] == names) {
        return None;
    }
    let run = barriers(c, d - 0.1, d + 0.1).into_iter().find(|r| (r.side == 0. || r.side == side) && r.first < d && r.last > d)?;
    Some(wall_line(c, d, side, outer_axis(c, d, side), stand(c, &run).offset) + side * 0.45)
}
/// The point of a barrier of the tables that comes nearest to the track, to
/// the right of the course: its posts, or the head that leans in.
pub fn nearest_face(c: &Course, run: &Barrier, side: f64, d: f64) -> f64 {
    let bend = SECTIONS.iter().find(|s| s.0 == run.style).unwrap().1.bend;
    let lean = look_of(run.style).map_or(js::max(0., bend), |look| look.lean.map_or(0., |p| p.1));
    foot_line(c, run.style, d, side, outer_axis(c, d, side), stand(c, run).offset) - side * (lean + 0.12)
}
/// Where the foot of a barrier of the tables begins, to the right of the course, if any of it
/// comes up past `level`. One on the retaining wall of a cutting has none.
pub(crate) fn foot_face(c: &Course, run: &Barrier, side: f64, d: f64, level: f64) -> Option<f64> {
    /// Half the width of the kerb.
    const KERB: f64 = 0.17;
    let Stand { offset, mounted, .. } = stand(c, run);
    let foot = SECTIONS.iter().find(|s| s.0 == run.style).unwrap().1.foot;
    let above = foot > level || look_of(run.style).is_some();
    (!mounted && above).then(|| foot_line(c, run.style, d, side, outer_axis(c, d, side), offset) - side * KERB)
}
/// 표에서 바로 이어지는 두 벽이 서로 다른 선에 서면 이음이 옆으로 벌어져 그 사이로 뒤의 땅이 보인다(도원 뒤
/// 1.24 m, 온수 뒤 2.44 m). 그 틈을 막을 벽이면 `run`의 끝 `at`에서 이웃 벽의 가운데까지의 자리를 준다. 둘 가운데
/// 낮은 벽이 막는다. 실제 이음을 가까이서 본 사진은 없어 막은 꼴은 추정이다.
fn step_at(c: &Course, run: &Barrier, side: f64, at: f64, axis: Axis) -> Option<f64> {
    /// 이보다 좁으면 두 벽의 받침과 기둥이 거의 맞닿고, 이보다 넓으면 한 벽의 이음이 아니다. 추정.
    const STEP: std::ops::Range<f64> = 0.3..3.;
    let section = |r: &Barrier| &SECTIONS.iter().find(|s| s.0 == r.style).unwrap().1;
    let plain = |r: &Barrier| !open_fence(r.style) && !on_land(r.style) && section(r).parapet.is_none() && !stand(c, r).mounted;
    if WEB_LOOK || c.tunnel(at) || !plain(run) {
        return None;
    }
    let on = at == run.last;
    let meets = |r: &Barrier| js::abs(if on { r.first } else { r.last } - at) < 0.05 && (r.side == 0. || r.side == side);
    let other = barriers(c, at - 0.1, at + 0.1).into_iter().find(|r| meets(r) && plain(r))?;
    // 어느 쪽으로 달려도 같은 벽이 막는다.
    let (own, next) = (section(run).top, section(&other).top);
    if own > next || own == next && run.style >= other.style {
        return None;
    }
    let offset = stand(c, &other).offset;
    let line = |d: f64| foot_line(c, other.style, d, side, axis(d), offset);
    // 옆 선로에 자리를 내주고 끊긴 벽에는 잇지 않는다.
    let (u, v) = if on { (at, at + 1.) } else { (at - 1., at) };
    let there = wall_parts(c, [other.first, other.last], u, v, room_beyond(other.style), line);
    if there.iter().map(|(u, v)| v - u).sum::<f64>() < 0.99 {
        return None;
    }
    let gap = js::abs(line(at) - foot_line(c, run.style, at, side, axis(at), stand(c, run).offset));
    STEP.contains(&gap).then(|| line(at))
}
/// 그 틈을 선로에 직각인 벽으로 막는다. 받침과 판의 높이와 색은 낮은 벽의 것이고, 유리 대신 기둥 색의 판을 쓴다.
fn close_step(b: &Batch, section: &Section, at: f64, [from, to]: [f64; 2], base: f64, lift: f64) {
    /// 윗면이 벽의 갓이나 받침과 한 면에 겹치지 않게 낮추는 만큼.
    const UNDER: f64 = 0.01;
    let (x, wide) = ((from + to) / 2., js::abs(to - from));
    let mut low = section.foot + lift - UNDER;
    if low > base {
        b.box_(cement(b), at, x, (base + low) / 2., wide, low - base, 0.2, 0xa49c8f);
    }
    for (top, color, face) in section.panels.iter().copied() {
        let high = top + lift - UNDER;
        let (key, color) = match face {
            Face::Slab | Face::Cast | Face::Concrete => (cement(b), color),
            Face::Glass | Face::Smoke => (Mat::PAINT, section.post),
            _ => (Mat::PAINT, color),
        };
        b.box_(key, at, x, (low + high) / 2., wide, high - low, 0.1, color);
        low = high;
    }
}
pub(super) fn barrier(b: &Batch, run: &Barrier, side: f64, axis: Axis, place: Option<Place>) {
    let Barrier { a, z, style, .. } = *run;
    let Section { strips, ribs, cast, top, knee, foot, bend, pitch, post, parapet, .. } = &SECTIONS.iter().find(|s| s.0 == style).unwrap().1;
    let (top, knee, foot, bend, pitch, post) = (*top, *knee, *foot, *bend, *pitch, *post);
    let c = &*b.course;
    let dir = c.dir;
    let origin = if dir > 0. { run.first } else { run.last } - dir * if side * dir * c.layout_sign((a + z) / 2.) > 0. { 67. } else { 0. };
    let back = b.back();
    // The retaining wall carries the panes while cables follow the track.
    let cutting = style == "cutting";
    let Stand { offset, mounted, faced, holds } = stand(c, run);
    let sill = sill_of(style, foot);
    let far = on_land(style);
    let x = |d: f64| match &place {
        Some(p) => (p.x)(d),
        None => foot_line(c, style, d, side, axis(d), offset),
    };
    // A wall is open where a side track, or the road of another line on the shared map, passes
    // through it.
    let cut = place.is_none();
    if cut {
        let parts = wall_parts(c, [run.first, run.last], a, z, room_beyond(style), x);
        if parts.iter().map(|(u, v)| v - u).sum::<f64>() < z - a - 0.01 {
            for (a, z) in parts {
                barrier(b, &Barrier { a, z, ..*run }, side, axis, None);
            }
            return;
        }
    }
    // Where it stops for a side track it gets a post, and its hollow is closed.
    let ends = if cut { cut_ends(c, [run.first, run.last], [a, z], &x) } else { vec![] };
    let lift = |d: f64| match &place {
        Some(p) => (p.lift)(d),
        None if mounted => mounted_lift(c, d, sill),
        None if far => super::far_fence::level(c, d, x(d)) - foot,
        None if holds => held_lift(c, d, foot),
        None => 0.,
    };
    if cut {
        for at in [(run.first, a <= run.first), (run.last, z >= run.last)].into_iter().filter(|e| e.1).map(|e| e.0) {
            if let Some(to) = step_at(c, run, side, at, axis) {
                let section = &SECTIONS.iter().find(|s| s.0 == style).unwrap().1;
                close_step(b, section, at, [x(at), to], plinth_base(c, (a + z) / 2., side, offset, style), lift(at));
            }
        }
    }
    // Concrete of the wall itself. The web counts it from the start of the track.
    let own = Sweep { shift: Some(&x), uv_origin: if WEB_LOOK { 0. } else { origin }, back, ..Sweep::default() };
    let free = || Reach { first: run.first, last: run.last, step: place.as_ref().map_or_else(|| free_ends(c, run, side), |p| p.free) };
    let sheets = |look: &Look, rise: &dyn Fn(f64) -> f64| {
        for (row, stop) in whole_bays(look, &free(), [a, z], &|d| cut && on_siding(c, d, x(d))) {
            acoustic_wall(b, look, free(), row, side, &x, rise);
            if let Some(d) = stop {
                #[cfg(test)]
                super::cut_ends::note("wall", d, x(d));
                end_post(b, look, &free(), d, side, &x, rise);
            }
        }
    };
    // Barriers surveyed bay by bay. Their heights are read above the rail.
    if let Some(look) = look_of(style) {
        if let Some(Place { deep, free, .. }) = &place {
            let color = 0xd6d6d1;
            let footing = [P3(-0.15, -*deep, 0.9), P(-0.15, look.foot), P(0.15, look.foot), P3(0.15, -*deep, 0.9)];
            b.sweep_with(cement(b), a, z, &footing, color, 2.6, 2., own);
            // A wing wall slopes down from a free end.
            for (end, way, here) in [(run.first, -1., free[0] && a <= run.first), (run.last, 1., free[1] && z >= run.last)] {
                let far = end + way * (deep + look.foot) * 1.3;
                if !here || far < 0. || far > c.length {
                    continue;
                }
                // The top runs straight on from the end.
                let slope = (x(end) - x(end - way * 2.)) / 2.;
                let at = |d: f64, o: f64, y: f64| b.coord(d, x(end) + slope * js::abs(d - end) + o, y);
                for o in [-0.15, 0.15] {
                    b.quad(cement(b), at(end, o, -*deep), at(far, o, -*deep), at(far, o, -*deep), at(end, o, look.foot), color, 2.6);
                    b.quad(cement(b), at(end, o, look.foot), at(far, o, -*deep), at(far, o, -*deep), at(end, o, -*deep), color, 2.6);
                }
                b.quad(cement(b), at(end, -0.15, look.foot), at(end, 0.15, look.foot), at(far, 0.15, -*deep), at(far, -0.15, -*deep), color, 2.6);
                b.quad(cement(b), at(far, -0.15, -*deep), at(far, 0.15, -*deep), at(end, 0.15, look.foot), at(end, -0.15, look.foot), color, 2.6);
            }
        }
        if place.is_none() {
            super::wall_feet::ledge(b, [a, z], side, offset, look.foot, &x);
        }
        return sheets(look, &|_| 0.);
    }
    let height = |d: f64, _: f64, y: f64| y + lift(d);
    // As many bays as between the posts.
    let bays = Bays::new(c, [run.first, run.last], js::ceil((run.last - run.first) / pitch), side);
    let even = |_: f64, _: f64| 1.;
    if cutting {
        for y in [0.55, 0.67, 0.79] {
            let cable = [P(-side * 0.23, y - 0.035), P(-side * 0.30, y - 0.03), P(-side * 0.30, y + 0.03), P(-side * 0.23, y + 0.035)];
            b.sweep_with(Mat::STEEL, a, z, &cable, 0x46433f, 2., 2., Sweep { shift: Some(&x), ..Sweep::default() });
        }
    } else if let Some(Place { deep, .. }) = &place {
        let footing = [P3(-0.17, -*deep, 0.28), P3(-0.17, foot, 0.72), P(0.17, foot), P3(0.17, -*deep, 0.28)];
        let line = Sweep { shift: Some(&x), uv_origin: origin, back, height: Some(&height), ..Sweep::default() };
        b.sweep_with(cement(b), a, z, &footing, 0xa49c8f, 2.6, 2., line);
    } else if let Some(color) = *parapet {
        // Same faces as the plain EverLine parapet, a little proud of it.
        // On a bank the kerb reaches down into the slope behind it.
        let low = match style {
            "bankNet" => -1.58,
            _ if style.starts_with("bank") => -1.,
            _ => -0.4,
        };
        let wall = [P3(-side * 0.15, low, 0.2 - low), P(-side * 0.15, foot), P(side * 0.15, foot), P(side * 0.15, low)];
        // The plain parapet of the EverLine goes on from it and takes no rain or snow.
        let (key, line) =
            if c.line.code == "Kk" { (Mat::CEMENT, Sweep { shift: Some(&x), ..Sweep::default() }) } else { (cement(b), own) };
        b.sweep_with(key, a, z, &wall, color, 2., 2.5, line);
    } else if !mounted {
        let base = plinth_base(c, (a + z) / 2., side, offset, style);
        // The foot of the Gwangun University screens is as pale as the panels (56182).
        // On the Gyeongui-Jungang and Gyeongchun viaducts the face stands in the open
        // air, without the soot of a wall at the foot of a bank.
        let mid = (a + z) / 2.;
        let open = !faced
            && (c.line.code.starts_with("Kc") || c.line.code.starts_with("Kf"))
            && rail_decks(c).iter().any(|p| mid >= p.a && mid < p.z);
        let pale = |k: f64| if faced { 0.95 } else if open { 0.88 } else { k };
        let tone = match () {
            _ if faced => 0xc9c5b9,
            _ if open => 0xb7b6af,
            _ if style == "stoneRib" => 0xd2dadf,
            _ if style == super::yongdap_bank::STYLE => 0x857b70,
            _ => 0xa49c8f,
        };
        let kerb =
            [P3(-0.17, base, pale(0.28)), P3(-0.17, -0.48, pale(0.52)), P3(-0.17, foot, pale(0.72)), P(0.17, foot), P3(0.17, -0.48, pale(0.52)), P3(0.17, base, pale(0.28))];
        // Where it holds the land, only the top of the foot rises.
        let grown = |d: f64, _: f64, y: f64| if y < foot { y } else { y + lift(d) };
        let line = Sweep { height: if far { Some(&height) } else if holds { Some(&grown) } else { None }, ..own };
        if WEB_LOOK {
            b.sweep_with(Mat::CEMENT, a, z, &kerb, tone, 2.6, 2., line);
        } else {
            laid(b, &bays, [a, z], cement(b), &kerb, tone, 2.6, PLINTH, &lift, &even, line, false);
        }
        // Close its hollow where the wall stops.
        for (end, at) in [(run.first, a <= run.first), (run.last, z >= run.last)].into_iter().chain(ends.iter().map(|d| (*d, true))) {
            if at {
                let up = lift(end);
                let (low, high) = (if holds { base } else { base + up }, foot + up);
                b.box_(Mat::CEMENT, end, x(end), (low + high) / 2., 0.35, high - low, 0.05, tone);
            }
        }
        // Carry the plinth back to the viaduct slab, outside the OCS feet. A wall
        // that stands well away from the ballast has soil before it.
        if offset < 5. {
            // On a bank the shoulder with the trough on it lies before the fence.
            let from = if behind_trough(c, style) && !rail_decks(c).iter().any(|p| mid >= p.a && mid < p.z) { 3.18 } else { 2.6 };
            let slab = [P(-side * (offset - from), -0.51), P(-side * 0.17, -0.51)];
            b.sweep_with(Mat::CEMENT, a, z, &slab, 0x96948b, 2., 2., Sweep { shift: Some(&x), ..Sweep::default() });
        }
    }
    if super::props::placing::open_railing(b, run, side, &x) {
        return;
    }
    if let Some(look) = sheets_of(style) {
        return sheets(look, &lift);
    }
    // Align panel joints to the wall, not the 60 m streaming boundaries.
    let joints = |pitch: f64, draw: &dyn Fn(f64)| {
        let count = ((run.last - run.first) / pitch).ceil();
        let span = (run.last - run.first) / count;
        let mut i = js::max(0., ((a - run.first) / span).floor());
        while i <= count {
            let d = if i == count { run.last } else { run.first + i * span };
            if d > z || d == z && z < run.last {
                break;
            }
            if d >= a {
                draw(d);
            }
            i += 1.;
        }
    };
    // One row of dividers between the two tracks (gPu-4oOsXZc 25:12).
    if side > 0. && matches!(style, "bronze" | "bronzeGlass" | "cutting") {
        let mid = |d: f64| axis(d) / 2.;
        let panels = [P(-0.057, -0.39), P(-0.057, 0.91), P(0.057, 0.91), P(0.057, -0.39)];
        b.sweep_with(cement(b), a, z, &panels, 0xb5aca3, 2., 2., Sweep { shift: Some(&mid), ..own });
        joints(2.5, &|d| b.box_(Mat::COLUMN, d, mid(d), 0.29, 0.15, 1.34, 0.08, 0xe1dbca));
    }
    // Gyeonggi Gwangju: corrugated shoulders, open hoops above both tracks.
    if style == "arch" {
        let roof = [P(0., top), P(-side * 0.14, 7.62), P(-side * 0.5, 8.45), P(-side * 1.09, 9.04)];
        b.sweep_with(Mat::STEEL, a, z, &roof, 0xaaa399, 2., 2., Sweep { shift: Some(&x), ..Sweep::default() });
        joints(pitch, &|d| {
            let p = |u: f64, y: f64| b.coord(d, x(d) - side * u, y);
            let mid = axis(d) - side * 2.15; // Half the spacing before Chowol.
            let ribs = [p(0., top), p(0.14, 7.62), p(0.5, 8.45), p(1.09, 9.04), p(2.81, 9.74), b.coord(d, mid, 10.05)];
            for pair in ribs.windows(2) {
                b.rod(Mat::STEEL, pair[0], pair[1], 0.075, post, 0.13);
            }
        });
    }
    let thick = |d: f64, _x: f64, y: f64| thickness(bays.along(d), y);
    let patina = |d: f64, _x: f64, y: f64| 0.91 + 0.06 * js::cos(d * 0.73) + 0.03 * js::cos(d * 2.7) - 0.29 * js::exp(-y * 1.8);
    for strip in strips {
        let key = strip.material;
        if key == SMOKE && !b.kit.has(key) {
            b.kit.set(
                "acrylic-smoke",
                Material { opacity: 0.66, transparent: true, roughness: 0.24, metalness: 0.05, depth_write: false, ..Material::standard() },
            );
        }
        if key == ACRYLIC && !b.kit.has(key) {
            b.kit.set(
                "acrylic",
                Material { opacity: 0.37, transparent: true, roughness: 0.19, metalness: 0.21, depth_write: false, ..Material::standard() },
            );
        }
        if key == CREEPER {
            creeper(b);
        }
        let panel = key == ABSORBER;
        let points: Vec<ProfilePoint> = strip.points.iter().map(|[u, y, k]| [side * u, *y, *k]).collect();
        let tile = if panel { 2.3 } else { 2.6 };
        let line = Sweep {
            shift: Some(&x),
            lum: if panel {
                Some(&patina)
            } else if key == CREEPER && !WEB_LOOK {
                Some(&thick)
            } else {
                None
            },
            uv_origin: origin,
            back,
            height: if mounted || far || holds || place.is_some() { Some(&height) } else { None },
            ..Sweep::default()
        };
        let key = if panel { acoustic_panel(b) } else if key == Mat::CEMENT { cement(b) } else { key };
        match dirt(style, strip.material, &points).filter(|_| !WEB_LOOK) {
            Some(dirt) => {
                let own = |u: f64, y: f64| if panel { patina(u, 0., y) } else { 1. };
                let lay = |b: &Batch, plain: bool| laid(b, &bays, [a, z], key, &points, strip.color, tile, dirt, &lift, &own, line, plain);
                if dirt.marks[1] > 0. { two_forms(b, [a, z], lay) } else { lay(b, false) }
            }
            None => b.sweep_with(key, a, z, &points, strip.color, tile, 2., line),
        }
    }
    if style == "waveRail" {
        joints(pitch, &|d| {
            if back {
                if d - pitch >= run.first - 0.01 {
                    waves(b, d, -js::min(pitch, d - run.first), &x);
                }
            } else if d + pitch <= run.last + 0.01 {
                waves(b, d, js::min(pitch, run.last - d), &x);
            }
        });
    }
    if style == "barbFence" {
        // Three strands on arms that lean away from the track, est.
        for i in [1., 2., 3.] {
            let (u, y) = (side * 0.09 * i, top + 0.1 * i);
            b.sweep_with(Mat::STEEL, a, z, &[P(u, y - 0.012), P(u, y)], 0x8f9594, 1., 2., Sweep { shift: Some(&x), ..Sweep::default() });
        }
        joints(pitch, &|d| b.rod(Mat::STEEL, b.coord(d, x(d), top), b.coord(d, x(d) + side * 0.28, top + 0.31), 0.018, post, 0.));
    }
    if style == "wireCoil" {
        // Loops of .7 m, drawn as one flat ribbon of eight chords a turn.
        let (n, turn) = (8., 0.55);
        let (from, way) = if back { (run.last, -1.) } else { (run.first, 1.) };
        let at = |k: f64| {
            let d = from + way * k * turn / n;
            let t = k * js::PI * 2. / n;
            (d, x(d) - side * (0.1 - 0.35 * js::cos(t)), top + 0.3 + 0.35 * js::sin(t) + lift(d))
        };
        let before = if back { run.last - z } else { a - run.first };
        let mut k = js::ceil(before * n / turn);
        let inside = |k: f64| {
            let d = from + way * (k + 1.) * turn / n;
            if back { d >= a } else { d <= z }
        };
        while inside(k) {
            let ((d, u, h), (e, v, g)) = (at(k), at(k + 1.));
            b.quad(Mat::STEEL, b.coord(d, u, h), b.coord(d, u, h + 0.028), b.coord(e, v, g + 0.028), b.coord(e, v, g), 0x8f9594, 1.);
            k += 1.;
        }
    }
    let frame = if style == "parapetRib" { Mat::PAINT } else { Mat::STEEL };
    let picket = if style == "picketFence" { 0.045 } else { 0.028 };
    // Railings without panes or sheets. Their tubes stay, the bars and the posts are for near by.
    let railing = matches!(style, "bars" | "picketFence" | "pipeRail" | "twinRail" | "whiteRail");
    // From far off half as many bars, twice as wide.
    let bars = |b: &Batch, plain: bool| {
        let (pitch, picket) = if plain { (0.4, picket * 2.) } else { (if picket > 0.03 { 0.14 } else { 0.2 }, picket) };
        let picket = if back { -picket } else { picket };
        joints(pitch, &|d| {
            let rise = lift(d);
            for [y, h, u, v] in ribs {
                let low = x(d) + side * (u - 0.036);
                let high = x(d) + side * (v - 0.036);
                b.quad(
                    frame,
                    b.coord(d, low, *y + rise),
                    b.coord(d + picket, low, *y + rise),
                    b.coord(d + picket, high, *h + rise),
                    b.coord(d, high, *h + rise),
                    post,
                    1.,
                );
            }
        });
    };
    if !ribs.is_empty() && railing {
        thinned(b, [a, z], &x, THIN, |b| bars(b, false));
    }
    // Not where a post of the wall itself stands at the end already.
    let span = (run.last - run.first) / js::ceil((run.last - run.first) / pitch);
    let near = |d: f64| js::abs((d - run.first) / span - js::round((d - run.first) / span)) * span < 0.3;
    let alone: Vec<f64> = ends.iter().copied().filter(|d| !near(*d)).collect();
    #[cfg(test)]
    ends.iter().for_each(|d| super::cut_ends::note("wall", *d, x(*d)));
    let posts = |b: &Batch, plain: bool| {
        let stand = |d: f64| {
            if *cast {
                return b.box_(Mat::BASE, d, x(d), 1.18, 0.316, 1.87, 0.029, 0x767778);
            }
            let rise = lift(d);
            let mid = (knee + foot) / 2. + rise;
            // Wire fences on the EverLine hang between thin posts.
            let slim = match parapet {
                Some(_) if style.contains("Mesh") || style.contains("Fence") => 0.3,
                Some(_) => 0.55,
                None if style == "lattice" => 1.8,
                None if matches!(style, "barbFence" | "armMesh") => 0.4,
                None => 1.,
            };
            if plain {
                // The outline of the flanges.
                b.box_(frame, d, x(d), mid, 0.174 * slim + 0.025, knee - foot, 0.153 * slim, post);
            } else {
                b.box_(Mat::BASE, d, x(d), mid, 0.16 * slim, knee - foot, 0.103 * slim, post);
                for s in [-1., 1.] {
                    b.box_(frame, d, x(d) + s * 0.087 * slim, mid, 0.025, knee - foot, 0.153 * slim, post);
                }
                b.box_(Mat::STEEL, d, x(d), foot + 0.04 + rise, 0.255 * slim, 0.09, 0.26 * slim, 0x605e57);
            }
            if js::truthy(bend) {
                let lean = side * js::atan2(bend, top - knee);
                let (wide, deep) = if slim < 0.5 { (0.06, 0.05) } else { (0.185, 0.14) };
                let height = js::hypot(&[bend, top - knee]);
                // As dull as the post under it. A flat face of steel throws the headlamps back.
                let head = if WEB_LOOK { Mat::STEEL } else { Mat::BASE };
                b.box_r(head, d, x(d) - side * bend / 2., (knee + top) / 2. + rise, wide, height, deep, post, 0., 0., lean);
            }
        };
        joints(pitch, &stand);
        for &d in &alone {
            stand(d);
        }
    };
    if railing {
        return thinned(b, [a, z], &x, POSTS, |b| posts(b, false));
    }
    two_forms(b, [a, z], |b, plain| {
        if !ribs.is_empty() {
            bars(b, plain);
        }
        posts(b, plain);
    });
}

fn blades() -> Geometry {
    let rng = random(943.);
    let mut xyz: Vec<f64> = vec![];
    let mut colors: Vec<f64> = vec![];
    for i in 0..29 {
        let a = i as f64 * 2.4;
        let (s, c, r) = (js::sin(a), js::cos(a), 0.25 * rng.next());
        let (x, z) = (r * c, r * s);
        let h = 0.34 + rng.next() * 0.68;
        let w = 0.009 + rng.next() * 0.022;
        let lean = r + 0.06 + rng.next() * 0.28;
        let base = [x - w * s, 0., z + w * c];
        let edge = [x + w * s, 0., z - w * c];
        let mid = [x + c * lean * 0.3, h * 0.58, z + s * lean * 0.3];
        let tip = [x + c * lean + 0.095, h, z + s * lean];
        let back = [mid[0] + 1.28 * w * s, mid[1], mid[2] - 1.28 * w * c];
        for p in [base, edge, mid, edge, back, mid, mid, back, tip] {
            xyz.extend(p);
        }
        let tone = 0.52 + rng.next() * 0.7;
        for f in [0.21, 0.23, 0.89, 0.23, 0.89, 0.89, 0.89, 0.89, 1.72] {
            colors.extend([tone * f, tone * f, tone * f * 0.84]);
        }
    }
    Geometry::from_lists(&[], &xyz, None, None, Some(&colors)).compute_vertex_normals().bound()
}
static TUFT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(blades()));

// A tuft only spans a few pixels at distance. Cull the whole instanced
// group per streamed section without throwing away the shared geometry.
pub fn trim_grass(model: &mut Model) {
    let grass = |d: &Draw| matches!(&d.shape, Shape::Standard(g) if Arc::ptr_eq(g, &TUFT));
    // The web adds them again at the end of the group.
    model.draws.sort_by_key(grass);
    for draw in model.draws.iter_mut().filter(|d| grass(d)) {
        draw.cast_shadow = false;
        draw.range = draw.sphere.map(|s| Range { center: s.center, near: 0., far: 115., hysteresis: 0.1 });
    }
    // Dandelions and docks are smaller still.
    for draw in model.draws.iter_mut().filter(|d| d.material == super::flora::WEEDS) {
        draw.cast_shadow = false;
        draw.range = draw.sphere.map(|s| Range { center: s.center, near: 0., far: s.radius + 45., hysteresis: 0.1 });
    }
}
/// The same clump at a point of the map.
pub fn grass_tuft(b: &Batch, x: f64, y: f64, z: f64, height: f64, tone: f64, turn: f64) {
    if !b.kit.has(BLADE) {
        b.kit.set("blade", super::season::grass(Material { vertex_colors: true, roughness: 1., ..Material::standard() }));
    }
    let width = 0.25 + height * 1.5;
    let turn = *Quaternion::default().set_from_axis_angle(v3(0., 1., 0.), turn);
    let shade = tint(if tone < 0.2 { 0xad9054 } else { 0x73813b }, 0.7 + 0.45 * tone);
    b.add(&TUFT, BLADE, Matrix4::new().compose(v3(x, y - 0.025, z), turn, v3(width, height, width)), shade);
    wild(b, v3(x, y, z), width);
}
/// 풀 다발에서 가장 긴 잎이 뿌리에서 나가는 거리. 다발의 너비가 1이고, `blades`에서 0.822다.
const BLADES: f64 = 0.83;
/// 가장 넓은 잡초의 잎이 뿌리에서 나가는 거리. 구운 모형이 0.264 m이고 `wild`는 1.3배까지 키운다.
pub(crate) const WEED: f64 = 0.27 * 1.3;
pub fn grass_clump(b: &Batch, d: f64, x: f64, y: f64, height: f64, rng: &Random) {
    if !b.kit.has(BLADE) {
        b.kit.set("blade", super::season::grass(Material { vertex_colors: true, roughness: 1., ..Material::standard() }));
    }
    let width = 0.2 + height * 0.81;
    let shade = tint(if rng.next() < 0.21 { 0xad9054 } else { 0x73813b }, 0.62 + 0.49 * rng.next());
    let turn = rng.next() * 6.;
    if super::off_road::grows_in_road(&b.course, d, x, y) || grass_in_cases(&b.course, d, x, width * BLADES) {
        return;
    }
    // Nothing grows where the roads of other lines on the shared map converge.
    // A wide clump stays farther from the yard roads.
    let clear = js::max(1.88, 1.62 + width * 0.71);
    if b.course.line.shared && (on_neighbour(&b.course, d, x, y) || gyeongwon_extra(&b.course, d).iter().any(|r| js::abs(r - x) < clear)) {
        return;
    }
    let p = b.coord(d, x, 0.);
    if super::byeongjeom_dive::on_roof(&b.course, p.x, p.z, 0.) {
        return;
    }
    b.place_r(&TUFT, BLADE, d, x, y - 0.025, width, height, width, shade, turn, 0., 0.);
    if let Some((aside, along)) = [(0.3, 0.2), (-0.25, 0.3), (0.1, -0.35)].get((turn * 1000.) as usize % 3) {
        // 곁의 잡초는 다발의 뿌리에서 0.39 m까지 떨어져 나므로, 다발이 비킨 함 속에 저만 설 수 있다.
        let (d, x) = (d + along, x + aside * x.signum());
        if !grass_in_cases(&b.course, d, x, WEED) {
            wild(b, b.coord(d, x, y), width);
        }
    }
}
/// 풀 다발 여섯에 하나쯤 곁에 민들레나 소리쟁이가 난다. 자리에서 정하므로 다른 것의 난수는 그대로다.
fn wild(b: &Batch, p: Vector3, width: f64) {
    let n = js::floor(js::abs(p.x * 7.3 + p.z * 11.9)) as usize;
    if n % 6 == 0 && width < 0.9 {
        let kind = if n % 4 == 0 { "dandelion" } else { "weed" };
        super::flora::weed(b, kind, p, 0.8 + 0.1 * (n / 6 % 6) as f64, (n % 63) as f64 / 10., n / 6);
    }
}

/// Stretches of [a, z] without a surveyed wall, where the plain parapet stands.
pub fn bare_edges(c: &Course, a: f64, z: f64, side: f64) -> Vec<[f64; 2]> {
    edges_without(c, a, z, side, |_| true)
}
/// The same for the parapet of Incheon Line 2, which ends where a wall with a plinth of its own
/// begins. It goes on below a fence on the wall of a cutting, and before the grey wire, which
/// stands behind it (D0nF5q4J4-s 2925 s).
pub(super) fn slab_edges(c: &Course, a: f64, z: f64, side: f64) -> Vec<[f64; 2]> {
    if WEB_LOOK { vec![[a, z]] } else { edges_without(c, a, z, side, |r| r.style != "barbFence" && !stand(c, r).mounted) }
}
fn edges_without(c: &Course, a: f64, z: f64, side: f64, counts: impl Fn(&Barrier) -> bool) -> Vec<[f64; 2]> {
    let mut gaps = vec![];
    let mut from = a;
    let mut runs: Vec<Barrier> = barriers(c, a, z).into_iter().filter(|r| (!js::truthy(r.side) || r.side == side) && counts(r)).collect();
    js::sort_by(&mut runs, |p, q| p.first - q.first);
    for r in runs {
        if r.first - from > 0.05 {
            gaps.push([from, js::min(r.first, z)]);
        }
        from = js::max(from, r.last);
    }
    if z - from > 0.05 {
        gaps.push([from, z]);
    }
    gaps
}

/// River side of the Gyeongwon Line from Yongsan to Eungbong, and the right of
/// the single track from Byeongjeom to Seodongtan. t-geiZME6lo 171-246 s shows
/// weeds, large trees and a mesh fence there; the ends are timed to within 60 m.
pub fn scrub(c: &Course, d: f64, side: f64) -> bool {
    if !matches!(&*c.line.code, "Kc" | "K1D") {
        return false;
    }
    let p = c.before(d);
    let Some(q) = c.stations.get(p.index + 1) else { return false };
    let (from, to) = if c.dir > 0. { (p, q) } else { (q, p) };
    if c.line.code == "K1D" {
        let t = (d - from.d) / (to.d - from.d);
        return from.stop.name == "병점" && to.stop.name == "서동탄" && t > 0.38 && t < 0.7 && side * c.layout_sign(d) * c.dir > 0.;
    }
    side * c.layout_sign(d) * c.dir > 0. && scrub_leg(&from.stop.name, &to.stop.name)
}

#[cfg(test)]
thread_local! {
    /// The roots of the bushes on the banks, and how many were left out because the bank is
    /// too narrow for them. 울타리만 남기고 버리는 옆 노선의 묶음(`Batch::wire`)은 비탈도 관목도 그리지 않으므로 세지 않는다.
    pub(crate) static BUSHES: std::cell::RefCell<(Vec<[f64; 3]>, usize)> = const { std::cell::RefCell::new((Vec::new(), 0)) };
}
/// `verge(b, a, z, side, axis, deck = false)`.
pub fn verge(b: &Batch, a: f64, z: f64, side: f64, axis: Axis, deck: bool) -> bool {
    let c = &*b.course;
    let runs: Vec<Barrier> = barriers(c, a - 3., z + 3.).into_iter().filter(|run| !js::truthy(run.side) || run.side == side).collect();
    for run in &runs {
        if run.a < z && run.z > a {
            let part = Barrier { a: js::max(a, run.a), z: js::min(z, run.z), ..*run };
            for [a, z] in super::props::placing::platform::ends_decks::opened(c, side, [part.a, part.z]) {
                barrier(b, &Barrier { a, z, ..part }, side, axis, None);
            }
            super::props::placing::wall_door(b, &part, side);
            super::props::placing::wall_trough(b, &part, side);
        }
    }
    if deck {
        return runs.iter().any(|run| run.first <= a && run.last >= z);
    }
    let margin = gyeongui_margin(c, (a + z) / 2., side);
    if let Some(margin) = margin.as_ref().filter(|m| m.kind != "field") {
        gyeongui_bank(b, a, z, side, axis, margin);
        return true;
    }
    // The Gyeonggang Line has its own scrub on the ground (bank_scrub.rs).
    if c.line.code == "Kh" {
        return false;
    }
    // Brambles on the cut slope outside the fence. Leave access to the
    // drainage walk and avoid shrubs poking through acoustic glazing.
    // Sample in fixed slots from the same station in both directions.
    // A skipped plant must not shift all its neighbours when a section reloads.
    let p = c.before((a + z) / 2.);
    let q = &c.stations[p.index + 1];
    let north = match (p.stop.name.as_str(), q.stop.name.as_str()) {
        ("연천", "전곡") => Some(p),
        ("전곡", "연천") => Some(q),
        _ => None,
    };
    let land = verge_land(c);
    let origin = if c.dir > 0. { p.d } else { q.d };
    let bank = side * c.layout_sign((a + z) / 2.) * c.dir;
    let start = js::min((a - origin) * c.dir, (z - origin) * c.dir);
    let wild = scrub(c, (a + z) / 2., side);
    // A chain-link fence does not hide the bushes behind it.
    let hides = |r: &&Barrier| !open_fence(r.style);
    let finish = start + z - a;
    if b.kit.has(FOLIAGE) {
        let mut slot = (start / 2.1).floor();
        while slot * 2.1 < finish {
            let i = slot;
            slot += 1.;
            let rng = random(js::imul(js::to_int32(i), js::to_int32(2654435761.)) as f64 + bank * 981.);
            let s = (i + 0.1 + rng.next() * 0.8) * 2.1;
            let d = origin + c.dir * s;
            if d < a || d >= z || runs.iter().filter(hides).any(|r| d > r.first - 3. && d < r.last + 3.) {
                continue;
            }
            // The slope of a cutting has bushes of its own.
            if cut_at(c, d, side) {
                continue;
            }
            let f = north.map_or(0., |north| (d - north.d).abs() / (q.d - p.d));
            // Open views across the paddies between two denser patches.
            // 추정, 확인하지 못함.
            let dense = f > 0.24 && f < 0.43 || f > 0.8 && f < 0.91;
            // A margin that is left here is a field.
            let threshold = if wild {
                -1.1
            } else if dense {
                -0.5
            } else if margin.is_some() {
                0.83
            } else if north.is_some() {
                0.54
            } else {
                0.19
            };
            if js::sin(s * 0.066 + bank * 3.) + js::sin(s * 0.31 + bank) * 0.39 < rng.next() * 0.88 + threshold {
                continue;
            }
            let plant = |offset: f64, height: f64, width: f64| {
                // Same two straight grades as the open bank in way.ts.
                let y = if offset < 4.8 { -0.48 - (offset - 3.06) * 1.16 / 1.74 } else { -1.64 - (offset - 4.8) * 6.56 / 4.3 };
                let pt = b.coord(d, axis(d) + side * offset, y);
                let salt = rng.next() * 4294967296.;
                if land.as_ref().is_some_and(|land| !(land.planting_clear)(pt.x, pt.z, width)) || !off_bush(b, d, axis(d) + side * offset, side, width) {
                    return;
                }
                let Some(width) = bush_beside(c, d, axis(d) + side * offset, width) else { return };
                // Above a lower road the bank is narrower and leaves no root its ground.
                // It is drawn in pieces of up to 2.5 m, straight in between.
                if !WEB_LOOK && (shoulder_level(c, d - 2.5, d + 2.5, side, axis, offset) < y - AIR || !clear_of_stairs(c, d - 0.7, d + 0.7, side, axis, offset + width / 2.)) {
                    #[cfg(test)]
                    if b.wire.is_none() {
                        BUSHES.with_borrow_mut(|b| b.1 += 1);
                    }
                    return;
                }
                #[cfg(test)]
                if b.wire.is_none() {
                    BUSHES.with_borrow_mut(|b| b.0.push([pt.x, pt.y, pt.z]));
                }
                tree(b, pt.x, pt.y, pt.z, height, &random(salt), width, true);
            };
            plant(4.43 + rng.next() * 0.53, 1.6 + rng.next() * 1.92, 1.72 + rng.next() * 1.3);
            if (dense || wild) && rng.next() < 0.53 {
                plant(5.21 + rng.next() * 0.64, 3.2 + rng.next() * 2.3, 2.5 + rng.next() * 1.5);
            }
        }
    }
    let rng = random((a * 7919.).floor() + side * 377.);
    let mut d = a + rng.next();
    while d < z {
        let patch = (if wild { 0.72 } else { 0.49 }) + 0.26 * js::sin(d * 0.47 + side) + 0.31 * js::sin(d * 0.124 + side * 2.);
        if rng.next() <= patch {
            let wall = runs.iter().any(|r| d >= r.a && d <= r.z);
            let u = 2.97 + rng.next() * if wall { 0.13 } else { 0.72 };
            let height = 0.13 + patch * rng.next() * if wall { 0.16 } else { 0.66 };
            // 계단 때문에 접힌 비탈에는 뿌리 내릴 데가 없다. 난수는 그대로 세어 다른 풀이 옮겨 가지 않게 한다.
            let clump = |u: f64, y: f64, height: f64| {
                if clear_of_stairs(c, d - 0.2, d + 0.2, side, axis, u + 0.1) {
                    grass_clump(b, d, axis(d) + side * u, y, height, &rng);
                } else {
                    (0..3).for_each(|_| {
                        rng.next();
                    });
                }
            };
            clump(u, -0.48 - js::max(0., u - 3.06) * 0.67, height);
            if rng.next() < 0.44 {
                let inner = 1.99 + rng.next() * 0.29;
                clump(inner, -0.31 - (inner - 1.72) * 0.13 / 0.81, 0.09 + rng.next() * 0.18);
            }
        }
        d += (0.27 + rng.next() * 0.8) * if wild { 0.6 } else { 1. };
    }
    false
}
