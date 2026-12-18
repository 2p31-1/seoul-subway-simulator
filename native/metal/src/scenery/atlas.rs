//! Map data decoded from the public Seoul tiles.
use super::*;
use flate2::read::GzDecoder;
use serde::{
    Deserialize, Deserializer,
    de::{IgnoredAny, SeqAccess, Visitor},
};
use std::{fmt, io::Read};

pub(super) type Cell = (i32, i32);
pub(super) type Rows<const N: usize> = HashMap<String, Vec<Row<N>>>;

// Keep only the leading numeric fields. In particular, don't materialise
// 29 MB of street JSON, including names and turn metadata, as a DOM.
pub(super) struct Row<const N: usize>(pub(super) [f32; N]);
impl<'de, const N: usize> Deserialize<'de> for Row<N> {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct Prefix<const K: usize>;
        impl<'de, const K: usize> Visitor<'de> for Prefix<K> {
            type Value = Row<K>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "map feature row")
            }
            fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Self::Value, S::Error> {
                let mut v = [0.; K];
                for n in &mut v {
                    let Some(x) = seq.next_element::<f32>()? else {
                        return Ok(Row(v));
                    };
                    *n = x;
                }
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Row(v))
            }
        }
        de.deserialize_seq(Prefix::<N>)
    }
}

pub(super) fn bytes(name: &str) -> Vec<u8> {
    let load = || -> std::io::Result<Vec<u8>> {
        let data = std::fs::read(crate::data_path(name))?;
        let mut out = Vec::new();
        GzDecoder::new(&data[..]).read_to_end(&mut out)?;
        Ok(out)
    };
    load().unwrap_or_else(|e| {
        eprintln!("{name}: {e}");
        Vec::new()
    })
}
pub(super) fn read<T: serde::de::DeserializeOwned + Default>(name: &str) -> T {
    serde_json::from_slice(&bytes(name)).unwrap_or_else(|e| {
        eprintln!("{name}: {e}");
        T::default()
    })
}
pub(super) fn cell(k: &str) -> Option<Cell> {
    let (a, b) = k.split_once(',')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}
pub(super) fn index<T>(src: HashMap<String, T>) -> HashMap<Cell, T> {
    src.into_iter()
        .filter_map(|(k, v)| Some((cell(&k)?, v)))
        .collect()
}
pub(super) fn tile(x: f32, z: f32) -> Cell {
    ((x / 250.).floor() as i32, (z / 250.).floor() as i32)
}

// The 16 m land-cover map sees bridge decks as dry land. Use the vector
// shore instead, retaining inner rings (including Nodeulseom). Bins allow
// parity and local bank height queries without scanning the whole Han.
#[derive(Default)]
pub(super) struct River {
    pub(super) rows: HashMap<i32, Vec<[f32; 4]>>,
    pub(super) shore: HashMap<Cell, Vec<[f32; 4]>>,
}
impl River {
    pub(super) fn load() -> Self {
        type Rings = Vec<Vec<Vec<[f32; 2]>>>;
        let mut map: HashMap<String, HashMap<String, Rings>> = read("seoul-han-water.bin");
        let mut out = Self::default();
        if let Some(polys) = map.get_mut("han").and_then(|h| h.remove("banks")) {
            for ring in polys.into_iter().flatten() {
                for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                    let edge = [a[0], a[1], b[0], b[1]];
                    let x0 = a[0].min(b[0]);
                    let x1 = a[0].max(b[0]);
                    let z0 = a[1].min(b[1]);
                    let z1 = a[1].max(b[1]);
                    for j in (z0 / 32.).floor() as i32..=(z1 / 32.).floor() as i32 {
                        out.rows.entry(j).or_default().push(edge);
                    }
                    for i in ((x0 - 95.) / 96.).floor() as i32..=((x1 + 95.) / 96.).floor() as i32 {
                        for j in
                            ((z0 - 95.) / 96.).floor() as i32..=((z1 + 95.) / 96.).floor() as i32
                        {
                            out.shore.entry((i, j)).or_default().push(edge);
                        }
                    }
                }
            }
        }
        out
    }
    pub(super) fn wet(&self, x: f32, z: f32) -> bool {
        let Some(edges) = self.rows.get(&((z / 32.).floor() as i32)) else {
            return false;
        };
        let mut inside = false;
        for &[a, b, u, v] in edges {
            if (b > z) != (v > z) && x < a + (u - a) * (z - b) / (v - b) {
                inside = !inside
            }
        }
        inside
    }
    pub(super) fn distance(&self, x: f32, z: f32) -> f32 {
        let key = ((x / 96.).floor() as i32, (z / 96.).floor() as i32);
        let Some(edges) = self.shore.get(&key) else {
            return 96.;
        };
        let mut best = 96.0f32.powi(2);
        for &[a, b, u, v] in edges {
            let (dx, dz) = (u - a, v - b);
            let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz).max(0.01)).clamp(0., 1.);
            best = best.min((a + dx * t - x).powi(2) + (b + dz * t - z).powi(2))
        }
        best.sqrt()
    }
}

#[derive(Default)]
pub(super) struct Atlas {
    pub(super) river: River,
    pub(super) terrain: HashMap<Cell, Vec<i16>>,
    pub(super) hills: HashMap<Cell, Vec<u16>>,
    pub(super) cover: HashMap<Cell, Vec<u8>>,
    pub(super) buildings: HashMap<Cell, Vec<Row<8>>>,
    pub(super) distant: distant_city::Skyline,
    pub(super) roads: HashMap<Cell, Vec<Row<16>>>,
    pub(super) seongsu: k2_seongsu_streets::Streets,
    pub(super) yards: HashMap<Cell, Vec<Row<4>>>,
}
impl Atlas {
    pub(super) fn load() -> Self {
        let mut a = Self {
            river: River::load(),
            terrain: index(read("seoul-dem.bin")),
            ..Default::default()
        };
        // scripts/seoul/hills.py exports the 128 m apron around the DEM.
        for row in bytes("seoul-hills.bin").chunks_exact(4 + 33 * 33 * 2) {
            let key = (
                i16::from_le_bytes([row[0], row[1]]) as i32,
                i16::from_le_bytes([row[2], row[3]]) as i32,
            );
            let words = row[4..]
                .chunks_exact(2)
                .map(|v| u16::from_le_bytes([v[0], v[1]]))
                .collect();
            a.hills.insert(key, words);
        }
        // seoul-cover.bin starts with a byte count and a JSON array of
        // keys. Each following block is a 256 x 256 grid of 16 m cells.
        let raw = bytes("seoul-cover.bin");
        if let Some(head) = raw.get(..4) {
            let n = u32::from_le_bytes(head.try_into().unwrap()) as usize;
            if let Some(keys) = raw
                .get(4..4 + n)
                .and_then(|s| serde_json::from_slice::<Vec<String>>(s).ok())
            {
                for (name, data) in keys.iter().zip(raw[4 + n..].chunks_exact(65536)) {
                    if let Some(k) = cell(name) {
                        a.cover.insert(k, data.to_vec());
                    }
                }
            }
        }
        for file in ["seoul-buildings.bin", "seoul-infill.bin"] {
            for row in read::<Vec<Row<8>>>(file) {
                a.buildings
                    .entry(tile(row.0[0], row.0[1]))
                    .or_default()
                    .push(row);
            }
        }
        let streets: Result<(Rows<19>, Rows<8>), _> =
            serde_json::from_slice(&bytes("seoul-streets.bin"));
        match streets {
            Ok((roads, towers)) => {
                a.roads = a.seongsu.index(index(roads));
                a.distant = distant_city::index(&a, towers);
            }
            Err(e) => eprintln!("seoul-streets.bin: {e}"),
        }
        a.yards = index(read("seoul-yards.bin"));
        a
    }
    pub(super) fn cover(&self, x: f32, z: f32) -> u8 {
        let i = (x / 16.).floor() as i32;
        let j = (z / 16.).floor() as i32;
        self.cover
            .get(&(i >> 8, j >> 8))
            .map_or(0, |v| v[((j & 255) * 256 + (i & 255)) as usize])
    }
    pub(super) fn dem(&self, x: f32, z: f32) -> f32 {
        let x = x / 64.;
        let z = z / 64.;
        let (i, j) = (x.floor() as i32, z.floor() as i32);
        let (u, v) = (x - i as f32, z - j as f32);
        let Some(values) = self.terrain.get(&(i >> 6, j >> 6)) else {
            return 0.;
        };
        let a = ((j & 63) * 65 + (i & 63)) as usize;
        let h = |n: usize| values.get(n).copied().unwrap_or(0) as f32;
        (1. - v) * ((1. - u) * h(a) + u * h(a + 1)) + v * ((1. - u) * h(a + 65) + u * h(a + 66))
    }
}

pub(super) static MAP: OnceLock<Atlas> = OnceLock::new();
pub(crate) const HAN_LEVEL: f32 = 5.70;

// Probe the same channel (including islands) used to build the water mesh.
pub(crate) fn han_in_view(eye: Vec3, forward: Vec3, right: Vec3, up: Vec3) -> bool {
    let Some(atlas) = MAP.get() else {
        return false;
    };
    let height = eye.y - HAN_LEVEL;
    if height <= 0.05 {
        return false;
    }
    for y in [-0.5, -0.12, 0., -0.93, 0.55] {
        for x in [0., -0.78, 0.78] {
            let ray = forward + up * y + right * x;
            if ray.y < -height / 2300. {
                let p = eye - ray * (height / ray.y);
                if atlas.river.wet(p.x, p.z) {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_rows_keep_the_numeric_prefix_only() {
        let row: Row<4> =
            serde_json::from_str(r#"[0,2,-3.5,5,"한강대로",{"oneway":true}]"#).unwrap();
        assert_eq!(row.0, [0., 2., -3.5, 5.]);
        let short: Row<4> = serde_json::from_str("[5,8]").unwrap();
        assert_eq!(short.0, [5., 8., 0., 0.]);
        assert_eq!(tile(-1., -251.), (-1, -2));
    }

    #[test]
    fn han_mirror_requires_visible_water_above_the_surface() {
        MAP.get_or_init(Atlas::load);
        let eye = Vec3::new(-1730., 17., 5120.);
        let visible = |eye, direction| han_in_view(eye, direction, Vec3::X, Vec3::Z);
        assert!(visible(eye, -Vec3::Y));
        assert!(!visible(eye, Vec3::Y));
        assert!(!visible(eye.with_y(HAN_LEVEL), -Vec3::Y));
        assert!(!visible(Vec3::new(-1700., 17., 5340.), -Vec3::Y));
    }

    #[test]
    fn river_polygon_keeps_nodeulseom_dry() {
        let han = River::load();
        assert!(!han.wet(-1700., 5340.));
        assert!(han.wet(-1730., 5120.));
        assert!(han.wet(-1730., 5570.));
    }
}
