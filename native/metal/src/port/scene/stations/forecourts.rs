//! What stands on the squares before the station buildings: trees in stone
//! beds, bicycle roofs, stone bollards, benches, pavilions and parked cars.
//! Which of them a square has follows its photographs, named beside each row.
//! Where they stand on it is an estimate, clear of the way to the doors.
use super::house_parts::{Site, Spot};
use crate::geom::{Geometry, Matrix4, TorusGeometry, Vector3};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, Random, random};
use crate::scene::gyeongwon_station::park_car;
use crate::scene::open_concrete;
use crate::scene::pine::pine;
use crate::scene::props::weathered::sky;
use crate::scene::road_models::RoadVehicle;
use crate::scene::seoul_facades::{FOLIAGE, tree};
use std::cell::Cell;
use std::sync::{Arc, LazyLock};

/// Places are shares: across, from -1 to 1 between the edges of the paving, and
/// out, from 0 at the building to 1 at the street.
#[derive(Clone, Copy)]
enum Thing {
    /// A Korean pine in a stone bed.
    Pine(f64, f64, f64),
    /// A zelkova or another round crown in a square bed.
    Tree(f64, f64, f64),
    /// A small tree in a wooden tub that widens upwards.
    Tub(f64, f64, f64),
    /// Clipped shrubs from one place to another.
    Hedge([f64; 2], [f64; 2]),
    /// A curved roof over bicycles: centre, length in metres and its panes.
    Bikes(f64, f64, f64, u32),
    /// Four posts under a pyramid roof, with benches.
    Pavilion(f64, f64, u32),
    /// Stone bollards from one share to another along the street.
    Bollards(f64, f64),
    Bench(f64, f64),
    /// Beams on posts over benches.
    Pergola(f64, f64, u32),
    /// Cars side by side: the first place and their number.
    Cars(f64, f64, u32),
}
use Thing::*;

pub const TEAL: u32 = 0x4f9a83;
pub const SMOKE: u32 = 0x5d6467;
const CLEAR: u32 = 0x9dbcc4;
const TILES: u32 = 0x4b4744;
const SHINGLE: u32 = 0x7b4a3a;

fn things(code: &str) -> &'static [Thing] {
    match code {
        // 37824, 34355
        "K125" => &[Tree(-0.9, 0.2, 7.), Tree(-0.9, 0.55, 7.5), Tree(0.88, 0.75, 7.), Bikes(0.72, 0.16, 12., SMOKE), Hedge([0.95, 0.35], [0.95, 0.65])],
        // 38001, 38002
        "K128" => &[Pergola(0.74, 0.3, 0x8d4a3c), Tree(0.9, 0.62, 7.), Tree(-0.88, 0.22, 7.), Tree(-0.88, 0.5, 6.5), Bollards(-0.4, 0.95), Hedge([0.95, 0.1], [0.95, 0.5])],
        // 31782, 34366
        "K130" => &[Bikes(-0.72, 0.4, 9., SMOKE), Tree(0.75, 0.35, 7.5), Tree(0.92, 0.75, 7.)],
        // 37968
        "K131" => &[Hedge([-0.95, 0.15], [-0.95, 0.85]), Tree(0.9, 0.3, 6.5), Hedge([0.7, 0.95], [0.95, 0.95])],
        // 34365, 37959
        "K132" => &[Pavilion(0.72, 0.32, TILES), Pine(-0.9, 0.35, 8.), Pine(0.93, 0.7, 8.5), Bollards(0.2, 0.95), Bikes(-0.72, 0.14, 9., SMOKE), Hedge([0.5, 0.1], [0.95, 0.1])],
        // 19395
        "K133" => &[Tree(0.72, 0.4, 4.5), Tree(0.88, 0.7, 4.5), Hedge([0.6, 0.6], [0.95, 0.6]), Hedge([0.6, 0.85], [0.95, 0.85])],
        // 34363, 31769
        "K134" => &[Pine(-0.9, 0.2, 8.5), Pine(-0.78, 0.5, 9.), Pine(0.92, 0.45, 8.5), Bikes(0.68, 0.2, 9., TEAL), Hedge([0.45, 0.62], [0.95, 0.62])],
        // 34361
        "K136" => &[Bikes(0.6, 0.14, 15., TEAL), Tree(0.93, 0.2, 7.), Tree(0.93, 0.5, 7.5), Hedge([-0.95, 0.1], [-0.95, 0.6])],
        // 34969, 31753
        "K138" => &[Tree(0.6, 0.6, 7.), Bench(0.6, 0.85), Tree(-0.9, 0.35, 8.), Cars(0.85, 0.2, 3)],
        // 28540, 27021, 27022
        "K316" => &[Tree(-0.75, 0.55, 6.), Tree(0.4, 0.6, 5.5), Tree(0.85, 0.3, 6.), Tree(-0.4, 0.8, 5.5), Bollards(-0.95, 0.95), Hedge([-0.95, 0.72], [-0.8, 0.72])],
        // Tubs on the square (1360, 34394), a shelter of dark posts in the grove
        // along the street (38567) and a green roof over bicycles (34394).
        "K317" => &[
            Tub(-0.12, 0.2, 5.5),
            Tub(0.14, 0.3, 4.5),
            Tub(0.42, 0.18, 3.),
            Pergola(-0.5, 0.66, 0x4a3026),
            Tree(-0.9, 0.5, 7.),
            Tree(-0.9, 0.78, 7.5),
            Tree(-0.24, 0.72, 6.5),
            Tree(-0.7, 0.9, 7.),
            Tree(-0.1, 0.92, 7.),
            Bikes(0.6, 0.62, 15., TEAL),
            Tree(0.3, 0.9, 6.5),
            Tree(0.92, 0.88, 7.),
        ],
        // 53679, 30985
        "K318" => &[Bikes(-0.72, 0.18, 9., TEAL), Bikes(0.72, 0.18, 9., TEAL), Pine(-0.93, 0.45, 8.), Pine(0.93, 0.45, 8.5), Pine(0.93, 0.72, 7.5)],
        // 38549
        "K320" => &[Pergola(0.7, 0.4, 0x6a5444), Hedge([0.95, 0.15], [0.95, 0.8]), Tree(-0.9, 0.3, 6.)],
        // 36898, 41496
        "K321" => &[Pavilion(0.74, 0.35, SHINGLE), Pine(0.93, 0.65, 8.5), Pine(-0.92, 0.3, 8.)],
        // 33318, 42272, 42266
        "K323" => &[Tree(-0.88, 0.35, 6.5), Pine(0.9, 0.3, 7.), Tree(0.75, 0.72, 6.), Bollards(-0.3, 0.95)],
        // 24270, 31318
        "K324" => &[Tree(-0.9, 0.25, 8.), Tree(-0.9, 0.6, 7.5), Tree(0.9, 0.25, 8.), Tree(0.9, 0.6, 7.5), Hedge([0.75, 0.15], [0.75, 0.7]), Bench(-0.7, 0.35), Bench(-0.7, 0.55)],
        // 34289, 31324, 46861
        "K325" => &[Tree(-0.6, 0.45, 6.5), Tree(0.45, 0.5, 6.), Tree(0.85, 0.3, 6.5), Tree(-0.85, 0.2, 6.), Bikes(0.7, 0.12, 9., CLEAR), Bench(0.6, 0.72), Pergola(0.2, 0.82, 0xe4e7e7)],
        // 24717, 46879
        "K326" => &[Pine(0.8, 0.2, 9.), Hedge([0.5, 0.2], [0.95, 0.2]), Pine(-0.9, 0.3, 8.)],
        // 34516, 20631
        "K327" => &[Bikes(0.68, 0.35, 9., TEAL), Tree(0.93, 0.7, 5.), Tree(-0.9, 0.4, 5.), Hedge([-0.95, 0.1], [-0.5, 0.1])],
        // 25601, 25602, 34532
        "K328" => &[Bikes(-0.72, 0.2, 9., TEAL), Tree(0.6, 0.72, 4.), Tree(0.8, 0.72, 4.2), Pine(0.9, 0.4, 4.5), Cars(0.55, 0.15, 3)],
        // 34514, 32946, 28257
        "K329" => &[Tree(0.72, 0.4, 5.), Tree(0.9, 0.7, 5.), Tree(-0.9, 0.35, 5.), Hedge([0.6, 0.2], [0.95, 0.2])],
        // 32942, 20264
        "K330" => &[Bikes(0.7, 0.16, 12., TEAL), Tree(-0.8, 0.3, 6.), Tree(0.55, 0.6, 6.), Tree(0.9, 0.75, 6.), Bench(0.7, 0.42), Bollards(-0.2, 0.95)],
        // 34510
        "K331" => &[Pavilion(-0.72, 0.3, SHINGLE), Pine(0.72, 0.3, 9.), Pine(0.9, 0.45, 9.5), Bench(0.55, 0.5), Bench(0.7, 0.56), Hedge([0.6, 0.38], [0.95, 0.38])],
        // 34509
        "K333" => &[Pine(-0.88, 0.35, 7.), Pine(0.9, 0.55, 7.5), Hedge([0.6, 0.3], [0.95, 0.3])],
        // 25041
        "K334" => &[Tree(-0.88, 0.7, 8.), Hedge([-0.95, 0.12], [-0.95, 0.6]), Hedge([0.95, 0.12], [0.95, 0.9]), Tree(0.88, 0.8, 7.)],
        // 31397
        "K335" => &[Pine(-0.9, 0.3, 9.), Pine(-0.75, 0.6, 9.5), Pine(0.92, 0.62, 9.), Bikes(0.7, 0.25, 9., TEAL)],
        // 28261, 28255
        "P124" => &[Pine(-0.88, 0.8, 8.5), Pine(0.6, 0.85, 9.), Pine(0.9, 0.85, 8.5), Hedge([0.5, 0.95], [0.95, 0.95])],
        // 31599, 34332
        "P125" => &[Tree(0.6, 0.6, 6.5), Pine(0.9, 0.3, 9.), Pine(0.9, 0.42, 9.5), Pine(0.9, 0.54, 9.), Bikes(-0.72, 0.22, 7., CLEAR), Tree(-0.88, 0.7, 6.5)],
        // 27067, 27068
        "P128" => &[Tree(-0.85, 0.2, 7.5), Tree(-0.85, 0.5, 7.), Tree(0.85, 0.2, 7.5), Tree(0.85, 0.5, 7.), Tree(0.5, 0.88, 6.), Bikes(0.62, 0.1, 7., CLEAR)],
        // 34411, 38868
        "P129" => &[Bikes(0.55, 0.3, 18., SMOKE), Cars(0.35, 0.75, 4), Tree(-0.9, 0.4, 5.5)],
        // 34483, 19397
        "P130" => &[Pine(-0.9, 0.85, 8.), Pine(0.4, 0.9, 8.), Pine(0.65, 0.9, 8.5), Pine(0.9, 0.9, 8.)],
        // 27069
        "P131" => &[Pine(-0.88, 0.45, 9.5), Tree(0.88, 0.45, 9.), Tree(0.92, 0.8, 8.)],
        // 37243
        "P132" => &[Pavilion(0.7, 0.45, TILES), Tree(0.5, 0.35, 6.5), Tree(0.92, 0.5, 7.), Pine(0.9, 0.2, 9.), Hedge([0.45, 0.68], [0.95, 0.68])],
        // 37222, 34313
        "P134" => &[Pine(0.88, 0.85, 9.5), Hedge([0.7, 0.92], [0.95, 0.92]), Tree(-0.9, 0.3, 7.), Pavilion(0.8, 0.35, SHINGLE)],
        // 53695, 28904
        "P137" => &[Hedge([0.95, 0.1], [0.95, 0.9]), Tree(0.85, 0.3, 6.), Tree(0.85, 0.65, 6.5), Pine(-0.92, 0.3, 8.)],
        // 34336, 31619
        "P138" => &[Pine(0.85, 0.35, 7.5), Pine(-0.9, 0.3, 8.), Tree(0.9, 0.75, 6.5), Hedge([0.6, 0.6], [0.95, 0.6])],
        _ => &[],
    }
}

struct Square<'a> {
    site: &'a Site<'a>,
    /// Height of the paving above the building's base at u and v.
    land: &'a dyn Fn(f64, f64) -> f64,
    rng: Random,
}
impl Square<'_> {
    fn free(&self, u: f64, v: f64, clear: f64) -> bool {
        let p = self.site.at([u, v, 0.]);
        !self.site.b.on_street(p.x, p.z, clear)
    }
    /// For what stands under the sky. Rain and snow leave the plain finishes alone, which
    /// `Site::box_` keeps for what is below a roof.
    fn box_(&self, key: Mat, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32) {
        let [flat, steel] = sky(self.site.b);
        let key = match key {
            Mat::BASE => flat,
            Mat::STEEL => steel,
            Mat::GRANITE => open_concrete::granite(self.site.b),
            _ => key,
        };
        self.site.box_(key, u, v, y, along, deep, high, color);
    }
    fn bollard(&self, u: f64, v: f64, y: f64) {
        self.box_(Mat::GRANITE, u, v, y + 0.3, 0.3, 0.3, 0.72, 0x9a9890);
    }
    /// A grass bed inside a granite kerb.
    fn bed(&self, u: f64, v: f64, y: f64, wide: f64) {
        self.box_(Mat::GRANITE, u, v, y + 0.02, wide, wide, 0.32, 0xa7a6a0);
        self.box_(crate::scene::season::turf(self.site.b, Mat::BASE), u, v, y + 0.19, wide - 0.3, wide - 0.3, 0.04, 0x5d6b3c);
    }
    fn tub(&self, u: f64, v: f64, y: f64) {
        const WOOD: u32 = 0x74402c;
        self.box_(Mat::BASE, u, v, y + 0.05, 0.8, 0.8, 0.12, 0x3f2a22);
        for i in js::range(0., 5.) {
            let wide = 0.96 + i * 0.075;
            self.box_(Mat::BASE, u, v, y + 0.19 + i * 0.15, wide, wide, 0.145, WOOD);
        }
        self.box_(Mat::BASE, u, v, y + 0.9, 1.38, 1.38, 0.1, 0x633423);
        self.box_(Mat::BASE, u, v, y + 0.955, 1.16, 1.16, 0.02, 0x4a3b2c);
    }
    fn bench(&self, u: f64, v: f64, y: f64) {
        for k in [-1., 0., 1.] {
            self.box_(Mat::BASE, u, v + k * 0.14, y + 0.44, 1.7, 0.12, 0.05, 0x8a5b38);
        }
        for o in [-0.65, 0.65] {
            self.box_(Mat::STEEL, u + o, v, y + 0.21, 0.07, 0.4, 0.42, 0x55595c);
        }
    }
    /// Posts behind, ribs bent over the wheels and panes between them.
    fn bikes(&self, u: f64, v: f64, y: f64, long: f64, pane: u32) {
        let s = self.site;
        let bays = js::max(1., js::round(long / 3.));
        // From the post over the row: out and up.
        let arc: Vec<[f64; 2]> = js::range_to(0., 6.)
            .map(|i| {
                let t = PI * (0.08 + 0.72 * i / 6.);
                [0.95 - 1.15 * js::cos(t), 1.55 + 0.85 * js::sin(t)]
            })
            .collect();
        for i in js::range_to(0., bays) {
            let x = u + long * (i / bays - 0.5);
            s.rod([x, v - 0.2, y], [x, v + arc[0][0], y + arc[0][1]], 0.05, 0xb9bfc1);
            for w in arc.windows(2) {
                s.rod([x, v + w[0][0], y + w[0][1]], [x, v + w[1][0], y + w[1][1]], 0.035, 0xb9bfc1);
            }
        }
        let (l, r) = (u - long / 2., u + long / 2.);
        for w in arc.windows(2) {
            let p = |x: f64, [o, h]: [f64; 2]| s.at([x, v + o, y + h + 0.05]);
            s.b.quad(Mat::GLASS, p(l, w[0]), p(r, w[0]), p(r, w[1]), p(l, w[1]), pane, 1.);
        }
        s.rod([l, v + 0.35, y + 0.45], [r, v + 0.35, y + 0.45], 0.025, 0x9aa1a4);
        let mut x = l + 0.4;
        while x < r - 0.3 {
            if self.rng.next() < 0.78 {
                self.bicycle(x, v + 0.95, y);
            }
            x += 0.62;
        }
    }
    fn bicycle(&self, u: f64, v: f64, y: f64) {
        static WHEEL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(TorusGeometry(&[0.31, 0.022, 4., 14.]).bound()));
        const PAINTS: [u32; 6] = [0x2c3a66, 0x8b2f2a, 0x33373a, 0xc9cccb, 0x2f6b55, 0x7a7f82];
        let paint = PAINTS[(self.rng.next() * 6.) as usize];
        let s = self.site;
        let lean = 0.05 + self.rng.next() * 0.05;
        let turn = js::atan2(-s.out[1], s.out[0]);
        for o in [-0.52, 0.52] {
            let p: Vector3 = s.at([u, v + o, y + 0.33]);
            s.b.add(&WHEEL, Mat::BASE, &Matrix4::new().make_rotation_y(turn).set_position(p.x, p.y, p.z), 0x25282a);
        }
        let at = |o: f64, h: f64| -> Spot { [u + lean * h, v + o, y + h] };
        let (rear, front, crank, saddle, head) = (at(0.52, 0.33), at(-0.52, 0.33), at(0.08, 0.3), at(0.22, 0.82), at(-0.36, 0.86));
        for (p, q) in [(rear, crank), (rear, saddle), (crank, saddle), (crank, head), (saddle, head), (front, head)] {
            s.rod(p, q, 0.016, paint);
        }
        s.box_(Mat::RUBBER, u + lean * 0.9, v + 0.24, y + 0.9, 0.13, 0.25, 0.06, 0x202224);
        s.box_(Mat::STEEL, u + lean, v - 0.36, y + 1., 0.52, 0.04, 0.04, 0xaab0b2);
    }
    fn pavilion(&self, u: f64, v: f64, y: f64, roof: u32) {
        let s = self.site;
        s.box_(Mat::GRANITE, u, v, y + 0.1, 4., 4., 0.3, 0xaaa79f);
        for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            s.box_(Mat::BASE, u + a * 1.55, v + b * 1.55, y + 1.5, 0.2, 0.2, 2.6, 0x6d4531);
        }
        for o in [-1.55, 1.55] {
            s.box_(Mat::BASE, u, v + o, y + 2.7, 3.4, 0.14, 0.2, 0x6d4531);
            s.box_(Mat::BASE, u + o, v, y + 2.7, 0.14, 3.4, 0.2, 0x6d4531);
        }
        s.box_(Mat::BASE, u, v - 1.4, y + 0.66, 2.9, 0.4, 0.06, 0x8a5b38);
        for o in [-1.4, 1.4] {
            s.box_(Mat::BASE, u + o, v, y + 0.66, 0.4, 2.9, 0.06, 0x8a5b38);
        }
        // Eaves turned up at the corners under a steep crown.
        let (low, top) = (y + 2.72, [u, v, y + 4.35]);
        let corner = |a: f64, b: f64| [u + a * 2.5, v + b * 2.5, low + 0.14];
        let edge = |a: f64, b: f64| [u + a * 2.4, v + b * 2.4, low];
        let ring = [corner(-1., -1.), edge(0., -1.), corner(1., -1.), edge(1., 0.), corner(1., 1.), edge(0., 1.), corner(-1., 1.), edge(-1., 0.)];
        for i in 0..8 {
            let (p, q) = (ring[i], ring[(i + 1) % 8]);
            s.quad(roof, &[p, q, top]);
            s.quad(roof, &[q, p, top]);
            let under: Spot = [u, v, y + 3.1];
            s.quad(0x5b3a2a, &[q, p, under]);
            s.quad(0x5b3a2a, &[p, q, under]);
        }
        self.box_(Mat::BASE, u, v, y + 4.42, 0.24, 0.24, 0.4, roof);
    }
    fn pergola(&self, u: f64, v: f64, y: f64, wood: u32) {
        for a in [-3., 0., 3.] {
            for o in [-1.1, 1.1] {
                self.box_(Mat::BASE, u + a, v + o, y + 1.25, 0.17, 0.17, 2.6, wood);
            }
        }
        for o in [-1.1, 1.1] {
            self.box_(Mat::BASE, u, v + o, y + 2.62, 7., 0.1, 0.2, wood);
        }
        for i in js::range_to(-8., 8.) {
            self.box_(Mat::BASE, u + i * 0.42, v, y + 2.76, 0.08, 3., 0.13, wood);
        }
        for a in [-1.5, 1.5] {
            self.bench(u + a, v - 0.7, y);
        }
    }
    fn hedge(&self, [u, v]: [f64; 2], [p, q]: [f64; 2]) {
        let b = self.site.b;
        let n = js::max(1., js::round(js::hypot(&[p - u, q - v]) / 0.7));
        for i in js::range_to(0., n) {
            let (x, z) = (u + (p - u) * i / n, v + (q - v) * i / n);
            let foot = self.site.at([x, z, (self.land)(x, z)]);
            tree(b, foot.x, foot.y, foot.z, 1.25 + self.rng.next() * 0.25, &self.rng, 1.15, true);
        }
    }
}

/// The curved roof and its bicycles on their own, in map metres. `out` points
/// from the posts to the open side.
pub fn cycles(b: &Batch, [x, base, z]: [f64; 3], along: [f64; 2], out: [f64; 2], long: f64, pane: u32) {
    let Some(first) = b.course.stations.first() else { return };
    let zero = || Cell::new(0.);
    let yaw = js::atan2(-out[1], out[0]);
    let (blocks, slopes) = (Default::default(), Default::default());
    let site = &Site { b, stop: &first.stop, exits: &[], x, z, base, along, out, yaw, d: 0., q: 0., s: 1., turned: false, rail: 0., half: zero(), front: zero(), blocks, slopes };
    Square { site, land: &|_, _| 0., rng: random(x.abs() + z.abs()) }.bikes(0., 0., 0., long, pane);
}

/// `half` and `deep` are the size of the paving, which starts at `front`.
pub fn forecourt(site: &Site, half: f64, front: f64, deep: f64, land: &dyn Fn(f64, f64) -> f64) {
    let list = things(&site.stop.code);
    if list.is_empty() {
        return;
    }
    let b = site.b;
    let square = Square { site, land, rng: random(site.x.abs() + site.z.abs()) };
    let green = b.kit.has(FOLIAGE);
    let place = |x: f64, y: f64| (x * half, front + y * deep);
    for &thing in list {
        match thing {
            Pine(x, y, h) | Tree(x, y, h) => {
                let (u, v) = place(x, y);
                if !green || !square.free(u, v, 1.6) {
                    continue;
                }
                let base = land(u, v);
                square.bed(u, v, base, 2.);
                let p = site.at([u, v, base + 0.15]);
                if matches!(thing, Pine(..)) {
                    pine(b, p.x, p.y, p.z, h, &square.rng);
                } else {
                    tree(b, p.x, p.y, p.z, h, &square.rng, h * 0.8, false);
                }
            }
            Tub(x, y, h) => {
                let (u, v) = place(x, y);
                if square.free(u, v, 1.) {
                    let base = land(u, v);
                    square.tub(u, v, base);
                    if green {
                        let p = site.at([u, v, base + 0.94]);
                        tree(b, p.x, p.y, p.z, h, &square.rng, h * 0.6, false);
                    }
                }
            }
            Hedge([x, y], [p, q]) => {
                if green {
                    let ((u, v), (s, t)) = (place(x, y), place(p, q));
                    square.hedge([u, v], [s, t]);
                }
            }
            Bikes(x, y, long, pane) => {
                let (u, v) = place(x, y);
                let u = js::sign(u) * js::max(js::abs(u) - js::max(0., js::abs(u) + long / 2. - half), 0.);
                if square.free(u, v, 2.) && square.free(u - long / 2., v, 1.) && square.free(u + long / 2., v, 1.) {
                    square.bikes(u, v, land(u, v), long, pane);
                }
            }
            Pavilion(x, y, roof) => {
                let (u, v) = place(x, y);
                if square.free(u, v, 3.) {
                    square.pavilion(u, v, land(u, v), roof);
                }
            }
            Pergola(x, y, wood) => {
                let (u, v) = place(x, y);
                if square.free(u, v, 3.6) {
                    square.pergola(u, v, land(u, v), wood);
                }
            }
            Bench(x, y) => {
                let (u, v) = place(x, y);
                if square.free(u, v, 1.) {
                    square.bench(u, v, land(u, v));
                }
            }
            Bollards(x, y) => {
                let (from, to) = (x * half, y * half);
                let n = js::max(1., js::round((to - from) / 1.6));
                let v = front + deep - 2.2;
                for i in js::range_to(0., n) {
                    let u = from + (to - from) * i / n;
                    if square.free(u, v, 0.4) {
                        square.bollard(u, v, land(u, v));
                    }
                }
            }
            Cars(x, y, n) => {
                const KINDS: [RoadVehicle; 4] = [RoadVehicle::Sedan, RoadVehicle::Suv, RoadVehicle::Sedan, RoadVehicle::Van];
                const PAINTS: [u32; 5] = [0xe6e7e5, 0x25282c, 0x8c9195, 0xf1f1ee, 0x3a4a66];
                let (u, v) = place(x, y);
                for i in 0..n {
                    let u = u + (i as f64 - (n as f64 - 1.) / 2.) * 2.6;
                    if !square.free(u, v, 2.4) {
                        continue;
                    }
                    let p = site.at([u, v, land(u, v) + 0.02]);
                    let kind = KINDS[(square.rng.next() * 4.) as usize];
                    let paint = PAINTS[(square.rng.next() * 5.) as usize];
                    park_car(b, p, site.yaw + PI / 2., kind, paint);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::Stop;
    use crate::material::WEB_LOOK;
    use crate::model::Draw;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::weather::WeatherEffects;
    use std::cell::Cell;

    /// Heights of what `build` puts up out of boxes, and whether the snow lies on it.
    fn snowed(build: impl Fn(&Square)) -> Vec<(f64, bool)> {
        let b = batch();
        open_concrete::load(&b.kit);
        let site = Site {
            b: &b,
            stop: &Stop::default(),
            exits: &[],
            x: 0.0_f64,
            z: 0.0_f64,
            base: 0.0_f64,
            along: [1.0_f64, 0.0_f64],
            out: [0.0_f64, 1.0_f64],
            yaw: 0.0_f64,
            d: 0.0_f64,
            q: 0.0_f64,
            s: 1.0_f64,
            turned: false,
            rail: 0.0_f64,
            half: Cell::new(0.0_f64),
            front: Cell::new(0.0_f64),
            blocks: std::cell::RefCell::default(),
            slopes: std::cell::RefCell::default(),
        };
        build(&Square { site: &site, land: &|_, _| 0.0_f64, rng: random(1.0_f64) });
        let kit = b.kit.clone();
        WeatherEffects { ground: [0.0_f64, 1.0_f64], ..WeatherEffects::default() }.cover_ground(&kit, std::iter::empty(), None);
        let white = |d: &Draw| kit.material(d.material).weather.is_some();
        let draws = b.finish().draws;
        let boxes = draws.iter().filter(|d| [Mat::BASE, Mat::STEEL, Mat::GRANITE].contains(&d.material) || white(d));
        boxes.flat_map(|d| d.instances.iter().map(move |i| (i.matrix().elements[13], white(d)))).collect()
    }

    /// The web has no cover on these, so the default run only sees that nothing changes there.
    #[test]
    fn snow_lies_on_the_benches_of_a_square_and_not_in_its_pavilion() {
        let bench = snowed(|s| s.bench(0.0_f64, 0.0_f64, 0.0_f64));
        let pergola = snowed(|s| s.pergola(0.0_f64, 0.0_f64, 0.0_f64, 0x6a5444));
        assert_eq!((bench.len(), pergola.len()), (5_usize, 35_usize));
        assert!(bench.iter().chain(&pergola).all(|(_, white)| *white != WEB_LOOK), "{bench:?} {pergola:?}");
        // The stones: a bollard, and the kerb of a bed, which is lower than its grass.
        let bollard = snowed(|s| s.bollard(0.0_f64, 0.0_f64, 0.0_f64));
        assert!(bollard.len() == 1_usize && bollard[0].1 != WEB_LOOK, "{bollard:?}");
        let bed = snowed(|s| s.bed(0.0_f64, 0.0_f64, 0.0_f64, 2.0_f64));
        let kerb: Vec<_> = bed.iter().filter(|(y, _)| *y < 0.1_f64).collect();
        assert!(kerb.len() == 1_usize && kerb[0].1 != WEB_LOOK, "{bed:?}");
        // All but the knob on the crown is below the roof, the floor of stone too.
        let pavilion = snowed(|s| s.pavilion(0.0_f64, 0.0_f64, 0.0_f64, TILES));
        assert_eq!(pavilion.len(), 13_usize);
        assert!(pavilion.iter().all(|(y, white)| *white == (!WEB_LOOK && *y > 4.0_f64)), "{pavilion:?}");
    }
}
