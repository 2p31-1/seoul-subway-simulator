//! Portals of the four Gyeongbu roads from Byeongjeom to Cheonan: laced masts under a truss with
//! square frames for the feeders on it, as north of Byeongjeom. Photographs at
//! Sema (52912), Songtan (19089), Pyeongtaek (25519), Jiksan (18860) and Cheonan (26866), and
//! the cab films ABSAeSrvsG8 2373-2379 s and t-geiZME6lo 75-90 s at Byeongjeom. They show the ends
//! of the platforms. The way between the stations is taken to be the same.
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
