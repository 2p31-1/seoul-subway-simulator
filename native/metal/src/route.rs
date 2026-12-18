use glam::Vec3;
use serde_json::Value;

#[derive(Clone, Copy)]
pub struct Frame {
    pub p: Vec3,
    pub f: Vec3,
    pub r: Vec3,
    pub up: Vec3,
    pub tunnel: bool,
    pub gap: f32,
    pub side: f32,
    pub wire: f32,
    pub limit: f32,
    pub grade: f32,
}

impl Frame {
    pub fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.p + x * self.r + y * self.up + z * self.f
    }
}

pub struct Stop {
    pub d: f32,
    pub name: String,
    /// English name from the same seoul.json label row ("" when absent).
    pub english: String,
    pub code: String,
    pub side: f32,
    pub length: f32,
    pub serve: bool,
    // Driver-relative left edge, right edge and fenced side (0 for islands).
    pub aprons: Vec<[f32; 3]>,
    // K1 Gyeongin twin islands: platform siding (m) and 1 when the inner
    // express face is fenced, 0 when it is screened.
    pub twin: Option<[f32; 2]>,
}

// Lateral pitch of the K1 Gyeongin middle express pair from each local
// road (web sidingAt), every 5 m from `start`. Zero means merged.
pub struct Gyeongin {
    pub start: f32,
    pub rows: Vec<f32>,
    // Gaebong crossovers: chainage where the links leave the express roads
    // and where they meet the local roads.
    pub cross: Option<[f32; 2]>,
}

impl Gyeongin {
    pub fn siding(&self, d: f32) -> f32 {
        let x = (d - self.start) / 5.;
        if x < 0. || x > (self.rows.len() - 1) as f32 {
            return 0.;
        }
        let i = (x as usize).min(self.rows.len().saturating_sub(2));
        let t = x - i as f32;
        let next = self.rows.get(i + 1).copied().unwrap_or(self.rows[i]);
        self.rows[i] + (next - self.rows[i]) * t
    }
}

pub struct Seongsu {
    pub start: f32,
    pub sign: f32,
    pub rows: Vec<[[f32; 4]; 4]>,
    pub links: Vec<(usize, Vec<[f32; 4]>)>,
    pub buffers: Option<usize>,
}

impl Seongsu {
    fn read(junction: &Value) -> Self {
        Self {
            start: junction["start"].as_f64().unwrap() as f32,
            sign: junction["sign"].as_f64().unwrap() as f32,
            rows: serde_json::from_value(junction["rows"].clone()).unwrap(),
            buffers: junction["buffers"].as_u64().map(|i| i as usize),
            links: junction["links"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|link| {
                    (
                        link["i"].as_u64().unwrap() as usize,
                        serde_json::from_value(link["path"].clone()).unwrap(),
                    )
                })
                .collect(),
        }
    }
}

pub struct NoiseRun {
    pub first: f32,
    pub last: f32,
    pub side: f32,
    pub style: String,
    pub edge: Vec<f32>,
}

// K4 Namtaeryeong-Seonbawi grade-separated crossing, from
// src/seoul/namtaeryeong-twist.ts. Chainage follows this route's direction.
#[derive(Clone, Copy, Debug)]
pub struct Twist {
    pub split: f32,
    pub nose: f32,
    pub cross: f32,
    pub tail: f32,
    pub merge: f32,
    pub dip: f32,
    pub upper: bool,
    pub point: [f32; 2],
    pub change_at: f32,
}

impl Twist {
    fn read(t: &Value) -> Self {
        let n = |k: &str| t[k].as_f64().unwrap() as f32;
        Self {
            split: n("split"),
            nose: n("nose"),
            cross: n("cross"),
            tail: n("tail"),
            merge: n("merge"),
            dip: n("dip"),
            upper: t["upper"].as_bool().unwrap(),
            point: [
                t["point"][0].as_f64().unwrap() as f32,
                t["point"][1].as_f64().unwrap() as f32,
            ],
            change_at: n("changeAt"),
        }
    }
}

pub struct Route {
    pub code: String,
    pub name: String,
    pub title: String,
    /// Operator as the web selector names it (seoulLabel().operator).
    pub operator: String,
    pub model: String,
    pub default_stop: usize,
    pub stops: Vec<Stop>,
    pub length: f32,
    pub dir: i32,
    pub color: u32,
    pub cars: usize,
    pub twin: bool,
    pub car_length: f32,
    pub gap: f32,
    pub side: f32,
    pub wire: f32,
    pub platform: f32,
    pub seongsu: Option<Seongsu>,
    pub east_yard: Option<Seongsu>,
    pub gyeongin: Option<Gyeongin>,
    pub noise: Vec<NoiseRun>,
    pub twist: Option<Twist>,
    pub accel: f64,
    pub brake: f64,
    samples: Vec<[f32; 12]>,
}

impl Route {
    pub fn nearest_departure(&self, d: f64) -> usize {
        self.stops
            .iter()
            .enumerate()
            .filter(|(i, s)| s.serve && i + 1 < self.stops.len())
            .min_by(|(_, a), (_, b)| (a.d as f64 - d).abs().total_cmp(&(b.d as f64 - d).abs()))
            .map_or(0, |(i, _)| i)
    }

    pub fn catalog() -> Vec<Self> {
        let meta: Vec<Value> =
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/routes.json"))).unwrap();
        let binary = include_bytes!(concat!(env!("OUT_DIR"), "/tracks.bin"));
        meta.into_iter()
            .map(|v| {
                let number = |k: &str| v[k].as_f64().unwrap();
                let text = |k: &str| v[k].as_str().unwrap_or("").to_owned();
                let offset = number("offset") as usize;
                let count = number("count") as usize;
                let samples: Vec<[f32; 12]> = binary[offset..offset + count * 48]
                    .chunks_exact(48)
                    .map(|bytes| {
                        std::array::from_fn(|k| {
                            f32::from_le_bytes(bytes[k * 4..k * 4 + 4].try_into().unwrap())
                        })
                    })
                    .collect();
                let stops: Vec<_> = v["stops"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| Stop {
                        name: s["name"].as_str().unwrap().into(),
                        english: s["en"].as_str().unwrap_or("").trim().into(),
                        code: s["code"].as_str().unwrap().into(),
                        d: s["d"].as_f64().unwrap() as f32,
                        side: s["side"].as_f64().unwrap() as f32,
                        length: s["length"].as_f64().unwrap() as f32,
                        serve: s["serve"].as_bool().unwrap(),
                        aprons: s
                            .get("aprons")
                            .map_or_else(Vec::new, |v| serde_json::from_value(v.clone()).unwrap()),
                        twin: s
                            .get("twin")
                            .map(|v| serde_json::from_value(v.clone()).unwrap()),
                    })
                    .collect();
                let cars = number("cars") as usize;
                let car_length = number("car_length") as f32;
                let home = text("home");
                let default_stop = stops
                    .iter()
                    .take(stops.len() - 1)
                    .position(|s| s.serve && s.name == home)
                    .unwrap_or(0);
                Self {
                    code: text("key"),
                    name: text("name"),
                    title: text("title"),
                    operator: text("operator"),
                    model: text("model"),
                    length: number("length") as f32,
                    dir: number("dir") as i32,
                    color: number("color") as u32,
                    twin: v["twin"].as_bool().unwrap(),
                    cars,
                    car_length,
                    default_stop,
                    gap: samples[60][7],
                    side: samples[60][10],
                    wire: samples[60][11],
                    platform: cars as f32 * car_length + 10.,
                    seongsu: v.get("seongsu").map(Seongsu::read),
                    east_yard: v.get("eastYard").map(Seongsu::read),
                    gyeongin: v.get("gyeongin").map(|g| Gyeongin {
                        start: g["start"].as_f64().unwrap() as f32,
                        rows: serde_json::from_value(g["rows"].clone()).unwrap(),
                        cross: g
                            .get("cross")
                            .map(|v| serde_json::from_value(v.clone()).unwrap()),
                    }),
                    noise: v["noise"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|row| {
                            let (first, last, side, style, edge) =
                                serde_json::from_value(row.clone()).unwrap();
                            NoiseRun {
                                first,
                                last,
                                side,
                                style,
                                edge,
                            }
                        })
                        .collect(),
                    twist: v.get("twist").map(Twist::read),
                    accel: number("accel"),
                    brake: number("brake"),
                    stops,
                    samples,
                }
            })
            .collect()
    }

    /// Every 4 m sample along the route, including the run-in and run-out.
    pub fn frames(&self) -> impl Iterator<Item = Frame> + '_ {
        (0..self.samples.len()).map(|i| self.sample(i as f32 * 4. - 240.))
    }

    pub fn sample(&self, d: f32) -> Frame {
        let x = ((d + 240.) * 0.25).clamp(0., (self.samples.len() - 1) as f32);
        let i = (x as usize).min(self.samples.len() - 2);
        let t = x - i as f32;
        let a = &self.samples[i];
        let b = &self.samples[i + 1];
        let scalar = |k: usize| a[k] + (b[k] - a[k]) * t;
        let near = if t < 0.5 { a } else { b };
        let grade = scalar(5).tan();
        let f = Vec3::new(scalar(3), grade, scalar(4)).normalize_or(Vec3::NEG_Z);
        let level = f.cross(Vec3::Y).normalize_or(Vec3::X);
        let (sin, cos) = scalar(6).sin_cos();
        let r = level * cos + level.cross(f) * sin;
        Frame {
            p: Vec3::new(scalar(0), scalar(1), scalar(2)),
            f,
            r,
            up: r.cross(f),
            grade,
            gap: scalar(7),
            limit: near[8],
            tunnel: near[9] > 0.5,
            side: near[10],
            wire: scalar(11),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuous_sampled_tracks() {
        let runs = Route::catalog();
        assert_eq!(runs.len(), 76);
        for pair in runs.chunks_exact(2) {
            assert_eq!(pair[0].code, pair[1].code);
            assert_eq!(pair[1].dir, -1);
            for r in pair {
                assert!(r.length > 100. && r.stops.len() > 1);
                assert!(r.stops.windows(2).all(|s| s[0].d < s[1].d));
                for s in &r.stops {
                    let f = r.sample(s.d);
                    assert!(f.p.is_finite() && f.f.is_normalized() && f.up.is_normalized());
                    assert!(f.r.dot(f.f).abs() < 1e-5);
                    assert!(f.gap.is_finite());
                }
            }
        }
    }
}
