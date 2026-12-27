//! `src/scene/stations/line34-flights.ts`.
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::platform_finish::Wall as Finish;
use crate::scene::stations::line34_halls::Way;
use crate::scene::stations::nine_ceiling::Room;

// Walls beside the stairs of the ticket halls of Lines 3 and 4, read from the
// photographs listed in docs/seoul-concourse.md. They were taken at different
// stairs of a station, so the choice of flight and all sizes are estimates.

/// Height of the treads and of the climbing ceiling along one flight.
struct Span {
    z: f64,
    end: f64,
    y: f64,
    up: f64,
}
const HEAD: f64 = 2.44;
const FIRST: f64 = 0.6;
const LAST: f64 = 1.1;
impl Span {
    fn new(w: &Way, y: f64) -> Self {
        Self { z: w.z, end: w.end, y, up: w.top - 2.48 }
    }
    fn run(&self) -> f64 {
        js::max(0.01, self.end - self.z - FIRST - LAST)
    }
    fn tread(&self, d: f64) -> f64 {
        self.y + (self.up - self.y) * js::min(1., js::max(0., (d - self.z - FIRST) / self.run()))
    }
    fn lid(&self, d: f64) -> f64 {
        self.tread(d) + HEAD
    }
}
enum Wall {
    /// Bands that climb with the treads: height above them, depth and colour.
    Climb(&'static [(f64, f64, u32)]),
    /// Level courses all the way up the wall, cut by the treads and the
    /// ceiling: spacing, depth, height of the first one and colours in turn.
    Courses(f64, f64, f64, &'static [u32]),
    /// Upright stripes from the treads to the ceiling: spacing, width, colour.
    Uprights(f64, f64, u32, Mat),
    /// Single tiles of other colours, thrown over the wall in a fixed order:
    /// width, height, share in a hundred.
    Loose(f64, f64, usize, &'static [u32]),
    /// The whole wall in brick.
    Brick(u32),
    /// Open diamonds one above the other, a step apart.
    Diamond(f64, u32, u32),
    /// Arrow of large panels that points along the way.
    Chevron(u32),
    /// Painted tubes in place of one handrail.
    Tubes(u32),
    /// A small picture of a wave in beige, green and brown tiles between the flights.
    Wave,
}
use Wall::*;
fn walls(station: (&str, &str)) -> &'static [Wall] {
    match station {
        // Juyeop: pictures on the blue tiles of the hall (#31114, #36409). The teal
        // panels hang over the mouths by the street (#31112, #42353, #42360, #42361).
        ("K3", "310") => &[Wave],
        // Madu: brown courses on pale yellow tiles (#31106).
        ("K3", "312") => &[Courses(0.62, 0.16, 1.05, &[0x9a5a3e, 0x9a5a3e, 0x3f5a48])],
        // Hwajeong: a green band turns down with the stairs (#31096).
        ("K3", "315") => &[Climb(&[(1.75, 0.2, 0x4f9c86)])],
        ("K3", "316") => &[Climb(&[(1.2, 0.12, 0x8d8f90)])],
        // Bulgwang: ochre and yellow tiles with suns, here without the drawing (#41554).
        ("K3", "322") => &[Loose(0.4, 0.4, 9, &[0xb8773a, 0xcbb267])],
        // Hongje: brown courses (#31422).
        ("K3", "324") => &[Courses(0.6, 0.2, 0.55, &[0x96664c])],
        // Anguk and Dongguk University: brick (#27329, #31636).
        ("K3", "328") => &[Brick(0x9c7460)],
        ("K3", "332") => &[Brick(0x7d4a3f)],
        // Euljiro 3-ga: an orange band on edge beside the treads (#31646).
        ("K3", "330") => &[Climb(&[(0.95, 0.36, 0xc9713f)])],
        // Apgujeong and Jamwon: two bands step down with the stairs (#32511, #32507).
        ("K3", "336") => &[Climb(&[(1.1, 0.2, 0xcf9d88), (1.75, 0.2, 0xcf9d88)])],
        ("K3", "338") => &[Climb(&[(1.25, 0.2, 0xa97560), (1.62, 0.2, 0xc79f8e)])],
        // Nambu Terminal: grey diamond in pink tiles (#32068).
        ("K3", "341") => &[Diamond(0.85, 0xa3a09a, 0xe3cdbf)],
        // Jinjeop: short black dashes on edge (#23526).
        ("K4", "405") => &[Loose(0.12, 0.52, 7, &[0x2f3134])],
        // Onam: upright lines of light (#32447).
        ("K4", "406") => &[Uprights(2.4, 0.045, 0xbfeef5, Mat::LAMP)],
        // Mia: sky blue tubes beside the stairs (#32140).
        ("K4", "415") => &[Tubes(0x4f9fbf)],
        // Miasageori: brown stripes on edge (#32136).
        ("K4", "416") => &[Uprights(1.1, 0.3, 0xc08f70, Mat::PAINT)],
        // Hansung University: tan courses in pairs (#32125).
        ("K4", "419") => &[Courses(0.4, 0.18, 0.9, &[0xc7a27c])],
        ("K4", "422") => &[Chevron(0x2a8fd0)],
        // Chungmuro: sky blue bands climb with the stairs (#18869).
        ("K4", "423") => &[Climb(&[(0.85, 0.12, 0x5aa9c4), (1.15, 0.12, 0x5aa9c4), (1.9, 0.12, 0x5aa9c4)])],
        // Sookmyung: brown lines both ways (#32674).
        ("K4", "427") => &[Uprights(1.7, 0.1, 0xa48872, Mat::PAINT), Courses(1.2, 0.1, 0.95, &[0xa48872])],
        // Ichon: brown bricks among white ones (#29908).
        ("K4", "430") => &[Loose(0.24, 0.12, 26, &[0xc49a78, 0xb98d6c]), Climb(&[(1.95, 0.2, 0x4aa3d0)])],
        // Dongjak: two yellow bands (#35207).
        ("K4", "431") => &[Climb(&[(1.35, 0.16, 0xd9b13c), (1.65, 0.16, 0xd9b13c)])],
        // Chongshin University: a sky blue line on white panels (#25176).
        ("K4", "432") => &[Climb(&[(1.5, 0.2, 0x3f9fd0)])],
        // Seoul Racecourse Park: dark red courses (#42177).
        ("K4", "436") => &[Courses(0.7, 0.12, 1.1, &[0x8c4a56])],
        // Gwacheon: pink bands climb between green tiles (#27226).
        ("K4", "438") => &[Climb(&[(0.8, 0.16, 0xcf9f98), (1.45, 0.16, 0xcf9f98), (2.1, 0.16, 0xcf9f98)])],
        // Government Complex: green, orange and brown tiles thrown together (#46204, #27166).
        ("K4", "439") => &[Loose(0.2, 0.2, 24, &[0x7f9a6a, 0xc98a55, 0xa0563f, 0xd9c08f])],
        // Indeogwon: brick (#46758).
        ("K4", "440") => &[Brick(0x8a5446)],
        // Beomgye: orange squares (#25375).
        ("K4", "442") => &[Loose(0.4, 0.2, 16, &[0xd9925a])],
        _ => &[],
    }
}
type Edge<'a> = &'a dyn Fn(f64) -> f64;
/// Part of the wall between two distances and two heights.
#[allow(clippy::too_many_arguments)]
fn cover(b: &Batch, key: Mat, x: f64, s: f64, [u, v]: [f64; 2], low: Edge, high: Edge, color: u32, tile: f64) {
    let height = |d: f64, _: f64, k: f64| low(d) + (high(d) - low(d)) * k;
    let face = x + s * 0.007;
    b.sweep_with(key, u, v, &[P(face, 0.), P(face, 1.)], color, tile, 0.6, Sweep { height: Some(&height), ..Sweep::default() });
}
impl Wall {
    fn draw(&self, b: &Batch, x: f64, s: f64, w: &Span) {
        let paint = |span: [f64; 2], low: Edge, high: Edge, color: u32| cover(b, Mat::PAINT, x, s, span, low, high, color, 1.);
        let (tread, lid) = (|d: f64| w.tread(d), |d: f64| w.lid(d));
        // Seen from both sides, so the turn of the corners does not matter.
        let quad = |[p, q, r, t]: [[f64; 2]; 4], out: f64, color: u32| {
            let [p, q, r, t] = [p, q, r, t].map(|[d, h]| b.coord(d, x + s * out, h));
            b.quad(Mat::PAINT, p, q, r, t, color, 1.);
            b.quad(Mat::PAINT, t, r, q, p, color, 1.);
        };
        match *self {
            Climb(rows) => {
                for &(at, deep, color) in rows {
                    paint([w.z, w.end], &|d| w.tread(d) + at - deep / 2., &|d| w.tread(d) + at + deep / 2., color);
                }
            }
            Courses(every, deep, from, colors) => {
                let slope = (w.up - w.y) / w.run();
                let at = |rel: f64| w.z + FIRST + rel / slope;
                let mut i = 0;
                loop {
                    let h = w.y + from + i as f64 * every;
                    if h + deep / 2. >= w.up + HEAD {
                        break;
                    }
                    // Below the ceiling of the lower landing the course starts at the hall.
                    let u = if h + deep / 2. <= w.y + HEAD { w.z } else { at(h + deep / 2. - w.y - HEAD) };
                    let v = if h - deep / 2. >= w.up { w.end } else { at(h - deep / 2. - w.y) };
                    if v - u > 0.15 {
                        paint([u, v], &|_| h - deep / 2., &|_| h + deep / 2., colors[i % colors.len()]);
                    }
                    i += 1;
                }
            }
            Uprights(every, wide, color, key) => {
                let mut d = w.z + 0.5;
                while d + wide < w.end {
                    cover(b, key, x, s, [d, d + wide], &tread, &lid, color, 1.);
                    d += every;
                }
            }
            Loose(wide, high, share, colors) => {
                let n = js::floor((w.end - w.z) / wide) as usize;
                for i in 0..n {
                    let d = w.z + (i as f64 + 0.5) * wide;
                    for j in (0..).take_while(|&j| j as f64 * high < w.up + HEAD - w.y) {
                        let h = w.y + (j as f64 + 0.5) * high;
                        let k = (i * 37 + j * 61 + (i * j) % 11 * 7) % 100;
                        let foot = js::max(w.tread(d - wide / 2.), w.tread(d + wide / 2.));
                        if k >= share || h - high / 2. < foot || h + high / 2. > w.lid(d - wide / 2.) {
                            continue;
                        }
                        let color = colors[(i * 3 + j * 5 + k) % colors.len()];
                        b.face(Mat::PAINT, d, x + s * 0.007, h, wide - 0.012, high - 0.012, s * PI / 2., color, 0.);
                    }
                }
            }
            Brick(color) if WEB_LOOK => cover(b, Finish::Brick.material(), x, s, [w.z, w.end], &tread, &lid, color, Finish::Brick.pitch()),
            // Level courses in their true size, counted from the floor of the hall.
            Brick(color) => {
                let pitch = Finish::Brick.pitch();
                let pieces = js::max(1., js::ceil((w.end - w.z) / 0.6));
                let corner = |d: f64, h: f64| (b.coord(d, x + s * 0.007, h), [(h - w.y) / pitch, (d - w.z) / pitch]);
                for i in js::range(0., pieces) {
                    let [p, q] = [i, i + 1.].map(|i| w.z + (w.end - w.z) * i / pieces);
                    let corners = [corner(p, tread(p)), corner(p, lid(p)), corner(q, lid(q)), corner(q, tread(q))];
                    b.quad_uv(Finish::Brick.material(), corners, color);
                }
            }
            Diamond(size, color, inner) => {
                let d = (w.z + w.end) / 2.;
                let h = w.tread(d) + HEAD / 2. + 0.05;
                for (q, color, out) in [(size, color, 0.008), (size * 0.5, inner, 0.012)] {
                    quad([[-1., 0.], [0., 1.], [1., 0.], [0., -1.]].map(|[u, v]| [d + u * q, h + v * q]), out, color);
                }
            }
            Chevron(color) => {
                let u = w.z + 0.35;
                let (low, high) = (w.y + 0.15, w.y + 2.3);
                let mid = (low + high) / 2.;
                let (wide, lean) = (0.75, 0.55);
                for [h0, h1, d0, d1] in [[low, mid, 0., lean], [mid, high, lean, 0.]] {
                    quad([[u + d0, h0], [u + d1, h1], [u + d1 + wide, h1], [u + d0 + wide, h0]], 0.008, color);
                }
            }
            Wave => {}
            Tubes(color) => {
                let (a, e) = (w.z + FIRST, w.end - LAST);
                for at in [0.35, 0.55, 0.75, 0.95] {
                    let end = |d: f64| b.coord(d, x + s * 0.08, w.tread(d) + at);
                    b.rod(Mat::PAINT, end(a), end(e), 0.045, color, 0.);
                }
            }
        }
    }
}
/// The side walls of one flight up from a hall whose floor lies at `y`.
pub fn flight_walls(b: &Batch, station: (&str, &str), y: f64, way: &Way) {
    let w = Span::new(way, y);
    if w.end - w.z < 1.6 || w.up < w.y {
        return;
    }
    for (x, s) in [(way.l, 1.), (way.r, -1.)] {
        for wall in walls(station) {
            wall.draw(b, x, s, &w);
        }
    }
}
/// The wall at the end of the hall beside and between the flights. The figures of
/// the side walls go on across it, level.
pub fn end_wall(b: &Batch, station: (&str, &str), r: &Room, ways: &[Way]) {
    let [first, second] = ways else { return };
    let (d, foot, high) = (r.z - 0.008, r.y + 0.13, r.top - r.y);
    let patch = |key: Mat, [x0, x1]: [f64; 2], [h0, h1]: [f64; 2], color: u32, tile: f64| {
        let at = |x: f64, h: f64| b.coord(d, x, js::min(r.top, js::max(foot, r.y + h)));
        b.quad(key, at(x0, h0), at(x0, h1), at(x1, h1), at(x1, h0), color, tile);
    };
    let (near, far) = if first.l < second.l { (first, second) } else { (second, first) };
    for [u, v] in [[r.left, near.l], [near.r, far.l], [far.r, r.right]] {
        if v - u < 0.4 {
            continue;
        }
        let mid = (u + v) / 2.;
        for wall in walls(station) {
            match *wall {
                Climb(rows) => {
                    for &(at, deep, color) in rows {
                        patch(Mat::PAINT, [u, v], [at - deep / 2., at + deep / 2.], color, 1.);
                    }
                }
                Courses(every, deep, from, colors) => {
                    for (i, h) in js::upto(from, high - deep / 2., every).enumerate() {
                        patch(Mat::PAINT, [u, v], [h - deep / 2., h + deep / 2.], colors[i % colors.len()], 1.);
                    }
                }
                Uprights(every, wide, color, key) => {
                    for x in js::upto(u + every / 2., v - wide, every) {
                        patch(key, [x, x + wide], [0., high], color, 1.);
                    }
                }
                Loose(wide, tall, share, colors) => {
                    for (i, x) in js::upto(u, v - wide + 0.01, wide).enumerate() {
                        for (j, h) in js::upto(tall, high - tall, tall).enumerate() {
                            let k = (i * 37 + j * 61 + (i * j) % 11 * 7) % 100;
                            if k < share {
                                let color = colors[(i * 3 + j * 5 + k) % colors.len()];
                                patch(Mat::PAINT, [x + 0.006, x + wide - 0.006], [h + 0.006, h + tall - 0.006], color, 1.);
                            }
                        }
                    }
                }
                Brick(color) => patch(Finish::Brick.material(), [u, v], [0., high], color, Finish::Brick.pitch()),
                Diamond(size, color, inner) if v - u > size * 2. => {
                    for (q, color, out) in [(size, color, 0.), (size * 0.5, inner, 0.004)] {
                        let at = |x: f64, h: f64| b.coord(d - out, mid + x * q, r.y + 1.45 + h * q);
                        b.quad(Mat::PAINT, at(-1., 0.), at(0., 1.), at(1., 0.), at(0., -1.), color, 1.);
                    }
                }
                Wave if v - u > 1.6 => {
                    const BEIGE: u32 = 0xc3b59c;
                    let half = 0.7;
                    patch(Mat::PAINT, [mid - half, mid + half], [0.85, 2.05], BEIGE, 1.);
                    let n = 14.;
                    let w = half * 2. / n;
                    for i in js::range(0., n) {
                        let x = mid - half + i * w;
                        let k = js::floor((i * 7.) % 5.);
                        let at = |out: f64, h0: f64, h1: f64, color: u32| {
                            let q = |x: f64, h: f64| b.coord(d - out, x, r.y + h);
                            b.quad(Mat::PAINT, q(x, h0), q(x, h1), q(x + w, h1), q(x + w, h0), color, 1.);
                        };
                        at(0.004, 1.02, 1.22 + k * 0.05, 0x5b4d45);
                        at(0.004, 1.62 + js::floor((i * 3.) % 4.) * 0.05, 1.88, 0x6f9684);
                    }
                }
                Diamond(..) | Chevron(_) | Tubes(_) | Wave => {}
            }
        }
    }
}
