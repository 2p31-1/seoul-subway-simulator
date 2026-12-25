//! Further stations of the national railway where the scene draws more roads than
//! the two running ones, or where these meet. All of them follow from the rules
//! alone: nobody has seen their signals in a photograph for this table. Stations
//! with cab signals and those without a second way in the scene are left out.
use super::table::{Basis, Road, Row, SAME, Use};
use crate::course::{Course, Platform};
use crate::scene::yeongdeungpo::{yeongdeungpo_layout, yeongdeungpo_sidings};

const fn rule(line: &'static str, name: &'static str) -> Row {
    Row { line, name, basis: Basis::Rule, calling: false }
}
pub const MORE: &[Row] = &[
    // The double road becomes a single one on one side or both.
    rule("K1", "연천"),
    rule("K1", "전곡"),
    rule("K1", "청산"),
    rule("K1", "소요산"),
    // Refuge roads on the outer faces of two islands.
    rule("K1", "동두천"),
    rule("K1", "동두천중앙"),
    rule("K1", "지행"),
    rule("K1", "덕정"),
    rule("K1", "양주"),
    rule("K1", "도봉산"),
    rule("K1", "창동"),
    // Two running roads at one island. The roads beside it are those of `Kc`.
    rule("K1", "회기"),
    // Nine platform roads, see `yeongdeungpo`.
    rule("K1", "영등포"),
    // Freight roads on both sides.
    rule("K1", "오류동"),
    // Two pairs of running roads. Only the land can bring sidings.
    rule("K1", "부평"),
    // The four roads of the Gyeongin Line become two.
    rule("K1", "동인천"),
    // South of Guro. The code K1 also covers K1S, K1D and K1G.
    rule("K1", "수원"),
    rule("K1", "병점"),
    rule("K1", "천안"),
    rule("K1", "아산"),
    rule("K1", "배방"),
    rule("K1", "온양온천"),
    rule("K1", "신창"),
    // Both lines call at the last four. Whichever owns the roads places them.
    rule("K4", "산본"),
    rule("K4", "상록수"),
    rule("K4", "한대앞"),
    rule("K4", "안산"),
    rule("K4", "신길온천"),
    rule("K4", "오이도"),
    rule("Kd", "한대앞"),
    rule("Kd", "안산"),
    rule("Kd", "신길온천"),
    rule("Kd", "오이도"),
    rule("Kd", "야목"),
    rule("Kd", "월곶"),
    rule("Kd", "인천논현"),
    rule("Kd", "남동인더스파크"),
    rule("Kd", "송도"),
    rule("Kc", "문산"),
    rule("Kc", "파주"),
    rule("Kc", "월롱"),
    rule("Kc", "금촌"),
    rule("Kc", "운정"),
    rule("Kc", "일산"),
    rule("Kc", "백마"),
    rule("Kc", "대곡"),
    rule("Kc", "능곡"),
    rule("Kc", "수색"),
    rule("KcS", "서울역"),
    rule("Kc", "서빙고"),
    rule("Kc", "왕십리"),
    // The mains run between the platform roads.
    rule("Kc", "중랑"),
    rule("Kc", "구리"),
    rule("Kc", "양정"),
    rule("Kc", "도농"),
    rule("Kc", "덕소"),
    rule("Kc", "팔당"),
    rule("Kc", "운길산"),
    rule("Kc", "양수"),
    rule("Kc", "신원"),
    rule("Kc", "국수"),
    rule("Kc", "아신"),
    rule("Kc", "양평"),
    rule("Kc", "원덕"),
    rule("Kc", "용문"),
    // One platform road, from the crossover 430 m short of it.
    rule("Kc", "지평"),
    // On the tracks of the Gyeongui-Jungang line.
    rule("Kf", "회기"),
    rule("Kf", "중랑"),
    rule("Kf", "퇴계원"),
    rule("Kf", "사릉"),
    rule("Kf", "평내호평"),
    rule("Kf", "마석"),
    rule("Kf", "대성리"),
    rule("Kf", "청평"),
    rule("Kf", "가평"),
    rule("Kf", "강촌"),
    rule("Kf", "김유정"),
    rule("Kf", "춘천"),
    rule("Kh", "곤지암"),
    rule("Kh", "부발"),
    rule("Kh", "여주"),
];

/// Directions of the platform roads 1 to 9 of `yeongdeungpo_layout`: local, express
/// and main up and down, as `map/l1.rs` and `yeongdeungpo_axis` run their trains.
/// The shuttle to Gwangmyeong turns back on 5.
const YEONGDEUNGPO: [Use; 9] =
    [Use::Run(-1.), Use::Run(1.), Use::Run(-1.), Use::Run(1.), Use::Both, Use::Run(-1.), Use::Run(-1.), Use::Run(1.), Use::Run(1.)];
/// Roads 5, 6 and 9 leave the mains at the ends of the station.
const LOOPS: [usize; 3] = [4, 5, 8];
/// The roads of Yeongdeungpo in a cross section, as far as its yard is modelled.
pub fn yeongdeungpo(c: &Course, st: &Platform, d: f64) -> Option<Vec<Road>> {
    if st.stop.code != "139" || !c.line.code.starts_with("K1") || (d - st.d).abs() >= 475. {
        return None;
    }
    let mut out: Vec<Road> = vec![];
    let mut push = |road: Road| {
        if road.x.is_finite() && !out.iter().any(|r| (r.x - road.x).abs() < SAME) {
            out.push(road);
        }
    };
    for (i, (x, way)) in yeongdeungpo_layout(c, st, d).into_iter().zip(YEONGDEUNGPO).enumerate() {
        let used = if let Use::Run(way) = way { Use::Run(way * c.dir) } else { way };
        push(Road { x, used, number: Some(i as u8 + 1), main: !LOOPS.contains(&i) });
    }
    for x in yeongdeungpo_sidings(c, st, d) {
        push(Road { x, used: Use::Yard, number: None, main: false });
    }
    Some(out)
}
