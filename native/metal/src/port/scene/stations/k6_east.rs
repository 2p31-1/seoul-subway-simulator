//! Line 6 from Dongmyo to Wolgok: red joints on the columns of Dongmyo, name
//! boards on the piers of Korea University, the red shed over its exit 1 and
//! second names on the pillars of three stations. Kinds of things and colours
//! are read off the photographs named at each piece, sizes are estimates.
use super::exit_form::Site;
use super::k3_survey::sheet;
use super::k6_survey::second_name;
use crate::canvas::{Font, Pen, canvas_map, css, hex};
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::station_plaques::{arrow, text};
use crate::scene::subway_entrances::Entrance;
use std::sync::Arc;

/// Colour of the joints between the enamelled sheets round a column. The yellow
/// ones of Dongmyo have red seams, four upright and one hoop (20155, 24541,
/// 27914, 30519).
pub fn joints(route: &str, code: &str) -> Option<u32> {
    (!WEB_LOOK && (route, code) == ("K6", "636")).then_some(0xa83a2c)
}

/// The benches along the leaning wall of Korea University have no back rail
/// (550, 7372, 18787, 25293).
pub fn backless(route: &str, code: &str) -> bool {
    // Yeouido (26172, 41007), Aeogae (816, 35116), Wangsimni (915, 26406, 35375)
    // and Olympic Park (35303, 52972).
    let five = route.starts_with("K5") && matches!(code, "526" | "530" | "540" | "P550");
    !WEB_LOOK && ((route, code) == ("K6", "640") || five)
}

/// Orange boards on every second pier between the tracks of Korea University,
/// with the next station on the right as on a wall between two platforms (7373,
/// 25099, 25292, 42753). `size` is the thickness, length and pitch of the piers.
pub fn pier_signs(b: &Batch, [a, z, d]: [f64; 3], gap: f64, size: [f64; 3], here: &Stop, back: Option<&Stop>, next: Option<&Stop>) {
    if WEB_LOOK || &*b.course.line.code != "K6" || here.code != "640" {
        return;
    }
    let [thick, long, pitch] = size;
    let width = long - 0.08;
    for (s, to) in [(-1., next), (1., back)] {
        let Some(to) = to else { continue };
        let name = format!("Pier board {} {}", here.code, to.code);
        let key = mat(&name);
        if !b.kit.has(key) {
            b.kit.sign(&name, &Arc::new(canvas_map(640., 368., |p, w, h| pier_board(p, w, h, here, to))), 0.72);
        }
        b.own_sign(key);
        let first = d + pitch / 2. - js::floor((d + pitch / 2. - a - 1.) / pitch) * pitch;
        for (i, u) in js::upto(first, z - 1., pitch).enumerate() {
            if i % 2 == 0 {
                b.face(key, u, gap / 2. + s * (thick / 2. + 0.008), 2.7, width, width * 0.575, s * HALF, 0xffffff, 0.);
            }
        }
    }
}
fn pier_board(p: &Pen, w: f64, h: f64, here: &Stop, to: &Stop) {
    let white = hex(0xf3efe6);
    p.set_fill_style(hex(0xb9b4aa));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(hex(0xb8682a));
    p.fill_rect(8., 8., w - 16., h - 16.);
    p.set_fill_style(white);
    p.fill_rect(8., 230., w - 16., 5.);
    let write = |t: &str, x: f64, y: f64, size: f64, width: f64| text(p, t, x, y, size, width, white, 600, false);
    match second_name("K6", &here.code) {
        Some((ko, en)) => {
            write(&here.name, 222., 80., 96., 320.);
            write(&format!("({ko})"), 490., 90., 52., 180.);
            write(&here.en, 222., 164., 46., 320.);
            write(en, 490., 164., 32., 170.);
        }
        None => {
            write(&here.name, 320., 80., 96., 520.);
            write(&here.en, 320., 164., 46., 520.);
        }
    }
    write(&to.name, 250., 280., 60., 210.);
    write(&to.en, 250., 330., 28., 210.);
    arrow(p, 440., 294., 1., 100., white);
}

/// Pillars of these stations carry the second name in small letters beside the
/// first one: Anam (1142, 20785), Korea University (3725, 23337), Wolgok
/// (18473, 20744), Sangwolgok (18474), Hwarangdae (3721, 24456) and Bonghwasan
/// (1163, 4370, 20786). Writes both between `top` and the return value.
pub fn pole_names(p: &Pen, e: &Entrance, w: f64, top: f64) -> Option<f64> {
    if WEB_LOOK {
        return None;
    }
    let code = match e.station {
        "안암" => "639",
        "고려대" => "640",
        "월곡" => "641",
        "상월곡" => "642",
        "화랑대" => "646",
        "봉화산" => "647",
        _ => return None,
    };
    let (second, _) = second_name("K6", code)?;
    p.set_fill_style(css("#f5f4ee"));
    let down = |letters: Vec<char>, x: f64, from: f64, pitch: f64, size: f64| {
        p.set_font(Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, size));
        for (i, t) in letters.into_iter().enumerate() {
            p.fill_text(t.encode_utf8(&mut [0; 4]), x, from + pitch * (i as f64 + 0.5), size * 1.2);
        }
    };
    let main: Vec<char> = e.station.chars().collect();
    let rest: Vec<char> = second.chars().collect();
    let small = 34.;
    let room = js::max(small * (rest.len() as f64 + 1.2), 66. * main.len() as f64);
    let pitch = room / main.len() as f64;
    down(main, w * 0.34, top, pitch, 56.);
    let gap = (room - small * rest.len() as f64) / 2.;
    down(rest, w * 0.76, top + gap, small, 30.);
    // The brackets lie across the column.
    for h in [top + gap - 5., top + room - gap + 5.] {
        p.fill_rect(w * 0.76 - 13., h - 1.5, 26., 3.);
    }
    Some(top + room)
}

/// Red lattice shed over exit 1 of Korea University: a glass roof that rises
/// towards the building, thin trusses under it, and a red grid of dark glass on
/// a wall of white tiles behind (46411, 46427).
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK || (e.station, e.exit) != ("고려대", "1") {
        return;
    }
    const RED: u32 = 0xb5463f;
    let (point, block) = (s.point, s.block);
    let front = -e.length / 2.;
    let half = e.width / 2. + js::min(1.8, js::min(e.apron[0], e.apron[1]) - 0.3);
    let (tip, rear) = (front - js::min(3.6, e.apron[2] - 0.6), -front + 0.15);
    let eave = |v: f64| 3.55 + 0.9 * (v - tip) / (rear - tip);
    let at = |u: f64, v: f64, lift: f64| point(u, eave(v) + lift, v);
    let bar = |p, q, r: f64| b.rod(Mat::PAINT, p, q, r, RED, 0.);
    let glass = [at(-half, tip, 0.06), at(half, tip, 0.06), at(half, rear, 0.06), at(-half, rear, 0.06)];
    sheet(b, Mat::GLASS, glass, 0xb9c9c4, 1.);
    block(Mat::PAINT, 0., eave(tip) + 0.02, tip, half * 2., 0.2, 0.06, 0xc9606a);
    // Trusses from front to back, and two across them.
    const DEPTH: f64 = 0.42;
    let truss = |from: [f64; 2], to: [f64; 2], parts: f64| {
        let along = |t: f64, lift: f64| at(from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t, lift);
        bar(along(0., 0.), along(1., 0.), 0.035);
        bar(along(0., -DEPTH), along(1., -DEPTH), 0.035);
        for i in js::range(0., parts) {
            let (t, m, n) = (i / parts, (i + 0.5) / parts, (i + 1.) / parts);
            bar(along(t, 0.), along(m, -DEPTH), 0.02);
            bar(along(m, -DEPTH), along(n, 0.), 0.02);
        }
    };
    for i in js::range_to(0., 5.) {
        let u = -half + 0.05 + (half * 2. - 0.1) * i / 5.;
        truss([u, tip + 0.1], [u, rear - 0.1], 5.);
    }
    for v in [tip + 0.1, rear - 0.1] {
        truss([-half + 0.05, v], [half - 0.05, v], 8.);
    }
    // Round posts clear of the way in.
    for u in [-half + 0.05, half - 0.05] {
        for v in [tip + 0.1, rear - 0.1] {
            let foot = js::max(-2., (s.ground)(u, v));
            bar(point(u, foot, v), at(u, v, 0.), 0.075);
        }
    }
    let (sill, head) = (1.2, eave(rear) - DEPTH);
    block(Mat::TILE, 0., sill / 2. - 0.3, rear, half * 2., sill + 0.6, 0.12, 0xe4e3df);
    let pane = [point(-half, sill, rear), point(half, sill, rear), point(half, head, rear), point(-half, head, rear)];
    sheet(b, Mat::GLASS, pane, 0x6d6a5f, 1.);
    for i in js::range_to(0., 10.) {
        let u = -half + half * 2. * i / 10.;
        bar(point(u, sill, rear), point(u, head, rear), 0.022);
    }
    for i in js::range_to(0., 4.) {
        let h = sill + (head - sill) * i / 4.;
        bar(point(-half, h, rear), point(half, h, rear), 0.022);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;
    #[test]
    fn the_exits_are_on_the_map() {
        for (station, exit) in [("고려대", "1"), ("고려대", "4"), ("월곡", "5"), ("안암", "1"), ("보문", "3")] {
            assert!(entrances().any(|e| e.station == station && e.exit == exit), "{station} {exit}");
        }
        if !WEB_LOOK {
            assert!(["639", "640", "641"].iter().all(|code| second_name("K6", code).is_some()));
        }
    }
}
