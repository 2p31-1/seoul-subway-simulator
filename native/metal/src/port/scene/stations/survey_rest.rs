//! Finishes left over from a comparison of colours with photographs: the
//! diagonal floor of Samgakji (Line 4), the glazed bricks of Hanyang
//! University (Line 2) and the height of the glass dome of Jinjeop (Line 4).
use crate::canvas::{Pen, canvas_map, css, hex};
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::geometry::{Batch, P3, Sweep, WHITE, random};
use std::sync::Arc;

/// Side of a floor slab, measured along the track across its corners.
const SLAB: f64 = 0.6;
/// The pattern repeats after one brown slab and three grey ones.
const LATTICE: f64 = SLAB * 4.;
/// From the platform edge to the inner side of the yellow studs.
const STUDS: f64 = 0.96;
const PIXELS: f64 = 1024.;

fn shade(color: u32, by: f64) -> u32 {
    let part = |shift: u32| js::round(((color >> shift & 255) as f64 * by).clamp(0., 255.)) as u32;
    part(16) << 16 | part(8) << 8 | part(0)
}
/// Slabs laid at 45 degrees. Every fourth row is brown both ways, so that the
/// brown rows cross and leave large grey diamonds (28590, 29230, 26055, 30959,
/// 30960). The count of grey slabs between them was read from 29230 and 30960.
fn lattice(p: &Pen, w: f64, h: f64) {
    let rng = random(428.);
    let tones: Vec<f64> = (0..64).map(|_| 0.955 + 0.09 * rng.next()).collect();
    p.set_fill_style(css("#7f786e"));
    p.fill_rect(0., 0., w, h);
    let half = w / 8.;
    for i in -9..=9_i32 {
        for j in -9..=9_i32 {
            let (x, y) = ((i + j) as f64 * half, (i - j) as f64 * half);
            if x < -half || x > w + half || y < -half || y > h + half {
                continue;
            }
            let brown = i.rem_euclid(4) == 0 || j.rem_euclid(4) == 0;
            // A slab across the seam has the same tone on both sides.
            let tone = tones[((i + j).rem_euclid(8) * 8 + (i - j).rem_euclid(8)) as usize];
            p.set_fill_style(hex(shade(if brown { 0xab927e } else { 0xafaaa1 }, tone)));
            let r = half - 1.6;
            p.begin_path();
            p.move_to(x - r, y);
            p.line_to(x, y - r);
            p.line_to(x + r, y);
            p.line_to(x, y + r);
            p.fill();
        }
    }
    // Grain of the granite.
    for k in 0..9000 {
        p.set_fill_style(css(if k % 2 == 0 { "#ffffff1c" } else { "#2a24201c" }));
        p.fill_rect(js::floor(rng.next() * (w - 2.)), js::floor(rng.next() * (h - 2.)), 2., 2.);
    }
}
/// Floor of a side platform at Samgakji between the yellow studs and the wall.
/// `wall` is -1 for a wall at `left` and 1 for one at `right`. `pit` is an opening
/// in the floor. Where the rows start along the track is an estimate.
#[allow(clippy::too_many_arguments)]
pub fn floor(
    b: &Batch,
    line: &str,
    stop: &str,
    [a, z]: [f64; 2],
    pit: Option<[f64; 2]>,
    [left, right]: [f64; 2],
    f: f64,
    centre: f64,
    light: &dyn Fn(f64, f64, f64) -> f64,
    wall: f64,
) {
    if WEB_LOOK || (line, stop) != ("K4", "428") || wall == 0. || right - left < 2. {
        return;
    }
    const NAME: &str = "diamond-paving";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(PIXELS, PIXELS, lattice).repeating();
        b.kit.set(NAME, Material { map: Some(Arc::new(map)), roughness: 0.38, polish: 0.55, ..Material::standard() });
    }
    // The brown rows cross on the inner side of the studs (29230).
    let h = f + 0.004;
    let (l, r) = if wall > 0. { (left + STUDS, right - 0.03) } else { (left + 0.03, right - STUDS) };
    let u_start = if wall > 0. { 0. } else { l - r };
    let pieces = pit.map_or_else(|| vec![[a, z]], |[from, to]| vec![[a, from], [to, z]]);
    for [a, z] in pieces {
        if z - a < 0.1 {
            continue;
        }
        let look = Sweep { lum: Some(light), uv_origin: centre, u_start, ..Default::default() };
        b.sweep_with(key, a, z, &[P3(l, h, 1.12), P3(r, h, 1.12)], WHITE, LATTICE, 1.55, look);
        // Small dark triangles on both sides of each crossing (29230, 26055).
        let (edge, inwards) = if wall > 0. { (l, 1.) } else { (r, -1.) };
        let first = centre + js::floor((a - centre) / LATTICE) * LATTICE;
        for d in js::upto(first, z, LATTICE) {
            for s in [-1., 1.] {
                let (from, to) = (d + s * SLAB / 2., d + s * (SLAB / 2. + 0.28));
                if js::min(from, to) < a || js::max(from, to) > z {
                    continue;
                }
                let at = |d: f64, x: f64| b.coord(d, edge + inwards * x, h + 0.002);
                let tip = at((from + to) / 2., 0.14);
                b.quad(Mat::BASE, at(from, 0.), at(to, 0.), tip, tip, 0x4a4642, 1.);
            }
        }
    }
}

/// Bricks of the platform walls at Hanyang University, on the scale of
/// `Tile::Glazed`: 1.92 m of twenty courses by ten bricks. Most are tan, with
/// pink and whitish ones between them (3143, 24480, 28935, 33527, 26092). The
/// shares were judged by eye, and their order is random.
pub fn campus_bricks(b: &Batch) -> Mat {
    const NAME: &str = "campus-bricks";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = Some(Arc::new(canvas_map(PIXELS, PIXELS, bricks).repeating()));
        b.kit.set(NAME, Material { map: map.clone(), bump_map: map, bump_scale: 0.008, roughness: 0.2, polish: 0.72, ..Material::standard() });
    }
    key
}
/// U is the height of the wall and V runs along it.
fn bricks(p: &Pen, w: f64, h: f64) {
    let rng = random(2093.);
    p.set_fill_style(css("#3d3833"));
    p.fill_rect(0., 0., w, h);
    let (course, long) = (w / 20., h / 10.);
    for i in 0..20 {
        let x = i as f64 * course;
        let row: Vec<u32> = (0..10)
            .map(|_| {
                let tone = match rng.next() {
                    r if r < 0.05 => 0xd3a581,
                    r if r < 0.21 => 0xdfb998,
                    r if r < 0.36 => 0xe4ddcc,
                    r if r < 0.5 => 0xd2b98c,
                    r if r < 0.75 => 0xe2cda6,
                    _ => 0xdbc296,
                };
                shade(tone, 0.965 + 0.06 * rng.next())
            })
            .collect();
        for j in 0..11 {
            // The brick across the seam is one brick.
            let y = (j as f64 - if i % 2 == 1 { 0.5 } else { 0. }) * long;
            p.set_fill_style(hex(row[j % 10]));
            p.fill_rect(x + 3.5, y + 3.5, course - 7., long - 7.);
            // The glaze is darker at the foot and catches the light at the head.
            p.set_fill_style(css("#5a3c2030"));
            p.fill_rect(x + 3.5, y + 3.5, 5., long - 7.);
            p.set_fill_style(css("#ffffff3a"));
            p.fill_rect(x + course - 6., y + 5., 2., long - 10.);
        }
    }
}

/// Top of the walls under the glass at Jinjeop above the floor of the hall. A
/// door in the far wall of 23526, taken as 2.1 m high, gives about 10.5 m.
const RIM: f64 = 10.5;
/// Rise of the glass above the walls (`DOME_RISE` of `line34_halls`), and what is
/// left between it and the street.
const COVER: f64 = 1.6 + 0.6;
/// The real dome stands above the street. The one here lies under it, so it rises
/// only as far as the ground allows. `own` is the height from the table and
/// `spare` the depth of the ground above a ceiling `room` metres high.
pub fn dome(id: &str, own: f64, room: f64, spare: Option<f64>) -> f64 {
    if WEB_LOOK || id != "405" {
        return own;
    }
    spare.map_or(own, |spare| js::max(own, js::min(RIM, room + spare - COVER)))
}
/// Where the column under the glass branches, above the floor: well above the
/// gallery in 23526 and 34305. `high` is the top of the walls.
pub fn fork(high: f64) -> f64 {
    if WEB_LOOK || high < 5. { 2.7 } else { high * 0.62 }
}
/// More dark slots over the taller walls, on the end walls as well (23526,
/// 34305, 37047). Their places are estimates.
pub fn slots(b: &Batch, [a, z]: [f64; 2], [left, right]: [f64; 2], [low, high]: [f64; 2]) {
    const SLOT: u32 = 0x2f3134;
    if WEB_LOOK || high - low < 2.5 {
        return;
    }
    let rows = js::floor((high - low - 0.6) / 1.5);
    let at = |i: usize, row: f64| low + 0.8 + row * 1.5 + ((i * 3 + row as usize * 2) % 5) as f64 * 0.12;
    for row in js::range(0., rows) {
        let shift = if row % 2. == 0. { 1.25 } else { 2.35 };
        for (i, d) in js::upto(a + shift, z - 0.5, 2.2).enumerate() {
            for (x, s) in [(left, 1.), (right, -1.)] {
                b.box_(Mat::PAINT, d, x + s * 0.008, at(i, row), 0.016, 0.6, 0.07, SLOT);
            }
        }
        for (i, x) in js::upto(left + shift, right - 0.5, 2.2).enumerate() {
            for (d, s) in [(a, 1.), (z, -1.)] {
                b.box_(Mat::PAINT, d + s * 0.008, x, at(i, row), 0.07, 0.6, 0.016, SLOT);
            }
        }
    }
}
