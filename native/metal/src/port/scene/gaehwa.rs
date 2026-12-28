//! src/scene/gaehwa.ts
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{mat, Mat, Material, Program, WEB_LOOK};
use crate::scene::ballast::{ballast, beside};
use crate::scene::gaehwa_wires::{Point, Yard};
use crate::scene::geometry::{random, Batch, Sweep, HALF, P, PI, WHITE};
use crate::scene::open_station::Bench;
use crate::scene::pine::pine;
use crate::scene::seoul_facades::tree;
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;
use crate::scene::turnout::rail_centre;
use crate::scene::verge::grass_clump;
use crate::scene::way::{gap_at, gimpo_lead};
use crate::texture::Texture;
use std::sync::{Arc, LazyLock};

const ZINC: u32 = 0xb9bcb6;
const IVORY: u32 = 0xdfddd1;
const BLUE_GLASS: u32 = 0x416a73;
const LINE_GOLD: u32 = 0xb29456;
static BOX_SHAPE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
static CYLINDER: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[1., 1., 1., 36.]).bound()));
const DEPOT_BALLAST: Mat = mat("depot ballast");
const DEPOT_GRASS: Mat = mat("depot grass");
const CANOPY: Mat = mat("gaehwa canopy");
const FOLIAGE: Mat = mat("Seoul foliage");
// Local survey axes in metres. t increases towards Gimpo Airport and
// q towards the maintenance sheds. Keep the depot fixed as the train
// turns south. Both directions have a different OSM stop position.
const YAW: f64 = 1.91694508;
static DIRECTION: LazyLock<[f64; 2]> = LazyLock::new(|| [-js::sin(YAW), -js::cos(YAW)]);
fn level(t: f64) -> f64 {
    14.5 - js::max(0., t - 65.) * 0.0046
}
fn point(t: f64, q: f64, y: f64) -> Vector3 {
    let [dx, dz] = *DIRECTION;
    v3(-16016. + dx * t - dz * q, level(t) + y, -1380.1 + dz * t + dx * q)
}
/// The top of the yard before the lobby, up to the first turnout.
pub fn gaehwa_yard(x: f64, z: f64) -> Option<f64> {
    let [dx, dz] = *DIRECTION;
    let (u, v) = (x + 16016., z + 1380.1);
    let (t, q) = (u * dx + v * dz, v * dx - u * dz);
    ((-156. ..65.).contains(&t) && (-72. ..-19.).contains(&q)).then(|| level(t) - 0.664)
}

const UP: Vector3 = v3(0., 1., 0.);
// The same box geometry carries 3 m and 300 m slabs. Use world metres
// for the surface grain and normal rather than one UV repeat per box.
fn yard_materials(b: &Batch) {
    if b.kit.has(DEPOT_BALLAST) {
        return;
    }
    let map = Texture { anisotropy: 8., ..Texture::file("materials/sparse_grass_diff_1k.jpg").repeating() };
    let turf = Material { roughness: 1., map: Some(Arc::new(map)), ..Material::standard() };
    let crushed = b.kit.material(ballast(&b.kit)).plain_copy();
    // The shaders hold the metres per repeat: 0.16 and 0.58.
    b.kit.set("depot grass", turf.with_program(Program("depot grass"), if WEB_LOOK { vec![] } else { vec![("season", vec![0.; 4].into())] }));
    // Clear corrugated sheet. The sky and the sun come through it.
    let sheet = Material { roughness: 0.37, transparent: true, opacity: 0.24, depth_write: false, ..Material::standard() };
    b.kit.set("gaehwa canopy", sheet);
    b.kit.set("depot ballast", crushed.with_program(Program("depot ballast"), vec![]));
}

fn strip(b: &Batch, key: Mat, a: Vector3, z: Vector3, width: f64, height: f64, color: u32, roll: f64) {
    let mut axis = *z.clone().sub(a);
    let length = axis.length();
    let side = *Vector3::default().cross_vectors(UP, axis).normalize();
    let normal = *Vector3::default().cross_vectors(axis, side).normalize();
    let mut matrix = *Matrix4::new().make_basis(side, normal, *axis.normalize());
    if roll != 0. {
        matrix.multiply(*Matrix4::new().make_rotation_z(roll));
    }
    let middle = *a.clone().lerp(z, 0.5);
    matrix.scale(v3(width, height, length + 0.017)).set_position(middle.x, middle.y, middle.z);
    b.add(&BOX_SHAPE, key, &matrix, color);
}

/// The ends of the shelter, metres from the stop towards Gimpo Airport. Beyond the second
/// the platform is open. The ticket hall covers the other end.
pub const SHELTER: [f64; 2] = [-37., 65.];
fn shelter(b: &Batch, st: &Platform, c: f64, f: f64, labels: &Signs, bench: Bench) {
    let dir = b.course.dir;
    let at = |t: f64| st.d + t * dir;
    let [from, to] = SHELTER.map(at);
    let (a, z) = (js::min(from, to), js::max(from, to));
    // Steel space truss under a transparent barrel vault.
    // Platform reference: m8zceTXHcBU at 02:00 and F3eXA1j1wWw at 02:05.
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let steel = survey.beam.unwrap_or(0x9b9e9a);
    let rise = |x: f64| 6.34 - 1.02 * js::pow(x / 4.84, 2.);
    // The lower tube leaves the eaves with the arch and bows once on each
    // side of the column, so each frame reads as two flat crescents.
    let chord = |x: f64| {
        let u = js::min(1., js::abs(x) / 4.84);
        5.2 + 0.12 * (1. - u) + 0.2 * js::sin(PI * u)
    };
    for j in (-6..6).map(f64::from) {
        let x = j * 0.806;
        let h = rise(x);
        let xx = x + 0.806;
        let y = rise(xx);
        b.sweep(CANOPY, a, z, &[P(c + x, h), P(c + xx, y)], survey.ceiling.unwrap_or(0xe6e4de), 1., 3.2);
        let purlin = [P(c + x, h - 0.01), P(c + x, h - 0.085), P(c + x + 0.045, h - 0.085), P(c + x + 0.045, h - 0.01)];
        b.sweep(Mat::PAINT, a, z, &purlin, steel, 1., 3.2);
        // Slim ribs cross the purlins and divide the sheet into square panes.
        for i in (0..68).map(f64::from) {
            let d = a + 0.75 + i * 1.5;
            b.rod(Mat::PAINT, b.coord(d, c + x, h - 0.03), b.coord(d, c + xx, y - 0.03), 0.038, steel, 0.);
        }
    }
    for i in (0..=17).map(f64::from) {
        let t = -37. + i * 6.;
        let d = at(t);
        for j in (-6..6).map(f64::from) {
            let x = j * 0.806;
            let xx = x + 0.806;
            let h = rise(x) - 0.12;
            let y = rise(xx) - 0.12;
            let (low, next) = (chord(x), chord(xx));
            let (from, to) = if j % 2. != 0. { (low, y) } else { (h, next) };
            for (from, to, r) in [(h, y, 0.12), (low, next, 0.12), (from, to, 0.075)] {
                b.rod(Mat::PAINT, b.coord(d, c + x, from), b.coord(d, c + xx, to), r, steel, 0.);
            }
        }
        if i % 2. == 0. {
            // Round-cornered base in three courses of large cream tiles, with
            // one dark column and a bent service pipe on either side of it.
            let (tile, joint, silver) = (0xd6cab0, 0x9d9482, 0xb4b2ac);
            let (half, deep, corner) = (0.7, 0.77, 0.16);
            for (grow, h, tall, color) in [(0., 0.85, 1.7, tile), (0.004, 0.06, 0.12, 0x5b554d), (0.003, 0.59, 0.012, joint), (0.003, 1.15, 0.012, joint)] {
                b.box_(Mat::BASE, d, c, f + h, 2. * (half + grow - corner), tall, 2. * (deep + grow), color);
                b.box_(Mat::BASE, d, c, f + h, 2. * (half + grow), tall, 2. * (deep + grow - corner), color);
            }
            for u in [-1., 1.] {
                for s in [-1., 1.] {
                    b.pole(Mat::BASE, d + u * (deep - corner), c + s * (half - corner), f + 0.85, corner, 1.7, tile);
                }
            }
            let shaft = 5.72 - f - 1.7;
            b.box_(Mat::PAINT, d, c, f + 1.7 + shaft / 2., 0.41, shaft, 0.41, survey.post_color.unwrap_or(ZINC));
            for s in [-1., 1.] {
                let x = c + s * 0.45;
                let top = 4.94;
                b.rod(Mat::STEEL, b.coord(d, x, f + 1.7), b.coord(d, x, top - 0.16), 0.095, silver, 0.);
                b.rod(Mat::STEEL, b.coord(d, x, top - 0.16), b.coord(d, x + s * 0.16, top), 0.095, silver, 0.);
                b.rod(Mat::STEEL, b.coord(d, x + s * 0.16, top), b.coord(d, c + s * 4.6, top + 0.17), 0.095, silver, 0.);
                b.rod(Mat::PAINT, b.coord(d, c + s * 0.2, 4.55), b.coord(d, c + s * 3.06, 5.36), 0.116, steel, 0.);
                b.face(labels.pole, d, c + s * (half + 0.004), f + 1.27, 0.42, 0.56, s * HALF, WHITE, 0.);
                if i < 16. {
                    b.pipe(Mat::PAINT, d, at(t + 12.), c + s * 0.34, 5.68, 0.08, steel);
                }
            }
            if i % 4. == 0. {
                // Wheeled fire extinguisher leaning on the base.
                b.pole(Mat::RED, d + 0.95, c, f + 0.42, 0.115, 0.66, 0x9c2020);
                b.pole(Mat::STEEL, d + 0.95, c, f + 0.79, 0.043, 0.1, 0x474949);
                b.box_(Mat::PAINT, d + 0.9, c, f + 0.94, 0.26, 0.03, 0.03, 0x9c2020);
                b.box_(Mat::RUBBER, d + 0.93, c, f + 0.09, 0.34, 0.17, 0.17, 0x232425);
            }
        } else if i < 17. {
            let panel = i % 4. == 1.;
            let x = c - 1.8;
            for s in [-1., 1.] {
                b.box_(Mat::STEEL, d, x + s * 0.83, 4.783, 0.043, 1.61, 0.044, steel);
                b.face(
                    if panel { labels.led } else { labels.platform },
                    d + s * 0.102,
                    x,
                    3.87,
                    2.38,
                    if panel { 0.67 } else { 0.48 },
                    if s == 1. { PI } else { 0. },
                    WHITE,
                    0.,
                );
            }
            b.box_(Mat::RUBBER, d, x, 3.87, 2.5, if panel { 0.754 } else { 0.578 }, 0.19, 0x24272a);
            if panel {
                bench(d, c, 1.);
            } else {
                b.box_(Mat::STEEL, d, c, f + 1.58, 0.132, 0.84, 3.68, 0x596360);
                for s in [-1., 1.] {
                    b.face(labels.name_for(s > 0.), d, c + s * 0.071, f + 1.58, 3.56, 0.743, s * HALF, WHITE, 0.);
                    b.box_(Mat::STEEL, d + s * 1.6, c, f + 0.64, 0.068, 1.3, 0.066, steel);
                }
            }
        }
    }
    for s in [-1., 1.] {
        let x = c + s * 4.838;
        b.sweep(Mat::PAINT, a, z, &[P(x, 5.42), P(x, 4.79), P(x - s * 0.115, 4.79)], 0xa09e92, 1., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.012, 4.89), P(x + s * 0.012, 5.08)], LINE_GOLD, 1., 3.2);
        for h in [4.84, 5.32] {
            b.sweep(Mat::STEEL, a, z, &[P(x + s * 0.019, h), P(x + s * 0.019, h + 0.049)], 0x686e6c, 1., 3.2);
        }
        for i in (0..34).map(f64::from) {
            b.box_(Mat::LAMP, at(-35.5 + 3. * i), c + s * 2.01, 5.34, 0.146, 0.046, 2.83, 0xe1e9e7);
        }
    }
}

// The ticket hall is at the buffer end of the island. The passenger
// bridge runs to the bus terminal, on the opposite side from the depot.
// OSM ways 226245410, 226245428, 1055850971 and 1055850972.
fn concourse(b: &Batch, st: &Platform, c: f64, f: f64, labels: &Signs) {
    let dir = b.course.dir;
    let at = |t: f64| st.d + dir * t;
    let x = |q: f64| c - dir * q;
    let facade = at(-33.);
    b.box_(Mat::BASE, at(-81.), c, 7.38, 31.3, 1.52, 96., 0xb1b6b4);
    b.box_(Mat::STEEL, at(-81.), c, 11.03, 31.28, 5.93, 95.9, BLUE_GLASS);
    b.box_(Mat::BASE, at(-81.), c, 14.26, 32.4, 0.64, 96.98, 0xc7c9c6);
    // Open sightline under the hall, visible on 1dCc7_OklwE at 04:51.
    // The upper floors span the tracks. Only the sides reach ground level.
    b.box_(Mat::CEMENT, at(-71.), c, -0.711, 31.2, 0.55, 76., 0x948d82);
    b.box_(Mat::CEMENT, at(-133.), c, -0.383, 31.2, 1.04, 51., 0xada99a);
    for i in (0..=14).map(f64::from) {
        b.box_(Mat::STEEL, at(-139.), c - 14. + 2. * i, 0.905, 0.093, 1.62, 0.091, 0x515d57);
        if i == 14. {
            continue;
        }
        for y in [0.51, 1.19, 1.69] {
            b.box_(Mat::STEEL, at(-139.), c - 13. + 2. * i, y, 2.01, 0.051, 0.055, 0x5f7066);
        }
    }
    let seed = random(307.);
    if b.kit.has(FOLIAGE) {
        for i in (-2..=2).map(f64::from) {
            let p = b.coord(at(-145. + seed.next() * 4.), c + i * 4.51, 0.13);
            tree(b, p.x, p.y, p.z, 3.91 + seed.next() * 3.66, &seed, 3.71, false);
        }
    }
    for k in [-1., 1.] {
        b.box_(Mat::CEMENT, at(-111.), x(k * 12.82), 2.61, 5.56, 8.24, 36., 0xb9b9b0);
        for j in (0..6).map(f64::from) {
            let d = at(-38. - j * 15.7);
            b.box_(Mat::CEMENT, d, x(k * 9.7), 3.07, 0.643, 7.16, 0.91, 0xb3b5b1);
            b.box_(Mat::STEEL, d, x(k * 6.06), 6.11, 7.53, 0.32, 0.4, 0x7b7e7a);
            for i in (0..3).map(f64::from) {
                b.box_(Mat::STEEL, d, x(k * (9.23 - i * 0.13)), 5.27, 0.08, 0.089, 15.75, 0x777773);
            }
        }
        b.box_(Mat::BASE, at(-79.), x(k * 11.97), -0.337, 4.68, 0.73, 91., 0x868580);
        let wall = x(k * 14.81);
        b.box_(Mat::CEMENT, at(-63.), wall, 2.99, 1.66, 7.66, 60., 0xc5c8c4);
        b.box_(Mat::STEEL, at(-63.), wall + k * dir * 0.846, 3.14, 0.089, 2.86, 58., BLUE_GLASS);
        for i in (0..=30).map(f64::from) {
            b.box_(Mat::BASE, at(-33. - 2. * i), wall + k * dir * 0.94, 3.13, 0.117, 3.16, 0.086, ZINC);
        }
        for i in (0..=12).map(f64::from) {
            let d = at(-33. - 8. * i);
            b.box_(Mat::BASE, d, x(k * 15.74), 10.99, 0.254, 6.31, 0.204, IVORY);
            for j in [-1., 1.] {
                b.rod(
                    Mat::BASE,
                    b.coord(d, x(k * 15.94), 8.02),
                    b.coord(d + dir * 4. * j, x(k * 15.94), 14.17),
                    0.086,
                    IVORY,
                    0.,
                );
            }
        }
        for y in [8.19, 11.08, 13.87] {
            b.box_(Mat::STEEL, at(-81.), x(k * 15.7), y, 0.185, 0.154, 96., ZINC);
        }
        b.box_(Mat::CEMENT, at(-72.8), x(k * 2.39), 3.51, 0.42, 6.43, 21.4, 0xc4c4be);
        b.box_(Mat::STEEL, at(-72.8), x(k * 2.61), 3.03, 0.087, 1.91, 20.5, BLUE_GLASS);
        // Divide the track-facing ribbon into bays within the glazing depth.
        for i in (-2..=2).map(f64::from) {
            b.box_(Mat::BASE, at(-72.8 + i * 4.1), x(k * 2.64), 3.03, 0.046, 1.93, 0.105, ZINC);
        }
        for y in [2.08, 3.61, 3.98] {
            b.box_(Mat::BASE, at(-72.8), x(k * 2.64), y, 0.046, 0.075, 20.5, ZINC);
        }
        for i in (0..4).map(f64::from) {
            b.box_(Mat::LAMP, at(-40. - 13. * i), x(k * 3.43), 6.49, 0.18, 0.06, 4.2, 0xe8f0ff);
        }
    }
    for i in (-8..=8).map(f64::from) {
        b.box_(Mat::STEEL, facade, c + i * 1.9, 10.98, 0.093, 5.94, 0.19, ZINC);
    }
    for y in [8.08, 10.11, 12.16, 13.92] {
        b.box_(Mat::BASE, facade, c, y, 31.49, 0.136, 0.24, ZINC);
    }
    // Projecting sunshades flank the nameboard, aligned to the glazing grid.
    for k in [-1., 1.] {
        for q in [5.7, 15.2] {
            b.box_(Mat::BASE, at(-32.84), x(k * q), 11., 0.31, 5.94, 0.49, IVORY);
        }
        for y in [10.11, 12.16] {
            b.box_(Mat::STEEL, at(-32.65), x(k * 10.45), y, 9.5, 0.16, 0.84, IVORY);
        }
    }
    b.box_(Mat::PAINT, at(-32.96), c, 7.66, 31.32, 0.24, 0.14, LINE_GOLD);
    b.box_(Mat::BASE, facade, c, 10.83, 10.37, 2.12, 0.74, 0x272e34);
    b.face(labels.exterior, facade + dir * 0.39, c, 10.83, 10.14, 2.01, if dir > 0. { PI } else { 0. }, WHITE, 0.);
    b.box_(Mat::RUBBER, at(-39.), c, f + 2.79, 3.16, 0.861, 0.169, 0x24282a);
    b.face(labels.exit, at(-38.91), c, f + 2.79, 3.01, 0.759, if dir > 0. { PI } else { 0. }, WHITE, 0.);
    for k in [-1., 1.] {
        b.pole(Mat::STEEL, at(-39.), c + k * 1.04, 5.36, 0.038, 2.72, ZINC);
    }
    // The platform runs on under the hall, below white slatted panels and
    // two rows of lamps, past square columns clad in pale panels.
    b.box_(Mat::LIGHT, at(-47.4), c, 6.55, 9.2, 0.05, 28.6, 0xc9c8c3);
    for i in (-15..=15).map(f64::from) {
        b.box_(Mat::BASE, at(-47.4), c + i * 0.3, 6.522, 0.014, 0.012, 28.6, 0x86857f);
    }
    for i in (0..9).map(f64::from) {
        for k in [-1., 1.] {
            b.box_(Mat::LAMP, at(-35. - 3.1 * i), c + k * 1.9, 6.505, 0.13, 0.03, 1.5, 0xf2f5f6);
        }
    }
    for t in [-41.5, -50.5, -59.5] {
        b.box_(Mat::BASE, at(t), c, (f + 6.52) / 2., 1.02, 6.52 - f, 1.02, 0xcfccc4);
        b.box_(Mat::BASE, at(t), c, f + 0.06, 1.05, 0.12, 1.05, 0x4f4b46);
        for h in js::upto(0.62, 6.4 - f, 0.62) {
            b.box_(Mat::BASE, at(t), c, f + h, 1.028, 0.012, 1.028, 0x7f7c75);
        }
    }
    let d = at(-86.4);
    b.box_(Mat::STEEL, d, x(-41.67), 9.17, 53.32, 4.11, 6.88, 0x498387);
    for h in [6.99, 11.31] {
        b.box_(Mat::BASE, d, x(-41.67), h, 53.53, 0.303, 7.12, 0xb8b8b5);
    }
    for i in (0..27).map(f64::from) {
        b.box_(Mat::BASE, d, x(-15.62 - 2. * i), 9.13, 0.058, 4.11, 6.95, ZINC);
    }
    for q in [-22., -45., -65.] {
        b.pole(Mat::CEMENT, d, x(q), -0.4, 0.66, 14.68, 0xb1b7b6);
    }
    let hub = x(-88.47);
    b.box_(Mat::BASE, at(-98.), hub, 1.3, 39.43, 16.29, 113., 0xb9bebb);
    for j in (0..4).map(f64::from) {
        b.box_(Mat::STEEL, at(-98.), hub, -3.95 + j * 3.89, 39.7, 2.44, 113.14, 0x45656b);
        b.box_(Mat::BASE, at(-98.), hub, -5.39 + j * 3.89, 40.17, 0.5, 113.6, 0xd3d4d1);
    }
    for j in (0..15).map(f64::from) {
        b.box_(Mat::BASE, at(-42. - j * 8.), hub, 1.21, 39.98, 16.36, 0.46, IVORY);
    }
}

// The glass lobby of exit 1 stands at the road-side corner of the hall and
// carries the station name in free letters. Its place, size and colours are
// read from Commons photos of 2018 and earlier. The end of the hall it stands
// at follows exit 1 (node 5021795168) and the outline 226245410 of the map.
/// Strokes of the three letters, as [q, y, width, height].
const LETTERS: [&[[f64; 4]]; 3] = [
    // 개
    &[[-0.52, 0.52, 0.62, 0.17], [-0.3, 0.02, 0.17, 0.98], [0.18, 0., 0.17, 1.7], [0.62, 0., 0.17, 1.9], [0.4, 0.05, 0.3, 0.17]],
    // 화
    &[
        [-0.25, 0.86, 0.34, 0.16],
        [-0.25, 0.62, 0.9, 0.16],
        [-0.25, -0.42, 0.17, 0.34],
        [-0.25, -0.62, 1.1, 0.17],
        [0.55, 0., 0.17, 1.9],
        [0.78, 0.02, 0.32, 0.17],
    ],
    // 역
    &[
        [0.36, 0.68, 0.36, 0.16],
        [0.36, 0.3, 0.36, 0.16],
        [0.62, 0.32, 0.17, 1.12],
        [0.02, -0.46, 1.36, 0.17],
        [0.62, -0.7, 0.17, 0.56],
    ],
];
/// The round part of each letter, as [q, y, radius].
const ROUNDS: [Option<[f64; 3]>; 3] = [None, Some([-0.25, 0.17, 0.3]), Some([-0.24, 0.48, 0.39])];
fn lobby(b: &Batch, st: &Platform, c: f64) {
    let dir = b.course.dir;
    // It closes the far end of the hall, away from Gimpo Airport: the map has
    // exit 1 134 m behind the stopping point.
    let at = |t: f64| st.d - dir * (162. + t);
    let x = |q: f64| c - dir * q;
    let near = -16.4;
    let wide = 12.6;
    let mid = near - wide / 2.;
    let front = -29.;
    let deep = 27.;
    let foot = -0.95;
    let top = 15.7;
    let tall = top - foot;
    let frame = 0xc9cdca;
    let blue = 0x1f5fb4;
    b.box_(Mat::PAINT, at(front - deep / 2.), x(mid), (top + foot) / 2., wide, tall, deep, 0xa6c6c9);
    b.box_(Mat::BASE, at(front - deep / 2.), x(mid), top + 0.12, wide + 0.5, 0.34, deep + 0.5, frame);
    for i in js::range_to(0., 6.) {
        let w = if i % 6. != 0. { 0.09 } else { 0.42 };
        b.box_(Mat::BASE, at(front + 0.05), x(near - wide * i / 6.), (top + foot) / 2., w, tall, 0.16, frame);
    }
    for i in js::range_to(0., 9.) {
        b.box_(Mat::BASE, at(front - deep * i / 9.), x(near - wide - 0.03), (top + foot) / 2., 0.14, tall, 0.12, frame);
    }
    for y in js::upto(5.4, top, 1.14) {
        b.box_(Mat::BASE, at(front + 0.05), x(mid), y, wide, 0.075, 0.14, frame);
        b.box_(Mat::BASE, at(front - deep / 2.), x(near - wide - 0.03), y, 0.12, 0.075, deep, frame);
    }
    // Blue canopy on two round columns, with the dark doorway beneath.
    b.box_(Mat::PAINT, at(front + 2.6), x(mid), 3.95, wide + 5.4, 1.1, 6.4, blue);
    b.box_(Mat::LIGHT, at(front + 2.6), x(mid), 3.38, wide + 4.8, 0.05, 6., 0xb9bbb7);
    for k in [-1., 1.] {
        b.pole(Mat::BASE, at(front + 4.6), x(mid + k * (wide / 2. + 0.6)), 1.2, 0.46, 4.4, frame);
    }
    b.box_(Mat::STEEL, at(front + 0.1), x(mid), 1.2, wide - 0.9, 4.1, 0.12, 0x37484c);
    b.box_(Mat::PAINT, at(front + 5.84), x(mid), 3.95, 3.4, 0.5, 0.06, 0x2b2d30);
    // The road-side eaves of the hall carry the same blue.
    b.box_(Mat::PAINT, at(-81.), x(-16.3), 14.3, 0.34, 0.72, 97.2, blue);
    // The letters face away from the platforms and read along q.
    let scale = 1.16;
    for (i, (strokes, round)) in LETTERS.iter().zip(ROUNDS).enumerate() {
        let centre = mid + (i as f64 - 1.) * 3.7;
        for &[q, y, w, h] in *strokes {
            b.box_(Mat::BASE, at(front + 0.42), x(centre + q * scale), 15.2 + y * scale, w * scale, h * scale, 0.2, IVORY);
        }
        let Some([q, y, r]) = round else { continue };
        for j in js::range(0., 10.) {
            let e = 2. * PI * (j + 0.5) / 10.;
            b.box_r(
                Mat::BASE,
                at(front + 0.42),
                x(centre + (q + r * js::cos(e)) * scale),
                15.2 + (y + r * js::sin(e)) * scale,
                0.17 * scale,
                2.1 * r * js::tan(PI / 10.) * scale,
                0.2,
                IVORY,
                0.,
                0.,
                -dir * e,
            );
        }
    }
}

fn block(b: &Batch, material: Mat, t: f64, q: f64, h: f64, w: f64, y: f64, l: f64, color: u32, slope: f64) {
    let p = point(t, q, h);
    b.block(material, p.x, p.y, p.z, w, y, l, color, YAW - js::atan(slope));
}

// OSM 226245433 is the loop around the sheds. The single access track
// (420058750) runs beside it, joined by 420058747, then continues past
// the storage ladder as a headshunt. The first 41 m follow the running
// road in way.ts. The far side of the depot remains simplified.
const SHED_TRACKS: [f64; 11] = [62., 70.7, 76.7, 82.7, 90.5, 96.9, 102.8, 112., 116.1, 121., 126.4];
pub const HEADSHUNT: [[f64; 2]; 20] = [
    [374.1, 3.1],
    [399.2, 8.6],
    [416.5, 15.2],
    [429.7, 19.9],
    [447.7, 28.4],
    [483.2, 46.9],
    [520.2, 62.3],
    [548.1, 73.8],
    [593.6, 92.6],
    [619., 100.9],
    [644., 105.3],
    [665.8, 106.8],
    [803.2, 108.1],
    [834.3, 111.3],
    [932.5, 125.4],
    [979.1, 126.2],
    [1012.9, 125.6],
    [1050.1, 124.2],
    [1077.6, 121.1],
    [1113.4, 114.2],
];
// OSM 1162782623–30. Each of the eight buffer roads joins a node
// on the loop, so a reversing move can reach it from the headshunt.
const SIDINGS: [&[[f64; 2]]; 8] = [
    &[[254.9, 30.9], [350.5, 44.9], [396., 51.], [431., 60.1], [467., 70.1], [494., 77.8], [538., 89.3], [601.6, 105.6]],
    &[[250., 44.4], [346., 58.3], [446., 71.4], [494., 77.8]],
    &[[251., 40.6], [347., 54.6], [452., 67.8], [467., 70.1]],
    &[[252., 37.2], [348., 51.2], [431., 60.1]],
    &[[335., 25.5], [404., 35.8], [454., 47.7], [501., 65.]],
    &[[335., 29.8], [406., 39.6], [421., 42.8], [474., 58.1], [501., 65.], [536.5, 77.7]],
    &[[335., 33.3], [396.7, 43.2], [423., 49.3], [467., 61.], [495., 67.9], [529., 79.7], [571., 93.5]],
    &[[334., 37.9], [395., 47.2], [419., 52.9], [529., 79.7]],
];
/// The order of the web: the loop, headshunt, joint and sidings, then the rest.
pub fn fan() -> Vec<&'static [Point]> {
    const FIRST: [&[Point]; 3] = [
        &[
            [-120., 116.],
            [-112., 100.],
            [-102., 79.],
            [-89., 60.],
            [-73., 43.],
            [-52., 27.],
            [-29., 15.],
            [-5., 7.5],
            [23., 5.8],
            [65., 6.09],
            [355., 8.1],
            [378., 9.6],
            [401., 14.7],
            [424., 24.2],
            [446., 32.2],
            [518.2, 68.2],
            [536.5, 77.7],
            [571., 93.5],
            [601.6, 105.6],
            [680.2, 121.9],
        ],
        &HEADSHUNT,
        &[[446., 32.2], [483.2, 46.9]],
    ];
    const REST: &[&[Point]] = &[
        &[[140., 62.], [160., 62.3], [188., 64.4], [218., 70.5], [246., 79.5], [289., 96.3], [313., 104.9], [345., 113.6]],
        &[[140., 70.7], [161., 71.], [188., 73.7], [215., 80.1], [288., 100.7], [313., 104.9]],
        &[
            [140., 76.7],
            [161., 77.],
            [187., 79.7],
            [213., 85.1],
            [286., 105.6],
            [345., 113.6],
            [436., 125.6],
            [544.1, 125.8],
            [585.7, 126.3],
            [676.2, 127.4],
            [743.7, 127.],
            [833.6, 128.7],
            [858.8, 129.2],
            [897.1, 130.],
            [950.3, 131.],
        ],
        &[[140., 82.7], [162., 83.], [187., 85.5], [211., 90.9], [260., 103.4]],
        &[[140., 90.5], [162., 90.8], [184., 92.4], [260., 103.4], [284., 110.6], [307., 116.2]],
        &[[140., 96.9], [162., 97.3], [183., 98.1], [307., 116.2], [381., 124.2], [436., 125.6]],
        &[[140., 102.8], [162., 103.1], [185., 105.8], [306., 122.1], [323., 123.6], [358., 124.], [381., 124.2]],
        &[[140., 112.], [170., 112.4], [216., 118.5], [258., 124.1], [295., 128.9]],
        &[[140., 116.1], [190., 116.9], [216., 118.5]],
        &[[140., 121.], [230., 122.5], [258., 124.1]],
        &[[140., 126.4], [175., 127.], [295., 128.9], [310., 129.2], [335., 126.7], [358., 124.]],
        &[[544.1, 125.8], [600.9, 121.4], [630.7, 120.4], [680.2, 121.9], [711.8, 122.3], [743.7, 127.]],
        &[[711.8, 122.3], [833.8, 124.7], [860.7, 124.6], [902.7, 123.8], [932.5, 125.4]],
        &[[858.8, 129.2], [876.9, 127.], [902.7, 123.8]],
        &[[860.7, 124.6], [876.9, 127.], [897.1, 130.]],
        &[[520.2, 62.3], [559., 72.9], [599.5, 78.3], [620.4, 78.5], [641.5, 79.5]],
        &[[559., 72.9], [594.5, 81.9], [620.8, 84.5], [641.1, 84.9]],
        &[[548.1, 73.8], [593.1, 85.7], [621.1, 89.3], [640.9, 89.7]],
    ];
    FIRST.into_iter().chain(SIDINGS).chain(REST.iter().copied()).collect()
}
/// 전선이 지나는 자리. 선로는 바뀌지 않으므로 한 번만 정한다.
static YARD: LazyLock<Yard> = LazyLock::new(|| {
    let rows = fan();
    let lead = rows.iter().position(|r| *r == &HEADSHUNT[..]).expect("the headshunt");
    Yard::new(rows, lead)
});
fn tracks(b: &Batch, rows: &[&[Point]], entry: f64) {
    let grey = 0x888e8b;
    // Offset and lift of the roads at each mast.
    let mut anchors: Vec<(f64, Vec<(f64, f64)>)> = YARD.supports.iter().map(|&t| (t, vec![])).collect();
    // The two game directions have different grades. The lead meets the
    // yard at 374.1 and regains the yard grade before OSM 420058747 joins it.
    let dip = |t: f64| entry * (1. - smoothstep(HEADSHUNT[0][0], HEADSHUNT[5][0], t));
    for (n, &row) in rows.iter().enumerate() {
        let main = row == &HEADSHUNT[..];
        let near = row[0][1] < 50. || row[0][0] < 0.;
        for i in js::range(1., row.len() as f64) {
            let [t, x] = row[(i - 1.) as usize];
            let [u, z] = row[i as usize];
            let d = js::hypot(&[u - t, z - x]);
            let rise = |a: f64| if main { dip(t) * (1. - a) + dip(u) * a } else { 0. };
            let side =
                |a: f64, q: f64, y: f64| point(t + a * (u - t) - q * (z - x) / d, x + a * (z - x) + q * (u - t) / d, y + rise(a));
            let slab = |key: Mat, q: f64, h: f64, w: f64, height: f64, color: u32| {
                strip(b, key, side(0., q, h), side(1., q, h), w, height, color, 0.)
            };
            // 자갈은 침목 윗면(-0.161)의 바로 밑까지 찬다.
            slab(DEPOT_BALLAST, 0., if WEB_LOOK { -0.479 } else { -0.445 }, 3.12, 0.49, 0xb2a692);
            if main && t < HEADSHUNT[5][0] {
                slab(Mat::BASE, 0., -1.97, 3.63, 2.61, 0x837861);
            }
            for k in [-1., 1.] {
                strip(b, DEPOT_BALLAST, side(0., k * 1.756, -0.49), side(1., k * 1.756, -0.49), 0.664, 0.13, 0xa99c88, k * 0.68);
                if !WEB_LOOK {
                    beside::rail(b, side(0., k * 0.751, 0.), side(1., k * 0.751, 0.));
                    continue;
                }
                slab(Mat::RAIL_WEB, k * 0.751, -0.089, 0.082, 0.156, 0x724c36);
                slab(Mat::CHROME, k * 0.751, -0.014, 0.069, 0.029, 0xd7c9b5);
            }
            if !WEB_LOOK {
                beside::sleepers(b, [-0.751, 0.751].map(|q| side(0., q, 0.)), [-0.751, 0.751].map(|q| side(1., q, 0.)));
                continue;
            }
            let count = js::ceil(d / (if near { 0.69 } else { 1.24 }));
            for j in js::range(0., count) {
                let p = (j + 0.5) / count;
                strip(b, Mat::SLEEPER, side(p, -1.15, -0.244), side(p, 1.15, -0.244), 0.26, 0.18, 0x8c857a, 0.);
            }
        }
        // Messenger and contact wire with suspension droppers, straight from support to support.
        let nodes = YARD.nodes(n, 0);
        for w in nodes.windows(2) {
            let [[t, x], [u, z]] = [w[0], w[1]];
            let long = js::hypot(&[u - t, z - x]);
            let (lift, drop) = (|a: f64| if main { mix(dip(t), dip(u), a) } else { 0. }, 0.42 * js::pow(long / 35., 2.));
            let wire = |a: f64, y: f64| point(mix(t, u, a), mix(x, z, a), y + lift(a));
            // The messenger alone sags. The contact wire hangs level from the droppers.
            let messenger = |a: f64| wire(a, 5.58 - 4. * a * (1. - a) * drop);
            let drops = js::ceil(long / 6.);
            strip(b, Mat::STEEL, wire(0., 4.6), wire(1., 4.6), 0.032, 0.034, 0x4e4a45, 0.);
            for j in js::range(0., drops) {
                let [a, z] = [j / drops, (j + 1.) / drops];
                strip(b, Mat::STEEL, messenger(a), messenger(z), 0.032, 0.034, 0x4e4a45, 0.);
                if j > 0. {
                    b.rod(Mat::BASE, wire(a, 4.6), messenger(a), 0.015, grey, 0.);
                }
            }
        }
        for (t, axes) in &mut anchors {
            if !YARD.holds(n, *t) {
                continue;
            }
            let Some(q) = YARD.wire(n, *t, 0) else { continue };
            if !axes.iter().any(|a| js::abs(a.0 - q) < 1.3) {
                axes.push((q, if main { dip(*t) } else { 0. }));
            }
        }
        if SIDINGS.contains(&row) || main {
            // Stop faces point along the rails towards the train. The headshunt
            // is the only modelled dead end facing back towards the station.
            let sign = if main { -1. } else { 1. };
            let [t, x] = if sign > 0. { row[0] } else { row[row.len() - 1] };
            let [u, z] = if sign > 0. { row[1] } else { row[row.len() - 2] };
            let slope = (z - x) / (u - t);
            block(b, Mat::STEEL, t, x, 0.48, 1.86, 1.08, 0.43, 0x414749, slope);
            block(b, Mat::PAINT, t + 0.24 * sign, x + 0.24 * sign * slope, 0.93, 2.08, 0.27, 0.09, 0xe5b34e, slope);
            for k in [-1., 1.] {
                block(
                    b,
                    Mat::RUBBER,
                    t + 0.34 * sign - 0.61 * k * slope,
                    x + 0.34 * sign * slope + 0.61 * k,
                    0.93,
                    0.35,
                    0.33,
                    0.16,
                    0x252628,
                    slope,
                );
            }
        }
    }
    for (t, mut list) in anchors.into_iter().filter(|a| !a.1.is_empty()) {
        js::sort_by(&mut list, |a, b| a.0 - b.0);
        let mut left = 0.;
        for i in js::range(0., list.len() as f64) {
            // A mast in a narrow gap would foul the next road. Wait for
            // sufficient space even if that makes the portal a little wider.
            if i + 1. < list.len() as f64 {
                let gap = list[(i + 1.) as usize].0 - list[i as usize].0;
                if gap < 5.8 || gap < 13. && list[i as usize].0 - list[left as usize].0 < 28. {
                    continue;
                }
            }
            let start = list[left as usize].0;
            let end = list[i as usize].0;
            let lo = start - 2.4;
            let hi = end + 2.46;
            let mid = (lo + hi) / 2.;
            let bracket = |q: f64| {
                let pier = if entry < 0. && q <= cut_edge(t) { -entry + 0.32 } else { 0.13 };
                block(b, Mat::CEMENT, t, q, 0.014 - pier / 2., 0.58, 1.22 + pier, 0.64, 0x878788, 0.);
                block(b, Mat::BASE, t, q, 3.74, 0.207, 6.43, 0.237, grey, 0.);
                for k in [-1., 1.] {
                    block(b, Mat::STEEL, t, q + k * 0.105, 3.74, 0.061, 6.43, 0.326, 0x878e8a, 0.);
                }
            };
            bracket(hi);
            if i > left {
                bracket(lo);
                for h in [6.37, 6.91] {
                    block(b, Mat::BASE, t, mid, h, hi - lo, 0.085, 0.166, grey, 0.);
                }
                let n = js::ceil((hi - lo) / 0.83);
                for j in js::range(0., n) {
                    let q = lo + (hi - lo) * j / n;
                    b.rod(
                        Mat::BASE,
                        point(t, q, if j % 2. != 0. { 6.37 } else { 6.91 }),
                        point(t, q + (hi - lo) / n, if j % 2. != 0. { 6.91 } else { 6.37 }),
                        0.034,
                        grey,
                        0.,
                    );
                }
            } else {
                block(b, Mat::BASE, t, start + 0.83, 6.35, 3.29, 0.112, 0.119, grey, 0.);
                b.rod(Mat::STEEL, point(t, hi, 6.89), point(t, start, 6.35), 0.038, grey, 0.);
            }
            for &(q, shift) in &list[left as usize..=i as usize] {
                block(b, Mat::BASE, t, q, 6.01 + shift / 2., 0.065, 0.87 - shift, 0.068, grey, 0.);
                block(b, Mat::RUBBER, t, q, 6.14, 0.139, 0.34, 0.132, 0x645347, 0.);
                block(b, Mat::BASE, t, q + 0.48, 5.46 + shift / 2., 0.059, 1.79 - shift, 0.058, grey, 0.);
                block(b, Mat::STEEL, t, q + 0.23, 4.625 + shift, 0.82, 0.045, 0.078, grey, 0.);
            }
            left = i + 1.;
        }
    }
}

// Short scissors in front of the terminal (OSM 226245407/422).
// This is scenery only. The simulation continues on its assigned route.
struct Scissors {
    center: f64,
    half: f64,
    a: f64,
    z: f64,
}
impl Scissors {
    fn new(c: &Course, st: &Platform) -> Self {
        let center = st.d + c.dir * 215.;
        let half = 41.;
        Self { center, half, a: center - half, z: center + half }
    }
    fn position(&self, d: f64) -> f64 {
        let t = js::min(1., js::max(0., (d - self.a) / (self.z - self.a)));
        t * t * (3. - 2. * t)
    }
}
/// The two roads of the scissors at d.
pub fn scissors_axes(c: &Course, d: f64) -> Vec<f64> {
    if c.line.code != "K9" {
        return vec![];
    }
    let st = c.nearest(d);
    if st.stop.code != "901" || (d - st.d - c.dir * 215.).abs() > 41. {
        return vec![];
    }
    let plan = Scissors::new(c, st);
    let span = gap_at(c, d);
    vec![span * plan.position(d), span * (1. - plan.position(d))]
}
fn scissors(b: &Batch, st: &Platform) {
    let c = &b.course;
    let plan = Scissors::new(c, st);
    let Scissors { center, half, a, z } = plan;
    // 두 본선은 건넘선을 지나는 동안에도 모이고 있다.
    let span = |d: f64| gap_at(c, d);
    let w = rail_centre(c.line.train.gauge);
    let position = |d: f64| plan.position(d);
    for k in [-1., 1.] {
        let shift = |d: f64| span(d) * (if k < 0. { position(d) } else { 1. - position(d) });
        for x in [-w, w] {
            b.sweep_with(
                Mat::RAIL_WEB,
                a + 5.,
                z - 5.,
                &[
                    P(x - 0.061, -0.157),
                    P(x - 0.031, -0.09),
                    P(x - 0.031, -0.02),
                    P(x + 0.031, -0.02),
                    P(x + 0.031, -0.09),
                    P(x + 0.061, -0.157),
                ],
                0x724c36,
                1.,
                0.56,
                Sweep { shift: Some(&shift), banked: true, ..Default::default() },
            );
            b.sweep_with(
                Mat::CHROME,
                a + 5.,
                z - 5.,
                &[P(x - 0.034, -0.02), P(x - 0.033, -0.002), P(x + 0.033, -0.002), P(x + 0.034, -0.02)],
                0xd7c9b5,
                1.,
                0.56,
                Sweep { shift: Some(&shift), banked: true, ..Default::default() },
            );
        }
        b.sweep_with(
            Mat::STEEL,
            a,
            z,
            &[P(-0.014, 4.595), P(-0.014, 4.619), P(0.014, 4.619), P(0.014, 4.595)],
            0x564945,
            1.,
            1.6,
            Sweep { shift: Some(&shift), ..Default::default() },
        );
        for side in [-1., 1.] {
            let tip = center + side * (half - 5.);
            let x = shift(tip);
            let toward = if x < span(tip) / 2. { 1. } else { -1. };
            b.box_(Mat::BASE, tip, x - toward * 1.73, -0.11, 0.631, 0.24, 1.21, 0x393d42);
            b.box_(Mat::STEEL, tip, x - toward * 1.73, 0.028, 0.65, 0.059, 1.22, 0x8e9190);
            for j in [-1., 1.] {
                b.box_(Mat::STEEL, tip + j * 0.22, x - toward * 0.72, -0.11, 2.35, 0.051, 0.089, 0x56575a);
            }
            // 건넘선의 안쪽 레일이 본선의 안쪽 레일과 만나는 자리.
            let from = |d: f64| js::min(shift(d), span(d) - shift(d));
            let away = js::through(0., half, 0.25).into_iter().find(|t| from(center + side * t) <= 2. * w).unwrap_or(half);
            let frog = center + side * away;
            b.box_(
                Mat::STEEL,
                frog,
                (if x < span(tip) / 2. { 0. } else { span(frog) }) + toward * (w - 0.154),
                -0.075,
                0.076,
                0.119,
                4.7,
                0x63574a,
            );
        }
    }
    // The centre of each bearer must line up with the 625 mm track grid.
    for (from, to) in js::upto(a, z - 1., 10.25).into_iter().map(|d| (d, js::min(z, d + 10.25))) {
        let wide = span((from + to) / 2.);
        b.sweep(ballast(&b.kit), from, to, &[P(0.91, -0.292), P(wide / 2., -0.275), P(wide - 0.91, -0.292)], 0xb4a99a, 1.7, 2.);
    }
    for d in js::upto(js::ceil(a / 0.625) * 0.625, z, 0.625) {
        b.box_(Mat::SLEEPER, d, span(d) / 2., -0.242, span(d) - 2.4, 0.18, 0.26, 0x8c857a);
    }
}

// Stationary six-car sets. Place each car between two points on its own
// road; the last cars already stand on the curve out of the siding.
// Reference for the open yard and stop faces: skywalker222.tistory.com/486
fn stabled(b: &Batch, row: &[Point]) {
    let along = |mut distance: f64| {
        for i in js::range(1., row.len() as f64) {
            let [t, q] = row[(i - 1.) as usize];
            let [u, x] = row[i as usize];
            let length = js::hypot(&[u - t, x - q]);
            if distance <= length {
                return [t + (u - t) * distance / length, q + (x - q) * distance / length];
            }
            distance -= length;
        }
        row[row.len() - 1]
    };
    for car in (0..6).map(f64::from) {
        let start = 3.5 + car * 19.94;
        let [t, q] = along(start);
        let [u, z] = along(start + 19.94);
        let length = js::hypot(&[u - t, z - q]);
        let cos = (u - t) / length;
        let sin = (z - q) / length;
        let part = |key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, color: u32| {
            block(b, key, t + d * cos - x * sin, q + d * sin + x * cos, y, w, h, l, color, sin / cos)
        };
        part(Mat::BASE, 10., 0., 2.33, 3.09, 2.78, 19.58, 0xbfc1ba);
        part(Mat::STEEL, 10., 0., 3.84, 2.88, 0.28, 19.58, 0xc6cac4);
        part(Mat::BASE, 10., 0., 0.72, 2.59, 0.48, 19.57, 0x353638);
        part(Mat::PAINT, 10., 0., 1.78, 3.121, 0.45, 19.58, LINE_GOLD);
        for d in [3.57, 16.43] {
            part(Mat::RUBBER, d, 0., 0.412, 2.46, 0.738, 2.82, 0x343737);
            part(Mat::BASE, d, 0., 4.086, 2.27, 0.29, 3.85, 0x969b9a);
        }
        for d in [5.23, 10., 14.77] {
            part(Mat::STEEL, d, 0., 2.66, 3.126, 1.21, 2.36, 0x3e4c53);
        }
        for d in [2.91, 7.64, 12.36, 17.09] {
            part(Mat::STEEL, d, 0., 2.23, 3.146, 2.24, 1.65, 0xadb4b6);
            part(Mat::PAINT, d, 0., 1.78, 3.156, 0.45, 1.65, LINE_GOLD);
            for k in [-1., 1.] {
                part(Mat::STEEL, d + k * 0.385, 0., 2.73, 3.157, 1.02, 0.546, 0x334248);
            }
        }
        if car == 0. || car == 5. {
            let s = if car == 0. { -1. } else { 1. };
            let x = if s > 0. { 19.84 } else { 0.16 };
            part(Mat::RUBBER, x, 0., 2.34, 3.09, 2.97, 0.397, 0x20242a);
            part(Mat::STEEL, x + s * 0.211, 0., 2.77, 2.77, 1.55, 0.071, 0x24313c);
            part(Mat::PAINT, x + s * 0.243, 0., 1.67, 3.09, 0.45, 0.08, 0xb99a59);
            for k in [-1., 1.] {
                part(Mat::PAINT, x + s * 0.234, 0.986 * k, 1.24, 0.53, 0.095, 0.056, 0xa55040);
            }
        }
        if car > 0. {
            part(Mat::RUBBER, 0.04, 0., 2.21, 2.61, 2.84, 0.83, 0x303539);
        }
    }
}

fn depot(b: &Batch) {
    // The maintenance hall fronts the fan. Floor openings on the east
    // elevation follow OSM 1162781129 and the individual inspection tracks.
    block(b, Mat::BASE, 69., 86.5, 5.73, 92.4, 12.83, 139., 0xd9dbd9, 0.);
    block(b, Mat::PAINT, 69., 86.5, 12.31, 94., 0.42, 140.76, 0x6a89a2, 0.);
    for x in [40.14, 132.86] {
        for i in (0..29).map(f64::from) {
            let t = 2.5 + 4.79 * i;
            for y in [3.03, 8.79] {
                block(b, Mat::STEEL, t, x, y, 0.32, 1.52, 3.2, 0x6f8f93, 0.);
                block(b, Mat::STEEL, t, x - 0.21, y, 0.091, 1.6, 0.068, ZINC, 0.);
                block(b, Mat::BASE, t, x - 0.178, y - 0.81, 0.175, 0.102, 3.36, IVORY, 0.);
            }
            block(b, Mat::BASE, t + 2.35, x, 5.8, 0.327, 12.31, 0.18, ZINC, 0.);
        }
        block(b, Mat::PAINT, 69., x, 11.6, 0.58, 0.84, 140., 0x4b7690, 0.);
    }
    for q in SHED_TRACKS {
        block(b, Mat::RUBBER, 139.08, q, 2.54, 4., 6.24, 0.91, 0x20272b, 0.);
        block(b, Mat::STEEL, 139.64, q, 6.13, 4.12, 1.13, 0.23, 0x6d747b, 0.);
        block(b, Mat::STEEL, 139.09, q, 9.08, 4.35, 1.98, 0.39, BLUE_GLASS, 0.);
        for k in [-1., 1.] {
            block(b, Mat::BASE, 139.53, q + 2.056 * k, 2.88, 0.196, 6.93, 0.44, ZINC, 0.);
            for i in (0..4).map(f64::from) {
                block(b, Mat::PAINT, 139.77, q + 2.056 * k, 0.16 + i * 0.364, 0.209, 0.155, 0.056, 0xd9ad35, 0.);
            }
        }
    }
    for x in [50., 66., 82., 98., 114.] {
        block(b, Mat::BASE, 69., x, 12.99, 4.58, 1.22, 119., IVORY, 0.);
        block(b, Mat::STEEL, 69., x, 12.96, 4.77, 0.62, 117., BLUE_GLASS, 0.);
    }
    block(b, Mat::BASE, 51., 181.7, 5.62, 88., 14.1, 181., 0x9ca4a5, 0.);
    for h in [2.24, 8.34, 11.78] {
        block(b, Mat::STEEL, 51., 137.55, h, 0.89, 1.52, 178., BLUE_GLASS, 0.);
    }
    // Administration wing with its rounded blue-green curtain wall.
    block(b, Mat::BASE, -133., 43.6, 9.2, 57.67, 19.9, 31.66, 0xbec7c6, 0.);
    for i in (0..6).map(f64::from) {
        let h = 1.45 + i * 3.13;
        block(b, Mat::STEEL, -133., 45., h, 55.66, 2.31, 32.12, 0x316072, 0.);
        for (r, dy, height, col) in [(16.44, 0., 3.15, 0x3a707c), (16.61, 1.43, 0.3, 0xc9ccca)] {
            let p = point(-133., 18.1, h + dy);
            b.add(&CYLINDER, Mat::BASE, Matrix4::new().make_scale(r, height, r).set_position(p.x, p.y, p.z), col);
        }
        for j in (0..21).map(f64::from) {
            block(b, Mat::BASE, -116.91, 35. + j * 1.81, h, 0.077, 2.42, 0.12, ZINC, 0.);
        }
    }
    // Two groups of service buildings at the throat (420058705/713).
    for [t, q, width, length] in [[650.8, 53.5, 19.7, 48.8], [667., 84.9, 21., 51.]] {
        block(b, Mat::BASE, t, q, -1.71, width, 13.68, length, 0x956c50, 0.);
        block(b, Mat::BASE, t, q, 5.23, width + 1.14, 0.28, length + 1.44, 0x5482a1, 0.);
        for j in (-2..=2).map(f64::from) {
            block(b, Mat::STEEL, t + j * 8., q - width / 2., 2.89, 0.35, 1.97, 4.58, BLUE_GLASS, 0.);
            block(b, Mat::BASE, t + j * 8., q - width / 2., 1.89, 0.66, 0.17, 4.99, IVORY, 0.);
        }
    }
    // OSM 1162782617–19 pass through the station end of the shed.
    for q in [79.5, 84.9, 89.7] {
        block(b, Mat::RUBBER, 641.33, q, 2.25, 4.08, 5.2, 0.36, 0x21282a, 0.);
        for k in [-1., 1.] {
            block(b, Mat::BASE, 641.12, q + 2.1 * k, 2.25, 0.17, 5.39, 0.27, ZINC, 0.);
            for j in (0..4).map(f64::from) {
                block(b, Mat::PAINT, 640.97, q + 2.1 * k, 0.24 + 0.36 * j, 0.18, 0.15, 0.06, 0xd9ad35, 0.);
            }
        }
    }
}

// Left bank (q=-19) is fixed. Keep the right edge just beyond the
// diverging road until its ballast clears the yard surface.
const WIDTHS: [[f64; 2]; 13] = [
    [-156., 5.25],
    [65., 5.25],
    [95., 5.25],
    [150., 5.25],
    [230., 5.25],
    [374., 8.4],
    [388., 12.8],
    [403., 19.6],
    [420., 25.5],
    [435., 32.],
    [450., 15.],
    [483., 15.],
    [560., 64.],
];
fn cut_edge(t: f64) -> f64 {
    WIDTHS.iter().rfind(|w| w[0] <= t).map_or(5.25, |w| w[1])
}
fn landscape(b: &Batch, st: &Platform) {
    let rng = random(901.);
    // Replace the vertical drop to the coarse DEM with a continuous sloping
    // yard. The front third shares the rail datum with the departure track.
    let pad = |a: f64, z: f64, x: f64, q: f64, y: f64, color: u32, key: Mat| {
        let mid = (x + q) / 2.;
        strip(b, key, point(a, mid, y - 0.22), point(z, mid, y - 0.22), q - x, 0.44, color, 0.);
    };
    // A single yard-height slab buried both descending running roads.
    // Open a cut between the service road and the inspection fan. Widen it
    // along the lead and bring its invert below the rail bed in either view.
    let c = &b.course;
    let shift = |t: f64| js::min(0., b.frame(st.d + c.dir * (t + (if c.dir < 0. { 2. } else { 0. }))).y - level(t));
    // 농지 쪽의 자갈과 소나무는 벌어진 상행 선로만큼 물러난다. 자리의 값은 3.86 m 간격에서 정했다.
    let wider = |t: f64| js::max(0., gap_at(c, st.d + c.dir * t) - 3.86);
    for i in js::range(1., WIDTHS.len() as f64) {
        let [t, edge] = WIDTHS[(i - 1.) as usize];
        let u = WIDTHS[i as usize][0];
        let bottom = |a: f64, y: f64| point(a, (edge - 19.) / 2., y + shift(a));
        strip(b, Mat::BASE, bottom(t, -4.941), bottom(u, -4.941), edge + 19., 8.44, 0x7f795f, 0.);
        if t < 450. {
            // Past the platforms the bank on the farm side is grass up to the
            // shoulder of the track.
            let q = if t < 95. { -19. } else { -5.6 - wider(t) };
            let mid = |a: f64, l: f64, r: f64| {
                let mut p = bottom(a, -0.68);
                *p.add(point(a, (l + r) / 2., 0.)).sub(point(a, (edge - 19.) / 2., 0.))
            };
            strip(b, DEPOT_BALLAST, mid(t, q, edge), mid(u, q, edge), edge - q, 0.44, 0xbcb2a2, 0.);
            if q > -19. {
                strip(b, DEPOT_GRASS, mid(t, -19., q), mid(u, -19., q), q + 19., 0.44, 0x949c75, 0.);
            }
        } else {
            strip(b, DEPOT_GRASS, bottom(t, -0.88), bottom(u, -0.88), edge + 19., 0.44, 0x949c75, 0.);
        }
        for [l, r] in [[-72., -19.], [edge, 133.]] {
            pad(t, u, l, r, -0.664, 0x949c75, DEPOT_GRASS);
            strip(b, Mat::BASE, point(t, (l + r) / 2., -4.941), point(u, (l + r) / 2., -4.941), r - l, 8.44, 0x7f795f, 0.);
        }
    }
    for [t, u] in [[-156., 65.], [65., 560.]] {
        pad(t, js::min(u, 383.), 13.4, 17.48, -0.565, 0x92918c, Mat::BASE);
        for q in [13.69, 17.2] {
            pad(t, js::min(u, 383.), q, q + 0.127, -0.548, 0xdad4bc, Mat::BASE);
        }
        pad(t, u, -32., -28.6, -0.571, 0x7e786d, Mat::BASE);
        for q in [-71.8, 132.83] {
            pad(t, u, q, q + 0.32, -0.762, 0x77786d, Mat::CEMENT);
        }
    }
    // Keep the inspection fan and headshunt on the same embankment as
    // their rails while the terrain falls away on the main-line side.
    for [t, u, edge] in [[560., 710., 64.], [710., 935., 95.], [935., 1119., 105.]] {
        pad(t, u, edge, 133., -0.664, 0x949c75, DEPOT_GRASS);
        let q = (edge + 133.) / 2.;
        strip(b, Mat::BASE, point(t, q, -4.941), point(u, q, -4.941), 133. - edge, 8.44, 0x777556, 0.);
    }
    strip(b, DEPOT_GRASS, point(560., -4., -0.882 + shift(560.)), point(740., -4., -6.19), 136., 0.44, 0x949c75, 0.);
    strip(b, Mat::BASE, point(560., -4., -4.941 + shift(560.)), point(740., -4., -10.25), 136., 8.44, 0x777556, 0.);
    for q in [-25.6, 11.97] {
        for i in (-29..128).map(f64::from) {
            let t = i * 3.25;
            if q > 0. && (t < 4. || t > 368.) {
                continue;
            }
            block(b, Mat::STEEL, t, q, 0.29, 0.086, 1.99, 0.078, 0x477665, 0.);
            for h in [-0.34, 0.51, 1.24] {
                block(b, Mat::STEEL, t + 1.625, q, h, 0.046, 0.044, 3.26, 0x538273, 0.);
            }
        }
    }
    // White polytunnels of the farm behind the pines (NRUz2h4sTOs 00:24).
    // Their number, place and size are estimates.
    for [t, l] in [[196., 42.], [246., 38.], [292., 34.]] {
        for q in [-46., -54.5] {
            let at = |i: usize, d: f64| {
                let turn = PI * i as f64 / 8.;
                point(d, q + 3.2 * js::cos(turn), -0.66 + 2.7 * js::pow(js::sin(turn), 0.8))
            };
            for i in 0..8 {
                let color = if i == 0 || i == 7 { 0x9fa8a2 } else { 0xdde3e2 };
                b.quad(Mat::PAINT, at(i, t), at(i, t + l), at(i + 1, t + l), at(i + 1, t), color, 1.);
                for (d, p, r) in [(t, i, i + 1), (t + l, i + 1, i)] {
                    let foot = point(d, q, -0.66);
                    b.quad(Mat::PAINT, at(p, d), at(r, d), foot, foot, 0xc6cecb, 1.);
                }
            }
        }
    }
    // Alternating tree rows and paved service roads, visible in F3eXA1j1wWw.
    if b.kit.has(FOLIAGE) {
        // Pines along the farm road, on the side away from the depot (NRUz2h4sTOs
        // 00:00 to 00:54): tall and close by the station, then lower and wider
        // apart right beside the track, with the fields open behind them.
        for [q, a, z, gap, tall] in [[-35., -18., 130., 2.9, 5.4], [-23.6, 20., 118., 2.9, 5.4], [-10.6, 112., 540., 4.2, 3.9]] {
            let mut t = a;
            while t < z {
                let (shift, height) = (rng.next() * 1.3, tall + rng.next() * tall * 0.75);
                // The lowest crown reaches half the tree's height to either side. Beside
                // the track that leaves some 4 m to the middle of the rails.
                let q = if q > -19. { js::min(q + shift, -3.86 - 4.2 - height * 0.55) - wider(t) } else { q + shift };
                let p = point(t, q, -0.66);
                pine(b, p.x, p.y, p.z, height, &rng);
                t += gap + rng.next() * 2.3;
            }
        }
        // Clipped shrubs in front of the maintenance hall.
        let mut t = 8.;
        while t < 138. {
            let p = point(t, 34.6 + rng.next() * 1.6, -0.5);
            tree(b, p.x, p.y, p.z, 1.3 + rng.next() * 0.7, &rng, 2.3 + rng.next() * 0.7, false);
            t += 3.4 + rng.next() * 2.6;
        }
        for [q, a, z] in [[20., 6., 300.], [37., 4., 142.], [20., 330., 387.], [22., 456., 557.], [39., 508., 554.]] {
            let mut t = a;
            while t < z {
                let p = point(t, q + rng.next() * 1.5, -0.66);
                tree(b, p.x, p.y, p.z, 4.28 + rng.next() * 3.76, &rng, 3.51 + rng.next() * 2.78, false);
                t += 6. + rng.next() * 4.;
            }
        }
    }
    for t in js::upto(4., 356., 42.) {
        block(b, Mat::STEEL, t, 17.64, 2.86, 0.103, 7.14, 0.103, 0x868a86, 0.);
        block(b, Mat::BASE, t, 17.06, 6.31, 1.24, 0.115, 0.141, ZINC, 0.);
        block(b, Mat::LAMP, t, 16.66, 6.23, 0.49, 0.054, 0.128, 0xddcfad, 0.);
    }
}

pub fn gaehwa(b: &Batch, st: &Platform, gap: f64, f: f64, labels: &Signs, bench: Bench) {
    yard_materials(b);
    landscape(b, st);
    let lead = gimpo_lead(b.course.dir);
    tracks(b, &fan(), b.frame(st.d + b.course.dir * lead.end).y - level(HEADSHUNT[0][0]));
    scissors(b, st);
    // Finish the platform slab ends and fill the seam between each shoulder
    // and the depot gravel. All offsets here are relative to the running rails.
    let dir = b.course.dir;
    let a = st.d + js::min(-96. * dir, 396. * dir);
    let z = st.d + js::max(-96. * dir, 396. * dir);
    let ballast_key = ballast(&b.kit);
    let rng = random(120.);
    for s in [-1., 1.] {
        let rail = |d: f64| if s < 0. { 0. } else { gap_at(&b.course, d) };
        b.sweep_with(
            ballast_key,
            a,
            z,
            &[P(s * 1.66, -0.292), P(s * 2.1, -0.323), P(s * 2.97, -0.367), P(s * 3.47, -0.51)],
            0xb5a695,
            1.7,
            2.,
            Sweep { shift: Some(&rail), ..Default::default() },
        );
        {
            let mut t = 8.;
            while t < 390. {
                let d = st.d + dir * t;
                let skip = s == -dir && t > 328. && t < 382.;
                if !skip && rng.next() > 0.48 {
                    grass_clump(b, d, rail(d) + s * (2.8 + rng.next() * 0.37), -0.374, 0.09 + rng.next() * 0.25, &rng);
                }
                t += 0.54 + rng.next() * 0.78;
            }
        }
    }
    depot(b);
    stabled(b, SIDINGS[0]);
    stabled(b, SIDINGS[5]);
    shelter(b, st, gap / 2., f, labels, bench);
    super::stations::k9_survey::gaehwa(b, st.d, gap / 2., js::abs(gap) / 2. - st.edge, f);
    concourse(b, st, gap / 2., f, labels);
    lobby(b, st, gap / 2.);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::stations::gyeongin::roof_ends;
    use crate::scene::turnout::platform_end;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// Rain and snow fall on the platform from the end of the clear roof on.
    #[test]
    fn rain_starts_where_the_shelter_ends() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1_f64, -1_f64] {
            let start = if dir > 0. { 0 } else { data.route("K9").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K9", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let st = c.stations.iter().find(|st| &*st.stop.code == "901").unwrap();
            let kit = Surfaces::open();
            let signs = Signs::stand_in(&kit, true);
            let b = Batch::new(&c, &kit, "");
            yard_materials(&b);
            shelter(&b, st, gap_at(&c, st.d) / 2., 1.1, &signs, &|_, _, _| {});
            let ends = roof_ends(&c, st);
            // Towards Gimpo Airport, and the buffers.
            let [open, hall] = if dir > 0. { [ends[1], ends[0]] } else { ends };
            assert_eq!(hall, platform_end(&c, st, -dir));
            let at = c.frame(open);
            let model = b.finish();
            // How far the sheets of the roof that is drawn reach past that end.
            let mut last = f64::NEG_INFINITY;
            for draw in model.draws.iter().filter(|d| d.material == CANOPY) {
                let Shape::Standard(shape) = &draw.shape else { continue };
                for v in &shape.vertices {
                    let [x, _, z] = v.position.map(f64::from);
                    last = js::max(last, ((x - at.x) * at.dx + (z - at.z) * at.dz) * dir);
                }
            }
            assert!(js::abs(last) < 0.1, "{dir:+}: the roof ends {last:.2} m from {open:.1}");
        }
    }
}
