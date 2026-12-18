//! The mapped rivers and the far terrain against values recorded from the web
//! by `node scripts/port/cases/terrain.mjs <file>`, given in `PORT_TERRAIN`.
use seoul_port::course::{Course, Track, TrackStop, Tracks};
use seoul_port::geom::Vertex;
use seoul_port::lines::Line;
use seoul_port::scene::far_land::{decode_hills, FarLand, Raster};
use seoul_port::scene::riverside::SeoulWater;
use seoul_port::seoul::city;
use seoul_port::seoul::cover::{tile_key, Cover};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

fn hash(b: impl IntoIterator<Item = u8>) -> String {
    let h = b
        .into_iter()
        .fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3));
    format!("{h:016x}")
}
/// A straight track: the terrain only asks which line it is.
fn course(code: &str) -> Course {
    let mut line = Line::default();
    line.code = code.into();
    line.max = 80.;
    let stop = |d: f64| TrackStop {
        d,
        ..Default::default()
    };
    line.stops = vec![Default::default(), Default::default()];
    let track = Track {
        path: vec![[0., 0., -600.], [0., -2000., 1600.]],
        stops: vec![stop(0.), stop(1000.)],
        zones: vec![[-600., 0., 80.]],
        profile: vec![[-600., 20., 10.], [1600., 20., 10.]],
        ..Default::default()
    };
    let track = Arc::new(track);
    let mut t = Tracks::default();
    t.insert(code.into(), [track.clone(), track]);
    Course::with_smoothing(&Arc::new(line), 1., &t, false)
}
#[test]
fn rivers_and_far_tiles_match_the_web() {
    let Some(file) = std::env::var_os("PORT_TERRAIN") else {
        println!("PORT_TERRAIN is not set, nothing compared");
        return;
    };
    let want: serde_json::Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public"));
    let (mut bad, mut count) = (0, 0);
    let mut check = |name: &dyn Fn() -> String, a: String, b: &serde_json::Value| {
        count += 1;
        if b.as_str() != Some(&a) {
            bad += 1;
            if bad < 12 {
                println!("DIFF {} {a} {b}", name());
            }
        }
    };
    let t = Instant::now();
    let water = SeoulWater::load().unwrap();
    println!("water {:?}", t.elapsed());
    let raw = Cover::decode(&city::unzip("data/seoul-cover.bin").unwrap()).unwrap();
    let t = Instant::now();
    let rc = water.river_cover(&raw);
    println!("river cover {:?}", t.elapsed());
    for k in raw.keys() {
        let n = format!("{},{}", k.0, k.1);
        check(
            &|| format!("cover {n}"),
            hash(rc.cover.tile(k).unwrap().iter().copied()),
            &want["cover"][&n],
        );
        check(
            &|| format!("shore {n}"),
            hash(rc.shore.tile(k).unwrap().iter().copied()),
            &want["shore"][&n],
        );
    }
    let raster: HashMap<String, Box<[f64]>> =
        serde_json::from_slice(&city::unzip("data/seoul-dem.bin").unwrap()).unwrap();
    let raster: Raster = raster.into_iter().map(|(k, v)| (tile_key(&k).unwrap(), v)).collect();
    let hills = decode_hills(&city::unzip("data/seoul-hills.bin").unwrap()).unwrap();
    let ground = |x: f64, z: f64| x * 0.013 - z * 0.007 + ((x * 7. + z * 3.) % 97.) * 0.21;
    for code in ["K1", "Ke"] {
        let course = course(code);
        let bits = |y: f64| format!("{:016x}", y.to_bits());
        for p in want["beds"][code].as_array().unwrap() {
            let g = |i: usize| p[i].as_f64().unwrap();
            check(
                &|| format!("bed {code} {} {}", g(0), g(1)),
                bits(water.river_bed(&course, g(0), g(1), g(2))),
                &p[3],
            );
            check(
                &|| format!("surface {} {}", g(0), g(1)),
                bits(water.river_surface(g(0), g(1))),
                &p[4],
            );
        }
        let far = FarLand {
            course: &course,
            ground: &ground,
            raster: &raster,
            cover: &rc.cover,
            hills: &hills,
            water: &water,
        };
        let o = want["tiles"][code].as_object().unwrap();
        let keys: Vec<_> = o.keys().map(|k| tile_key(k).unwrap()).collect();
        let t = Instant::now();
        // Built away from the thread that loaded the data.
        let tiles: Vec<_> = std::thread::scope(|s| {
            let parts: Vec<_> = keys
                .chunks(keys.len().div_ceil(4))
                .map(|c| s.spawn(|| c.iter().map(|k| far.tile(*k)).collect::<Vec<_>>()))
                .collect();
            parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
        });
        println!(
            "{code} {} tiles {} vertices {:?} on 4 threads",
            o.len(),
            tiles.iter().map(|g| g.vertices.len()).sum::<usize>(),
            t.elapsed()
        );
        for ((k, w), m) in o.iter().zip(&tiles) {
            let part =
                |f: &dyn Fn(&Vertex) -> [f32; 3]| hash(m.vertices.iter().flat_map(|v| f(v)).flat_map(f32::to_le_bytes));
            check(
                &|| format!("{code} {k} positions"),
                part(&|v| v.position),
                &w["positions"],
            );
            check(&|| format!("{code} {k} normals"), part(&|v| v.normal), &w["normals"]);
            check(&|| format!("{code} {k} colors"), part(&|v| v.color), &w["colors"]);
            check(
                &|| format!("{code} {k} indices"),
                hash(m.indices.iter().flat_map(|i| (*i as u16).to_le_bytes())),
                &w["indices"],
            );
        }
        for w in want["wanted"][code].as_array().unwrap() {
            let g = |i: usize| w[i].as_f64().unwrap();
            let list = far.wanted(g(0), g(1), |k| (k.0 + k.1) % 5 == 0);
            check(
                &|| format!("wanted {code}"),
                list.iter()
                    .map(|k| format!("{},{}", k.0, k.1))
                    .collect::<Vec<_>>()
                    .join(" "),
                &w[2],
            );
        }
    }
    println!("{count} values, {bad} differ");
    assert_eq!(bad, 0);
}
