//! `src/scene/stations/plastic-seats.ts`.
use crate::canvas::{Join, canvas_map, css};
use crate::geom::{Geometry, v2};
use crate::js;
use crate::material::{Mat, Material, Surfaces, WEB_LOOK, mat};
use crate::scene::geometry::{Batch, PI, random};
use crate::scene::stations::ansan_line::station_key;
use crate::scene::stations::globe_lamp::BALL;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

// Moulded plastic seats in rings around island columns of lines 3 and 4.
// Colours were read from the photographs listed in
// docs/seoul-line34-platforms.md. Sizes and the choice of columns are
// estimates.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row<'a> {
    #[serde(borrow)]
    route: &'a str,
    ids: Vec<&'a str>,
    ring: Option<Vec<&'a str>>,
    plinth: Option<&'a str>,
    top: Option<&'a str>,
    #[serde(default)]
    bands: Vec<(f64, f64, &'a str)>,
    #[serde(default, rename = "bandTile")]
    band_tile: bool,
    #[serde(default)]
    steel: Vec<[f64; 3]>,
    #[serde(default)]
    octagon: bool,
    #[serde(default)]
    fan: f64,
    #[serde(default, borrow)]
    stripe: Vec<Stripe<'a>>,
    spiral: Option<Spiral>,
    #[serde(default, borrow)]
    fret: Vec<(f64, f64, &'a str)>,
    twin: Option<&'a str>,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(untagged)]
enum Stripe<'a> {
    Tiled(f64, &'a str),
    /// The third word names a polished steel sheet.
    Sheet(f64, &'a str, Sheet),
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Sheet {
    Steel,
}
/// Coloured tiles that climb round the column: single tiles or wide bands.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Spiral {
    Steps,
    Bands,
}
impl Spiral {
    pub fn material(self) -> Mat {
        match self {
            Spiral::Steps => mat("post-steps"),
            Spiral::Bands => mat("post-bands"),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Seats {
    /// Colours in order. An empty ring is a bare plinth to sit on.
    pub ring: Option<Vec<u32>>,
    pub plinth: u32,
    pub top: u32,
    /// Painted or tiled hoops: height above the platform, depth, colour.
    pub bands: Vec<(f64, f64, u32)>,
    /// The bands are courses of tiles with joints.
    pub band_tile: bool,
    /// Metal collars: height, depth, projection from the column.
    pub steel: Vec<[f64; 3]>,
    pub octagon: bool,
    /// Span of the slats spread over the column head, zero without them.
    pub fan: f64,
    /// Upright tile strips on four sides, widest first: width, colour and finish.
    pub stripe: Vec<(f64, u32, Mat)>,
    pub spiral: Option<Spiral>,
    /// Hoops with a raised meander, as `bands`.
    pub fret: Vec<(f64, f64, u32)>,
    /// Colour of benches of ten seats, back to back along the middle of the island.
    pub twin: Option<u32>,
}
type Known = HashMap<(&'static str, &'static str), Seats>;
static KNOWN: LazyLock<Known> = LazyLock::new(|| {
    let rows: Vec<Row<'static>> = serde_json::from_str(include_str!("../../data/plastic-seats.json")).unwrap();
    let hex = |s: &str| u32::from_str_radix(&s[1..], 16).unwrap();
    let mut known = HashMap::new();
    for r in rows {
        let seats = Seats {
            ring: r.ring.map(|ring| ring.into_iter().map(hex).collect()),
            plinth: r.plinth.map_or(0x8f9194, hex),
            top: r.top.map_or(0x8f9194, hex),
            bands: r.bands.iter().map(|&(y, h, c)| (y, h, hex(c))).collect(),
            band_tile: r.band_tile,
            steel: r.steel,
            octagon: r.octagon,
            fan: r.fan,
            stripe: r
                .stripe
                .iter()
                .map(|&stripe| match stripe {
                    Stripe::Tiled(w, c) => (w, hex(c), Mat::PAINT),
                    Stripe::Sheet(w, c, Sheet::Steel) => (w, hex(c), Mat::STEEL),
                })
                .collect(),
            spiral: r.spiral,
            fret: r.fret.iter().map(|&(y, h, c)| (y, h, hex(c))).collect(),
            twin: r.twin.map(hex),
        };
        known.extend(r.ids.into_iter().map(|id| ((r.route, id), seats.clone())));
    }
    known
});
pub fn plastic_seats(route: &str, id: &str) -> Option<&'static Seats> {
    KNOWN.iter().find(|((r, i), _)| *r == route && *i == id).map(|(_, seats)| seats)
}

/// Bucket shell facing +z with its pan at y=0, about 0.43 m wide.
static SHELL: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let side = [[-0.235, 0.41], [-0.2, 0.25], [-0.145, 0.08], [-0.05, 0.005], [0.12, 0.02], [0.21, -0.02]];
    let mut at = vec![];
    let mut index = vec![];
    for (n, [z, y]) in side.into_iter().enumerate() {
        for u in [-1., -0.55, 0.55, 1.] {
            // The rim is rolled forward on the back and upward on the pan.
            let rim = if js::abs(u) == 1. { 1. } else { 0. };
            let back = if n < 3 { 1. } else { 0. };
            let half = [0.17, 0.215, 0.215, 0.215, 0.215, 0.19][n];
            at.extend([u * half, y + rim * (1. - back) * 0.045, z + rim * back * 0.05]);
        }
    }
    for n in 0..side.len() - 1 {
        for a in n * 4..n * 4 + 3 {
            index.extend([a, a + 4, a + 1, a + 1, a + 4, a + 5]);
        }
    }
    let uv = vec![0.; at.len() / 3 * 2];
    Arc::new(Geometry::from_lists(&index, &at, None, Some(&uv), None).compute_vertex_normals().bound())
});

pub fn ring_radius(column: f64) -> f64 {
    column + 0.56
}
/// Round plinth with a steel rim around a column of the given radius.
pub fn ring_seats(b: &Batch, seats: &Seats, ring: &[u32], d: f64, x: f64, f: f64, column: f64) {
    let r = ring_radius(column);
    let bare = ring.is_empty();
    b.pole(Mat::BASE, d, x, f + 0.13, r - 0.1, 0.26, seats.plinth);
    b.pole(Mat::STEEL, d, x, f + 0.285, r, 0.05, if bare { seats.top } else { 0xa9adae });
    b.pole(if bare { Mat::STEEL } else { Mat::BASE }, d, x, f + 0.314, r - 0.05, 0.012, seats.top);
    if bare {
        return;
    }
    let n = 8;
    let q = column + 0.3;
    for i in 0..n {
        let t = 2. * PI * (i as f64 + 0.5) / n as f64;
        let (d, x) = (d + q * js::cos(t), x + q * js::sin(t));
        b.place_r(&SHELL, Mat::PAINT, d, x, f + 0.4, 1., 1., 1., ring[i % ring.len()], -t, 0., 0.);
        b.box_(Mat::STEEL, d, x, f + 0.355, 0.09, 0.08, 0.09, 0x4c4f52);
    }
}

/// Hoehyeon: moulded seats back to back on a bent tube frame.
pub fn twin_seats(b: &Batch, d: f64, x: f64, f: f64, color: u32) {
    const TUBE: u32 = 0xb4b7b8;
    let (n, step) = (5., 0.54);
    let half = n * step / 2.;
    for i in js::range(0., n) {
        for s in [-1., 1.] {
            let at = d + (i - (n - 1.) / 2.) * step;
            b.place_r(&SHELL, Mat::PAINT, at, x + s * 0.36, f + 0.43, 1., 1., 1., color, -s * PI / 2., 0., 0.);
        }
    }
    let bar = |d: f64, x: f64, y: f64, w: f64, h: f64, l: f64| b.box_(Mat::STEEL, d, x, f + y, w, h, l, TUBE);
    for s in [-1., 1.] {
        bar(d, x + s * 0.36, 0.385, 0.05, 0.05, half * 2.);
        bar(d, x + s * 0.1, 0.385, 0.05, 0.05, half * 2.);
        for o in [-1., 1.] {
            bar(d + o * (half - 0.22), x + s * 0.4, 0.19, 0.05, 0.38, 0.05);
        }
    }
    bar(d, x, 0.93, 0.055, 0.055, half * 2.);
    for o in [-1., 1.] {
        bar(d + o * half, x, 0.66, 0.055, 0.55, 0.055);
        bar(d + o * (half - 0.22), x, 0.04, 0.86, 0.05, 0.05);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.7, half * 2. + 0.5, 0., 0xffffff, -PI / 2.);
}

/// Eight-sided prism of height 1 and corner radius 1, with flat faces. U runs
/// once around the sides and V up. The underside is left out.
fn prism(top: f64) -> Arc<Geometry> {
    let at = |k: u32, r: f64| {
        let t = (k as f64 + 0.5) * PI / 4.;
        [r * js::sin(t), r * js::cos(t)]
    };
    let (mut p, mut uv, mut index) = (vec![], vec![], vec![]);
    for k in 0..8 {
        let n = 4 * k;
        for (j, y, r) in [(k, -0.5, 1.), (k + 1, -0.5, 1.), (k + 1, 0.5, top), (k, 0.5, top)] {
            let [x, z] = at(j, r);
            p.extend([x, y, z]);
            uv.extend([j as f64 / 8., y + 0.5]);
        }
        index.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    let lid = 32;
    for k in 0..8 {
        let [x, z] = at(k, top);
        p.extend([x, 0.5, z]);
        uv.extend([0., 1.]);
    }
    for k in 1..7 {
        index.extend([lid, lid + k, lid + k + 1]);
    }
    Arc::new(
        Geometry::from_lists(&index.iter().map(|&i: &u32| i as usize).collect::<Vec<_>>(), &p, None, Some(&uv), None)
            .compute_vertex_normals()
            .bound(),
    )
}
pub static EIGHT: LazyLock<Arc<Geometry>> = LazyLock::new(|| prism(1.));
static TAPER: LazyLock<Arc<Geometry>> = LazyLock::new(|| prism(0.62));

pub const STONE: Mat = mat("stone-post");
pub const FAN: Mat = mat("slat-fan");
pub const FRET: Mat = mat("post-fret");
struct Installed<const KIND: u8>;
/// Install the surfaces that the columns of one station need.
pub fn seat_materials(kit: &Surfaces, seats: &Seats) {
    if seats.octagon {
        carved_stone(kit);
    }
    if seats.fan > 0. {
        kit.memo.peek(|| {
            fan_material(kit);
            Installed::<1>
        });
    }
    if !seats.fret.is_empty() {
        kit.memo.peek(|| {
            fret_material(kit);
            Installed::<4>
        });
    }
    match seats.spiral {
        Some(Spiral::Steps) => {
            kit.memo.peek(|| {
                spiral_material(kit, "post-steps", 36, 16, false, |i, j| if (i + j) % 18 < 1 { "#b9764e" } else { "#d6d7a2" });
                Installed::<2>
            });
        }
        Some(Spiral::Bands) => {
            kit.memo.peek(|| {
                spiral_material(kit, "post-bands", 48, 20, true, |i, j| if (i + j * 2) % 12 < 6 { "#6f6c68" } else { "#aaa59d" });
                Installed::<3>
            });
        }
        None => {}
    }
}
/// One sheet goes once around the column and from its foot to its head.
/// Daehwa: yellow-green tiles with brown ones in steps. Express Bus Terminal:
/// grey bands of narrow stone, where every other upright row starts half a
/// stone higher. Tile sizes are estimates.
fn spiral_material(kit: &Surfaces, name: &str, columns: u32, rows: u32, bonded: bool, tone: impl Fn(u32, u32) -> &'static str) {
    let map = canvas_map(columns as f64 * 16., rows as f64 * 32., |c, w, h| {
        c.set_fill_style(css("#55534c"));
        c.fill_rect(0., 0., w, h);
        // The top row of the canvas is the head of the column.
        for i in 0..columns {
            for j in 0..rows {
                c.set_fill_style(css(tone(i, j)));
                let (x, y) = (i as f64 * 16., h - (j + 1) as f64 * 32.);
                c.fill_rect(x + 1., y + 1., 14., 30.);
                if !bonded || i % 2 == 0 {
                    continue;
                }
                c.set_fill_style(css("#55534c"));
                c.fill_rect(x, y - 16., 16., 32.);
                c.set_fill_style(css(tone(i + 1, j)));
                c.fill_rect(x + 1., y - 15., 14., 30.);
                if j == 0 {
                    c.set_fill_style(css(tone(i + 1, 11)));
                    c.fill_rect(x + 1., h - 15., 14., 15.);
                }
            }
        }
    });
    kit.set(name, Material { map: Some(Arc::new(map)), roughness: 0.34, ..Material::standard() });
}
/// Dongguk University: a meander in light relief on the brown tiles.
fn fret_material(kit: &Surfaces) {
    let map = canvas_map(1536., 128., |c, w, h| {
        c.set_fill_style(css("#8a7862"));
        c.fill_rect(0., 0., w, h);
        c.set_stroke_style(css("#3b3029"));
        c.set_line_width(2.);
        let stroke = |x: f64, points: &[[f64; 2]]| {
            c.begin_path();
            c.move_to(x + points[0][0], points[0][1]);
            for [u, v] in &points[1..] {
                c.line_to(x + u, *v);
            }
            c.stroke();
        };
        for x in js::upto(0., w, 24.) {
            stroke(x, &[[0., 0.], [0., h]]);
        }
        c.set_stroke_style(css("#ffffff"));
        c.set_line_width(11.);
        c.set_line_join(Join::Miter);
        for x in js::upto(0., w, 192.) {
            stroke(x, &[[0., 118.], [70., 118.], [70., 42.], [28., 42.], [28., 78.]]);
            stroke(x, &[[0., 10.], [112., 10.], [112., 118.], [192., 118.]]);
            stroke(x, &[[112., 42.], [166., 42.], [166., 82.]]);
            stroke(x, &[[112., 10.], [192., 10.]]);
        }
    });
    kit.set("post-fret", Material { map: Some(Arc::new(map)), roughness: 0.5, ..Material::standard() });
}
/// Hansung University: aluminium slats spread around every column under the
/// open ceiling void, tied by three hoops.
fn fan_material(kit: &Surfaces) {
    let map = canvas_map(512., 512., |c, w, _| {
        let m = w / 2.;
        c.clear_rect(0., 0., w, w);
        c.set_fill_style(css("#4b453d"));
        c.begin_path();
        c.arc(m, m, m - 2., 0., PI * 2.);
        c.fill();
        c.set_stroke_style(css("#d6cfbf"));
        for k in 0..48 {
            let t = PI * 2. * k as f64 / 48.;
            // Slats keep their width, so the dark gaps open outwards.
            c.set_line_width(11.);
            c.begin_path();
            c.move_to(m + 80. * js::cos(t), m + 80. * js::sin(t));
            c.line_to(m + (m - 6.) * js::cos(t), m + (m - 6.) * js::sin(t));
            c.stroke();
        }
        c.set_stroke_style(css("#e4dfd2"));
        c.set_line_width(7.);
        for r in [104., 178., m - 7.] {
            c.begin_path();
            c.arc(m, m, r, 0., PI * 2.);
            c.stroke();
        }
    });
    kit.set("slat-fan", Material { map: Some(Arc::new(map)), alpha_test: 0.5, roughness: 0.6, ..Material::standard() });
}
/// One dressed block to a face and eleven courses to a column.
fn stone_material(kit: &Surfaces) {
    let mut map = canvas_map(256., 128., |c, w, h| {
        c.set_fill_style(css("#3f3d3a"));
        c.fill_rect(0., 0., w, h);
        c.set_fill_style(css("#d9d8d4"));
        c.fill_rect(5., 4., w - 10., h - 8.);
        let rng = random(327.);
        let grain = ["#4443", "#fff3"].map(css);
        for n in 0..1500 {
            c.set_fill_style(grain[n % 2]);
            let (x, y) = (5. + rng.next() * (w - 14.), 4. + rng.next() * (h - 11.));
            c.fill_rect(x, y, 2.5, 2.5);
        }
    })
    .repeating();
    map.repeat = v2(8., 11.);
    kit.set("stone-post", Material { map: Some(Arc::new(map)), roughness: 0.62, ..Material::standard() });
}
pub const STONE_RADIUS: f64 = 0.51;
/// Gyeongbokgung: eight-sided stone column below a wide cream board.
pub fn stone_column(b: &Batch, d: f64, x: f64, f: f64, top: f64, color: u32) {
    stone_shaft(b, d, x, f, top, color);
    b.box_(Mat::PAINT, d, x, top - 0.07, 1.5, 0.1, 1.5, 0xcdc9ae);
}
/// The column alone, as it stands in the ticket hall (#18880, #26317).
pub fn stone_shaft(b: &Batch, d: f64, x: f64, f: f64, top: f64, color: u32) {
    carved_stone(&b.kit);
    let r = STONE_RADIUS / js::cos(PI / 8.);
    b.place(&EIGHT, STONE, d, x, (f + top) / 2., r, top - f, r, color);
    b.place(&EIGHT, Mat::STEEL, d, x, f + 0.045, r + 0.012, 0.09, r + 0.012, 0xa9a79f);
}
fn carved_stone(kit: &Surfaces) {
    kit.memo.peek(|| {
        stone_material(kit);
        Installed::<0>
    });
}
/// Gyeongbokgung: eight-sided stone seat with a timber rim and backrest.
pub fn octagon_bench(b: &Batch, d: f64, x: f64, f: f64) {
    let ring = |shape: &Arc<Geometry>, key: Mat, y: f64, r: f64, h: f64, c: u32| b.place(shape, key, d, x, f + y, r, h, r, c);
    ring(&EIGHT, Mat::STEEL, 0.04, 0.86, 0.08, 0x9b9d9e);
    ring(&EIGHT, Mat::BASE, 0.22, 0.84, 0.28, 0xd9d5ca);
    ring(&EIGHT, Mat::PAINT, 0.4, 1.06, 0.08, 0x6b3123);
    ring(&EIGHT, Mat::BASE, 0.442, 0.84, 0.012, 0xd9cfb8);
    ring(&TAPER, Mat::PAINT, 0.66, 0.46, 0.42, 0x6b3123);
    b.pole(Mat::STEEL, d, x, f + 1.5, 0.035, 1.3, 0xb9bcbd);
}

/// Gyeongbokgung: a granite rider on horseback on a stepped plinth in the middle
/// of the island, side on to both tracks (26200, 27195). Its shape follows an old
/// pottery rider with a cup on the rump of the horse. Sizes and the place along
/// the platform are estimates.
pub fn horse_rider(b: &Batch, d: f64, x: f64, f: f64) {
    const GRANITE: u32 = 0xa9a49a;
    let lump = |at: f64, y: f64, [w, h, l]: [f64; 3]| b.place(&BALL, Mat::BASE, at, x, f + y, w, h, l, GRANITE);
    // Ends as [along, across, height] from the middle of the plinth.
    let limb = |from: [f64; 3], to: [f64; 3], r: f64| {
        let at = |[along, across, y]: [f64; 3]| b.coord(d + along, x + across, f + y);
        b.rod(Mat::BASE, at(from), at(to), r, GRANITE, 0.);
    };
    b.box_(Mat::BASE, d, x, f + 0.09, 0.84, 0.18, 1.75, 0x8f8b83);
    b.box_(Mat::BASE, d, x, f + 0.39, 0.62, 0.42, 1.46, GRANITE);
    for along in [-0.42, 0.42] {
        for across in [-0.15, 0.15] {
            limb([along, across, 0.6], [along, across, 1.14], 0.075);
        }
    }
    lump(d, 1.24, [0.52, 0.54, 1.28]);
    // Neck, head, ears and the tail.
    limb([0.45, 0., 1.3], [0.72, 0., 1.72], 0.14);
    lump(d + 0.86, 1.73, [0.25, 0.27, 0.5]);
    for across in [-0.07, 0.07] {
        limb([0.74, across, 1.83], [0.72, across, 1.98], 0.03);
    }
    limb([-0.6, 0., 1.4], [-0.95, 0., 1.66], 0.07);
    // The spout at the breast and the cup behind the saddle.
    limb([0.55, 0., 1.18], [0.98, 0., 1.52], 0.06);
    limb([-0.42, 0., 1.42], [-0.6, 0., 1.82], 0.1);
    lump(d - 0.6, 1.83, [0.27, 0.09, 0.27]);
    // The rider: body, head, pointed cap, legs and arms to the reins.
    limb([-0.04, 0., 1.44], [-0.02, 0., 1.98], 0.15);
    lump(d - 0.02, 2.13, [0.25, 0.27, 0.25]);
    lump(d - 0.02, 2.29, [0.17, 0.2, 0.22]);
    for side in [-1., 1.] {
        limb([-0.04, side * 0.14, 1.5], [0.16, side * 0.29, 1.34], 0.08);
        limb([0.16, side * 0.29, 1.34], [0.12, side * 0.29, 0.98], 0.065);
        limb([-0.02, side * 0.17, 1.9], [0.34, side * 0.12, 1.6], 0.055);
    }
}

/// Stations of lines 3 and 4 whose benches are plain timber slabs without a
/// back, by colour. Read from the platform photographs.
pub fn slab_seat(route: &str, id: &str) -> Option<u32> {
    Some(match station_key(route, id) {
        ("K3", "309") => 0xa86a3a,
        ("K3", "310" | "312" | "313" | "318") => 0xb0703c,
        ("K3", "311" | "317") => 0xc08a4c,
        ("K3", "314") => 0x5b3d2e,
        ("K3", "315") => 0x8a4a34,
        ("K3", "316") => 0x8d4630,
        ("K3", "329") => 0xb07a45,
        ("K3", "349") => 0x6a4632,
        ("K4", "415") => 0x9a7446,
        ("K4", "416") => 0x6a4634,
        ("K4", "421") => 0xc3c7c9,
        ("K4", "423") => 0x7a4f30,
        ("K4", "433") => 0x8a4f30,
        // Singil Oncheon: a grey plank on thin metal legs (6698, 6693).
        ("K4", "454") if !WEB_LOOK => 0x6f7263,
        ("K4", "437" | "441") => 0xb98a55,
        ("K4", "438") => 0xb87f45,
        ("K4", "439") => 0xb9673a,
        ("K4", "446") => 0xc0632c,
        ("K4", "447") => 0xb98a52,
        ("K4", "449") => 0x7c4430,
        ("K4", "453") => 0xb9552f,
        ("K4", "456") => 0x9a5a3a,
        _ => return None,
    })
}

/// Benches with a frame of their own, read from the photographs in
/// docs/seoul-line34-platforms.md. Sizes are estimates.
#[derive(Clone, Copy)]
enum Frame {
    /// Slab between flat steel loops: how many, and their height above the seat.
    Loop(f64, f64),
    /// Planks between two granite blocks.
    Stone,
    /// Slatted seat and back between cast ends.
    Iron,
    /// Plank on two log trestles.
    Logs,
    /// One sheet bent down to the floor at both ends.
    Fold,
    /// Cross slats on a steel rail.
    Slats,
    /// Two grey boxes.
    Cubes,
    /// A long stone shelf along the wall.
    Ledge,
    /// Timber top on one wooden box.
    Box,
    /// Granite slabs on a low settle that runs along the wall.
    Steps,
    /// Church pew: varnished seat and back between solid ends.
    Pew,
    /// One thick plank on two short steel feet.
    Plank,
}
/// The seat and its frame, by colour.
fn frame(station: (&str, &str)) -> Option<(Frame, u32, u32)> {
    if station.0.starts_with("K2") {
        return line_two(station).filter(|_| !WEB_LOOK);
    }
    Some(match station {
        ("K4", "405") => (Frame::Loop(2., 0.09), 0xa06a42, 0x9da1a3),
        ("K4", "406") => (Frame::Loop(2., 0.09), 0xb0885a, 0x9da1a3),
        ("K4", "408") => (Frame::Loop(2., 0.09), 0xb88f60, 0x9da1a3),
        ("K4", "418") => (Frame::Loop(2., 0.2), 0xc4c4c2, 0xcfcfcd),
        ("K4", "427") => (Frame::Loop(3., 0.24), 0xd8d8d4, 0x6d7072),
        ("K4", "434") => (Frame::Loop(2., 0.24), 0xa8a9a8, 0x7c8082),
        ("K3", "343") => (Frame::Stone, 0x9c7448, 0xa9a8a0),
        ("K3", "344") => (Frame::Stone, 0x9a6e42, 0xc3c0b6),
        ("K4", "409") => (Frame::Stone, 0x7d4430, 0x8b857a),
        ("K3", "341") => (Frame::Iron, 0x8e3b32, 0x2a2422),
        ("K3", "346") => (Frame::Iron, 0x33363a, 0x4d4335),
        ("K3", "348") => (Frame::Iron, 0xa8562a, 0x9da1a3),
        ("K4", "410") => (Frame::Logs, 0xc0853f, 0xa8632c),
        ("K4", "450") => (Frame::Box, 0x8a6248, 0xc7a988),
        ("K4", "422") => (Frame::Fold, 0xb0622f, 0xb0622f),
        ("K3", "347") => (Frame::Slats, 0x94602f, 0x8f9395),
        ("K4", "420") => (Frame::Steps, 0x3a3a3d, 0x232326),
        ("K4", "436") => (Frame::Ledge, 0xb3b3b0, 0x3a3b3d),
        ("K3", "352") => (Frame::Cubes, 0xb4b6b3, 0x7d807e),
        ("K3", "351") => (Frame::Cubes, 0xb7b2a8, 0x837e76),
        ("K3", "350") => (Frame::Cubes, 0xc4bfb4, 0x8b867c),
        // Bare steel at Gwanghwamun (35109). Then the timber of the Hanam extension:
        // 18782 and 54099, 42912, 42910, 42908, 7145 and 42907.
        ("K5" | "K5M", "533") if !WEB_LOOK => (Frame::Loop(2., 0.09), 0xb9bcbd, 0x7d8082),
        ("K5", "554") if !WEB_LOOK => (Frame::Loop(2., 0.2), 0xa05f38, 0xa5a9ab),
        ("K5", "555") if !WEB_LOOK => (Frame::Loop(4., 0.2), 0xb98a55, 0xa5a9ab),
        ("K5", "556") if !WEB_LOOK => (Frame::Loop(4., 0.2), 0x6a3428, 0xa5a9ab),
        ("K5", "557") if !WEB_LOOK => (Frame::Loop(4., 0.2), 0x8c4a2c, 0xa5a9ab),
        ("K5", "558") if !WEB_LOOK => (Frame::Loop(4., 0.2), 0x8f4a2e, 0xa5a9ab),
        _ => return None,
    })
}
/// Line 2 below the ground, by photograph.
fn line_two(station: (&str, &str)) -> Option<(Frame, u32, u32)> {
    Some(match station {
        // 34930, 35125, 34854
        ("K2", "207" | "224" | "235") => (Frame::Loop(2., 0.18), 0xc6c7c5, 0x8d9296),
        // 34968, 765
        ("K2", "217") => (Frame::Loop(2., 0.18), 0xbfc0be, 0xc3c5c2),
        // 35373
        ("K2", "208") => (Frame::Loop(2., 0.22), 0x8d959b, 0x555b61),
        // 18749
        ("K2", "225") => (Frame::Loop(3., 0.2), 0x5d6063, 0x8a8f92),
        // 34767, 5604
        ("K2", "226") => (Frame::Plank, 0xa5602c, 0x6d7173),
        // 35051
        ("K2", "228") => (Frame::Loop(2., 0.03), 0x595b5f, 0xa7abad),
        // 35052
        ("K2", "229") => (Frame::Loop(2., 0.2), 0xcfd1d0, 0x8d9296),
        // 35275
        ("K2", "242") => (Frame::Plank, 0xc9c7ba, 0x2d2c2b),
        // 35269
        ("K2D", "234-1") => (Frame::Pew, 0x9c5529, 0x8c4a24),
        _ => return None,
    })
}
/// Walls with moulded seats also carry a bench of another make. Which bay it
/// stands in is an estimate: here the outer ones (#35245, #35258, #35276,
/// #35046, #30959). Suyu has slatted timber seats besides the black stone (#3443, #5892).
pub fn outer_seat(b: &Batch, station: (&str, &str), d: f64, x: f64, s: f64, f: f64) -> bool {
    let look = match station {
        ("K3", "325") => (Frame::Pew, 0xa8642c, 0x9a5826),
        ("K3", "336") => (Frame::Loop(3., 0.18), 0x9a9896, 0xbfc3c7),
        ("K4", "414") => (Frame::Slats, 0x9a5a34, 0x3a3d3f),
        ("K4", "420") => (Frame::Plank, 0xb9783a, 0x9b9c9a),
        ("K4", "428") => (Frame::Loop(2., 0.18), 0x9a9694, 0xbfc3c7),
        ("K4", "429") => (Frame::Loop(4., 0.24), 0xe4e3de, 0x5c5f62),
        _ => return false,
    };
    framed_seat(b, look, d, x, s, f);
    true
}
fn framed_seat(b: &Batch, (kind, seat, frame): (Frame, u32, u32), d: f64, x: f64, s: f64, f: f64) {
    let mut long = 1.9;
    match kind {
        Frame::Loop(arms, rise) => {
            let top = 0.45 + rise;
            b.box_(Mat::PAINT, d, x, f + 0.42, 0.44, 0.05, long - 0.1, seat);
            b.box_(Mat::STEEL, d, x, f + 0.375, 0.36, 0.04, long - 0.1, frame);
            for i in js::range(0., arms) {
                let at = d + (i / (arms - 1.) - 0.5) * long;
                let end = i == 0. || i == arms - 1.;
                let from = if end { 0. } else { 0.44 };
                b.box_(Mat::STEEL, at, x, f + top, 0.5, 0.03, 0.08, frame);
                for q in [-0.235, 0.235] {
                    b.box_(Mat::STEEL, at, x + q, f + (from + top) / 2., 0.03, top - from, 0.08, frame);
                }
                if end {
                    b.box_(Mat::STEEL, at, x, f + 0.015, 0.5, 0.03, 0.08, frame);
                }
            }
        }
        Frame::Stone => {
            long = 2.1;
            for q in [-0.13, 0.13] {
                b.box_(Mat::PAINT, d, x + q, f + 0.4, 0.24, 0.09, 1.5, seat);
            }
            for q in [-0.92, 0.92] {
                b.box_(Mat::BASE, d + q, x, f + 0.24, 0.52, 0.48, 0.36, frame);
            }
        }
        Frame::Iron => {
            for q in [-0.18, -0.06, 0.06, 0.18] {
                b.box_(Mat::PAINT, d, x - s * q, f + 0.43, 0.095, 0.035, 1.7, seat);
            }
            for (q, y) in [(0.25, 0.54), (0.275, 0.66), (0.3, 0.78), (0.325, 0.9)] {
                b.box_(Mat::PAINT, d, x + s * q, f + y, 0.03, 0.095, 1.7, seat);
            }
            for q in [-0.83, 0.83] {
                b.box_(Mat::STEEL, d + q, x - s * 0.21, f + 0.32, 0.05, 0.64, 0.05, frame);
                b.box_(Mat::STEEL, d + q, x + s * 0.26, f + 0.46, 0.05, 0.92, 0.05, frame);
                b.box_(Mat::STEEL, d + q, x, f + 0.64, 0.5, 0.04, 0.06, frame);
                b.box_(Mat::STEEL, d + q, x, f + 0.39, 0.44, 0.05, 0.05, frame);
            }
        }
        Frame::Logs => {
            b.box_(Mat::PAINT, d, x, f + 0.43, 0.46, 0.09, long, seat);
            for q in [-0.55, 0.55] {
                b.box_(Mat::PAINT, d + q, x, f + 0.1, 0.62, 0.2, 0.2, frame);
                b.box_(Mat::PAINT, d + q, x, f + 0.29, 0.3, 0.19, 0.18, frame);
            }
        }
        Frame::Box => {
            for q in [-0.15, 0., 0.15] {
                b.box_(Mat::PAINT, d, x + q, f + 0.42, 0.135, 0.05, long, seat);
            }
            b.box_(Mat::PAINT, d, x, f + 0.2, 0.4, 0.39, 0.95, frame);
            b.box_(Mat::PAINT, d, x, f + 0.025, 0.44, 0.05, 1., seat);
        }
        Frame::Fold => {
            b.box_(Mat::PAINT, d, x, f + 0.43, 0.46, 0.045, long, seat);
            for q in [-0.94, 0.94] {
                b.box_(Mat::PAINT, d + q, x, f + 0.21, 0.46, 0.41, 0.045, seat);
            }
        }
        Frame::Slats => {
            for i in js::range(0., 12.) {
                let o = i - 5.5;
                b.box_(Mat::PAINT, d + o * 0.158, x, f + 0.41 + 0.0011 * (o * o), 0.5, 0.05, 0.11, seat);
            }
            b.box_(Mat::STEEL, d, x, f + 0.35, 0.1, 0.05, 1.8, frame);
            for q in [-0.62, 0.62] {
                b.box_(Mat::STEEL, d + q, x, f + 0.17, 0.3, 0.34, 0.05, frame);
            }
        }
        Frame::Steps => {
            long = 4.4;
            b.box_(Mat::STEEL, d, x + s * 0.24, f + 0.19, 0.42, 0.38, long, frame);
            for q in [-1.44, 0., 1.44] {
                b.box_(Mat::STEEL, d + q, x + s * 0.17, f + 0.41, 0.52, 0.06, 1.02, seat);
            }
        }
        Frame::Ledge => {
            long = 5.2;
            b.box_(Mat::PAINT, d, x + s * 0.12, f + 0.4, 0.5, 0.1, long, seat);
            b.box_(Mat::PAINT, d, x + s * 0.18, f + 0.23, 0.36, 0.24, long - 0.06, seat);
            b.box_(Mat::RUBBER, d, x + s * 0.2, f + 0.055, 0.32, 0.11, long - 0.06, frame);
        }
        Frame::Pew => {
            b.box_(Mat::PAINT, d, x - s * 0.03, f + 0.43, 0.46, 0.04, long - 0.08, seat);
            b.box_(Mat::PAINT, d, x + s * 0.21, f + 0.7, 0.04, 0.5, long - 0.08, seat);
            b.box_(Mat::PAINT, d, x + s * 0.2, f + 0.97, 0.08, 0.05, long - 0.08, frame);
            for q in [-0.93, 0.93] {
                b.box_(Mat::PAINT, d + q, x - s * 0.02, f + 0.32, 0.52, 0.64, 0.055, frame);
                b.box_(Mat::PAINT, d + q, x + s * 0.18, f + 0.81, 0.14, 0.38, 0.055, frame);
            }
        }
        Frame::Plank => {
            b.box_(Mat::PAINT, d, x, f + 0.42, 0.48, 0.09, long + 0.2, seat);
            for q in [-0.78, 0.78] {
                b.box_(Mat::STEEL, d + q, x, f + 0.19, 0.3, 0.38, 0.1, frame);
            }
        }
        Frame::Cubes => {
            for q in [-0.48, 0.48] {
                b.box_(Mat::PAINT, d + q, x, f + 0.21, 0.42, 0.42, 0.9, seat);
                b.box_(Mat::RUBBER, d + q, x, f + 0.425, 0.05, 0.012, 0.6, frame);
            }
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.25, long + 1.1, 0., 0xffffff, -PI / 2.);
}

/// Wall benches that are neither moulded seats nor timber slabs.
enum WallSeat {
    /// White slabs between bent steel arms beside white stone blocks.
    Arms,
    /// A long black granite settle.
    Granite,
    /// Moulded seats on a low ledge at the windows of the raised platforms.
    Window([u32; 6]),
}
fn wall_seats((route, id): (&str, &str)) -> Option<WallSeat> {
    const GREEN: u32 = 0x2f8a55;
    const RED: u32 = 0xb63a34;
    if route != "K4" {
        return None;
    }
    Some(match id {
        "411" => WallSeat::Window([GREEN, RED, GREEN, RED, 0x2c62a8, 0x2c62a8]),
        "412" => WallSeat::Window([0x2f9a55, 0x2f9a55, 0xc0342f, 0xc0342f, 0xe3b521, 0xe3b521]),
        "413" => WallSeat::Arms,
        "414" => WallSeat::Granite,
        _ => return None,
    })
}
/// The church pew of the outer stations, in a brown of its own.
pub fn pew(b: &Batch, d: f64, x: f64, s: f64, f: f64, seat: u32, ends: u32) {
    framed_seat(b, (Frame::Pew, seat, ends), d, x, s, f);
}
pub fn window_seat(station: (&str, &str)) -> bool {
    matches!(wall_seats(station), Some(WallSeat::Window(_)))
}
/// `s` points from the seat to the wall behind it. False where the station
/// has none.
pub fn wall_seat(b: &Batch, station: (&str, &str), d: f64, x: f64, s: f64, f: f64) -> bool {
    const TUBE: u32 = 0x6d7274;
    if let Some(framed) = frame(station) {
        framed_seat(b, framed, d, x, s, f);
        return true;
    }
    let Some(kind) = wall_seats(station) else { return false };
    let shade = |width: f64, length: f64| b.face(Mat::SHADOW, d, x, f + 0.03, width, length, 0., 0xffffff, -PI / 2.);
    match kind {
        WallSeat::Window(row) => {
            let count = row.len() as f64;
            b.box_(Mat::BASE, d, x, f + 0.17, 0.46, 0.34, count * 0.52 + 0.1, 0xc3bfb4);
            for (i, color) in row.into_iter().enumerate() {
                let at = d + (i as f64 - (count - 1.) / 2.) * 0.52;
                b.box_(Mat::STEEL, at, x, f + 0.365, 0.09, 0.06, 0.09, 0x4c4f52);
                b.place_r(&SHELL, Mat::PAINT, at, x, f + 0.41, 1., 1., 1., color, -s * PI / 2., 0., 0.);
            }
            shade(1.2, count * 0.52 + 0.7);
            return true;
        }
        WallSeat::Granite => {
            b.box_(Mat::STEEL, d, x, f + 0.2, 0.48, 0.4, 2.88, 0x33373a);
            // The polished top catches the light of the ceiling.
            b.box_(Mat::BASE, d, x, f + 0.41, 0.52, 0.03, 2.92, 0x5a5e61);
            b.box_(Mat::STEEL, d, x + s * 0.23, f + 0.66, 0.05, 0.5, 2.9, 0x3d4144);
            for o in [-1.42, -0.71, 0., 0.71, 1.42] {
                b.box_(Mat::STEEL, d + o, x - s * 0.02, f + 0.45, 0.44, 0.06, 0.05, 0x1b1d1f);
            }
        }
        WallSeat::Arms => {
            b.box_(Mat::BASE, d - 1., x, f + 0.42, 0.44, 0.05, 1.8, 0xe2e2de);
            for (o, end) in [(-1.9, true), (-1.3, false), (-0.7, false), (-0.1, true)] {
                b.box_(Mat::STEEL, d + o, x, f + 0.68, 0.46, 0.05, 0.05, TUBE);
                for q in [-0.22, 0.22] {
                    let (y, h) = if end { (0.34, 0.68) } else { (0.55, 0.26) };
                    b.box_(Mat::STEEL, d + o, x + q, f + y, 0.05, h, 0.05, TUBE);
                }
                if end {
                    b.box_(Mat::STEEL, d + o, x, f + 0.025, 0.46, 0.05, 0.05, TUBE);
                }
            }
            for (o, l) in [(0.65, 0.8), (1.95, 1.4)] {
                b.box_(Mat::BASE, d + o, x, f + 0.24, 0.5, 0.42, l, 0xe6e4df);
                b.box_(Mat::RUBBER, d + o, x, f + 0.015, 0.46, 0.03, l - 0.06, 0x3a3c3d);
            }
            b.box_(Mat::RUBBER, d + 1.15, x, f + 0.2, 0.42, 0.34, 0.2, 0x3a3d3f);
        }
    }
    shade(1.4, 5.);
    true
}
