//! `src/scene/seoul-icons.ts`: the towers of the skyline.
use super::materials::LightMode;
use super::seoul_facades::MIRROR_LAYER;
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{Mat, Material, Program, Surfaces, mat};
use crate::model::{Draw, Model, ModelId, SceneSink};

/// OSM centres in the route's east / south metre grid. The angle is from
/// the east axis towards south. The last flag keeps the detailed versions
/// from `SeoulBlocks` within the existing 3.2 km horizon.
type Site = (&'static str, f64, f64, f64, f64, bool);
#[rustfmt::skip]
const SITES: [Site; 30] = [
    ("lotte", 11020., 5933., -0.395, 20., false),
    ("namsan", 904., 1643., 0., 243., false),
    ("amore", -829., 4129., 0.634, 23., false),
    ("trade", 7339., 6179., -0.4, 28., false),
    ("asem", 7238., 5888., 1.159, 27., false),
    ("parnas", 7361., 6274., 1.157, 25., false),
    ("east", 7215., 5279., 2.352, 45., false), ("west", 7145., 5270., 2.349, 46., false), ("south", 7186., 5366., 2.34, 46., false),
    ("acro", 5810., 2333., 0.995, 20., false), ("acro", 5781., 2427., 0.986, 20., false),
    ("d-tower", 5856., 2408., 1.648, 20., false),
    ("foret", 5650., 2241., 2.935, 20., false), ("foret", 5744., 2276., 0.904, 20., false),
    ("trimage1", 5882., 3041., -0.545, 20., false), ("trimage2", 5945., 3067., 0.545, 20., false),
    ("trimage3", 5887., 2967., 0.764, 20., false), ("trimage4", 5957., 2993., -0.28, 20., false),
    ("63", -3337., 5122., -0.67, 26., true),
    ("parc1", -4487., 4366., 2.474, 16., true), ("parc2", -4432., 4323., 2.474, 16., true),
    ("ifc1", -4590., 4444., 0.907, 16., true), ("ifc2", -4702., 4531., 0.914, 16., true),
    ("ifc3", -4611., 4546., 2.468, 16., true), ("conrad", -4540., 4509., 0.903, 16., true),
    ("hotel1", -1504., 3756., 0.223, 16., true), ("hotel2", -1425., 3774., 0.223, 16., true),
    ("hotel3", -1311., 3798., 0.221, 16., true), ("sky", -1463., 3769., 0.222, 16., true),
    ("podium", -1377., 3783., 0.221, 16., true),
];

/// Skip an ordinary block only when a dedicated model replaces that footprint.
pub fn seoul_icon(x: f64, z: f64, far: bool) -> bool {
    let (x, z) = (js::round(x), js::round(z));
    SITES.iter().any(|s| s.1 == x && s.2 == z && (!s.5 || far))
}

/// Local points are [east, south, height] before the building's yaw.
type Point = [f64; 3];
/// The geometry of every site, with the range of indices each one draws.
struct Cluster {
    shape: Geometry,
    dark: Vec<f32>,
    panes: Vec<f32>,
    x: f64,
    z: f64,
    y: f64,
    co: f64,
    si: f64,
}
const NIGHT: u32 = 0x192533;
const SIDES: [f64; 2] = [-1., 1.];
impl Cluster {
    /// All sites in one mesh, and where the indices of each begin.
    fn whole(ground: &dyn Fn(f64, f64) -> f64) -> (Geometry, Vec<usize>) {
        let shape = Geometry { has: Has { normal: false, uv: false, color: true }, ..Geometry::default() };
        let mut data = Self { shape, dark: vec![], panes: vec![], x: 0., z: 0., y: 0., co: 1., si: 0. };
        let mut starts = vec![];
        for site in &SITES {
            let (_, x, z, _, base, _) = *site;
            let sampled = ground(x, z);
            starts.push(data.shape.indices.len());
            data.build(site, if sampled.is_finite() { sampled } else { base });
        }
        starts.push(data.shape.indices.len());
        data.shape.extra = vec![Extra::f32("afterDark", 3, data.dark), Extra::f32("pane", 3, data.panes)];
        (data.shape.bound(), starts)
    }
    fn build(&mut self, site: &Site, ground: f64) {
        let (name, x, z, yaw, ..) = *site;
        (self.x, self.z, self.y) = (x, z, ground);
        (self.co, self.si) = (js::cos(yaw), js::sin(yaw));
        match name {
            "lotte" => self.lotte(),
            "namsan" => self.namsan(),
            "amore" => self.amore(),
            "trade" => self.trade(),
            "asem" => self.asem(),
            "parnas" => self.parnas(),
            "east" | "west" | "south" => self.ipark(name),
            "trimage1" | "trimage2" | "trimage3" | "trimage4" => self.trimage(name),
            "foret" | "d-tower" | "acro" => self.forest(name),
            "hotel1" | "hotel2" | "hotel3" | "podium" | "sky" => self.hotel(name),
            _ => self.yeouido(name),
        }
    }
    fn quad(&mut self, a: Point, b: Point, c: Point, d: Point, day: u32, night: u32, windows: f64, offset: f64) {
        self.face(a, b, c, Some(d), day, night, windows, offset);
    }
    /// `d` is absent where the web passes the same point twice for a triangle.
    #[allow(clippy::too_many_arguments)]
    fn face(&mut self, a: Point, b: Point, c: Point, d: Option<Point>, day: u32, night: u32, windows: f64, offset: f64) {
        let start = self.shape.vertices.len() as u32;
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let w = js::hypot(&[dx, dz]);
        let shine = if js::truthy(w) { 0.76 + 0.24 * (dx * self.co - dz * self.si) / w } else { 1. };
        let rgb = color(day);
        let (r, g, b_) = (rgb.r * shine, rgb.g * shine, rgb.b * shine);
        let dark = color(night).to_array().map(|v| v as f32);
        for (i, p) in [a, b, c, d.unwrap_or(c)].into_iter().enumerate() {
            let [x, z, y] = p;
            let shade = 0.82 + 0.18 * js::min(1., js::max(0., y / 115.));
            let at = [self.x + x * self.co - z * self.si, self.y + y, self.z + x * self.si + z * self.co];
            self.shape.vertices.push(Vertex::at(at, [0., 0.]).with_color([r * shade, g * shade, b_ * shade]));
            self.dark.extend(dark);
            let far = i == 1 || i == 2 || i == 3 && d.is_none();
            let pane = [(offset + if far { w } else { 0. }) / 2.1, y / 4.1, windows];
            self.panes.extend(pane.map(|v| v as f32));
        }
        self.shape.indices.extend([start, start + 1, start + 2]);
        if d.is_some() {
            self.shape.indices.extend([start, start + 2, start + 3]);
        }
    }
    fn shell(&mut self, lower: &[Point], upper: &[Point], day: u32, night: u32, windows: f64, roof: bool) {
        let mut offset = 0.;
        for i in 0..lower.len() {
            let next = (i + 1) % lower.len();
            let (a, b) = (lower[i], lower[next]);
            self.quad(a, b, upper[next], upper[i], day, night, windows, offset);
            offset += js::hypot(&[b[0] - a[0], b[1] - a[1]]);
        }
        if roof {
            for i in 1..upper.len() - 1 {
                self.face(upper[0], upper[i], upper[i + 1], None, 0x90989c, NIGHT, 0., 0.);
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn slab(&mut self, x: f64, z: f64, w: f64, d: f64, low: f64, high: f64, day: u32, night: u32, windows: f64) {
        let rect = |y: f64| {
            [
                [x - w / 2., z - d / 2., y],
                [x + w / 2., z - d / 2., y],
                [x + w / 2., z + d / 2., y],
                [x - w / 2., z + d / 2., y],
            ]
        };
        self.shell(&rect(low), &rect(high), day, night, windows, true);
    }
    #[allow(clippy::too_many_arguments)]
    fn drum(&mut self, low: f64, high: f64, r1: f64, r2: f64, day: u32, night: u32, x: f64, z: f64, count: usize) {
        let ring = |r: f64, y: f64| -> Vec<Point> {
            (0..count)
                .map(|i| {
                    let a = 2. * PI * i as f64 / count as f64;
                    [x + r * js::cos(a), z + r * js::sin(a), y]
                })
                .collect()
        };
        self.shell(&ring(r1, low), &ring(r2, high), day, night, 0., true);
    }
    /// OSM 914963586 and the nested outlines at floors 42, 50, 79, 85,
    /// 107, 118, 120, 123. The square plan rounds off and opens into two
    /// thin shell walls above the observatory (ways 635073469–470).
    fn lotte(&mut self) {
        const SEGMENTS: usize = 32;
        let profile = |y: f64, w: f64, power: f64| -> Vec<Point> {
            let axis = |t: f64| js::sign(t) * js::pow(t.abs(), power) * w * 0.5;
            (0..SEGMENTS)
                .map(|i| {
                    let a = i as f64 * PI * 2. / SEGMENTS as f64;
                    [axis(js::cos(a)), axis(js::sin(a)), y]
                })
                .collect()
        };
        #[rustfmt::skip]
        let rings = [
            (-13., 72., 0.5), (72., 72., 0.51), (169., 70., 0.55), (204., 68., 0.57), (277., 61., 0.65), (323., 55., 0.72),
            (349., 52., 0.76), (406., 44., 0.86), (445., 38., 0.9), (484., 33., 0.96), (497., 29., 0.99), (508., 27., 1.),
        ];
        let mut last = profile(rings[0].0, rings[0].1, rings[0].2);
        for &(y, w, k) in &rings[1..] {
            let next = profile(y, w, k);
            self.shell(&last, &next, 0x809db9, 0x202c41, 0.59, false);
            for i in [4, 12, 20, 28] {
                let edge = |p: Point, offset: f64| [p[0] * 1.004 - p[1] * offset / w, p[1] * 1.004 + p[0] * offset / w, p[2]];
                let gap = if i == 4 || i == 20 { 3.4 } else { 1.3 };
                let wide = gap > 2.;
                self.quad(
                    edge(last[i], -gap), edge(last[i], gap), edge(next[i], gap), edge(next[i], -gap),
                    if wide { 0x385672 } else { 0xdfe6e9 }, if wide { 0x192634 } else { 0x9fadb1 }, 0., 0.,
                );
            }
            last = next;
        }
        for (y, w, k) in [2, 4, 6, 7, 8, 10].map(|i| rings[i]) {
            for shift in [0., 3.3, 6.6] {
                let radius = (w + shift * 0.16) * 1.011;
                let (a, b) = (profile(y - shift - 1.5, radius, k), profile(y - shift, radius, k));
                for i in (0..SEGMENTS).step_by(8) {
                    for j in [SEGMENTS - 1, SEGMENTS] {
                        let u = (i + j) % SEGMENTS;
                        let v = (u + 1) % SEGMENTS;
                        self.quad(a[u], a[v], b[v], b[u], 0x4a6277, 0x766e5b, 0., 0.);
                    }
                }
            }
        }
        self.drum(504., 520., 12.5, 9.4, 0x516374, 0x958279, 0., 0., 12);
        // The upper diamond lighting follows the curved glass, below the
        // two illuminated half crowns. Avoid flat, intersecting X decals.
        for i in 0..4 {
            for sign in SIDES {
                let point = |t: f64, s: f64| -> Point {
                    let theta = PI * (i as f64 * 0.5 + sign * t) + s * 0.029;
                    let r = 20. - 6. * t;
                    let axis = |v: f64| js::sign(v) * js::pow(v.abs(), 0.9 + 0.1 * t) * r;
                    [axis(js::cos(theta)), axis(js::sin(theta)), 445. + 63. * t]
                };
                for n in 0..16 {
                    let (a, b) = (n as f64 / 16., (n + 1) as f64 / 16.);
                    self.quad(point(a, -1.), point(a, 1.), point(b, 1.), point(b, -1.), 0xa6bacc, 0xffce75, 0., 0.);
                }
            }
        }
        for side in [0., PI] {
            let point = |u: f64, y: f64| -> Point {
                let t = (y - 508.) / 47.;
                let theta = side + 0.79 + (0.025 + 0.29 * t) + u * (PI - 0.05 - 0.58 * t);
                let r = 13.8 - 2.4 * t;
                [js::cos(theta) * r, js::sin(theta) * r, y]
            };
            for i in 0..10 {
                let a = i as f64 / 10.;
                let (b, c) = (a + 0.022, (i + 1) as f64 / 10.);
                self.quad(point(a, 508.), point(b, 508.), point(b, 555.), point(a, 555.), 0x8493a1, 0xd9ad65, 0., 0.);
                self.quad(point(b, 508.), point(c, 508.), point(c, 555.), point(b, 555.), 0xb9cdd9, 0xffde9c, 0., 0.);
            }
        }
    }

    /// YTN quotes 243 m terrain + 237 m tower. The DEM smooths the peak
    /// and includes some of the structure, so keep the antenna at 480 m ASL.
    fn namsan(&mut self) {
        let foot = self.y - 243.;
        self.y = 243.;
        self.slab(0., -5., 59., 40., js::min(-12., foot - 8.), js::max(10., foot + 5.), 0x898886, 0x925a3d, 0.52);
        // The two intermediate equipment platforms were removed in 2025.
        // https://inside.ytn.co.kr/news/view.php?id=876
        self.drum(-4., 88., 5.35, 4.6, 0xadaeaf, 0x6387f4, 0., 0., 12);
        self.drum(84., 88., 5., 13., 0x6c808b, 0x39a8b6, 0., 0., 12);
        for y in [88., 93., 98., 103., 108.] {
            let r = if y < 100. { 13.3 } else if y < 107. { 10.5 } else { 8.7 };
            self.drum(y, y + 3.6, r, r, 0x324555, 0x486983, 0., 0., 12);
            self.drum(y + 3.6, y + 5., r + 0.27, r + 0.27, 0xd2c6b5, if y < 100. { 0x6ce9f3 } else { 0xf4c47c }, 0., 0., 12);
        }
        self.drum(113., 119., 9., 5.7, 0xc9d4db, 0xf4e0c4, 0., 0., 12);
        // The adjacent mast is estimated from the aerial and YTN's south
        // elevation. Open truss legs avoid a solid red cone at close range.
        self.mast(0., 119., 237., 5.);
        self.mast(-76., -5., 117., 17.);
    }
    fn mast(&mut self, x: f64, base: f64, tip: f64, radius: f64) {
        self.drum(base, tip - 10., 1.3, 0.49, 0x725f5d, 0x4b302f, x, 0., 6);
        let radius_at = |t: f64| 0.54 + (radius - 0.54) * js::pow(1. - t, if radius > 6. { 4. } else { 1.1 });
        for i in 0..10 {
            let (n, m) = (i as f64, (i + 1) as f64);
            let (r, q) = (radius_at(n / 10.), radius_at(m / 10.));
            let (low, high) = (base + (tip - base) * n / 10., base + (tip - base) * m / 10.);
            let (day, night) = if i % 2 == 1 { (0xdfdcd6, 0x696260) } else { (0xa93f30, 0x9e2a20) };
            if q < 1.5 {
                self.drum(low, high, r, q, day, night, x, 0., 6);
                continue;
            }
            for side in SIDES {
                for axis in SIDES {
                    let corner = |u: f64, v: f64, y: f64| if axis < 0. { [x + u, v * side, y] } else { [x + v * side, u, y] };
                    let mut beam = |a: f64, b: f64, w: f64| {
                        self.quad(corner(a - w, r, low), corner(a + w, r, low), corner(b + w, q, high), corner(b - w, q, high), day, night, 0., 0.)
                    };
                    for s in SIDES {
                        beam(s * r, s * q, 0.46);
                        beam(s * r, -s * q, 0.23);
                    }
                    self.quad(corner(-q, q, high), corner(q, q, high), corner(q, q, high - 0.8), corner(-q, q, high - 0.8), day, night, 0., 0.);
                }
            }
        }
        self.drum(tip - 1.6, tip, 0.94, 0.91, 0xb34336, 0xff4139, x, 0., 6);
    }

    /// Three open sky gardens and a central void at the Amorepacific HQ.
    fn amore(&mut self) {
        let mut side = |s: f64, z_side: bool, opening: f64| {
            let mut wing = |u: f64, w: f64, low: f64, high: f64| {
                let p = if z_side { [u, s * 34., w, 26.] } else { [s * 34., u, 26., w] };
                self.slab(p[0], p[1], p[2], p[3], low, high, 0xd7dadd, 0x454b54, 0.83);
                let f = s * 47.32;
                let mut i = 1.;
                while i < w / 2.4 {
                    let v = u - w * 0.5 + i * 2.4;
                    let point = |a: f64, y: f64| if z_side { [v + a, f, y] } else { [f, v + a, y] };
                    self.quad(point(-0.3, low), point(0.3, low), point(0.3, high), point(-0.3, high), 0xf5ede0, 0x898785, 0., 0.);
                    i += 1.;
                }
            };
            let len = if z_side { 94. } else { 42. };
            if opening == 0. {
                return wing(0., len, -12., 110.);
            }
            let w = (len - 34.) / 2.;
            wing(0., len, -12., opening);
            for d in SIDES {
                wing(d * (17. + w * 0.5), w, opening, opening + 25.);
            }
            wing(0., len, opening + 25., 110.);
        };
        side(-1., true, 48.);
        side(1., true, 17.);
        side(1., false, 76.);
        side(-1., false, 0.);
        self.slab(0., 0., 42., 42., -10., 13., 0x555d58, NIGHT, 0.);
    }

    /// COEX Trade Tower: a continuous west body with two rows of sloping
    /// setbacks and an inset centre strip. OSM 74056379 / 637098865–871.
    fn trade(&mut self) {
        self.slab(-17., 0., 28., 42., -11., 228., 0x7f99b0, 0x25344a, 1.);
        for s in SIDES {
            for i in 0..4 {
                let i = i as f64;
                let (x, h, a, b) = (-3. + i * 5.6, 210. - i * 50., s * 7., s * 21.);
                let end = |u: f64, y: f64| [[u, a, y], [u + 5.6, a, y - 5.6], [u + 5.6, b, y - 5.6], [u, b, y]];
                self.shell(&end(x, -10.), &end(x, h), 0x93a9b8, 0x25344a, 0.9, true);
                self.quad([x + 5.72, a, h - 55.], [x + 5.72, b, h - 55.], [x + 5.72, b, h - 5.6], [x + 5.72, a, h - 5.6], 0xd9d9d3, 0x677077, 0., 0.);
            }
        }
        self.slab(0., 0., 6., 14., -12., 228., 0x526475, 0x19232a, 0.66);
        self.slab(11., 0., 16., 14., -12., 149., 0x33465f, 0x182736, 0.75);
        self.slab(25., 0., 12., 14., -12., 64., 0x54697f, 0x121f33, 0.66);
        self.slab(-16., 0., 20., 25., 228., 229., 0x494f57, NIGHT, 0.);
        self.drum(229., 245., 0.95, 0.52, 0xcb7567, 0xff6050, -16., 0., 6);
    }
    fn asem(&mut self) {
        self.slab(8., 0., 72., 40., -12., 168., 0xb2bec8, 0x283446, 0.87);
        let end = |y: f64| [[-46., -17., y], [-34., -21., y], [-15., -21., y], [-15., 21., y], [-34., 21., y], [-46., 17., y]];
        self.shell(&end(8.), &end(171.), 0x5e7e9b, 0x1b2d4d, 0.99, true);
        self.slab(-37., 0., 18., 22., -10., 8., 0x4d5360, NIGHT, 0.);
        self.slab(12., 0., 64., 32., 168., 176., 0x4c6271, NIGHT, 0.);
        for s in SIDES {
            self.slab(-15., s * 20.8, 2., 1.8, 6., 166., 0x525465, 0x475665, 0.);
            self.slab(11., s * 20.3, 48., 1., 153., 161., 0x61798d, 0x465668, 0.97);
        }
    }
    fn parnas(&mut self) {
        let plan = |y: f64| [[-29., 20., y], [18., 20., y], [29., 4., y], [29., -20., y], [-21., -20., y], [-29., -9., y]];
        self.shell(&plan(-12.), &plan(183.), 0x537791, 0x203343, 0.66, true);
        self.slab(29., -7., 1., 21., -10., 87., 0x487a87, 0x152729, 0.65);
        self.slab(29., -7., 0.88, 22., 172., 181., 0x284052, 0x57493b, 0.);
    }
    /// Samsung-dong I'Park. Three unequal wings on the same diagonal,
    /// each capped by a lightweight, open lattice above the lift core.
    fn ipark(&mut self, name: &str) {
        let height = match name {
            "west" => 200.,
            "east" => 178.,
            _ => 198.,
        };
        let stone = 0xe1e3df;
        self.slab(7., 0.5, 23., 36., -11., height - 10., stone, 0x26324a, 0.71);
        self.slab(-12., -2., 16., 14., -11., height - 22., 0x7992a9, 0x242d38, 0.57);
        self.slab(16., -5., 10., 29., -11., height - 16., 0x8ba1b5, 0x35425a, 0.63);
        for s in SIDES {
            let z = s * 18.7 + 0.5;
            self.slab(5., z, 12., 1., -10., height - 23., 0x65778c, 0x1d293c, 0.71);
            self.slab(0., z, 1.8, 1.8, -11., height - 10., stone, 0x404c59, 0.);
            self.slab(7., s * 10., 2., 2., height - 10., height - 1., stone, 0x444955, 0.);
        }
        self.slab(7., 2., 12., 13., height - 10., height - 2., 0xb7bac1, 0x7a7987, 0.);
        for j in -3..=3 {
            self.slab(7. + j as f64 * 3.3, 0., 1., 24., height - 1., height, stone, 0xb1a591, 0.);
        }
    }
    /// Trimage. Keep the curved glazed river ends and the paired refuge
    /// floor bands of the two front towers, ahead of the two back wings.
    fn trimage(&mut self, name: &str) {
        let first = name == "trimage1" || name == "trimage2";
        let h = match name {
            "trimage1" => 157.,
            "trimage2" => 154.,
            "trimage3" => 144.,
            _ => 150.,
        };
        let (glass, white) = (0x486479, 0xdbdfe0);
        self.slab(0., -3., if first { 39. } else { 34. }, 18., -12., h - 11., glass, 0x1c2731, 0.61);
        self.slab(0., 6., 23., 17., -12., h, glass, 0x222e3e, 0.61);
        for s in SIDES {
            self.slab(s * 11., 6., 2., 18., -11., h, white, 0x47536a, 0.);
            self.slab(s * 17., -5., 2., 18., -11., h - 11., 0x98a3a6, 0x34475e, 0.);
        }
        if !first {
            return;
        }
        let lip = |y: f64| [[-9., 14., y], [-8., 16., y], [0., 17.7, y], [8., 16., y], [9., 14., y]];
        self.shell(&lip(-11.), &lip(h - 7.), glass, 0x1b3043, 0.78, false);
        for y in [h * 0.24, h * 0.59, h - 7.] {
            self.slab(0., 6., 24., 18., y - 2., y + 1., white, 0x727777, 0.);
            self.shell(&lip(y - 2.), &lip(y + 1.), white, 0x727777, 0., false);
        }
        self.slab(0., 7., 20., 20., h - 7., h + 3., 0xcad0cc, 0x807967, 0.);
    }
    fn forest(&mut self, name: &str) {
        if name == "d-tower" {
            self.slab(0., 0., 55., 27., -12., 157., 0x8c9da5, 0x1c2839, 0.72);
            self.slab(0., 0., 56., 28., 92., 95., 0x283744, 0xb28c60, 0.);
            for s in SIDES {
                for j in 0..17 {
                    let (x, z) = (j as f64 * 3.1 - 25., 13.8 * s);
                    self.quad([x - 1., z, 95.], [x, z, 95.], [x, z, 157.], [x - 1., z, 157.], 0xbcbdbe, 0x4b535e, 0., 0.);
                }
            }
        } else if name == "foret" {
            let side = if self.x == 5650. { 1. } else { -1. };
            self.slab(-4., -side, 34., 11., -14., 156., 0x395769, 0x122137, 0.5);
            self.slab(3., side * 7., 20., 18., -14., 162., 0x44808d, 0x203c4e, 0.57);
            self.slab(10., 0., 10., 25., -14., 172., 0x385f70, 0x384253, 0.51);
            for s in SIDES {
                let wing = |y: f64| [[5., 0., y], [13., 0., y], [21., s * 14., y], [10., s * 20., y]];
                self.shell(&wing(-14.), &wing(159.), 0x508391, 0x172e3f, 0.65, true);
            }
        } else {
            self.slab(0., -10., 50., 14., -11., 197., 0xa3b4c1, 0x354457, 0.64);
            self.slab(0., 6., 16., 22., -11., 200., 0xa8bacc, 0x354457, 0.64);
            for s in SIDES {
                self.slab(s * 24., -10., 1.4, 15., -11., 197., 0xebe6df, 0x7b7669, 0.);
                self.slab(s * 8., 6., 1.5, 23., -11., 200., 0xebe6df, 0x7b7669, 0.);
            }
            self.slab(0., -10., 51., 16., 99., 104., 0x486576, 0xb28c60, 0.);
            self.slab(0., 7., 18., 22., 99., 104., 0x486576, 0xb28c60, 0.);
        }
    }
    fn hotel(&mut self, name: &str) {
        if name == "sky" {
            return self.slab(0., 0., 44., 23., 110., 130., 0x83929d, 0xae886c, 0.48);
        }
        if name == "podium" {
            return self.slab(0., 0., 71., 34., -8., 20., 0x69625e, NIGHT, 0.);
        }
        if name == "hotel3" {
            self.slab(0., 0., 67., 34., -8., 150., 0x78889e, 0x1f2e42, 0.78);
            let mut y = 20.;
            while y < 150. {
                self.slab(0., 0., 68., 35., y, y + 1.75, 0x415169, 0x825e43, 0.);
                y += 17.;
            }
        } else {
            let w = if name == "hotel1" { 41. } else { 34. };
            self.slab(0., 0., w, 30., -8., 140., 0xbcafa0, 0x483d3c, 0.9);
            for s in SIDES {
                self.slab(0., s * 15., w * 0.42, 2., -8., 140., 0x8292a2, 0x212832, 0.8);
            }
        }
    }
    fn yeouido(&mut self, name: &str) {
        match name {
            "63" => {
                let plan = |y: f64, d: f64| [[-31., -d, y], [31., -d, y], [31., d, y], [-31., d, y]];
                let mut prev = plan(-11., 22.);
                for y in [10., 22., 40., 80., 246.] {
                    let next = plan(y, 14. + 7.5 * js::exp(-y * 0.034));
                    self.shell(&prev, &next, 0xe4aa5d, 0x664426, 0.69, false);
                    prev = next;
                }
                self.slab(0., 0., 61., 28., 246., 252., 0x855d3d, 0xedb854, 0.);
            }
            "parc1" | "parc2" => {
                let height = if name == "parc1" { 322. } else { 256. };
                self.slab(0., 0., 47., 54., -12., height - 4., 0x9fb5c6, 0x67758a, 1.26);
                for s in SIDES {
                    for t in SIDES {
                        self.slab(s * 24., t * 27.5, 4., 4., 0., height, 0xb12d20, 0xd32941, 0.);
                    }
                }
                let mut y = height - 7.;
                while y > 0. {
                    self.slab(0., 0., 51., 58., y - 2., y, 0xb12d20, 0xbc3244, 0.);
                    y -= 54.;
                }
                self.slab(0., 0., 29., 34., height - 4., height, 0x755f55, 0xff4357, 0.);
            }
            "conrad" => self.slab(0., 0., 71., 52., -9., 199., 0x554e4e, 0x302429, 0.56),
            _ => {
                let (w, l, h) = match name {
                    "ifc1" => (59., 33., 185.),
                    "ifc2" => (60., 40., 176.),
                    _ => (64., 38., 283.),
                };
                let plan = |y: f64| [[-w / 2., -l / 2., y], [w / 2., -l / 2., y], [w / 2., l / 2., y], [-w / 2., l / 2., y]];
                let mut top = plan(h);
                top[0][2] -= 10.;
                top[1][2] -= 10.;
                self.shell(&plan(-12.), &top, 0x7897aa, 0x253448, 0.96, true);
                for s in SIDES {
                    let point = |x: f64, y: f64| [x, s * (l / 2. + 0.11), y];
                    let apex = point(4., h * 0.54);
                    self.face(point(-w * 0.48, h - 11.), point(w * 0.33, h - 11.), apex, None, 0xb4c4ca, 0x7a879b, 0.85, 0.);
                }
            }
        }
    }
}

const ICONS: Mat = mat("seoul-icons");
/// All towers share a single draw, as on the web. Which far versions stand in
/// for detailed blocks changes only when the viewer crosses a line some
/// kilometres away, so the indices of the active ones are sent anew then.
pub struct SeoulIcons {
    mesh: Option<(Geometry, Vec<usize>)>,
    /// The draw on screen and the towers in it.
    drawn: Option<(ModelId, [bool; SITES.len()])>,
    active: [bool; SITES.len()],
    night: f64,
}
impl Default for SeoulIcons {
    fn default() -> Self {
        Self { mesh: None, drawn: None, active: [false; SITES.len()], night: f64::NAN }
    }
}
impl SeoulIcons {
    /// Which towers stand in for the detailed ones seen from a point.
    fn visible(x: f64, z: f64) -> [bool; SITES.len()] {
        SITES.map(|(_, u, v, _, _, far)| {
            let d2 = (x - u) * (x - u) + (z - v) * (z - v);
            d2 < 12500. * 12500. && (!far || d2 >= 3200. * 3200.)
        })
    }
    pub fn update(
        &mut self, sink: &mut dyn SceneSink, kit: &Surfaces, ground: &dyn Fn(f64, f64) -> f64, x: f64, z: f64, mode: LightMode,
        visible: bool,
    ) {
        let night = match mode {
            LightMode::Day => 0.,
            LightMode::Dusk => 0.47,
            LightMode::Night => 1.,
        };
        if night != self.night {
            self.night = night;
            if kit.has(ICONS) {
                kit.edit(ICONS, false, |m| m.set_param("iconNight", night));
            } else {
                let material = Material { vertex_colors: true, ..Material::basic() };
                kit.set("seoul-icons", material.with_program(Program("seoul-icons"), vec![("iconNight", night.into())]));
            }
        }
        let on = if visible { Self::visible(x, z) } else { [false; SITES.len()] };
        if self.active == on {
            return;
        }
        self.active = on;
        let any = on.contains(&true);
        if let Some((id, drawn)) = self.drawn
            && (!any || drawn == on)
        {
            sink.set_draw_visible(id, 0, any);
            return;
        }
        if !any {
            return;
        }
        let (whole, starts) = self.mesh.get_or_insert_with(|| Cluster::whole(ground));
        let indices = starts.windows(2).zip(on).filter(|(_, on)| *on).flat_map(|(w, _)| &whole.indices[w[0]..w[1]]).copied().collect();
        let mut draw = Draw::new(Geometry { indices, ..whole.clone() }, ICONS);
        draw.layers |= MIRROR_LAYER;
        let mut model = Model::default();
        model.push(draw);
        let id = sink.insert(model);
        if let Some((old, _)) = self.drawn.replace((id, on)) {
            sink.remove(old);
        }
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        if let Some((id, _)) = self.drawn.take() {
            sink.remove(id);
        }
        *self = Self::default();
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn whole(ground: &dyn Fn(f64, f64) -> f64) -> crate::oracle::Value {
        (&Cluster::whole(ground).0).into()
    }
}
