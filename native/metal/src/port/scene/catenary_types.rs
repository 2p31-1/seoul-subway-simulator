//! `src/scene/catenary-types.ts`.
use super::turnout::platform_reach;
use crate::course::Course;
use crate::js;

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
        // Noryangjin curve, 11Lu96qJOYE 352–358 s and vVKWyFbRGKY 3860 s.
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
        // Gyeongin: overhead truss (vVKWyFbRGKY 2305 s). Gyeongbu:
        // multiple feeder frames over the four tracks (S9hQu2RW5nw 5150 s).
        if (id.starts_with("P14") || id.starts_with("P15")) && st.track.parallel {
            return Crossbeam;
        }
        if n >= 142. && n <= 161. {
            return Gyeongin;
        }
        // Gyeongwon: lattice poles near Uijeongbu, round masts on the
        // Banghak section. vVKWyFbRGKY 6850 / 5530 / 8970 s.
        if n >= 107. && n <= 112. {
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
    if k_line(line, "ci") && open && st.track.siding.is_some() {
        return Crossbeam;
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
    // Elevated Line 2 and Seoul Metro Line 3, gPu-4oOsXZc 80 s and
    // -9OR7YaHIpM 82 s. A shallow lattice span above the pair.
    if k_line(line, "2347") {
        return Urban;
    }
    Low
}

pub fn feeder_height(kind: SupportType) -> f64 {
    use SupportType::*;
    match kind {
        Crossbeam | HanBank => 7.67,
        Lattice | Concrete | Tube | Airport => 7.48,
        _ => 6.02,
    }
}
