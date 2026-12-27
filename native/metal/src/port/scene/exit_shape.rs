//! src/scene/exit-shape.ts
use super::exit_seen::{kit, seen};
use super::geometry::Batch;
use super::korean_signs::station_font;
use super::stations::hall_fittings::print;
use super::stations::exit_form::{Glaze, Site, TINTED, Totem, exit_form};
use super::stations::lean_exits::{Lean, lean};
use super::stations::line2_mouths::own_hood;
use super::stations::gurae_ring::{REACH, RING_V};
use super::stations::nine_exits::{Single, single_exit};
use super::stations::seohae_exits;
use super::stations::pipe_gate::{pipe_board, pipe_exit, pipes};
use super::stations::suin_exit::{PANEL, RIM, TOP, glass_board, panel, panel_board, panel_gate, suin};
use super::subway_entrances::Entrance;
use crate::canvas::{Align, Baseline, Font, css};
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

// Canopies of street exits, by the four kits seen in photographs. Exits
// read one by one keep the roof of exit-form.json. See docs/seoul-exit-shape.md.
#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Portal,
    Wedge,
    Gate,
    Curve,
    Slope,
    Hood,
    /// Stainless roof at the end of Incheon Line 1.
    Ramp,
    /// White slab of Imae that bends down with the stairs.
    Sheet,
    /// Own canopies of the newest stations, see lean_exits.rs.
    Lean(Lean),
    Plain,
}
static LISTS: LazyLock<HashMap<&str, HashSet<String>>> = LazyLock::new(|| {
    let rows: HashMap<&str, Vec<&str>> = serde_json::from_str(include_str!("../data/exit-shape.json")).unwrap();
    let split = |row: &str| {
        let (station, exits) = row.split_once(' ').unwrap();
        exits.split(' ').map(|n| format!("{station}/{n}")).collect::<Vec<_>>()
    };
    rows.into_iter().map(|(k, v)| (k, v.into_iter().flat_map(split).collect())).collect()
});
pub fn listed(k: &str, e: &Entrance) -> bool {
    LISTS.get(k).is_some_and(|list| list.contains(&format!("{}/{}", e.station, e.exit)))
}
const TOTEMS: [(&str, Totem); 9] = [
    ("teal", Totem::Teal),
    ("black", Totem::Black),
    ("blue", Totem::Blue),
    ("grey", Totem::Grey),
    ("amber", Totem::Amber),
    ("sky", Totem::Sky),
    ("aqua", Totem::Aqua),
    ("plum", Totem::Plum),
    ("slate", Totem::Slate),
];
pub const KITS: [(&str, Shape); 8] = [
    ("portal", Shape::Portal),
    ("wedge", Shape::Wedge),
    ("gate", Shape::Gate),
    ("curve", Shape::Curve),
    ("slope", Shape::Slope),
    ("hood", Shape::Hood),
    ("ramp", Shape::Ramp),
    ("sheet", Shape::Sheet),
];
fn find<T: Copy>(kinds: &[(&str, T)], e: &Entrance) -> Option<T> {
    kinds.iter().find(|(k, _)| listed(k, e)).map(|&(_, kind)| kind)
}
#[derive(Clone, Copy, PartialEq)]
enum Hoop {
    Egg,
    Vault,
    Dome,
}
/// Exits of Incheon Line 2 under an arch from the ground, pointed or round,
/// and the one of the Seohae Line inside a glass dome.
fn hoops(e: &Entrance) -> Option<Hoop> {
    find(&[("egg", Hoop::Egg), ("vault", Hoop::Vault), ("dome", Hoop::Dome)], e)
}
/// Exits that no other station repeats.
fn single(e: &Entrance) -> Option<Single> {
    find(&[("tube", Single::Tube), ("shell", Single::Shell), ("court", Single::Court), ("ring", Single::Ring)], e)
}
pub struct ExitShape {
    pub shape: Shape,
    pub pole: Option<Totem>,
    /// The pillar names the exit and the roof carries no board.
    pub bare: bool,
    pub stone: bool,
    pub iron: bool,
}
pub fn exit_shape(e: &Entrance) -> ExitShape {
    let form = exit_form(e);
    let read = form.cap || form.pier || form.flare || form.visor || form.round || form.slope || form.glaze.is_some();
    let new = lean(e);
    let shape = if let Some(kind) = new {
        Shape::Lean(kind)
    } else if hoops(e).is_some() || single(e).is_some() {
        Shape::Gate
    } else if e.roof == "open" || e.roof == "wall" || read {
        Shape::Plain
    } else if let Some((_, shape)) = kit(e, "shape").and_then(|name| KITS.iter().find(|(k, _)| *k == name)) {
        *shape
    } else if kit(e, "form").is_some() {
        Shape::Plain
    } else if let Some(shape) = find(&KITS, e) {
        shape
    } else if listed("level", e) {
        Shape::Curve
    } else if e.roof == "slab" {
        // Slabs over glass walls belong to the kit with two broad front piers, and
        // slabs over low stone walls to the older one on four posts.
        if e.wall == "glass" { Shape::Portal } else { Shape::Wedge }
    } else {
        Shape::Plain
    };
    let usual = || {
        form.pole
            .or_else(|| find(&TOTEMS, e))
            .or_else(|| super::stations::k9_centre::totem(e))
            .or_else(|| super::stations::kx_sillim::totem(e))
            .or_else(|| super::stations::kw_ui::totem(e))
    };
    let pole = match seen(e).and_then(|row| row.pole) {
        Some(pole) => pole.totem(),
        None => usual(),
    };
    let shape = if seohae_exits::kit(e).is_some() { Shape::Gate } else { shape };
    // Exits with a roof of their own, see line2_mouths.rs.
    let shape = if own_hood(e).is_some() { Shape::Plain } else { shape };
    let named = matches!(pole, Some(Totem::Sky | Totem::Aqua | Totem::Plum | Totem::Slate | Totem::Amber));
    let open = e.roof == "open";
    ExitShape {
        shape,
        pole,
        bare: named || single(e).is_some() || new.is_some_and(|kind| kind.board(e).is_none()),
        stone: form.stone || open && listed("stone", e),
        iron: open && (form.iron || listed("stone", e)),
    }
}

pub type Corner = [f64; 3];
/// A beam between two rectangles, the first at its lower or front end.
pub fn prism(b: &Batch, s: &Site, mat: Mat, a: [Corner; 4], z: [Corner; 4], color: u32) {
    let p = a.map(|c| (s.point)(c[0], c[1], c[2]));
    let q = z.map(|c| (s.point)(c[0], c[1], c[2]));
    for i in 0..4 {
        let j = (i + 1) % 4;
        b.quad(mat, p[i], q[i], q[j], p[j], color, 1.2);
    }
    b.quad(mat, p[0], p[1], p[2], p[3], color, 1.2);
    b.quad(mat, q[0], q[3], q[2], q[1], color, 1.2);
}
fn plate(u0: f64, u1: f64, v0: f64, v1: f64, h: f64) -> [Corner; 4] {
    [[u0, h, v0], [u1, h, v0], [u1, h, v1], [u0, h, v1]]
}
const STONE: u32 = 0xc4c1ba;
const METAL: u32 = 0xaaa7a1;
/// How far a roof may run out over the free pavement in front.
fn nose(e: &Entrance, most: f64) -> f64 {
    js::min(most, e.apron[2] + 0.3)
}
/// Name or number over the mouth, by the kit.
pub struct Board {
    pub h: f64,
    pub v: f64,
    pub width: f64,
    pub height: f64,
    pub size: [f64; 2],
    /// Stands in a dark case.
    pub back: bool,
    pub blue: bool,
    /// The number in a yellow square at the left end.
    pub square: bool,
}
/// The first part of Line 9: the number in a yellow square at the left, the name in the middle
/// (32428, 32423, 32413, 32403, 32399, 32395, 32391, 32386, 32382, 32378, 26178, 46979, 32345).
fn numbered(e: &Entrance) -> bool {
    !crate::material::WEB_LOOK
        && matches!(
            e.station,
            "공항시장" | "신방화" | "마곡나루" | "가양" | "증미" | "등촌" | "염창" | "신목동" | "선유도" | "국회의사당" | "샛강" | "노량진" | "신반포"
        )
}
pub fn board(e: &Entrance, shape: Shape) -> Option<Board> {
    if let Some(kit) = seohae_exits::kit(e) {
        return Some(seohae_exits::board(e, kit));
    }
    let (w, front) = (e.width, -e.length / 2.);
    let own = single(e);
    let plate = |h: f64, v: f64, width: f64, height: f64| Board { h, v, width, height, size: [512., 64.], back: true, blue: false, square: false };
    Some(match shape {
        // Stations of the Suin-Bundang Line hang a long blue one (4552, 23950, 47062).
        // At Omokcheon it lies on the front edge of the roof (42803, 42871).
        Shape::Portal if e.station == "오목천" => Board { blue: true, ..plate(3.02, front - nose(e, 0.8) - 0.03, w * 0.88, 0.4) },
        Shape::Portal if suin(e) => Board { blue: true, ..plate(2.46, front + 0.36, js::min(w * 0.76, 2.9), 0.32) },
        Shape::Portal => Board { size: [104., 124.], ..plate(2.38, front + 0.34, 0.52, 0.62) },
        Shape::Wedge => Board { back: false, ..plate(3.03, front - js::min(0.35, nose(e, 0.35)) - 0.075, w - 0.3, 0.29) },
        // Hung from the canopy before the doors of the dome.
        _ if hoops(e) == Some(Hoop::Dome) => Board { blue: true, ..plate(2.62, front - 1.9, 2.4, 0.3) },
        Shape::Gate if pipes(e).is_some() => pipe_board(e),
        Shape::Gate if panel(e).is_some() => return panel(e).map(|kind| panel_board(e, kind)),
        // Korail hangs a blue one under the lintel.
        Shape::Gate if exit_shape(e).pole == Some(Totem::Blue) => Board { blue: true, ..plate(2.42, front + 0.42, w * 0.8, 0.32) },
        // A small one hangs below the copper roof, the other two have their pillar.
        _ if own == Some(Single::Shell) => plate(2.6, front + 1.1, 2., 0.25),
        _ if own == Some(Single::Ring) => plate(3.35, RING_V - REACH + 2.1, 3.1, 0.36),
        Shape::Lean(kind) => {
            let [h, v, width, height] = kind.board(e)?;
            let size = if kind == Lean::Park { [104., 124.] } else { [512., 64.] };
            Board { size, ..plate(h, v, width, height) }
        }
        _ if own.is_some() => return None,
        Shape::Gate => {
            let width = js::min(w * 0.82, 3.);
            Board { square: numbered(e), ..plate(2.86, front - 0.215, width, js::max(0.3, width / 9.)) }
        }
        Shape::Hood => plate(2.44, front + 0.5, js::min(w * 0.72, 2.8), 0.28),
        _ => return glass_board(e),
    })
}
/// Ribbed black sheet with the number in orange on the outer flank of one pier of Misa:
/// on the right of someone who comes in at exit 1 (23655), on the left at exit 9 (42773).
/// None can be seen at exit 2 (18566).
fn number_pillar(b: &Batch, e: &Entrance, s: &Site) {
    // The left of someone who comes in has the larger u.
    let v = -e.length / 2. + 0.52;
    let side = if e.exit == "9" { 1. } else { -1. };
    let u = side * (e.width / 2. + 0.02);
    (s.block)(Mat::PAINT, u, 1.35, v, 0.04, 2.7, 0.86, 0x3a3a3e);
    for i in 0..8 {
        (s.block)(Mat::PAINT, u + side * 0.027, 1.35, v + (f64::from(i) - 3.5) * 0.107, 0.014, 2.7, 0.03, 0x2a2a2d);
    }
    let key = print(b, &format!("Misa exit {}", e.exit), 128., 192., 0.95, |p| {
        p.set_fill_style(css("#3a3a3e"));
        p.fill_rect(0., 0., 128., 192.);
        p.set_fill_style(css("#f0a020"));
        p.set_font(Font::new(station_font(false, e.exit), 700, 190.));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.fill_text(e.exit, 64., 100., 120.);
    });
    (s.block)(key, u + side * 0.042, 2.1, v, 0.016, 0.75, 0.5, 0xffffff);
}
/// Two broad piers carry the front of a thin wedge that runs out over the
/// pavement. Tall panes close both sides.
pub fn portal(b: &Batch, e: &Entrance, s: &Site) {
    // Blue panes on both sides (4552, 19124).
    let blue = suin(e).then_some(Glaze { roof: 0x7ea9bd, side: Some(0x7ea9bd) });
    let s = &Site { glaze: s.glaze.or(blue), ..*s };
    let (w, l) = (e.width, e.length);
    let (point, block) = (s.point, s.block);
    let edge = w / 2. - 0.13;
    let front = -l / 2.;
    let back = l / 2.;
    // The roof of Hanam Pungsan runs out far over the way in (18567, 42770).
    let long = !WEB_LOOK && e.station == "하남풍산" && e.exit == "1";
    let over = front - nose(e, if long { 2.5 } else { 0.8 });
    if !WEB_LOOK && e.station == "미사" && matches!(e.exit, "1" | "9") {
        number_pillar(b, e, s);
    }
    for side in [-1., 1.] {
        block(
            if suin(e) { Mat::PAINT } else { Mat::BASE },
            side * (w / 2. - 0.2),
            1.37,
            front + 0.52,
            0.4,
            2.74,
            0.86,
            if suin(e) { PANEL } else { STONE },
        );
        block(Mat::RUBBER, side * (w / 2. - 0.2), 1.72, front + 0.083, 0.2, 0.56, 0.014, 0x2b2d30);
        panes(b, s, side * edge, front + 0.95, back, &|_| 2.72, 0xa9acac);
        block(Mat::LAMP, side * (edge - 0.45), 2.71, (front + back) / 2. + 0.4, 0.07, 0.03, l * 0.7, 0xf3f4e6);
    }
    // White painted at some stations (2545).
    let [rim, top] = if suin(e) {
        [RIM, TOP]
    } else if listed("pale", e) {
        [0xe9e9e4, 0xdfe0dc]
    } else {
        [0x5c5b59, 0x4d4c4b]
    };
    // Soffit, upper face and the thin nose between them.
    let h = |v: f64| 2.74 + 0.13 * js::max(0., (front + 0.95 - v) / (front + 0.95 - over));
    let u = w / 2. + js::min_of([0.12, e.apron[0], e.apron[1]]);
    for [v0, v1] in [[over, front + 0.95], [front + 0.95, back + 0.1]] {
        b.quad(Mat::BASE, point(-u, h(v0), v0), point(u, h(v0), v0), point(u, h(v1), v1), point(-u, h(v1), v1), 0xcfcdc7, 1.2);
        for side in [-1., 1.] {
            b.quad(
                Mat::PAINT,
                point(side * u, h(v0), v0),
                point(side * u, h(v1), v1),
                point(side * u, 3.05, v1),
                point(side * u, 2.99 + 0.06 * (if v0 > over { 1. } else { 0. }), v0),
                rim,
                1.,
            );
        }
    }
    b.quad(Mat::PAINT, point(-u, 2.99, over), point(u, 2.99, over), point(u, 3.05, back + 0.1), point(-u, 3.05, back + 0.1), top, 1.);
    b.quad(Mat::PAINT, point(-u, h(over), over), point(u, h(over), over), point(u, 2.99, over), point(-u, 2.99, over), rim, 1.);
    b.quad(
        Mat::PAINT,
        point(-u, 2.74, back + 0.1),
        point(u, 2.74, back + 0.1),
        point(u, 3.05, back + 0.1),
        point(-u, 3.05, back + 0.1),
        rim,
        1.,
    );
}
/// White frames are painted, the others bare metal (19301).
fn skin(color: u32) -> Mat {
    if [color >> 16, color >> 8 & 255, color & 255].iter().all(|&c| c > 0xe0) { Mat::PAINT } else { Mat::STEEL }
}
/// Glass between slim posts, from the kerb up to a rising or falling edge.
pub fn panes(b: &Batch, s: &Site, u: f64, from: f64, to: f64, top: &dyn Fn(f64) -> f64, color: u32) {
    let (point, block) = (s.point, s.block);
    let (glass, tone) = s.pane(s.glaze.and_then(|g| g.side), 0xa9c4c4);
    let n = js::max(1., js::round((to - from) / 1.5));
    let step = (to - from) / n;
    for i in js::range_to(0., n) {
        let v = js::min(to - 0.05, js::max(from + 0.05, from + i * step));
        let h = top(from + i * step);
        if h > 1.12 {
            block(skin(color), u, (1.03 + h) / 2., v, 0.07, h - 1.03, 0.07, color);
        }
        if i == n {
            continue;
        }
        let v0 = from + i * step;
        let v1 = v0 + step;
        if glass == TINTED {
            b.quad(glass, point(u, js::max(1.06, h), v0), point(u, js::max(1.06, top(v1)), v1), point(u, 1.05, v1), point(u, 1.05, v0), tone, 1.);
        }
        b.quad(
            glass,
            point(u, 1.05, v0),
            point(u, 1.05, v1),
            point(u, js::max(1.06, top(v1)), v1),
            point(u, js::max(1.06, h), v0),
            tone,
            1.,
        );
    }
}
/// Stainless roof of the older kit. The deep fascia carries the name, and the
/// soffit draws in towards four square posts.
pub fn wedge(b: &Batch, e: &Entrance, s: &Site) {
    let (w, l) = (e.width, e.length);
    let (point, block) = (s.point, s.block);
    let edge = w / 2. - 0.13;
    let front = -l / 2.;
    let back = l / 2.;
    for side in [-1., 1.] {
        let posts = if l > 5. { vec![front + 0.75, 0., back - 0.5] } else { vec![front + 0.7, back - 0.4] };
        for v in posts {
            block(Mat::STEEL, side * edge, 1.9, v, 0.27, 1.74, 0.27, METAL);
        }
    }
    let side = js::min_of([0.45, e.apron[0], e.apron[1]]);
    let u = w / 2. + side;
    let v0 = front - nose(e, 0.35);
    let v1 = back + js::min(0.35, e.apron[3]);
    let rim = [2.86, 3.2];
    prism(b, s, Mat::STEEL, plate(-u, u, v0, v1, rim[0]), plate(-u, u, v0, v1, rim[1]), 0xb9b6b0);
    prism(
        b,
        s,
        Mat::BASE,
        plate(-u + 0.62, u - 0.62, v0 + 0.62, v1 - 0.62, 2.66),
        plate(-u + 0.02, u - 0.02, v0 + 0.02, v1 - 0.02, rim[0]),
        0xdad7d0,
    );
    for v in [front + 1.4, back - 1.3] {
        block(Mat::LAMP, 0., 2.65, v, w * 0.45, 0.02, 0.16, 0xf3f4e6);
    }
}
/// Stainless roof at the end of Incheon Line 1. It rises towards the street
/// over a leaning front and falls to the far end, tall glass below (18708).
pub fn ramp(b: &Batch, e: &Entrance, s: &Site) {
    let (w, l) = (e.width, e.length);
    let (point, block) = (s.point, s.block);
    let edge = w / 2. - 0.13;
    let front = -l / 2.;
    let back = l / 2.;
    let u = w / 2. + js::min_of([0.3, e.apron[0], e.apron[1]]);
    let v0 = front - nose(e, 1.5);
    let v1 = back + js::min(0.2, e.apron[3]);
    // Underside of the roof, and its edge that thins towards the back.
    let soffit = |v: f64| 3.5 - 1.1 * (v - v0) / (v1 - v0);
    let deep = |v: f64| 0.46 - 0.2 * (v - v0) / (v1 - v0);
    let line = |at: &dyn Fn(f64) -> f64| [[-u, at(v0), v0], [u, at(v0), v0], [u, at(v1), v1], [-u, at(v1), v1]];
    prism(b, s, Mat::STEEL, line(&soffit), line(&|v| soffit(v) + deep(v)), 0xb4b4b2);
    // The front leans in below the edge and carries three vents.
    let lip = |o: f64, v: f64, h: f64| point(o, soffit(v) - h, v);
    let foot = v0 + 0.7;
    b.quad(Mat::STEEL, lip(-u, v0, 0.), lip(u, v0, 0.), lip(u - 0.12, foot, 0.3), lip(-u + 0.12, foot, 0.3), 0x9b9c9c, 1.);
    for o in [-0.5, 0., 0.5] {
        let (l, r, near, far) = (o * w - 0.22, o * w + 0.22, v0 + 0.16, v0 + 0.46);
        b.quad(Mat::PAINT, lip(l, near, 0.085), lip(r, near, 0.085), lip(r, far, 0.215), lip(l, far, 0.215), 0xd6d7d5, 1.);
    }
    let u = u - 0.12;
    b.quad(Mat::BASE, lip(-u, foot, 0.3), lip(u, foot, 0.3), lip(u, v1, 0.04), lip(-u, v1, 0.04), 0x8f9091, 1.2);
    for k in [-1., 1.] {
        panes(b, s, k * edge, front + 0.5, back, &|v| soffit(v) - 0.12, 0x8d9092);
        for v in [front + 0.5, front + 1.9] {
            let q = k * (edge - 0.1);
            b.rod(Mat::STEEL, point(q, 1.02, v + 0.9), point(q, soffit(v) - 0.2, v), 0.09, 0x6d7073, 0.);
        }
    }
    for v in [front + 1.4, back - 1.6] {
        block(Mat::LAMP, 0., soffit(v) - 0.24, v, w * 0.3, 0.02, 0.14, 0xf3f4e6);
    }
}
/// Tapering metal frame round the mouth, leaning out over the steps, with a
/// plain glass box behind it.
pub fn gate(b: &Batch, e: &Entrance, s: &Site) {
    if let Some(own) = single(e) {
        return single_exit(b, e, s, own);
    }
    if let Some(kit) = seohae_exits::kit(e) {
        return seohae_exits::seohae_exit(b, e, s, kit);
    }
    match hoops(e) {
        Some(Hoop::Dome) => return dome(b, e, s),
        Some(kind) => return hoop(b, e, s, kind),
        None => {}
    }
    if let Some(kind) = pipes(e) {
        return pipe_exit(b, e, s, kind);
    }
    if let Some(kind) = panel(e) {
        return panel_gate(b, e, s, kind);
    }
    let pole = exit_shape(e).pole;
    let (w, l) = (e.width, e.length);
    let (point, block) = (s.point, s.block);
    let front = -l / 2.;
    let back = l / 2.;
    let u = w / 2.;
    let lean = nose(e, 0.42);
    // The recorded tint is that of the glass. White, grey and yellow frames
    // take it over, green ones do not occur.
    let color = e.tint;
    for side in [-1., 1.] {
        let foot = super::stations::k9_survey::foot(e, side);
        let a = side * (u + 0.1);
        let z = side * (u - 0.32);
        prism(
            b,
            s,
            Mat::PAINT,
            plate(js::min(a, z) + foot, js::max(a, z) + foot, front + 0.35, front + 1.05, 0.02),
            plate(js::min(a, z), js::max(a, z), front + 0.35 - lean, front + 1.2 - lean, 2.62),
            color,
        );
    }
    prism(
        b,
        s,
        Mat::PAINT,
        plate(-u - 0.1, u + 0.1, front + 0.35 - lean, front + 1.2 - lean, 2.6),
        plate(-u - 0.1, u + 0.1, front + 0.27 - lean, front + 1.2 - lean, 3.1),
        color,
    );
    // On Incheon Line 2 it follows the stairs down to the wall (3287, 19017).
    // Those of Korail stay level to the end.
    let fall = match pole {
        Some(Totem::Amber) => 1.8,
        Some(Totem::Blue) => 0.,
        _ => 0.62,
    };
    frame_roof(
        b,
        e,
        s,
        &|v: f64| 2.92 - fall * js::pow(js::max(0., (v - front - 0.7) / (back - front - 0.7)), (if fall > 1. { 1.25 } else { 1. })),
        front + 0.7,
        0xdfe2e1,
    );
    super::stations::k9_survey::leaning_posts(b, e, s);
    if pole != Some(Totem::Grey) {
        return;
    }
    // Line 9: round granite stubs at the feet and a train indicator under the
    // first roof beams.
    for side in [-1., 1.] {
        let x = side * (u - 0.14) + super::stations::k9_survey::foot(e, side);
        b.rod(Mat::BASE, point(x, -0.45, front + 0.12), point(x, 0.5, front + 0.12), 0.27, 0x8f8d89, 0.);
    }
    block(Mat::RUBBER, 0., 2.52, front + 1.5, js::min(1.5, w * 0.4), 0.24, 0.1, 0x232527);
    block(Mat::LAMP, -0.12, 2.55, front + 1.443, js::min(1., w * 0.27), 0.07, 0.008, 0x9fc43a);
}
/// Gimpo Goldline: a dark roof whose front and sides flare upwards, on square
/// dark posts with glass and close mullions between them.
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    let (w, l) = (e.width, e.length);
    let (point, block) = (s.point, s.block);
    let edge = w / 2. - 0.13;
    let front = -l / 2.;
    let back = l / 2.;
    let dark = 0x3b3e42;
    let fascia = 0x46494e;
    let out = nose(e, 0.95);
    let side = js::min_of([0.38, e.apron[0], e.apron[1]]);
    let end = back + js::min(0.12, e.apron[3]);
    for q in [-1., 1.] {
        block(Mat::PAINT, q * (w / 2. - 0.17), 1.42, front + 0.3, 0.32, 2.84, 0.4, dark);
        block(Mat::BASE, q * (w / 2. - 0.17), 0.18, front + 0.28, 0.4, 0.36, 0.5, 0xb8b5ae);
        let n = js::max(2., js::round((l - 0.8) / 0.85));
        for i in js::range_to(0., n) {
            block(Mat::PAINT, q * edge, 1.94, front + 0.65 + (l - 0.75) * i / n, 0.07, 1.8, 0.12, dark);
        }
        b.quad(
            Mat::GLASS,
            point(q * edge, 1.05, front + 0.5),
            point(q * edge, 1.05, back - 0.05),
            point(q * edge, 2.84, back - 0.05),
            point(q * edge, 2.84, front + 0.5),
            0xa3b8b8,
            1.,
        );
        if !super::stations::kw_gimpo::kit(e) {
            block(Mat::LAMP, q * (edge - 0.55), 2.825, (front + back) / 2., 0.1, 0.02, l * 0.62, 0xf6f5ec);
        }
    }
    // Soffit, flaring faces and the upper side.
    let low = plate(-w / 2., w / 2., front - 0.1 * out, back, 2.84);
    let top = plate(-w / 2. - side, w / 2. + side, front - out, end, 3.42);
    prism(b, s, Mat::PAINT, low, top, fascia);
    b.quad(
        Mat::BASE,
        point(-w / 2. + 0.05, 2.835, front),
        point(w / 2. - 0.05, 2.835, front),
        point(w / 2. - 0.05, 2.835, back - 0.05),
        point(-w / 2. + 0.05, 2.835, back - 0.05),
        0xa9aaab,
        1.2,
    );
    for q in [-1., 1.] {
        b.rod(Mat::STEEL, point(q * w * 0.24, 2.58, front + 0.5), point(q * w * 0.24, 2.84, front + 0.5), 0.018, 0x85888b, 0.);
    }
}
/// White arch that stands on the ground on both sides of the mouth, with a
/// ribbed glass shell sinking behind it (photographs 27228, 19304, 19346; the
/// round one 19303, 27236).
fn hoop(b: &Batch, e: &Entrance, s: &Site, kind: Hoop) {
    let (w, l) = (e.width, e.length);
    let (point, block) = (s.point, s.block);
    let front = -l / 2.;
    let back = l / 2.;
    let n = 10.;
    let m = 5.;
    let depth = 0.42;
    let crown = if kind == Hoop::Egg { 3.75 } else { 3.3 };
    let square = if kind == Hoop::Egg { 1. } else { 0.72 };
    let high = |v: f64| {
        1.12 + (crown - 1.12) * js::sqrt(js::max(0., 1. - js::pow(js::max(0., (v - front - depth) / (back - front - depth)), 2.2)))
    };
    let at = |i: f64, v: f64, inner: f64| {
        let t = PI * i / n;
        let half = w / 2. + 0.12 - inner;
        let top = high(v) - inner;
        point(half * js::sign(js::cos(t)) * js::pow(js::abs(js::cos(t)), square), top * js::pow(js::sin(t), square), v)
    };
    let thick = 0.3;
    let mouth = front + depth;
    for i in js::range(0., n) {
        b.quad(Mat::PAINT, at(i, front, 0.), at(i + 1., front, 0.), at(i + 1., front, thick), at(i, front, thick), e.tint, 1.2);
        b.quad(Mat::PAINT, at(i, front, 0.), at(i, mouth, 0.), at(i + 1., mouth, 0.), at(i + 1., front, 0.), e.tint, 1.2);
        b.quad(Mat::PAINT, at(i, front, thick), at(i + 1., front, thick), at(i + 1., mouth, thick), at(i, mouth, thick), e.tint, 1.2);
        for k in js::range(0., m) {
            let v0 = mouth + (back - mouth) * k / m;
            let v1 = mouth + (back - mouth) * (k + 1.) / m;
            b.quad(Mat::GLASS, at(i, v0, 0.05), at(i, v1, 0.05), at(i + 1., v1, 0.05), at(i + 1., v0, 0.05), 0xa9c4c4, 1.);
            // Flat ribs, seen from the street and from the stairs.
            b.quad(Mat::STEEL, at(i, v1 - 0.16, 0.), at(i, v1, 0.), at(i + 1., v1, 0.), at(i + 1., v1 - 0.16, 0.), e.tint, 1.);
            b.quad(Mat::STEEL, at(i, v1 - 0.16, 0.09), at(i + 1., v1 - 0.16, 0.09), at(i + 1., v1, 0.09), at(i, v1, 0.09), e.tint, 1.);
        }
    }
    for i in [2., 5., 8.] {
        for k in js::range(0., m) {
            b.rod(
                Mat::STEEL,
                at(i, mouth + (back - mouth) * k / m, 0.05),
                at(i, mouth + (back - mouth) * (k + 1.) / m, 0.05),
                0.04,
                e.tint,
                0.,
            );
        }
    }
}
/// Glass dome over the escalators at Dalmi, about 15 m wide and 6 m high beside
/// the doors and the sign pillar in photographs 19342 and 29448. White ribs in
/// triangles, and a flat glass canopy on two columns before the doors.
fn dome(b: &Batch, e: &Entrance, s: &Site) {
    let (point, block, ground) = (s.point, s.block, s.ground);
    let front = -e.length / 2.;
    let mid = front + 6.9;
    let n = 16.;
    let white = 0xe9edee;
    let blue = 0x7fa9c4;
    let rings = [[7.8, 0.], [7.35, 2.75], [5.35, 4.75], [2.75, 5.85]];
    let at = |k: f64, i: f64| {
        let [r, h] = rings[k as usize];
        let t = (i + (if k % 2. != 0. { 0. } else { 0.5 })) * PI * 2. / n;
        point(r * js::sin(t), h, mid - r * js::cos(t))
    };
    let rib = |p: Vector3, q: Vector3| b.rod(Mat::STEEL, p, q, 0.045, white, 0.);
    // The doors take the three panes in the middle of the lowest row.
    let pane = |p: Vector3, q: Vector3, r: Vector3| {
        let mut half = q;
        half.lerp(r, 0.5);
        b.quad(TINTED, p, q, half, r, 0x6d9fc6, 1.);
    };
    for k in js::range(0., 3.) {
        for i in js::range(0., n) {
            // Rows are staggered by half a pane. Odd rows start on the axis.
            let o = if k % 2. != 0. { 0. } else { 1. };
            let a = at(k, i);
            let c = at(k, i + 1.);
            let d = at(k + 1., i + o);
            let f = at(k + 1., i + o - 1.);
            let left = k == 0. && i == n - 1.;
            let right = k == 0. && i == 0.;
            if !left {
                pane(a, c, d);
                rib(a, c);
                rib(a, d);
            }
            if !left && !right {
                pane(a, d, f);
            }
            if !right {
                rib(a, f);
            }
        }
    }
    let top = point(0., 6.1, mid);
    for i in js::range(0., n) {
        pane(at(3., i), at(3., i + 1.), top);
        rib(at(3., i), at(3., i + 1.));
        if i % 2. == 0. {
            rib(at(3., i), top);
        }
    }
    // A low kerb down to the slope it stands on.
    for i in js::range(0., n - 1.) {
        let [p, q] = [i, i + 1.].map(|m| {
            let t = (m + 0.5) * PI * 2. / n;
            [7.85 * js::sin(t), mid - 7.85 * js::cos(t)]
        });
        let low = |[u, v]: [f64; 2]| point(u, js::min(0., ground(u, v)) - 0.1, v);
        b.quad(Mat::BASE, low(p), low(q), point(q[0], 0.18, q[1]), point(p[0], 0.18, p[1]), 0xb9b6b0, 1.2);
    }
    let reach = js::min(3.6, e.apron[2] - 0.4);
    let v0 = front - reach;
    let v1 = mid - 7.;
    block(TINTED, 0., 2.98, (v0 + v1) / 2., 6.6, 0.04, v1 - v0, 0x86b3d3);
    for v in [v0, (v0 + v1) / 2., v1] {
        block(Mat::PAINT, 0., 3.02, v, 6.7, 0.16, 0.14, white);
    }
    for u in [-3.28, -1.1, 1.1, 3.28] {
        block(Mat::PAINT, u, 3.02, (v0 + v1) / 2., 0.12, 0.16, v1 - v0, white);
    }
    for side in [-1., 1.] {
        let g = ground(side * 3.1, v0 + 0.25);
        block(Mat::PAINT, side * 3.1, (g + 2.95) / 2., v0 + 0.25, 0.2, 2.95 - g, 0.2, white);
        // Glazed side of the entrance, the sliding doors stand open.
        block(Mat::GLASS, side * 2.05, 1.3, mid - 7.3, 1.5, 2.6, 0.04, blue);
        block(Mat::PAINT, side * 1.3, 1.36, mid - 7.3, 0.12, 2.72, 0.14, white);
    }
    block(Mat::PAINT, 0., 2.72, mid - 7.3, 5.6, 0.14, 0.16, white);
}
/// Glazed frame whose edge follows any falling line to the back.
pub fn frame_roof(b: &Batch, e: &Entrance, s: &Site, height: &dyn Fn(f64) -> f64, from: f64, color: u32) {
    let (w, l) = (e.width, e.length);
    let (point, block) = (s.point, s.block);
    let (glass, tone) = s.pane(s.glaze.map(|g| g.roof), 0x9fc4c2);
    let edge = w / 2. - 0.13;
    let back = l / 2.;
    let n = 6.;
    let at = |i: f64| from + (back - from) * i / n;
    for i in js::range_to(0., n) {
        let v = at(i);
        let h = height(v);
        block(skin(color), 0., h - 0.03, js::min(back - 0.05, v + 0.05), w, 0.09, 0.09, color);
        if i == n {
            continue;
        }
        let z = at(i + 1.);
        let y = height(z);
        if glass == TINTED {
            b.quad(glass, point(w / 2., h + 0.03, v), point(w / 2., y + 0.03, z), point(-w / 2., y + 0.03, z), point(-w / 2., h + 0.03, v), tone, 1.);
        }
        b.quad(
            glass,
            point(-w / 2., h + 0.03, v),
            point(-w / 2., y + 0.03, z),
            point(w / 2., y + 0.03, z),
            point(w / 2., h + 0.03, v),
            tone,
            1.,
        );
        for side in [-1., 1.] {
            b.rod(skin(color), point(side * edge, h, v), point(side * edge, y, z), 0.065, color, 0.13);
        }
    }
    for side in [-1., 1.] {
        panes(b, s, side * edge, from, back, height, color);
        // White bows spring from the wall along both sides (26132, 25241, 18486).
        if !listed("bow", e) {
            continue;
        }
        let bow = |i: f64| point(side * (edge + 0.09), 1.02 + 1.5 * js::sin(PI * i / 8.), from + 0.5 + (back - from - 0.6) * i / 8.);
        for i in js::range(0., 8.) {
            b.rod(Mat::PAINT, bow(i), bow(i + 1.), 0.09, 0xeef0ee, 0.18);
        }
    }
}
/// Falls ever more steeply, down to the wall at the far end. The white hoods of
/// Incheon Line 2 stay level (19301, 27245).
pub fn curved(e: &Entrance) -> impl Fn(f64) -> f64 {
    let (level, l) = (listed("level", e), e.length);
    move |v| if level { 2.92 } else { 1.06 + 1.86 * js::sqrt(js::max(0., 1. - js::pow(js::max(0., (v + l / 2.) / l), 2.2))) }
}
