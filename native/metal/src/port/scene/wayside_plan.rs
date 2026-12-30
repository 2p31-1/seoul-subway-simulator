//! Port of `src/scene/waysidePlan.ts`.
//!
//! SR 도시철도 시스템 일반 (2022), table 6-3, figures 6-11, 6-33,
//! 6-38, 8-17 to 8-19 and 8-22. Seoul's OA-13229 inventory (2026-02) records
//! ATS equipment on Lines 1 and 2, including the secondary system on 2.
//! These are visual placements on our alignment, not signalling survey data.
use std::collections::HashSet;
use std::sync::Arc;

use super::beacons::Clearings;
use super::catenary::from_mast;
use super::gwangmyeong::gwangmyeong_layout;
use super::home_signals;
use super::lane_station::drawn_reach;
use super::line_signs::{COASTING, FOREWARNED};
use super::rail_signals::places::table::starting;
use super::turnout::{platform_end, platform_reach, rail_centre};
use super::way::common;
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::mix;
use crate::material::WEB_LOOK;
use crate::seoul::trunk::{On, beside_view, lays_itself};
use crate::seoul::changeover::{CHANGEOVER_WARNING, Power, Signal as SignalSystem, changeover_sections};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Ats,
    MetroAts,
    Mixed,
    Atc,
    Ato,
    Atp,
    Cbtc,
}
impl Control {
    pub fn name(self) -> &'static str {
        match self {
            Control::Ats => "ats",
            Control::MetroAts => "metro-ats",
            Control::Mixed => "mixed",
            Control::Atc => "atc",
            Control::Ato => "ato",
            Control::Atp => "atp",
            Control::Cbtc => "cbtc",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignalRole {
    Departure,
    Home,
    Block,
    Circuit,
    Route,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Signal {
    pub d: f64,
    pub role: SignalRole,
    pub control: Control,
    pub station: usize,
    pub reverse: bool,
    pub id: f64,
    /// End of this block and end of its next block, in travel coordinates.
    pub end: f64,
    pub following: f64,
    /// End of the block after that.
    pub beyond: f64,
    pub single: Option<[f64; 2]>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerAction {
    Warning,
    Coast,
    /// Where the section without power begins. The web has no board there.
    Section,
    Resume,
}
impl PowerAction {
    pub fn name(self) -> &'static str {
        match self {
            PowerAction::Warning => "warning",
            PowerAction::Coast => "coast",
            PowerAction::Section => "section",
            PowerAction::Resume => "resume",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MarkerKind {
    Grade {
        gradient: f64,
        length: f64,
    },
    Curve {
        radius: f64,
        left: bool,
        cant: Option<f64>,
        exit: bool,
    },
    Metres {
        hundreds: f64,
    },
    Speed {
        limit: f64,
    },
    Power {
        action: PowerAction,
        to: Power,
    },
    Transition {
        to: Control,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub d: f64,
    pub post: Option<f64>,
    pub kind: MarkerKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeaconKind {
    Ats,
    Balise,
    Stop,
    Tag,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beacon {
    pub d: f64,
    pub kind: BeaconKind,
    pub reverse: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WaysideSite {
    Marker(Marker),
    Beacon(Beacon),
    Signal(Signal),
}
impl WaysideSite {
    pub fn d(&self) -> f64 {
        match self {
            WaysideSite::Marker(m) => m.d,
            WaysideSite::Beacon(b) => b.d,
            WaysideSite::Signal(s) => s.d,
        }
    }
}
fn board(d: f64, kind: MarkerKind) -> WaysideSite {
    WaysideSite::Marker(Marker { d, post: None, kind })
}

/// `Number(text)` for station codes and platform numbers.
pub(crate) fn number(text: &str) -> f64 {
    let text = text.trim();
    if text.is_empty() {
        return 0.;
    }
    if text.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b)) {
        text.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

pub fn control_at(line: &str, previous: &str, next: &str) -> Control {
    let (a, b) = (number(previous), number(next));
    let tail = |s: &str| number(s.get(1..).unwrap_or(""));
    match line.get(..2).unwrap_or(line) {
        "K1" => {
            if js::min(a, b) >= 124. && js::max(a, b) <= 133. {
                Control::MetroAts
            } else {
                Control::Ats
            }
        }
        "K2" => Control::Mixed,
        "K3" => Control::Atc,
        "K4" => {
            if js::min(a, b) >= 443. {
                Control::Ats
            } else {
                Control::Atc
            }
        }
        // Suin services share the Ansan corridor between Hanyang Univ.
        // and Oido. Use the Suin equipment west of the Suwon interface.
        // To Cheongnyangni the trains run on the rails of the Jungang Line.
        "Kd" => {
            if js::min(tail(previous), tail(next)) >= 245. || on_jungang(line, previous, next) {
                Control::Ats
            } else {
                Control::Atc
            }
        }
        // The commuter trains go by ATS there. ATP is for the locomotives and
        // the faster trains on the same track. docs/driving-signals.md
        "Kc" | "Kf" | "Kh" => Control::Ats,
        // Seohae Rail, 업무보고 2022.9 p.7. Sosa–Wonsi converted to ATP
        // for through operation over the Daegok extension.
        "Ki" => Control::Atp,
        "Kg" | "Kk" | "Km" | "Kn" | "Kb" => Control::Cbtc,
        _ => Control::Ato,
    }
}
/// What the cab monitor calls the equipment at `d`. None where the name depends on the train.
pub fn signal_name(c: &Course, d: f64) -> Option<&'static str> {
    let s = c.before(d);
    let t = c.stations.get(s.index + 1)?;
    match control_at(&c.line.code, &s.stop.code, &t.stop.code) {
        Control::Ats | Control::MetroAts => Some("ATS"),
        Control::Atc => Some("ATC"),
        Control::Atp => Some("ATP"),
        _ => None,
    }
}
/// The trains of the Suin–Bundang Line between Wangsimni and Cheongnyangni.
fn on_jungang(line: &str, previous: &str, next: &str) -> bool {
    line.starts_with("Kd") && [previous, next].iter().all(|code| matches!(*code, "K209" | "K210"))
}
/// Track with the equipment of both ATS and ATP beside it.
fn both_systems(c: &Course, s: &Platform, t: &Platform) -> bool {
    let line = c.line.code.as_str();
    matches!(line.get(..2).unwrap_or(line), "Kc" | "Kf" | "Kh") || on_jungang(line, &s.stop.code, &t.stop.code)
}
fn trackside(control: Control) -> bool {
    matches!(control, Control::Ats | Control::MetroAts | Control::Mixed | Control::Atp)
}

/// The elevation function eases in and out of a constant slope. A break
/// of grade is the intersection of its two tangents, halfway along the ease.
fn gradients(c: &Course, out: &mut Vec<WaysideSite>) {
    for pair in c.track.profile.windows(2) {
        let ([a, _, r], [b, _, s]) = (pair[0], pair[1]);
        let run = b - a - r - s;
        if run < 10. {
            continue;
        }
        let ease = js::min(70., run * 0.145);
        let start = a + r + ease / 2.;
        let gradient = js::round(c.grade(start + (run - ease) / 2.) * 10000.) / 10.;
        if gradient.abs() >= 0.5 {
            // Between the stations the boards of both ways stand at the change of grade itself.
            let from = if !WEB_LOOK && r == 0. { a } else { start };
            let more = if WEB_LOOK { 0. } else { [r, s].iter().filter(|level| **level == 0.).count() as f64 * ease / 2. };
            out.push(board(
                from,
                MarkerKind::Grade {
                    gradient,
                    length: js::round(run - ease + more),
                },
            ));
        }
    }
}

/// Smooth short OSM chord errors and find each contiguous turn. The
/// central curved run excludes the gentler entry/exit transitions.
struct Turn {
    start: f64,
    end: f64,
    turn: f64,
    samples: Vec<f64>,
}
impl Turn {
    fn finish(&mut self, c: &Course, out: &mut Vec<WaysideSite>) {
        let (start, end) = (self.start, self.end);
        if end - start >= 48. && self.samples.len() >= 6 {
            self.samples.sort_unstable_by(f64::total_cmp);
            let curvature = self.samples[(self.samples.len() as f64 * 0.75).floor() as usize];
            let radius = js::round(1. / curvature / 5.) * 5.;
            if radius > 0. {
                // Face the radius towards each approach. Use the modelled rise
                // between the two rail heads near the centre of this curve.
                let train = &c.line.train;
                let steel = train.gauge > 0. && train.code != "Kj" && train.code != "Kn";
                let cant = steel.then(|| js::round(2000. * rail_centre(train.gauge) * js::sin(c.frame((start + end) / 2.).roll).abs()));
                let left = self.turn > 0.;
                out.push(board(
                    start,
                    MarkerKind::Curve {
                        radius,
                        left,
                        cant,
                        exit: false,
                    },
                ));
                if !c.stations.is_empty() {
                    out.push(board(
                        end,
                        MarkerKind::Curve {
                            radius,
                            left,
                            cant,
                            exit: true,
                        },
                    ));
                }
            }
        }
        self.samples.clear();
        self.turn = 0.;
    }
}
fn curves(c: &Course, out: &mut Vec<WaysideSite>) {
    let mut t = Turn {
        start: 0.,
        end: 0.,
        turn: 0.,
        samples: vec![],
    };
    let mut d = 16.;
    while d < c.length - 16. {
        let k = (c.curvature(d - 12.) + 2. * c.curvature(d) + c.curvature(d + 12.)) / 4.;
        if t.turn != 0. && (d - t.end > 32. || k * t.turn < 0.) {
            t.finish(c, out);
        }
        if !(k.abs() < 1. / 2200.) {
            if t.turn == 0. {
                t.start = d;
                t.turn = js::sign(k);
            }
            t.end = d;
            t.samples.push(k.abs());
        }
        d += 8.;
    }
    t.finish(c, out);
}
fn distances(s: &Platform, t: &Platform, c: &Course, out: &mut Vec<WaysideSite>) {
    // Express and reverse courses use the same base chainage as the map.
    let (a, b) = (s.stop.d / 100., t.stop.d / 100.);
    let mut i = js::min(a, b).ceil();
    while i < js::max(a, b) {
        let d = mix(s.d, t.d, (i - a) / (b - a));
        if i > 0. && (i % 2. == 0. || c.tunnel(d)) {
            out.push(board(d, MarkerKind::Metres { hundreds: i }));
        }
        i += 1.;
    }
}

/// The course that has the masts at `d`, the distance there, and -1 where it runs against
/// this one. The same as in `rail_signals::places::mast`.
fn masts_of(c: &Course, d: f64) -> (&Course, f64, f64) {
    if let Some(lane) = &c.track.lane {
        let (line, at, way) = masts_of(&lane.course, lane.reference(d));
        return (line, at, -way);
    }
    match beside_view(c, d) {
        Some((trunk, at, _)) => masts_of(trunk, at),
        None => (c, d, 1.),
    }
}
/// Keep a clear metre around each mounting point, including cabinets on
/// the tunnel walkway and the concrete bases of the overhead line masts.
///
/// On the shared map the masts are those of the course that lays the track, so that
/// the trains of every line and of both directions have their signals at one place. Where
/// the two roads have levels of their own a train back lays its road itself, with masts
/// counted from its own start. There the posts keep off both rows. They also keep off those
/// of a train back that lays its road in that section, which the course of the masts does
/// not know. 줄기의 옆 노선 표에 든 계통이 줄기를 함께 달리면, 그 상행이 세우는 줄도 모든 계통이 똑같이 피한다.
/// 줄기에 닿거나 떠나는 토막처럼 계통이 스스로 전주를 세우는 곳에서는 그 계통의 줄도 피한다.
fn clear_post(c: &Course, d: f64, mut reserved: Option<&mut HashSet<i64>>) -> f64 {
    let (line, there, way) = if c.line.shared { masts_of(c, d) } else { (c, d, 1.) };
    // One section of the scenery to either side.
    let apart = c.line.shared && !common(line, there - 60., there + 60.);
    // The course of the train back, and whether it counts from the other end than `c`.
    let back = match &c.track.lane {
        Some(_) => Some((c, false)),
        None => c.track.facing.as_ref().map(|f| (&*f.0, true)),
    };
    let in_own_row = |at: f64| {
        let Some((back, turned)) = back.filter(|_| c.line.shared) else { return false };
        in_back_row(back, if turned { c.length - at } else { at })
    };
    // 이 계통의 기준 선형. 전주를 세우는 선형과 같으면 `listed`가 이미 본다.
    let base = c.track.lane.as_ref().map_or(c, |lane| &*lane.course);
    let in_base_row = |at: f64| c.line.shared && !std::ptr::eq(base, line) && in_fore_row(base, c.track.lane.as_ref().map_or(at, |lane| lane.reference(at)));
    for offset in [0., 1.4, -1.4, 2.8, -2.8, 4.2, -4.2] {
        let at = d + way * offset;
        let mounted = there + offset;
        let tunnel = line.tunnel(mounted);
        let grid = mounted / 24.;
        let listed = if tunnel { (grid - js::round(grid)).abs() * 24. < 1.2 } else { in_row(line, mounted) || apart && in_row(line, line.length - mounted) };
        if listed || in_own_row(at) || in_base_row(at) || c.line.shared && in_rider_row(line, mounted) {
            continue;
        }
        let key = js::round(at) as i64;
        if let Some(reserved) = reserved.as_deref_mut() {
            if [key, key - 1, key + 1].iter().any(|k| reserved.contains(k)) {
                continue;
            }
            reserved.insert(key);
        }
        return at;
    }
    d
}
/// 제 선로를 스스로 놓는 상행이 `u` 둘레에 세우는 전주에 가까운가.
fn in_back_row(back: &Course, u: f64) -> bool {
    // The section of the scenery that the post stands in.
    let a = js::floor(u / 60.) * 60.;
    !back.tunnel(u) && in_row(back, u) && !common(back, a, a + 60.)
}
/// 기준 선형 `c`가 스스로 선로를 놓는 토막에서 세우는 전주에 가까운가. 토막은 달리는 열차의 거리로 나뉘므로, 하행의
/// 토막과 이 선형에서 짓는 상행의 토막을 모두 본다.
fn in_fore_row(c: &Course, u: f64) -> bool {
    if c.tunnel(u) || !in_row(c, u) {
        return false;
    }
    let a = js::floor(u / 60.) * 60.;
    lays_itself(c, a, a + 60., common)
        || c.track.facing.as_ref().is_some_and(|back| {
            let b = js::floor((c.length - u) / 60.) * 60.;
            common(&back.0, b, b + 60.) && lays_itself(c, c.length - b - 60., c.length - b, common)
        })
}
/// 줄기 `line`의 상행이나, 줄기를 따라 달리는 다른 계통이 스스로 세우는 전주에 가까운가. 두 선로의 높이가 다른 곳에서 그 상행은 제 끝에서
/// 센 줄을 쓴다. 그 계통만 피하면 구로와 가산디지털단지 사이에서 서동탄행의 신호기가 신창행의 것과 1.4 m 어긋난다.
/// 신창행 자신이 줄기인 곳에서는 줄기의 상행이 그런 줄을 세운다.
/// 1호선 줄기(K1)의 표에는 신창행과 서동탄행이 없어 여기서 보지 못한다. 굴에는 전주가 없으므로 옆 노선을 짓지 않는다.
fn in_rider_row(line: &Course, at: f64) -> bool {
    if line.tunnel(at) {
        return false;
    }
    if line.track.facing.as_ref().is_some_and(|back| in_back_row(&back.0, line.length - at)) {
        return true;
    }
    let others = line.track.others.as_ref().map_or(&[][..], |others| others.courses());
    others.iter().any(|rider| {
        let own = |on: &&On| on.course.line.code == line.line.code && at >= on.at(on.start()) && at <= on.at(on.end());
        let Some(on) = rider.track.trunks.iter().find(own) else { return false };
        let u = at - on.at(0.);
        in_fore_row(rider, u) || rider.track.facing.as_ref().is_some_and(|back| in_back_row(&back.0, rider.length - u))
    })
}
/// Whether a row of masts is close to `d` on the grid of a course that has its own.
fn in_row(c: &Course, d: f64) -> bool {
    from_mast(c, d) < 1.2
}
/// The end of the platform there, which can be that of a line with longer trains.
fn signal_boundary(c: &Course, s: &Platform, side: f64) -> f64 {
    if c.line.code == "K1G" && s.stop.name == "광명" {
        let hall = gwangmyeong_layout(s.d, c.dir);
        return if side < 0. { hall.start } else { hall.end };
    }
    s.d + side * drawn_reach(c, s, side)
}
fn station_pair(
    c: &Course,
    s: &Platform,
    t: &Platform,
    reverse: bool,
    control: Control,
    clearings: &Clearings,
    out: &mut Vec<WaysideSite>,
    heads: &mut Vec<Signal>,
) {
    let dir = if reverse { -1. } else { 1. };
    let single = c
        .track
        .sections
        .as_ref()
        .and_then(|all| all.get(s.index.min(t.index)))
        .and_then(|r| r.single);
    let seen = starting(c, s, dir).map(|u| s.d + dir * u);
    // Beside the track the signals keep to the turnouts of the railway.
    let guards = matches!(control, Control::Ats | Control::Atp);
    let usual = signal_boundary(c, s, dir) + dir * 26.;
    let start = match seen {
        Some(at) => at,
        None if guards => home_signals::starting(c, s, reverse, usual),
        None => usual,
    };
    let end = signal_boundary(c, t, -dir) - dir * 58.;
    // The single roads of Lines 6 and 7 run through to the buffer stop, the
    // one between Munsan and Imjingang through Uncheon.
    let last = single.filter(|_| !matches!(&*c.line.code, "K6" | "K7")).map(|pair| pair[if reverse { 0 } else { 1 }]);
    // A single road that ends just beyond the station behind is not one of this station.
    let approach = last.filter(|last| (last - end) * dir < 0. && js::abs(last - end) < js::abs(last - start)).map_or(end, |last| last - dir * 54.);
    // 2호선의 신호기도 분기기 안쪽에는 서지 않는다. 지하철의 규정은 찾지 못해 같은 거리를 쓴다(추정).
    let approach = if guards || matches!(&*c.line.code, "K2" | "K2S") { home_signals::home(c, s, t, reverse, approach) } else { approach };
    let span = (approach - start) * dir;
    if span < 32. {
        return;
    }
    let colour = trackside(control);
    let distance = match control {
        Control::MetroAts | Control::Mixed => 177.,
        Control::Ats if both_systems(c, s, t) => 660.,
        Control::Ats => 480.,
        Control::Atp => 660.,
        Control::Cbtc => 320.,
        _ => 235.,
    };
    let count = js::max(1., js::round(span / distance));
    let split = single.is_some() || s.siding.is_some() || t.siding.is_some();
    let platform = |p: &Platform| js::or(p.platform.as_deref().map_or(f64::NAN, number), 1.);
    let mut i = 0.;
    while i <= count {
        let d = clear_post(c, mix(start, approach, i / count), None);
        let role = if colour {
            if i == 0. {
                SignalRole::Departure
            } else if i == count {
                SignalRole::Home
            } else {
                SignalRole::Block
            }
        } else if (i == 0. || i == count) && split {
            SignalRole::Route
        } else {
            SignalRole::Circuit
        };
        let id = if i == 0. {
            platform(s)
        } else if i == count {
            platform(t)
        } else {
            count - i
        };
        let station = if i == count { t.index } else { s.index };
        heads.push(Signal {
            d,
            role,
            control,
            reverse,
            id,
            station,
            single: if i == 0. { single } else { None },
            end: d,
            following: d,
            beyond: d,
        });
        // The beacons of one group move together out of the turnouts.
        let mut beacons = |kind, before: &[f64]| {
            let at: Vec<f64> = before.iter().map(|u| d - dir * u).collect();
            let shift = clearings.shift(reverse, &at, Some(d));
            out.extend(at.iter().map(|at| WaysideSite::Beacon(Beacon { d: at + shift, kind, reverse })));
        };
        if control == Control::Atp || both_systems(c, s, t) {
            // Two beacons per group in the rail centreline.
            beacons(BeaconKind::Balise, &[6., 9.]);
        }
        match control {
            Control::Ats | Control::MetroAts | Control::Mixed => beacons(BeaconKind::Ats, &[20.]),
            Control::Cbtc if i != count => beacons(BeaconKind::Tag, &[7.]),
            _ => {}
        }
        i += 1.;
    }
    if matches!(control, Control::Ato | Control::Mixed | Control::Cbtc) {
        let front = if reverse { t.meets } else { t.berth } + dir * c.half_train;
        for delta in [112., 56., 22., 5.] {
            let d = front - dir * delta;
            out.push(WaysideSite::Beacon(Beacon {
                d: d + clearings.shift(reverse, &[d], None),
                kind: BeaconKind::Stop,
                reverse,
            }));
        }
    }
}

/// Everything beside the track of a course, in order of distance. Made once
/// per course and shared by the chunk builders.
#[derive(Clone, Debug, PartialEq)]
pub struct WaysidePlan {
    pub sites: Vec<WaysideSite>,
}
impl WaysidePlan {
    pub fn new(c: &Course) -> Self {
        Self { sites: build(c) }
    }
    /// The plan kept with its course.
    pub fn of(c: &Course) -> Arc<Self> {
        c.memo.get(|| Self::new(c))
    }
    /// The sites from `a` up to, but not including, `z`.
    pub fn sites_in(&self, a: f64, z: f64) -> &[WaysideSite] {
        let from = self.sites.partition_point(|s| s.d() < a);
        let count = self.sites[from..].partition_point(|s| s.d() < z);
        &self.sites[from..from + count]
    }
}
fn build(c: &Course) -> Vec<WaysideSite> {
    let mut out = vec![];
    let (mut forward, mut back) = (vec![], vec![]);
    // The cab passes each board when the formation centre reaches the event.
    for section in changeover_sections(c) {
        let entry = section.start + c.half_train;
        let warning = entry - CHANGEOVER_WARNING;
        if let Some(signal) = section.signal {
            out.push(board(
                warning,
                MarkerKind::Transition {
                    to: if signal == SignalSystem::Ats { Control::Ats } else { Control::Atc },
                },
            ));
        }
        if let Some(to) = section.power {
            let (warning, coast) = if WEB_LOOK { (warning, entry) } else { (entry - FOREWARNED, entry - COASTING) };
            if !WEB_LOOK {
                out.push(board(
                    entry,
                    MarkerKind::Power {
                        action: PowerAction::Section,
                        to,
                    },
                ));
            }
            out.push(board(
                warning,
                MarkerKind::Power {
                    action: PowerAction::Warning,
                    to,
                },
            ));
            out.push(board(
                coast,
                MarkerKind::Power {
                    action: PowerAction::Coast,
                    to,
                },
            ));
            out.push(board(
                section.end + c.half_train,
                MarkerKind::Power {
                    action: PowerAction::Resume,
                    to,
                },
            ));
        }
    }
    let clearings = Clearings::new(c);
    for pair in c.stations.windows(2) {
        let (s, t) = (&pair[0], &pair[1]);
        let control = control_at(&c.line.code, &s.stop.code, &t.stop.code);
        station_pair(c, s, t, false, control, &clearings, &mut out, &mut forward);
        station_pair(c, t, s, true, control, &clearings, &mut out, &mut back);
        distances(s, t, c, &mut out);
    }
    // A terminal must still show a stop signal beyond its buffer end.
    for heads in [&mut forward, &mut back] {
        let Some(first) = heads.first().copied() else { continue };
        let reverse = first.reverse;
        let terminal = &c.stations[if reverse { 0 } else { c.stations.len() - 1 }];
        let control = if reverse { first.control } else { heads.last().unwrap().control };
        let side = if reverse { -1. } else { 1. };
        let d = clear_post(c, signal_boundary(c, terminal, side) + side * 24., None);
        if trackside(control) {
            heads.push(Signal {
                d,
                role: SignalRole::Departure,
                control,
                reverse,
                id: 1.,
                station: terminal.index,
                end: d,
                following: d,
                beyond: d,
                single: None,
            });
        }
        heads.sort_by(|a, b| if a.reverse { b.d.total_cmp(&a.d) } else { a.d.total_cmp(&b.d) });
        for i in 0..heads.len() {
            let beyond = if heads[i].reverse { -180. } else { c.length + 180. };
            heads[i].end = heads.get(i + 1).map_or(beyond, |h| h.d);
            heads[i].following = heads.get(i + 2).map_or(beyond, |h| h.d);
            heads[i].beyond = heads.get(i + 3).map_or(beyond, |h| h.d);
            out.push(WaysideSite::Signal(heads[i]));
        }
    }
    for zone in &c.track.zones {
        let d = zone[0];
        if d > 0. && d < c.length && c.limit(d - 3.) != c.limit(d + 3.) {
            out.push(board(d, MarkerKind::Speed { limit: c.limit(d + 3.) }));
        }
    }
    gradients(c, &mut out);
    curves(c, &mut out);
    out.sort_by(|a, b| a.d().total_cmp(&b.d()));
    if !c.stations.is_empty() {
        // The two-track template does not represent the eight roads inside
        // Gwangmyeong. Its dedicated hall supplies the internal equipment.
        if c.line.code == "K1G"
            && let Some(st) = c.stations.iter().find(|s| s.stop.name == "광명")
        {
            let hall = gwangmyeong_layout(st.d, c.dir);
            out.retain(|m| !(m.d() >= hall.start - 5. && m.d() <= hall.end + 5.));
        }
        let mut reserved: HashSet<i64> = forward.iter().chain(&back).map(|h| js::round(h.d) as i64).collect();
        for site in &mut out {
            let WaysideSite::Marker(m) = site else { continue };
            // The plate still reports the alignment at d. Only the physical
            // support shifts a few metres to avoid the nearby obstruction.
            let mut post = m.d;
            if c.line.code == "Kh" {
                let st = c.nearest(post);
                let side = if post < st.d { -1. } else { 1. };
                if st.outside && (post - st.d).abs() < platform_reach(c, st, side) + 6. {
                    post = platform_end(c, st, side) + side * 6.;
                }
            }
            m.post = Some(clear_post(c, post, Some(&mut reserved)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the shared map a signal is at one place for the trains of both lines over the same
    /// rails and for both directions, and it keeps off the masts of the course that has them.
    #[test]
    fn signals_have_one_place_on_the_shared_map() {
        use crate::scene::rail_signals::places::mast;
        use crate::seoul::network::{Database, make_departure};
        use crate::seoul::trunk::Home;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (mut wrong, mut count): (Vec<String>, usize) = (vec![], 0);
        for (line, from, to) in [("K1S", "연천", "구로"), ("K1D", "의정부", "병점"), ("Kd", "한대앞", "오이도")] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = make_departure(&db, line, start, dir, None, None, true);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let place = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
                let (a, z): (f64, f64) = (place(from).min(place(to)), place(from).max(place(to)));
                for site in WaysidePlan::of(&c).sites_in(a, z) {
                    let WaysideSite::Signal(h) = site else { continue };
                    let home = Home::of(&c, h.d, h.d, |_, _, _| true);
                    if h.role == SignalRole::Circuit || Arc::ptr_eq(&home.course, &c) {
                        continue;
                    }
                    count += 1;
                    let at: f64 = home.reference(h.d);
                    let near = |s: &WaysideSite| match s {
                        WaysideSite::Signal(o) if o.reverse == (h.reverse != home.mirrored()) => Some((o.d - at).abs()),
                        _ => None,
                    };
                    let off: f64 = WaysidePlan::of(&home.course).sites.iter().filter_map(near).fold(f64::INFINITY, f64::min);
                    if off > 1.0_f64 {
                        wrong.push(format!("{line} {dir:+} {:.1} {:?}: {off:.1} m from that of {}", h.d, h.role, home.course.line.code));
                    }
                    if !c.tunnel(h.d) && mast(&c, h.d) {
                        wrong.push(format!("{line} {dir:+} {:.1}: in a mast", h.d));
                    }
                }
            }
        }
        println!("{count} signals");
        assert!(count > 100 && wrong.is_empty(), "{count} {wrong:#?}");
    }

    /// 2호선을 한 지도로 켜면 한 선로의 신호기와 지상자가 그 선로를 달리는 열차의 계획과
    /// 건너편 열차의 계획에서 같은 자리에 선다. 순환의 이음매 너머에 적힌 것까지 본다.
    #[test]
    fn line_two_has_one_set_of_signals_for_both_directions() {
        // 방향마다 제 선형으로 달리는 동안에는 자리가 저마다 다르다.
        if !crate::seoul::map::on("K2") {
            return println!("2호선은 아직 한 지도로 옮기지 않음");
        }
        use crate::seoul::network::{Database, departure};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [first, second] = [1.0_f64, -1.0_f64].map(|dir| {
            let (plan, tracks) = departure(&db, "K2", 0, dir, None, None);
            Course::new(&plan.line, dir, &tracks)
        });
        assert!(second.track.lane.is_some(), "no lane");
        // 종류와 기준 선형의 거리.
        let list = |c: &Course, reverse: bool| -> Vec<(String, f64)> {
            let at = |d: f64| c.track.lane.as_ref().map_or(d, |lane| lane.reference(d));
            let plan = WaysidePlan::of(c);
            let sites = plan.sites.iter().filter_map(|s| match s {
                WaysideSite::Signal(h) if h.reverse == reverse => Some((format!("{:?}", h.role), at(h.d))),
                WaysideSite::Beacon(b) if b.reverse == reverse => Some((format!("{:?}", b.kind), at(b.d))),
                _ => None,
            });
            let mut out: Vec<(String, f64)> = sites.collect();
            out.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
            out
        };
        for reverse in [false, true] {
            let (own, other) = (list(&first, reverse), list(&second, !reverse));
            assert!(!own.is_empty() && own.len() == other.len(), "{reverse}: {} and {}", own.len(), other.len());
            let wrong: Vec<_> = own.iter().zip(&other).filter(|(a, b)| a.0 != b.0 || (a.1 - b.1).abs() > 1.0_f64).collect();
            assert!(wrong.is_empty(), "{reverse}: {wrong:#?}");
        }
    }

    /// Where the two roads have levels of their own, a train back lays its road itself, with
    /// masts on a grid of its own. Signals keep off the masts of the course that lays the road.
    #[test]
    fn signals_keep_off_the_masts_of_the_road_that_is_laid() {
        use crate::scene::way::common;
        use crate::seoul::network::{Database, departure, seoul_network};
        use crate::seoul::trunk::Home;
        // The scenery is built in sections of this length.
        const SECTION: f64 = 60.;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (mut wrong, mut count, mut own): (Vec<String>, usize, usize) = (vec![], 0, 0);
        for line in seoul_network(&db).iter().filter(|l| crate::seoul::map::on(&l.code)) {
            for dir in [1.0_f64, -1.0_f64] {
                let start: usize = if dir > 0.0_f64 || line.code == "K2" { 0 } else { line.stops.len() - 1 };
                let (plan, tracks) = departure(&db, &line.code, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                for site in &WaysidePlan::of(&c).sites {
                    let WaysideSite::Signal(h) = site else { continue };
                    let st = c.nearest(h.d);
                    let hidden = (st.d - h.d).abs() < drawn_reach(&c, st, h.d - st.d) + 1.2_f64;
                    if h.role == SignalRole::Circuit || hidden || c.tunnel(h.d) {
                        continue;
                    }
                    let a: f64 = js::floor(h.d / SECTION) * SECTION;
                    let home = Home::of(&c, a, a + SECTION, common);
                    let at: f64 = home.reference(h.d);
                    if home.course.tunnel(at) {
                        continue;
                    }
                    count += 1;
                    own += usize::from(c.track.lane.is_some() && Arc::ptr_eq(&home.course, &c));
                    let off: f64 = from_mast(&home.course, at);
                    if off < 1.199_f64 {
                        wrong.push(format!("{} {dir:+} {:.1} {:?}: {off:.2} m from a mast of {home:?}", line.code, h.d, h.role));
                    }
                }
            }
        }
        println!("{count} signals, {own} beside a road that a train back lays itself");
        assert!(count > 0 && wrong.is_empty(), "{count} {wrong:#?}");
    }

    /// The same asked everywhere, also for a line that does not ride the shared map yet, on the
    /// course that owns its masts: the place found is clear of the rows of both directions.
    #[test]
    fn posts_keep_off_the_masts_of_both_roads() {
        use crate::seoul::network::{Database, make_departure};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut count: usize = 0;
        for line in ["K1S", "K4"] {
            let (plan, tracks) = make_departure(&db, line, 0, 1.0_f64, None, None, true);
            let c = Course::new(&plan.line, 1.0_f64, &tracks);
            for i in 0..c.length as usize {
                let d: f64 = i as f64;
                if c.beside(d) == 0.0_f64 || c.tunnel(d) || !std::ptr::eq(masts_of(&c, d).0, &c) {
                    continue;
                }
                let at: f64 = clear_post(&c, d, None);
                if c.tunnel(at) || common(&c, at, at) {
                    continue;
                }
                count += 1;
                assert!(!in_row(&c, at) && !in_row(&c, c.length - at), "{line} {d}: {at}");
            }
        }
        assert!(count > 0);
    }
}
