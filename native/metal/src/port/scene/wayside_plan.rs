//! Port of `src/scene/waysidePlan.ts`.
//!
//! SR 도시철도 시스템 일반 (2022), table 6-3, figures 6-11, 6-33,
//! 6-38, 8-17 to 8-19 and 8-22. Seoul's OA-13229 inventory (2026-02) records
//! ATS equipment on Lines 1 and 2, including the secondary system on 2.
//! These are visual placements on our alignment, not signalling survey data.
use std::collections::HashSet;
use std::sync::Arc;

use super::catenary::{ORIGIN, SPAN as MAST_SPAN};
use super::gwangmyeong::gwangmyeong_layout;
use super::home_signals;
use super::turnout::{platform_end, platform_reach, rail_centre};
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::mix;
use crate::seoul::trunk::beside_view;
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
    Resume,
}
impl PowerAction {
    pub fn name(self) -> &'static str {
        match self {
            PowerAction::Warning => "warning",
            PowerAction::Coast => "coast",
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
        "Kd" => {
            if js::min(tail(previous), tail(next)) >= 245. {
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
/// Lines with the equipment of both ATS and ATP beside the track.
fn both_systems(line: &str) -> bool {
    matches!(line.get(..2).unwrap_or(line), "Kc" | "Kf" | "Kh")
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
            out.push(board(
                start,
                MarkerKind::Grade {
                    gradient,
                    length: js::round(run - ease),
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

/// Keep a clear metre around each mounting point, including cabinets on
/// the tunnel walkway and the concrete bases of the overhead line masts.
fn clear_post(c: &Course, d: f64, mut reserved: Option<&mut HashSet<i64>>) -> f64 {
    for offset in [0., 1.4, -1.4, 2.8, -2.8, 4.2, -4.2] {
        let at = d + offset;
        let tunnel = c.tunnel(at);
        let grid = at / 24.;
        if if tunnel { (grid - js::round(grid)).abs() * 24. < 1.2 } else { mast(c, at) } {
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
/// Whether a row of masts is close, on the grid of the course that draws them.
pub(crate) fn mast(c: &Course, d: f64) -> bool {
    if let Some(lane) = &c.track.lane {
        return mast(&lane.course, lane.reference(d));
    }
    if let Some((trunk, at, _)) = beside_view(c, d) {
        return mast(trunk, at);
    }
    let grid = (d - ORIGIN) / MAST_SPAN;
    (grid - js::round(grid)).abs() * MAST_SPAN < 1.2
}
fn signal_boundary(c: &Course, s: &Platform, side: f64) -> f64 {
    if c.line.code == "K1G" && s.stop.name == "광명" {
        let hall = gwangmyeong_layout(s.d, c.dir);
        return if side < 0. { hall.start } else { hall.end };
    }
    platform_end(c, s, side)
}
fn station_pair(
    c: &Course,
    s: &Platform,
    t: &Platform,
    reverse: bool,
    control: Control,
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
    // Beside the track the signals keep to the turnouts of the railway.
    let guards = matches!(control, Control::Ats | Control::Atp);
    let start = signal_boundary(c, s, dir) + dir * 26.;
    let start = if guards { home_signals::starting(c, s, reverse, start) } else { start };
    let end = signal_boundary(c, t, -dir) - dir * 58.;
    // The single roads of Lines 6 and 7 run through to the buffer stop, the
    // one between Munsan and Imjingang through Uncheon.
    let last = single.filter(|_| !matches!(&*c.line.code, "K6" | "K7")).map(|pair| pair[if reverse { 0 } else { 1 }]);
    // A single road that ends just beyond the station behind is not one of this station.
    let approach = last.filter(|last| (last - end) * dir < 0. && js::abs(last - end) < js::abs(last - start)).map_or(end, |last| last - dir * 54.);
    let approach = if guards { home_signals::home(c, s, t, reverse, approach) } else { approach };
    let span = (approach - start) * dir;
    if span < 32. {
        return;
    }
    let colour = trackside(control);
    let distance = match control {
        Control::MetroAts | Control::Mixed => 177.,
        Control::Ats if both_systems(&c.line.code) => 660.,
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
        let mut beacon = |kind, d| out.push(WaysideSite::Beacon(Beacon { d, kind, reverse }));
        if control == Control::Atp || both_systems(&c.line.code) {
            // Two beacons per group in the rail centreline.
            for delta in [6., 9.] {
                beacon(BeaconKind::Balise, d - dir * delta);
            }
        }
        match control {
            Control::Ats | Control::MetroAts | Control::Mixed => beacon(BeaconKind::Ats, d - dir * 20.),
            Control::Cbtc if i != count => beacon(BeaconKind::Tag, d - dir * 7.),
            _ => {}
        }
        i += 1.;
    }
    if matches!(control, Control::Ato | Control::Mixed | Control::Cbtc) {
        let front = t.d + dir * c.half_train;
        for delta in [112., 56., 22., 5.] {
            out.push(WaysideSite::Beacon(Beacon {
                d: front - dir * delta,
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
            out.push(board(
                warning,
                MarkerKind::Power {
                    action: PowerAction::Warning,
                    to,
                },
            ));
            out.push(board(
                entry,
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
    for pair in c.stations.windows(2) {
        let (s, t) = (&pair[0], &pair[1]);
        let control = control_at(&c.line.code, &s.stop.code, &t.stop.code);
        station_pair(c, s, t, false, control, &mut out, &mut forward);
        station_pair(c, t, s, true, control, &mut out, &mut back);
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
    use crate::oracle::{Value, check, course};

    fn role(role: SignalRole) -> &'static str {
        match role {
            SignalRole::Departure => "departure",
            SignalRole::Home => "home",
            SignalRole::Block => "block",
            SignalRole::Circuit => "circuit",
            SignalRole::Route => "route",
        }
    }
    fn site(site: &WaysideSite) -> Value {
        match site {
            WaysideSite::Signal(h) => Value::object([
                ("kind", "signal".into()),
                ("d", h.d.into()),
                ("role", role(h.role).into()),
                ("control", h.control.name().into()),
                ("reverse", h.reverse.into()),
                ("id", h.id.into()),
                ("station", h.station.into()),
                ("single", h.single.into()),
                ("end", h.end.into()),
                ("following", h.following.into()),
            ]),
            WaysideSite::Beacon(b) => {
                let kind = match b.kind {
                    BeaconKind::Ats => "ats",
                    BeaconKind::Balise => "balise",
                    BeaconKind::Stop => "stop",
                    BeaconKind::Tag => "tag",
                };
                Value::object([("kind", kind.into()), ("d", b.d.into()), ("reverse", b.reverse.into())])
            }
            WaysideSite::Marker(m) => {
                let (kind, mut rest): (&str, Vec<(&str, Value)>) = match m.kind {
                    MarkerKind::Grade { gradient, length } => ("grade", vec![("gradient", gradient.into()), ("length", length.into())]),
                    MarkerKind::Curve { radius, left, cant, exit } => {
                        let exit = exit.then_some(true);
                        (
                            "curve",
                            vec![
                                ("radius", radius.into()),
                                ("left", left.into()),
                                ("cant", cant.into()),
                                ("exit", exit.into()),
                            ],
                        )
                    }
                    MarkerKind::Metres { hundreds } => ("metres", vec![("hundreds", hundreds.into())]),
                    MarkerKind::Speed { limit } => ("speed", vec![("limit", limit.into())]),
                    MarkerKind::Power { action, to } => ("power", vec![("action", action.name().into()), ("to", to.name().into())]),
                    MarkerKind::Transition { to } => ("transition", vec![("to", to.name().into())]),
                };
                rest.extend([("kind", kind.into()), ("d", m.d.into()), ("post", m.post.into())]);
                Value::Object(rest.into_iter().map(|(k, v)| (k.into(), v)).collect())
            }
        }
    }
    #[test]
    fn every_site_equals_the_web() {
        check("scene/wayside_plan", |case, input| {
            if case == "control" {
                let of = |p: &Value| {
                    let name = control_at(p[0].text(), p[1].text(), p[2].text()).name();
                    Value::from(if both_systems(p[0].text()) { "atp" } else { name })
                };
                return Value::List(input.list().iter().map(of).collect());
            }
            let c = course(input);
            let plan = WaysidePlan::new(&c);
            // Consecutive chunks meet without a gap or an overlap.
            let starts = (0..).map(|i| -200. + 60. * i as f64).take_while(|a| *a < c.length + 200.);
            let parts: Vec<_> = starts.flat_map(|a| plan.sites_in(a, a + 60.)).collect();
            assert!(
                parts
                    .iter()
                    .copied()
                    .eq(plan.sites.iter().filter(|s| s.d() >= -200. && s.d() < c.length + 200.))
            );
            // The record has only ATP where there are both.
            let recorded = |s: &WaysideSite| match *s {
                WaysideSite::Beacon(b) if both_systems(&c.line.code) && matches!(b.kind, BeaconKind::Ats) => None,
                WaysideSite::Signal(h) if both_systems(&c.line.code) => Some(site(&WaysideSite::Signal(Signal { control: Control::Atp, ..h }))),
                _ => Some(site(s)),
            };
            Value::List(plan.sites.iter().filter_map(recorded).collect())
        });
    }
}
