//! Map coordinates are projected metres (east, south), not scene coordinates.
use crate::route::Route;
use glam::Vec2;
use serde_json::Value;
use std::sync::OnceLock;

pub struct MapData {
    /// Same order as Route::catalog, including both directions.
    pub courses: Vec<MapCourse>,
    /// Minor roads, major roads, waterways and the Han, in web draw order.
    pub roads: Vec<Vec<Vec<Vec2>>>,
}

pub struct MapCourse {
    /// Generalised forward alignment, even when driving in reverse.
    pub path: Vec<Vec2>,
    /// Platform centres in travel order, including skipped and repeated stops.
    pub stations: Vec<Vec2>,
    /// One forward route per connecting passenger line at each served stop.
    pub transfers: Vec<Vec<usize>>,
    /// Forward routes in this family sharing at least one station.
    pub branches: Vec<usize>,
    overview: Vec<Vec2>,
    path_d: Vec<f32>,
    /// (driving distance, generalised distance) at each stop.
    chainage: Vec<(f32, f32)>,
}

impl MapData {
    /// The one map for the route catalog, built on first use and shared by
    /// the map page and the host catalog (station search, touch selector).
    pub fn shared(routes: &[Route]) -> &'static Self {
        static DATA: OnceLock<MapData> = OnceLock::new();
        DATA.get_or_init(|| Self::new(routes))
    }

    pub fn new(routes: &[Route]) -> Self {
        let maps: Vec<Value> =
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/map.json"))).unwrap();
        assert_eq!(routes.len(), maps.len());
        let courses = routes
            .iter()
            .zip(maps)
            .map(|(route, map)| MapCourse::new(routes, route, &map))
            .collect();
        let layers: Vec<Vec<Vec<[f32; 2]>>> =
            serde_json::from_str(include_str!("../../../public/data/seoul-map.json")).unwrap();
        let roads = layers
            .into_iter()
            .map(|layer| {
                layer
                    .into_iter()
                    .map(|line| line.into_iter().map(Vec2::from_array).collect())
                    .collect()
            })
            .collect();
        Self { courses, roads }
    }
}

impl MapCourse {
    fn new(routes: &[Route], route: &Route, map: &Value) -> Self {
        let point = |v: &Value| {
            let n = |i: usize| v[i].as_f64().unwrap() as f32;
            (Vec2::new(n(0), n(1)), n(2))
        };
        let (path, path_d): (Vec<_>, Vec<_>) =
            map["path"].as_array().unwrap().iter().map(point).unzip();
        let mut overview = vec![path[0]];
        simplify(&path, &mut overview);

        let stops = map["stops"].as_array().unwrap();
        assert_eq!(route.stops.len(), stops.len());
        let mut stations = Vec::with_capacity(stops.len());
        let mut chainage = Vec::with_capacity(stops.len());
        let mut transfers = Vec::with_capacity(stops.len());
        for (s, meta) in route.stops.iter().zip(stops) {
            let (centre, d) = point(&meta["map"]);
            stations.push(centre);
            chainage.push((s.d, d));
            // network.ts supplies passenger line IDs. Resolve the actual branch
            // at this station (e.g. KcS, not Kc, at Seoul Station).
            let mut links = Vec::new();
            if s.serve {
                for code in meta["transfers"].as_array().unwrap() {
                    let family = code.as_str().unwrap();
                    let index = routes.iter().position(|other| {
                        other.dir == 1
                            && other.code.starts_with(family)
                            && other
                                .stops
                                .iter()
                                .any(|t| t.serve && interchange(&t.name) == interchange(&s.name))
                    });
                    links.push(index.expect("transfer missing from route catalog"));
                }
            }
            transfers.push(links);
        }
        let branches = routes
            .iter()
            .enumerate()
            .filter(|(_, other)| {
                other.dir == 1
                    && other.code != route.code
                    && other.code.starts_with(&route.code[..2])
                    // K9X is a stopping pattern, not a branch.
                    && !route.code.starts_with("K9")
                    && other.stops.iter().any(|t| route.stops.iter().any(|s| s.name == t.name))
            })
            .map(|(i, _)| i)
            .collect();
        Self {
            path,
            stations,
            transfers,
            branches,
            overview,
            path_d,
            chainage,
        }
    }

    /// Douglas-Peucker overview of `path` (20 m), forward direction.
    pub fn overview(&self) -> &[Vec2] {
        &self.overview
    }

    /// Web map chainage of each stop in travel order (decreasing when the
    /// route runs against the map's forward direction).
    pub fn map_chainage(&self) -> impl Iterator<Item = f32> + '_ {
        self.chainage.iter().map(|&(_, d)| d)
    }

    pub fn path_at_zoom(&self, zoom: f32) -> &[Vec2] {
        if zoom <= 0.025 {
            &self.overview
        } else {
            &self.path
        }
    }

    /// Match Course.chainage followed by pointAt. The driving track has its
    /// own length per leg; map chainage decreases on the return journey.
    pub fn position(&self, d: f32) -> Vec2 {
        let i = self
            .chainage
            .partition_point(|&(at, _)| at < d)
            .clamp(1, self.chainage.len() - 1);
        let (a, u) = self.chainage[i - 1];
        let (b, v) = self.chainage[i];
        let distance = u + (v - u) * ((d - a) / (b - a)).clamp(0., 1.);
        let j = self
            .path_d
            .partition_point(|&at| at < distance)
            .clamp(1, self.path.len() - 1);
        let start = self.path_d[j - 1];
        self.path[j - 1].lerp(self.path[j], (distance - start) / (self.path_d[j] - start))
    }
}

fn interchange(name: &str) -> &str {
    match name {
        "총신대입구" => "이수",
        _ => name,
    }
}

// Douglas-Peucker: 20 m is at most half a pixel at overview zoom. Measure
// against the segment (including a zero-length chord for the K2 loop).
fn simplify(path: &[Vec2], out: &mut Vec<Vec2>) {
    let a = path[0];
    let b = path[path.len() - 1];
    let ab = b - a;
    let length2 = ab.length_squared().max(f32::EPSILON);
    let mut max = 20. * 20.;
    let mut split = None;
    for (i, &p) in path.iter().enumerate().take(path.len() - 1).skip(1) {
        let t = ((p - a).dot(ab) / length2).clamp(0., 1.);
        let error = p.distance_squared(a + ab * t);
        if error > max {
            max = error;
            split = Some(i);
        }
    }
    if let Some(i) = split {
        simplify(&path[..=i], out);
        simplify(&path[i..], out);
    } else {
        out.push(b);
    }
}

#[cfg(test)]
mod tests;
