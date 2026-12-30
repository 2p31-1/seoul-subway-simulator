//! `src/scene/stations/bridge-hall.ts`.
use super::line1_roofs::clear_height;
use super::metro_storey::metro_storey;
use super::over_halls::{HallLook, hall_look};
use super::undercroft::undercroft;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{BEHIND, Dress, Flight, Hall, MOUTH_WIDTH, ROOM, keep_hall};
use crate::scene::geometry::{Batch, P};
use crate::scene::nine_station::NINE_FINISH;
use crate::scene::open_station::{Apron, stair_wells, well_centre};
use crate::scene::platform_access::{UNDERPASS_DROP, below_concourse, stairs_back, stairs_way};
use crate::scene::platform_finish::{Finish, Wall};
use crate::scene::turnout::platform_access;
use std::sync::Arc;

/// The ticket hall in the building over the tracks of the Gyeongui, Jungang and
/// Gyeongchun lines, of Ansan and Oido, and of Pyeongtaek, Cheonan and
/// Seodongtan. The stairs of the platforms come up
/// through its floor. The plan is the one of the underground halls
/// (concourse.rs), shortened to the deck. Lengths are estimates. See
/// docs/seoul-concourse.md.
#[rustfmt::skip]
fn built(c: &Course, st: &Platform) -> bool {
    let id = &*st.stop.code;
    match &*c.line.code {
        "K1" | "K1S" | "K1D" => matches!(id, "P165" | "P169" | "P157-1"),
        "KcS" if id == "K315" => true,
        "Kc" | "KcS" => matches!(
            id,
            "K335" | "K330" | "K329" | "K328" | "K327" | "K326" | "K325" | "K324" | "K323" | "K322" | "K321" | "K320" | "K319" | "K317" | "K316"
                | "K117" | "K118" | "K122" | "K124" | "K126" | "K130" | "K133" | "K135" | "K136" | "K137" | "K138"
        ),
        // The Seohae line shares the four buildings from Ilsan to Goksan and has
        // its own at Daegok and Neunggok.
        "Ki" => matches!(id, "S07" | "S08" | "S09" | "S10" | "S11" | "S12"),
        "K4" | "K4S" => matches!(id, "445" | "453" | "456") || !WEB_LOOK && id == "454",
        line if line.starts_with("Kf") => matches!(id, "P126" | "P140" | "K117" | "K118") || WEB_LOOK && id == "P122",
        line if line.starts_with("Kd") => matches!(id, "K255" | "K258") || !WEB_LOOK && id == "K256",
        _ => false,
    }
}

/// Rail-relative height of the last tread, and the first and the last tread.
const FLOOR: f64 = 7.62;
const FOOT: f64 = -7.8;
const HEAD: f64 = 6.6;
/// From the opening to the back wall, from the stairs to the gates, and on.
const BACK: f64 = 5.;
const PAID: f64 = 6.5;
const FREE: f64 = 13.;
const WELL: [f64; 2] = [-1.25, HEAD + 0.02];
const GATE: f64 = WELL[1] + PAID;
const END: f64 = GATE + FREE;
/// The middle of the bridge, where it has cladding of its own.
const PLAIN: [f64; 2] = [-2.1, 12.1];

/// Both ends of the deck, from the middle of the platforms.
pub fn deck_reach(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    built(c, st).then(|| {
        let croft = undercroft(c, st);
        [js::min(WELL[0] - BACK - 0.5, 5. - croft), js::max(END + 2.1, 5. + croft)]
    })
}
/// Whether the wires hang below the deck here.
pub fn under_deck_hall(c: &Course, st: &Platform, d: f64) -> bool {
    let o = platform_access(c, st);
    deck_reach(c, st).is_some_and(|[from, to]| d > o + from - 0.4 && d < o + to + 0.4)
}
/// High rooms with glass from floor to ceiling: Susaek under white trusses,
/// Ilsan, Unjeong under a skylight, Donong and Chuncheon. Their height is held
/// under the common roof of the bridge, so it is lower than in the photographs.
fn lofty(c: &Course, st: &Platform) -> bool {
    match &*c.line.code {
        "Kc" | "KcS" => matches!(&*st.stop.code, "K317" | "K326" | "K329" | "K124"),
        line => line.starts_with("Kf") && st.stop.code == "P140",
    }
}
pub fn plan_deck_hall(c: &Course, st: &Platform, aprons: &[Apron], lo: f64, hi: f64) -> Option<Arc<Hall>> {
    built(c, st).then(|| building_hall(c, st, aprons, lo, hi, END + 2.1))
}
/// The same hall in a building of its own shape, cut short at `reach` past the
/// middle of the platforms.
pub fn building_hall(c: &Course, st: &Platform, aprons: &[Apron], lo: f64, hi: f64, reach: f64) -> Arc<Hall> {
    let stairs: Vec<_> = aprons.iter().map(|p| well_centre(c, st, p.left, p.right)).collect();
    keep_hall(c, st, stairs_plan(platform_access(c, st), st, &stairs, lo, hi, reach, lofty(c, st)).above())
}
/// The same hall over stairs that lie at `stairs` across the line.
pub fn stairs_hall(c: &Course, st: &Platform, stairs: &[f64], lo: f64, hi: f64, reach: f64) -> Arc<Hall> {
    keep_hall(c, st, stairs_plan(platform_access(c, st), st, stairs, lo, hi, reach, false).above())
}
fn stairs_plan(o: f64, st: &Platform, stairs: &[f64], lo: f64, hi: f64, reach: f64, lofty: bool) -> Hall {
    let z = js::min(END, reach - 2.1);
    let at = if z < GATE + 9. { WELL[1] + 3.6 } else { GATE };
    let flight = |&x: &f64| Flight { d: o + FOOT, x, width: 2.24, low: 0., count: 0. };
    let left = lo + 0.14;
    let right = hi - 0.14;
    let off = js::min(4.1, (right - left) * 0.24);
    let mid = (left + right) / 2.;
    let seodongtan = st.stop.code == "P157-1";
    let far = if seodongtan { [o + GATE - 1.5, o + END - 1.] } else { [o + GATE + 3., o + GATE + 8.2] };
    Hall {
        y: FLOOR,
        a: o + WELL[0] - BACK,
        gate: o + at,
        z: o + z,
        left,
        right,
        flights: stairs.iter().map(flight).collect(),
        well: WELL.map(|w| o + w),
        mouths: [mid - off, mid + off],
        // Seodongtan has a high room with tall windows from floor to
        // ceiling (#30608, #32922).
        high: (seodongtan || lofty).then_some(4.05),
        windows: (z >= END).then_some([[o + GATE + 6.4, o + END - 0.6], far]),
        ..Hall::default()
    }
}
/// A hall behind the end wall of a larger building over the tracks. The stairs
/// of the platforms climb outside and end at doors in that wall, at `at`, in
/// the direction `s` along the line.
#[allow(clippy::too_many_arguments)]
pub fn plan_end_hall(
    c: &Course, st: &Platform, at: f64, s: f64, length: f64, left: f64, right: f64, stairs: &[f64], run: f64, under: Option<f64>,
) -> Option<Arc<Hall>> {
    plan_wide_hall(c, st, at, s, length, left, right, stairs, run, under, 2.3)
}
/// The same with doors as wide as the stairs.
#[allow(clippy::too_many_arguments)]
pub fn plan_wide_hall(
    c: &Course, st: &Platform, at: f64, s: f64, length: f64, left: f64, right: f64, stairs: &[f64], run: f64, under: Option<f64>, door: f64,
) -> Option<Arc<Hall>> {
    end_hall(at, s, length, left, right, stairs, run, under, door).map(|hall| keep_hall(c, st, Hall { high: clear_height(&c.line.code, &st.stop.code), ..hall }))
}
#[allow(clippy::too_many_arguments)]
pub fn end_hall(at: f64, s: f64, length: f64, left: f64, right: f64, stairs: &[f64], run: f64, under: Option<f64>, door: f64) -> Option<Hall> {
    // Stairs beside the outer wall have doors as wide as themselves.
    let margin = if door < 2.3 { door / 2. } else { js::max(1.4, door / 2.) };
    let (least, most) = (js::min_of(stairs.iter().copied()), js::max_of(stairs.iter().copied()));
    // Wide enough for the stairs and a row of gates, within the building.
    let mid = (least + most) / 2.;
    let half = js::max((most - least) / 2. + 3.1, 8.);
    let lo = js::max(left, js::min(mid - half, right - 2. * half));
    let hi = js::min(right, js::max(mid + half, left + 2. * half));
    if hi - lo < 11. || length < if under.is_some() { 17. } else { 22. } || stairs.iter().any(|x| x - margin < lo || x + margin > hi) {
        return None;
    }
    let a = at + 0.32;
    let gate = a + js::min(8.6, (length - 2.6) * 0.36);
    let off = js::min(4.1, (hi - lo) * 0.24);
    let flight = |&x: &f64| Flight { d: at - run, x: if s < 0. { lo + hi - x } else { x }, width: door, low: 0., count: 0. };
    let hall = Hall {
        y: under.unwrap_or(FLOOR),
        a,
        gate,
        z: js::min(gate + 17.5, at + length - 2.3),
        left: lo,
        right: hi,
        flights: stairs.iter().map(flight).collect(),
        well: [a, a],
        doors: true,
        mouths: [(lo + hi) / 2. - off, (lo + hi) / 2. + off],
        under: under.is_some(),
        turn: (s < 0.).then_some(at),
        ..Hall::default()
    };
    Some(if under.is_some() { hall } else { hall.above() })
}
/// `end_hall`의 대합실을 건물의 반대쪽 끝 벽까지 늘린다. 그 끝으로 오르는 계단 앞에도 개찰구가 한 줄 서고, 두 줄
/// 사이가 표를 내지 않는 바닥이다. 나가는 두 어귀는 그 바닥의 끝에 남되 양옆으로 벌어져, 사이로 반대쪽 개찰구가
/// 보인다. `at`과 `length`는 `end_hall`에 준 것과 같다. 개찰구 안쪽의 깊이와 어귀의 자리는 추정이다.
/// `lane`은 넓은 개찰구의 가운데다. 점자블록이 어귀 사이로 곧게 지나도록, 긴 줄에서는 어귀를 더 벌린다(송내).
/// 바닥이 모자라면 짓지 않는다.
pub fn gates_at_both_ends(hall: &Hall, at: f64, length: f64, lane: f64) -> Option<Hall> {
    // 반대쪽 개찰구에서 끝 벽까지, 그리고 그 앞에서 어귀 뒤의 벽까지.
    const INSIDE: f64 = 5.5;
    const BEFORE: f64 = 1.6;
    // 끝 벽은 `end_hall`의 `a`와 같은 두께만큼 안에 선다.
    let end = at + length - 0.32;
    let gate = end - INSIDE;
    let z = gate - BEFORE - hall.mouth_run() - BEHIND;
    let (mid, half) = ((hall.left + hall.right) / 2., (hall.right - hall.left) / 2.);
    let off = js::min(js::max(5.2, js::abs(lane - mid) + MOUTH_WIDTH / 2. + 0.8), half - MOUTH_WIDTH / 2. - 0.3);
    (hall.doors && z - hall.gate > 9. && off > 4.4).then(|| Hall { z, mouths: [mid - off, mid + off], back: Some([gate, end]), ..hall.clone() })
}
/// `end_hall`의 대합실에서 개찰구 안쪽 바닥의 구멍으로 승강장의 둘째 계단이 되돌아 내려간다. 문 앞의 바닥에서 건물의 안쪽으로
/// 내려가 첫 계단과 같은 승강장에 닿으므로, 개찰구와 그 바깥은 구멍의 길이만큼 물러난다. 문에서 구멍까지, 구멍의 길이, 거기서
/// 개찰구까지는 추정이다. `at`과 `length`는 `end_hall`에 준 것과 같다. 건물이 모자라면 짓지 않는다.
pub fn flight_beneath(hall: &Hall, at: f64, length: f64) -> Option<Hall> {
    // 문 뒤의 바닥, 구멍의 길이, 구멍에서 개찰구까지. 구멍의 끝에서 머리 위로 2.5 m가 남는다.
    const LANDING: f64 = 4.2;
    const WELL: f64 = 8.2;
    const PAST: f64 = 3.4;
    let top = hall.a + LANDING;
    let gate = top + WELL + PAST;
    let z = hall.z + gate - hall.gate;
    (hall.doors && hall.rear.is_none() && z <= at + length - 2.3).then(|| Hall { gate, z, rear: Some([top, top + WELL]), ..hall.clone() })
}
/// The hall below the broad island of Sangbong, at the foot of the fixed
/// flight. It runs towards the escalators, which come down the other way.
pub fn plan_island_hall(c: &Course, st: &Platform, apron: &Apron, [d, dir]: [f64; 2], f: f64) -> Option<Arc<Hall>> {
    let reach = st.d + (d - st.d + dir * 6.82);
    let middle = (apron.left + apron.right) / 2.;
    plan_end_hall(c, st, reach, dir, 27., apron.left - 3.7, apron.right + 3.7, &[middle], 13.82, Some(f - UNDERPASS_DROP))
}
/// A hall under the platforms, ahead of the foot of the stairs that lead down
/// to it. It only fits where the ground is lower than its floor or higher than
/// its ceiling, or is cut for it (pits.rs). `access` is the middle of the stairs
/// and `wells` tells where they lie when that is not over the middle of the
/// platforms.
pub fn plan_under_hall(c: &Course, st: &Platform, aprons: &[Apron], f: f64, access: f64, wells: Option<&[f64]>) -> Option<Arc<Hall>> {
    let spans: Vec<_> = aprons.iter().map(|p| [p.left, p.right]).collect();
    Some(keep_hall(c, st, under_hall(c, st, &spans, f, access, wells)?))
}
/// Seongsu for the trains of its branch.
fn branch_hall(code: &str, id: &str) -> bool {
    !WEB_LOOK && code == "K2S" && id == "211"
}
/// `platforms`: their left and right edges.
pub fn under_hall(c: &Course, st: &Platform, platforms: &[[f64; 2]], f: f64, access: f64, wells: Option<&[f64]>) -> Option<Hall> {
    let id = &*st.stop.code;
    // These have cross walls or piers of their own under the platforms.
    // The app leaves room for the hall of Namchuncheon (viaduct_house.rs).
    let arcade = id == "P139" && !WEB_LOOK;
    let walled = WEB_LOOK && matches!(id, "P139" | "K113");
    let code = &*c.line.code;
    // The storey below the platforms of Line 2 is part of line2_elevated.rs.
    // The trains of the branch leave from Seongsu over the same hall.
    let two = code == "K2" && matches!(id, "210" | "211" | "212" | "213" | "214" | "215" | "231" | "232" | "233") || branch_hall(code, id);
    let line = two
        || matches!(code.strip_suffix('S').unwrap_or(code), "K1" | "K3" | "K4" | "Kc" | "Kd" | "Kf" | "Kh")
        || matches!(id, "I110" | "211-1");
    let depth = st.platform_depth?;
    let closed = metro_storey(code, &st.stop.code).is_some_and(|storey| storey.span.is_some());
    if walled || !line || !below_concourse(st) || depth < -8. && !closed && !two && !hung(c, st) {
        return None;
    }
    let stairs = wells.map_or_else(|| platforms.iter().map(|&[left, right]| well_centre(c, st, left, right)).collect(), <[f64]>::to_vec);
    // The deck carries on over the tracks outside an island.
    let more = if platforms.len() == 1 { 4. } else { 0. };
    // Clear of the piers along the open storey there.
    let inset = if arcade { 0.75 } else { 0.3 };
    let left = js::min_of(platforms.iter().map(|p| p[0])) - more + inset;
    let right = js::max_of(platforms.iter().map(|p| p[1])) + more - inset;
    let way = stairs_way(c, st);
    let length = if stairs_back(st) { BACK_HALL } else if daeyami(c, st) { DAEYAMI_HALL } else { 27. };
    let door = super::arex_belts::belts(c, st).map_or(if wells.is_some() || (code.starts_with("K1") || code == "K4") && super::arex_belts::by_windows(c, st).is_some() { 2.1 } else { 2.3 }, |belts| 2. * belts.half + 0.14);
    let run = super::arex_belts::descent(c, st, 6.82);
    let mut hall = end_hall(access + way * 6.82, way, length, left, right, &stairs, run, Some(f - UNDERPASS_DROP), door)?;
    // The storey around it has a row of windows along the street.
    if (closed || two && id != "212") && hall.right - hall.left > 17. && !super::k4_dongjak::walled(code, id) {
        hall.windows = Some([[hall.a + 1.2, hall.z - 1.2]; 2]);
    }
    // Sinnae has two in the wall beside the foot of the stairs, which rise to the left of
    // somebody who looks at that wall (32847). Their widths and places are estimates.
    if stairs_back(st) {
        hall.windows = Some([[hall.a + 0.9, hall.a + 3.7], [hall.z; 2]]);
    }
    // Where the land lies between its floor and its ceiling. The depth is that at the
    // middle of the platforms. On a slope the land can cross one end of the hall although
    // the middle is clear, and pits.rs cuts it there as well.
    let dug = !WEB_LOOK && wells.is_none() && st.outside && !st.absent && (access == st.d || code == "Kh") && !stair_wells(c, st).is_empty();
    hall.cut = dug || depth > -5.2 && depth < -1.7;
    Some(hall)
}
/// Length of the hall of Sinnae. A road runs under the platforms 20 m from the foot
/// of its stairs.
const BACK_HALL: f64 = 17.;
/// Length of the hall of Daeyami. Daeya 1-ro passes below the tracks 25.8 m from the middle of
/// the platforms, right past the end of the hall (#24983, #28697). An estimate.
const DAEYAMI_HALL: f64 = 19.;
fn daeyami(c: &Course, st: &Platform) -> bool {
    !WEB_LOOK && c.line.code.starts_with("K4") && st.stop.code == "446"
}
/// Incheon Nonhyeon hangs above two carriageways on piers of its own (suin_front.rs).
fn hung(c: &Course, st: &Platform) -> bool {
    !WEB_LOOK && c.line.code.starts_with("Kd") && st.stop.code == "K262"
}
/// From end to end of the storey that such a hall takes on Line 1. The way is
/// drawn before the hall is planned, and the columns of the bridge have to stay
/// clear of the room.
pub fn under_hall_reach(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    if stairs_back(st) {
        let way = stairs_way(c, st);
        let at = platform_access(c, st) + way * 6.82;
        let to = at + way * BACK_HALL;
        return Some([js::min(at, to), js::max(at, to)]);
    }
    let open = !matches!(&*st.stop.code, "P139" | "K113") && below_concourse(st) && st.platform_depth? >= -8.;
    let ends = [6.82, 33.82].map(|u| st.d + stairs_way(c, st) * u);
    (open && c.line.code.starts_with("K1")).then_some([js::min(ends[0], ends[1]), js::max(ends[0], ends[1])])
}
const FOOTING: u32 = 0xa9a7a0;
/// Outside of the walls of the halls under the tracks.
const SKIN: u32 = 0xdcddda;
/// Closes the gap between a hall under the platforms and the street, which
/// lies up to two metres lower in the terrain data.
pub fn hall_footing(b: &Batch, st: &Platform, hall: &Hall, ground: &dyn Fn(f64, f64) -> f64) {
    let c = &b.course;
    let code = &*c.line.code;
    // The boxes of the airport maglev hang clear of the ground.
    if !hall.under || code == "K2" || branch_hall(code, &st.stop.code) || code == "Kk" || code == "Kp" || metro_storey(code, &st.stop.code).is_some_and(|storey| storey.span.is_some()) {
        return;
    }
    // The walls are single sheets. A skin outside hides the backs of the posters
    // and signs that hang on them.
    if hall.windows.is_none() || stairs_back(st) {
        let high = hall.high.unwrap_or(ROOM);
        for (i, x) in [hall.left - 0.08, hall.right + 0.08].into_iter().enumerate() {
            // It leaves the windows open, between the sill and the head in concourse.rs.
            let [u, v] = hall.windows.map_or([hall.z; 2], |w| w[i]);
            for [from, to, low, top] in [[hall.a, u, 0., high], [v, hall.z, 0., high], [u, v, 0., 0.86], [u, v, 2.42, high]] {
                if to - from > 0.01 {
                    b.box_(Mat::BASE, (from + to) / 2., x, hall.y + (low + top) / 2., 0.08, top - low, to - from, SKIN);
                }
            }
        }
    }
    let brick = code.starts_with("K4") && st.stop.code == "446";
    if brick && hall.windows.is_none() {
        brick_front(b, hall);
    }
    let footing = if brick { FRONT_BRICK } else { FOOTING };
    // From the outer face of the walls to that of the doors at the exits.
    // The hall of Daeyami has its exits in the long walls, and a road runs right past
    // the end (#24983, #28697).
    let (from, to) = (hall.a - 0.2, hall.z + if brick && !WEB_LOOK { 0.1 } else { 1.7 });
    let (l, r, top) = (hall.left - 0.12, hall.right + 0.12, hall.y - 0.02);
    let mut deepest = 0.;
    for t in [0., 0.25, 0.5, 0.75, 1.] {
        for x in [l, (l + r) / 2., r] {
            let d = from + (to - from) * t;
            let p = c.place(d, x * c.layout_sign(d), hall.y);
            let over = if hall.turn.is_some() {
                // This hall runs the other way.
                let q = hall.place(c, d, x, hall.y);
                q.y - ground(q.x, q.z)
            } else {
                p.y - ground(p.x, p.z)
            };
            deepest = js::max(deepest, over);
        }
    }
    // Over a valley or a sunken road it would be a wall of its own.
    // The hall of Sinnae is the storey above the street.
    let most = if stairs_back(st) { 5. } else { 3.6 };
    if !(deepest > 0.06 && deepest < most) || hung(c, st) {
        return;
    }
    let h = deepest + 0.35;
    let y = top - h / 2.;
    for x in [l + 0.1, r - 0.1] {
        b.box_(Mat::PAINT, (from + to) / 2., x, y, 0.2, h, to - from, footing);
    }
    for d in [from + 0.1, to - 0.1] {
        b.box_(Mat::PAINT, d, (l + r) / 2., y, r - l - 0.4, h, 0.2, footing);
    }
}
const FRONT_BRICK: u32 = 0x7a4034;
/// Daeyami (#28697): dark red brick between the posts of the viaduct, a bay of
/// green sheeted glass and long dark windows. Widths and places are estimates.
fn brick_front(b: &Batch, hall: &Hall) {
    const GREEN: u32 = 0x6f9a34;
    const FRAME: u32 = 0x2b3130;
    let high = hall.high.unwrap_or(ROOM);
    for (x, s) in [(hall.left - 0.125, -1.), (hall.right + 0.125, 1.)] {
        let skin = [P(x, hall.y - 0.02), P(x, hall.y + high)];
        b.sweep(Wall::Brick.material(), hall.a, hall.z, &skin, FRONT_BRICK, Wall::Brick.pitch(), 3.2);
        let bays = js::floor((hall.z - hall.a) / 4.8);
        let step = (hall.z - hall.a) / bays;
        for i in js::range(0., bays) {
            let d = hall.a + (i + 0.5) * step;
            let doors = i == 1.;
            let (low, top, wide) = if doors { (0.05, 2.5, 3.) } else { (1.35, 2.3, 3.2) };
            let (y, h) = (hall.y + (low + top) / 2., top - low);
            b.box_(Mat::PAINT, d, x + s * 0.02, y, 0.05, h + 0.1, wide + 0.1, FRAME);
            let panes = if doors { 4. } else { 3. };
            for k in js::range(0., panes) {
                let at = d + ((k + 0.5) / panes - 0.5) * wide;
                b.box_(Mat::GLASS, at, x + s * 0.05, y, 0.02, h - 0.06, wide / panes - 0.07, if doors { GREEN } else { 0x4d5c5e });
            }
        }
    }
}
/// Seoul Metro halls use the colour of their line, the others the blue of the
/// national railway.
fn line_color(line: &str, code: &str) -> u32 {
    match line {
        "K2" => 0x2f9a5c,
        "K2S" if !WEB_LOOK => 0x2f9a5c,
        // Each station of the EverLine has a colour of its own.
        "Kk" => crate::scene::korean_signs::everline_hue(code),
        "K4" | "K4S" if code.parse().is_ok_and(|n: f64| n < 435.) => 0x3c9fd2,
        _ => 0x2b5da8,
    }
}
pub fn deck_dress(line: &str, st: &Platform) -> Dress {
    Dress {
        finish: Finish { radius: 0.5, ..NINE_FINISH },
        wall: 0xe2e3e0,
        line: line_color(line, &st.stop.code),
        post: 0xe6e6e2,
        floor: 0xc9c8c3,
        ceiling: crate::scene::nine_station::NINE_CEILING,
        round: true,
    }
}

/// Floor of a building over the tracks, open above the stairs.
pub fn deck_slab(b: &Batch, st: &Platform, hall: &Hall, [from, to]: [f64; 2], [l, r]: [f64; 2], color: u32) {
    let o = platform_access(&b.course, st);
    let slab = |u: f64, v: f64, p: f64, q: f64| {
        if v - u > 0.01 && q - p > 0.01 {
            b.box_(Mat::CEMENT, o + (u + v) / 2., (p + q) / 2., 7.03, q - p, 1.14, v - u, color);
        }
    };
    // Its edges lie 3 cm behind the lining of the stairs, or the two would
    // flicker through each other.
    let [near, far] = [WELL[0] - 0.03, WELL[1] + 0.03];
    slab(from, near, l, r);
    slab(far, to, l, r);
    let mut edge = l;
    let mut holes: Vec<[f64; 2]> = hall.flights.iter().map(|f| [f.x - f.width / 2. - 0.14, f.x + f.width / 2. + 0.14]).collect();
    js::sort_by(&mut holes, |p, q| p[0] - q[0]);
    for [p, q] in holes {
        slab(near, far, edge, p);
        edge = q;
    }
    slab(near, far, edge, r);
}
/// The hollow building: a slab open over the stairs, walls and a flat roof.
pub fn deck_shell(b: &Batch, st: &Platform, lo: f64, hi: f64, hall: &Hall, fascia: u32) {
    let plain = HallLook { wall: 0xc9c8c1, glass: 0x9fb8bd, trim: fascia, frame: None, vault: None, gable: None };
    walls_and_roof(b, st, lo, hi, hall, hall_look(&b.course, st).unwrap_or(plain), PLAIN);
}
/// The same with its own cladding all the way.
pub fn clad_shell(b: &Batch, st: &Platform, lo: f64, hi: f64, hall: &Hall, look: HallLook) {
    walls_and_roof(b, st, lo, hi, hall, look, [5.; 2]);
}
fn walls_and_roof(b: &Batch, st: &Platform, lo: f64, hi: f64, hall: &Hall, look: HallLook, plain: [f64; 2]) {
    let HallLook { wall, glass, trim, frame, .. } = look;
    let o = platform_access(&b.course, st);
    let frame = frame.unwrap_or(0xd5d8d6);
    let Some([from, to]) = deck_reach(&b.course, st) else { return };
    let x = (lo + hi) / 2.;
    let span = hi - lo + 2.6;
    let l = x - span / 2.;
    let r = x + span / 2.;
    deck_slab(b, st, hall, [from, to], [l, r], 0x8b8984);
    b.box_(Mat::BASE, o + (from + to) / 2., x, 11.86, span + 0.4, 0.22, to - from + 0.3, trim);
    for [u, v] in [[from, plain[0]], [plain[1], to]] {
        let at = o + (u + v) / 2.;
        let length = v - u;
        let n = js::max(1., js::round(length / 2.3));
        for k in [-1., 1.] {
            let q = x + k * (span / 2. - 0.25);
            b.box_(Mat::BASE, at, q, 8.1, 0.24, 0.96, length, wall);
            b.box_(Mat::GLASS, at, q, 10.1, 0.06, 3.1, length, glass);
            for i in js::range_to(0., n) {
                b.box_(Mat::PAINT, at + (i / n - 0.5) * length, q, 10.1, 0.16, 3.3, 0.14, frame);
            }
        }
    }
    for d in [from, to] {
        b.box_(Mat::BASE, o + d, x, 8.1, span - 0.4, 0.96, 0.24, wall);
        b.box_(Mat::GLASS, o + d, x, 10.1, span - 0.5, 3.1, 0.06, glass);
        let n = js::round(span / 2.3);
        for i in js::range_to(0., n) {
            b.box_(Mat::PAINT, o + d, x + (i / n - 0.5) * (span - 0.5), 10.1, 0.14, 3.3, 0.16, frame);
        }
    }
    // Shallow beams, clear of the ridges of the canopies below.
    for d in js::upto(js::max(plain[1], WELL[1]) + 2.2, to - 1., 4.4) {
        b.box_(Mat::BASE, o + d, x, 6.4, span, 0.13, 0.184, 0x5f6662);
        b.box_(Mat::STEEL, o + d, x, 6.32, span, 0.05, 0.33, 0x848e90);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 짧은 건물과 중동만 한 건물에서, 양 끝의 계단이 저마다 개찰구 안쪽에 닿고 두 줄 사이에 나가는 어귀가 있다.
    #[test]
    fn stairs_at_both_ends_come_up_inside_the_gates() {
        const RUN: f64 = 14.4;
        for (s, long) in [(1., 28.), (-1., 28.), (1., 59.2), (-1., 59.2)] {
            let plain = end_hall(100., s, long, -16., 41., &[2.7], RUN, None, 2.3).unwrap();
            assert!(plain.back.is_none() && plain.end() == plain.z && plain.feet().count() == 1);
            let hall = gates_at_both_ends(&plain, 100., long, (plain.left + plain.right) / 2.).unwrap();
            // 줄이 길어 넓은 개찰구가 옆으로 치우치면 어귀가 그만큼 비킨다.
            let aside = (hall.left + hall.right) / 2. + 4.;
            let wide = gates_at_both_ends(&plain, 100., long, aside).unwrap();
            assert!(wide.mouths[1] - MOUTH_WIDTH / 2. > aside + 0.45 && wide.mouths[1] > hall.mouths[1]);
            let [gate, end] = hall.back.unwrap();
            assert!(hall.a < hall.gate && hall.gate < hall.z && hall.behind() < gate - 0.7 && gate < end - 4.5);
            // 두 계단의 발치는 건물의 양 끝에서 같은 거리에 있다.
            let feet: Vec<f64> = hall.feet().map(|d| hall.track_d(d)).collect();
            for (found, wanted) in feet.iter().zip([100. - s * RUN, 100. + s * (long + RUN)]) {
                assert!(js::abs(found - wanted) < 1e-9, "{s}: {found} {wanted}");
            }
            assert_eq!(feet.len(), 2);
            // 어귀는 벽 안에 있고, 그 사이가 계단의 문보다 넓다.
            let [p, q] = hall.mouths;
            assert!(p - MOUTH_WIDTH / 2. > hall.left && q + MOUTH_WIDTH / 2. < hall.right && q - p - MOUTH_WIDTH > 6.);
        }
        // 짧은 건물에는 두 줄이 들어가지 않는다.
        let short = end_hall(100., 1., 23., -16., 41., &[2.7], RUN, None, 2.3).unwrap();
        assert!(gates_at_both_ends(&short, 100., 23., 2.7).is_none());
    }

    /// 되돌아 내려가는 둘째 계단은 문과 개찰구 사이의 구멍으로 내려가, 건물 밑에서 첫 계단과 반대쪽을 본다.
    #[test]
    fn a_second_flight_goes_back_down_beneath_the_hall() {
        const RUN: f64 = 14.4;
        for s in [1., -1.] {
            let plain = end_hall(100., s, 38., -16., 16., &[-5., 5.], RUN, None, 2.3).unwrap();
            assert!(plain.opposite().is_none() && plain.feet().count() == 2);
            let hall = flight_beneath(&plain, 100., 38.).unwrap();
            let [top, end] = hall.opposite().unwrap();
            assert!(top > hall.a + 3.2 && end < hall.gate - 3.);
            // 개찰구에서 어귀까지는 그대로이고, 건물의 끝 벽 앞에서 그친다.
            assert!(js::abs((hall.z - hall.gate) - (plain.z - plain.gate)) < 1e-9 && hall.z + 2.3 <= 138.);
            // 둘째 계단의 발치는 그 꼭대기에서 건물 안쪽으로 한 계단만큼이다.
            let feet: Vec<f64> = hall.feet().map(|d| (hall.track_d(d) - 100.) * s).collect();
            assert!(feet.iter().filter(|d| js::abs(**d + RUN) < 1e-9).count() == 2, "{feet:?}");
            assert!(feet.iter().filter(|d| js::abs(**d - (top - 100. + RUN)) < 0.5).count() == 2, "{feet:?}");
        }
        // 짧은 건물에는 구멍이 들어가지 않는다.
        let short = end_hall(100., 1., 30., -16., 16., &[-5., 5.], RUN, None, 2.3).unwrap();
        assert!(flight_beneath(&short, 100., 30.).is_none());
    }
}
