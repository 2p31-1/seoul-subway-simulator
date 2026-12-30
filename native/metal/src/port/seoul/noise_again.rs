//! Railings of the Gyeongchun Line that the tables of the web have as three tubes
//! or not at all, and high walls that they leave out, looked at again in the cab film
//! xd6NO3G6Lh8. The ends come from the seconds of the film and may be some 60 m off.
//! Fences beside other lines, which the tables leave out, stand here too.
use super::noise::{NoiseRun, Run};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::WEB_LOOK;
use crate::scene::wayside::cross_section;

/// Between Sinnae and Pyeongnae Hopyeong two tubes run over upright bars (2109-2118,
/// 2145, 2208, 2220, 2250-2256, 2283-2289, 2355, 2412-2424, 2460, 2505 and 2664-2676 s).
const BARRED: [(&str, &str); 6] =
    [("신내", "갈매"), ("갈매", "별내"), ("별내", "퇴계원"), ("퇴계원", "사릉"), ("사릉", "금곡"), ("금곡", "평내호평")];
/// These begin where the film shows one tube only (2547-2556 s) or a net (2691 s).
const OTHERWISE: [(&str, f64); 2] = [("갈매", 0.079), ("신내", 0.039)];

/// The walls between Mangu and the bore as the film has them, 2757-2802 s.
fn far_wall(style: &'static str) -> &'static str {
    match style {
        "meadow" => "greenPier",
        "ribBeige" => "stainWall",
        _ => style,
    }
}
/// Where the high wall before Hoegi comes down to the low one by the platforms.
const TALL: f64 = 0.905;

/// The runs of the tables between two stations, `from` being nearer to Seoul.
pub(super) fn again(line: &str, from: &str, to: &str, runs: Vec<Run>) -> Vec<Run> {
    if !matches!(line, "Kf" | "KfG" | "Kc") {
        let mut runs = runs;
        // The tables have the net past Sejongdaewangneung, of the same seconds, as a glazed wall.
        if (line, from, to) == ("Kh", "세종대왕릉", "여주") {
            runs.retain(|r| r.3 != "glass");
        }
        return [runs, fences(line, from, to).to_vec()].concat();
    }
    let mut out = vec![];
    for run in runs {
        let (first, last, side, style) = run;
        match (from, to) {
            // The bridge over Jungnangcheon: black crosses towards the river's mouth, a
            // plain low wall on the other side (3063 and 3066 s).
            ("회기", "중랑") if style == "pipeRail" && side == 0. => {
                out.extend([(first, last, 1., "crossRail"), (first, last, -1., "parapet")]);
            }
            // The table has one low wall from the platforms of Hoegi to the bridge. It is as high
            // as the portals of the masts from 3129 s on.
            ("청량리", "회기") if style == "ribWall" => out.extend([(first, TALL, side, "tallRib"), (TALL, last, side, style)]),
            // The tables have these two or three metres lower, right behind the masts.
            ("망우", "신내") if style == "pale" => out.extend([(first, 0.32, side, "palePier"), (0.32, last, side, "paleTall")]),
            ("망우", "신내") => out.push((first, last, side, far_wall(style))),
            // The bridge beyond Gangchon: arcs up to the bore on both sides, with glass on green
            // boards nearer to the platforms (567 and 570 s). The ends are estimates.
            ("강촌", "김유정") if style == "mintGlass" => {
                out.extend([(first, 0.0325, -1., style), (0.0325, 0.065, -1., "waveRail")]);
                out.extend([(first, 0.0465, 1., style), (0.0465, 0.065, 1., "waveRail")]);
            }
            // Between the first two bores: a green cap over glass on both sides (492 s), then the
            // pale balustrade on the left alone (495 s). Where they meet is an estimate.
            ("강촌", "김유정") if style == "balustrade" => {
                out.extend([(first, 0.49, -1., style), (0.49, last, -1., "capGlass"), (0.494, last, 1., "capGlass")]);
            }
            // Beside the bore towards Gangchon glass stands on the hill side (699 s), and the
            // arcs begin behind it (702 s). Its ends are estimates.
            ("백양리", "강촌") if style == "waveRail" && side == 0. => {
                out.extend([(first, last, -1., style), (first, 0.19, 1., style), (0.19, 0.205, 1., "mintGlass")]);
            }
            // The boards on the left end on the bridge, and tubes go on (1269, 1272, 1275 s).
            ("청평", "상천") if style == "greenRail" => {
                out.extend([(0.811, 0.8395, side, "pipeRail"), (0.8395, last, side, style)]);
            }
            pair if style == "pipeRail" && line != "Kc" && BARRED.contains(&pair) && !OTHERWISE.contains(&(from, first)) => {
                out.push((first, last, side, "barRail"));
            }
            // These stand beyond the road beside the line, not at the track (Xh5pBU8MKYw
            // 140-150 and 220 s). The first ends before a side road at either end.
            ("용산", "이촌") if style == "mint" => out.push((0.904, 0.952, side, "roadScreen")),
            ("이촌", "서빙고") if style == "concrete" => out.push((first, last, side, "roadWhite")),
            // The wall of the riverside road (450, 455 s). It ends where the road on the map
            // draws away from the line.
            ("서빙고", "한남") if style == "concrete" => out.push((first, 0.823, side, "roadHold")),
            _ => out.push(run),
        }
    }
    match (from, to) {
        // Grey bars between square posts, 2355 s.
        ("퇴계원", "사릉") if line != "Kc" => out.push((0.833, 0.862, -1., "bars")),
        // Upright ribs on a high retaining wall, on the left of a train to Seoul on either
        // side of the road bridge and beyond a siding: 3151-3163 and 3167-3178 s.
        // Between the siding and the bridge at 3141 s bushes hang over a lower wall: 3144-3149 s.
        ("청량리", "회기") => out.extend([(0.325, 0.455, 1., "cutRib"), (0.49, 0.635, 1., "cutRib"), (0.642, 0.785, 1., "ivyCut")]),
        // The trains from Gwangun University come onto the road of the others some 300 m before
        // Sangbong, beside the wall that the tables give to those from Jungnang only.
        ("광운대", "상봉") if line == "KfG" => out.push((0.929, 0.977, -1., "rainbow")),
        // The wall south of the Jungang Line, seen across its tracks at 2751-2790 s. A train
        // hides what lies farther east.
        ("망우", "양원") if line == "Kc" => out.push((0.32, 0.67, 1., "ribWall")),
        // The wall goes on past the overgrown screen, farther out and with bare patches
        // (Xh5pBU8MKYw 95 s). It begins behind the end of the screen. The places are estimates.
        ("용산", "이촌") if line == "Kc" => out.extend([
            (0.5863, 0.6005, 1., "patchIvy"),
            (0.6005, 0.6025, 1., "patchHalf"),
            (0.6025, 0.6066, 1., "patchIvy"),
            (0.6066, 0.6087, 1., "patchBare"),
            (0.6087, 0.626, 1., "patchIvy"),
        ]),
        // 응봉 쪽 북쪽의 은회색 틀에 맑은 판을 끼운 벽(28832). 쪽과 두 끝은 추정이다.
        ("옥수", "응봉") if line == "Kc" => out.push((0.7, 0.93, -1., "upright")),
        // Painted boards go on where the overgrown wall ends (235 s). Their length is an estimate.
        ("이촌", "서빙고") if line == "Kc" => out.push((0.235, 0.262, 1., "paintBands")),
        _ => {}
    }
    if line != "Kc" {
        out.extend(fences("Kf", from, to));
    }
    out
}

/// Fences seen beside other lines. The ends are read from the seconds of the films, est.
#[rustfmt::skip]
fn fences(line: &str, from: &str, to: &str) -> &'static [Run] {
    match (line, from, to) {
        // White pickets on the parapet beside the road, opposite the green net:
        // Jt-wJk5vgaQ 1746-1761 s and RPyeaOIIqRE 78-90 s.
        // Both sides go on to the hall at either end of the station: RPyeaOIIqRE 90 s,
        // Jt-wJk5vgaQ 1689-1695 s and photo 25478.
        ("Kk", "기흥", "강남대") => {
            &[(0.775, 0.952, -1., "picketFence"), (0.952, 1., -1., "picketFence"), (0.952, 1., 1., "parapetMesh")]
        }
        ("Kk", "강남대", "지석") => &[(0., 0.05, -1., "picketFence"), (0., 0.06, 1., "parapetMesh")],
        // Grey wire with leaning arms behind the parapet, D0nF5q4J4-s 2925 s.
        ("Kb", "남동구청", "인천대공원") => &[(0.53, 0.556, 1., "barbFence")],
        // The same on the left and green net on the right up to the bore, 3048 s.
        ("Kb", "인천대공원", "운연") => &[(0.245, 0.275, -1., "barbFence"), (0.245, 0.275, 1., "wireFence")],
        // Green net beyond the ends of the platforms, on the east side to the north and on
        // the west side to the south (photos 28713, 28714 and 28756). By the gauge of the rails
        // it stands 6.2 to 7.7 m from the track. The length is an estimate.
        ("K1" | "K1S", "전곡", "연천") => &[(0., 0.0266, 1., "farFence")],
        ("K1" | "K1S", "전곡", "청산") => &[(0., 0.069, 1., "farFence")],
        // Pale sheets with grey ones among them, outside the road to Seoul before the
        // platforms (photo 2535). It shows some 200 m, with a gap at a mast.
        ("K1S" | "K1D", "의왕", "성균관대") => &[(0.905, 0.935, 1., "patchTall"), (0.9405, 1., 1., "patchTall")],
        // Green mesh outside the outer tracks of Geomam: beyond both sides at the end towards
        // Seoul (27891, 42426; the tables have the north side) and on the side of the
        // expressway at the other end (42406). The lengths are estimates.
        ("Ke", "계양", "검암") => &[(0.96, 1., -1., "lowFence")],
        ("Ke", "검암", "청라국제도시") => &[(0., 0.045, 1., "lowFence")],
        // The same between the track and the expressway before Yeongjong (44510, 44524).
        ("Ke", "청라국제도시", "영종") => &[(0.978, 1., -1., "lowFence")],
        // Looking back from the platforms of Jeongwang: dark ribbed boards beyond the road to
        // Oido, low pale ones beyond the other (55816). The lengths are estimates.
        ("K4" | "Kd", "신길온천", "정왕") => &[(0.93, 1., -1., "darkRib"), (0.93, 1., 1., "low")],
        // Beside the Gyeongchun Line, after xd6NO3G6Lh8. Wire on the hill side before the bore at
        // 1287 s, and low boards across bare ground at 1233 s.
        ("Kf", "청평", "상천") => &[(0.74, 0.756, -1., "paleNet")],
        ("Kf", "상천", "가평") => &[(0.045, 0.072, -1., "fieldWall")],
        // The tables have the fence on the other side of the bank, 1689 s.
        ("Kf", "마석", "대성리") => &[(0.3354, 0.355, -1., "lowFence")],
        // Green net on both sides between the platforms and the bore, 840 s.
        ("Kf", "굴봉산", "백양리") => &[(0., 0.066, -1., "greenFence"), (0., 0.066, 1., "greenFence")],
        // Beside the Gyeonggang Line, after y1SC3C0GhiI at 861, 2007, 2541 and 2793-2811 s. The
        // first goes on to the hood of the tunnel (60808).
        ("Kh", "경기광주", "초월") => &[(0.0894, 0.128, 1., "bankNet")],
        ("Kh", "신둔도예촌", "이천") => &[(0.866, 0.888, 1., "postFence")],
        // Measured between the orange arch (2505 s) and the bridge over the line at 2589 s.
        ("Kh", "부발", "세종대왕릉") => &[(0.5141, 0.5197, -1., "postFence")],
        // Measured back from the road boxes 900 and 1150 m on, by the width of their mouths. The
        // nets are in every frame from 2793 to 2805 s, the left one to 2811 s.
        ("Kh", "세종대왕릉", "여주") => &[
            (0.0627, 0.0927, 1., "bankNet"),
            (0.0927, 0.1239, 1., "bankNet"),
            (0.0627, 0.0927, -1., "farFence"),
            (0.0927, 0.1239, -1., "farFence"),
            (0.1239, 0.1558, -1., "farFence"),
        ],
        // 지축에서 구파발 쪽으로 양쪽의 가로 골 판벽(55385, 25662). 먼 쪽 끝은 추정이다.
        ("K3", "지축", "구파발") => &[(0., 0.2, 0., "ribCast")],
        // Grey wire under one tube beside the footpath from the house of Banwol to the bore, on
        // the side of the house (photos 46572, 46578 to 46580).
        ("K4", "반월", "상록수") => &[(0., 0.044, -1., "paleNet")],
        // Green screens on the viaduct from the west end of the platforms of Soraepogu, on the
        // side of exit 2 (photos 24751 and 26492). The other side is not seen.
        // Where they end is an estimate.
        ("Kd", "소래포구", "인천논현") => &[(0., 0.26, 1., "limeGreen")],
        // Green mesh behind the kerb on both sides of the bank, from the points of Yamok
        // towards Sari (photos 28746, 28787 and 28811; 9Ea7jFvnkZQ 66 s has the same view).
        // It runs on past several masts there. Both ends are estimates, short of the viaduct.
        ("Kd", "야목", "사리") => &[(0.052, 0.091, -1., "greenFence"), (0.052, 0.091, 1., "greenFence")],
        _ => &[],
    }
}

/// The grey sheet fence with creepers between the end of the depot and Jungnangcheon, on the
/// left of a train to Seongsu: 0bzcHL8UghU 177 s, after the wagons of the yard at 174 s and
/// before the river at 183 s. The film runs fast, so its ends are those of the map: the head of
/// the viaduct (way 619733912) and the first points of the yard.
const YONGDAP: [[f64; 2]; 2] = [[6645.0, 1396.0], [6657.7, 1332.4]];
/// Rows of the tables whose shares of the way lead to other places than the walls, or to two
/// places where the two roads are not equally long: line, first station, style, start, and both
/// ends on the map, beside the road down the line.
type Placed = (&'static str, &'static str, &'static str, f64, [[f64; 2]; 2]);
const PLACED: [Placed; 17] = [
    // From the seconds of anhTnCuVjEA (photos 10628 to 10660) and of 0bzcHL8UghU, set by
    // Gwangnaru-ro, the expressway and the houses beside the line on the map. The tables have
    // these four some 200 m nearer to Yongdap, over that road and the river. 8 to 25 m off.
    ("K2S", "성수", "parapet", 0.21, [[6439.6, 2078.9], [6451.4, 2020.5]]),
    ("K2S", "성수", "precast", 0.33, [[6451.4, 2020.5], [6500.2, 1865.0]]),
    ("K2S", "성수", "parapet", 0.43, [[6500.2, 1865.0], [6531.0, 1765.7]]),
    ("K2S", "성수", "louver", 0.34, [[6460.4, 1990.8], [6497.5, 1873.6]]),
    // The rest stay where the trains down the line have them. No photograph at hand sets them.
    ("K2S", "성수", "glass", 0.06, [[6691.1, 2288.5], [6608.4, 2258.2]]),
    ("K2S", "성수", "charcoal", 0.79, [[6609.7, 860.5], [6484.2, 536.1]]),
    // Beside the depot, after 0bzcHL8UghU 111-126 s. The sheets end where the leads of the depot
    // are 5 to 8 m from the line on the map, 241 m from the middle of a train at Sindap, and the
    // stained wall of `PINNED` begins. The film has that some 310 m (276 to 332) from where its
    // train stood. The kerb would lie across a side track nearer to Sindap, so
    // it ends before that track, est. The masonry and the start of the sheets stay as they were.
    ("K2S", "용답", "curb", 0.07, [[6402.6, 326.2], [6316.5, 125.1]]),
    ("K2S", "용답", "greyTall", 0.72, [[6206.7, -198.5], [6146.4, -356.7]]),
    ("K2S", "용답", "masonry", 0.86, [[6146.4, -356.7], [6113.8, -413.0]]),
    ("K1S", "서정리", "grey", 0.28, [[6889.5, 57778.5], [7747.8, 58461.8]]),
    ("K1S", "서정리", "glass", 0.19, [[6623.5, 57449.3], [7410.9, 58195.8]]),
    ("K1S", "두정", "grey", 0.12, [[15149.9, 81544.7], [15113.6, 82405.0]]),
    // The trains to Seoul stop 134 m farther west at Mangu. By the mouth of the bore (2748 s of
    // xd6NO3G6Lh8) the shares of these are right for the trains to Chuncheon.
    ("Kf", "망우", "greenMesh", 0.163, [[10396.5, -3882.2], [10501.9, -3917.8]]),
    ("Kf", "망우", "greenPier", 0.219, [[10501.9, -3917.8], [10630.6, -3976.3]]),
    ("Kf", "망우", "palePier", 0.29, [[10630.6, -3976.3], [10681.8, -4000.4]]),
    ("Kf", "망우", "paleTall", 0.32, [[10681.8, -4000.4], [10900.3, -4132.0]]),
    ("Kf", "망우", "stainWall", 0.447, [[10900.3, -4132.0], [10999.1, -4243.5]]),
];
/// The shares of the way count from the middle of the platforms. The two trains stop at opposite
/// ends of Byeollae, 156 m apart, so its walls would stand in two places. The middle is that of
/// the platforms on the map (ways 623035254 and 623035255). The road bridge over the line, 2487 s
/// of xd6NO3G6Lh8, agrees with it.
pub(super) fn middle(c: &Course, p: &Platform) -> Option<f64> {
    let here = !WEB_LOOK && matches!(&*c.line.code, "Kf" | "KfG") && p.stop.code == "P124";
    here.then(|| cross_section(c, 13223.6, -8474.0, p.d).0)
}
/// Where such a row lies on a course. `at` gives the distance of a share of the way.
pub(super) fn placed(c: &Course, from: &str, style: &str, row: [f64; 2], at: &dyn Fn(f64) -> f64) -> Option<[f64; 2]> {
    if WEB_LOOK {
        return None;
    }
    // The trains from Gwangun University run beside the same walls.
    let line = if c.line.code == "KfG" { "Kf" } else { &*c.line.code };
    let find = |p: &&Placed| (p.0, p.1, p.2, p.3) == (line, from, style, row[0]);
    let ends = PLACED.iter().find(find)?.4;
    let [a, z] = [0, 1].map(|i| cross_section(c, ends[i][0], ends[i][1], at(row[i])).0);
    Some([js::min(a, z), js::max(a, z)])
}

/// From the end of the platforms of Oido towards Jeongwang: a wall under the hill to the north
/// (26463, 28901) and creeper over a fence to the south (25681). The two trains of Line 4 stop
/// 190 m apart there. By their stops on the map the platforms end some 30 m before these begin.
/// The lengths are estimates.
const HILL: [[f64; 2]; 2] = [[-21266.9, 22948.0], [-21196.6, 22775.0]];
const CREEPER: [[f64; 2]; 2] = [[-21281.4, 22948.0], [-21231.9, 22775.0]];
/// The stained retaining wall under the depot, from its end towards Yongdap to the sheets. In
/// the film it goes on to some 480 m (460 to 499) from where the train stood at Sindap. Here it
/// stops 359 m from the middle of a train there, before a side track 3.6 m from the line, so that
/// end is an estimate. See `yongdap_bank.rs`.
const YARD_WALL: [[f64; 2]; 2] = [[6227.1, -82.7], [6206.7, -198.5]];
struct Pinned {
    lines: &'static [&'static str],
    /// The search begins halfway between them.
    near: [&'static str; 2],
    ends: [[f64; 2]; 2],
    /// 1 on the right of the trains down the line.
    side: f64,
    style: &'static str,
}
const PINNED: [Pinned; 4] = [
    Pinned { lines: &["K2S"], near: ["성수", "용답"], ends: YONGDAP, side: 1., style: "greyFold" },
    Pinned { lines: &["K2S"], near: ["용답", "신답"], ends: YARD_WALL, side: 1., style: "yardWall" },
    Pinned { lines: &["K4", "Kd"], near: ["오이도", "오이도"], ends: HILL, side: 1., style: "hillWall" },
    Pinned { lines: &["K4", "Kd"], near: ["오이도", "오이도"], ends: CREEPER, side: -1., style: "ivyBank" },
];
/// `false` leaves out the wall of the yard between Yongdap and Sindap, with the earth behind it.
/// The other rows put right where a wall stands or which one it is, so they always count.
const YARD: bool = true;
/// Runs between two points of the map.
pub(super) fn pinned(c: &Course) -> Vec<NoiseRun> {
    let place = |row: &Pinned| {
        let [p, q] = row.near.map(|name| c.stations.iter().find(|s| s.stop.name == name));
        let near = (p?.d + q?.d) / 2.;
        let [a, z] = row.ends.map(|[x, z]| cross_section(c, x, z, near).0);
        let side = row.side * c.dir * c.layout_sign((a + z) / 2.);
        Some(NoiseRun { first: js::max(0., js::min(a, z)), last: js::max(a, z), side, style: row.style })
    };
    let shown = |row: &&Pinned| YARD || row.style != "yardWall";
    PINNED.iter().filter(shown).filter(|row| row.lines.contains(&&*c.line.code)).filter_map(place).collect()
}

#[cfg(test)]
mod tests {
    use super::super::noise::find;
    use super::YONGDAP;
    use crate::course::Course;
    use crate::material::WEB_LOOK;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::Barrier;
    use crate::scene::verge::nearest_face;
    use crate::scene::verge::walls;
    use crate::scene::way::outer_axis;
    use crate::scene::wayside::cross_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// The louvres before Byeollae stand in one place for the trains of both directions.
    #[test]
    fn walls_by_byeollae_stand_in_one_place() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let [there, back] = [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { data.route("Kf").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kf", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let runs = find(&c, &|_, _| &[], true);
            let run = runs.iter().find(|r| r.style == "louverMesh").unwrap();
            let p = c.frame((run.first + run.last) / 2.);
            (p.x, p.z)
        });
        let apart = (there.0 - back.0).hypot(there.1 - back.1);
        assert!(apart < 20., "{apart:.0} m");
    }

    /// Trains of both directions find the same railings on the same sides, clear of
    /// every train, and no other line changes.
    #[test]
    fn railings_seen_again_on_the_gyeongchun_line() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut long: Vec<Vec<f64>> = vec![];
        for (line, dir) in ["Kf", "KfG", "Kc", "K8", "K3"].into_iter().flat_map(|line| [(line, 1.), (line, -1.)]) {
            let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&data, line, start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let [old, new] = [false, true].map(|again| find(&c, &|_, _| &[], again));
            if !matches!(line, "Kf" | "KfG" | "Kc") {
                assert!(old.len() == new.len() && old.iter().zip(&new).all(|(p, q)| p.style == q.style), "{line}");
                continue;
            }
            let of = |style: &str| new.iter().filter(|r| r.style == style).collect::<Vec<_>>();
            let sum = |style: &str| of(style).iter().map(|r| r.last - r.first).sum::<f64>();
            for r in of("crossRail") {
                assert!(r.side * dir * c.layout_sign((r.first + r.last) / 2.) > 0., "{line} {dir}");
            }
            assert_eq!(of("crossRail").is_empty(), line == "KfG", "{line} {dir}");
            assert_eq!(of("barRail").is_empty(), line == "Kc", "{line} {dir}");
            // Railings east of Pyeongnae Hopyeong keep their three tubes.
            assert_eq!(of("pipeRail").is_empty(), line == "Kc", "{line} {dir}");
            for r in ["barRail", "crossRail"].into_iter().flat_map(of) {
                let run = Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last };
                for side in [-1., 1.].into_iter().filter(|side| r.side == 0. || r.side == *side) {
                    for i in 0..=10 {
                        let d = r.first + (r.last - r.first) * f64::from(i) / 10.;
                        let x = nearest_face(&c, &run, side, d);
                        assert!(rails(&c, d).into_iter().all(|axis| (axis - x).abs() > 2.35), "{line} {d} {side}");
                    }
                }
            }
            long.push(["barRail", "crossRail", "railGlass"].map(sum).to_vec());
        }
        for pair in long.chunks(2) {
            assert!(pair[0].iter().zip(&pair[1]).all(|(p, q)| (p - q).abs() < 60.), "{pair:?}");
        }
    }

    /// What the film shows on the left and on the right of a train to Chuncheon at a share of
    /// the way between two stations. Both directions find it on the same sides.
    #[test]
    fn walls_change_where_the_film_shows_it() {
        const SEEN: [(&str, &str, f64, [&str; 2]); 8] = [
            ("청평", "상천", 0.825, ["pipeRail", "capGlass"]),
            ("청평", "상천", 0.85, ["greenRail", "capGlass"]),
            ("백양리", "강촌", 0.12, ["waveRail", "waveRail"]),
            ("백양리", "강촌", 0.198, ["waveRail", "mintGlass"]),
            ("강촌", "김유정", 0.025, ["mintGlass", "mintGlass"]),
            ("강촌", "김유정", 0.056, ["waveRail", "waveRail"]),
            ("강촌", "김유정", 0.485, ["balustrade", ""]),
            ("강촌", "김유정", 0.502, ["capGlass", "capGlass"]),
        ];
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for (line, dir) in ["Kf", "KfG"].into_iter().flat_map(|line| [(line, 1.0_f64), (line, -1.0_f64)]) {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&data, line, start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let runs = find(&c, &|_, _| &[], true);
            let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
            for (from, to, share, sides) in SEEN {
                let d: f64 = at(from) + (at(to) - at(from)) * share;
                for (side, want) in [-1.0_f64, 1.0_f64].into_iter().zip(sides) {
                    let here: f64 = side * dir * c.layout_sign(d);
                    let there = runs.iter().filter(|r| r.first < d && r.last > d && (r.side == 0.0_f64 || r.side == here));
                    let found: Vec<&str> = there.map(|r| r.style).collect();
                    if found != Vec::from_iter(Some(want).filter(|w| !w.is_empty())) {
                        wrong.push(format!("{line} {dir} {from} {share} {side}: {found:?}, not {want}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// High walls that the film shows: on the same side for both directions, as long on
    /// each line of a shared ground, and behind the masts and every train.
    #[test]
    fn high_walls_seen_again_on_the_gyeongchun_line() {
        const MAST: f64 = 2.94;
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        // Style, side towards Chuncheon or Yongmun, metres on Kf and on Kc.
        let walls: [(&str, f64, [f64; 2]); 4] = [
            ("cutRib", 1.0_f64, [365.0_f64, 365.0_f64]),
            ("tallRib", 1.0_f64, [113.0_f64, 113.0_f64]),
            ("ivyCut", 1.0_f64, [190.0_f64, 190.0_f64]),
            ("ribWall", 1.0_f64, [20.0_f64, 592.0_f64]),
        ];
        for (k, line) in ["Kf", "Kc"].into_iter().enumerate() {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let [old, new] = [false, true].map(|again| find(&c, &|_, _| &[], again));
                for (style, side, long) in walls {
                    let added: Vec<_> = new.iter().filter(|r| r.style == style && !old.contains(r)).collect();
                    let sum: f64 = added.iter().map(|r| r.last - r.first).sum::<f64>();
                    assert!((sum - long[k]).abs() < 30.0_f64, "{line} {dir} {style} {sum}");
                    for r in added {
                        assert!(r.side * dir * c.layout_sign((r.first + r.last) / 2.0_f64) * side > 0.0_f64, "{line} {dir} {style}");
                        let run = Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last };
                        for i in 0_i32..=20_i32 {
                            let d: f64 = r.first + (r.last - r.first) * f64::from(i) / 20.0_f64;
                            let x: f64 = nearest_face(&c, &run, r.side, d);
                            assert!((x - outer_axis(&c, d, r.side)) * r.side > MAST, "{line} {dir} {style} {d}");
                            assert!(
                                !c.tunnel(d) && rails(&c, d).into_iter().all(|axis| (axis - x).abs() > 2.35_f64),
                                "{line} {dir} {style} {d}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// Between Mangu and the bore the three walls take the places of the tables, on the left of the
    /// trains to Chuncheon, with room for the masts before them.
    #[test]
    fn walls_behind_the_grass_at_mangu() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, dir) in [("Kf", 1.0_f64), ("Kf", -1.0_f64), ("KfG", 1.0_f64), ("KfG", -1.0_f64)] {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&data, line, start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let runs = find(&c, &|_, _| &[], true);
            // The last wall ends some 100 m before the bore whichever way the train runs.
            let end = runs.iter().find(|r| r.style == "stainWall").map(|r| if dir > 0.0_f64 { r.last } else { r.first }).unwrap();
            let gap = (0_i32..200_i32).find(|t| c.tunnel(end + dir * f64::from(*t)));
            assert!(gap.is_some_and(|t| (80_i32..130_i32).contains(&t)), "{line} {dir} {gap:?}");
            for (style, long) in [("greenPier", 141.0_f64), ("palePier", 57.0_f64), ("paleTall", 256.0_f64), ("stainWall", 149.0_f64)] {
                let here: Vec<_> = runs.iter().filter(|r| r.style == style).collect();
                assert_eq!(here.len(), 1_usize, "{line} {dir} {style}");
                let r = here[0];
                assert!((r.last - r.first - long).abs() < 25.0_f64, "{line} {dir} {style} {}", r.last - r.first);
                assert!(r.side * dir * c.layout_sign((r.first + r.last) / 2.0_f64) < 0.0_f64, "{line} {dir} {style}");
                let run = Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last };
                for i in 0_i32..=20_i32 {
                    let d: f64 = r.first + (r.last - r.first) * f64::from(i) / 20.0_f64;
                    let x: f64 = nearest_face(&c, &run, r.side, d);
                    assert!((x - outer_axis(&c, d, r.side)) * r.side > 4.0_f64, "{line} {dir} {style} {d}");
                    assert!(!c.tunnel(d) && rails(&c, d).into_iter().all(|axis| (axis - x).abs() > 2.35_f64), "{line} {dir} {style} {d}");
                }
            }
        }
    }

    /// The coloured wall before Sangbong stands at one place on the map for the trains from
    /// Jungnang and for those from Gwangun University.
    #[test]
    fn one_wall_before_sangbong() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let [main, branch] = ["Kf", "KfG"].map(|line| {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                Course::new(&plan.line, dir, &tracks)
            });
            // Its run on the side of Seoul from Sangbong, and that station.
            let wall = |c: &Course| {
                let at = c.stations.iter().find(|s| s.stop.name == "상봉").unwrap().d;
                let run = find(c, &|_, _| &[], true).into_iter().find(|r| r.style == "rainbow" && (r.last - at) * dir < 0.0_f64);
                run.map(|r| (Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last }, at))
            };
            let (Some((of, at)), Some((run, own))) = (wall(&main), wall(&branch)) else {
                wrong.push(format!("{dir}: no wall"));
                continue;
            };
            for i in 0_i32..=10_i32 {
                let d: f64 = run.first + (run.last - run.first) * f64::from(i) / 10.0_f64;
                let (f, x) = (branch.frame(d), nearest_face(&branch, &run, run.side, d) * branch.layout_sign(d));
                let (e, y) = cross_section(&main, f.x - f.onto(x) * f.dz, f.z + f.onto(x) * f.dx, at + d - own);
                let off: f64 = (y - nearest_face(&main, &of, of.side, e)).abs();
                if off > 0.5_f64 || e < of.first - 10.0_f64 || e > of.last + 10.0_f64 {
                    wrong.push(format!("{dir} {d:.0}: {off:.2} m aside, {e:.0} of {:.0}..{:.0}", of.first, of.last));
                }
                if rails(&branch, d).into_iter().any(|axis| (axis - x * branch.layout_sign(d)).abs() < 2.35_f64) {
                    wrong.push(format!("{dir} {d:.0}: too near a track"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Fences of other lines: on one side of the map and at one place for the trains of
    /// both directions, in the open and clear of every train.
    #[test]
    fn fences_seen_beside_other_lines() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for (line, many) in [
            ("Kk", 5_usize),
            ("Kb", 3_usize),
            ("K1", 2_usize),
            ("K1S", 4_usize),
            ("K1D", 2_usize),
            ("K2S", 2_usize),
            ("Ke", 3_usize),
            ("K4", 5_usize),
            ("Kd", 7_usize),
            ("Kh", 8_usize),
        ] {
            // Style and both ends of every fence, on the map.
            let [there, back] = [1.0_f64, -1.0_f64].map(|dir| {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let [old, new] = [false, true].map(|again| find(&c, &|_, _| &[], again));
                let mut out: Vec<(&str, [[f64; 2]; 2])> = vec![];
                for r in new.iter().filter(|r| !old.contains(r)) {
                    let run = Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last };
                    let long: f64 = r.last - r.first;
                    if !(25.0_f64..200.0_f64).contains(&long) {
                        wrong.push(format!("{line} {dir} {}: {long:.0} m", r.style));
                    }
                    for i in 0_i32..=10_i32 {
                        let d: f64 = r.first + long * f64::from(i) / 10.0_f64;
                        let x: f64 = nearest_face(&c, &run, r.side, d);
                        if c.tunnel(d) || rails(&c, d).into_iter().any(|axis| (axis - x).abs() < 2.35_f64) {
                            wrong.push(format!("{line} {dir} {}: {d:.0} {x:.2}", r.style));
                        }
                    }
                    let mut ends = [r.first, r.last].map(|d| {
                        let (f, x) = (c.frame(d), nearest_face(&c, &run, r.side, d) * c.layout_sign(d));
                        [f.x - f.onto(x) * f.dz, f.z + f.onto(x) * f.dx]
                    });
                    if dir < 0.0_f64 {
                        ends.reverse();
                    }
                    out.push((r.style, ends));
                }
                out
            });
            println!("{line}: {there:.0?} {back:.0?}");
            if there.len() != many || back.len() != many {
                wrong.push(format!("{line}: {} and {} of {many}", there.len(), back.len()));
            }
            for (style, ends) in &there {
                let off = |other: &[[f64; 2]; 2]| {
                    (0_usize..2).map(|i| (ends[i][0] - other[i][0]).hypot(ends[i][1] - other[i][1])).fold(0.0_f64, f64::max)
                };
                let near: f64 = back.iter().filter(|b| b.0 == *style).map(|b| off(&b.1)).fold(f64::INFINITY, f64::min);
                if near > 12.0_f64 {
                    wrong.push(format!("{line} {style}: {near:.1} m apart"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The mesh past Yamok stands on both sides, beyond the points and short of the viaduct.
    #[test]
    fn mesh_past_yamok_stands_on_the_bank() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kd").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kd", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let at: f64 = c.stations.iter().find(|s| s.stop.code == "K249").unwrap().d;
            let runs: Vec<_> = find(&c, &|_, _| &[], true).into_iter().filter(|r| r.style == "greenFence").collect();
            assert!(runs.len() == 2 && runs[0].side * runs[1].side < 0.0_f64, "{dir}: {}", runs.len());
            for d in runs.iter().flat_map(|r| [r.first, r.last]) {
                let past: f64 = (d - at) * dir;
                assert!((235.0_f64..560.0_f64).contains(&past), "{dir}: {past:.0}");
                assert!(!crate::scene::rail_ground::rail_decks(&c).iter().any(|s| s.a < d && d < s.z), "{dir}: {past:.0}");
            }
        }
    }

    /// The walls of the branch between Seongsu and Yongdap stand at one place for the trains of
    /// both directions, which stop at opposite ends of Seongsu, and the fence of the depot
    /// where the map has its ends.
    #[test]
    fn walls_of_the_seongsu_branch_have_one_place() {
        // The web has them where each train counts them.
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        let [there, back] = [1.0_f64, -1.0_f64].map(|dir| {
            let start = if dir > 0.0_f64 { 0 } else { data.route("K2S").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K2S", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let [p, q] = ["성수", "용답"].map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap().d);
            let inside = |d: f64| (p.min(q)..p.max(q)).contains(&d);
            let mut out: Vec<(&str, [[f64; 2]; 2])> = vec![];
            for r in find(&c, &|_, _| &[], true).into_iter().filter(|r| inside(r.first) && inside(r.last)) {
                let mut ends = [r.first, r.last].map(|d| [c.frame(d).x, c.frame(d).z]);
                if dir < 0.0_f64 {
                    ends.reverse();
                }
                out.push((r.style, ends));
            }
            out
        });
        println!("{there:.0?} {back:.0?}");
        let fence = |runs: &[(&str, [[f64; 2]; 2])]| runs.iter().filter(|r| r.0 == "greyFold").count();
        if there.len() != back.len() || there.len() < 7_usize || [fence(&there), fence(&back)] != [1_usize; 2] {
            wrong.push(format!("{} and {} walls", there.len(), back.len()));
        }
        let off = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
        let apart = |p: &[[f64; 2]; 2], q: &[[f64; 2]; 2]| off(p[0], q[0]).max(off(p[1], q[1]));
        for (style, ends) in &there {
            let near: f64 = back.iter().filter(|b| b.0 == *style).map(|b| apart(ends, &b.1)).fold(f64::INFINITY, f64::min);
            // The two roads lie up to 17 m apart beside Seongsu, and 4 to 8 m farther on.
            let most: f64 = if *style == "glass" { 20.0_f64 } else { 10.0_f64 };
            if near > most {
                wrong.push(format!("{style}: {near:.1} m apart"));
            }
        }
        for (_, ends) in there.iter().chain(&back).filter(|r| r.0 == "greyFold") {
            let far: f64 = apart(ends, &YONGDAP);
            if far > 6.0_f64 {
                wrong.push(format!("greyFold: {far:.1} m from its place on the map"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Walls that are counted from the end of a line, or along two roads of unlike length: at one
    /// place along the line for the trains of both directions.
    #[test]
    fn walls_have_one_place_along_the_first_line() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for (line, legs) in [
            ("K1", vec![["동인천", "인천"]]),
            ("K1S", vec![["서정리", "평택지제"], ["두정", "천안"], ["온양온천", "신창"]]),
            ("K1D", vec![["의정부", "회룡"]]),
        ] {
            let [down, up] = [1.0_f64, -1.0_f64].map(|dir| {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                Course::new(&plan.line, dir, &tracks)
            });
            for leg in legs {
                // Style, side of the trains down the line and both ends, from the first station.
                let seen = |c: &Course| {
                    let [p, q] = leg.map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap().d);
                    let mut out: Vec<(&str, f64, [f64; 2])> = vec![];
                    for r in find(c, &walls, true).into_iter().filter(|r| r.first > p.min(q) && r.last < p.max(q)) {
                        let mut ends = [r.first, r.last];
                        if c.dir < 0.0_f64 {
                            ends.reverse();
                        }
                        out.push((r.style, r.side * c.dir, ends));
                    }
                    out
                };
                let (there, back) = (seen(&down), seen(&up));
                println!("{line} {leg:?}: {there:.0?} {back:.0?}");
                if there.is_empty() || there.len() != back.len() {
                    wrong.push(format!("{line} {leg:?}: {} and {} walls", there.len(), back.len()));
                }
                for (style, side, ends) in &there {
                    let off = |other: &[f64; 2]| {
                        (0_usize..2)
                            .map(|i| {
                                let f = up.frame(other[i]);
                                (cross_section(&down, f.x, f.z, ends[i]).0 - ends[i]).abs()
                            })
                            .fold(0.0_f64, f64::max)
                    };
                    let near: f64 = back.iter().filter(|b| b.0 == *style && b.1 == *side).map(|b| off(&b.2)).fold(f64::INFINITY, f64::min);
                    if near > 12.0_f64 {
                        wrong.push(format!("{line} {leg:?} {style}: {near:.1} m apart"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Fences and low walls of the Gyeongchun Line that its tables leave out: at one place on
    /// the map for the trains of both directions, in the open and clear of every train.
    #[test]
    fn fences_seen_beside_the_gyeongchun_line() {
        const SEEN: [&str; 5] = ["paleNet", "fieldWall", "lowFence", "greenFence", "greenFence"];
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for line in ["Kf", "KfG"] {
            let [there, back] = [1.0_f64, -1.0_f64].map(|dir| {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let [old, new] = [false, true].map(|again| find(&c, &|_, _| &[], again));
                let mut out: Vec<(&str, [[f64; 2]; 2])> = vec![];
                for r in new.iter().filter(|r| !old.contains(r) && SEEN.contains(&r.style)) {
                    let run = Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last };
                    let long: f64 = r.last - r.first;
                    if !(25.0_f64..200.0_f64).contains(&long) {
                        wrong.push(format!("{line} {dir} {}: {long:.0} m", r.style));
                    }
                    for i in 0_i32..=10_i32 {
                        let d: f64 = r.first + long * f64::from(i) / 10.0_f64;
                        let x: f64 = nearest_face(&c, &run, r.side, d);
                        if c.tunnel(d) || rails(&c, d).into_iter().any(|axis| (axis - x).abs() < 2.35_f64) {
                            wrong.push(format!("{line} {dir} {}: {d:.0} {x:.2}", r.style));
                        }
                    }
                    let mut ends = [r.first, r.last].map(|d| {
                        let (f, x) = (c.frame(d), nearest_face(&c, &run, r.side, d) * c.layout_sign(d));
                        [f.x - f.onto(x) * f.dz, f.z + f.onto(x) * f.dx]
                    });
                    if dir < 0.0_f64 {
                        ends.reverse();
                    }
                    out.push((r.style, ends));
                }
                out
            });
            println!("{line}: {there:.0?} {back:.0?}");
            if there.len() != SEEN.len() || back.len() != SEEN.len() {
                wrong.push(format!("{line}: {} and {} fences", there.len(), back.len()));
            }
            for (style, ends) in &there {
                let off = |other: &[[f64; 2]; 2]| {
                    (0_usize..2).map(|i| (ends[i][0] - other[i][0]).hypot(ends[i][1] - other[i][1])).fold(0.0_f64, f64::max)
                };
                let near: f64 = back.iter().filter(|b| b.0 == *style).map(|b| off(&b.1)).fold(f64::INFINITY, f64::min);
                if near > 12.0_f64 {
                    wrong.push(format!("{line} {style}: {near:.1} m apart"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The fences of the Gyeonggang Line keep the places that the film gives them between its
    /// bridges, and the nets past Sejongdaewangneung have no gap.
    #[test]
    fn fences_of_the_gyeonggang_line_stand_where_the_film_has_them() {
        /// Station, side towards Yeoju, style, and both ends in metres past the station.
        const SEEN: [(&str, f64, &str, [f64; 2]); 3] = [
            ("K418", -1.0, "postFence", [4262.0, 4308.0]),
            ("K419", 1.0, "bankNet", [338.0, 668.0]),
            ("K419", -1.0, "farFence", [338.0, 840.0]),
        ];
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kh").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kh", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let runs = find(&c, &|_, _| &[], true);
            for (code, side, style, [from, to]) in SEEN {
                let at: f64 = c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
                let mut found: Vec<[f64; 2]> = runs
                    .iter()
                    .filter(|r| r.style == style && r.side * dir * c.layout_sign((r.first + r.last) / 2.0_f64) * side > 0.0_f64)
                    .map(|r| [(r.first - at) * dir, (r.last - at) * dir])
                    .map(|[p, q]| [p.min(q), p.max(q)])
                    .filter(|r| r[0] > 0.0_f64 && r[1] < 5000.0_f64)
                    .collect();
                found.sort_by(|p, q| p[0].total_cmp(&q[0]));
                let ends = found.first().zip(found.last()).map(|(p, q)| [p[0], q[1]]);
                if ends.is_none_or(|e| (e[0] - from).abs() > 12.0_f64 || (e[1] - to).abs() > 12.0_f64) {
                    wrong.push(format!("{dir} {code} {style}: {found:.0?}"));
                }
                if found.windows(2).any(|w| (w[1][0] - w[0][1]).abs() > 0.5_f64) {
                    wrong.push(format!("{dir} {code} {style}: a gap in {found:.1?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Walls on the side of the river between Yongsan and Hannam: at one place for the trains of
    /// both directions and clear of every train.
    #[test]
    fn walls_seen_again_on_the_side_of_the_river() {
        /// Station, style, how many, and both ends in metres past the station, 0 at a platform.
        const SEEN: [(&str, &str, usize, [f64; 2]); 7] = [
            ("K110", "patchIvy", 3, [1152.0, 1230.0]),
            ("K110", "patchHalf", 1, [1180.0, 1184.0]),
            ("K110", "patchBare", 1, [1192.0, 1196.0]),
            ("K110", "roadScreen", 1, [1776.0, 0.0]),
            ("K111", "roadWhite", 1, [0.0, 103.0]),
            ("K111", "paintBands", 1, [323.0, 360.0]),
            ("K113", "roadHold", 1, [-511.0, -401.0]),
        ];
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kc").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kc", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let runs = find(&c, &|_, _| &[], true);
            for (code, style, many, [from, to]) in SEEN {
                let at: f64 = c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
                let of: Vec<_> = runs.iter().filter(|r| r.style == style).collect();
                if of.len() != many {
                    wrong.push(format!("{dir} {style}: {} of {many}", of.len()));
                }
                let mut ends = [f64::INFINITY, f64::NEG_INFINITY];
                for r in of {
                    let [p, q] = [r.first, r.last].map(|d| (d - at) * dir);
                    ends = [ends[0].min(p).min(q), ends[1].max(p).max(q)];
                    if r.side * dir * c.layout_sign((r.first + r.last) / 2.0_f64) <= 0.0_f64 {
                        wrong.push(format!("{dir} {style}: on the other side"));
                    }
                    let run = Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last };
                    for i in 0_i32..=10_i32 {
                        let d: f64 = r.first + (r.last - r.first) * f64::from(i) / 10.0_f64;
                        let x: f64 = nearest_face(&c, &run, r.side, d);
                        if rails(&c, d).into_iter().any(|axis| (axis - x).abs() < 2.35_f64) {
                            wrong.push(format!("{dir} {style}: {d:.0} {x:.2}"));
                        }
                    }
                }
                let off = |end: f64, want: f64| want != 0.0_f64 && (end - want).abs() > 15.0_f64;
                if off(ends[0], from) || off(ends[1], to) {
                    wrong.push(format!("{dir} {style}: {ends:.0?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The nets of the Gyeonggang Line stand alone on their side, and the one before the tunnel
    /// past Gyeonggi Gwangju goes on to its hood.
    #[test]
    fn nets_of_the_gyeonggang_line_stand_beside_no_other_wall() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kh").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kh", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let runs = find(&c, &|_, _| &[], true);
            let nets: Vec<_> = runs.iter().filter(|r| r.style == "bankNet").collect();
            if nets.len() != 3_usize {
                wrong.push(format!("{dir}: {} nets", nets.len()));
            }
            for net in nets {
                for r in runs.iter().filter(|r| r.style != "bankNet" && (r.side == 0.0_f64 || r.side == net.side)) {
                    let both: f64 = r.last.min(net.last) - r.first.max(net.first);
                    if both > 0.5_f64 {
                        wrong.push(format!("{dir}: {both:.0} m of {} beside the net at {:.0}", r.style, net.first));
                    }
                }
            }
            let at: f64 = c.stations.iter().find(|s| s.stop.code == "K413").unwrap().d;
            let past = |style: &str| -> Vec<[f64; 2]> {
                let ends = runs.iter().filter(|r| r.style == style).map(|r| [(r.first - at) * dir, (r.last - at) * dir]);
                ends.map(|[p, q]| [p.min(q), p.max(q)]).filter(|r| r[0] > 0.0_f64 && r[1] < 1500.0_f64).collect()
            };
            let (net, hood) = (past("bankNet"), past("arch"));
            if net.len() != 1_usize || hood.len() != 1_usize || (hood[0][0] - net[0][1]).abs() > 0.5_f64 {
                wrong.push(format!("{dir}: net {net:.1?}, hood {hood:.1?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
