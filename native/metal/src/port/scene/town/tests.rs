//! Nothing added may stand on a track, platform, road, river or entrance.
use super::*;
use crate::course::Course;
use crate::scene::guil::anyang_x;
use crate::scene::building_clearance::inside_building;
use crate::scene::road_network::tests::network;
use crate::scene::seoul_land::{LandData, is_water, on_track};
use crate::scene::subway_entrances::entrances;
use crate::seoul::city::read;
use crate::seoul::network::{Database, departure, seoul_network};
use std::sync::LazyLock;

/// The shelters at exit 4 of Ichon and exit 1 of Seoksu, and a place between
/// the yards beside each.
#[test]
fn covers_have_the_height_they_are_drawn_with() {
    let town = Town::open();
    for (k, [x, z], rise) in [
        ((-3, 27), [-418.4, 4870.1], Some(0.1)),
        ((-3, 27), [-412.1, 4856.7], Some(0.05)),
        ((-3, 27), [-407.6, 4867.1], None),
        ((-38, 83), [-6643.1, 14622.4], Some(0.05)),
        ((-38, 83), [-6644.2, 14615.1], None),
    ] {
        assert_eq!(town.cover(k, x, z), rise, "{x} {z}");
    }
}

type Point = [f64; 2];
struct Home {
    row: SeoulBlock,
    /// Convex, or the rectangle around an outline.
    corners: Vec<Point>,
}
/// Every building of the files by squares of 64 m, under each square its box touches.
static HOMES: LazyLock<(Vec<Home>, HashMap<Key, Vec<usize>>)> = LazyLock::new(|| {
    let town = Town::open();
    let (mut homes, mut cells) = (vec![], HashMap::<Key, Vec<usize>>::new());
    for file in town.files() {
        let bytes = unzip(&format!("data/town/{}_{}.bin", file.0, file.1)).unwrap();
        for home in Block::parse(&bytes, file).unwrap().plots.into_iter().flat_map(|p| p.homes) {
            let row = home.row;
            let (c, s) = ((row.yaw * 0.001).cos(), (row.yaw * 0.001).sin());
            let corners: Vec<Point> = match &row.outline {
                Some(ring) => ring.chunks_exact(2).map(|p| [row.x + p[0], row.z + p[1]]).collect(),
                None => [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
                    .map(|[a, b]| [row.x + (c * a * row.w - s * b * row.l) / 2., row.z + (s * a * row.w + c * b * row.l) / 2.])
                    .to_vec(),
            };
            let [x, z] = [0, 1].map(|k| {
                let along = || corners.iter().map(|p| p[k]);
                [(along().fold(f64::MAX, f64::min) / 64.).floor() as i32, (along().fold(f64::MIN, f64::max) / 64.).floor() as i32]
            });
            for i in x[0]..=x[1] {
                for j in z[0]..=z[1] {
                    cells.entry((i, j)).or_default().push(homes.len());
                }
            }
            homes.push(Home { row, corners });
        }
    }
    (homes, cells)
});
fn under(x: f64, z: f64) -> Option<&'static Home> {
    let (homes, cells) = &*HOMES;
    let list = cells.get(&((x / 64.).floor() as i32, (z / 64.).floor() as i32))?;
    list.iter().map(|i| &homes[*i]).find(|h| inside_building(&h.row, x, z))
}
/// Points along every wall, no more than 1 m apart, and the middle.
fn points(home: &Home) -> impl Iterator<Item = Point> + '_ {
    let n = home.corners.len();
    let walls = (0..n).flat_map(move |i| {
        let (a, b) = (home.corners[i], home.corners[(i + 1) % n]);
        let steps = (a[0] - b[0]).hypot(a[1] - b[1]).ceil().max(1.) as usize;
        (0..steps).map(move |k| {
            let t = k as f64 / steps as f64;
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        })
    });
    walls.chain([[home.row.x, home.row.z]])
}

#[test]
fn files_are_whole() {
    let town = Town::open();
    let (mut homes, mut tiles) = (0, 0);
    for (i, j) in town.files() {
        for a in 0..SPAN {
            for b in 0..SPAN {
                let k = (i * SPAN + a, j * SPAN + b);
                let Some(tile) = town.plot(k) else { continue };
                tiles += 1;
                homes += tile.homes.len();
                for h in &tile.homes {
                    assert_eq!(((h.row.x / 176.).floor() as i32, (h.row.z / 176.).floor() as i32), k);
                    // The towers of 49 storeys at Gwangmyeong are 145 m on the map.
                    // An outline of 3.2 m may shrink to 74 % beside a road.
                    assert!(h.row.floors >= 1. && h.row.h < 146. && h.row.w.min(h.row.l) >= 2.3, "{h:?}");
                }
            }
        }
    }
    println!("{homes} buildings on {tiles} tiles");
    assert!(homes > 5000 && homes == HOMES.0.len());
}

#[test]
fn none_on_tracks_or_platforms() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let (mut on, mut open) = (vec![], [0_usize; 2]);
    for line in seoul_network(&db).iter() {
        for dir in [1., -1.] {
            let (plan, tracks) = departure(&db, &line.code, 0, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            for i in 0..(c.length / 2.) as usize {
                let d = i as f64 * 2.;
                if c.tunnel(d) {
                    continue;
                }
                open[0] += 1;
                // The loading gauge and the walkway beside it.
                for q in [-4., -2., 0., 2., 4.] {
                    let p = c.place(d, q, 0.);
                    on.extend(under(p.x, p.z).map(|h| (line.code.clone(), "track", d, h.row.x, h.row.z)));
                }
            }
            for st in c.stations.iter().filter(|s| !c.tunnel(s.d)) {
                open[1] += 1;
                let edge = st.side * st.edge;
                for i in -20..=20 {
                    for q in [0., 2., 4., 6.] {
                        let p = c.place(st.d + st.half * i as f64 / 20., (edge + st.side * q) * c.layout_sign(st.d), 0.);
                        on.extend(under(p.x, p.z).map(|h| (line.code.clone(), "platform", st.d, h.row.x, h.row.z)));
                    }
                }
            }
        }
    }
    assert!(!HOMES.0.is_empty() && open.iter().all(|n| *n > 0), "{open:?} places and stations in the open");
    assert!(on.is_empty(), "{} overlaps, {:?}", on.len(), &on[..on.len().min(12)]);
}

#[test]
fn none_on_yards_roads_rivers_or_entrances() {
    let land = LandData::load().unwrap();
    let mut on: HashMap<&str, Vec<Point>> = HashMap::new();
    for home in &HOMES.0 {
        let r = &home.row;
        let at = [r.x, r.z];
        if on_track(&land.yards, r.x, r.z, r.w, r.l, r.yaw * 0.001) {
            on.entry("yard").or_default().push(at);
        }
        if points(home).any(|[x, z]| is_water(&land.cover.cover, anyang_x, x, z)) {
            on.entry("water").or_default().push(at);
        }
    }
    let roads = network();
    let mut seen = [HOMES.0.len(), 0, 0];
    for id in roads.cells().flat_map(|k| roads.cell(k).collect::<Vec<_>>()) {
        let r = &roads[id];
        seen[1] += 1;
        let length = (r.u - r.x).hypot(r.v - r.z);
        let (dx, dz) = ((r.u - r.x) / length.max(0.001), (r.v - r.z) / length.max(0.001));
        for i in 0..=length as usize {
            for q in [-0.5, -0.25, 0., 0.25, 0.5] {
                let (t, q) = (i as f64, q * r.width);
                if let Some(h) = under(r.x + dx * t - dz * q, r.z + dz * t + dx * q) {
                    on.entry("road").or_default().push([h.row.x, h.row.z]);
                }
            }
        }
    }
    for e in entrances() {
        seen[2] += 1;
        on.entry("entrance").or_default().extend(under(e.x, e.z).map(|h| [h.row.x, h.row.z]));
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?} houses, roads and entrances");
    on.retain(|_, l| !l.is_empty());
    let few: Vec<_> = on.iter().map(|(k, l)| (k, l.len(), &l[..l.len().min(60)])).collect();
    assert!(few.is_empty(), "{few:?}");
}

/// Not a check: writes the lines the data tools in `scripts/seoul/town` read.
/// `TOWN_COURSES=courses.json cargo test -p seoul-port write_courses -- --ignored`
#[test]
#[ignore = "writes courses.json for scripts/seoul/town"]
fn write_courses() {
    let Ok(file) = std::env::var("TOWN_COURSES") else { return };
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let round = |v: f64| (v * 10.).round() / 10.;
    let (mut lines, mut stations) = (serde_json::Map::new(), serde_json::Map::new());
    for line in seoul_network(&db).iter() {
        for dir in [1., -1.] {
            let (plan, tracks) = departure(&db, &line.code, 0, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let points: Vec<_> = (0..=(c.length / 10.) as usize)
                .map(|i| {
                    let d = i as f64 * 10.;
                    let p = c.frame(d);
                    serde_json::json!([round(p.x), round(p.z), round(p.y), c.tunnel(d) as u8])
                })
                .collect();
            lines.insert(format!("{}/{dir}", line.code), points.into());
            if dir == 1. {
                let stops: Vec<_> = c
                    .stations
                    .iter()
                    .map(|s| {
                        let p = c.frame(s.d);
                        serde_json::json!([&*s.stop.name, &*s.stop.code, round(p.x), round(p.z), c.tunnel(s.d) as u8])
                    })
                    .collect();
                stations.insert(line.code.to_string(), stops.into());
            }
        }
    }
    println!("{} lines", stations.len());
    std::fs::write(file, serde_json::json!({"lines": lines, "stations": stations}).to_string()).unwrap();
}
