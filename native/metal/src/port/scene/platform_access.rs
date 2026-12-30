//! src/scene/platform-access.ts
use super::geometry::{Batch, BoxCall, P};
use super::open_station::Apron;
use super::split_side::same_side;
use super::stations::arex_belts;
use super::stations::everline::{side_belt, twin_well};
use super::stations::ground_houses::{GROUND_WAY, TERMINAL_RUN, ground_gate, terminal_gate};
use super::turnout::platform_end;
use super::way::{gap_at, siding_at};
use crate::seoul::trunk::Home;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::memo::Memo;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Lines 3 and 4 with stairs leading down from the platform, and Yongdap,
/// whose hall is at street level under the tracks (19105, 27099, 34472).
const LINE_STAIRS: [&str; 12] = ["211-1", "314", "316", "319", "409", "410", "411", "412", "431", "444", "446", "447"];
const LOW_CONCOURSE: [&str; 71] = ["장기주차장", "합동청사", "파라다이스시티", "워터파크", "용유", "소요산", "청산", "부평", "동암", "주안", "동인천", "세류", "세마", "덕정", "덕계", "녹양", "가능", "동두천중앙", "지행", "양주", "아산", "탕정", "온양온천", "망월사", "도봉", "방학", "보산", "갈매", "남영", "성수", "당산", "구의", "강변", "뚝섬", "신대방", "대림", "구로디지털단지", "잠실나루", "삼동", "경기광주", "곤지암", "이천", "부발", "세종대왕릉", "여주", "검단오류", "왕길", "검바위", "인천대공원", "고잔", "상록수", "중앙", "초지", "정왕", "원인재", "호구포", "월곶", "인천논현", "소래포구", "남동인더스파크", "달월", "어천", "소사", "쌍용", "배방", "신창", "도봉산", "광운대", "석계", "대방", "신길"];
/// The digits after a one-letter prefix.
fn numbered(code: &str, prefix: &str) -> Option<u32> {
    let digits = code.strip_prefix(prefix)?;
    (digits.len() == 3 && digits.bytes().all(|c| c.is_ascii_digit())).then(|| digits.parse().unwrap())
}
pub fn below_concourse(st: &Platform) -> bool {
    let code = &*st.stop.code;
    LINE_STAIRS.contains(&code)
        // AREX evacuation diagrams show both platforms above the concourse.
        || matches!(code, "212" | "K233" | "710" | "335" | "A06" | "A07" | "A08" | "I207" | "I110" | "K111" | "K113")
        // Stairs lead down from these Gyeongchun and Jungang platforms. Sareung,
        // Cheonmasan, Chuncheon, Yangsu, Asin and Yangpyeong to Jipyeong have the
        // concourse overhead. So do Munsan and Geumneung to Goksan, but not Geumchon,
        // Wollong and Paju. Jungnang, Sangbong, Guri, Yangjeong and Korea Aerospace
        // University also have it below, and Dorasan has glazed stairwells down
        // from the platforms and nothing over the tracks.
        || matches!(numbered(code, "K"), Some(119 | 120 | 123 | 125 | 127..=129 | 131 | 132 | 134 | 318 | 331 | 333 | 334 | 338))
        || matches!(numbered(code, "P"), Some(124 | 125 | 127 | 128 | 130..=139))
        || stairs_back(st)
        // U Line exit signs point down. Hoeryong and the depot platform have the
        // gates beside the platform, so no stairs are drawn there.
        || matches!(numbered(code, "U"), Some(110 | 112..=125))
        || matches!(numbered(code, "Y"), Some(110 | 112..=123))
        || LOW_CONCOURSE.contains(&&*st.stop.name)
}
/// The stairs of Sinnae lead down to the hall as well (45534, 45536, 32847). They
/// go towards Mangu, because Line 6 crosses under the platforms on the other side.
/// The photographs do not tell the direction, so it is an estimate.
pub fn stairs_back(st: &Platform) -> bool {
    !WEB_LOOK && st.stop.code == "P122"
}
/// Halls under the platforms of Line 1 with the platform for Incheon and Sinchang on the left
/// of somebody before the gates, so that they lie towards Seoul from their stairs (32210,
/// 32199, 31351, 30868, 31543, 31539). No photograph tells the side at Daebang. The other
/// way its hall would stand on the road of the underpass, which has 2 m below the floor.
fn gates_face_down(code: &str) -> bool {
    matches!(code, "102" | "105" | "114" | "137" | "154" | "P173" | "P174")
}
/// Which way along the course the stairs down lead. On Line 1 the hall stays in its place for
/// the trains both ways. Where no photograph tells its side it lies away from Seoul.
pub fn stairs_way(c: &Course, st: &Platform) -> f64 {
    if stairs_back(st) {
        -c.dir
    } else if WEB_LOOK || !c.line.code.starts_with("K1") {
        1.
    } else if gates_face_down(&st.stop.code) {
        -c.dir
    } else {
        c.dir
    }
}
/// From the middle of the platforms of Sinnae towards Chuncheon to the middle of
/// the stairs. It keeps the hall off the road at one end and the stairs off
/// Line 6 at the other.
pub const BACK_ACCESS: f64 = 7.;
/// Uncheon and Imjingang stand level with their platforms: the photographs
/// show gates and doors at the back of the platform and no stairs.
pub fn level_gates(c: &Course, st: &Platform) -> bool {
    matches!(&*c.line.code, "KcN" | "KcD") && matches!(&*st.stop.code, "K336" | "K337")
}

// Absolute chainage, c.place lateral coordinates, rail-relative floor heights.
// A level connection (steps === 0) leads into a concourse or an exit passage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlatformExit {
    pub d: f64,
    pub x: f64,
    pub y: f64,
    pub end_d: f64,
    pub end_x: f64,
    pub end_y: f64,
    pub width: f64,
    pub steps: f64,
}
/// The edge of a platform in layout coordinates, and the side of the platform
/// there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub x: f64,
    pub s: f64,
}
impl Face {
    /// Where the train on the opposite road stops, seen from the course of the
    /// model. `at` is the distance there.
    pub fn beside(map: &Course, at: f64, st: &Platform) -> Self {
        Self { x: gap_at(map, at) - st.side * st.edge, s: -st.side }
    }
    pub fn is(&self, x: f64, s: f64) -> bool {
        js::abs(self.x - x) < 0.05 && self.s == s
    }
    fn on(&self, left: f64, right: f64) -> bool {
        self.is(if self.s > 0. { left } else { right }, self.s)
    }
}
/// Whether the train on the reference course, or that on its lane, stops at a
/// platform between two edges. Both see the same boards.
pub fn served(c: &Course, st: &Platform, left: f64, right: f64) -> bool {
    let near = left <= st.edge + 0.05 && right >= -st.edge - 0.05;
    let s = if st.siding.as_deref() == Some("beside") {
        // The island lies between the two roads out, and the platform back beyond its own road,
        // whichever side the doors of this train are on (Uijeongbu, Kwangwoon University, Byeongjeom).
        1.
    } else if same_side(c, st) {
        st.side
    } else {
        -st.side
    };
    near || Face { x: gap_at(c, st.d) + s * st.edge, s }.on(left, right)
}
/// Whether the train of the player stops at a platform between two edges.
pub fn boarded(b: &Batch, st: &Platform, left: f64, right: f64) -> bool {
    match b.far {
        Some(face) => face.on(left, right),
        None => left <= st.edge + 0.05 && right >= -st.edge - 0.05,
    }
}
/// By platform index: the web keys a `WeakMap` with the platform object.
#[derive(Default)]
struct Paths(RwLock<HashMap<usize, Arc<Vec<PlatformExit>>>>);
fn paths(memo: &Memo) -> Arc<Paths> {
    memo.get(Paths::default)
}
pub fn platform_exits(c: &Course, st: &Platform) -> Arc<Vec<PlatformExit>> {
    paths(&c.memo).0.read().unwrap().get(&st.index).cloned().unwrap_or_default()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tread {
    d: f64,
    x: f64,
    y: f64,
    w: f64,
    l: f64,
}

pub fn set_platform_exits(c: &Course, st: &Platform, list: Vec<PlatformExit>) {
    paths(&c.memo).0.write().unwrap().insert(st.index, Arc::new(list));
}

// The existing 14 m opening has guard rails and tactile paving at d-7*dir.
// Use two flights with a level landing, down to the underpass.
const STEP_COUNT: f64 = 38.;
const RISER: f64 = 0.156;
pub const UNDERPASS_DROP: f64 = STEP_COUNT * RISER;
pub fn underpass_steps(b: &Batch, d: f64, x: f64, f: f64) {
    underpass_steps_facing(b, d, x, f, 1., STAIR_HALF)
}
/// Half the width of the usual opening for stairs down.
pub const STAIR_HALF: f64 = 1.08;
/// `half` is half the width of the flight.
pub fn underpass_steps_facing(b: &Batch, d: f64, x: f64, f: f64, dir: f64, half: f64) {
    b.box_(Mat::RUBBER, d, x, f - 6.17, 2. * half, 0.039, 14.02, 0x202423);
    for i in 0..STEP_COUNT as usize {
        let i = i as f64;
        let landing = if i == 18. { 1.14 } else { 0. };
        let at = d + dir * (-7. + (i + 0.5) * 0.32 + (if i > 18. { 1.14 } else { 0. }) + landing / 2.);
        let top = f - (i + 1.) * RISER;
        b.box_(Mat::GRANITE, at, x, top - 0.115, 2. * half - 0.04, 0.23, 0.322 + landing, 0xb7b7b2);
        b.box_(Mat::STEEL, at - dir * (0.137 + landing / 2.), x, top + 0.002, 2. * half - 0.06, 0.008, 0.04, 0xd6d4d0);
    }
    b.box_(Mat::RUBBER, d + dir * 6.65, x, f - UNDERPASS_DROP - 0.066, 2. * half - 0.02, 0.132, 0.7, 0x313339);
    for side in [-1., 1.] {
        b.box_(Mat::CEMENT, d, x + side * half, f - 3., 0.052, 6., 14., 0xa9adab);
    }
}

/// An opening 14 m long in a platform, for stairs down.
#[derive(Clone, Copy)]
pub struct Well {
    pub d: f64,
    /// Half the width.
    pub half: f64,
    /// Half the length.
    pub run: f64,
    /// Its middle, where no other platform repeats the opening.
    pub x: Option<f64>,
}
impl Well {
    pub const fn new(d: f64, half: f64) -> Self {
        Self { d, half, run: 7., x: None }
    }
}
/// Lay a slab in pieces around the stair openings that every platform centred
/// on `mids` repeats. `lay` receives the start, end, left and right of a piece.
pub fn pierce(a: f64, z: f64, left: f64, right: f64, wells: &[Well], mids: &[f64], mut lay: impl FnMut(f64, f64, f64, f64)) {
    let mut start = a;
    for Well { d, half, run, x: own } in wells {
        lay(start, d - run, left, right);
        let mut x = left;
        for mid in own.as_ref().map_or(mids, std::slice::from_ref) {
            // A platform beside the slab leaves it whole.
            if mid + half <= left || mid - half >= right {
                continue;
            }
            if mid - half > x + 0.01 {
                lay(d - run, d + run, x, mid - half);
            }
            x = mid + half;
        }
        if right > x + 0.01 {
            lay(d - run, d + run, x, right);
        }
        start = d + run;
    }
    lay(start, z, left, right);
}

/// Length of the passage at the foot of the steps.
const PASSAGE_RUN: f64 = 2.65;
/// The cut face of the platform and deck above the foot of the steps. Without
/// a ticket hall below, a short tiled passage turns away out of sight.
pub fn underpass_end(b: &Batch, d: f64, x: f64, f: f64, hall: bool) {
    underpass_end_facing(b, d, x, f, hall, 1.)
}
/// `dir` is the way down, as for `underpass_steps_facing`.
pub fn underpass_end_facing(b: &Batch, d: f64, x: f64, f: f64, hall: bool, dir: f64) {
    let foot = f - UNDERPASS_DROP;
    let head = foot + 2.5;
    let end = d + dir * 7.;
    b.box_(Mat::CEMENT, end + dir * 0.05, x, (f - 0.15 + head) / 2., 2.21, f - 0.15 - head, 0.1, 0xa9adab);
    if hall {
        return;
    }
    let run = PASSAGE_RUN - 0.05;
    let mid = end + dir * (run / 2.);
    b.box_(Mat::GRANITE, mid, x, foot - 0.066, 2.2, 0.132, run, 0xb7b7b2);
    b.box_(Mat::BASE, mid, x, head + 0.06, 2.2, 0.12, run, 0xd8d8d2);
    b.box_(Mat::LAMP, mid, x, head - 0.02, 0.16, 0.04, 1.8, 0xf6f3e8);
    b.box_(Mat::BASE, end + dir * run, x, (foot + head) / 2., 2.2, head - foot, 0.1, 0xd5d3ca);
    for side in [-1., 1.] {
        b.box_(Mat::BASE, mid, x + side * 1.1, (foot + head) / 2., 0.06, head - foot, run, 0xd5d3ca);
    }
}

/// Half widths of a stairwell.
pub struct Stairwell {
    /// Towards the track.
    pub inner: f64,
    /// Towards the wall.
    pub outer: f64,
}
/// Gyeyang has an escalator beside the stairs, so its opening reaches the
/// wall-side columns, and so have most stops of the EverLine. Every other
/// surface station keeps the common opening.
pub fn stairwell(c: &Course, st: &Platform) -> Stairwell {
    if let Some(belt) = side_belt(c, st) {
        return belt.opening();
    }
    if let Some(half) = twin_well(c, st) {
        return Stairwell { inner: half, outer: half };
    }
    if let Some(belts) = arex_belts::belts(c, st) {
        return Stairwell { inner: belts.half, outer: belts.half };
    }
    let wide = c.line.code == "Ka" && st.stop.code == "I110";
    Stairwell { inner: STAIR_HALF, outer: if wide { 1.6 } else { STAIR_HALF } }
}

/// Lateral spans of the openings for the steps down to a ticket hall or a
/// street passage, from the middle of the outermost tracks. `gap` is the
/// distance between those tracks.
pub fn stair_holes(c: &Course, st: &Platform, gap: f64) -> Vec<[f64; 2]> {
    if !below_concourse(st) {
        return vec![];
    }
    // Each of a pair of islands lies halfway between its own two tracks.
    let mid = if matches!(st.siding.as_deref(), Some("outer" | "inner")) {
        (gap - js::abs(siding_at(c, st.d))) / 2.
    } else {
        gap / 2. + st.edge + js::max(4.1, js::min(js::or(st.width.unwrap_or(0.), 5.3), 7.7)) / 2.
    };
    let Stairwell { inner, outer } = stairwell(c, st);
    let [l, r] = [false, true].map(|right| mid + arex_belts::outward(c, st, right));
    vec![[-l - outer, -l + inner], [r - inner, r + outer]]
}
/// The same openings from the platforms themselves, in station coordinates.
pub fn apron_holes(aprons: &[Apron]) -> Vec<[f64; 2]> {
    let mid = |p: &Apron| (p.left + p.right) / 2.;
    let mut holes: Vec<_> = aprons.iter().map(|p| [mid(p) - STAIR_HALF, mid(p) + STAIR_HALF]).collect();
    js::sort_by(&mut holes, |p, q| p[0] - q[0]);
    holes
}

/// What a hall that can be walked in leaves open: its distances along the line,
/// its sides and its heights.
#[derive(Clone, Copy)]
pub struct Room {
    pub from: f64,
    pub to: f64,
    pub left: f64,
    pub right: f64,
    pub low: f64,
    pub high: f64,
}
/// A solid ticket hall under the platforms, with a shaft left for each flight
/// and for the passage at its foot. Wells are sorted across the line. A hall
/// that can be walked in leaves its own room open.
#[allow(clippy::too_many_arguments)]
pub fn around_wells(
    b: &Batch, wells: &[[f64; 2]], access: f64, key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, color: u32, room: Option<&Room>,
) {
    let solid = |u: f64, v: f64, p: f64, q: f64, low: f64, high: f64| {
        if v - u > 0.01 && q - p > 0.01 && high - low > 0.01 {
            b.box_(key, (u + v) / 2., (p + q) / 2., (low + high) / 2., q - p, high - low, v - u, color);
        }
    };
    let (a, z) = (d - l / 2., d + l / 2.);
    let (left, right) = (x - w / 2., x + w / 2.);
    let (low, high) = (y - h / 2., y + h / 2.);
    let lo = js::max(a, access - 7.);
    let hi = js::min(z, access + 7. + PASSAGE_RUN);
    let mut cut = wells.iter().filter(|[p, q]| *q > left && *p < right).peekable();
    let part = |u: f64, v: f64, p: f64, q: f64| {
        let meets = |r: &&Room| !(u >= r.to || v <= r.from || p >= r.right || q <= r.left || low >= r.high || high <= r.low);
        let Some(room) = room.filter(meets) else { return solid(u, v, p, q, low, high) };
        let (s, e) = (js::max(u, room.from), js::min(v, room.to));
        let (m, n) = (js::max(p, room.left), js::min(q, room.right));
        solid(u, s, p, q, low, high);
        solid(e, v, p, q, low, high);
        solid(s, e, p, m, low, high);
        solid(s, e, n, q, low, high);
        solid(s, e, m, n, low, js::min(high, room.low));
        solid(s, e, m, n, js::max(low, room.high), high);
    };
    if hi <= lo || cut.peek().is_none() {
        return part(a, z, left, right);
    }
    part(a, lo, left, right);
    part(hi, z, left, right);
    let mut from = left;
    for &[p, q] in cut {
        part(lo, hi, from, p);
        from = js::max(from, q);
    }
    part(lo, hi, from, right);
}

/// Structural deck under both platforms and the tracks. The holes keep the
/// 14 m opening of the steps free through its full depth.
#[allow(clippy::too_many_arguments)]
pub fn under_deck(b: &Batch, d: f64, a: f64, z: f64, lo: f64, hi: f64, holes: impl IntoIterator<Item = [f64; 2]>, color: u32) {
    let strip = |u: f64, v: f64, l: f64, r: f64| {
        b.sweep(Mat::CEMENT, u, v, &[P(l, -1.36), P(l, -0.42), P(r, -0.42), P(r, -1.36)], color, 2.2, 3.2);
    };
    strip(a, d - 7., lo, hi);
    strip(d + 7., z, lo, hi);
    let mut edge = lo;
    for [l, r] in holes.into_iter().chain([[hi, hi]]) {
        if l > edge + 0.01 {
            strip(d - 7., d + 7., edge, l);
        }
        edge = r;
    }
}

/// The same treads used by the station meshes. This covers custom stair
/// locations and handedness without maintaining a second
/// station-by-station set of coordinates.
fn tread(call: &BoxCall, least: f64) -> Option<Tread> {
    let &BoxCall {
        key,
        d,
        x,
        y,
        w,
        h,
        l,
        ry,
        rx,
        rz,
    } = call;
    let turned = js::truthy(ry) || js::truthy(rx) || js::truthy(rz);
    if turned || w < least || w > 5.6 || h < 0.065 || l < 0.21 || l > 1.55 {
        return None;
    }
    let solid = [Mat::GRANITE, Mat::CEMENT, Mat::BASE, Mat::STEEL, Mat::PAINT, Mat::PIER, Mat::IRON, Mat::TILE, Mat::RUBBER, Mat::LIGHT].contains(&key);
    solid.then_some(Tread { d, x, y: y + h / 2., w, l })
}
/// The exits of a station that was built on another course.
pub fn turn_exits(home: &Home, c: &Course, st: &Platform, list: &[PlatformExit]) {
    // The sides of the exits are those of the rails, not of the layout.
    let turn = |d: f64, x: f64| {
        let [own, _] = home.back(d, d);
        (own, home.beside(c, own, x))
    };
    let own = |e: &PlatformExit| {
        let ((d, x), (end_d, end_x)) = (turn(e.d, e.x), turn(e.end_d, e.end_x));
        PlatformExit { d, x, end_d, end_x, ..*e }
    };
    set_platform_exits(c, st, list.iter().map(own).collect());
}
/// `boxes` are the boxes of the station batch, in the order of the calls.
/// `far` is the face on the other side where the train stops instead. A flight
/// that is `divided` by a rail down the middle is walked on the half next to the
/// train. Where escalators are the only way up (`moving`) their narrower steps count.
#[allow(clippy::too_many_arguments)]
pub fn register_exits(c: &Course, st: &Platform, boxes: &[BoxCall], gap: f64, aprons: &[Apron], far: Option<Face>, divided: bool, moving: bool) -> Vec<PlatformExit> {
    let f = c.line.train.floor - 0.026;
    let side = st.side;
    // The edge the train stops at, and the way from it onto the platform.
    let face = far.unwrap_or(Face { x: side * st.edge, s: side });
    let ground = ground_gate(c, st).filter(|gate| side == gate.town);
    // Ways up on steps at least this wide.
    let flights = |least: f64| {
        let mut routes: Vec<PlatformExit> = vec![];
        if ground.is_some() {
            return routes;
        }
        let mut treads: Vec<Tread> = boxes.iter().filter_map(|call| tread(call, least)).collect();
        treads.retain(|t| {
            let behind = match far {
                Some(Face { x, s }) => s * (t.x - x) >= t.w / 2. - 0.14,
                None => side * t.x >= st.edge + t.w / 2. - 0.14,
            };
            behind && js::abs(t.d - st.d) < st.half + 30.
        });
        for &start in &treads {
            if js::abs(start.y - f) > 0.24 || start.l > 0.6 {
                continue;
            }
            for dir in [-1., 1.] {
                let (mut last, mut steps, mut slope) = (start, 1., 0.);
                while steps < 80. {
                    let prev = last;
                    let next = treads.iter().find(|t| {
                        let delta = t.y - prev.y;
                        js::abs((t.d - prev.d) * dir - (prev.l + t.l) / 2.) < 0.047
                            && js::abs(t.x - prev.x) < 0.065
                            && js::abs(t.w - prev.w) < 0.045
                            && js::abs(delta) > 0.07
                            && js::abs(delta) < 0.23
                            && (!js::truthy(slope) || js::abs(delta - slope) < 0.018)
                    });
                    let Some(&next) = next else { break };
                    slope = next.y - last.y;
                    last = next;
                    steps += 1.;
                }
                if steps >= 6. && js::abs(last.y - f) > 0.8 {
                    let dir = js::sign(last.d - start.d);
                    let d = start.d - dir * start.l * 0.5;
                    let end_d = last.d + dir * last.l * 0.5;
                    if routes
                        .iter()
                        .any(|r| js::abs(r.d - d) < 1. && js::abs(r.x - start.x * c.layout_sign(d)) < 0.6)
                    {
                        continue;
                    }
                    routes.push(PlatformExit {
                        d,
                        x: start.x * c.layout_sign(d),
                        y: f,
                        end_d,
                        end_x: last.x * c.layout_sign(end_d),
                        end_y: last.y,
                        width: start.w,
                        steps,
                    });
                }
            }
        }
        routes
    };
    let mut routes = flights(if moving { 0.93 } else { 0.97 });
    if routes.is_empty() && st.siding.as_deref() != Some("bypass") {
        // Terminal hall behind Incheon's staggered buffer stops, the west
        // elevator lobby at Guil, and the flat Namwirye ticket hall.
        let dir = c.dir;
        let sign = c.layout_sign(st.d);
        let mut level = |d: f64, x: f64, end_d: f64, end_x: f64, width: f64| {
            routes.push(PlatformExit {
                d,
                x: x * sign,
                y: f,
                end_d,
                end_x: end_x * sign,
                end_y: f,
                width,
                steps: 0.,
            });
        };
        if let Some(gate) = ground {
            let wall = side * (st.edge + st.width.unwrap_or(0.));
            level(gate.d, wall - side * 0.6, gate.d, wall + side * GROUND_WAY, 2.6);
        } else if let Some(gate) = terminal_gate(c, st) {
            let middle = (aprons[0].left + aprons[0].right) / 2.;
            level(gate.d - gate.out * 2., middle, gate.d + gate.out * (TERMINAL_RUN - 1.4), middle, 2.6);
        } else {
        // The side of the platform the train stops at that lies away from its track.
        let beyond = |s: f64| {
            let off = |p: &&Apron| js::abs((if s > 0. { p.left } else { p.right }) - face.x);
            let own = aprons.iter().min_by(|p, q| off(p).total_cmp(&off(q)));
            own.map_or(face.x + s * st.width.unwrap_or(3.), |p| if s > 0. { p.right } else { p.left })
        };
        match (&*c.line.code, &*st.stop.code) {
            ("K1", "161") => {
                let base = st.d + if dir < 0. { 64.3 } else { 0. };
                let x = if dir > 0. { 4.06 } else { gap - 4.06 };
                level(
                    base + dir * 121.,
                    x,
                    base + dir * 130.6,
                    if dir > 0. { 1.42 } else { gap - 1.42 },
                    1.8,
                );
            }
            ("K1", "142") => {
                let x = face.x + face.s * 2.56;
                // Up to the door of the lift at 92.7 m, with room to stand.
                level(st.d + dir * 89., x, st.d + dir * 92.2, x, 1.8);
            }
            ("K8", "821") => {
                let outer = aprons[1].right - gap / 2.;
                let hall = gap / 2. + dir * outer;
                level(st.d + 0.55, hall - dir * 1.38, st.d + 0.55, hall + dir * 2.45, 0.77);
            }
            ("K7", "709") => {
                let back = if side > 0. { aprons[0].right } else { aprons[0].left };
                if side * dir < 0. {
                    // To the foot of the stair up to the red bridge.
                    let hall = st.d + dir * super::stations::jangam_now::CROSSING;
                    level(hall, back - side * 0.7, hall, back + side * 2.4, 3.2);
                } else {
                    let hall = st.d - dir * 23.6;
                    level(hall, back - dir * 0.7, hall, dir * 28.95, 3.2);
                }
            }
            // The gates of Terminal 1 stand on the island, at the end of the line
            // (20090, 43822, 52908). The way leads between two of them.
            ("Kp", "101") if !WEB_LOOK => {
                let x = (aprons[0].left + aprons[0].right) / 2. + 0.6;
                level(st.d - dir * (st.half - 6.), x, st.d - dir * (st.half - 0.8), x, 0.9);
            }
            // The fare gates stand on the island itself, at both ends.
            ("Km", "G101") => {
                // Through the wide gate.
                let x = gap / 2. + dir * if WEB_LOOK { 0.72 } else { super::stations::gurae_gates::LANE };
                for e in [-1., 1.] {
                    level(st.d + e * (st.half - 5.2), x, st.d + e * (st.half - 0.7), x, 0.9);
                }
            }
            ("Km", "G100") => {
                let wall = face.x + face.s * st.width.unwrap_or(0.);
                let d = st.d - dir * 9.6;
                // Up to the edge of the floor behind the gates.
                level(d, wall - face.s * 0.5, d, wall + face.s * 5., 1.6);
            }
            // Through the middle gate of the building behind the platform.
            ("KcN" | "KcD", "K336") => {
                let back = side * (st.edge + st.width.unwrap_or(5.8));
                let d = st.d + dir * 12.35;
                // On through the hall, short of the street doors.
                level(d, back - side * 0.7, d, back + side * if WEB_LOOK { 2.6 } else { 6.4 }, 0.7);
            }
            // The gates of Hoeryong are in the wall behind the platform, on its level (31179,
            // 41796, 28731).
            ("Kj" | "KjD", "U111") if !WEB_LOOK => {
                let wall = beyond(face.s);
                let d = super::stations::panel_walls::gate_way(c, st);
                if super::stations::panel_walls::gated(c, st, face.s) {
                    level(d, wall - face.s * 0.7, d, wall + face.s * 2.5, 0.9);
                } else {
                    // The wall by the stream has no room behind it (41813), and no photograph
                    // shows where one leaves this platform.
                    level(d, wall - face.s * 2.4, d, wall - face.s * 0.6, 1.8);
                }
            }
            // The glass doors and the gates of the platform in the depot are beyond its end,
            // straight ahead (23744, 41526). It is the end next to the door on the street.
            ("KjD", "임시") if !WEB_LOOK => {
                const DOOR: [f64; 2] = [10345.92, -18040.15];
                let far = |e: f64| {
                    let p = c.frame(st.d + e * st.half);
                    js::hypot(&[p.x - DOOR[0], p.z - DOOR[1]])
                };
                let e = if far(1.) < far(-1.) { 1. } else { -1. };
                let x = (face.x + beyond(face.s)) / 2.;
                level(st.d + e * (st.half - 6.), x, st.d + e * (st.half - 1.), x, 1.2);
            }
            // Which end the way out lies at is not known.
            ("KcN" | "KcD", "K337") => {
                let back = side * (st.edge + st.width.unwrap_or(5.8));
                let x = (back + side * st.edge) / 2.;
                for e in [-1., 1.] {
                    level(st.d + e * (st.half - 6.), x, st.d + e * (st.half - 1.), x, 1.8);
                }
            }
            // Through the wide end of the hall, to the foot of the lobby stairs.
            ("K6", "648") => {
                let back = face.x + face.s * st.width.unwrap_or(4.4);
                let d = st.d - dir * (st.half - 14.6);
                level(d, back - face.s * 0.7, d, back + face.s * 4.4, 1.8);
            }
            ("K9", "901") => {
                // On either side of the columns under the hall (gaehwa.rs).
                // Up to the edge of the floor, beyond which there is only a drop
                // of a metre: one who walks past it no longer finds the way out.
                let (lanes, end) = if WEB_LOOK { ([-0.485, 0.485], st.d - dir * 52.) } else { ([-1.1, 1.1], platform_end(c, st, -dir) + dir * 0.3) };
                for lane in lanes {
                    level(st.d - dir * 39., gap / 2. + lane, end, gap / 2. + lane, 0.65);
                }
            }
            _ => {}
        }
        }
    }
    // Where nothing else leads away, narrow escalators do: four side by side at Dangsan, the pairs
    // of the airport maglev, Jinjeop.
    if routes.is_empty() && !WEB_LOOK {
        routes = flights(0.6);
    }
    // Keep the face next to the running track, excluding the opposite
    // platform and parallel islands in the same station batch.
    let road = if far.is_some() { gap * c.layout_sign(st.d) } else { 0. };
    let nearest = js::min_of(routes.iter().map(|r| js::abs(r.x - road)));
    routes.retain(|r| js::abs(r.x - road) < nearest + 2.6);
    for r in routes.iter_mut().filter(|r| divided && r.steps > 0.) {
        r.width /= 2.;
        let aside = js::sign(r.x - road) * r.width / 2.;
        r.x -= aside;
        r.end_x -= aside;
    }
    routes
}
