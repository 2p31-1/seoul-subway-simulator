//! `src/scene/catenary-types.ts`.
use super::gyeongbu_masts::{self, laced_portals};
use super::turnout::platform_reach;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;

// SR 도시철도 시스템 일반 §7.2.1.2.1
// (https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=188) distinguishes
// steel tube, H-section and built-up steel masts, beams and drop supports.
// The video times below identify sample locations. Intervening spans and
// related corridors use the same families as an approximation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportType {
    Low,
    Urban,
    HanBank,
    Lattice,
    Crossbeam,
    Gyeongin,
    Concrete,
    Tube,
    Airport,
}
impl SupportType {
    /// The string the web uses for this family.
    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Urban => "urban",
            Self::HanBank => "han-bank",
            Self::Lattice => "lattice",
            Self::Crossbeam => "crossbeam",
            Self::Gyeongin => "gyeongin",
            Self::Concrete => "concrete",
            Self::Tube => "tube",
            Self::Airport => "airport",
        }
    }
}

/// `Number(code)` of a station code: digits, or NaN for `P144-1` and `K250`.
pub(super) fn number(code: &str) -> f64 {
    if code.is_empty() { 0. } else { code.parse().unwrap_or(f64::NAN) }
}
/// `/^K[set]/.test(code)`.
pub(super) fn k_line(code: &str, set: &str) -> bool {
    code.strip_prefix('K').and_then(|rest| rest.chars().next()).is_some_and(|c| set.contains(c))
}

pub fn support_type(c: &Course, d: f64) -> SupportType {
    use SupportType::*;
    let line = c.line.code.as_str();
    if line.is_empty() {
        return Low;
    }
    if let Some(h) = &c.track.han {
        let south = (d - h.south) * c.dir;
        // Noryangjin curve, 11Lu96qJOYE 352–358 s. Photograph 26717 shows the frames
        // of the feeders above the beam from the platform.
        // Separate portals over the running pairs. The truss and the station
        // footbridge need a lower feeder than the uncovered approach.
        if south > 0. && (h.noryangjin - d) * c.dir > 184. {
            return HanBank;
        }
        if south <= 0. && (d - h.north) * c.dir >= 0. {
            return Low;
        }
    }
    let st = c.nearest(d);
    let id = st.stop.code.as_str();
    let open = js::abs(d - st.d) > platform_reach(c, st, d - st.d) + 20.;
    let n = number(id);
    if line.starts_with("K1") {
        if !open {
            return Low;
        }
        // Gyeongin: overhead truss (45581, 27750). Gyeongbu: multiple feeder
        // frames over the four tracks (26864, 52853, 20280).
        // 세마와 오산대 사이의 다리 밑에서도 `laced_portals`처럼 낮은 전주가 선다.
        if (id.starts_with("P14") || id.starts_with("P15")) && st.track.parallel && !gyeongbu_masts::under_road(c, d) {
            return Crossbeam;
        }
        if laced_portals(c, d) {
            return Crossbeam;
        }
        if n >= 142. && n <= 161. {
            return Gyeongin;
        }
        // Gyeongwon: lattice poles south of Ganeung (26459). The other stations and
        // the round masts further south are estimates.
        if n >= 107. && n <= 112. {
            return Lattice;
        }
        // Janghang line: laced masts at Asan (26867) and Onyangoncheon (26868), and
        // trusses on round tubes at Sinchang (26870, 26871), up to half way to the next station.
        if LACED && !WEB_LOOK && matches!(id, "P172" | "P176") && !under_road(c, d) {
            return Lattice;
        }
        // Laced masts and a frame for the feeder past the platforms of Singil (41125, 41124, 27302).
        if LACED && !WEB_LOOK && id == "138" && !under_road(c, d) {
            return Lattice;
        }
        if LACED && !WEB_LOOK && id == "P177" {
            return Tube;
        }
        // Laced masts at Bosan (19542), Dobong (21184, 21303), Banghak (27050) and Wolgye (26745).
        if LACED && !WEB_LOOK && matches!(id, "102" | "114" | "115" | "118") && !under_road(c, d) {
            return Lattice;
        }
        if n >= 113. && n <= 123. || id.starts_with('P') {
            return Concrete;
        }
        return Low;
    }
    // The Ansan corridor is shared by Lines 4 and Suin–Bundang.
    // Xb9Mz3hb3k0 1570 s, Rtw5IQgPVdw 560/805 s, y1SC3C0GhiI 1180 s.
    if line == "K4" && n >= 443. || line == "Kd" && number(id.get(1..).unwrap_or("")) >= 251. {
        return if open { Concrete } else { Low };
    }
    // Laced masts past the platforms of Cheongnyangni (26873, 26874, 24149), Sangbong (41773, 41774,
    // 41778) and Gaehwa (3243). The photographs do not reach the middle of the way to the next stations.
    let laced = match line.get(..2) {
        Some("Kc" | "Kf") => matches!(id, "K117" | "K120"),
        Some("Kd") => id == "K209",
        Some("K9") => id == "901",
        _ => false,
    };
    if LACED && !WEB_LOOK && open && laced && !under_road(c, d) {
        return Lattice;
    }
    if open && tube_portal(c, d) {
        return Tube;
    }
    // Trusses on round columns over the wider stations of the Gyeongui line
    // (27025, 27568, 43380 and 26731).
    let jungang = line.starts_with("Kc") && open;
    if jungang && k_number(id).is_some_and(|n| (316..=339).contains(&n)) {
        return Tube;
    }
    if k_line(line, "ci") && open && st.track.siding.is_some() {
        return Crossbeam;
    }
    // Jungang line beyond Hoegi: plain grey tubes beside each
    // road (photographs 25100, 1970 and 33550). The stretches
    // between the photographed stations are taken to be the same.
    if jungang && k_number(id).is_some_and(|n| (118..=129).contains(&n)) {
        return Tube;
    }
    if k_line(line, "fh") && open {
        return Tube;
    }
    // Riverside section, Yongsan to Eungbong. Laced steel poles on the cab
    // window of Xh5pBU8MKYw at 3:46–8:20. Round poles in between are not split out.
    if matches!(line, "Kc" | "KcS") && open && matches!(id, "K111" | "K112" | "K113" | "K114" | "K115") {
        return Lattice;
    }
    // AREX Susaek. JE5gdh1exTA 25–85 s shows round poles alongside the
    // barrier. Cap arms and the larger junction portal are interpolated.
    if line == "Ke" && open && !c.track.water.iter().flatten().any(|&[a, z]| a <= d && d <= z) {
        return Airport;
    }
    // Namwirye, the open stretch of Line 8: laced masts and beams with square
    // feeder frames on top (photographs 43440, 43472 and 7935).
    if !WEB_LOOK && line == "K8" && open {
        return Lattice;
    }
    // Elevated Line 2 and Seoul Metro Line 3, gPu-4oOsXZc 80 s and
    // -9OR7YaHIpM 82 s. A shallow lattice span above the pair.
    if k_line(line, "2347") {
        return Urban;
    }
    Low
}

/// `false` gives the masts past Cheongnyangni, Sangbong, Gaehwa and Singil, and those from Asan to
/// Sinchang, the kind of the rest of the way.
const LACED: bool = true;
/// Middles of the road bridges and the footbridge over the lines beside the stations with laced
/// masts, in the metres of the street map: two at Hoegi's side of Cheongnyangni, one towards
/// Wangsimni, two between Onyangoncheon and Baebang, and the two lanes at Yeongdeungpo's side of
/// Singil, 14 m apart, as one.
const ROADS_OVER: [[f64; 2]; 6] = [[6281., -1756.], [6535., -2157.], [5602., -639.], [3589., 87572.], [4128., 87906.], [-5421., 5417.5]];
/// Such a deck may lie as low as 6.85 m over the rails, under the 7.5 m of the laced masts. Two
/// spans either way keep the kind of mast from before, so that the feeder is down in time.
fn under_road(c: &Course, d: f64) -> bool {
    let p = c.frame(d);
    ROADS_OVER.iter().any(|[x, z]| js::hypot(&[p.x - x, p.z - z]) < 70.)
}

/// The three digits of a code such as `K118`.
fn k_number(id: &str) -> Option<u32> {
    id.strip_prefix('K').filter(|n| n.len() == 3)?.parse().ok()
}
/// Jungang line from Dosim to Jipyeong: one steel tube spans the roads instead
/// of a truss (photographs 25830, 427, 28750, 25296 and 1970, Dosim itself is
/// an assumption). So it does at Korea Aerospace University (27187), Neunggok
/// (27940, 41497), Ilsan (46879) and Uncheon (31404).
pub fn tube_portal(c: &Course, d: f64) -> bool {
    c.line.code.starts_with("Kc") && k_number(&c.nearest(d).stop.code).is_some_and(|n| matches!(n, 127..=138 | 318 | 321 | 326 | 336))
}

pub fn feeder_height(kind: SupportType) -> f64 {
    use SupportType::*;
    match kind {
        Crossbeam | HanBank => 7.67,
        Lattice | Concrete | Tube | Airport => 7.48,
        _ => 6.02,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// The masts on the open line beside three stations are of the photographed kind for the
    /// trains of both directions, and hold the feeder as high as those of the next stations.
    #[test]
    fn the_janghang_line_has_steel_masts_where_they_were_seen() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1.0_f64, -1.0_f64] {
            let (plan, tracks) = departure(&data, "K1S", 0, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            for (code, seen) in [("P172", SupportType::Lattice), ("P176", SupportType::Lattice), ("P177", SupportType::Tube)] {
                let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                let want = if WEB_LOOK { SupportType::Concrete } else { seen };
                let kinds: Vec<_> = (0_i32..80)
                    .map(|i| st.d + f64::from(i - 40) * 25.)
                    .filter(|d| *d > 0. && *d < c.length && c.nearest(*d).stop.code == code)
                    .filter(|d| !under_road(&c, *d))
                    .map(|d| support_type(&c, d))
                    .filter(|k| *k != SupportType::Low)
                    .collect();
                assert!(!kinds.is_empty() && kinds.iter().all(|k| *k == want), "{dir} {code} {kinds:?}");
                assert_eq!(feeder_height(want), feeder_height(SupportType::Concrete));
            }
        }
    }

    /// Past the platforms of three stations every line that calls there has laced masts, for the
    /// trains of both directions, and the next stations keep theirs.
    #[test]
    fn laced_masts_stand_past_the_platforms_where_they_were_seen() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, codes, next) in [
            ("Kc", &["K117", "K120"][..], "K118"),
            ("Kf", &["K117", "K120"], "K118"),
            ("Kd", &["K209"], "K210"),
            ("K9", &["901"], "902"),
            ("K1", &["138"], "137"),
            ("K1", &["102"], "103"),
            ("K1", &["114", "115", "118"], "113"),
            ("K1S", &["138"], "137"),
        ] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let laced = |code: &str| -> Vec<bool> {
                    let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                    (0_i32..160)
                        .map(|i| st.d + f64::from(i - 80) * 25.)
                        .filter(|d| *d > 0. && *d < c.length && c.nearest(*d).stop.code == code)
                        .filter(|d| js::abs(d - st.d) > platform_reach(&c, st, d - st.d) + 20.)
                        .filter(|d| !under_road(&c, *d))
                        .map(|d| support_type(&c, d) == SupportType::Lattice)
                        .collect()
                };
                for code in codes {
                    let found = laced(code);
                    assert!(!found.is_empty() && found.iter().all(|k| *k != WEB_LOOK), "{line} {dir} {code} {found:?}");
                }
                assert!(laced(next).iter().all(|k| !k), "{line} {dir} {next}");
            }
        }
    }

    /// The masts on both sides of a road over the line are of the kind from before.
    #[test]
    fn no_laced_masts_stand_under_the_roads_over_the_line() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, roads, before) in [
            ("Kc", &ROADS_OVER[..3], SupportType::Low),
            ("Kd", &ROADS_OVER[2..3], SupportType::Low),
            ("Kf", &ROADS_OVER[..2], SupportType::Tube),
            ("K1S", &ROADS_OVER[3..5], SupportType::Concrete),
            ("K1", &ROADS_OVER[5..], SupportType::Low),
            ("K1S", &ROADS_OVER[5..], SupportType::Low),
        ] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                for [x, z] in roads {
                    let away = |d: f64| js::hypot(&[c.frame(d).x - x, c.frame(d).z - z]);
                    let marks = (0_i32..(c.length / 5.) as i32).map(|i| f64::from(i) * 5.);
                    let at = marks.min_by(|a, b| away(*a).total_cmp(&away(*b))).unwrap();
                    assert!(away(at) < 30., "{line} {dir} {x} {z} {}", away(at));
                    for d in [at - 30., at, at + 30.] {
                        let kind = support_type(&c, d);
                        assert!(kind == before || kind == SupportType::Low, "{line} {dir} {x} {z} {kind:?}");
                    }
                }
            }
        }
    }
}
