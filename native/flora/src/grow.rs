//! telperion으로 나무 한 그루를 기른다. 수종마다의 값은 `species/<이름>.values`에 있다.
use crate::raster::V3;
use serde_json::{Map, Value, json};
use telperion_core::{foliage, mesh, params, presets::Preset};

/// `species/` 아래 파일 하나. `/`로 시작하는 줄은 telperion의 값이고 나머지는 이 도구의 값이다.
pub struct Species {
    pub name: String,
    pub base: String,
    pub rows: Vec<(String, f64)>,
    pub own: Vec<(String, String)>,
}
impl Species {
    pub fn read(name: &str) -> Self {
        let path = format!("{}/species/{name}.values", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut out = Self { name: name.into(), base: "ordinary".into(), rows: vec![], own: vec![] };
        for (i, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }
            let (key, value) = line.split_once('=').unwrap_or_else(|| panic!("{path}:{}: = 이 없음", i + 1));
            out.set(key.trim(), value.trim());
        }
        out
    }
    pub fn set(&mut self, key: &str, value: &str) {
        if key == "base" {
            self.base = value.into();
        } else if key.starts_with('/') {
            self.rows.push((key.into(), value.parse().unwrap_or_else(|_| panic!("{key} = {value}"))));
        } else {
            self.own.retain(|(k, _)| k != key);
            self.own.push((key.into(), value.into()));
        }
    }
    pub fn text(&self, key: &str) -> Option<&str> {
        self.own.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
    pub fn number(&self, key: &str, or: f64) -> f64 {
        self.text(key).map_or(or, |v| v.parse().unwrap_or_else(|_| panic!("{key} = {v}")))
    }
    pub fn family(&self, seed: u32) -> telperion_core::Family {
        let base = Preset::from_id(&self.base).unwrap_or_else(|| panic!("{}: 모르는 바탕 {}", self.name, self.base)).parameters();
        let mut over = Value::Object(Map::new());
        for (path, value) in &self.rows {
            let mut at = &mut over;
            for key in path[1..].split('/') {
                at = at.as_object_mut().unwrap().entry(key).or_insert_with(|| json!({}));
            }
            // 개수와 스위치는 정수로 적혀야 읽힌다.
            *at = json!(value);
        }
        let mut family = match params::overlay(&base, &over) {
            Ok(f) => f,
            Err(_) => {
                whole(&mut over);
                params::overlay(&base, &over).unwrap_or_else(|e| panic!("{}: {e}", self.name))
            }
        };
        family.skeleton.seed = seed;
        family
    }
}
fn whole(v: &mut Value) {
    match v {
        Value::Object(map) => map.values_mut().for_each(whole),
        Value::Number(n) => {
            if let Some(f) = n.as_f64().filter(|f| f.fract() == 0.) {
                *v = json!(f as i64);
            }
        }
        _ => {}
    }
}

/// 가지 한 줄기. 밑에서 끝으로 간다.
#[derive(Clone)]
pub struct Limb {
    pub points: Vec<(V3, f32)>,
    /// 뿌리에서 잰 길이. 껍질 무늬가 이어지게 한다.
    pub along: f32,
    pub parent: Option<usize>,
    pub root: bool,
}
#[derive(Clone, Copy)]
pub struct Leaf {
    pub matrix: [f32; 16],
    pub sky: f32,
}
impl Leaf {
    pub fn point(&self, p: V3) -> V3 {
        let m = &self.matrix;
        [0, 1, 2].map(|r| m[r] * p[0] + m[r + 4] * p[1] + m[r + 8] * p[2] + m[r + 12])
    }
    pub fn turn(&self, p: V3) -> V3 {
        let m = &self.matrix;
        crate::raster::unit([0, 1, 2].map(|r| m[r] * p[0] + m[r + 4] * p[1] + m[r + 8] * p[2]))
    }
    pub fn at(&self) -> V3 {
        [self.matrix[12], self.matrix[13], self.matrix[14]]
    }
}
/// 잎이나 꽃 한 장의 모양.
#[derive(Clone, Default)]
pub struct Blade {
    pub points: Vec<V3>,
    pub normals: Vec<V3>,
    /// 밑동에서 끝까지, 왼쪽에서 오른쪽까지의 몫.
    pub coords: Vec<[f32; 2]>,
    pub faces: Vec<[u32; 3]>,
}
pub struct Tree {
    pub limbs: Vec<Limb>,
    pub leaves: Vec<Leaf>,
    pub blade: Blade,
    pub wood: Option<telperion_core::surface::FlatWood>,
    pub material: telperion_core::material::MaterialParams,
    pub height: f32,
}

fn three(v: telperion_core::math::Vec3) -> V3 {
    [v.x as f32, v.y as f32, v.z as f32]
}
pub fn grow(species: &Species, seed: u32) -> Tree {
    let family = species.family(seed);
    let material = family.material.clone();
    let built = mesh::build(&family).unwrap_or_else(|e| panic!("{}: {e}", species.name));
    let curve = &built.curve;
    let limbs: Vec<Limb> = curve
        .runs
        .iter()
        .map(|r| {
            let points = &curve.points[r.first as usize..(r.first + r.count) as usize];
            Limb {
                points: points.iter().map(|p| (three(p.centre), p.radius as f32)).collect(),
                along: points.first().map_or(0., |p| p.along as f32),
                parent: (r.parent != u32::MAX).then_some(r.parent as usize),
                root: r.root,
            }
        })
        .collect();
    // 뼈대만 빌려 온 수종은 실제 크기에 맞춰 늘린다. 잎가지는 늘어나지 않는다.
    let grown = species.number("grown", 1.) as f32;
    let limbs: Vec<Limb> = limbs.into_iter().map(|l| Limb { points: l.points.into_iter().map(|(p, r)| (p.map(|v| v * grown), r * grown)).collect(), ..l }).collect();
    let height = limbs.iter().flat_map(|l| &l.points).map(|p| p.0[1]).fold(0., f32::max);
    let set = &built.foliage;
    let leaves = (0..set.instances.len()).map(|i| Leaf { matrix: set.instances.matrix(i), sky: set.instances.sky_visibility_at(i) }).collect();
    Tree { limbs, leaves, blade: blade(&set.element), wood: built.wood.as_ref().map(|w| w.flattened()), material, height }
}
fn blade(e: &foliage::Element) -> Blade {
    let points: Vec<V3> = e.positions.iter().map(|p| three(*p)).collect();
    // 바늘잎은 한 묶음이 삼천 삼각형까지 간다. 그림에는 덜 잘게 나눈 단계로 넉넉하다.
    let fit = e.levels.iter().rev().find(|l| l.indices.len() / 3 <= 160).map(|l| &e.level_indices[l.indices.start as usize..l.indices.end as usize]);
    let faces: Vec<[u32; 3]> = fit.unwrap_or(&e.indices).chunks_exact(3).map(|f| [f[0], f[1], f[2]]).collect();
    let mut normals = vec![[0.; 3]; points.len()];
    for f in &faces {
        let [a, b, c] = f.map(|i| points[i as usize]);
        let n = crate::raster::cross(crate::raster::sub(b, a), crate::raster::sub(c, a));
        for i in f {
            normals[*i as usize] = crate::raster::add(normals[*i as usize], n);
        }
    }
    let coords = if e.coords.len() == points.len() * 2 { e.coords.chunks_exact(2).map(|c| [c[0], c[1]]).collect() } else { vec![[0.; 2]; points.len()] };
    Blade { points, normals: normals.into_iter().map(crate::raster::unit).collect(), coords, faces }
}
