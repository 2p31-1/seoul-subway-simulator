//! Portals of the four Gyeongbu roads from Byeongjeom to Cheonan: laced masts under a truss with
//! square frames for the feeders on it, as north of Byeongjeom. Photographs at
//! Sema (52912), Songtan (19089), Pyeongtaek (25519), Jiksan (18860) and Cheonan (26866), and
//! the cab films ABSAeSrvsG8 2373-2379 s and t-geiZME6lo 75-90 s at Byeongjeom. They show the ends
//! of the platforms. The way between the stations is taken to be the same.
//!
//! 남영에서 구로까지도 앵글을 엮은 기둥에 트러스 빔이 걸리고, 빔 위의 네모난 틀이 급전선을 든다. 용산(25746, 25849),
//! 노량진(26717), 대방(26039), 신길(27302), 영등포(27380), 구로(27484, 2024년)의 사진이다. 그 사이는 같다고 추정했다.
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;

/// Middles of the road bridges and footbridges over the line, in the metres of the street map.
#[rustfmt::skip]
const ROADS_OVER: [[f64; 2]; 36] = [
    [4754., 39548.], [5117., 40435.], [6368., 42654.], [7747., 47742.], [7613., 49151.], [7511., 50175.],
    [7196., 52558.], [6967., 53222.], [6741., 54035.], [6764., 54541.], [6777., 54774.], [6761., 55038.],
    [6669., 56083.], [7031., 57892.], [7386., 58176.], [8015., 58934.], [8108., 59929.], [8125., 60114.],
    [8163., 60555.], [8348., 62290.], [9795., 64230.], [10515., 65176.], [12760., 68128.], [13016., 69492.],
    [13083., 70695.], [13139., 71640.], [13198., 72661.], [13418., 73830.], [13772., 74763.], [14495., 76672.],
    [14920., 78219.], [15078., 80702.], [15121., 81117.], [15141., 81406.], [15159., 82251.], [15065., 82954.],
];
/// A deck may lie as low as 6.85 m over the rails, under the heads of the laced masts. Two spans
/// either way keep the lower masts, as in `catenary_types.rs`.
const CLEAR: f64 = 70.;

/// 이 표의 길이 선로 위를 지나는 곳. 낮은 전주가 선다.
pub(super) fn under_road(c: &Course, d: f64) -> bool {
    let p = c.frame(d);
    ROADS_OVER.iter().any(|[x, z]| js::hypot(&[p.x - x, p.z - z]) < CLEAR)
}

/// 남영에서 구로까지 선로 위를 지나는 도로, 보도교, 역사, 고가와 대방 지하도의 자리(지도의 미터).
/// 지도에서 본선과 만나는 점을 40 m 안에서 묶었다.
#[rustfmt::skip]
const SEOUL_ROADS_OVER: [[f64; 2]; 40] = [
    [-616., 3262.], [-764., 3572.], [-776., 3640.], [-1063., 3897.], [-1115., 3928.], [-1026., 3936.], [-1211., 4039.], [-1263., 4086.],
    [-1179., 4074.], [-1305., 4147.], [-1231., 4121.], [-1785., 4568.], [-1406., 4788.], [-2920., 5709.], [-3118., 5735.], [-3075., 5754.],
    [-4338., 5812.], [-4422., 5838.], [-4505., 5865.], [-4588., 5872.], [-5358., 5438.], [-5413., 5428.], [-6303., 5660.], [-6398., 5664.],
    [-6440., 5674.], [-6569., 5772.], [-7062., 6024.], [-7532., 6274.], [-7633., 6330.], [-7663., 6318.], [-8439., 6928.], [-8505., 7071.],
    [-8536., 7053.], [-8753., 7262.], [-8779., 7319.], [-8775., 7378.], [-8798., 7430.], [-8814., 7550.], [-8748., 7622.], [-8703., 7740.],
];
/// 남영에서 구로까지 앵글 기둥의 문형이 서는 곳. 승강장 옆과 위의 자리에서는 낮은 전주를 둔다.
pub(super) fn seoul_portals(c: &Course, d: f64) -> bool {
    if WEB_LOOK || !c.line.code.starts_with("K1") || !matches!(&*c.nearest(d).stop.code, "134" | "135" | "136" | "137" | "138" | "139" | "140" | "141") {
        return false;
    }
    let p = c.frame(d);
    SEOUL_ROADS_OVER.iter().all(|[x, z]| js::hypot(&[p.x - x, p.z - z]) >= CLEAR)
}
/// 약 4 m 떨어진 두 선로 사이에 빔에서 기둥 하나를 내려 양쪽으로 팔을 뻗는 곳. 용산(25746), 노량진(26717), 영등포(24545),
/// 신도림(24837), 안양(26864), 금정(25863), 수원(26378)에서 보인다. 그 사이의 역은 같다고 추정했다.
pub(super) fn drop_posts(c: &Course, d: f64) -> bool {
    if WEB_LOOK || !c.line.code.starts_with("K1") {
        return false;
    }
    let id = &*c.nearest(d).stop.code;
    let number = |from: &str| id.strip_prefix(from).filter(|n| n.len() == 3).and_then(|n| n.parse::<u32>().ok());
    number("").is_some_and(|n| (134..=141).contains(&n)) || number("P").is_some_and(|n| (142..=156).contains(&n))
}

/// Whether the open line at `d` has these portals. Neither the branch to Seodongtan nor the
/// Janghang line past Cheonan has them.
pub fn laced_portals(c: &Course, d: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    let st = c.nearest(d);
    // Lines run from Seoul in the order of their stops.
    let north = (d - st.d) * c.dir <= 0.;
    let here = match st.stop.code.as_str() {
        "P157" => north || c.line.code == "K1S",
        "P158" | "P159" | "P160" | "P161" | "P162" | "P163" | "P164" | "P165" | "P166" | "P167" | "P168" => true,
        "P169" => north,
        _ => false,
    };
    here && !under_road(c, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::catenary::supports;
    use crate::scene::catenary_types::{SupportType, support_type};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// 남영에서 구로까지 역 밖의 전주는 두 방향 모두 문형이고, 위로 길이 지나는 자리에서는 낮은 전주다.
    #[test]
    fn portals_stand_from_namyeong_to_guro_but_under_the_roads() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for line in ["K1", "K1S"] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
                let (a, z) = (js::min(at("134"), at("141")), js::max(at("134"), at("141")));
                let mut count = [0_usize; 2];
                supports(a, z, |d, _| {
                    let kind = support_type(&c, d);
                    let p = c.frame(d);
                    let away = SEOUL_ROADS_OVER.iter().map(|[x, z]| js::hypot(&[p.x - x, p.z - z])).fold(f64::INFINITY, js::min);
                    count[usize::from(kind == SupportType::Crossbeam)] += 1;
                    if away < CLEAR && kind == SupportType::Crossbeam {
                        wrong.push(format!("{line} {dir:+} {d:.0} under a road"));
                    }
                });
                println!("{line} {dir:+} {} of {} masts are portals", count[1], count[0] + count[1]);
                if count[1] < 20 {
                    wrong.push(format!("{line} {dir:+} only {count:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Masts from Byeongjeom to Cheonan are laced for the trains of both directions, but for
    /// those by the roads over the line and those at the platforms. Past Cheonan they are not.
    #[test]
    fn laced_portals_stand_from_byeongjeom_to_cheonan() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0. { 0 } else { data.route("K1S").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1S", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let (a, z) = (js::min(at("P157"), at("P169")), js::max(at("P157"), at("P169")));
            let mut masts: Vec<(f64, SupportType)> = vec![];
            supports(a, z, |d, _| masts.push((d, support_type(&c, d))));
            // The first road of the table lies 380 m north of the platforms of Byeongjeom.
            let mut around: Vec<(f64, SupportType)> = vec![];
            supports(a - 500., z + 500., |d, _| around.push((d, support_type(&c, d))));
            let laced = masts.iter().filter(|m| m.1 == SupportType::Crossbeam).count();
            println!("{dir:+} {laced} of {} masts are laced", masts.len());
            if laced * 2 < masts.len() {
                wrong.push(format!("{dir:+} only {laced} of {} masts", masts.len()));
            }
            for [x, z] in ROADS_OVER {
                let away = |d: f64| js::hypot(&[c.frame(d).x - x, c.frame(d).z - z]);
                let near: Vec<_> = around.iter().filter(|m| away(m.0) < 45.).collect();
                if near.is_empty() || near.iter().any(|m| m.1 == SupportType::Crossbeam) {
                    wrong.push(format!("{dir:+} the road at {x} {z}: {near:?}"));
                }
            }
            let next = (at("P169") + at("P170")) / 2.;
            let past: Vec<_> = (-10_i32..=10).map(|i| support_type(&c, next + f64::from(i) * 25.)).collect();
            if past.contains(&SupportType::Crossbeam) {
                wrong.push(format!("{dir:+} past Cheonan: {past:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
