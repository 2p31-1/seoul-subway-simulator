//! The streaming half of `RailWorld::advance`: which 60 m sections of track
//! and which stations exist around the viewer.
use crate::course::{Course, Platform};
use crate::material::WEB_LOOK;
use crate::scene::gwangmyeong_yard;
use crate::seoul::map::terminal_yards::carried;
use std::ops::RangeInclusive;

/// Metres of track in one section.
pub const SECTION: f64 = 60.;

/// How far the track of a tunnel is built behind and ahead of the train, and
/// the stations behind it. The air of the tunnels (`TUNNEL_AIR`) hides the rest.
const TUNNEL: [f64; 2] = if WEB_LOOK { [105., 330.] } else { [420., 450.] };
const PASSED: f64 = if WEB_LOOK { 290. } else { 560. };
/// The same on a phone that has run short of memory: the end of the longest train is still in it.
const PASSED_SHORT: f64 = 290.;
/// 끝역 너머에서 배경 선로가 본선에 맡긴 토막(`carried`)을 남겨 두는 거리. 전에는 역에서 180 m 너머의 배경이 자세한 모형으로 가장
/// 멀리 750 m(250 m 칸 셋)에서까지 보였다. 먼 띠(far_corridor.rs)는 맑을 때만 보이므로 그동안은 토막이 있어야 한다.
const CARRIED: f64 = 570.;

/// What to build and what to drop after the viewer has moved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Change {
    /// Section `i` runs from `i * SECTION` to `(i + 1) * SECTION`.
    pub drop_sections: Vec<i64>,
    pub add_sections: Vec<i64>,
    /// Indices into `Course::stations`.
    pub drop_stations: Vec<usize>,
    pub add_stations: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Stream {
    core: Option<f64>,
    sections: RangeInclusive<i64>,
    stations: Vec<usize>,
    /// Keep less of what has been passed.
    short: bool,
}
impl Default for Stream {
    fn default() -> Self {
        #[allow(clippy::reversed_empty_ranges)]
        Self { core: None, sections: 1..=0, stations: Vec::new(), short: false }
    }
}

// The buildings and sidings attached to Gaehwa extend well beyond the platform.
fn depot(c: &Course, s: &Platform) -> bool {
    match c.line.code.as_str() {
        "K9" => s.stop.code == "901",
        "K4" | "Kd" => s.stop.name == "한대앞",
        _ => false,
    }
}

impl Stream {
    /// Check the surroundings again although the section is the same, as
    /// after entering or leaving a flight.
    pub fn refresh(&mut self) {
        self.core = None;
    }
    /// Memory has run short: from now on stations go sooner once they are passed.
    pub fn shorten(&mut self) {
        self.short = true;
        self.refresh();
    }
    /// Forget the stations, so that the next update builds them anew with
    /// other signs. Returns the ones to drop now.
    pub fn rebuild_stations(&mut self) -> Vec<usize> {
        self.core = None;
        std::mem::take(&mut self.stations)
    }
    pub fn sections(&self) -> RangeInclusive<i64> {
        self.sections.clone()
    }
    pub fn stations(&self) -> &[usize] {
        &self.stations
    }
    /// Start and end of the track that exists.
    pub fn extent(&self) -> [f64; 2] {
        [*self.sections.start() as f64 * SECTION, (self.sections.end() + 1) as f64 * SECTION]
    }
    /// `d` is the track position of the viewer when flying, else the train's.
    pub fn update(&mut self, c: &Course, d: f64, flying: bool) -> Option<Change> {
        let core = (d / SECTION).floor();
        if self.core == Some(core) {
            return None;
        }
        self.core = Some(core);
        let open = flying || c.line.code.starts_with('K') && !c.tunnel(d);
        let back = ((c.half_train + if flying { 570. } else if c.tunnel(d) { TUNNEL[0] } else { 105. }) / SECTION).ceil();
        let front = ((c.half_train + if open { 620. } else { TUNNEL[1] }) / SECTION).ceil();
        let mut next = (core - back) as i64..=(core + front) as i64;
        // Whoever stands in the open station of Gwangmyeong looks deep into the
        // tunnels at both of its ends. Keep them as far as the eye can see, or the
        // sky shows there: in the north the line only bends 400 m past the yard.
        if let Some([a, z]) = gwangmyeong_yard::yard(c).filter(|[a, z]| d > a - SECTION && d < z + SECTION) {
            let (a, z) = if c.dir == 1. { (a - 420., z) } else { (a, z + 420.) };
            let (a, z) = ((a / SECTION).floor() as i64, (z / SECTION).floor() as i64);
            next = a.min(*next.start())..=z.max(*next.end());
        }
        if let Some([at, out, end]) = carried(c).filter(|[at, out, _]| (at - d) * out < CARRIED) {
            let far = ((at + out * end) / SECTION).floor() as i64;
            next = far.min(*next.start())..=far.max(*next.end());
        }
        let mut change = Change {
            drop_sections: self.sections.clone().filter(|i| !next.contains(i)).collect(),
            add_sections: next.clone().filter(|i| !self.sections.contains(i)).collect(),
            ..Change::default()
        };
        self.sections = next;
        let passed = if self.short { PASSED_SHORT } else { PASSED };
        self.stations.retain(|&i| {
            let st = &c.stations[i];
            let gone = if depot(c, st) {
                (st.d - d).abs() > 1260.
            } else {
                st.d < d - if flying { 740. } else { passed + 50. } || st.d > d + 740.
            };
            if gone {
                change.drop_stations.push(i);
            }
            !gone
        });
        for (i, s) in c.stations.iter().enumerate() {
            let near = if depot(c, s) {
                (s.d - d).abs() <= 1200.
            } else {
                s.d >= d - if flying { 680. } else { passed } && s.d < d + 680.
            };
            if near && !self.stations.contains(&i) {
                self.stations.push(i);
                change.add_stations.push(i);
            }
        }
        Some(change)
    }
}
/// Whether a station must be complete at once rather than in later frames.
pub fn urgent(st: &Platform, d: f64, loaded: bool) -> bool {
    !loaded || st.d - d < 435.
}
