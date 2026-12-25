//! What sets the ticket halls of Incheon Line 2 between Geomdan Oryu and
//! Asiad Stadium apart: machines, sand boxes, bins, benches and coloured walls.
//! The walls of k1n_survey.rs say where there is room. Colours and kinds of
//! things are read off the photographs named at each piece. Where a piece
//! stands and how large it is are estimates. The words are our own.
use super::hall_fittings::print;
use super::hall_garden::planting;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, rect, write};
use crate::scene::geometry::*;

pub(super) fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("Kb")
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || !matches!(id, "I201" | "I202" | "I203" | "I204" | "I205" | "I206" | "I208" | "I209") {
        return;
    }
    let mut room = Room::new(b, upper);
    if upper.hall.windows.is_some() {
        // The windows inside the gates reach just past them.
        for face in [Left, Right] {
            room.reserve(face, [-9., 1.1]);
        }
    } else {
        // The office of concourse.rs stands beside the gates, and the stairs
        // come up along both walls.
        room.reserve(Right, [-2., 2.3]);
        let landing = upper.hall.moving.map_or(upper.hall.well[1], |m| m[1]) + 0.3 - room.gate;
        for face in [Left, Right] {
            room.reserve(face, [-99., landing]);
        }
    }
    match id {
        "I201" => oryu(&mut room, upper),
        "I202" => wanggil(&mut room, upper),
        "I203" => sageori(&mut room),
        "I204" => majeon(&mut room, upper),
        "I205" => wanjeong(&mut room),
        "I206" => dokjeong(&mut room, upper),
        "I208" => geombawi(&mut room, upper),
        _ => asiad(&mut room),
    }
}

/// Geomdan Oryu.
fn oryu(room: &mut Room, upper: &Upper) {
    // Green panels round the staff rooms (27336, 33076, 35519).
    panels(room, 0x7cba2f);
    // 40739.
    if let Some(s) = back(room, upper, 0., 0.84) {
        fare_machine(&s, 0.);
    }
    // 40737.
    if let Some(s) = room.slot(Right, 1.8, 1.2) {
        s.doorway(0xdd7430, "화장실");
    }
    // 54076.
    touch_plan(room, &[(Right, 3.2), (End, 0.)]);
    // 35520, 40736, 40737; 35520.
    if let Some(s) = room.slot(End, -1.4, 1.5) {
        lit_map(&s);
    }
    bench(room, &[(End, 1.1)]);
}
/// Wanggil.
fn wanggil(room: &mut Room, upper: &Upper) {
    // The same panels in a pale green (25039, 33073, 35518).
    panels(room, 0xc9dc9a);
    // 33074, 40731.
    if let Some(s) = back(room, upper, 0., 0.84) {
        fare_machine(&s, 0.);
    }
    // 30723, 40729.
    touch_plan(room, &[(Right, 1.6), (End, 0.)]);
    // 25039, 30723; 25039, 33073.
    if let Some(s) = room.slot(End, -1.4, 1.5) {
        lit_map(&s);
    }
    bench(room, &[(End, 1.1)]);
}
/// Geomdan Sageori.
fn sageori(room: &mut Room) {
    // White boards are let into this wall, incheon_halls.rs.
    room.reserve(Left, [1.8, 7.2]);
    // 40722; 40719.
    fare_machines(room);
    sand_box(room, &[(Left, -8.3)]);
    bin(room, &[(Left, -6.8)]);
    // 40720; 33071.
    touch_plan(room, &[(Right, 2.3)]);
    screen(room, &[(Right, 4.7)]);
    // Shrubs behind two steps of granite (40724).
    if let Some(s) = room.slot(End, -1.1, 1.7) {
        shrubs(&s, 40724.);
    }
    // 30721, 35517.
    bench(room, &[(Left, 13.5), (End, 1.1)]);
}
/// Majeon.
fn majeon(room: &mut Room, upper: &Upper) {
    // An orange sheet on a column by the gates (33067).
    column_sheets(room, upper);
    // 40713.
    if let Some(s) = room.slot(Left, -1.65, 0.84) {
        fare_machine(&s, 0.);
    }
    // 40712; 25040, 33067.
    touch_plan(room, &[(Left, 1.6)]);
    bin(room, &[(Right, -7.5)]);
    // Telephones (40711) and the way to the toilets (40710).
    if let Some(s) = room.slot(Right, 2.3, 0.9) {
        s.phone(-0.22, 0xb9bfc2);
        s.phone(0.22, 0xb9bfc2);
    }
    if let Some(s) = room.slot(Left, 13., 1.2) {
        s.doorway(0x9a9fa1, "화장실");
    }
    // 33067.
    if let Some(s) = room.slot(End, -1.1, 1.7) {
        shrubs(&s, 33067.);
    }
    // 35515.
    bench(room, &[(End, 1.1)]);
}
/// Wanjeong.
fn wanjeong(room: &mut Room) {
    // 40703.
    fare_machines(room);
    // 19281, 40702.
    touch_plan(room, &[(Left, 1.6)]);
    // 40700; 30716, 30717, 40701.
    sand_box(room, &[(Left, -8.3)]);
    bin(room, &[(Left, -6.8)]);
    // 33065; 40701.
    screen(room, &[(Right, 2.3)]);
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xdd7430, "화장실");
    }
    // 35514.
    bench(room, &[(End, 0.)]);
}
/// Dokjeong.
fn dokjeong(room: &mut Room, upper: &Upper) {
    // 30713, 35510, 46138.
    column_sheets(room, upper);
    // 30712, 40694, 46134.
    fare_machines(room);
    // 19321, 30712.
    touch_plan(room, &[(Left, 1.6)]);
    // 40692, 46132; 30713, 40693, 46132, 46139.
    sand_box(room, &[(Left, -8.3)]);
    bin(room, &[(Left, -6.8)]);
    // 33062, 46139, 46140, 46141; 40693.
    screen(room, &[(Right, 2.3)]);
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0x9a9fa1, "화장실");
    }
    // 46132; 35511.
    if let Some(s) = room.slot(End, -1.3, 1.04) {
        drinks(&s, 0., 0xd9e2b4);
    }
    bench(room, &[(End, 0.6)]);
}
/// Geombawi.
fn geombawi(room: &mut Room, upper: &Upper) {
    // One on either side (19331, 40688, 46148).
    for near in [-2.2, 2.2] {
        if let Some(s) = back(room, upper, near, 0.84) {
            fare_machine(&s, 0.);
        }
    }
    // 19331, 40687.
    touch_plan(room, &[(Right, 1.6), (End, 0.)]);
    // 46145, 46149; 40685; 35508.
    if let Some(s) = room.slot(End, -1.7, 1.04) {
        drinks(&s, 0., 0xe6e0b0);
    }
    bin(room, &[(Right, 3.2)]);
    bench(room, &[(End, 1.1)]);
}
/// Asiad Stadium.
fn asiad(room: &mut Room) {
    dark_ceiling(room);
    // 33055, 40679.
    fare_machines(room);
    // 40678.
    touch_plan(room, &[(Left, 1.6)]);
    // 40676; 40677.
    sand_box(room, &[(Left, -8.3)]);
    bin(room, &[(Left, -6.8)]);
    if let Some(s) = room.slot(Right, 3.5, 1.2) {
        s.doorway(0xdd7430, "화장실");
    }
    // A white machine to the right of a blue cabinet (40682).
    if let Some(s) = room.slot(End, 0., 2.) {
        drinks(&s, 0.5, 0xeef0ee);
        s.block(Mat::PAINT, [-0.5, 0.94, 0.], [0.9, 1.88, 0.7], 0x1f5fae);
    }
    // 40681.
    bench(room, &[(Left, 13.5)]);
}

/// Thin colour on the walls of halls below the ground.
pub fn walls(b: &Batch, id: &str, hall: &Hall, top: f64, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) || !matches!(id, "I203" | "I209") {
        return;
    }
    let &Hall { y, left, right, .. } = hall;
    for (list, (x, s)) in runs.iter().zip([(left, 1.), (right, -1.)]) {
        let u = x + s * 0.006;
        let lay = |from: f64, to: f64, low: f64, high: f64, color: u32| {
            b.sweep(Mat::PAINT, from, to, &[P(u, low), P(u, high)], color, 1., 3.2);
        };
        for &[a, z] in list {
            if id == "I203" {
                // Upright strips in sky blue and cream (33071, 40718, 40719, 40722).
                for d in js::upto(a + 1.2, z - 2.2, 4.8) {
                    for (at, wide, color) in
                        [(0., 0.5, 0xa9c8da), (0.5, 0.14, 0xe9dfc8), (0.9, 0.42, 0xa9c8da), (1.32, 0.18, 0xe9dfc8), (1.5, 0.28, 0xa9c8da)]
                    {
                        lay(d + at, d + at + wide, y + 0.13, top, color);
                    }
                }
            } else {
                // Short level strips in orange, sand and grey (40681).
                for (i, d) in js::upto(a + 0.6, z - 1.5, 1.35).enumerate() {
                    let h = y + [2.42, 1.55, 2.1, 1.3, 2.5, 1.8][i % 6];
                    let color = [0xd9653a, 0xe3a765, 0xc9c5ba, 0xe3a765][i % 4];
                    lay(d, d + [1.1, 0.8, 0.6][i % 3], h, h + 0.13, color);
                }
            }
        }
    }
}

/// Coloured panels with a few white ones on the right wall outside the gates.
fn panels(room: &Room, color: u32) {
    const WIDE: f64 = 0.9;
    let &Room { b, y, top, z, gate, right, .. } = room;
    let x = right - 0.008;
    let rows = [y + 0.13, y + 0.95, y + 1.75, y + 2.45, top];
    for (i, d) in js::upto(gate + 1.2, z - WIDE, WIDE).enumerate() {
        for (j, h) in rows.windows(2).enumerate() {
            if (i * 3 + j) % 5 != 4 {
                b.sweep(Mat::PAINT, d + 0.008, d + WIDE - 0.008, &[P(x, h[0] + 0.008), P(x, h[1] - 0.008)], color, 1., 3.2);
            }
        }
    }
}
/// A mirror over the way to the gates with crooked yellow lines of light
/// (33055, 35507). How far it reaches is an estimate.
fn dark_ceiling(room: &Room) {
    let &Room { b, top, gate, left, right, .. } = room;
    let (u, v) = (gate - 7., gate + 5.);
    let (l, r) = (left + 0.4, left + (right - left) * 0.42);
    b.sweep(Mat::CHROME, u, v, &[P(l, top - 0.006), P(r, top - 0.006)], 0x7c8486, 1., 3.2);
    for (from, to) in [(0.25, 0.6), (0.7, 0.4)] {
        const N: usize = 4;
        let at = |i: usize| {
            let k = i as f64 / N as f64;
            let across = from + (to - from) * k + if i % 2 == 0 { 0.08 } else { -0.08 };
            b.coord(u + 0.4 + (v - u - 0.8) * k, l + (r - l) * across, top - 0.12)
        };
        for i in 0..N {
            b.rod(Mat::LIGHT, at(i), at(i + 1), 0.035, 0xdcf03c, 0.);
        }
    }
}
/// Orange sheets with the way to the trains round the columns inside the gates.
pub(super) fn column_sheets(room: &Room, upper: &Upper) {
    let key = print(room.b, "Incheon 2 column sheet", 512., 320., 1., |p| {
        rect(p, "#d9652a", 0., 0., 512., 320.);
        write(p, "타는 곳", 256., 120., 104., 420., "#fff", 700);
        write(p, "Tracks", 256., 232., 56., 300., "#fff", 500);
    });
    for &[d, x, r, _] in upper.posts.iter().filter(|p| p[0] < room.gate && p[2] > 0.) {
        for yaw in [0., PI] {
            room.b.wrap(key, d, x, room.y + 1.6, r + 0.012, r * WRAP_ANGLE * 320. / 512., yaw, WHITE);
        }
    }
}

/// A place on the wall between the stairs, `near` counts from its middle. Only
/// for halls whose stairs end at doors.
pub(super) fn back<'a>(room: &Room<'a>, upper: &Upper, near: f64, wide: f64) -> Option<Spot<'a>> {
    let &Room { b, y, a, left, right, .. } = room;
    let goal = (left + right) / 2. + near;
    let mut best: Option<f64> = None;
    for x in js::upto(left + wide, right - wide, 0.05) {
        let free = upper.hall.flights.iter().all(|f| js::abs(x - f.x) > f.width / 2. + wide / 2. + 0.2);
        if free && best.is_none_or(|o| js::abs(x - goal) < js::abs(o - goal)) {
            best = Some(x);
        }
    }
    Some(Spot { b, y, face: Start, at: best?, line: a })
}
/// The first of these places that is free.
fn first<'a>(room: &mut Room<'a>, places: &[(Face, f64)], wide: f64) -> Option<Spot<'a>> {
    places.iter().find_map(|&(face, near)| room.slot(face, near, wide))
}
/// Two machines side by side just inside the gates.
pub(super) fn fare_machines(room: &mut Room) {
    if let Some(s) = room.slot(Left, -1.65, 1.66) {
        for u in [-0.42, 0.42] {
            fare_machine(&s, u);
        }
    }
}
/// White, with a blue head and navy wings beside the screen (40688, 40731).
pub(super) fn fare_machine(s: &Spot, u: f64) {
    let key = print(s.b, "Incheon 2 fare machine", 336., 768., 1., |p| {
        rect(p, "#e3e6e9", 0., 0., 336., 768.);
        rect(p, "#24509a", 0., 0., 336., 62.);
        write(p, "교통카드 정산 · 충전", 168., 33., 30., 312., "#fff", 700);
        rect(p, "#22272b", 62., 100., 212., 158.);
        rect(p, "#cfe0ea", 74., 112., 188., 134.);
        rect(p, "#3a74b8", 74., 112., 188., 26.);
        rect(p, "#8e2a35", 66., 290., 62., 62.);
        rect(p, "#24282b", 148., 290., 40., 74.);
        for (i, color) in ["#e2b43a", "#4a9a6a", "#3a74b8"].into_iter().enumerate() {
            rect(p, color, 206. + i as f64 * 24., 290., 20., 62.);
        }
        rect(p, "#24282b", 214., 388., 50., 44.);
        rect(p, "#c3c8cc", 0., 470., 336., 4.);
    });
    s.block(Mat::PAINT, [u, 0.97, 0.], [0.78, 1.94, 0.52], 0xdde1e4);
    s.face(key, [u, 0.97, 0.526], [0.74, 1.88]);
    for k in [-1., 1.] {
        s.block(Mat::PAINT, [u + k * 0.365, 1.2, 0.5], [0.05, 1.05, 0.07], 0x2d2b52);
    }
}
/// A bent plate with a plan for the fingers on one steel foot.
pub(super) fn touch_plan(room: &mut Room, places: &[(Face, f64)]) {
    if let Some(s) = first(room, places, 0.72) {
        s.touch_plan();
    }
}
/// Yellow, under a round lid.
pub(super) fn sand_box(room: &mut Room, places: &[(Face, f64)]) {
    let Some(s) = first(room, places, 0.8) else { return };
    const YELLOW: u32 = 0xe8bd2c;
    let key = print(s.b, "Incheon 2 sand box", 256., 96., 1., |p| {
        rect(p, "#e8bd2c", 0., 0., 256., 96.);
        write(p, "모래함", 128., 50., 60., 230., "#23262a", 700);
    });
    s.block(Mat::PAINT, [0., 0.33, 0.06], [0.7, 0.66, 0.46], YELLOW);
    // The lid, in level slices of half a barrel.
    const N: i32 = 6;
    for i in 0..N {
        let h = (f64::from(i) + 0.5) / f64::from(N);
        let deep = 0.5 * js::sqrt(1. - h * h);
        s.block(Mat::PAINT, [0., 0.66 + h * 0.2, 0.29 - deep / 2.], [0.74, 0.2 / f64::from(N), deep], YELLOW);
    }
    s.face(key, [0., 0.4, 0.526], [0.48, 0.18]);
}
pub(super) fn bin(room: &mut Room, places: &[(Face, f64)]) {
    if let Some(s) = first(room, places, 0.5) {
        basket(&s);
    }
}
/// A black wire frame round a clear bag (33067, 40743).
fn basket(s: &Spot) {
    const BLACK: u32 = 0x1d2022;
    const W: f64 = 0.4;
    let mid = 0.06 + W / 2.;
    s.block(Mat::PAINT, [0., 0.36, 0.09], [W - 0.06, 0.6, W - 0.06], 0xb9c0c0);
    for h in [0.05, 0.3, 0.55, 0.8] {
        for k in [-1., 1.] {
            s.block(Mat::RUBBER, [0., h, mid + k * W / 2. - 0.01], [W, 0.02, 0.02], BLACK);
            s.block(Mat::RUBBER, [k * W / 2., h, 0.06], [0.02, 0.02, W], BLACK);
        }
    }
    for i in 0..5 {
        let t = (f64::from(i) / 4. - 0.5) * W;
        for k in [-1., 1.] {
            s.block(Mat::RUBBER, [t, 0.42, mid + k * W / 2. - 0.01], [0.014, 0.78, 0.02], BLACK);
            s.block(Mat::RUBBER, [k * W / 2., 0.42, mid + t - 0.007], [0.02, 0.78, 0.014], BLACK);
        }
    }
}
/// The bin beside the machines on the platforms of Geomdan Oryu (40743). `x` is
/// the outer wall, on the side `s` of the tracks.
pub fn platform_bin(b: &Batch, id: &str, d: f64, x: f64, s: f64, f: f64) {
    if ours(b) && id == "I201" {
        basket(&Spot { b, y: f, face: if s > 0. { Right } else { Left }, at: d, line: x });
    }
}
/// The timber bench of the platforms, with two handles across it.
pub(super) fn bench(room: &mut Room, places: &[(Face, f64)]) {
    let Some(s) = first(room, places, 1.96) else { return };
    s.block(Mat::PAINT, [0., 0.43, 0.12], [1.9, 0.07, 0.42], 0xa3703f);
    for k in [-1., 1.] {
        s.block(Mat::STEEL, [k * 0.62, 0.2, 0.18], [0.06, 0.4, 0.3], 0xa9aaa6);
        s.block(Mat::CHROME, [k * 0.34, 0.53, 0.15], [0.03, 0.03, 0.36], 0xc4c6c4);
    }
}
/// An upright lit screen in a black frame.
pub(super) fn screen(room: &mut Room, places: &[(Face, f64)]) {
    let Some(s) = first(room, places, 0.96) else { return };
    s.block(Mat::RUBBER, [0., 1.05, 0.], [0.92, 2.1, 0.16], 0x191c1e);
    s.block(Mat::LIGHT, [0., 1.16, 0.16], [0.78, 1.4, 0.004], 0xe9eef0);
}
/// A plan of the station and its streets, lit from behind in a black frame.
pub(super) fn lit_map(s: &Spot) {
    let key = print(s.b, "Incheon 2 hall map", 768., 576., 1.1, |p| {
        rect(p, "#eef1ec", 0., 0., 768., 576.);
        rect(p, "#2c2a2b", 0., 0., 768., 62.);
        write(p, "역 주변 안내도", 384., 32., 38., 500., "#fff", 700);
        for (color, x, y, w, h) in [
            ("#cfe0b8", 24., 86., 210., 170.),
            ("#e6dcc4", 262., 86., 220., 170.),
            ("#d9e3ea", 510., 86., 234., 170.),
            ("#e6dcc4", 24., 292., 210., 250.),
            ("#cfe0b8", 262., 292., 220., 110.),
            ("#f0954a", 262., 430., 220., 24.),
            ("#e6dcc4", 510., 292., 234., 250.),
        ] {
            rect(p, color, x, y, w, h);
        }
    });
    s.block(Mat::RUBBER, [0., 1.5, 0.], [1.46, 1.12, 0.08], 0x191c1e);
    s.face(key, [0., 1.5, 0.086], [1.36, 1.02]);
}
/// A drinks machine: bottles behind a lit pane, the flap at its foot.
pub(super) fn drinks(s: &Spot, u: f64, color: u32) {
    let key = print(s.b, "Incheon 2 drinks", 256., 256., 1.1, |p| {
        rect(p, "#f2f5f5", 0., 0., 256., 256.);
        for row in 0..3 {
            let base = 72. + f64::from(row) * 84.;
            for i in 0..10 {
                let ink = ["#c94b3f", "#4a83b8", "#5c9a63", "#e2b13c", "#7a4a2f"][(i * 3 + row) as usize % 5];
                rect(p, ink, 10. + f64::from(i) * 24., base - 50., 16., 50.);
            }
            rect(p, "#8d9396", 0., base, 256., 8.);
        }
    });
    s.block(Mat::PAINT, [u, 0.92, 0.], [0.96, 1.84, 0.72], color);
    s.face(key, [u - 0.02, 1.32, 0.726], [0.84, 0.84]);
    s.block(Mat::RUBBER, [u + 0.3, 0.74, 0.72], [0.16, 0.22, 0.01], 0x24282b);
    s.block(Mat::RUBBER, [u - 0.08, 0.34, 0.72], [0.56, 0.18, 0.01], 0x24282b);
}
/// Shrubs behind two steps of granite.
fn shrubs(s: &Spot, seed: f64) {
    s.block(Mat::GRANITE, [0., 0.11, 0.], [1.7, 0.22, 0.9], 0xb7b4ae);
    s.block(Mat::GRANITE, [0., 0.31, 0.], [1.7, 0.18, 0.66], 0xb7b4ae);
    s.block(Mat::BASE, [0., 0.41, 0.05], [1.56, 0.03, 0.54], 0x4a3c2e);
    planting(s.b, seed, 12, 0.9, 0., |along, deep| s.point((along - 0.5) * 1.4, 0.42, 0.52 - deep * 0.4));
}
