//! The trees and earth bunds of src/scene/seoul-land.ts: `root`, `plant`,
//! `forest`, `grove` and the bunds in `stream`. Each 250 m cell is a pure
//! function of the map, so cells can be built on any thread.
use super::clearance::Clearance;
use super::farmland::{Lot, soil_shade};
use super::fields::embankments;
use super::geometry::{Batch, PI, Random, random};
use super::hanyang_seoul::campus_offset;
use super::land::{Cell, Land};
use super::oksu_bank::oksu_path;
use super::riverside::SeoulWater;
use super::seoul_facades::{SeoulBlock, tree};
use super::seoul_landmarks::{pavement, ridge_roof};
use super::stations::gyeyang_front::gyeyang_plot;
use super::stations::exit_court::court_ground;
use super::stations::design_plaza::design_ground;
use super::stations::line34_squares::square_ground;
use super::stations::line78_town::landmark_ground;
use super::stations::lot::lot_ground;
use super::ttukseom::ttukseom_paved;
use super::unyeon_woods::unyeon_woods;
use super::woodland::{Woodland, woodland};
use crate::course::Course;
use crate::geom::*;
use crate::js::{cos, hypot, max, sin, upto};
use crate::material::Mat;
use crate::seoul::cover::Cover;
use std::sync::{Arc, LazyLock};

/// What the plants of a line have to respect.
#[derive(Clone, Copy)]
pub struct Planting<'a> {
    pub course: &'a Course,
    pub land: &'a dyn Land,
    /// With the mapped rivers, `RiverCover::cover`.
    pub cover: &'a Cover,
    pub envelope: &'a Clearance,
    pub water: &'a SeoulWater,
    pub woodland: &'a Woodland,
    /// `jeongok_lots` on the roads of the line.
    pub hamlet: &'a [Lot],
}

/// A dominant tree of the forest, kept through changes of detail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crown {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub h: f64,
    pub w: f64,
    pub salt: f64,
}

impl Planting<'_> {
    /// `type(x, z)`: the land cover, with the Anyangcheon as water.
    fn class(&self, x: f64, z: f64) -> u8 {
        if self.land.water(x, z) { 1 } else { self.cover.at(x, z) }
    }
    /// The height to plant at, or none where nothing may grow.
    fn root(&self, x: f64, z: f64, width: f64) -> Option<f64> {
        let code = self.course.line.code.as_str();
        if code == "K7" && ttukseom_paved(x, z) || matches!(code, "Kc" | "K3") && oksu_path(x, z) || code == "Ka" && gyeyang_plot(x, z)
            || lot_ground(code, x, z)
            || court_ground(x, z, width)
            || landmark_ground(x, z, width)
            || design_ground(x, z, width)
            || square_ground(x, z, width)
        {
            return None;
        }
        let span = 1.26 * width;
        if !self.land.planting_clear(x, z, width) || self.envelope.floor(x, z, span, span, 0.) != f64::NEG_INFINITY {
            return None;
        }
        let y = pavement(self.land, x, z);
        (y >= 6. || y > 0.5 && code == "Ke" && self.water.tidal_grove(x, z, 0.63 * width)).then_some(y)
    }
    fn shade(&self, b: &Batch, x: f64, y: f64, z: f64, size: f64) {
        soil_shade(b, |x, z| pavement(self.land, x, z), x, y, z, size);
    }
    fn plant(&self, b: &Batch, x: f64, z: f64, height: f64, width: f64, seed: &Random, shade: bool) {
        let Some(y) = self.root(x, z, width) else { return };
        tree(b, x, y, z, height, seed, width, true);
        if shade {
            self.shade(b, x, y, z, width);
        }
    }

    pub fn crowns(&self, (i, j): Cell) -> Vec<Crown> {
        let mut out = vec![];
        let seed = random((i * 1943 - j * 2743) as f64);
        for a in 0..12 {
            for d in 0..12 {
                let x = (i as f64 + (a as f64 + seed.next()) / 12.) * 250.;
                let z = (j as f64 + (d as f64 + seed.next()) / 12.) * 250.;
                if self.class(x, z) != 2 {
                    continue;
                }
                let canopy = 0.5 + 0.24 * sin(x * 0.047 + z * 0.012) + 0.26 * sin(z * 0.08 - x * 0.026);
                let h = 7.6 + canopy * 5.1 + seed.next() * 4.5;
                let w = h * (0.74 + seed.next() * 0.38);
                let root = self.root(x, z, w);
                let salt = seed.next() * 4294967296.;
                out.extend(root.map(|y| Crown { x, y, z, h, w, salt }));
            }
        }
        out
    }
    /// ITX cab xd6NO3G6Lh8 (1400 s). Broken canopy on the slopes, lower
    /// thickets in the gaps.
    fn forest(&self, b: &Batch, cell: Cell) {
        for Crown { x, y, z, h, w, salt } in self.crowns(cell) {
            let local = random(salt);
            tree(b, x, y, z, h, &local, w, true);
            self.shade(b, x, y, z, w);
            let n = (h * 0.21 + local.next()).floor() as i32;
            let angle = local.next() * PI * 2.;
            for t in 0..n {
                let r = 5.2 + local.next() * 6.3;
                let theta = angle + t as f64 * 2.4 + local.next() * 0.64;
                let (tx, tz) = (x + r * cos(theta), z + r * sin(theta));
                if self.class(tx, tz) != 2 {
                    continue;
                }
                let height = h * (0.42 + local.next() * 0.45);
                let width = height * (0.7 + local.next() * 0.48);
                self.plant(b, tx, tz, height, width, &local, true);
                if local.next() < 0.38 {
                    let height = 1.9 + local.next() * 2.8;
                    let width = 3. + local.next() * 2.7;
                    self.plant(b, (tx + x) * 0.5, (tz + z) * 0.5, height, width, &local, false);
                }
            }
        }
    }
    /// The houses of Jeongok in view from a 250 m cell boundary crossing at
    /// (x, z). Each is drawn as a tower of the skyline, then gets its `garden`.
    pub fn houses(&self, x: f64, z: f64) -> impl Iterator<Item = &Lot> {
        // OSM has just one building in this area. Keep the low-rise infill
        // independent of which 250 m road tiles are currently resident.
        let near = (x - 7900.).abs() < 2100. && (z + 51800.).abs() < 2100.;
        self.hamlet.iter().filter(move |&&Lot { x, z, w, l, yaw, .. }| {
            let angle = yaw * 0.001;
            near && self.envelope.floor(x, z, w, l, angle) == f64::NEG_INFINITY && !self.land.on_track(x, z, w, l, angle)
        })
    }
    /// The roof, the contact shadow, the side walls and the trees of a house.
    pub fn garden(&self, b: &Batch, house: &Lot) {
        let Lot { x: tx, z: tz, w, l, yaw, h: eaves, kind } = *house;
        let seed = random(tx * 9183. + tz);
        let ground = self.land.ground(tx, tz);
        if eaves <= 5. && seed.next() < 0.76 {
            let block = SeoulBlock { x: tx, z: tz, w, l, yaw, h: eaves, kind: kind as f64, ..Default::default() };
            ridge_roof(b, &block, ground + eaves, 0x354c4d, 2.);
        }
        self.shade(b, tx, pavement(self.land, tx, tz), tz, max(w, l) * 1.73);
        let a = yaw * 0.001;
        for side in [-1., 1.] {
            let dx = (w * 0.5 + 3.) * side;
            let (px, pz) = (tx + dx * cos(a), tz + dx * sin(a));
            if self.class(px, pz) != 0 || self.envelope.floor(px, pz, 9., 9., 0.) != f64::NEG_INFINITY {
                continue;
            }
            let y = pavement(self.land, px, pz);
            if seed.next() < 0.68 {
                b.block(Mat::BASE, px, y - 0.24, pz, 0.21, 2.6, l + 2., 0x9e998a, -a);
            }
            for i in 0..3 {
                let d = (i as f64 - 1. + seed.next() * 0.4) * l * 0.43;
                let (x, z) = (px - d * sin(a), pz + d * cos(a));
                let h = if i == 1 { 4. + seed.next() * 6. } else { 1.9 + seed.next() * 2.6 };
                self.plant(b, x, z, h, h * 0.64 + 2.5, &seed, false);
            }
        }
    }
    /// All plants of a cell. `seed` goes on to the bunds of the same cell.
    pub fn grove(&self, b: &Batch, cell: Cell, seed: &Random) {
        let (i, j) = cell;
        self.forest(b, cell);
        woodland(self.woodland, self.cover, cell, |x, z, h, w, rng| self.plant(b, x, z, h, w, rng, true));
        unyeon_woods(cell, |x, z, h, w, rng| {
            if self.class(x, z) == 2 {
                self.plant(b, x, z, h, w, rng, false);
            }
        });
        if self.course.closed_circuit() && i == 23 && (j == 3 || j == 4) {
            self.campus(b, j);
        }
        if (29..=33).contains(&i) && (-210..=-207).contains(&j) {
            self.scrub(b, cell, seed);
        }
        for (x, z) in scatter(cell, seed) {
            if self.class(x, z) != 4 || seed.next() >= 0.37 || self.class(x + 8., z - 11.) == 0 {
                continue;
            }
            for n in 0..3 {
                let tx = x + seed.next() * 7. - 3.5;
                let tz = z + seed.next() * 6. - 3.;
                if self.class(tx, tz) == 4 {
                    let height = 1.3 + seed.next() * 2.;
                    let width = 2.3 + seed.next() * 2.4;
                    self.plant(b, tx, tz, height, width, seed, n == 0);
                }
            }
        }
    }
    /// The upper walk crosses the buried tracks. Plant on the actual
    /// hillside only where soil covers the tunnel, never on the exposed slab.
    fn campus(&self, b: &Batch, j: i32) {
        let rng = random((209 + j) as f64);
        let (start, end) = if j == 3 { (954., 1000.) } else { (1000., 1100.) };
        for z in upto(start, end, 4.) {
            for right in [false, true] {
                let v = z + rng.next() * 3.7;
                let east = if right { 9. + rng.next() * 10. } else { -3. + rng.next() * 4. };
                let u = east - campus_offset(0., v);
                let y = self.land.ground(u, v);
                let tall = right && rng.next() < 0.36;
                let w = if tall { 4.8 } else { 2.2 + rng.next() * 1.7 };
                if y < 30.9
                    || !self.land.planting_clear(u, v, w)
                    || self.land.on_track(u, v, w, w, 0.)
                    || self.land.roof_at(u, v) > f64::NEG_INFINITY
                    || self.envelope.floor(u, v, w, w, 0.) > y - 1.4
                {
                    continue;
                }
                let height = if tall { 6.7 + rng.next() * 2. } else { 1.6 + rng.next() * 1.4 };
                tree(b, u, y, v, height, &rng, w, true);
                self.shade(b, u, y, v, w);
            }
        }
    }
    /// Mixed bare ground and scrub between the mapped field edges and the
    /// Jeongok village. Cluster the low brush along ditches, clear of the houses.
    fn scrub(&self, b: &Batch, cell: Cell, seed: &Random) {
        for (x, z) in scatter(cell, seed) {
            let band = sin((x - z * 0.16) * 0.092) + sin(z * 0.17) * 0.31;
            if band < 0.79 || seed.next() < 0.41 || self.class(x, z) != 0 {
                continue;
            }
            let house = self.hamlet.iter().any(|q| (q.x - x).abs() < 17. && (q.z - z).abs() < 17.);
            if house || hypot(&[x - 7648., z + 51480.]) < 66. {
                continue;
            }
            for k in -1..=1 {
                let tx = x + seed.next() * 3. - 1.5;
                let tz = z + 3.1 * k as f64;
                if self.class(tx, tz) != 0 {
                    continue;
                }
                let height = if seed.next() < 0.14 { 4.8 + seed.next() * 4. } else { 1.6 + seed.next() * 2.4 };
                let width = 2.5 + seed.next() * 2.8;
                self.plant(b, tx, tz, height, width, seed, k == 0);
            }
        }
    }
    /// The earth bunds between the paddies, with the odd bush on top.
    pub fn bunds(&self, b: &Batch, cell: Cell, seed: &Random) {
        // Apart from the unit box, so the earth keeps a draw of its own.
        static EARTH: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
        static TONES: LazyLock<[Color; 4]> = LazyLock::new(|| [0x70603a, 0x695934, 0x79743c, 0x666f2e].map(color));
        embankments(self.cover, cell, |x, z| pavement(self.land, x, z), |x, y, z, yaw, slope, r| {
            if b.on_street(x, z, 0.69) || self.envelope.floor(x, z, 4.3, 2., -yaw) != f64::NEG_INFINITY {
                return;
            }
            let turn = *Quaternion::default().set_from_euler(Euler::ordered(0., yaw, slope, Order::YXZ));
            let layer = |y: f64, size: Vector3, tone: usize| {
                b.add(&EARTH, super::season::turf(b, Mat::RUBBER), Matrix4::new().compose(v3(x, y, z), turn, size), TONES[tone]);
            };
            let y = y - 0.09;
            layer(y, v3(4.16, 0.56 + r * 0.11, 0.87), if r < 0.48 { 0 } else { 1 });
            layer(y + 0.237, v3(4.13, 0.224, 0.706), if r < 0.32 { 2 } else { 3 });
            if r < 0.058 {
                let height = 1.3 + seed.next() * 2.25;
                let width = 2.3 + seed.next() * 3.;
                self.plant(b, x, z, height, width, seed, true);
            }
        });
    }
}

/// The forest of a cell beyond the detailed ones: `Planting::crowns` alone,
/// which the caller keeps while the cell stays in view.
pub fn distant_forest(b: &Batch, crowns: &[Crown]) {
    for &Crown { x, y, z, h, w, salt } in crowns {
        tree(b, x, y, z, h, &random(salt), w, true);
    }
}

/// One random point in each of 24 × 24 squares of a cell. The seed is drawn
/// as the points are taken, between what the caller draws.
fn scatter((i, j): Cell, seed: &Random) -> impl Iterator<Item = (f64, f64)> {
    (0..24 * 24).map(move |n| {
        let x = (i as f64 + ((n / 24) as f64 + seed.next()) / 24.) * 250.;
        let z = (j as f64 + ((n % 24) as f64 + seed.next()) / 24.) * 250.;
        (x, z)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Material, Surfaces};
    use crate::oracle::{self, Value, check};
    use crate::scene::farmland::{farm_structures, jeongok_lots};
    use crate::scene::fields::flora;
    use crate::model::Model;
    use crate::scene::land::Surface;
    use crate::scene::oksu_park::oksu_park;
    use crate::scene::stations::iris_garden::iris_garden;
    use crate::oracle::joined;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::street_finish::street_materials;
    use crate::scene::woodland::decode;

    /// The land of scripts/port/cases/scene/seoul-land-planting.mjs.
    struct Made(Cover);
    impl Surface for Made {
        fn ground(&self, x: f64, z: f64) -> f64 {
            24. + 18. * sin(x * 0.0071 + z * 0.0043)
        }
    }
    impl Land for Made {
        fn water(&self, x: f64, z: f64) -> bool {
            self.0.at(x, z) == 1
        }
        fn planting_clear(&self, x: f64, z: f64, w: f64) -> bool {
            ((x / 37.).floor() + (z / 53.).floor()) % 4. != 0. || w < 2.5
        }
        fn on_track(&self, x: f64, z: f64, w: f64, _: f64, _: f64) -> bool {
            (((x + w) / 61.).floor() + (z / 47.).floor()) % 5. == 0.
        }
        fn roof_at(&self, x: f64, z: f64) -> f64 {
            if (x / 29. + z / 31.).floor() % 6. == 0. { 40. } else { f64::NEG_INFINITY }
        }
    }
    fn near(rows: &[[f64; 5]], x: f64, z: f64, gap: f64) -> bool {
        let cell = |v: f64| (v / 40.).floor();
        rows.iter().any(|&[a, b, c, d, w]| {
            let r = w * 0.5 + 5.;
            let within = |v: f64, p: f64, q: f64| (cell(p.min(q) - r)..=cell(p.max(q) + r)).contains(&cell(v));
            let (dx, dz) = (c - a, d - b);
            let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
            let (px, pz, reach) = (x - a - t * dx, z - b - t * dz, w * 0.5 + gap);
            within(x, a, c) && within(z, b, d) && px * px + pz * pz < reach * reach
        })
    }

    #[test]
    fn same_as_web() {
        let (raw, points, water) = (flora::cover(), decode(&flora::data("woodland")).unwrap(), SeoulWater::load().unwrap());
        let streets: Vec<std::collections::HashMap<String, Vec<Vec<serde_json::Value>>>> =
            serde_json::from_slice::<Vec<serde_json::Value>>(&flora::data("streets")).unwrap()[..1]
                .iter()
                .map(|v| serde_json::from_value(v.clone()).unwrap())
                .collect();
        let road = |r: &Vec<serde_json::Value>| std::array::from_fn(|i| r[i].as_f64().unwrap());
        let hamlet = jeongok_lots(&raw, |(i, j)| streets[0].get(&format!("{i},{j}")).into_iter().flatten().map(road));
        let cover = water.river_cover(&raw).cover;
        let land = Made(cover.clone());
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        check("scene/seoul-land-planting", |case, input| {
            let course = oracle::course(input);
            let envelope = Clearance::new(&course);
            let planting = Planting {
                course: &course,
                land: &land,
                cover: &cover,
                envelope: &envelope,
                water: &water,
                woodland: &points,
                hamlet: &hamlet,
            };
            let kit = &kit;
            let fields = |(cell, rows): (Cell, &Value)| {
                let rows = rows.list().iter().flat_map(Value::nums).collect();
                let whole = input["whole"].bool();
                let started = std::time::Instant::now();
                let model = near_cell(&planting, &course, kit, cell, rows, whole);
                eprintln!("{case} {cell:?}: {:.2} ms", started.elapsed().as_secs_f64() * 1e3);
                oracle::model(&model, kit)
            };
            if let Some(at) = input["skyline"].some() {
                let (x, z) = (at.nums()[0], at.nums()[1]);
                let towers = planting.houses(x, z).flat_map(|q| [q.x, q.z, q.w, q.l, q.yaw, q.h, q.kind as f64]).collect();
                let draws = oracle::model(&far_cells(&planting, &course, kit, x, z), kit);
                return Value::object([("towers", Value::F64(towers)), ("draws", draws)]);
            }
            let cells = flora::cells(&input["cells"]);
            Value::List(cells.into_iter().zip(input["streets"].list()).map(fields).collect())
        });
    }
    /// The line as the app makes it: real terrain, roads, yards and tracks.
    #[test]
    fn lines_same_as_web() {
        let data = LandData::load().unwrap();
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        // `RoadTile` sets these; with them the lamps of the Oksu park are lit.
        street_materials(&kit);
        check("scene/seoul-land-planting-line", |case, input| {
            let course = joined(input);
            let land = SeoulLand::new(&course, &data, &Arc::new(Clearance::new(&course)));
            let segments =
                |cell: Cell| land.roads.cell(cell).map(|id| &land.roads[id]).map(|r| [r.x, r.z, r.u, r.v, r.width]);
            let hamlet = jeongok_lots(&land.cover.cover, segments);
            let planting = Planting {
                course: &course,
                land: &*land,
                cover: &land.cover.cover,
                envelope: &land.envelope,
                water: &data.water,
                woodland: &data.woodland,
                hamlet: &hamlet,
            };
            let pairs = |name: &str| input[name].nums().chunks_exact(2).map(|p| (p[0], p[1])).collect::<Vec<_>>();
            let cells: Vec<Cell> = pairs("cells").into_iter().map(|(i, j)| (i as i32, j as i32)).collect();
            let mut times = vec![];
            let near = cells.iter().zip(input["streets"].list()).map(|(cell, rows)| {
                let started = std::time::Instant::now();
                let model = near_cell(&planting, &course, &kit, *cell, rows.nums(), true);
                times.push((started.elapsed().as_secs_f64() * 1e3, *cell));
                oracle::model(&model, &kit)
            });
            let near: Vec<_> = near.collect();
            let started = std::time::Instant::now();
            let far: Vec<_> = pairs("spots").into_iter().map(|(x, z)| far_cells(&planting, &course, &kit, x, z)).collect();
            let far_time = started.elapsed().as_secs_f64() * 1e3 / far.len() as f64;
            times.sort_by(|a, b| a.0.total_cmp(&b.0));
            eprintln!("{case}: near median {:.2} ms, most {:.2?}; far {far_time:.0} ms", times[times.len() / 2].0, &times[times.len() - 3..]);
            let far: Vec<_> = far.iter().map(|m| oracle::model(m, &kit)).collect();
            Value::object([("near", near.into()), ("far", far.into())])
        });
    }

    /// CPU time of this thread in ms, which other work on the machine
    /// disturbs less than the clock on the wall.
    fn cpu_ms() -> f64 {
        #[repr(C)]
        struct Timespec(i64, i64);
        unsafe extern "C" {
            fn clock_gettime(clock: i32, out: *mut Timespec) -> i32;
        }
        const THREAD_CPU: i32 = if cfg!(target_vendor = "apple") { 16 } else { 3 };
        let mut t = Timespec(0, 0);
        assert_eq!(unsafe { clock_gettime(THREAD_CPU, &mut t) }, 0);
        t.0 as f64 * 1e3 + t.1 as f64 / 1e6
    }
    /// The cells along whole lines: made for the first time, then again.
    #[test]
    #[ignore = "measures"]
    fn timing() {
        use crate::seoul::{city::read, network::{Database, departure, seoul_network}};
        let data = LandData::load().unwrap();
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        street_materials(&kit);
        for code in ["K1", "K2", "K3", "K4", "K7", "Kc"] {
            let line = net.iter().find(|l| l.code == code).unwrap();
            let (plan, tracks) = departure(&db, code, line.stops.len() / 3, 1., None, None);
            let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            let land = SeoulLand::new(&course, &data, &Arc::new(Clearance::new(&course)));
            let segments =
                |cell: Cell| land.roads.cell(cell).map(|id| &land.roads[id]).map(|r| [r.x, r.z, r.u, r.v, r.width]);
            let hamlet = jeongok_lots(&land.cover.cover, segments);
            let p = Planting {
                course: &course,
                land: &*land,
                cover: &land.cover.cover,
                envelope: &land.envelope,
                water: &data.water,
                woodland: &data.woodland,
                hamlet: &hamlet,
            };
            let mut cells: Vec<Cell> = vec![];
            for d in upto(0., course.length, 100.) {
                let f = course.frame(d);
                let cell = ((f.x / 250.).floor() as i32, (f.z / 250.).floor() as i32);
                if !cells.contains(&cell) {
                    cells.push(cell);
                }
            }
            for pass in ["first", "again", "again"] {
                let mut times: Vec<_> = cells
                    .iter()
                    .map(|cell| {
                        let start = cpu_ms();
                        let model = near_cell(&p, &course, &kit, *cell, vec![], true);
                        (cpu_ms() - start, *cell, model.draws.len())
                    })
                    .collect();
                times.sort_by(|a, b| a.0.total_cmp(&b.0));
                let n = times.len();
                let over = times.iter().filter(|t| t.0 > 2.).count();
                println!("{code} {pass}: {n} cells, median {:.2}, 95% {:.2}, over 2 ms {over}, most {:.2?}", times[n / 2].0, times[n * 95 / 100].0, &times[n.saturating_sub(3)..]);
            }
            let f = course.frame(course.length / 2.);
            for pass in ["first", "again"] {
                let start = cpu_ms();
                let model = far_cells(&p, &course, &kit, f.x, f.z);
                println!("{code} far {pass}: {:.1} ms, {} draws", cpu_ms() - start, model.draws.len());
            }
        }
    }

    /// The 'Fields' batch of `stream`. `rows` are the streets of the cell, and
    /// without `whole` only the trees are planted.
    fn near_cell(p: &Planting, course: &Arc<Course>, kit: &Arc<Surfaces>, cell: Cell, rows: Vec<f64>, whole: bool) -> Model {
        let rows: Vec<[f64; 5]> = rows.chunks_exact(5).map(|r| r.try_into().unwrap()).collect();
        let mut b = Batch::new(course, kit, "Fields");
        b.streets = Some(Arc::new(move |x, z, gap| near(&rows, x, z, gap)));
        let seed = random((cell.0 * 7821 + cell.1 * 1309) as f64);
        p.grove(&b, cell, &seed);
        if whole {
            let clear = |x: f64, z: f64, r: f64| {
                !b.on_street(x, z, r)
                    && !p.land.on_track(x, z, 2. * r, 2. * r, 0.)
                    && p.envelope.floor(x, z, 2. * r, 2. * r, 0.) == f64::NEG_INFINITY
            };
            farm_structures(&b, p.cover, cell, |x, z| pavement(p.land, x, z), clear);
            oksu_park(&b, p.land, cell.0, cell.1);
            iris_garden(&b, p.land, cell.0, cell.1, p.envelope);
            p.bunds(&b, cell, &seed);
        }
        b.finish()
    }
    /// As in `skyline`: the hamlet first, then the far cells row by row.
    fn far_cells(p: &Planting, course: &Arc<Course>, kit: &Arc<Surfaces>, x: f64, z: f64) -> Model {
        let b = Batch::new(course, kit, "Skyline");
        p.houses(x, z).for_each(|lot| p.garden(&b, lot));
        let (u, v) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
        for i in u - 9..=u + 9 {
            for j in v - 9..=v + 9 {
                if (i - u).abs().max((j - v).abs()) > 2 {
                    distant_forest(&b, &p.crowns((i, j)));
                }
            }
        }
        b.finish()
    }
}
