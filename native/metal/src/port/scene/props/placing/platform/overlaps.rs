//! What the small things of the platforms run into, measured on the finished
//! models. The parts of every detail are held against the upright boxes the
//! station was drawn from, the feet of the masts among them, and against the
//! parts of the other details. Round columns and bent sheets are not in the
//! list of boxes. It only prints what it finds, since a bracket that ends
//! inside its column is meant to:
//! `cargo test --release overlaps -- --ignored --nocapture`
//! The round posts of the surface platforms have a test that runs.
use super::PLACED;
use super::clear::{Drawn, drawn};
use super::under::APART;
use crate::course::Course;
use crate::geom::{Matrix4, Vector3, v3};
use crate::js;
use crate::material::{Surfaces, WEB_LOOK};
use crate::model::{Model, Range, Shape};
use crate::scene::geometry::{BoxCall, UNITS};
use crate::scene::station::Station;
use crate::seoul::network::{Database, departure, seoul_network};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Less than this is not worth a word.
const LEAST: f64 = 0.05;

/// Lowest and highest corner: metres along the line, across it and above the rail.
type Block = [[f64; 3]; 2];
/// A part of a detail, and which of the details it belongs to.
struct Part {
    on: usize,
    at: Block,
}

/// How deep two blocks are in each other, by the shallowest way out.
fn depth(a: &Block, b: &Block) -> f64 {
    (0..3).map(|k| js::min(a[1][k], b[1][k]) - js::max(a[0][k], b[0][k])).fold(f64::INFINITY, js::min)
}
fn around(points: impl Iterator<Item = [f64; 3]>) -> Block {
    points.fold([[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]], |[low, high], p| {
        [std::array::from_fn(|k| js::min(low[k], p[k])), std::array::from_fn(|k| js::max(high[k], p[k]))]
    })
}
fn local(c: &Course, near: f64, p: Vector3) -> [f64; 3] {
    let mut d = near;
    for _ in 0..3 {
        let f = c.frame(d);
        d += (p.x - f.x) * f.dx + (p.z - f.z) * f.dz;
    }
    let f = c.frame(d);
    [d, ((p.z - f.z) * f.dx - (p.x - f.x) * f.dz) * c.layout_sign(d), p.y - f.y]
}
/// The parts of the details as they are seen nearby, and the middles of the details.
fn parts(c: &Course, near: f64, model: &Model) -> (Vec<Part>, Vec<Vector3>) {
    let (mut out, mut middles) = (vec![], Vec::<Vector3>::new());
    let mut sizes: HashMap<usize, Block> = HashMap::new();
    for draw in &model.draws {
        let Some(range) = draw.range.as_ref().filter(|r| r.near == 0. && r.far <= 30.) else { continue };
        let Shape::Standard(shape) = &draw.shape else { continue };
        let middle = range.center;
        let on = middles.iter().position(|q| js::hypot(&[q.x - middle.x, q.y - middle.y, q.z - middle.z]) < 0.001);
        let on = on.unwrap_or_else(|| {
            middles.push(middle);
            middles.len() - 1
        });
        let size = *sizes.entry(Arc::as_ptr(shape) as usize).or_insert_with(|| {
            around(shape.vertices.iter().map(|v| {
                let p = v.p();
                [p.x, p.y, p.z]
            }))
        });
        for i in &draw.instances {
            let m: Matrix4 = i.matrix();
            let corners = (0..8).map(|n| {
                let [x, y, z]: [f64; 3] = std::array::from_fn(|k| size[n >> k & 1][k]);
                local(c, near, *v3(x, y, z).apply_matrix4(m))
            });
            out.push(Part { on, at: around(corners) });
        }
    }
    (out, middles)
}
/// The foot of a mast of `catenary.rs`, or what the box measures.
fn called(b: &BoxCall) -> String {
    let sized = |w: f64, l: f64| js::abs(b.w - w) < 0.001 && js::abs(b.l - l) < 0.001;
    if sized(0.596, 0.635) || sized(0.72, 0.8) || sized(0.62, 0.66) || sized(0.62, 0.6) {
        return "a mast".into();
    }
    format!("{:.2}×{:.2}×{:.2}", b.w, b.h, b.l)
}

fn look(lines: &[&str]) {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let (mut stations, mut seen) = (0, 0);
    // Station, thing and what it meets: how often, how deep and where.
    let mut found: BTreeMap<String, (usize, f64, [f64; 3])> = BTreeMap::new();
    for line in lines {
        let (plan, tracks) = departure(&db, line, 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, 1., &tracks));
        for st in &c.stations {
            PLACED.with_borrow_mut(Vec::clear);
            drop(drawn());
            let station = Station::new(&c, &kit, st, &net);
            let Some(Drawn { c, st, boxes, things, .. }) = drawn() else { continue };
            let (mut parts, middles) = parts(&c, st.d, &station.model);
            stations += 1;
            seen += parts.len();
            let names: Vec<String> = middles
                .iter()
                .map(|p| {
                    let [d, x, y] = local(&c, st.d, *p);
                    let far = |t: &&(&str, f64, f64)| js::hypot(&[t.1 - d, t.2 - x]);
                    let near = things.iter().min_by(|a, b| far(a).total_cmp(&far(b))).filter(|t| far(t) < 1.2);
                    near.map_or_else(|| format!("detail at height {y:.1}"), |t| t.0.to_string())
                })
                .collect();
            let mut meet = |what: String, deep: f64, at: &Block| {
                let place = [(at[0][0] + at[1][0]) / 2. - st.d, (at[0][1] + at[1][1]) / 2., (at[0][2] + at[1][2]) / 2.];
                let row = found.entry(format!("{line} {} {}: {what}", st.stop.code, st.stop.name)).or_insert((0, 0., place));
                row.0 += 1;
                if deep > row.1 {
                    (row.1, row.2) = (deep, place);
                }
            };
            let upright = boxes.iter().filter(|b| b.rx == 0. && b.ry == 0. && b.rz == 0.);
            let solid: Vec<(Block, &BoxCall)> = upright
                .map(|b| {
                    let half = [b.l, b.w, b.h].map(|v| js::abs(v) / 2.);
                    let at = [b.d, b.x, b.y];
                    ([std::array::from_fn(|k| at[k] - half[k]), std::array::from_fn(|k| at[k] + half[k])], b)
                })
                .collect();
            for p in &parts {
                for (at, b) in &solid {
                    let deep = depth(&p.at, at);
                    if deep > LEAST {
                        meet(format!("{} in {}", names[p.on], called(b)), deep, &p.at);
                    }
                }
            }
            parts.sort_by(|a, b| a.at[0][0].total_cmp(&b.at[0][0]));
            for (i, p) in parts.iter().enumerate() {
                for q in parts[i + 1..].iter().take_while(|q| q.at[0][0] < p.at[1][0] - LEAST) {
                    let deep = if p.on == q.on { 0. } else { depth(&p.at, &q.at) };
                    if deep > LEAST {
                        let mut both = [names[p.on].as_str(), names[q.on].as_str()];
                        both.sort_unstable();
                        meet(format!("{} in {}", both[0], both[1]), deep, &p.at);
                    }
                }
            }
        }
    }
    for (what, (count, deep, [d, x, y])) in &found {
        println!("{what}, {count} times, {deep:.2} m at {d:+.1}, {x:.2}, {y:.2}");
    }
    println!("{stations} stations, {seen} parts, {} kinds of overlap", found.len());
    assert!(stations > 0 && seen > 0);
}

#[test]
fn blocks_are_as_deep_as_their_shallowest_way_out() {
    let one = [[0., 0., 0.], [1., 1., 1.]];
    assert!((depth(&one, &[[0.9, -1., 0.5], [2., 2., 2.]]) - 0.1).abs() < 1e-9);
    assert!(depth(&one, &[[1., 0., 0.], [2., 1., 1.]]) <= 0.);
}
/// The things drawn within reach of the eye are found in a real station.
#[test]
fn the_details_of_a_station_are_seen() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let (plan, tracks) = departure(&db, "Kc", 0, 1., None, None);
    let c = Arc::new(Course::new(&plan.line, 1., &tracks));
    let st = c.stations.iter().find(|st| st.stop.code == "K114").unwrap();
    drop(drawn());
    let station = Station::new(&c, &Surfaces::open(), st, &net);
    let Drawn { c, st, .. } = drawn().unwrap();
    let (parts, middles) = parts(&c, st.d, &station.model);
    assert!(!parts.is_empty() && !middles.is_empty());
    let reach = c.half_train + 200.;
    assert!(parts.iter().all(|p| js::abs(p.at[0][0] - st.d) < reach && p.at[1][2] - p.at[0][2] < 20.));
}
/// The tests of the tables hold the things of the surface platforms against
/// upright boxes. Round posts are not among those, so they are taken from the
/// model without the things: `APART` leaves out those of `under.rs`, and the
/// others are details, which are seen from 25 m at most or have a plainer form
/// from there on.
#[test]
fn things_of_open_platforms_stand_in_no_round_post() {
    const SITES: &[(&str, &[&str])] = &[
        ("K2", &["209", "210", "212", "214", "215", "231", "232", "233", "237"]),
        ("K2S", &["211-2"]),
        ("K3", &["335"]),
        ("K4", &["409", "410", "411", "412", "431"]),
        ("K6", &["648"]),
        ("K7", &["709", "710", "728"]),
        ("K8", &["821"]),
        ("K9", &["901"]),
        ("Kj", &["U112", "U114", "U115", "U117", "U119", "U120", "U121", "U122", "U123"]),
        ("Kk", &["Y110", "Y112", "Y113", "Y116", "Y117", "Y119", "Y120", "Y124"]),
        ("Kb", &["I201", "I226"]),
        ("Kp", &["101", "102", "105", "106"]),
        ("Ke", &["A08"]),
        ("Ki", &["S12"]),
    ];
    if WEB_LOOK {
        return;
    }
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let (mut wrong, mut posts, mut looked) = (vec![], 0_usize, 0_usize);
    for (line, codes) in SITES {
        for dir in [1_f64, -1_f64] {
            let start = if dir > 0_f64 { 0_usize } else { db.route(line).stops.len() - 1_usize };
            let (plan, tracks) = departure(&db, line, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for code in *codes {
                let st = c.stations.iter().find(|s| *s.stop.code == **code && !s.absent).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(drawn());
                APART.set(true);
                let station = Station::new(&c, &kit, st, &net);
                APART.set(false);
                let Drawn { c, st, things, .. } = drawn().unwrap();
                let floor = c.line.train.floor - 0.026_f64;
                let mut round: Vec<[f64; 3]> = vec![];
                let detail = |r: &Range| r.far == 25_f64 || r.near == 25_f64;
                for draw in station.model.draws.iter().filter(|draw| !draw.range.as_ref().is_some_and(detail)) {
                    let Shape::Standard(shape) = &draw.shape else { continue };
                    if ![&UNITS.tube, &UNITS.pillar, &UNITS.octagon].into_iter().any(|unit| Arc::ptr_eq(unit, shape)) {
                        continue;
                    }
                    for i in &draw.instances {
                        let [side, up, _, at] = i.columns.map(|v| v.map(f64::from));
                        let high = js::hypot(&up);
                        let [d, x, y] = local(&c, st.d, v3(at[0], at[1], at[2]));
                        // Upright, and between the feet and the head of somebody.
                        if up[1] > high * 0.999_f64 && y - high / 2_f64 < floor + 1.5_f64 && y + high / 2_f64 > floor + 0.1_f64 {
                            round.push([d, x, js::hypot(&side) / 2_f64]);
                        }
                    }
                }
                posts += round.len();
                for &(name, d, x) in things.iter().filter(|t| t.0.starts_with("open ") || t.0.starts_with("under ")) {
                    // Half the length and half the width.
                    let [long, wide] = match name {
                        // These hang on a post.
                        "open plate" | "under plate" | "open call" => continue,
                        "open machines" => [0.55_f64, 0.39_f64],
                        "open machine" => [0.39_f64, 0.55_f64],
                        "open bench" => [1_f64, 0.23_f64],
                        "open pair" => [0.4_f64, 0.19_f64],
                        "open bin" => [0.25_f64, 0.25_f64],
                        "open basket" => [0.19_f64, 0.19_f64],
                        "open hydrant" => [0.38_f64, 0.2_f64],
                        "open phone" => [0.15_f64, 0.1_f64],
                        "open bottle" => [0.13_f64, 0.13_f64],
                        // The core of a pillar, a bottle or a basket of `under.rs`.
                        _ => [0.1_f64, 0.1_f64],
                    };
                    looked += 1_usize;
                    for [p, q, r] in &round {
                        let off = js::hypot(&[js::max(js::abs(d - p) - long, 0_f64), js::max(js::abs(x - q) - wide, 0_f64)]);
                        if off < r - 0.02_f64 {
                            wrong.push(format!(
                                "{line} {dir:+} {code}: {name} at {:+.2}, {x:.2} is in a post of {r:.2} at {:+.2}, {q:.2}",
                                d - st.d,
                                p - st.d
                            ));
                        }
                    }
                }
            }
        }
    }
    println!("{posts} posts, {looked} things");
    assert!(posts > 100_usize && looked > 100_usize, "{posts} posts, {looked} things");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
#[test]
#[ignore = "prints a list"]
fn overlaps_of_line_1() {
    look(&["K1", "K1S"]);
}
#[test]
#[ignore = "prints a list"]
fn overlaps_of_the_gyeongui_and_gyeongchun_lines() {
    look(&["Kc", "Kf"]);
}
#[test]
#[ignore = "prints a list"]
fn overlaps_of_the_other_lines() {
    look(&["Kd", "K3", "K4", "Kh"]);
}
