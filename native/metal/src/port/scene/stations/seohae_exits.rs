//! Street exits of the Seohae Line between Wonjong and Wonsi. Every station
//! has an upright portal, none of them leans like those of Incheon Line 2.
//! Local u runs across the mouth and v into the exit. The kinds are read from
//! photographs, the sizes are estimates from people, risers and handrails.
//! Photographs and what stayed open are listed in docs/seoul-exit-shape.md.
use super::exit_form::{Site, TINTED};
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::js;
use crate::material::{Mat, Surfaces, WEB_LOOK, mat};
use crate::scene::exit_shape::Board;
use crate::scene::geometry::Batch;
use crate::scene::painted::painted;
use crate::scene::subway_entrances::Entrance;

#[derive(Clone, Copy, PartialEq)]
pub enum Kit {
    /// Grey metal on granite plinths with a glass box behind (3290, 45646).
    Metal,
    /// Granite all the way round (19341, 45705).
    Granite,
    /// Dark panels, open sides up to a second pair of piers, and a solid roof
    /// with a slatted skylight (19343, 44661, 45670, 45671).
    Dark,
    /// Pale panels with the name on the lintel (234, 29482).
    Pale,
    /// Glass on pipes, level over the mouth and sloping behind it (4449, 29443).
    Pipes,
}
pub fn kit(e: &Entrance) -> Option<Kit> {
    Some(match (e.station, e.exit) {
        ("신천" | "신현", _) => Kit::Metal,
        ("시흥능곡", _) => Kit::Granite,
        ("선부", "1" | "3" | "5") | ("시우" | "원시" | "초지", _) | ("시흥시청", "2") => Kit::Dark,
        ("원종", _) => Kit::Pale,
        // Only exit 3 of Sosaeul is photographed; the others follow it.
        ("소새울", _) | ("선부", "4") => Kit::Pipes,
        _ => return None,
    })
}
/// Risers up to the landing, counted on the photographs of the exits that
/// exit-form.json does not list.
pub fn steps(id: &str) -> f64 {
    match id {
        "신천/1" | "초지/2" | "초지/3" | "원종/4" => 3.,
        "신천/3" | "신천/4" | "초지/5" | "소새울/3" => 2.,
        "신천/2" | "시흥능곡/4" => 1.,
        _ => 0.,
    }
}
/// Lanes of the same exits, see `exit_form::lanes`.
pub fn mouth(id: &str) -> Option<&'static str> {
    match id {
        "신천/1" | "신천/2" | "신천/3" | "신천/4" | "시흥능곡/4" | "초지/2" | "초지/3" | "초지/5" => Some("ee"),
        "소새울/1" | "소새울/2" | "소새울/3" | "소새울/4" => Some("es"),
        _ => None,
    }
}
/// Whether the sign pillar stands to the right of whoever walks in (25817; 4449,
/// 28729; 4445, 45646; 3290, 3291; 29460, 19328; 29455; 19343, 27269, 27270, 27271;
/// 23835; 27268, 45665).
pub fn pole_right(e: &Entrance) -> bool {
    !WEB_LOOK
        && matches!(
            (e.station, e.exit),
            ("부천종합운동장" | "신천" | "신현" | "선부" | "시우", "1") | ("신현" | "시흥시청" | "선부" | "원시", "2") | ("소새울" | "시흥시청" | "선부", "3") | ("시흥능곡", "4") | ("선부", "5")
        )
}
/// Station number on the green disc of the sign pillar.
pub fn number(e: &Entrance) -> Option<&'static str> {
    Some(match e.station {
        "원종" => "S14",
        "소새울" => "S17",
        "시흥대야" => "S18",
        "신천" => "S19",
        "신현" => "S20",
        "시흥시청" => "S22",
        "시흥능곡" => "S23",
        "달미" => "S24",
        "선부" => "S25",
        "초지" => "S26",
        "시우" => "S27",
        "원시" => "S28",
        _ => return None,
    })
}
/// Jamb that carries the red shelter plate, and the one with the green notice.
/// Someone who walks in has the local +u on the left.
fn notices(e: &Entrance) -> [Option<f64>; 2] {
    match (e.station, e.exit) {
        ("시흥능곡", "1" | "2" | "4") => [Some(1.), None],
        ("선부", "1" | "5") => [Some(1.), Some(-1.)],
        ("선부", "3") => [Some(-1.), Some(-1.)],
        ("초지", "2" | "5") => [Some(1.), None],
        ("초지", "3" | "4") => [Some(-1.), None],
        ("원시", _) | ("신천", "1") | ("신현", "2") => [None, Some(-1.)],
        ("신천", "2" | "3" | "4") | ("신현", "1") => [None, Some(1.)],
        _ => [None, None],
    }
}
const STONE: u32 = 0xb4aea6;
const COPING: u32 = 0xc6c1b9;
const JOINT: u32 = 0x8b8680;
/// Upper edge of the granite wall.
const SILL: f64 = 1.1;
const CROWN: f64 = 3.32;

pub fn board(e: &Entrance, kit: Kit) -> Board {
    let front = -e.length / 2.;
    let hung = Board { h: 2.44, v: front + 0.34, width: e.width * 0.74, height: 0.34, size: [512., 64.], back: true, blue: true, square: false };
    match kit {
        Kit::Pale => Board { h: 3.02, v: front - 0.02, width: 2.4, height: 0.3, ..hung },
        Kit::Pipes => Board { v: front + 0.5, ..hung },
        _ => hung,
    }
}

pub fn seohae_exit(b: &Batch, e: &Entrance, s: &Site, kit: Kit) {
    let Site { point, block, ground, .. } = *s;
    let (w, l) = (e.width, e.length);
    let (front, back, edge) = (-l / 2., l / 2., w / 2. - 0.13);
    // The wall and the jambs stand on the pavement, below the landing.
    let low = js::min_of([-1., 1.].into_iter().flat_map(|k| [front, back].map(|v| ground(k * w / 2., v))).chain([0.])) - 0.12;
    for side in [-1., 1.] {
        let u = side * (edge + 0.04);
        block(Mat::BASE, u, (low + SILL - 0.05) / 2., 0., 0.22, SILL - 0.05 - low, l, STONE);
        block(Mat::BASE, u, SILL - 0.03, 0., 0.3, 0.06, l, COPING);
        let n = js::round(l / 1.25);
        for i in js::range(1., n) {
            block(Mat::RUBBER, side * (w / 2. + 0.02), (low + SILL - 0.06) / 2., front + l * i / n, 0.008, SILL - 0.06 - low, 0.014, JOINT);
        }
    }
    block(Mat::BASE, 0., (low + SILL - 0.05) / 2., back, w + 0.04, SILL - 0.05 - low, 0.06, STONE);
    block(Mat::BASE, 0., SILL - 0.03, back - 0.08, w + 0.08, 0.06, 0.28, COPING);
    if kit == Kit::Pipes {
        return pipes(b, e, s);
    }

    let (tone, seam) = match kit {
        Kit::Metal => (0x8e9094, 0x6b6d71),
        Kit::Granite => (0xb9b4ae, 0x8d8883),
        Kit::Pale => (0xcfd0cd, 0x9b9d9b),
        _ => (0x3f3d3f, 0x767476),
    };
    let skin = if kit == Kit::Granite { Mat::BASE } else { Mat::PAINT };
    let (wide, deep, lintel) = match kit {
        Kit::Dark => (0.46, 0.56, 0.52),
        Kit::Granite => (0.44, 0.5, 0.42),
        _ => (0.4, 0.46, 0.4),
    };
    let head = CROWN - lintel;
    let outer = w / 2. + 0.12;
    let v = front + deep / 2. - 0.04;
    let plinth = matches!(kit, Kit::Metal | Kit::Pale);
    for side in [-1., 1.] {
        let u = side * (outer - wide / 2.);
        let foot = if plinth { SILL } else { low };
        block(skin, u, (foot + head) / 2., v, wide, head - foot, deep, tone);
        if plinth {
            block(Mat::BASE, side * (outer + 0.04 - 0.25), (low + SILL) / 2., v + 0.02, 0.5, SILL - low, deep + 0.12, STONE);
        }
        // Open joints between the panels or the stones.
        let rows = js::round((head - foot) / if kit == Kit::Granite { 0.62 } else { 1.05 });
        for i in js::range(1., rows) {
            block(Mat::RUBBER, u, foot + (head - foot) * i / rows, v, wide + 0.006, 0.012, deep + 0.006, seam);
        }
    }
    block(skin, 0., head + lintel / 2., v, outer * 2., lintel, deep, tone);
    let panels = js::round(outer * 2. / if kit == Kit::Granite { 0.7 } else { 1.2 });
    for i in js::range(1., panels) {
        block(Mat::RUBBER, outer * (2. * i / panels - 1.), head + lintel / 2., v, 0.012, lintel + 0.006, deep + 0.006, seam);
    }
    plates(b, e, s, outer, wide, front - 0.04);

    if kit == Kit::Dark {
        dark_roof(e, s, head, front + deep - 0.04, tone);
    } else {
        glass_roof(e, s, head, front + deep - 0.04, if kit == Kit::Granite { 0xa3a5a5 } else { tone });
    }
    if kit != Kit::Pale {
        let sign = board(e, kit);
        for side in [-1., 1.] {
            let u = side * sign.width * 0.32;
            b.rod(Mat::STEEL, point(u, sign.h + 0.17, sign.v), point(u, head + 0.05, sign.v), 0.018, 0x4c4e50, 0.);
        }
    }
}
/// Tall panes between slim posts along both sides and across the far end.
fn panes(e: &Entrance, s: &Site, from: f64, top: f64, color: u32) {
    let block = s.block;
    let (w, back) = (e.width, e.length / 2.);
    let (edge, high) = (w / 2. - 0.13, top - SILL);
    let n = js::round((back - from) / 1.2);
    for side in [-1., 1.] {
        let u = side * edge;
        block(Mat::GLASS, u, SILL + high / 2., (from + back) / 2., 0.03, high, back - from - 0.06, 0xb4cfcb);
        for i in js::range_to(1., n) {
            let v = js::min(back - 0.06, from + (back - from) * i / n);
            block(Mat::PAINT, u - side * 0.05, SILL + high / 2., v, 0.12, high, 0.06, color);
        }
    }
    block(Mat::GLASS, 0., SILL + high / 2., back - 0.08, edge * 2., high, 0.03, 0xb4cfcb);
    for i in [-1., 1.] {
        block(Mat::PAINT, i * edge / 3., SILL + high / 2., back - 0.12, 0.06, high, 0.1, color);
    }
}
fn glass_roof(e: &Entrance, s: &Site, head: f64, from: f64, color: u32) {
    let block = s.block;
    let (w, back) = (e.width, e.length / 2.);
    let (mid, long) = ((from + back) / 2., back - from);
    let top = head + 0.16;
    panes(e, s, from, top, color);
    for side in [-1., 1.] {
        block(Mat::PAINT, side * (w / 2. - 0.13), top + 0.04, mid, 0.14, 0.14, long, color);
    }
    block(Mat::GLASS, 0., top + 0.14, mid, w + 0.06, 0.03, long, 0xb9d2ce);
    let n = js::round(long / 1.2);
    for i in js::range_to(1., n) {
        let v = js::min(back - 0.07, from + long * i / n);
        block(Mat::PAINT, 0., top + 0.03, v, w - 0.26, 0.14, 0.1, color);
        // Small floodlights on the beams.
        if i % 2. != 0. {
            for side in [-1., 1.] {
                block(Mat::LAMP, side * (w / 2. - 0.42), top - 0.09, v, 0.18, 0.05, 0.14, 0xf6f6ef);
            }
        }
    }
}
fn dark_roof(e: &Entrance, s: &Site, head: f64, from: f64, color: u32) {
    let block = s.block;
    let (w, back) = (e.width, e.length / 2.);
    let pier = -e.length / 2. + 2.05;
    panes(e, s, pier + 0.18, head, 0x5f6265);
    for side in [-1., 1.] {
        block(Mat::PAINT, side * (w / 2. - 0.13), (SILL + head) / 2., pier, 0.36, head - SILL, 0.4, color);
    }
    let (mid, long) = ((from + back) / 2., back - from + 0.05);
    let (tall, gap) = (CROWN - head, w * 0.42);
    let lid = (w + 0.24 - gap) / 2.;
    for side in [-1., 1.] {
        let u = side * (gap + lid) / 2.;
        block(Mat::PAINT, u, head + tall / 2., mid + 0.02, lid, tall, long, color);
        block(Mat::BASE, side * (gap + w - 0.5) / 4., head - 0.012, mid, (w - 0.5 - gap) / 2., 0.024, long - 0.1, 0x97999b);
        for i in js::range(0., 4.) {
            block(Mat::LAMP, side * (gap / 2. + 0.22), head - 0.03, from + 0.35 + i * (long - 0.7) / 3., 0.17, 0.02, 0.17, 0xf8f6ea);
        }
    }
    block(Mat::PAINT, 0., head + tall / 2., back - 0.08, gap, tall, 0.26, color);
    block(Mat::GLASS, 0., CROWN - 0.05, mid, gap, 0.03, long - 0.3, 0xc4d6d4);
    let n = js::round(long / 0.62);
    for i in js::range(0., n) {
        block(Mat::PAINT, 0., head + 0.12, from + 0.25 + (long - 0.6) * i / n, gap, 0.24, 0.06, 0xdfe1df);
    }
}
fn pipes(b: &Batch, e: &Entrance, s: &Site) {
    let (point, ground) = (s.point, s.ground);
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let steel = 0x8b9299;
    let rail = w / 2. - 0.13;
    let nose = front - js::min(1.15, js::max(0., e.apron[2] - 0.3));
    let bend = front + l * 0.5;
    let height = |v: f64| if v < bend { 3.05 } else { 3.05 - 1.55 * (v - bend) / (back - bend) };
    let pipe = |a: [f64; 3], z: [f64; 3], r: f64| b.rod(Mat::PAINT, point(a[0], a[1], a[2]), point(z[0], z[1], z[2]), r, steel, 0.);
    for side in [-1., 1.] {
        let u = side * rail;
        // The front columns stand on the pavement beside the steps.
        for (v, foot) in [(front + 0.2, js::min(0., ground(u, front)) - 0.05), (bend - 0.2, SILL)] {
            pipe([u, foot, v], [u, 3.05, v], 0.12);
        }
        for (a, z) in [(nose, bend), (bend, back - 0.1)] {
            pipe([u, height(a), a], [u, height(z), z], 0.085);
        }
        // Panes below the sloping half.
        for i in js::range(0., 4.) {
            let [v0, v1] = [i, i + 1.].map(|k| bend + (back - 0.1 - bend) * k / 4.);
            b.quad(Mat::GLASS, point(u, SILL, v0), point(u, SILL, v1), point(u, height(v1), v1), point(u, height(v0), v0), 0xa9c6c2, 1.);
            pipe([u, SILL, v0], [u, height(v0), v0], 0.04);
        }
    }
    let out = rail + js::min_of([0.45, e.apron[0] + 0.1, e.apron[1] + 0.1]);
    let n = 8.;
    let at = |i: f64| nose - 0.12 + (back - nose) * i / n;
    for i in js::range_to(0., n) {
        let v = at(i);
        pipe([-rail - 0.2, height(v) + 0.13, v + 0.1], [rail + 0.2, height(v) + 0.13, v + 0.1], 0.055);
        if i < n {
            let z = at(i + 1.);
            let lift = 0.24;
            // The clear panes were lost against the sky (4449).
            b.quad(
                TINTED,
                point(-out, height(v) + lift, v),
                point(-out, height(z) + lift, z),
                point(out, height(z) + lift, z),
                point(out, height(v) + lift, v),
                0xb3cfca,
                1.,
            );
        }
    }
    let sign = board(e, Kit::Pipes);
    for side in [-1., 1.] {
        let u = side * sign.width * 0.32;
        b.rod(Mat::STEEL, point(u, sign.h + 0.17, sign.v), point(u, 3.12, sign.v), 0.018, 0x4c4e50, 0.);
    }
    pipe([-rail, 3.05, sign.v], [rail, 3.05, sign.v], 0.07);
}
/// A painted plate. At night only the lamps around it light it (24213).
pub(crate) fn shelter_plate(kit: &Surfaces) -> Mat {
    let key = mat("Shelter plate");
    if !kit.has(key) {
        let map = canvas_map(96., 128., |c, w, _| {
            c.set_fill_style(css("#c8242b"));
            c.fill_rect(0., 0., w, 128.);
            c.set_fill_style(css("#f7f6f2"));
            c.begin_path();
            c.arc(w / 2., 50., 34., 0., js::PI * 2.);
            c.fill();
            // Two people under a roof.
            c.set_fill_style(css("#26282b"));
            c.fill_rect(26., 34., 44., 7.);
            for x in [35., 53.] {
                c.fill_rect(x, 46., 9., 26.);
            }
            c.set_fill_style(css("#f7f6f2"));
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_font(Font::new(&FACE, 700, 26.));
            c.fill_text("대피소", w / 2., 107., w - 10.);
        });
        painted(kit, "Shelter plate", map, 0.4);
    }
    key
}
/// Red shelter plate and green notice on the front of a jamb.
fn plates(b: &Batch, e: &Entrance, s: &Site, outer: f64, wide: f64, front: f64) {
    let [shelter, notice] = notices(e);
    let block = s.block;
    if let Some(side) = shelter {
        let key = shelter_plate(&b.kit);
        b.own_sign(key);
        block(key, side * (outer - wide / 2.), 0.56, front - 0.012, 0.3, 0.4, 0.016, 0xffffff);
    }
    if let Some(side) = notice {
        let u = side * (outer - wide / 2.);
        block(Mat::PAINT, u, 1.52, front - 0.01, 0.27, 0.36, 0.014, 0x2f9a4c);
        for (h, tall) in [(1.63, 0.03), (1.55, 0.1), (1.42, 0.06)] {
            block(Mat::PAINT, u, h, front - 0.02, 0.22, tall, 0.006, 0xe9f2ea);
        }
    }
}
const FACE: [&str; 3] = ["Seoul", "Malgun Gothic", "sans-serif"];
/// Printed side of the pillar: a train on amber, then the exit, the station
/// and the green disc of the line in white on blue (3290, 45646).
pub fn pillar(c: &Pen, e: &Entrance, number: &str, w: f64, h: f64) {
    let text = |t: &str, y: f64, size: f64, color: &str| {
        c.set_fill_style(css(color));
        c.set_font(Font::new(&FACE, 700, size));
        c.fill_text(t, w / 2., y, w - 14.);
    };
    c.set_fill_style(css("#2155a5"));
    c.fill_rect(0., 0., w, h);
    c.set_fill_style(css("#eba51f"));
    c.fill_rect(5., 5., w - 10., 112.);
    c.set_fill_style(css("#26272a"));
    c.fill_rect(38., 24., 52., 58.);
    c.fill_rect(32., 92., 64., 6.);
    c.set_fill_style(css("#eba51f"));
    c.fill_rect(45., 35., 38., 20.);
    c.fill_rect(46., 65., 8., 8.);
    c.fill_rect(74., 65., 8., 8.);
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    let white = "#f5f6f4";
    text(e.exit, 166., 76., white);
    text("출입구", 214., 19., white);
    text("Entrance", 233., 14., white);
    let name = format!("{}역", e.station);
    let pitch = js::min(74., 340. / name.chars().count() as f64);
    for (i, t) in name.chars().enumerate() {
        text(t.encode_utf8(&mut [0; 4]), 256. + pitch * (i as f64 + 0.5), js::min(64., pitch * 0.92), white);
    }
    let end = 256. + pitch * name.chars().count() as f64;
    text(e.en, end + 22., 18., white);
    text("Station", end + 42., 16., white);
    c.set_fill_style(css("#7fbf3a"));
    c.begin_path();
    c.arc(w / 2., h - 58., 33., 0., js::PI * 2.);
    c.fill();
    text(number, h - 66., 19., white);
    text("서해선", h - 46., 16., white);
}
