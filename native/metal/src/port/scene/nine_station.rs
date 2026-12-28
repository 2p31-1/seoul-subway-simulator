//! Underground stations of Line 9 (src/scene/nine-station.ts).
use super::concourse::{Flight, Hall, flight, hall_over, hall_rise, keep_hall};
use super::geometry::{tint, Batch, Sweep, HALF, P, P3, PI, WHITE, WRAP_ANGLE};
use super::korean_signs::{address, station_font};
use super::nine_columns;
use super::nine_hall::{draw_hall, nine_hall};
use super::nine_oval::{COVE_HALF, COVE_SPAN, cove_at, cove_ceiling, cove_top, oval_at, oval_ceiling, stair_piers};
use super::open_station::Apron;
use super::platform_details::platform_details;
use super::platform_finish::{Clad, Finish, FLECK_PAVING, GRAIN_PAVING, GRAIN_PITCH, OWN_GLOW, Posts, TILE_WIDTH, Wall};
use super::props::placing::platform::under_island::Stands;
use super::signs::{SignKey, Signs};
use super::spare_cars::{car_centres, chains};
use super::stations::ceiling_props::louvre;
use super::stations::line2_campus::print;
use super::stations::floor_print::PRINT;
use super::stations::escalator_gates::prints;
use super::stations::moving_stairs::{Climb, Side};
use super::stations::nine_machines::{lift_block, machines, row_at, safety_zone};
use super::stations::nine_median::nine_median;
use super::stations::nine_relief::{relief, relief_at};
use super::stations::{nine_boards, nine_doors, nine_wall, nine_wells};
use super::stations::nine_rest::{SLOT, bracket_camera, slot_lamps};
use super::stations::nine_sheet::{route_sheet, transfer_sheet};
use super::station_survey::{station_survey, Lights};
use crate::canvas::{Align, Baseline, Font, css};
use crate::course::{Course, Platform};
use crate::geom::{Color, color};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use std::sync::Arc;

/// Tops of what is set flush in the floor, over the paving: the bars and bands, the slabs round the
/// columns, the ribbed and the studded tiles. Only the order of them is meant to be seen.
const BAR: f64 = 0.002;
pub const STONE: f64 = 0.003;
const RIB: f64 = 0.004;
const PAD: f64 = 0.005;

pub const NINE_CEILING: u32 = 0xe4e4e0;
/// Panelled walls and columns of the ticket halls: photos 32435, 30256 and
/// 30229. The radius is estimated.
pub const NINE_FINISH: Finish = Finish {
    wall: Wall::Panel,
    posts: Posts::All,
    row: None,
    clad: Clad::Panel,
    radius: 0.72,
    capital: false,
    slab: None,
    round: None,
    guide: true,
    doors: None,
    wood: false,
    cabinet: false,
    ceiling: NINE_CEILING as f64,
    floor: None,
    inlay: None,
    stripes: None,
    drum: None,
    patch: false,
    lead: false,
    trail: false,
    seats: None,
    seats_back: None,
    ledge: None,
    ledge_top: None,
    stools: false,
    through: None,
    vending: None,
    hoops: false,
    band_height: 2.36,
    collar: false,
    seams: false,
    tile_width: TILE_WIDTH,
    plinth: None,
};
/// Bent sheet under the board of a first-stage bench: long flanks between two
/// end plates that stand a little proud. Enamelled a pale grey at 35214, 35220
/// and 35202, darker with the letters "HI SEOUL" cut out at 35204.
fn nine_box(b: &Batch, code: f64, d: f64, x: f64, f: f64) {
    let shade = match code as u32 {
        912 | 924 => 0xc3c8cd,
        922 => 0x8f8d8a,
        _ => 0xa5a8aa,
    };
    b.box_(Mat::PAINT, d, x, f + 0.215, 0.37, 0.37, 1.72, shade);
    for o in [-1., 1.] {
        b.box_(Mat::PAINT, d + o * 0.875, x, f + 0.2, 0.44, 0.4, 0.012, shade);
        b.box_(Mat::RUBBER, d, x + o * 0.17, f + 0.016, 0.02, 0.03, 1.7, 0x2b2d2f);
    }
    if code == 922. || code == 904. && !WEB_LOOK {
        hi_seoul(b, d, x, f + 0.22, 0.188);
    }
}
/// The letters on both flanks of a bench, `out` from its middle.
pub(in crate::scene) fn hi_seoul(b: &Batch, d: f64, x: f64, y: f64, out: f64) {
    let letters = print(b, "nine-hi-seoul", 512., 96., |p, _, _| {
        p.set_fill_style(css("#2c2a29"));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(Font::new(station_font(false, "HI SEOUL"), 800, 96.));
        p.fill_text("HI SEOUL", 256., 50., Some(500.));
    });
    for o in [-1., 1.] {
        b.face(letters, d, x + o * out, y, 1.2, 0.225, o * HALF, WHITE, 0.);
    }
}
/// Fittings on the wall behind a flight, `d` its outer face looking along `dir`.
/// Dongjak (26547) has a grey steel door between two small plates, a payphone on
/// a pillar, a socket plate and a course of grey granite at the foot. Dunchon
/// Oryun (30396) has the doors but neither phone nor granite. Other stations
/// follow the one of their stage.
fn back_fittings(b: &Batch, first: bool, d: f64, dir: f64, x: f64, width: f64, f: f64) {
    let yaw = if dir > 0. { PI } else { 0. };
    let out = |o: f64| d + dir * o;
    let door = x - width * 0.27;
    if first {
        b.box_(Mat::GRANITE, out(0.004), x, f + 0.3, width + 0.2, 0.34, 0.012, 0xa3a4a5);
    }
    // Frame, leaf, closer and lever.
    b.box_(Mat::STEEL, out(0.012), door, f + 1.07, 0.98, 2.14, 0.03, 0x6b7076);
    b.box_(Mat::PAINT, out(0.02), door, f + 1.05, 0.88, 2.08, 0.03, 0x7d838a);
    b.box_(Mat::STEEL, out(0.05), door - 0.16, f + 1.98, 0.24, 0.06, 0.05, 0xa9adb0);
    b.box_(Mat::STEEL, out(0.055), door + 0.34, f + 1.02, 0.13, 0.024, 0.03, 0xc6c9cb);
    b.box_(Mat::BASE, out(0.038), door + 0.38, f + 1.02, 0.05, 0.17, 0.008, 0x55595d);
    for o in [-0.62, 0.62] {
        // The outer one would hang over the corner of a narrow flight.
        if js::abs(door + o - x) < width / 2. - 0.05 {
            b.box_(Mat::PAINT, out(0.01), door + o, f + 1.86, 0.2, 0.13, 0.012, 0x8d8b88);
        }
    }
    let phone = x + width * 0.24;
    b.box_(Mat::PAINT, out(0.004), phone + 0.42, f + 0.82, 0.2, 0.16, 0.014, 0xdededb);
    if !first || width < 2.2 {
        return;
    }
    b.box_(Mat::STEEL, out(0.08), phone, f + 0.88, 0.2, 1.76, 0.1, 0x8b9093);
    b.box_(Mat::STEEL, out(0.17), phone, f + 0.03, 0.34, 0.06, 0.34, 0x8b9093);
    b.box_(Mat::PAINT, out(0.14), phone, f + 1.22, 0.42, 0.72, 0.05, 0xa7abad);
    for o in [-0.21, 0.21] {
        b.box_(Mat::PAINT, out(0.24), phone + o, f + 1.22, 0.018, 0.72, 0.22, 0x9a9ea1);
    }
    b.box_(Mat::STEEL, out(0.27), phone, f + 0.86, 0.44, 0.03, 0.26, 0xb3b7b9);
    // The set, its screen and keys, and the handset in the cradle at its left.
    b.box_(Mat::PAINT, out(0.21), phone + 0.03, f + 1.2, 0.26, 0.44, 0.1, 0xc9ccce);
    b.box_(Mat::RUBBER, out(0.262), phone + 0.06, f + 1.34, 0.13, 0.05, 0.006, 0x1f2a26);
    b.box_(Mat::RUBBER, out(0.262), phone + 0.06, f + 1.18, 0.11, 0.13, 0.006, 0x4d5154);
    b.box_(Mat::RUBBER, out(0.285), phone - 0.07, f + 1.22, 0.045, 0.22, 0.05, 0x1d1f21);
    b.face(Mat::SHADOW, out(0.2), phone, f + 0.028, 0.9, 0.8, yaw, WHITE, -HALF);
}
/// Escalators at 905 and 932 as well: photos 26005 and 30187. No steps show
/// beside those of 913, 923, 925, 927 and 931: 40962, 26202, 25822, 31166 and
/// 32323. Only Sapyeong is known to have a flight of plain stairs (27314).
fn moves(code: f64) -> bool {
    [905., 926., 929., 932.].contains(&code)
        || WEB_LOOK && code == 928.
        || code >= 934.
        || !WEB_LOOK && (beside(code) || [913., 923., 925., 927., 931.].contains(&code))
}
/// Stations with an escalator along the wall and fixed stairs on the side of
/// the track: 32430, 32425, 232, 35218, 32397, 32393, 734, 32380, 40980, 50536,
/// 20098, 32363, 32359, 42690, 32347, 18802, 52322, 6723 and 494. At 911 and 916
/// only the escalator shows (32388, 26128) and the stairs follow the others.
/// Some have a second escalator, for which these flights are too narrow where
/// columns stand before the wall. Eonju has none and room for it.
fn beside(code: f64) -> bool {
    if WEB_LOOK {
        return code == 926. || code == 934.;
    }
    matches!(code as u32, 903 | 904 | 906 | 908..=912 | 914..=922 | 926 | 930 | 933 | 934)
}
/// Eonju has two escalators along the wall and the stairs beside them: photo
/// 18802. This is the width of each, by the scale of the stairs next to it.
fn pair_belt(code: f64) -> Option<f64> {
    (code == 926. && !WEB_LOOK).then_some(1.06)
}
/// Dangsan has four escalators side by side across the island, with a way to
/// either side: 24496, 24498 and 24499. The width is by the scale of the steps, as far as the island leaves it.
fn four(code: f64) -> bool {
    code == 913. && !WEB_LOOK
}

const ESCALATOR_RUN: f64 = 0.292;
/// Along the flight from the centre of its first tread. At Dangsan the suspended
/// ceiling ends over the first riser, leaving the descending lanes open below the slab.
fn ceiling_lip(code: f64) -> f64 {
    if four(code) { -ESCALATOR_RUN / 2. } else { 1.5 }
}

fn both_ends(mut hall: Hall, code: f64, middle: f64) -> Hall {
    if four(code) {
        // On the two outside lanes a descending foot can be nearly a metre above
        // the tread. End the slab nine pitches from the foot, before mirroring
        // the opening. Its soffit, floor, end wall and rails all use this edge.
        let edge = hall.flights[0].d + 9. * ESCALATOR_RUN;
        hall.well[0] = hall.well[0].min(edge);
    }
    hall.both_ways(middle)
}

/// Samseong Jungang is the other way round: escalators at the end the trains come in by (28553),
/// a flight of stairs at the other (30197).
/// Sapyeong has two escalators at the end the trains leave by (23480) and broad
/// stone stairs at the other (27314, 33805). Both photographs show one platform
/// each, and the other is taken to be alike.
fn one_end(code: f64) -> Option<f64> {
    match code as u32 {
        924 if !WEB_LOOK => Some(1.),
        928 if !WEB_LOOK => Some(-1.),
        _ => None,
    }
}
/// What stands before the escalators.
#[derive(Clone, Copy, PartialEq)]
enum Gate {
    /// White posts at both sides and in the middle, with rails up to the steps.
    Railed,
    /// The same with fixed stairs in place of the escalator on this side.
    Beside(f64),
    /// Two dark posts without rails: photo 26005.
    Dark,
}
/// Low rails lead to the steps, with posts at their ends that carry yellow
/// notices and a lit arrow: photos 19291, 18802, 28553, 30187, 494, 498 and 495.
/// `along` counts from the first step up the flight. `right` is the side of
/// those who walk up to it. Sizes are estimates. The posts of the `first` part
/// of the line are dark steel without notices (32430, 32393 and 32347).
fn landing(b: &Batch, along: &dyn Fn(f64) -> f64, [x, f, half]: [f64; 3], right: f64, gate: Gate, first: bool, down: bool) {
    // Clear of the round ends of the handrails.
    const POST: f64 = -1.7;
    let dark = gate == Gate::Dark;
    let plain = first && !WEB_LOOK;
    for o in [-1., 0., 1.] {
        if dark && o == 0. || matches!(gate, Gate::Beside(stairs) if o * stairs > 0.) {
            continue;
        }
        let q = x + o * half;
        let p = along(POST);
        let e = along(-1.16);
        b.box_(Mat::STEEL, p, q, f + 0.5, 0.09, 1., 0.09, if dark || plain { 0x2c3033 } else { 0xe4e5e3 });
        b.box_(Mat::RUBBER, p, q, f + 1.03, 0.092, 0.13, 0.092, 0x1c1e20);
        if !WEB_LOOK {
            let front = along(POST - 0.0475);
            b.box_(Mat::RUBBER, p, q, f + 0.06, 0.1, 0.12, 0.1, 0x1c1e20);
            for h in [0.42, 0.54, 0.66, 0.78].into_iter().filter(|_| !plain) {
                b.box_(Mat::PAINT, front, q, f + h, 0.062, 0.075, 0.004, 0xf0bf1e);
                b.box_(Mat::RUBBER, along(POST - 0.05), q, f + h, 0.026, 0.04, 0.003, 0x24272a);
            }
            // The escalator on the right runs up, the one on the left comes down.
            let closed = if matches!(gate, Gate::Beside(_)) { down } else { o * right < 0. };
            b.box_(Mat::LAMP, front, q, f + 1.03, 0.05, 0.05, 0.004, if closed { 0xff3b2e } else { 0x3dff9a });
        }
        if o == 0. || dark {
            continue;
        }
        for h in [0.2, 0.88] {
            b.rod(Mat::STEEL, b.coord(p, q, f + h), b.coord(e, q, f + h), 0.02, 0xc9cccd, 0.);
        }
        for i in js::range(1., 8.) {
            let t = p + (e - p) * i / 8.;
            b.rod(Mat::STEEL, b.coord(t, q, f + 0.2), b.coord(t, q, f + 0.88), 0.009, 0xc9cccd, 0.);
        }
    }
}
/// How a flight is split, with the fixed stairs on the side `low`.
fn shared(code: f64, x: f64, width: f64, low: f64, moving: bool) -> nine_wells::Share {
    let half = width / 2.;
    let (stairs, belts) = match pair_belt(code) {
        _ if !moving => (Some([x, width]), None),
        Some(belt) => (Some([x + low * belt, width - 2. * belt]), Some(([x + low * (belt - half), 2. * belt], 2.))),
        None if beside(code) => (Some([x + low * half / 2., half]), Some(([x - low * half / 2., half], 1.))),
        None => (None, Some(([x, width], if four(code) { 4. } else { 2. }))),
    };
    nine_wells::Share { stairs, belts }
}
/// The same for a flight as the hall above has it. People come out along `out`.
pub(super) fn share(hall: &Hall, f: &Flight, id: &str, out: f64) -> nine_wells::Share {
    let code = address(id);
    let low = nine_wells::away(hall, f);
    shared(code, f.x, f.width, low, moves(code) || one_end(code).is_some_and(|way| out == low * way))
}
/// Centre and width of the flights over one platform.
fn access_of(code: f64, &Apron { left, right, fence }: &Apron, paired: bool) -> [f64; 2] {
    let island = paired || fence == 0.;
    // From the middle of the flight to the wall.
    let off = if pair_belt(code).is_some() { 1.87 } else { 1.27 };
    let centre = if island {
        (left + right) / 2.
    } else if fence > 0. {
        right - off
    } else {
        left + off
    };
    let width = match (island, moves(code)) {
        _ if island && four(code) => (right - left - 5.2).clamp(2.64, 5.8),
        _ if !island && pair_belt(code).is_some() => 3.46,
        _ if !island && one_end(code).is_some() => 2.26,
        (true, true) => 2.64,
        (true, false) => 2.24,
        (false, true) => 2.26,
        (false, false) => 1.94,
    };
    [centre, width]
}
fn pairs(st: &Platform) -> bool {
    matches!(st.siding.as_deref(), Some("outer" | "inner"))
}
/// The flights at both ends of the platform go on to one ticket hall.
pub fn nine_concourse(c: &Course, st: &Platform, aprons: &[Apron], [f, y]: [f64; 2], [wall, far_wall]: [f64; 2]) -> Arc<Hall> {
    let code = address(&st.stop.code);
    let up = |p: &Apron| {
        let [x, width] = access_of(code, p, pairs(st));
        flight(st.d + 14., x, width, y - f)
    };
    let hall = hall_over(c, st, f, y, wall, far_wall, aprons.iter().map(up).collect(), None, hall_rise("K9", &st.stop.code));
    keep_hall(c, st, if WEB_LOOK { hall } else { both_ends(hall, code, st.d) })
}

// Yeouido and Saetgang have a broad, ribbed light box and recessed pairs
// above the doors. Bongeunsa uses a narrow strip and Seokchon square lights.
// Dimensions and spacing are estimates from platform views, not surveys.
pub fn nine_station(
    b: &Batch,
    st: &Platform,
    aprons: &[Apron],
    labels: &Signs,
    [a, z]: [f64; 2],
    [f, y]: [f64; 2],
    [wall, far_wall]: [f64; 2],
    above: Option<&Hall>,
) -> Stands {
    let mut stands = Stands::default();
    let code = address(&st.stop.code);
    let first = code <= 925.;
    let third = code >= 931.;
    let guided = [915., 920., 923.].contains(&code);
    let roof = f + 3.25;
    let mid = st.d;
    let train = &b.course.line.train;
    let cars = car_centres(&b.course, st);
    let paired = pairs(st);
    // Platform photos in docs/photo-audit/airport.md. Use the phase for unobserved details.
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    // Only a side platform identifies the direction. An island uses
    // common details independent of the current train.
    let split = st.layout.as_deref() == Some("side") && st.side < 0. && matches!(st.siding.as_deref(), None | Some("through" | "bypass"));
    let detail = |side: f64| platform_details(&b.course.line.code, &st.stop.code, if split { side * b.course.dir } else { 0. });
    let finish = survey.tile.unwrap_or(if code == 915. { 0xf0efeb } else if first { 0xf4ecdf } else { 0xfafcfa });
    // Straight-down ceiling light needs less lift on upright faces.
    // Beside the floor the panels are a shade darker in photographs 228, 494,
    // 734, 3344, 5867, 20098 and 28553, and the columns about as bright (41270).
    let (lift, shaft) = if WEB_LOOK { (1.25, 1.25) } else { (1., 1.15) };
    let wall_paint = tint(finish, lift);
    let pitches = |pitch: f64, offset: f64| js::upto(mid + offset + js::ceil((a + 0.5 - mid - offset) / pitch) * pitch, z - 0.5, pitch);
    // Seokchon Gobun has a raised oval in the ceiling around its middle column.
    let oval = |d: f64, margin: f64| code == 932. && oval_at(d - mid, -margin) > 0.;
    // Square panels in pairs over every doorway, by the distance of each from
    // its middle: photos 5124, 30190, 5123, 33782, 5120, 5197, 33938, 5117 and
    // 33773. Seokchon and Hanseong Baekje have single ones: 33786 and 33779.
    let door_pair = match code as u32 {
        931 => Some(0.66),
        932 => Some(0.6),
        934 => Some(0.37),
        936 => Some(0.72),
        938 => Some(0.55),
        _ => None,
    };
    // The track box continues above the passenger-side suspended ceiling.
    let halls: Vec<_> =
        aprons.iter().map(|p| nine_hall(code, p.left, p.right, if paired || p.fence == 0. { 1. } else { p.fence }, roof)).collect();
    let plate = |from: f64, to: f64, left: f64, right: f64| {
        if to - from > 0.01 && right - left > 0.01 {
            b.sweep(Mat::CEMENT, from, to, &[P(left, y), P(right, y)], 0x454749, 2., 3.2);
        }
    };
    let mut flights: Vec<_> = above.iter().flat_map(|hall| &hall.flights).collect();
    js::sort_by(&mut flights, |m, n| m.x - n.x);
    // Open over the flights that go on to the ticket hall.
    let pierced = |from: f64, to: f64, left: f64, right: f64, [u, v]: [f64; 2]| {
        let p = js::min(to, js::max(from, u));
        let q = js::min(to, js::max(p, v));
        plate(from, p, left, right);
        plate(q, to, left, right);
        let mut x = left;
        for flight in &flights {
            plate(p, q, x, flight.x - flight.width / 2. - 0.05);
            x = flight.x + flight.width / 2. + 0.05;
        }
        plate(p, q, x, right);
    };
    let slab = |from: f64, to: f64, left: f64, right: f64| {
        let well = above.map_or([z, z], |hall| hall.well);
        let Some(rear) = above.and_then(|hall| hall.rear) else { return pierced(from, to, left, right, well) };
        pierced(from, js::min(mid, to), left, right, rear);
        pierced(js::max(mid, from), to, left, right, well);
    };
    // The ceiling height over a point, for whatever hangs from it.
    let over = |d: f64, x: f64| {
        let u = x - (aprons[0].left + aprons[0].right) / 2.;
        if code == 934. && cove_at(d - mid) && js::abs(u) < COVE_HALF {
            return cove_top(u, roof, y);
        }
        halls.iter().flatten().find(|h| js::abs(d - mid) < h.half && x > h.left && x < h.right).map_or(roof, |h| h.top)
    };
    if let Some(half) = halls.first().copied().flatten().map(|h| h.half) {
        slab(a, mid - half, wall, far_wall);
        slab(mid + half, z, wall, far_wall);
        let mut row: Vec<_> = halls.iter().flatten().copied().collect();
        js::sort_by(&mut row, |p, q| p.left - q.left);
        let mut from = wall;
        for h in row {
            slab(mid - half, mid + half, from, h.left);
            from = h.right;
        }
        slab(mid - half, mid + half, from, far_wall);
    } else {
        slab(a, z, wall, far_wall);
    }
    if !WEB_LOOK {
        nine_median(b, mid, [a, z], y, |x| aprons.iter().any(|p| x > p.left - 1. && x < p.right + 1.));
    }
    // A pair of tubes along the track. They leave gaps and hang in two rows:
    // photos 4411, 18802, 26129 and 27922.
    // Housings and vents on the ceiling use the unlit material: anything lit
    // would drop a dark patch on the polished floor below.
    let tubes = |d: f64, x: f64| {
        b.box_(Mat::LIGHT, d, x, roof - 0.02, 0.27, 0.036, 1.36, 0x868789);
        for o in [-0.06, 0.06] {
            b.box_(Mat::STRIP, d, x + o, roof - 0.044, 0.05, 0.02, 1.28, 0xfffef9);
        }
    };
    // Sports Complex: outside the wide middle the wall curves in towards the
    // ceiling and ends below a line of light. Photos 6223 and 6238; the depth
    // of the curve is an estimate.
    let lean = |x: f64, s: f64, paint: Color| {
        let curve = |t: f64| x + s * t;
        let line = [0., 1., 2., 3., 4., 5., 6.].map(|i: f64| {
            let k = i / 6.;
            P3(curve(0.016 + 0.62 * js::pow(k, 2.2)), f + (1.3 + 1.82 * k), 1.12 + 0.1 * k)
        });
        for [u, v] in [[a, mid - 33.], [mid + 33., z]] {
            if v - u <= 1. {
                continue;
            }
            b.sweep(Mat::PAINT, u, v, &line, paint, 1.8, 3.2);
            let tip = line[6][0];
            let end = if js::abs(u - mid) < 34. { u } else { v };
            b.sweep(Mat::STRIP, u, v, &[P(tip - s * 0.14, roof - 0.1), P(tip - s * 0.02, roof - 0.1)], 0xf5fffd, 1., 3.2);
            for h in [1.95, 2.75] {
                let g = curve(0.02 + 0.62 * js::pow((h - 1.3) / 1.82, 2.2));
                b.sweep(Mat::BASE, u, v, &[P(g, f + h - 0.012), P(g, f + h)], 0x686866, 1., 3.2);
            }
            let at = |d: f64, i: usize, o: f64| b.coord(d + o, line[i][0] + s * 0.004, line[i][1]);
            for d in pitches(2.4, 0.).into_iter().filter(|&d| d > u && d < v) {
                for i in 1..7 {
                    b.quad(Mat::BASE, at(d, i - 1, -0.006), at(d, i - 1, 0.006), at(d, i, 0.006), at(d, i, -0.006), 0x696967, 1.);
                }
            }
            for i in 1..7 {
                let (low, high) = (line[i - 1][1], line[i][1]);
                b.quad(Mat::PAINT, at(end, i - 1, 0.), at(end, i, 0.), b.coord(end, x, high), b.coord(end, x, low), paint, 1.);
            }
        }
    };
    for (x, s) in [(wall, 1.), (far_wall, -1.)] {
        let panel = detail(s).tile;
        let side = aprons.iter().any(|p| p.left == x || p.right == x);
        b.sweep(
            if side { Mat::PAINT } else { Mat::CEMENT },
            a,
            z,
            &[P3(x, -0.41, 0.18), P3(x, f, 0.58), P3(x, f + 1.73, 1.2), P3(x, roof, 0.98), P3(x, y, 0.25)],
            if side { tint(panel.map_or(wall_paint, |p| tint(p, lift)), 1.35) } else { color(0x888a89) },
            1.8,
            3.2,
        );
        let face = x + s * 0.015;
        // One panel of the wall is the name: see nine_wall.rs.
        let whole = side && first && !WEB_LOOK;
        if whole {
            nine_wall::joints(b, [a, z], face, f, mid + 3. * b.course.dir, b.course.dir);
        } else if side {
            for h in [0.13, if first { 0.55 } else { 0.35 }, 1.15, 1.95, 2.75] {
                b.sweep(Mat::BASE, a, z, &[P(face, f + h - 0.012), P(face, f + h)], 0x686866, 1., 3.2);
            }
            for d in pitches(2.4, 0.) {
                b.box_(Mat::BASE, d, face, f + 1.63, 0.012, 3.21, 0.012, 0x696967);
            }
        } else {
            for h in [0.42, 0.71, 3.84] {
                b.sweep(Mat::STEEL, a, z, &[P(face, h), P(face, h + 0.11)], 0x494f53, 1., 3.2);
            }
        }
        if side {
            // Pale granite dado of the first phase, below the panels
            // and hardly darker than them. Photos 35222, 35226 and 27314.
            if first {
                b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.012, f + 0.13), P(x + s * 0.012, f + 0.54)], tint(0xb1b3b3, lift), 1., 3.2);
            }
            // Speckled slabs as high as the benches at Seonjeongneung: 34752 and 36497.
            if code == 927. && !WEB_LOOK {
                let slab = [P(x + s * 0.02, f + 0.13), P(x + s * 0.02, f + 0.48)];
                b.sweep(FLECK_PAVING, a, z, &slab, 0xc4bcb6, GRAIN_PITCH, 3.2);
                b.sweep(Mat::BASE, a, z, &[P(x + s * 0.022, f + 0.472), P(x + s * 0.022, f + 0.484)], 0x686866, 1., 3.2);
            }
            b.sweep(Mat::GRANITE, a, z, &[P(x + s * 0.024, f), P(x + s * 0.024, f + 0.13)], 0x515454, 1., 3.2);
            b.sweep(Mat::STRIP, a, z, &[P(x + s * 0.07, roof - 0.25), P(x + s * 0.07, roof - 0.2)], 0xf5fffd, 1., 3.2);
            if code == 930. {
                lean(x, s, tint(wall_paint, 1.35));
            }
        }
        for d in pitches(12., 3. * b.course.dir) {
            if side && js::abs(d - mid) >= 13. && js::abs(d - mid) <= 21. {
                continue;
            }
            let h = f + 1.55;
            let inset = side && panel.is_some() && first;
            let rescue = code == 906. && panel.is_some() && s * b.course.dir == -1. && js::abs(d - mid) < 4.;
            if whole {
                let [middle, tall] = nine_wall::NAME;
                b.face(labels.name_for(s < 0.), d, x + s * 0.021, f + middle, nine_wall::PANEL - 0.014, tall - 0.014, s * HALF, WHITE, 0.);
                if !rescue {
                    nine_wall::help(b, code as u32, d, x, s, f);
                }
                // One to either side of the stairs, where no cabinet stands.
                let along = (d - mid) * b.course.dir;
                let taken = relief_at(code as u32).is_some_and(|goods| js::abs(along - goods.0) < 0.1);
                if !taken && [-33., 27.].iter().any(|t| js::abs(along - t) < 0.1) {
                    nine_boards::timetable(b, d + nine_wall::beside(-b.course.dir, b.course.dir), x, s, f);
                }
            } else if inset {
                b.box_(Mat::BASE, d, x + s * 0.024, h, 0.018, 0.814, 1.614, 0x5a5650);
            } else {
                b.box_(Mat::STEEL, d, x + s * 0.047, h, 0.077, 0.836, 1.65, 0x6e7174);
            }
            let offset = if inset { 0.036 } else { 0.092 };
            if !whole {
                b.face(labels.name_for(s < 0.), d, x + s * offset, h, 1.6, 0.8, s * HALF, WHITE, 0.);
            }
            // Glazed lightbox frame and clips on the observed side only.
            if side && panel.is_some() && (code == 926. || code == 931. || code == 938.) {
                for o in [-1., 1.] {
                    b.box_(Mat::STEEL, d + o * 0.813, x + s * 0.095, h, 0.044, 0.834, 0.029, 0xb8b5b1);
                    b.box_(Mat::STEEL, d + o * 0.63, x + s * 0.104, h + 0.392, 0.036, 0.061, 0.043, 0x777776);
                    if code == 938. {
                        b.box_(Mat::STEEL, d + o * 0.63, x + s * 0.104, h - 0.392, 0.036, 0.061, 0.043, 0x777776);
                    }
                }
            }
            // One cabinet to a wall, at a name board clear of benches and machines.
            if let Some((at, beside, strip, _)) = relief_at(code as u32).filter(|goods| side && !WEB_LOOK && goods.3.here(b, st, x))
                && js::abs(d - mid - at * b.course.dir) < 0.1
            {
                let out = beside * s * b.layout_sign(d);
                let out = if whole && out != 0. { nine_wall::beside(js::sign(out), b.course.dir) } else { out };
                relief(b, d + out, x + s * 0.02, s, f, strip);
            }
            if rescue {
                // Rescue equipment under the name on the Magongnaru side. Its red
                // head touches the panel with the name: photo 529.
                b.box_(Mat::STEEL, d, x + s * 0.104, f + 0.72, 0.18, 1., 1.42, 0x858487);
                b.box_(Mat::PAINT, d, x + s * 0.201, f + 1.135, 0.024, 0.165, 1.42, 0xb42621);
                for o in [-0.45, 0., 0.45] {
                    b.box_(Mat::GLASS, d + o, x + s * 0.207, f + 0.69, 0.036, 0.65, 0.42, 0xb8d4d9);
                }
            }
        }
        if side {
            super::props::placing::platform::under::back_wall(b, st, x, s, f);
            if whole {
                for t in [-39.2, 8.8, 32.8].map(|t| mid + t * b.course.dir).into_iter().filter(|d| *d > a + 2. && *d < z - 2.) {
                    nine_boards::stand(b, t, x, s, f);
                }
                nine_boards::strips(b, [a, z], x, s, f, mid);
                nine_boards::extinguisher(b, mid + 25. * b.course.dir, x, s, f);
            }
            for d in pitches(24., 8.8 * b.course.dir) {
                if whole || js::abs(d - mid) >= 12. && js::abs(d - mid) <= 23. {
                    continue;
                }
                b.box_(Mat::STEEL, d, x + s * 0.045, f + 1.56, 0.08, 1.02, 4.06, 0x696d6e);
                b.face(labels.map, d, x + s * 0.093, f + 1.56, 3.98, 0.96, s * HALF, WHITE, 0.);
            }
        }
    }
    // Positive s points from the glazing into the walking area.
    let door_bay = |edge: f64, s: f64, cross: bool| {
        let at = |u: f64| edge + s * u;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(at(0.058), roof), P(at(0.058), f + 2.94), P(at(0.308), f + 2.94), P(at(0.308), roof)],
            0x292b31,
            1.,
            3.2,
        );
        for h in js::upto(2.97, 3.25, 0.044) {
            b.sweep(Mat::PAINT, a, z, &[P(at(0.313), f + h), P(at(0.313), f + h + 0.013)], 0x656771, 1., 3.2);
        }
        b.sweep(Mat::GRANITE, a, z, &[P(at(0.31), f + 0.006), P(at(0.46), f + 0.006)], 0x7a7e81, 1., 3.2);
        if code == 925. {
            b.sweep(Mat::PAINT, mid - 5., mid + 5., &[P(at(2.2), f + PAD), P(at(2.39), f + PAD)], 0xb3374a, 1., 3.2);
        }
        // Continuous guide strip along the doors (Yeouido, Dongjak and Express Bus Terminal).
        if guided {
            b.sweep(Mat::OCHRE_RIBS, a, z, &[P(at(1.82), f + RIB), P(at(2.12), f + RIB)], tint(0xfff8e6, 1.), 0.3, 3.2);
        }
        // Six tactile tiles per doorway, aligned to the same rolling-stock
        // coordinates as the sliding leaves, including the opposite platform.
        for (index, car) in cars.iter().enumerate() {
            for off in &train.doors {
                let d = car - off;
                // The unused ends of the platform have no number.
                if index < train.count as usize && !WEB_LOOK {
                    // Car 1 is ahead of trains to VHS Medical Center.
                    let way = b.course.dir;
                    let number = if way > 0. { index + 1 } else { train.count as usize - index };
                    let door = 1 + train.doors.iter().filter(|&&other| (off - other) * way > 0.01).count();
                    nine_doors::Door { d, edge, s, floor: f }.marks(b, code as u32, [number, door], train.count as usize, PAD, PRINT);
                }
                b.sweep_with(
                    Mat::OCHRE_BUMPS,
                    d - 0.90,
                    d + 0.90,
                    &[P(at(0.58), f + PAD), P(at(0.88), f + PAD)],
                    tint(if WEB_LOOK && code == 924. { 0xffbf35 } else { 0xfff5e6 }, 1.),
                    0.30,
                    2.,
                    Sweep { uv_origin: d, ..Sweep::default() },
                );
                for o in [-1., 1.] {
                    let q = d + o * 0.746;
                    b.sweep_with(
                        Mat::PAINT,
                        q - 0.148,
                        q + 0.148,
                        &[P(0., f + PAD + PRINT), P(-s * 0.125, f + PAD + PRINT)],
                        0x292729,
                        1.,
                        0.148,
                        Sweep {
                            shift: Some(&|_| at(0.875)),
                            stretch: Some(&|t| js::max(0., 1. - js::abs(t - q) / 0.148)),
                            ..Sweep::default()
                        },
                    );
                }
                // A third triangle at the middle carries the door number and points
                // away from the doors: photos 39354, 39227, 39183 and 39795.
                let taper = |t: f64| js::max(0., 1. - js::abs(t - d) / 0.148);
                let form = Sweep { shift: Some(&|_| at(0.585)), stretch: Some(&taper), ..Sweep::default() };
                b.sweep_with(Mat::PAINT, d - 0.148, d + 0.148, &[P(0., f + PAD + PRINT), P(s * 0.125, f + PAD + PRINT)], 0x292729, 1., 0.148, form);
                if first {
                    for delta in [-0.46, 0.46] {
                        b.box_(Mat::LIGHT, d + delta, at(0.77), roof - 0.024, 0.246, 0.052, 0.63, 0x87878b);
                        b.box_(Mat::LAMP, d + delta, at(0.77), roof - 0.054, 0.168, 0.022, 0.42, 0xf4fcff);
                        for o in [-1., 1.] {
                            b.pole(Mat::LAMP, d + delta + 0.21 * o, at(0.77), roof - 0.054, 0.083, 0.021, 0xf4fcff);
                        }
                    }
                } else if !third {
                    b.pole(Mat::LIGHT, d, at(0.79), roof - 0.028, 0.162, 0.06, 0x888889);
                    b.pole(Mat::LAMP, d, at(0.79), roof - 0.06, 0.128, 0.022, 0xfafaff);
                }
            }
        }
        if first && !WEB_LOOK {
            nine_doors::exit_lights(b, &cars, train.length, edge, s, f, mid);
            if nine_boards::has_adverts(code as u32) {
                for (i, car) in cars.iter().enumerate() {
                    nine_boards::advert(b, i, *car, at(0.313), s, roof);
                    if code == 915. && i % 2 == 0 {
                        nine_boards::pane(b, false, *car, at(0.18), s, f);
                    }
                }
            }
        }
        if third {
            let panel = |d: f64, u: f64| {
                b.box_(Mat::LIGHT, d, at(u), roof - 0.018, 0.674, 0.04, 0.674, 0x77787b);
                b.box_(Mat::STRIP, d, at(u), roof - 0.04, 0.59, 0.016, 0.59, 0xf3fbff);
            };
            if let Some(pair) = door_pair {
                for car in &cars {
                    for off in &train.doors {
                        for o in [-pair, pair] {
                            panel(car - off + o, 0.87);
                        }
                    }
                }
            }
            // Songpa Naru has no second row, only the well before the flights: photo 494.
            let rows: &[f64] = match (code == 934., door_pair) {
                // The second row is in nine_rest.rs.
                _ if code == 938. && !WEB_LOOK => &[],
                (true, _) => &[],
                (_, Some(_)) => &[2.63],
                _ => &[0.87, 2.63],
            };
            for d in pitches(3., 1.5) {
                for &u in rows {
                    if u > 2. && oval(d, 0.4) {
                        continue;
                    }
                    if cross && u > 2. {
                        b.box_(Mat::LIGHT, d, at(u), roof - 0.018, 1.34, 0.04, 0.236, 0x77787b);
                        b.box_(Mat::STRIP, d, at(u), roof - 0.04, 1.28, 0.016, 0.17, 0xf3fbff);
                        continue;
                    }
                    panel(d, u);
                }
            }
        } else if code == 926. || code == 927. {
            for d in pitches(2.4, 0.) {
                tubes(d, at(1.72));
            }
        } else if !first && !cross {
            b.sweep(Mat::STRIP, a, z, &[P(at(1.64), roof - 0.049), P(at(1.81), roof - 0.049)], 0xfafaff, 1., 3.2);
        }
    };
    // Grey steel box under a pale timber lid in the first phase. Later stops
    // have a timber slab in an open steel frame. Photos 35229 and 35197.
    // The timber differs by station: 35220, 35214, 35202 and 35199.
    let timber = match code as u32 {
        908 => 0x9a5230,
        912 => 0x6b4430,
        924 => 0x7d4a2c,
        927 => 0x8a5a34,
        928 => 0xc08a4a,
        _ if first => 0xc99a56,
        _ => 0x7d5638,
    };
    // Bare steel mirrors the dark of the room, and the legs came out nearly
    // black. They are pale grey in every photograph, and so is the stone.
    let rail = if WEB_LOOK { Mat::STEEL } else { Mat::PAINT };
    let seat_of = |d: f64, x: f64, board: u32| {
        if first {
            if WEB_LOOK {
                b.box_(Mat::STEEL, d, x, f + 0.2, 0.42, 0.4, 1.74, if code == 924. { 0xc9ccd0 } else { 0x8f9294 });
            } else {
                nine_box(b, code, d, x, f);
            }
            b.box_(Mat::PAINT, d, x, f + 0.425, 0.46, 0.05, 1.8, board);
        } else {
            for o in [-1., 1.] {
                // Flat bar bent into a closed ring at each end: photos 35190 and 35304.
                for q in [-0.21, 0.21] {
                    b.box_(rail, d + o * 0.86, x + q, f + 0.29, 0.035, 0.58, 0.09, 0x9da2a5);
                }
                for h in [0.0175, 0.5625] {
                    b.box_(rail, d + o * 0.86, x, f + h, 0.42, 0.035, 0.09, 0x9da2a5);
                }
            }
            for q in [-0.2, 0.2] {
                b.box_(rail, d, x + q, f + 0.37, 0.03, 0.06, 1.7, 0x9da2a5);
            }
            b.box_(Mat::PAINT, d, x, f + 0.425, 0.41, 0.05, 1.64, board);
            // Low hoops standing on the board: photos 34752, 35199, 35197, 739 and 6229.
            if (927. ..=930.).contains(&code) {
                for o in [-0.29, 0.29] {
                    b.box_(rail, d + o, x, f + 0.525, 0.33, 0.022, 0.045, 0xc3c7c9);
                    for q in [-0.154, 0.154] {
                        b.box_(rail, d + o, x + q, f + 0.482, 0.022, 0.07, 0.045, 0xc3c7c9);
                    }
                }
            }
        }
        b.face(Mat::SHADOW, d, x, f + 0.028, 1.1, 2.6, 0., WHITE, -HALF);
    };
    let seat = |d: f64, x: f64| seat_of(d, x, timber);
    // Board with two low handles on three granite feet: photo 35226.
    let stone_seat = |d: f64, x: f64| {
        for o in [-0.72, 0., 0.72] {
            let (stone, tone) = if WEB_LOOK { (Mat::GRANITE, 0xaaa79f) } else { (Mat::PAINT, 0xc8c5bf) };
            b.box_(stone, d + o, x, f + 0.2, 0.4, 0.4, 0.2, tone);
        }
        b.box_(Mat::PAINT, d, x, f + 0.43, 0.46, 0.06, 1.8, timber);
        for o in [-0.3, 0.3] {
            b.box_(Mat::STEEL, d + o, x, f + 0.505, 0.3, 0.03, 0.03, 0xb9bdc0);
        }
        b.face(Mat::SHADOW, d, x, f + 0.028, 1.1, 2.6, 0., WHITE, -HALF);
    };
    let board = |d: f64, x: f64, label: SignKey, w: f64, h: f64| {
        let level = f + 2.58;
        b.box_(Mat::RUBBER, d, x, level, w + 0.068, h + 0.066, 0.14, 0x38393b);
        b.face(label, d - 0.074, x, level, w, h, 0., WHITE, 0.);
        b.face(label, d + 0.074, x, level, w, h, PI, WHITE, 0.);
        let top = over(d, x);
        for side in [-1., 1.] {
            b.box_(Mat::STEEL, d, x + side * w * 0.39, (top + level + h / 2.) / 2., 0.037, top - level - h / 2., 0.037, 0x969698);
        }
    };
    // Flights rise beside each other through an opening in the ceiling and are
    // open to the platform: photos 28553, 18802, 494 and 30203. The wall behind
    // stands where they reach the ceiling. Rise, pitch and positions are estimated.
    let deep = 6.;
    let lip = ceiling_lip(code);
    // Length and height of the opening above a flight, and where its lid ends.
    let beyond = |dir: f64| above.filter(|hall| dir > 0. || hall.rear.is_some());
    let opening = |dir: f64| match beyond(dir) {
        Some(hall) => [hall.well[1] - mid - 14., hall.y - 0.5, hall.well[0] - mid - 14.],
        _ => [8.9, y - 0.02, 8.9],
    };
    let flank = |x: f64, d: f64, dir: f64, width: f64, slope: f64| {
        let [shaft, top, lid] = opening(dir);
        let p = |u: f64, q: f64, h: f64| b.coord(d + dir * u, q, h);
        for o in [-1., 1.] {
            let q = x + o * (width / 2. + 0.05);
            // Panels under the string, cut along the slope, and the kerb on top.
            b.quad(Mat::PAINT, p(0., q, f), p(deep, q, f), p(deep, q, roof), p(0., q, f + 0.1), if code == 938. { color(0xc9cccd) } else { wall_paint }, 1.);
            let e = q + o * 0.006;
            b.quad(Mat::BASE, p(0., e, f), p(deep, e, f), p(deep, e, f + 0.13), p(0., e, f + 0.1), 0x3b3d3f, 1.);
            for h in [0.55, 1.15, 1.95, 2.75] {
                let from = h / slope;
                b.box_(Mat::BASE, d + dir * (deep + from) / 2., q + o * 0.004, f + h, 0.01, 0.014, deep - from, 0x65686c);
            }
            b.box_r(
                Mat::STEEL,
                d + dir * deep / 2.,
                q,
                (f + roof) / 2. + 0.05,
                0.13,
                0.12,
                js::hypot(&[deep, roof - f]),
                0xb4b8ba,
                0.,
                dir * js::atan((roof - f) / deep),
                0.,
            );
            // Lit sides of the opening above.
            b.quad(Mat::LIGHT, p(lip, q, roof), p(shaft, q, roof), p(shaft, q, top), p(lip, q, top), 0xb9b9b5, 1.);
            let end = js::min(shaft, 8.9);
            let e = q - o * 0.03;
            b.quad(Mat::STRIP, p(1.7, e, y - 0.32), p(end, e, y - 0.32), p(end, e, y - 0.24), p(1.7, e, y - 0.24), 0xf5fffd, 1.);
        }
        let (l, m) = (x - width / 2. - 0.05, x + width / 2. + 0.05);
        b.quad(Mat::LIGHT, p(lip, l, roof), p(lip, m, roof), p(lip, m, y - 0.02), p(lip, l, y - 0.02), 0xa5a5a2, 1.);
        b.quad(Mat::LIGHT, p(lip, l, y - 0.03), p(lid, l, y - 0.03), p(lid, m, y - 0.03), p(lip, m, y - 0.03), 0xc3c4c1, 1.);
        if lid == shaft {
            b.quad(Mat::LIGHT, p(shaft, l, roof), p(shaft, m, roof), p(shaft, m, y - 0.02), p(shaft, l, y - 0.02), 0x8f908e, 1.);
        }
        // The back carries the courses and the dark skirting of the walls.
        let back = d + dir * deep;
        b.box_(Mat::PAINT, back, x, (f + roof) / 2., width + 0.2, roof - f, 0.16, wall_paint);
        for h in [0.35, 1.15, 1.95, 2.75] {
            b.box_(Mat::BASE, back, x, f + h, width + 0.208, 0.014, 0.168, 0x65686c);
        }
        for k in [-1., 1.] {
            b.box_(Mat::BASE, back, x + k * width / 6., f + 1.69, 0.012, 3.1, 0.168, 0x65686c);
        }
        b.box_(Mat::BASE, back, x, f + 0.065, width + 0.21, 0.13, 0.18, 0x3b3d3f);
        if !WEB_LOOK {
            back_fittings(b, first, back + dir * 0.08, dir, x, width, f);
        }
    };
    // The fixed steps are unlit, as the light from straight above misses risers.
    // Steps are solid down to the floor in front of the back wall and thin past it.
    let tread = |key: Mat, t: f64, at: f64, x: f64, h: f64, width: f64, run: f64, color: u32| {
        let low = if t < deep { 0. } else { roof - f + 0.01 };
        if h - low > 0.02 {
            b.box_(key, at, x, f + (h + low) / 2., width, h - low, run, color);
        }
    };
    let step = |i: f64| if i % 2. != 0. { 0x8b8a85 } else { 0x93928c };
    // The fixed stairs of a mixed flight lie on the side `low`.
    let escalator = |x: f64, d: f64, dir: f64, width: f64, low: f64| {
        let green = code == 936. || code == 938.;
        let along = |t: f64| d + dir * t;
        let split = beside(code);
        let on = beyond(dir).map(|hall| &hall.flights[0]);
        let (run, rise) = if on.is_some() { (ESCALATOR_RUN, 0.157) } else { (0.32, 0.17) };
        let count = on.map_or(28., |flight| flight.count);
        let climb = Climb { b, d: along(-run / 2.), way: dir, f, steps: count, run, rise, drift: 0., crest: on.is_some() && !WEB_LOOK };
        // Middle and width of each lane, and whether it is the fixed stairs.
        let half = width * 0.5;
        let lanes = match pair_belt(code) {
            Some(belt) => {
                let fixed = width - 2. * belt;
                vec![
                    (x + low * (half - fixed / 2.), fixed, true),
                    (x + low * (1.5 * belt - half), belt, false),
                    (x + low * (belt / 2. - half), belt, false),
                ]
            }
            None if four(code) => [-1.5, -0.5, 0.5, 1.5].map(|k| (x + k * width / 4., width / 4., false)).to_vec(),
            None => [-1., 1.].map(|side| (x + side * width * 0.25, half, split && side == low)).to_vec(),
        };
        for &(q, lane, stairs) in &lanes {
            for i in js::range(0., count) {
                let h = rise * (i + 1.);
                let at = along(i * run);
                let (material, paint) = if stairs { (Mat::LIGHT, step(i)) } else { (Mat::BASE, 0x26282c) };
                tread(material, i * run, at, q, h, lane, run + 0.002, paint);
                if stairs {
                    b.box_(Mat::STEEL, at - dir * 0.137, q, f + h, lane, 0.01, 0.043, 0xe1ded7);
                }
            }
            if !stairs {
                climb.treads(q, lane - 0.17);
                climb.plate(q, lane - 0.1);
            }
        }
        // Steel tubes instead of a glass panel along the outside of the stairs.
        let tubes = !WEB_LOOK && split;
        if tubes {
            let q = x + low * (width / 2. - 0.02);
            let [shaft, ..] = opening(dir);
            let at = |u: f64, h: f64| b.coord(along(u), q, f + u * rise / run + h);
            for h in [0.62, 0.95] {
                b.rod(Mat::STEEL, at(0., h), at(shaft - 0.4, h), 0.024, 0xd6d3ce, 0.);
            }
            for u in js::upto(0.05, 5., 1.2) {
                b.box_(Mat::STEEL, along(u), q, f + u * rise / run + 0.52, 0.04, 0.9, 0.04, 0xc9c7c2);
            }
        }
        let sides = match pair_belt(code) {
            Some(belt) => [0., 1., 2.].map(|i| x + low * (i * belt - half)).to_vec(),
            None if four(code) => [-0.5, -0.25, 0., 0.25, 0.5].map(|k| x + k * width).to_vec(),
            None => [-1., 0., 1.].into_iter().filter(|&o| !(tubes && o == low)).map(|o| x + o * width / 2.).collect(),
        };
        for q in sides {
            climb.side(q, if green { Side::Tint(0x168163) } else { Side::Glass(0xa3babc) });
        }
        let moving: Vec<f64> = lanes.iter().filter(|l| !l.2).map(|l| l.0).collect();
        // Before the posts (47981).
        climb.rig(|r| prints(r, &moving, 2.15));
        if !WEB_LOOK || code == 936. {
            // Beside a wall the outer post keeps in front of it.
            let half = width / 2. + if code == 936. { 0.14 } else { 0.05 };
            let right = dir * b.course.layout_sign(d);
            let gate = if code == 905. { Gate::Dark } else if split { Gate::Beside(low) } else { Gate::Railed };
            // At the foot, and at the head where the hall is built.
            let up = |t: f64| along((count - 0.5) * run - t);
            let foot = |t: f64| along(t);
            let mut ends: Vec<(&dyn Fn(f64) -> f64, f64, f64, bool)> = vec![(&foot, f, right, false)];
            if let Some(hall) = beyond(dir).filter(|_| !WEB_LOOK) {
                ends.push((&up, hall.y, -right, true));
            }
            for (along, f, right, down) in ends {
                match pair_belt(code) {
                    Some(belt) => landing(b, along, [x + low * (belt - width / 2.), f, belt + 0.05], right, Gate::Railed, first, down),
                    None if four(code) => {
                        for o in [-1., 1.] {
                            landing(b, along, [x + o * (width / 4. + 0.05), f, width / 4.], right, gate, first, down);
                        }
                    }
                    // Those of Sapyeong are pale and carry the yellow notices: 23480.
                    None => landing(b, along, [x, f, half], right, gate, first && one_end(code).is_none(), down),
                }
                if down && let Some((belts, _)) = shared(code, x, width, low, true).belts {
                    nine_wells::landing(b, along, f, belts, (first && split).then_some(x));
                }
            }
        }
        flank(x, d, dir, width, rise / run);
        let sign = js::min(width, 2.64);
        board(along(-0.9), x, labels.exit, sign, 0.2 * sign);
    };
    let stair = |x: f64, d: f64, dir: f64, width: f64| {
        let on = beyond(dir).map(|hall| &hall.flights[0]);
        let [shaft, ..] = opening(dir);
        let (run, rise) = if on.is_some() { (0.292, 0.157) } else { (0.295, 0.158) };
        let count = on.map_or(30., |flight| flight.count);
        for i in js::range(0., count) {
            let h = (i + 1.) * rise;
            let t = d + i * run * dir;
            tread(Mat::LIGHT, i * run, t, x, h, width, run + 0.003, step(i));
            b.box_(Mat::PAINT, t - 0.113 * dir, x, f + h, width, 0.017, 0.052, if i % 6. == 0. { 0xe0b651 } else { 0x626566 });
        }
        // Steel tube rails on posts, along both sides.
        let at = |u: f64, q: f64, h: f64| b.coord(d + dir * u, q, f + u * rise / run + h);
        for o in [-1., 1.] {
            let q = x + o * (width / 2. - 0.02);
            for h in [0.62, 0.95] {
                b.rod(Mat::STEEL, at(0., q, h), at(shaft - 0.4, q, h), 0.024, 0xd6d3ce, 0.);
            }
            for u in js::upto(0.05, 5., 1.2) {
                b.box_(Mat::STEEL, d + dir * u, q, f + u * rise / run + 0.52, 0.04, 0.9, 0.04, 0xc9c7c2);
            }
        }
        flank(x, d, dir, width, rise / run);
        board(d - dir * 0.45, x, labels.exit, width, 0.2 * width);
    };
    // Island columns whose thickness shows in 30250, 2953, 3853, 737, 30174 and 495.
    let thick = match code as u32 {
        905 | 914 | 920 => 0.7,
        932 | 937 | 938 => 0.8,
        933 => 0.75,
        _ => 0.58,
    };
    // Columns that stand clear of the wall with a passage behind, as distance
    // from the wall and radius: photos 41270, 30239, 736, 26129, 28945 and 6246,
    // and 728, 729, 734 and 40978 for 903, 904, 912 and 915. The radii are read
    // against the height of the screen doors.
    let clear = match code as u32 {
        903 | 904 => Some((2.3, 0.473)),
        912 => Some((2.3, 0.62)),
        915 => Some((2.6, 0.7)),
        909 => Some((2.1, 0.68)),
        916 => Some((1.62, 0.473)),
        917 => Some((2.2, 0.7)),
        927 => Some((2.4, 0.8)),
        929 => Some((2.7, 0.6)),
        930 => Some((2.9, 0.85)),
        _ => None,
    };
    // Side platforms photographed without a column or pier along the wall:
    // 30216, 5867, 30203, 29367, 28553 and 30190; 531, 228 and 7379.
    let open = matches!(code as u32, 908 | 910 | 919 | 921 | 922 | 924 | 926 | 928 | 931);
    let moving = moves(code);
    for (index, apron) in aprons.iter().enumerate() {
        let &Apron { left, right, fence } = apron;
        let width = right - left;
        let centre = (left + right) / 2.;
        let observed = detail(if index == 0 { 1. } else { -1. });
        let round = [909., 912., 915., 917., 927., 934.].contains(&code) || observed.round.or(survey.round).unwrap_or(third);
        // Trains to VHS Medical Center leave Yeomchang under a light box (4666,
        // 32394), those to Gaehwa under transverse pairs (228).
        let vhs = (index == 0) == (b.course.dir > 0.);
        // Nodeul has it on both sides (4660, 32368; 20098).
        let boxed = !WEB_LOOK && (code == 918. || code == 910. && vhs);
        let cross = !boxed && observed.lights.or(survey.lights) == Some(Lights::Cross);
        let enamel = if code == 915. { 0xeae9e5 } else if first { 0xe5ecf7 } else { 0xf5f8fa };
        let post_color = observed.post_color.or(survey.post_color).unwrap_or(if round { enamel } else { finish });
        let post = tint(post_color, shaft);
        let base = observed.base.or(survey.base).unwrap_or(if third { 0x8d8e8c } else { 0x484743 });
        let base_h = observed.base_height.unwrap_or(0.13);
        let paint = observed.ceiling.or(survey.ceiling);
        let ceiling = paint.map_or_else(|| tint(if first { 0x95908b } else { 0xa8a6a2 }, OWN_GLOW), |c| tint(c, 0.6 * OWN_GLOW));
        let island = paired || fence == 0.;
        let s = if island { 1. } else { fence };
        let at = |u: f64| if s > 0. { left + u } else { right - u };
        if island || s == 1. {
            door_bay(left, 1., cross);
        }
        if island || s == -1. {
            door_bay(right, -1., cross);
        }
        let light_x = if island { centre } else { at(width - 1.1) };
        // Diffuse reflected light between the ceiling fixtures. Vary it over
        // the panel bays without adding per-fixture point lights to the scene.
        let hall = halls[index];
        if let Some(hall) = &hall {
            draw_hall(b, hall, mid, roof, ceiling, wall_paint, code == 913., clear.filter(|_| code == 916.).map(|(u, _)| at(width - u)));
            for (from, to) in [(left, hall.left), (hall.right, right)] {
                if to - from > 0.1 {
                    b.sweep(Mat::LIGHT, mid - hall.half, mid + hall.half, &[P3(from, roof, 0.8), P3(to, roof, 1.1)], ceiling, 1., 0.75);
                }
            }
        }
        // Openings over the flights. On a side platform they run up to the wall.
        let [access, span] = access_of(code, apron, paired);
        let flights = span;
        let wide = span / 2. + 0.05;
        let hole = if island || s > 0. { access - wide } else { left };
        let end = if island || s < 0. { access + wide } else { right };
        let cuts = [-1., 1.].map(|e| {
            let (p, q) = (mid + e * (14. + lip), mid + e * (14. + deep));
            if p < q { [p, q] } else { [q, p] }
        });
        let overlaps = |d: f64, x: f64, across: f64, along: f64| {
            x > hole - across && x < end + across && cuts.iter().any(|&[p, q]| d > p - along && d < q + along)
        };
        let cut_at = |d: f64, x: f64, margin: f64| overlaps(d, x, margin, margin);
        // Lengthwise spans clear of the openings for something at x.
        let past = |list: &[[f64; 2]], x: f64| {
            let mut all = list.to_vec();
            if x >= hole && x <= end {
                for [p, q] in cuts {
                    all = all
                        .into_iter()
                        .flat_map(|[u, v]| [[u, js::min(v, p)], [js::max(u, q), v]])
                        .filter(|[u, v]| v - u > 0.02)
                        .collect();
                }
            }
            all
        };
        let in_hall = |d: f64, margin: f64| hall.is_some_and(|h| js::abs(d - mid) < h.half + margin);
        let spans = if let Some(hall) = &hall {
            vec![[a, mid - hall.half], [mid + hall.half, z]]
        } else if code == 932. {
            oval_ceiling(b, mid, left, right, roof, y, ceiling, a, z).to_vec()
        } else if code == 934. {
            cove_ceiling(b, mid, centre, roof, y, a, z).to_vec()
        } else {
            vec![[a, z]]
        };
        let shade = [(left, 0.56), (left + 1., 1.24), (centre, 0.85), (right - 1., 1.24), (right, 0.56)];
        let lum = |x: f64| {
            let i = shade.iter().position(|&(u, _)| u >= x).unwrap_or(1).max(1);
            let ((u, k), (v, l)) = (shade[i - 1], shade[i]);
            k + (l - k) * (x - u) / (v - u)
        };
        let flat = |from: f64, to: f64, l: f64, r: f64| {
            if r - l < 0.02 || to - from < 0.02 {
                return;
            }
            let inner = shade.iter().map(|&(x, _)| x).filter(|&x| x > l + 0.001 && x < r - 0.001);
            let line: Vec<_> = [l].into_iter().chain(inner).chain([r]).map(|x| P3(x, roof, lum(x))).collect();
            let bays = |d: f64, _: f64, _: f64| 0.9 - 0.11 * js::cos((d - mid) * PI / 1.5);
            b.sweep_with(Mat::LIGHT, from, to, &line, ceiling, 1., 0.75, Sweep { lum: Some(&bays), ..Sweep::default() });
        };
        if code == 934. {
            for e in [-1., 1.] {
                let (p, q) = (mid + e * COVE_SPAN[0], mid + e * COVE_SPAN[1]);
                let (u, v) = (js::min(p, q), js::max(p, q));
                flat(u, v, left, centre - COVE_HALF);
                flat(u, v, centre + COVE_HALF, right);
            }
        }
        for &[from, to] in &spans {
            for [u, v] in past(&[[from, to]], access) {
                flat(u, v, left, right);
            }
            for [p, q] in cuts {
                let (u, v) = (js::max(from, p), js::min(to, q));
                flat(u, v, left, js::max(left, hole));
                flat(u, v, js::min(right, end), right);
            }
            for u in js::upto(1.2, width - 0.4, 1.2) {
                for [p, q] in past(&[[from, to]], left + u) {
                    b.sweep(Mat::PAINT, p, q, &[P(left + u, roof - 0.009), P(left + u + 0.016, roof - 0.009)], 0x8f9092, 1., 3.2);
                }
            }
        }
        // The light box runs through under the oval.
        let boxes = past(&if hall.is_some() { spans } else { vec![[a, z]] }, light_x);
        for d in pitches(1.5, 0.) {
            if oval(d, 0.) || in_hall(d, 0.) {
                continue;
            }
            // Clear of the lit wells of Songpa Naru and of the openings over the flights.
            let parts = if code == 934. && cove_at(d - mid) {
                [(left + 0.05, centre - COVE_HALF), (centre + COVE_HALF, right - 0.05)]
            } else if cut_at(d, access, 0.) {
                [(left + 0.05, hole), (end, right - 0.05)]
            } else {
                [(left + 0.05, right - 0.05), (0., 0.)]
            };
            for (l, r) in parts {
                if r - l > 0.1 {
                    b.box_(Mat::PAINT, d, (l + r) / 2., roof - 0.009, r - l, 0.011, 0.014, 0x8f9092);
                }
            }
        }
        let transverse = |d: f64, x: f64| {
            b.box_(Mat::LIGHT, d, x, roof - 0.029, 1.39, 0.048, 0.224, 0x868789);
            for o in [-1., 1.] {
                b.box_(Mat::STRIP, d + o * 0.052, x, roof - 0.064, 1.31, 0.032, 0.042, 0xfffef9);
            }
        };
        if cross && !third {
            // Transverse pairs clear of the columns and smaller door lights.
            let row = if island { [Some(left + 2.24), Some(right - 2.24)] } else { [Some(at(2.44)), None] };
            for d in pitches(3., 1.5) {
                if in_hall(d, 0.7) {
                    continue;
                }
                // Dangsan has a third row between the columns: 10255.
                let inner = Some(centre).filter(|_| island && four(code));
                // The last pair before Dangsan's opening is 1.39 m across but only 0.224 m along.
                let along = if four(code) { 0.12 } else { 0.72 };
                for x in row.into_iter().flatten().chain(inner).filter(|&x| !overlaps(d, x, 0.72, along)) {
                    transverse(d, x);
                }
            }
        } else if first {
            // The light box stops at the flights of Sinbanpo and the aisle beside
            // them has transverse pairs instead: photos 4654 and 30203.
            // So do those of Nodeul (492, 30218) and Heukseok (30216).
            if code == 922. || !WEB_LOOK && (code == 918. || code == 919.) {
                for d in pitches(3., 1.5) {
                    if cuts.iter().any(|&[p, q]| d > p && d < q) && !cut_at(d, at(2.44), 0.72) {
                        transverse(d, at(2.44));
                    }
                }
            }
            let r = 0.52;
            for &[from, to] in &boxes {
                b.sweep(
                    Mat::BASE,
                    from,
                    to,
                    &[P(light_x - r, roof), P(light_x - r, roof - 0.119), P(light_x + r, roof - 0.119), P(light_x + r, roof)],
                    0x73757a,
                    1.,
                    3.2,
                );
            }
            for u in [-1., 0., 1.] {
                let x = light_x + u * r * 0.65;
                for &[from, to] in &boxes {
                    b.sweep(
                        Mat::LIGHT,
                        from,
                        to,
                        &[P(x - r * 0.309, roof - 0.125), P(x + r * 0.309, roof - 0.125)],
                        if u == 0. { 0xdfe3e3 } else { 0xe9ecec },
                        1.,
                        3.2,
                    );
                    b.sweep(Mat::STRIP, from, to, &[P(x - r * 0.295, roof - 0.13), P(x - r * 0.222, roof - 0.13)], 0xfafaff, 1., 3.2);
                }
            }
            // The blades hang lower than the box. They end short of the openings, or they
            // would strike the head of somebody on the flights.
            let ends = cuts.concat();
            let short = |d: f64, by: f64| if ends.iter().any(|e| js::abs(e - d) < 0.01) { d + by } else { d };
            let runs: Vec<_> = boxes.iter().map(|&[p, q]| [short(p, 0.6), short(q, -0.6)]).filter(|[p, q]| q - p > 0.1).collect();
            super::stations::k9_survey::blades(b, code, &runs, light_x, r, roof);
            for d in pitches(1.5, 0.).into_iter().filter(|&d| !in_hall(d, 0.) && !cut_at(d, light_x, 0.)) {
                b.box_(Mat::LIGHT, d, light_x, roof - 0.14, 2. * r, 0.017, 0.017, 0x75797c);
            }
        }
        if code == 938. && !WEB_LOOK {
            let rows = if island { [Some(left + SLOT), Some(right - SLOT)] } else { [Some(at(SLOT)), None] };
            slot_lamps(b, mid, [a, z], roof, rows, island);
        }
        if (code == 926. || code == 927.) && !island {
            for d in pitches(2.4, 1.2).into_iter().filter(|&d| !cut_at(d, at(3.95), 0.75)) {
                tubes(d, at(3.95));
            }
        }
        for d in pitches(4.5, 0.75) {
            if in_hall(d, 0.4) {
                continue;
            }
            let row = if code == 934. {
                [Some(left + 1.72), Some(right - 1.72)]
            } else if island && code == 938. && !WEB_LOOK {
                [Some(left + 3.1), Some(right - 3.1)]
            } else if island {
                [Some(left + 2.1), Some(right - 2.1)]
            } else if first {
                [Some(at(1.8)), Some(at(3.03))]
            } else {
                [Some(at(3.42)), None]
            };
            for x in row.into_iter().flatten().filter(|&x| !cut_at(d, x, 0.32)) {
                if !WEB_LOOK {
                    louvre(b, Mat::LIGHT, [d, x], roof, [0xaaa8a2, 0x9e9c96, 0x3a3a38]);
                    continue;
                }
                for i in (0..4).map(f64::from) {
                    let w = 0.584 - i * 0.118;
                    b.box_(Mat::LIGHT, d, x, roof - 0.023 - i * 0.014, w, 0.033, w, if i % 2. == 0. { 0xcbc8bf } else { 0x2e2e2d });
                }
            }
        }
        for dir in [-1., 1.] {
            let approach = mid + dir * 12.89;
            // The platform of trains towards greater distances is left of theirs.
            if moving || one_end(code).is_some_and(|way| dir == -s * way) {
                // Away from the wall. On an island both sides are alike.
                let low = if WEB_LOOK || island { -1. } else { -s };
                escalator(access, mid + dir * 14., dir, span, low);
            } else {
                stair(access, mid + dir * 14., dir, span);
            }
            if code == 934. {
                stair_piers(b, mid + dir * 14., dir, access, span, f, roof, wall_paint);
            }
            let yellow = code == 930. || code == 935. || code == 937.;
            // Its tiles are no yellower than the others: photos 495, 32303 and 52315.
            let deep_yellow = yellow && WEB_LOOK;
            let dest = if guided { 2.12 } else { 1.78 };
            // The strip crosses the whole floor at 919 and 932: photos 497 and 30187.
            let ends = if code == 919. || code == 932. {
                if island { [left + 1., right - 1.] } else { [at(1.), at(width - 0.25)] }
            } else if island {
                [left + dest, right - dest]
            } else if pair_belt(code).is_some() {
                [at(dest), at(width - 0.3)]
            } else {
                [at(dest), access]
            };
            b.sweep(
                Mat::OCHRE_BUMPS,
                approach - 0.15,
                approach + 0.15,
                &[P(ends[0], f + PAD), P(ends[1], f + PAD)],
                tint(if deep_yellow { 0xf3bd49 } else { 0xfff7ea }, 1.1),
                0.30,
                3.2,
            );
            // The path runs on to the tactile strip of the nearest doorway:
            // photos 39227, 39795, 39136, 30179 and 495.
            let paths = if island {
                vec![(left, 1., js::min(ends[0], ends[1])), (right, -1., js::max(ends[0], ends[1]))]
            } else {
                vec![(if s > 0. { left } else { right }, s, ends[0])]
            };
            for (edge, o, x) in paths {
                let doors = cars.iter().flat_map(|car| train.doors.iter().map(move |off| car - off));
                let near = doors.reduce(|p, q| if js::abs(q - approach) < js::abs(p - approach) { q } else { p }).unwrap();
                // It need not meet the strip at its middle (#39795, #39136).
                let door = if js::abs(near - approach) < 0.75 { approach } else { near };
                let (from, to) = (edge + o * 0.88, x + o * 0.15);
                let tone = tint(if deep_yellow { 0xf3bd49 } else { 0xfff7ea }, 1.1);
                let p = |d: f64, x: f64| b.coord(d, x, f + RIB);
                b.floor_quad(Mat::OCHRE_RIBS, [p(door - 0.15, from), p(door + 0.15, from), p(door + 0.15, to), p(door - 0.15, to)], tone, 0.3);
                if js::abs(door - approach) > 0.32 && !guided {
                    let (p, q) = (js::min(door, approach) + 0.15, js::max(door, approach) - 0.15);
                    b.sweep(Mat::OCHRE_RIBS, p, q, &[P(x - 0.15, f + RIB), P(x + 0.15, f + RIB)], tone, 0.3, 3.2);
                }
            }
            if code == 929. {
                // The path loops back from the landing to the aisle: photo 27580.
                let turn = approach - dir * 2.7;
                let warm = tint(0xfff7ea, 1.1);
                for x in ends {
                    let path = [P(x - 0.15, f + RIB), P(x + 0.15, f + RIB)];
                    b.sweep(Mat::OCHRE_RIBS, js::min(turn, approach), js::max(turn, approach), &path, warm, 0.3, 3.2);
                }
                let path = [P(js::min(ends[0], ends[1]) - 0.15, f + PAD), P(js::max(ends[0], ends[1]) + 0.15, f + PAD)];
                b.sweep(Mat::OCHRE_BUMPS, turn - 0.15, turn + 0.15, &path, warm, 0.3, 3.2);
            }
            // Yellow way-out band up the wall before the escalators: photos 18802, 28553, 27580.
            if (code == 926. || code == 928. || code == 929.) && !island {
                b.box_(
                    Mat::PAINT,
                    mid + dir * 10.9,
                    at(width - 0.02),
                    (f + roof) / 2. + 0.06,
                    0.03,
                    roof - f - 0.13,
                    0.62,
                    tint(0xe8b11c, 1.25),
                );
            }
            if yellow {
                let x = if island { centre + 1.67 } else { access };
                let start = mid + dir * 6.5;
                let path = [P(x - 0.15, f + RIB), P(x + 0.15, f + RIB)];
                b.sweep(Mat::OCHRE_RIBS, js::min(start, approach), js::max(start, approach), &path, if WEB_LOOK { 0xf3bd49 } else { 0xfff7ea }, 0.3, 3.2);
            }
        }
        // Sports Complex has one broad dark band along the foot of the wall.
        if code == 930. && !island {
            let (u, v) = (at(width - 1.7), at(width - 1.2));
            b.sweep(Mat::GRANITE, a, z, &[P(js::min(u, v), f + BAR), P(js::max(u, v), f + BAR)], 0x44464b, 1., 3.2);
        }
        for d in pitches(6., 0.) {
            let t = js::round(js::abs(d - mid));
            let span = if island { width - 2.1 } else { width - 1.28 };
            // The first two stations and the last eight of the later phases have
            // plain floors: photos 18802, 27922, 493, 6738, 494, 498, 495 and 3344.
            if code == 927. && !WEB_LOOK {
                // Brown bands half a slab wide: 34752, 36497 and 29361. Their
                // spacing is taken from the other stations.
                let (p, q) = (at(1.04), at(1.04 + span));
                let band = [P(js::min(p, q), f + BAR), P(js::max(p, q), f + BAR)];
                b.sweep(GRAIN_PAVING, d - 0.15, d + 0.15, &band, 0x9c8f85, GRAIN_PITCH, 3.2);
            }
            if code != 926. && code != 927. && !third {
                let x = if island { centre } else { at(1.04 + span / 2.) };
                let broad = match code as u32 {
                    _ if WEB_LOOK => None,
                    // Half a slab beside the columns, and wider still at Dongjak:
                    // photos 26005 and 26553. Samseong Jungang: 28553.
                    905 => Some(0.3),
                    920 => Some(0.45),
                    928 => Some(0.2),
                    _ => None,
                };
                b.box_(Mat::GRANITE, d, x, f + BAR - 0.0035, span, 0.007, broad.unwrap_or(if first { 0.16 } else { 0.087 }), 0x333338);
            }
            // The columns of Sports Complex end with its wide middle: photos 6223 and 6238.
            // The floor before the flights of Songpa Naru is clear: photos 494 and 32310.
            if t >= 13. && t <= 21. || code == 934. && (t == 6. || t == 12.) || open || (code == 930. || code == 915.) && t > 42. {
                continue;
            }
            // The side platforms have service piers against the tiled wall,
            // leaving the path beside the doors clear. Islands have a central row.
            if island && four(code) {
                for out in [-1., 1.] {
                    let x = centre + out * nine_columns::off(flights);
                    let column = nine_columns::Column { d, x, out, floor: f, height: over(d, x) - f, paint: post, name: labels.name_for(out > 0.) };
                    column.draw(b);
                    stands.posts.push([d, x, nine_columns::HALF_WIDTH + 0.012]);
                    if t == 12. {
                        column.to_line_two(b, (d - mid).signum());
                    }
                }
            } else if island || t % 12. == 0. {
                let x = if island { centre } else { at(width - clear.map_or(0.54, |(u, _)| u)) };
                let h = over(d, x) - f;
                let r = clear.map_or(if island { thick } else { 0.473 }, |(_, r)| r);
                // The last two stations have a core of this shape without a lift among their columns (3344,
                // 30174, 495). Its place and length are estimates.
                let core = !WEB_LOOK && (code == 937. || code == 938.);
                if (code == 933. || core) && t == 30. && (d - mid) * b.course.dir > 0. {
                    lift_block(b, d, x, f, h, r, post, base, !core, &|right| labels.name_for(right));
                    continue;
                }
                if island {
                    stands.posts.push([d, x, if round { r + 0.012 } else { 0.58 }]);
                }
                if round {
                    b.pole(Mat::PAINT, d, x, f + h / 2., r, h, post);
                    for dy in [0.14, 0.91, 1.68, 2.45, 3.22] {
                        b.pole(Mat::STEEL, d, x, f + dy, r + 0.005, 0.014, 0x757677);
                    }
                } else if code == 911. {
                    // Sinmokdong: the piers stand out from the wall and end in a half
                    // round, with the level joints of the wall. Photo 733.
                    let (back, nose) = (at(width - 0.25), at(width - 0.5));
                    b.box_(Mat::PAINT, d, back, f + h / 2., 0.5, h, 1., post);
                    b.pole(Mat::PAINT, d, nose, f + h / 2., 0.5, h, post);
                    for dy in [0.82, 1.62, 2.42] {
                        b.box_(Mat::BASE, d, back, f + dy, 0.5, 0.016, 1.01, 0x737477);
                        b.pole(Mat::BASE, d, nose, f + dy, 0.505, 0.016, 0x737477);
                    }
                    b.box_(Mat::BASE, d, back, f + base_h / 2., 0.5, base_h, 1.04, base);
                    b.pole(Mat::BASE, d, nose, f + base_h / 2., 0.52, base_h, base);
                } else {
                    b.box_(Mat::PAINT, d, x, f + h / 2., 0.92, h, 1.12, post);
                    for dy in [0.82, 1.62, 2.42] {
                        b.box_(Mat::BASE, d, x, f + dy, 0.936, 0.016, 1.14, 0x737477);
                    }
                }
                if round {
                    let finish = if code == 913. { Mat::STEEL } else { Mat::BASE };
                    b.pole(finish, d, x, f + base_h / 2., r + 0.012, base_h, base);
                } else if code != 911. {
                    b.box_(Mat::BASE, d, x, f + base_h / 2., 0.974, base_h, 1.16, base);
                }
                if code == 913. {
                    b.pole(Mat::STEEL, d, x, f + 2.837, r + 0.012, 0.094, 0xbab9b5);
                }
                b.face(Mat::SHADOW, d, x, f + 0.027, 2., 2., 0., WHITE, -HALF);
                if code == 913. && !in_hall(d, 0.) {
                    let beam = observed.beam.or(survey.beam).map_or(wall_paint, |c| tint(c, lift));
                    b.box_(Mat::PAINT, d, centre, roof - 0.18, width - 0.68, 0.36, 1.28, beam);
                    for o in [-1., 1.] {
                        b.box_(Mat::STRIP, d + o * 0.645, centre, roof - 0.18, width - 0.72, 0.072, 0.014, 0xfefdf1);
                    }
                    b.box_(Mat::STEEL, d, centre, roof - 0.365, width - 0.68, 0.016, 1.29, 0x818181);
                }
                if code == 932. && t % 12. == 0. {
                    b.pole(Mat::GRANITE, d, x, f + 0.064, r + 0.4, 0.128, base);
                    b.pole(Mat::PAINT, d, x, f + 0.143, r + 0.44, 0.03, 0x9d9c97);
                }
                // Dark stone set flush in the floor around the columns: photos 498, 495,
                // 6738 and 30181.
                if code == 935. {
                    b.box_(Mat::PAINT, d, x, f + STONE - 0.006, 1.75, 0.012, 1.95, 0x5c5d5b);
                }
                if code == 933. || code == 934. || code == 937. {
                    b.pole(Mat::PAINT, d, x, f + STONE - 0.006, r + 0.44, 0.012, 0x5c5d5b);
                }
                if code == 905. && t % 24. == 0. {
                    b.pole(Mat::RED, d + 0.63, x, f + 0.288, 0.115, 0.5, 0xc22326);
                    b.pole(Mat::STEEL, d + 0.63, x, f + 0.58, 0.035, 0.09, 0x59595c);
                    b.box_(Mat::RUBBER, d + 0.63, x, f + 0.643, 0.19, 0.047, 0.043, 0x2a2a2c);
                }
                // The gold at Noryangjin is the head of a sheet, not a band: 736 and 2957.
                let sheet = code == 917. && !WEB_LOOK;
                if let Some(band) = observed.band.or(survey.band).filter(|_| !sheet) {
                    if round {
                        b.pole(Mat::PAINT, d, x, f + 2.07, r + 0.007, 0.21, band);
                    } else {
                        b.box_(Mat::PAINT, d, x, f + 2.07, 0.932, 0.21, 1.13, band);
                    }
                }
                // Along the island the columns point to the express and all-stop sides.
                let graded = labels.nine_grades.filter(|_| island && round);
                if let Some([to_left, to_right]) = graded {
                    for e in [-1., 1.] {
                        let right = (if index == 0 { 1. } else { -1. }) * e * b.course.layout_sign(d) > 0.;
                        let label = if right { to_right } else { to_left };
                        let yaw = if e > 0. { 0. } else { PI };
                        if first {
                            b.wrap(label, d, x, f + 1.96, r + 0.012, (r + 0.012) * WRAP_ANGLE / 8.5, yaw, WHITE);
                        } else {
                            b.wrap(label, d, x, f + 1.55, r + 0.01, (r + 0.01) * WRAP_ANGLE / 2., yaw, WHITE);
                        }
                    }
                }
                for o in [-1., 1.].into_iter().filter(|o| island || *o == -s) {
                    if code == 927. && !WEB_LOOK && t % 24. == 0. {
                        transfer_sheet(b, [d, x, f], r, o * HALF);
                        continue;
                    }
                    if sheet {
                        // The first platform is the one of the train that is driven.
                        route_sheet(b, (index == 0) == (b.course.dir > 0.), [d, x, f], r, o * HALF);
                        continue;
                    }
                    if code == 913. {
                        b.box_(Mat::BASE, d, x + o * (r + 0.008), f + 1.54, 0.017, 0.51, 1.023, 0x504d47);
                        b.face(labels.name_for(o > 0.), d, x + o * (r + 0.021), f + 1.54, 1., 0.5, o * HALF, WHITE, 0.);
                        continue;
                    }
                    if round {
                        // Name plates follow the curve: ceramic flush with the panels in
                        // the first phase, dark glass in a thin frame later.
                        let tall = (r + 0.012) * WRAP_ANGLE / 2.;
                        let (frame, edge) = if first { (Mat::BASE, 0x5a5650) } else { (Mat::STEEL, 0x6e7174) };
                        let lift = if graded.is_some() && !first { 0.01 } else { 0. };
                        b.wrap(frame, d, x, f + 1.55, r + 0.007 + lift, tall + 0.035, o * HALF, edge);
                        b.wrap(labels.name_for(o > 0.), d, x, f + 1.55, r + 0.012 + lift, tall, o * HALF, WHITE);
                        continue;
                    }
                    b.box_(Mat::STEEL, d, x + o * 0.504, f + 1.54, 0.052, 0.7, 0.54, 0x797b7e);
                    b.face(labels.pole, d, x + o * 0.534, f + 1.54, 0.5, 0.667, o * HALF, WHITE, 0.);
                }
            }
            if t == 6. || t == 42. {
                if island && (code == 905. || code == 913. || code == 914. || code == 920.) {
                    let (spacing, base): (&[f64], u32) = match code as u32 {
                        905 => (&[0.], 0xa4978d),
                        914 => (&[-0.33, 0.33], 0x8f8d8a),
                        _ => (&[-0.53, 0.53], 0x544b47),
                    };
                    for &offset in spacing {
                        let x = centre + offset;
                        for o in [-1., 1.] {
                            let q = d - (d - mid).signum() * 3. + o * 0.882;
                            stands.seats.push([q, x]);
                            b.box_(Mat::BASE, q, x, f + 0.21, 0.522, 0.42, 1.74, base);
                            let seat = observed.bench.unwrap_or(0xd4a25a);
                            if code == 913. {
                                for i in (-2..=2).map(f64::from) {
                                    b.box_(Mat::PAINT, q, x + i * 0.107, f + 0.447, 0.101, 0.054, 1.744, tint(seat, 1.1));
                                }
                                for k in [-1., 1.] {
                                    b.box_(Mat::STEEL, q + 0.861 * k, x, f + 0.217, 0.538, 0.433, 0.02, 0x524c48);
                                }
                            } else {
                                b.box_(Mat::PAINT, q, x, f + 0.447, 0.533, 0.054, 1.744, seat);
                            }
                            for h in [0.19, 0.24, 0.29] {
                                for side in [-1., 1.] {
                                    b.box_(Mat::RUBBER, q, x + 0.262 * side, f + h, 0.006, 0.011, 1.67, 0x3e3937);
                                }
                            }
                            // Letters on both flanks: photo 35212.
                            if code == 914. && !WEB_LOOK {
                                hi_seoul(b, q, x, f + 0.23, 0.267);
                            }
                        }
                    }
                } else if island {
                    seat(d + 3., centre);
                    stands.seats.push([d + 3., centre]);
                } else if code == 929. {
                    // Two benches end to end: photos 739 and 35197.
                    for o in [-0.95, 0.95] {
                        seat(d + o, at(width - 0.49));
                    }
                } else if [919., 922., 924., 927.].contains(&code) {
                    // Pairs of benches: photos 35209, 35204, 35202 and 34752. One of
                    // the two at Sapyeong has a paler board.
                    for o in if code == 927. { [-0.95, 0.95] } else { [-1.25, 1.25] } {
                        seat_of(d + o, at(width - 0.49), if code == 924. && o > 0. { 0xc99a62 } else { timber });
                    }
                } else if code == 906. && !WEB_LOOK {
                    // One bench of grey sheet, ribbed along the seat: photo 232.
                    let x = at(width - 0.36);
                    b.box_(Mat::PAINT, d, x, f + 0.225, 0.56, 0.45, 1.72, 0x8f9193);
                    for i in (-4..=4).map(f64::from) {
                        b.box_(Mat::PAINT, d, x + i * 0.058, f + 0.456, 0.036, 0.014, 1.7, 0xa3a5a6);
                    }
                    hi_seoul(b, d, x, f + 0.24, 0.284);
                } else if code == 910. || code == 911. {
                    let x = at(width - 0.36);
                    if WEB_LOOK {
                        b.box_(Mat::STEEL, d, x, f + 0.22, 0.58, 0.44, 3.45, 0x97989a);
                        b.box_(Mat::BASE, d, x, f + 0.452, 0.59, 0.032, 3.47, 0xb6b5b3);
                    } else {
                        // Two of grey sheet end to end, ribbed along the seat: photo 228.
                        for o in [-0.88, 0.88] {
                            b.box_(Mat::PAINT, d + o, x, f + 0.225, 0.56, 0.45, 1.72, 0xa9abac);
                            for i in (-4..=4).map(f64::from) {
                                b.box_(Mat::PAINT, d + o, x + i * 0.058, f + 0.456, 0.036, 0.014, 1.7, 0xb9bbbb);
                            }
                            hi_seoul(b, d + o, x, f + 0.24, 0.284);
                        }
                    }
                } else if code == 903. && t == 42. {
                    stone_seat(d, at(width - 0.49));
                } else {
                    seat(d, at(width - 0.49));
                    if code == 904. {
                        // Fire extinguisher at the end of the bench: photo 35225.
                        b.pole(Mat::PAINT, d + 1.12, at(width - 0.2), f + 0.27, 0.08, 0.46, 0xb3261f);
                        b.pole(Mat::RUBBER, d + 1.12, at(width - 0.2), f + 0.54, 0.03, 0.1, 0x1d1f21);
                    }
                    // One long row of seats along the wall: photo 28891.
                    if code == 915. {
                        for o in [-2., 2.] {
                            seat(d + o, at(width - 0.49));
                        }
                    }
                }
            }
        }
        // Machines and the safety zone fill a bay without a map or a name board.
        let bay = b.course.dir;
        if island {
            machines(b, &st.stop.code, mid - bay * 27., centre - 0.42, 1., f);
        } else {
            let (d, wall) = (mid - bay * row_at(&st.stop.code), at(width - 0.03));
            machines(b, &st.stop.code, d, wall, -s, f);
            // 39212.
            let zone = !WEB_LOOK && code == 928.;
            if zone || [926., 927., 930.].contains(&code) {
                safety_zone(b, code, d, wall, -s, f);
            }
        }
        let local = if index == 0 { left } else { right };
        let express = if index == 0 { right } else { left };
        let local_sign = if index == 0 { labels.nine_local_platform } else { labels.nine_far_local_platform };
        let express_sign = if index == 0 { labels.nine_express_platform } else { labels.nine_far_express_platform };
        for d in pitches(24., 3.) {
            if paired {
                let inward = if index == 0 { 1. } else { -1. };
                board(d, local + inward * 1.84, local_sign.unwrap_or(labels.platform), 2.48, 0.444);
                board(d, express - inward * 1.84, express_sign.unwrap_or(labels.platform), 2.48, 0.444);
                board(d, centre, labels.exit, 2.12, 0.42);
            } else {
                let reverse = if index == 1 { labels.far_platform } else { Some(labels.platform) };
                if let Some(reverse) = reverse {
                    board(d, at(1.77), reverse, 2.36, 0.43);
                }
                board(d, at(4.09), labels.exit, 2.12, 0.43);
                // Both faces of the island at 925 and 938 serve trains to Gaehwa.
                let other = if aprons.len() > 1 { reverse } else { labels.far_platform };
                if let Some(far) = other.filter(|_| island) {
                    board(d, right - 1.77, far, 2.36, 0.43);
                }
            }
        }
        for d in pitches(30., -7.5) {
            let x = if paired && st.siding.as_deref() == Some("inner") { right - 1.92 } else { at(1.92) };
            if index == 0 {
                board(d, x, labels.led, 2.36, 0.665);
            }
        }
        // Clear of the boards and lamps, looking to the middle: photos 7 and 731.
        for d in pitches(30., 12.).into_iter().filter(|_| !WEB_LOOK) {
            let rows = [(at(1.1), -s), (right - 1.1, 1.)];
            for (x, side) in rows.into_iter().take(if island { 2 } else { 1 }).filter(|&(x, _)| !cut_at(d, x, 0.5)) {
                bracket_camera(b, [d, x], over(d, x), if d > mid { -1. } else { 1. }, side);
            }
        }
        chains(b, st, apron, f);
    }
    // The flights of the hall from 14 m on, and the same at the other end.
    let run = above.and_then(|hall| hall.flights.first()).map_or(10.2, |flight| flight.count * 0.292);
    stands.stairs = vec![[mid - 14. - run, mid - 14.], [mid + 14., mid + 14. + run]];
    stands
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::concourse::RISER;

    #[test]
    fn dangsan_descents_clear_both_ceiling_edges() {
        // The platform is 1.12 m and the slab 6.04 m above the rail.
        let middle = 120.;
        let height = 6.04 - 1.12;
        let stairs = flight(middle + 14., -5.97, 3.28, height);
        let mut hall = Hall::default();
        hall.flights.push(stairs);
        hall.well = [
            stairs.d + (height - 2.9) * ESCALATOR_RUN / RISER,
            stairs.d + (stairs.count - 0.5) * ESCALATOR_RUN,
        ];
        // Allow for a descending foot as high as the rail, the radius and sole
        // of a walker, and one advance before updating the foot height.
        let raised = |edge: f64| 0.975 + (edge + ESCALATOR_RUN / 2. + 0.22 + 0.28 + 0.18) * RISER / ESCALATOR_RUN;
        let lid = height - 0.03;
        assert!(lid - raised(hall.well[0] - stairs.d) < 1.8);
        let landing = hall.well[1];
        let hall = both_ends(hall, 913., middle);
        let [back, edge] = hall.rear.unwrap();
        for inner in [hall.well[0] - middle, middle - edge] {
            assert!(lid - raised(inner - 14.) > 2.);
        }
        assert!(3.25 - raised(ceiling_lip(913.)) > 1.8);
        assert_eq!(hall.well[1], landing);
        assert_eq!(back, 2. * middle - landing);
        assert_eq!(hall.feet().count(), 2);
        assert_eq!(share(&hall, &stairs, "913", 1.).belts, Some(([-5.97, 3.28], 4.)));
    }

    #[test]
    fn ordinary_nine_openings_keep_their_edges() {
        let mut hall = Hall::default();
        hall.well = [117.75, 124.];
        for code in [912., 914., 923., 926.] {
            let both = both_ends(hall.clone(), code, 100.);
            assert_eq!(both.well, hall.well);
            assert_eq!(both.rear, Some([76., 82.25]));
            assert_eq!(ceiling_lip(code), 1.5);
        }
    }
}
