//! src/scene/stations/viaduct-fronts.ts
//!
//! Street sides of five stations on viaducts whose ticket hall lies below the
//! tracks: Guri, Dosim, Ungilsan, Geumgok and Gulbongsan. Cladding, columns and
//! entrances follow the street photographs in docs/seoul-station-survey.md.
//! Bay widths, depths and the side that carries the name are estimates. No
//! photograph shows where the large name stands at the last two.
use crate::course::Platform;
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, P, WHITE};
use crate::scene::signs::Signs;
use crate::scene::stations::house_parts::Spot;
use crate::scene::way::{gap_at, siding_at};

const BLUE: u32 = 0x2357a5;
const PALE: u32 = 0xe9eae7;
const STEEL: u32 = 0xc3c9ca;
const DARK: u32 = 0x26343c;
/// One side of a building. Its plan is mirrored with the running direction so
/// that both trains see the same one.
struct Pen<'a> {
    b: &'a Batch,
    half: f64,
    floor: f64,
    mid: f64,
    /// The edge of the deck.
    edge: f64,
    s: f64,
    land: &'a dyn Fn(f64, f64) -> f64,
}
/// Distance along the line from the middle of the platform, then outwards
/// from the edge of the deck, then height above the rail.
#[allow(clippy::too_many_arguments)]
impl Pen<'_> {
    fn d(&self, u: f64) -> f64 {
        self.mid + self.b.course.dir * u
    }
    fn x(&self, v: f64) -> f64 {
        self.edge + self.s * v
    }
    fn at(&self, [u, v, y]: Spot) -> Vector3 {
        self.b.coord(self.d(u), self.x(v), y)
    }
    fn ground(&self, u: f64, v: f64) -> f64 {
        (self.land)(self.d(u), self.x(v))
    }
    fn box_(&self, key: Mat, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32) {
        self.b.box_(key, self.d(u), self.x(v), y, deep, high, along, color);
    }
    /// Box standing on the ground. `low` and `high` count from there.
    fn stand(&self, key: Mat, u: f64, v: f64, low: f64, high: f64, along: f64, deep: f64, color: u32) {
        let base = self.ground(u, v);
        if high <= low {
            return;
        }
        // Carry the foot into sloping ground.
        let foot = if low > 0. { low } else { low - 0.5 };
        self.b.box_(key, self.d(u), self.x(v), base + (foot + high) / 2., deep, high - foot, along, color);
    }
    fn band(&self, key: Mat, from: f64, to: f64, line: &[[f64; 2]], color: u32) {
        let row: Vec<_> = line.iter().map(|&[v, y]| P(self.x(v), y)).collect();
        let (from, to) = (self.d(from), self.d(to));
        self.b.sweep(key, js::min(from, to), js::max(from, to), &row, color, 2., 8.);
    }
    fn rod(&self, p: Spot, q: Spot, r: f64, color: u32) {
        self.b.rod(Mat::BASE, self.at(p), self.at(q), r, color, if r < 0.1 { 1.8 * r } else { 0. });
    }
    fn quad(&self, color: u32, p: &[Spot; 4]) {
        let [e, f, g, h] = p.map(|p| self.at(p));
        self.b.quad(Mat::BASE, e, f, g, h, color, 2.);
    }
    fn column(&self, u: f64, v: f64, r: f64, top: f64, color: u32) {
        let base = self.ground(u, v) - 0.4;
        self.b.pole(Mat::BASE, self.d(u), self.x(v), (base + top) / 2., r, top - base, color);
    }
    fn sign(&self, key: Mat, u: f64, v: f64, y: f64, w: f64, h: f64) {
        self.b.face(key, self.d(u), self.x(v), y, w, h, self.s * HALF, WHITE, 0.);
    }
}
/// Glazed doors with frames and the blue strip over them.
fn entrance(p: &Pen, u: f64, v: f64, along: f64, high: f64, leaves: f64, strip: f64) {
    p.stand(Mat::GLASS, u, v, 0., high, along, 0.08, DARK);
    for i in js::range_to(0., leaves) {
        p.stand(Mat::STEEL, u - along / 2. + along * i / leaves, v + 0.06, 0., high, 0.09, 0.1, STEEL);
    }
    p.stand(Mat::STEEL, u, v + 0.06, 2.25, 2.33, along, 0.1, STEEL);
    if strip != 0. {
        p.stand(Mat::PAINT, u, v + 0.2, high + 0.05, high + 0.65, strip, 0.3, BLUE);
    }
}
/// Guri: grey panels between roundels, over a green covered footbridge
///  (25818, 27333, 27171).
fn guri(p: &Pen, labels: &Signs, named: bool) {
    let half = p.half;
    let f = p.floor;
    let panel = 0xcac9c4;
    let seam = 0xaaa9a4;
    let green = 0x2f9560;
    p.band(Mat::BASE, -half, half, &[[0.16, -2.7], [0.16, f + 1.02]], panel);
    for y in [-1.6, -0.4, 0.8] {
        p.band(Mat::BASE, -half, half, &[[0.172, y], [0.172, y + 0.05]], seam);
    }
    p.band(Mat::BASE, -half, half, &[[0.16, f + 3.5], [0.16, 6.7], [-0.3, 6.7]], panel);
    let n = js::round(2. * half / 8.);
    let step = 2. * half / n;
    for i in js::range_to(0., n) {
        let u = -half + i * step;
        p.box_(Mat::BASE, u, 0.2, (f + 4.5) / 2., 1.3, 0.34, 3.6, panel);
        p.rod([u, 0.3, 5.75], [u, 0.5, 5.75], 0.52, 0xb7b6b1);
        if i < n {
            p.box_(Mat::PAINT, u + step / 2., 0.1, f + 2.26, 0.09, 0.12, 2.4, 0xe0e3e2);
        }
    }
    if named {
        // Covered way hung along the wall, with square green panes.
        let from = 16.;
        let to = half - 4.;
        let foot = -3.7;
        p.band(Mat::BASE, from, to, &[[0.2, foot], [3.1, foot], [3.1, foot + 0.75], [2.9, foot + 0.75]], green);
        p.band(Mat::GLASS, from, to, &[[3., foot + 0.75], [3., -1.15]], 0x2e8d68);
        p.band(Mat::GLASS, from, to, &[[3., -1.15], [2.6, -0.5], [1.7, -0.1], [0.2, 0.05]], 0x77b39a);
        for y in [foot + 0.8, -2.2, -1.2] {
            p.band(Mat::BASE, from, to, &[[3.05, y], [3.05, y + 0.08]], PALE);
        }
        let m = js::round((to - from) / 2.4);
        let pitch = (to - from) / m;
        for i in js::range_to(0., m) {
            let u = from + i * pitch;
            p.box_(Mat::PAINT, u, 3.03, -2.05, 0.09, 0.1, 1.9, PALE);
            p.rod([u, 3., -1.15], [u, 1.7, -0.08], 0.045, PALE);
            if i % 6. == 3. {
                p.column(u, 2.3, 0.3, foot, 0xb9bab5);
            }
        }
        p.box_(Mat::PAINT, 34., 0.42, 0.95, 8.6, 0.2, 2.1, 0x4f8fd6);
        p.sign(labels.exterior, 34., 0.55, 0.95, 9.4, 1.88);
    }
    // White hall below the deck. A ticket hall that can be entered fills the
    // space from 0.3 m inside the edge of the deck, so only its skin stands here.
    p.stand(Mat::BASE, 0., -0.18, 0., 5., 44., 0.16, 0xe3e2dc);
    for y in [1.6, 3.2] {
        p.stand(Mat::BASE, 0., -0.09, y, y + 0.05, 44., 0.03, 0xb5b4ae);
    }
    entrance(p, -7., -0.04, 7.4, 3., 5., 0.);
    entrance(p, 7., -0.04, 7.4, 3., 5., 0.);
    p.stand(Mat::PAINT, 0., 0.1, 3.05, 3.7, 27., 0.3, 0x3f7cc4);
}
/// Dosim: a panelled shell swelling out under tall glazing, louvres beside a
///  glass lift and a round-columned hall (19032, 31793, 38009).
fn dosim(p: &Pen, labels: &Signs, named: bool) {
    let half = p.half;
    let f = p.floor;
    let shell = 0xdedcd6;
    let seam = 0xb3b0aa;
    let soffit = 0xdac9b8;
    p.band(Mat::BASE, -half, half, &[[0.1, f + 1.05], [1.1, f + 0.7], [1.25, f - 0.3], [0.9, -1.4]], shell);
    p.band(Mat::BASE, -half, half, &[[0.9, -1.4], [-0.28, -2.27]], 0xc9c3bb);
    for u in js::upto(-half + 3., half, 3.) {
        p.rod([u, 1.12, f + 0.68], [u, 1.27, f - 0.3], 0.02, seam);
        p.rod([u, 1.27, f - 0.3], [u, 0.92, -1.4], 0.02, seam);
    }
    // Roof edge thrown out over the street.
    p.band(Mat::BASE, -half, half, &[[2.7, 7.2], [0.05, 6.15]], soffit);
    p.band(Mat::BASE, -half, half, &[[2.7, 7.2], [2.75, 7.5]], 0x9c9a96);
    p.band(Mat::BASE, -half, half, &[[2.75, 7.5], [0.05, 6.75]], 0xb4b2ad);
    // Louvres over the middle of the forward half.
    for y in js::upto(f + 1.2, 6., 0.42) {
        p.band(Mat::PAINT, 20., 42., &[[0.5, y], [0.2, y + 0.16]], 0xcfd3d4);
    }
    for u in [20., 31., 42.] {
        p.box_(Mat::PAINT, u, 0.3, (f + 7.) / 2., 0.14, 0.3, 5., 0xbfc4c5);
    }
    p.column(46., 2.2, 1.5, 5.6, 0x8db7b0);
    for k in js::range(0., 8.) {
        let t = PI * k / 4.;
        let g = p.ground(46., 2.2);
        p.rod(
            [46. + 1.54 * js::cos(t), 2.2 + 1.54 * js::sin(t), g],
            [46. + 1.54 * js::cos(t), 2.2 + 1.54 * js::sin(t), 5.7],
            0.05,
            0x4d6d69,
        );
    }
    // Hall behind columns that carry the shell.
    p.stand(Mat::BASE, 0., -0.2, 3.4, p.floor - p.ground(0., -0.2) - 3.6, 52., 0.18, shell);
    p.stand(Mat::GLASS, 0., -0.2, 0., 3.4, 52., 0.1, 0x53706f);
    for u in js::through(-26., 26., 2.) {
        p.stand(Mat::STEEL, u, -0.1, 0., 3.4, 0.08, 0.12, STEEL);
    }
    for y in [1.1, 2.25, 3.36] {
        p.stand(Mat::STEEL, 0., -0.1, y, y + 0.07, 52., 0.12, STEEL);
    }
    for u in js::through(-24., 24., 8.) {
        p.column(u, 0.5, 0.42, -1.75, 0xe2e0da);
    }
    p.stand(Mat::PAINT, 4., 0.1, 3.45, 4.05, 13., 0.24, BLUE);
    if named {
        p.sign(labels.exterior, -14., 0.5, 4.4, 11.5, 2.3);
    }
}
/// Ungilsan: white bands under the green windbreak, on round white columns
///  with a square porch in front (19113, 31786).
fn ungilsan(p: &Pen, labels: &Signs, named: bool) {
    let half = p.half;
    p.band(Mat::BASE, -half, half, &[[-0.9, -2.9], [0.12, -2.7], [0.12, 0.95], [-0.05, 0.95]], PALE);
    for y in [-1.75, -0.85, 0.05] {
        p.band(Mat::BASE, -half, half, &[[0.132, y], [0.132, y + 0.07]], 0xaeb2b0);
    }
    for u in js::upto(-half + 6., half, 9.) {
        if js::abs(u) < 5. {
            continue;
        }
        p.column(u, -1.3, 0.62, -2.8, 0xe3e4e0);
        p.column(u, -1.3, 0.65, p.ground(u, -1.3) + 0.35, 0x3a3d3e);
    }
    // Ticket hall set back, with the glazed corner room beside the porch.
    p.stand(Mat::BASE, -12., -3.4, 0., 4.4, 15., 3.6, PALE);
    p.stand(Mat::GLASS, -11., -1.55, 0.5, 3.4, 9., 0.12, 0x34454b);
    for i in js::range_to(0., 5.) {
        p.stand(Mat::STEEL, -15.5 + 1.8 * i, -1.46, 0.5, 3.4, 0.12, 0.1, PALE);
    }
    p.stand(Mat::STEEL, -11., -1.46, 1.9, 2.02, 9., 0.1, PALE);
    p.stand(Mat::BASE, 0., -3.6, 0., 4.6, 9.4, 3.2, 0xd9dad6);
    entrance(p, 0., -1.95, 5.6, 2.8, 4., 0.);
    // Porch on two square pillars.
    for k in [-1., 1.] {
        p.stand(Mat::BASE, k * 2.75, 3.3, 0., 3.4, 0.85, 0.85, 0xeceeea);
        p.stand(Mat::RUBBER, k * 2.75, 3.3, -0.2, 0.22, 0.88, 0.88, 0x35383a);
    }
    p.stand(Mat::BASE, 0., 1.3, 3.4, 4.5, 6.9, 5.6, PALE);
    p.stand(Mat::PAINT, 0., 4.16, 3.62, 4.24, 6.3, 0.14, BLUE);
    if named {
        p.sign(labels.exterior, 10.5, 0.3, -0.85, 10.4, 2.08);
    }
}
/// Geumgok: bare concrete ribs over a stair between white pillars, under a
///  silver box (31520).
fn geumgok(p: &Pen, _: &Signs, _: bool) {
    let half = p.half;
    let concrete = 0xa9a498;
    for u in js::upto(-half + 1.2, half, 2.4) {
        p.box_(Mat::BASE, u, -1.1, -1.6, 0.42, 2.3, 0.5, concrete);
    }
    p.band(Mat::BASE, -half, half, &[[0.06, -1.5], [0.06, -0.4]], 0xb9b4a8);
    // Tiled block around the stair, and the entrance in front of it.
    p.stand(Mat::BASE, 0., -0.19, 0., -1.85 - p.ground(0., -0.19), 17., 0.18, 0xc9c3b4);
    for y in js::upto(1.1, 5., 1.1) {
        p.stand(Mat::BASE, 0., -0.08, y, y + 0.04, 17., 0.05, 0xa7a193);
    }
    for u in js::through(-7.5, 7.5, 1.5) {
        p.stand(Mat::BASE, u, -0.08, 0., 5., 0.04, 0.05, 0xa7a193);
    }
    p.stand(Mat::RUBBER, 0., -0.07, 0., 3.3, 6.2, 0.12, 0x1c2124);
    for i in js::range(0., 9.) {
        p.stand(Mat::BASE, 1.2, 2.1 - 0.27 * i, -0.3, 0.16 * (i + 1.), 3.4, 0.27, if i % 2. != 0. { 0x8c8a84 } else { 0x9a9892 });
    }
    p.stand(Mat::STEEL, -1.9, 0.9, 0., 1.05, 0.12, 3.4, 0x7a8184);
    p.stand(Mat::STEEL, -0.6, 0.9, 0., 1.05, 0.12, 3.4, 0x7a8184);
    for k in [-1., 1.] {
        p.stand(Mat::BASE, k * 3.75, 2.2, 0., 3.3, 1.15, 0.8, 0xeeefec);
        p.stand(Mat::GLASS, k * 3.75, 0.7, 0.9, 3.1, 0.08, 2.3, 0x5b9a86);
        p.stand(Mat::BASE, k * 3.75, 0.7, 0., 0.9, 0.3, 2.3, 0xd9d8d2);
    }
    p.stand(Mat::BASE, 0., 1.2, 3.3, 4.4, 10.2, 3.6, 0xb7bbbc);
    p.stand(Mat::STEEL, 0., 3.03, 3.3, 4.4, 10.3, 0.1, 0xd5d9da);
    p.stand(Mat::PAINT, 0., 3.12, 3.55, 4.15, 7.4, 0.12, BLUE);
}
/// Gulbongsan: yellow shell and blue louvres over the viaduct, brown tiles
///  and a round white canopy at the foot (53962, 31631).
fn gulbongsan(p: &Pen, _: &Signs, _: bool) {
    let half = p.half;
    let f = p.floor;
    let yellow = 0xc6ab46;
    let tile = 0x7f6a5f;
    let seam = 0xa08c80;
    // Bays of ribbed yellow take turns with louvred ones.
    let n = js::round(2. * half / 12.);
    let step = 2. * half / n;
    for i in js::range(0., n) {
        let u = -half + i * step;
        let w = u + step;
        if i % 2. != 0. {
            p.band(Mat::BASE, u, w, &[[0.1, -1.1], [0.1, f + 1.05]], 0xc4c6c3);
            for y in js::upto(-0.8, f + 0.9, 0.38) {
                p.band(Mat::PAINT, u + 0.2, w - 0.2, &[[0.34, y], [0.12, y + 0.2]], 0x44688c);
            }
            continue;
        }
        p.band(Mat::BASE, u, w, &[[0.1, -1.1], [0.52, -0.9], [0.62, -0.1], [0.46, f + 0.7], [0.1, f + 1.05]], yellow);
        for d in js::upto(u + 0.8, w, 0.8) {
            p.rod([d, 0.63, -0.85], [d, 0.64, -0.1], 0.025, 0xa88f38);
        }
    }
    p.band(Mat::BASE, -half, half, &[[-0.28, -2.6], [0.16, -2.5], [0.16, -1.1]], 0xaaa79d);
    // Brown tiled hall with a light panel on the wall.
    p.stand(Mat::BASE, 4., -0.19, 0., 4.4, 46., 0.18, tile);
    for y in js::upto(0.73, 4.3, 0.73) {
        p.stand(Mat::BASE, 4., -0.09, y, y + 0.03, 46., 0.03, seam);
    }
    for u in js::upto(-18., 27., 1.5) {
        p.stand(Mat::BASE, u, -0.09, 0., 4.4, 0.03, 0.03, seam);
    }
    p.stand(Mat::PAINT, 17., -0.05, 1.2, 3.4, 8.2, 0.1, 0xd9d6cc);
    for (u, y, w, c) in [(14.8, 2.4, 1.5, 0xb9543f), (17., 2., 1.9, 0xc7a24a), (19.2, 2.7, 1.3, 0x7d9a5b)] {
        p.stand(Mat::PAINT, u, 0.01, y - 0.3, y + 0.3, w, 0.06, c);
    }
    entrance(p, 0., 0., 10., 3., 6., 7.);
    // Lens of white panels on one forked column, over curved steps.
    let m = 14.;
    let arc = |k: f64, r: f64| [13. * r * js::cos(PI * k / m), 7. * r * js::sin(PI * k / m) - 0.1];
    let g = p.ground(0., 3.);
    for k in js::range(0., m) {
        let [a, b] = arc(k, 1.);
        let [c, d] = arc(k + 1., 1.);
        let [e, h] = arc(k, 0.4);
        let [i, j] = arc(k + 1., 0.4);
        p.quad(if k % 2. != 0. { 0xe3e4e1 } else { 0xdcdeda }, &[[a, b, g + 4.7], [c, d, g + 4.7], [i, j, g + 4.2], [e, h, g + 4.2]]);
        p.quad(0xe3e4e1, &[[e, h, g + 4.2], [i, j, g + 4.2], [0., -0.1, g + 4.1], [0., -0.1, g + 4.1]]);
        p.quad(0xc7c9c5, &[[a, b, g + 4.85], [c, d, g + 4.85], [0., -0.1, g + 5.3], [0., -0.1, g + 5.3]]);
        p.rod([a, b, g + 4.78], [c, d, g + 4.78], 0.16, 0xb98a55);
        for t in js::range(0., 3.) {
            let r = 0.86 - 0.07 * t;
            let [x, v] = arc(k, r);
            let [y, w] = arc(k + 1., r);
            let top = g + 0.17 * (t + 1.);
            p.quad(if t % 2. != 0. { 0xa9a7a1 } else { 0x9d9b95 }, &[[x, v, top - 0.4], [y, w, top - 0.4], [y, w, top], [x, v, top]]);
            p.quad(0xb9b7b0, &[[x, v, top], [y, w, top], [y, -0.1, top], [x, -0.1, top]]);
        }
    }
    for u in [-6.5, 6.5] {
        p.column(u, 3.6, 0.22, g + 4.4, PALE);
        p.stand(Mat::BASE, u, 3.6, 0., 1.1, 0.7, 0.7, 0xdcddd9);
        for k in [-1., 1.] {
            for o in [-1., 1.] {
                p.rod([u, 3.6, g + 3.4], [u + 1.1 * k, 3.6 + 0.9 * o, g + 4.4], 0.06, PALE);
            }
        }
    }
}
type Front = fn(&Pen, &Signs, bool);
fn front(line: &str, code: &str) -> Option<Front> {
    Some(match (&line[..2], code) {
        ("Kc", "K123") => guri,
        ("Kc", "K127") => dosim,
        ("Kc", "K129") => ungilsan,
        ("Kf", "P127") => geumgok,
        ("Kf", "P135") => gulbongsan,
        _ => return None,
    })
}
pub fn viaduct_front(line: &str, code: &str) -> bool {
    front(line, code).is_some()
}
#[allow(clippy::too_many_arguments)]
pub fn viaduct_fronts(
    b: &Batch,
    st: &Platform,
    mut lo: f64,
    mut hi: f64,
    a: f64,
    z: f64,
    f: f64,
    labels: &Signs,
    ground: &dyn Fn(f64, f64) -> f64,
) {
    let c = &*b.course;
    let Some(draw) = front(&c.line.code, &st.stop.code) else { return };
    let side = c.dir * c.layout_sign(st.d);
    // Loop tracks lie outside the platforms of Ungilsan.
    if c.line.code.starts_with("Kc") && st.stop.code == "K129" {
        let ring = siding_at(c, st.d);
        lo = ring - 3.2;
        hi = gap_at(c, st.d) - ring + 3.2;
    }
    for s in [-1., 1.] {
        let pen = Pen { b, half: (z - a) / 2., floor: f, mid: (a + z) / 2., edge: if s < 0. { lo } else { hi }, s, land: ground };
        draw(&pen, labels, s == side);
    }
}
