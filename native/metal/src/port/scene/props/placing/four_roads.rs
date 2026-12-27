//! Between the local and the express road of the four-track lines, past the end of
//! the platforms, where photographs showed what grows there:
//! - Dowon towards Jemulpo, between the two roads for Incheon: six or seven low
//!   umbrella pines of many stems on brown soil in the grass (25512). The first
//!   metres are grass alone (18747, 24542).
//! - Sungkyunkwan Univ. towards Uiwang: broad low mounds in the grass between the two
//!   roads for Seoul, and a few smaller ones between the other two (2535).
//!
//! The photographs tell the gap between the roads and the order of the plants. Metres
//! along the track are estimates to 10 or 15 m, the sizes to half a metre.
use super::super::form::{Form, MATTE, Made, P as Point};
use super::clipped::{CLEAR, mound, past, room};
use super::*;
use crate::course::Course;
use crate::material::Mat;
use crate::scene::clipped_leaves::NEEDLES;
use crate::scene::geometry::{P, Sweep};
use crate::scene::season::turf;
use crate::scene::turnout::platform_reach;
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use std::sync::{Arc, LazyLock};

/// Radius and height of the pines and of the mounds.
const PINES: [[f64; 2]; 3] = [[1.5, 2.2], [1.75, 2.3], [1.95, 2.5]];
const MOUNDS: [[f64; 2]; 2] = [[1.65, 1.05], [1.2, 0.9]];
/// As much blue as red: evergreen in `season.rs`.
const PINE: [u32; 3] = [0x3f5c40, 0x466347, 0x3b5640];
const MOUND: u32 = 0x4a604a;
/// How much lower than their size some mounds are, est.
const LOWER: f64 = 0.16;
const BARK: u32 = 0x6d4c3a;
const SOIL: u32 = 0x6f5b47;
/// The grass, a little above the bank of `rail_bank`, and its edge under the ballast.
const GRASS: f64 = -0.47;
const EDGE: f64 = -0.6;
/// From a track centre to the edge of the grass.
const SHOULDER: f64 = 2.3;

/// A rounded tuft of needles about `at`, `r` wide and `h` high to either side.
fn tuft(f: &mut Form, tone: u32, at: Point, [r, h]: [f64; 2], turn: f64) {
    const SIDES: usize = 9;
    let ring = |&[part, up]: &[f64; 2]| {
        (0..SIDES)
            .map(|i| {
                let a = i as f64 / SIDES as f64 * js::PI * 2.;
                let bump = 1. + 0.07 * js::sin(3. * a + turn + 4. * up) + 0.05 * js::sin(5. * a - turn);
                let (s, c) = js::sin_cos(a);
                let q = r * part * bump / 1.12;
                [at[0] + s * q, at[1] + h * up, at[2] + c * q]
            })
            .collect::<Vec<_>>()
    };
    let rings = [[0.4, -0.85], [0.9, -0.4], [1., 0.05], [0.84, 0.55], [0.42, 0.92]];
    f.loft(MATTE, tone, &rings.iter().map(ring).collect::<Vec<_>>(), [true; 2]);
}
/// The stems on their soil, and the crown.
fn pine([r, h]: [f64; 2], n: usize) -> [Made; 2] {
    const AROUND: usize = 6;
    let (mut wood, mut green) = (Form::default(), Form::default());
    wood.turned(MATTE, SOIL, [0.; 3], &[(r * 0.8, -0.08), (r * 0.68, 0.03), (0., 0.07)], 12);
    tuft(&mut green, PINE[n % 3], [0., h * 0.7, 0.], [r * 0.68, h * 0.32], n as f64);
    for i in 0..AROUND {
        let k = (i + n) as f64;
        let (s, c) = js::sin_cos(i as f64 / AROUND as f64 * js::PI * 2. + n as f64 * 0.7);
        let at = [s * r * 0.57, h * (0.5 + 0.05 * js::sin(k * 2.3)), c * r * 0.57];
        tuft(&mut green, PINE[(i + n) % 3], at, [r * 0.42, h * 0.24], k * 1.7);
        let foot = [s * 0.1, -0.05, c * 0.1];
        let bend = [s * r * 0.26, h * 0.24, c * r * 0.26];
        wood.pipe(MATTE, BARK, &[foot, bend, at], [0.065, 0.035], 5);
    }
    [wood.done(), green.done()]
}
fn pines() -> &'static [[Arc<Made>; 2]; 3] {
    static MADE: LazyLock<[[Arc<Made>; 2]; 3]> = LazyLock::new(|| [0, 1, 2].map(|n| pine(PINES[n], n).map(Arc::new)));
    &MADE
}
fn mounds() -> &'static [Arc<Made>; 2] {
    static MADE: LazyLock<[Arc<Made>; 2]> = LazyLock::new(|| MOUNDS.map(|size| Arc::new(mound(size, MOUND))));
    &MADE
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Pine(usize),
    Mound(usize),
}
impl Kind {
    fn radius(self) -> f64 {
        match self {
            Kind::Pine(n) => PINES[n][0],
            Kind::Mound(n) => MOUNDS[n][0],
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Plant {
    d: f64,
    x: f64,
    kind: Kind,
}
/// Grass from `a` to `z` between the two roads for Seoul, or between the other two.
#[derive(Clone, Copy)]
struct Grass {
    a: f64,
    z: f64,
    up: bool,
}
struct Plan {
    plants: Vec<Plant>,
    grass: Vec<Grass>,
}
/// What a photograph showed at a station: metres past the platforms towards Seoul, the
/// place across the free width from -1 to 1, and the plant.
struct Seen {
    code: &'static str,
    up: bool,
    /// Metres of grass past the platforms.
    grass: f64,
    plants: &'static [(f64, f64, Kind)],
}
const SEEN: [Seen; 3] = [
    Seen {
        code: "159",
        up: false,
        grass: 56.,
        plants: &[
            (12., -0.4, Kind::Pine(0)),
            (15.4, 0.3, Kind::Pine(1)),
            (21.4, -0.2, Kind::Pine(2)),
            (29.9, 0.1, Kind::Pine(2)),
            (34.5, -0.5, Kind::Pine(0)),
            (44.3, 0., Kind::Pine(1)),
        ],
    },
    Seen {
        code: "P153",
        up: true,
        grass: 84.,
        plants: &[(27., 0., Kind::Mound(0)), (41., 0.1, Kind::Mound(0)), (58., -0.1, Kind::Mound(0)), (75., 0., Kind::Mound(0))],
    },
    Seen { code: "P153", up: false, grass: 84., plants: &[(46., 0., Kind::Mound(1)), (60., 0.2, Kind::Mound(1))] },
];

/// The local and the express road of one direction, from left to right for someone who
/// looks away from Seoul. None where there are no four roads.
fn pair(c: &Course, d: f64, up: bool) -> Option<[f64; 2]> {
    let s = c.layout_sign(d) * c.dir;
    let mut roads = [0., siding_at(c, d), gap_at(c, d), far_siding_at(c, d)].map(|x| x * s);
    roads.sort_by(f64::total_cmp);
    let two = if up { [roads[2], roads[3]] } else { [roads[0], roads[1]] };
    (two[1] - two[0] > 3.5).then(|| two.map(|x| x * s))
}
/// The middle between the roads, and half their distance.
fn space(c: &Course, d: f64, up: bool) -> Option<[f64; 2]> {
    pair(c, d, up).map(|[p, q]| [(p + q) / 2., js::abs(q - p) / 2.])
}
/// Where a plant finds room, as near to its place as the masts allow.
fn stand(c: &Course, up: bool, at: impl Fn(f64) -> f64, (t, sway, kind): (f64, f64, Kind), others: &[Plant]) -> Option<Plant> {
    let r = kind.radius();
    let place = |by: f64| {
        let d = at(t + by);
        let [middle, _] = space(c, d, up)?;
        let half = [-r, 0., r].map(|o| space(c, d + o, up).map_or(0., |s| s[1]));
        let spare = js::min_of(half) - CLEAR - r - 0.1;
        // The sway keeps its side for trains both ways.
        let x = middle + sway * js::min(spare, 0.8) * c.layout_sign(d) * c.dir;
        let apart = others.iter().all(|o| js::abs(o.d - d) > (o.kind.radius() + r) * 0.75);
        (spare > 0. && apart && room(c, d, x, r)).then_some(Plant { d, x, kind })
    };
    [0., 1., -1., 2., -2., 3., -3., 4.5, -4.5, 6., -6.].into_iter().find_map(place)
}
fn plan(c: &Course) -> Plan {
    let mut out = Plan { plants: vec![], grass: vec![] };
    for seen in &SEEN {
        let ours = match &*c.line.code {
            "K1" => seen.code == "159",
            "K1S" => seen.code == "P153",
            // On the shared map the course of Line 1 has these for all its trains.
            "K1D" => seen.code == "P153" && !c.line.shared,
            _ => false,
        };
        let Some(st) = c.stations.iter().find(|s| ours && s.stop.code == seen.code && !s.absent) else { continue };
        let reach = platform_reach(c, st, -c.dir);
        let at = |t: f64| past(c, st, -reach - t);
        const FROM: f64 = 1.5;
        let wide = |t: &f64| space(c, at(*t), seen.up).is_some_and(|s| s[1] > SHOULDER + 0.5);
        let Some(long) = js::range(FROM, seen.grass).take_while(wide).last().filter(|t| *t > 8.) else { continue };
        let (a, z) = (at(FROM), at(long));
        out.grass.push(Grass { a: js::min(a, z), z: js::max(a, z), up: seen.up });
        let mut row: Vec<Plant> = vec![];
        for &plant in seen.plants.iter().filter(|p| p.0 < long - 2.) {
            let found = stand(c, seen.up, at, plant, &row);
            row.extend(found);
        }
        out.plants.extend(row);
    }
    out
}

/// The grass and the plants from `a` to `z`.
pub(super) fn between_roads(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let plan = c.memo.get(|| plan(c));
    for grass in &plan.grass {
        let (from, to) = (js::max(a, grass.a), js::min(z, grass.z));
        if to - from < 0.05 {
            continue;
        }
        let middle = |d: f64| space(c, d, grass.up).map_or(0., |s| s[0]);
        // Rounded off at both ends.
        let end = |d: f64| js::sqrt(js::max(0., js::min(1., js::min(d - grass.a, grass.z - d) / 3.)));
        let half = |d: f64| js::max(0.02, space(c, d, grass.up).map_or(0., |s| s[1] - SHOULDER) * end(d));
        // The texture keeps its size only if the profile has about its real width.
        let w = js::max(1., half((from + to) / 2.));
        let line = [P(-w, EDGE), P(0.3 - w, GRASS), P(w - 0.3, GRASS), P(w, EDGE)];
        let along = Sweep { shift: Some(&middle), stretch: Some(&|d| half(d) / w), ..Sweep::default() };
        b.sweep_with(turf(b, Mat::STONE), from, to, &line, 0x86a48c, 4., 1.5, along);
    }
    let green = if b.kit.has(NEEDLES) { NEEDLES } else { MATTE };
    for (i, plant) in plan.plants.iter().enumerate().filter(|(_, p)| p.d >= a && p.d < z) {
        let (p, yaw) = (b.coord(plant.d, plant.x, GRASS), i as f64 * 1.9);
        match plant.kind {
            Kind::Pine(n) => {
                let [wood, crown] = &pines()[n];
                wood.put(b, p, yaw);
                crown.clad(b, p, yaw, green);
            }
            Kind::Mound(n) => {
                // No two of them are alike. The number is that of the place in the row.
                let own = super::unlike::mixed(0x6e21, i as f64);
                let tall = 1. - LOWER * share(own, 83);
                mounds()[n].clad_as(b, p, yaw, green, tall, super::unlike::tone(own));
                super::clipped::leafed(b, p, yaw, MOUNDS[n], tall, own);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::form::volume;
    use super::super::clipped::tests::ground;
    use super::super::shared_ground::courses;
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::way::track_section;
    use crate::seoul::city;
    use crate::seoul::network::Database;

    /// The shader of the leaves takes 0.9 times as much blue as red, in linear light,
    /// for a tree that keeps them in winter.
    #[test]
    fn every_green_stays_in_winter() {
        let crowns = pines().iter().map(|p| &p[1]).chain(mounds());
        for (n, made) in crowns.enumerate() {
            let b = crate::scene::storefronts::testing::batch();
            made.clad(&b, Default::default(), 0., MATTE);
            let model = b.finish();
            let shapes = model.draws.iter().filter_map(|d| if let Shape::Standard(g) = &d.shape { Some(g) } else { None });
            let tones: Vec<[f32; 3]> = shapes.flat_map(|g| g.vertices.iter().map(|v| v.color)).collect();
            assert!(!tones.is_empty() && tones.iter().all(|[r, _, b]| *b >= 0.9 * r), "{n}");
        }
    }

    #[test]
    fn low_pines_are_closed_and_keep_their_size() {
        for ([wood, crown], [r, h]) in pines().iter().zip(PINES) {
            println!("{r} by {h}: {} and {} triangles", wood.triangles(), crown.triangles());
            assert!(volume(crown) > 0. && wood.triangles() + crown.triangles() < 1400);
            for made in [wood, crown] {
                let [low, high] = made.bounds();
                let reach = high[0].max(high[2]).max(-low[0]).max(-low[2]);
                assert!(high[1] <= h && low[1] > -0.2 && reach <= r + 1e-6, "{r}: {low:?} {high:?}");
            }
            // The stems show under the crown.
            assert!(crown.bounds()[0][1] > 0.3);
        }
    }

    /// No mound is as high or as dark as another, and both directions see the same.
    #[test]
    fn mounds_are_not_all_alike() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let ways = [1.0_f64, -1.0_f64].map(|dir| {
            let c = courses(&data, "K1S", dir).pop().unwrap();
            let mut all: Vec<[f32; 4]> = vec![];
            for plant in &plan(&c).plants {
                let Kind::Mound(n) = plant.kind else { continue };
                let b = Batch::new(&c, &kit, "");
                between_roads(&b, plant.d - 0.01_f64, plant.d + 0.01_f64);
                let model = b.finish();
                let mut found = model.draws.iter().filter(|d| matches!(&d.shape, Shape::Standard(shape) if mounds()[n].first(shape)));
                let i = found.next().expect("a mound").instances[0];
                all.push([i.columns[3][0], i.columns[3][2], i.columns[1][1], i.color[0]]);
            }
            all
        });
        println!("{:?}", ways[0]);
        assert!(ways[0].len() >= 4 && ways[0].len() == ways[1].len());
        for (n, p) in ways[0].iter().enumerate() {
            assert!((1.0 - LOWER as f32 - 0.001..=1.0).contains(&p[2]), "{p:?}");
            assert!(ways[0][..n].iter().all(|q| q[2] != p[2]), "{p:?}");
            let same = ways[1].iter().find(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1.5);
            assert!(same.is_some_and(|q| q[2..] == p[2..]), "{p:?} {same:?}");
        }
    }

    /// The plants stand on the grass between the roads, clear of every train. On the
    /// shared map a train the other way finds them at the same places.
    #[test]
    fn plants_stand_on_the_grass_between_the_roads() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong = vec![];
        // At least so many as the line runs now, and on the shared map.
        for (line, least) in [("K1", [4_usize, 4]), ("K1S", [1, 4]), ("K1D", [1, 0])] {
            let [there, back] = [1., -1.].map(|dir| courses(&data, line, dir));
            for both in there.iter().zip(&back) {
                let shared = both.0.line.shared;
                let rows = [both.0, both.1].map(|c| {
                    let mut all = vec![];
                    for plant in &plan(c).plants {
                        let r = plant.kind.radius();
                        let near = rails(c, plant.d).into_iter().map(|x| (x - plant.x).abs() - r).fold(f64::INFINITY, f64::min);
                        let b = Batch::new(c, &kit, "");
                        let p = b.coord(plant.d, plant.x, GRASS);
                        between_roads(&b, plant.d - 5., plant.d + 5.);
                        let drawn = [track_section(c, &kit, plant.d - 5., plant.d + 5.).model, b.finish()];
                        let air = p.y - ground(&drawn, [p.x, p.z], p.y + 0.3);
                        println!("{line} {} shared {shared} {plant:?}: {near:.2} m from a track, {air:.2} m of air", c.dir);
                        if near < 2.35 || !(-0.15..0.08).contains(&air) {
                            wrong.push(format!("{line} {} shared {shared} {plant:?}: {near:.2} {air:.2}", c.dir));
                        }
                        all.push([p.x, p.z]);
                    }
                    all
                });
                if rows.iter().any(|row| row.len() < least[usize::from(shared)]) {
                    wrong.push(format!("{line} shared {shared}: {} and {} plants", rows[0].len(), rows[1].len()));
                }
                if !shared {
                    continue;
                }
                if rows[0].len() != rows[1].len() {
                    wrong.push(format!("{line}: {} plants one way and {} the other", rows[0].len(), rows[1].len()));
                }
                for p in &rows[0] {
                    let far = rows[1].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
                    if far >= 1.5 {
                        wrong.push(format!("{line} {p:.1?}: {far:.2} m from the one of the other direction"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
