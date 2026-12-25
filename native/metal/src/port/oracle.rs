//! Comparison with the web modules, for tests only.
//!
//! A case file `scripts/port/cases/<name>.mjs` runs the web code with the
//! arithmetic of Chrome and returns `{input, output}` for each case. What it
//! gave is recorded in `tests/web`, with long arrays in brief. The test
//! computes the same from `input`, and every number has to match to the last
//! bit:
//!
//! ```ignore
//! #[test]
//! fn same_as_web() {
//!     crate::oracle::check("scene/turnout", |case, input| match case {
//!         "reach" => reach(input["d"].num()).into(),
//!         _ => panic!("{case}"),
//!     });
//! }
//! ```
use crate::geom::*;
use crate::course::{Course, HanCrossing, Track, TrackStop};
use crate::lines::{Line, Stop};
use crate::material::{Blending, Lighting, Material, Side};
use crate::model::{CoachVertex, Draw, Model, Shape};
use crate::scene::geometry::Random;
use crate::seoul::track_spacing::RunningSection;
use crate::texture::{Filter, Image, Texture, Wrap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Text(String),
    F32(Vec<f32>),
    F64(Vec<f64>),
    Int(Vec<i64>),
    List(Vec<Value>),
    Object(Vec<(String, Value)>),
    /// Stands for a long array in a recorded result.
    Brief(Brief),
}
/// What is kept of a long array: enough to notice a single bit, and to see
/// roughly what changed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brief {
    /// 0 for `f32`, 1 for `f64`, 2 for integers, 3 for a list of numbers.
    kind: u8,
    count: usize,
    least: f64,
    most: f64,
    hash: u64,
}
impl Brief {
    /// Shorter arrays are kept as they are.
    const LEAST: usize = 24;
    fn new(kind: u8, values: impl ExactSizeIterator<Item = f64>) -> Self {
        let mut out = Self { kind, count: values.len(), least: f64::INFINITY, most: f64::NEG_INFINITY, hash: 0xcbf2_9ce4_8422_2325 };
        for v in values {
            out.least = out.least.min(v);
            out.most = out.most.max(v);
            // Every NaN is the same, 0 and -0 are not.
            let bits = if v.is_nan() { f64::NAN.to_bits() } else { v.to_bits() };
            out.hash = (out.hash ^ bits).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(29);
        }
        out
    }
    fn of(v: &Value) -> Option<Self> {
        Some(match v {
            Value::F32(v) => Self::new(0, v.iter().map(|x| f64::from(*x))),
            Value::F64(v) => Self::new(1, v.iter().copied()),
            Value::Int(v) => Self::new(2, v.iter().map(|x| *x as f64)),
            Value::List(l) if l.iter().all(|v| matches!(v, Value::Num(_))) => Self::new(3, l.iter().map(Value::num)),
            _ => return None,
        })
    }
}
static NULL: Value = Value::Null;
impl Value {
    pub fn num(&self) -> f64 {
        if let Self::Num(v) = self { *v } else { panic!("{self:?} is not a number") }
    }
    pub fn bool(&self) -> bool {
        if let Self::Bool(v) = self { *v } else { panic!("{self:?} is not a truth value") }
    }
    pub fn text(&self) -> &str {
        if let Self::Text(v) = self { v } else { panic!("{self:?} is not text") }
    }
    pub fn list(&self) -> &[Value] {
        if let Self::List(v) = self { v } else { panic!("{self:?} is not a list") }
    }
    pub fn nums(&self) -> Vec<f64> {
        match self {
            Self::F32(v) => v.iter().map(|x| *x as f64).collect(),
            Self::F64(v) => v.clone(),
            Self::Int(v) => v.iter().map(|x| *x as f64).collect(),
            _ => self.list().iter().map(Value::num).collect(),
        }
    }
    pub fn vec3(&self) -> Vector3 {
        let v = self.nums();
        v3(v[0], v[1], v[2])
    }
    pub fn entries(&self) -> &[(String, Value)] {
        if let Self::Object(v) = self { v } else { panic!("{self:?} is not an object") }
    }
    /// None for null and for a missing field.
    pub fn some(&self) -> Option<&Value> {
        (*self != Self::Null).then_some(self)
    }
    pub fn object<const N: usize>(fields: [(&str, Value); N]) -> Self {
        Self::Object(fields.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }
    /// Long arrays in brief.
    fn brief(self) -> Self {
        let long = match &self {
            Self::F32(v) => v.len(),
            Self::F64(v) => v.len(),
            Self::Int(v) => v.len(),
            Self::List(v) => v.len(),
            _ => 0,
        };
        if long > Brief::LEAST
            && let Some(b) = Brief::of(&self)
        {
            return Self::Brief(b);
        }
        match self {
            Self::List(v) => Self::List(v.into_iter().map(Self::brief).collect()),
            Self::Object(v) => Self::Object(v.into_iter().map(|(k, v)| (k, v.brief())).collect()),
            v => v,
        }
    }
    /// The value as JSON, to read it into a `Deserialize` type. Arrays of
    /// numbers become lists.
    pub fn json(&self) -> serde_json::Value {
        use serde_json::Value as J;
        match self {
            Self::Null => J::Null,
            Self::Bool(v) => J::Bool(*v),
            Self::Num(v) => number(*v),
            Self::Text(v) => J::String(v.clone()),
            Self::F32(_) | Self::F64(_) | Self::Int(_) => J::Array(self.nums().into_iter().map(number).collect()),
            Self::List(v) => J::Array(v.iter().map(Value::json).collect()),
            Self::Brief(v) => panic!("{v:?} has no values"),
            Self::Object(v) => J::Object(v.iter().map(|(k, v)| (k.clone(), v.json())).collect()),
        }
    }
}
fn number(v: f64) -> serde_json::Value {
    if v.fract() == 0. && v.abs() < 9e15 { serde_json::json!(v as i64) } else { serde_json::json!(v) }
}
impl std::ops::Index<&str> for Value {
    type Output = Value;
    fn index(&self, key: &str) -> &Value {
        self.entries().iter().find(|e| e.0 == key).map_or(&NULL, |e| &e.1)
    }
}
impl std::ops::Index<usize> for Value {
    type Output = Value;
    fn index(&self, i: usize) -> &Value {
        &self.list()[i]
    }
}
macro_rules! from {
    ($($t:ty, $v:ident => $e:expr);+ $(;)?) => { $(
        impl From<$t> for Value { fn from($v: $t) -> Self { $e } }
    )+ };
}
fn nums(v: &[f64]) -> Value {
    Value::List(v.iter().map(|x| Value::Num(*x)).collect())
}
from! {
    bool, v => Self::Bool(v);
    f64, v => Self::Num(v);
    f32, v => Self::Num(v as f64);
    usize, v => Self::Num(v as f64);
    u32, v => Self::Num(v as f64);
    i32, v => Self::Num(v as f64);
    &str, v => Self::Text(v.into());
    String, v => Self::Text(v);
    &String, v => Self::Text(v.clone());
    Vec<f32>, v => Self::F32(v);
    Vector2, v => nums(&[v.x, v.y]);
    Vector3, v => nums(&[v.x, v.y, v.z]);
    Quaternion, v => nums(&[v.x, v.y, v.z, v.w]);
    Euler, v => nums(&[v.x, v.y, v.z]);
    Color, v => nums(&[v.r, v.g, v.b]);
    Matrix3, v => nums(&v.elements);
    Matrix4, v => nums(&v.elements);
    Sphere, v => nums(&[v.center.x, v.center.y, v.center.z, v.radius]);
    Box3, v => nums(&[v.min.x, v.min.y, v.min.z, v.max.x, v.max.y, v.max.z]);
    crate::course::Frame, v => Self::object([("x", v.x.into()), ("y", v.y.into()), ("z", v.z.into()), ("dx", v.dx.into()),
        ("dz", v.dz.into()), ("yaw", v.yaw.into()), ("pitch", v.pitch.into()), ("roll", v.roll.into())]);
}
impl<T: Into<Value>> From<Vec<T>> for Value
where
    T: NotF32,
{
    fn from(v: Vec<T>) -> Self {
        Self::List(v.into_iter().map(Into::into).collect())
    }
}
impl<T: Into<Value>, const N: usize> From<[T; N]> for Value {
    fn from(v: [T; N]) -> Self {
        Self::List(v.into_iter().map(Into::into).collect())
    }
}
impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Self {
        v.map_or(Self::Null, Into::into)
    }
}
/// Everything whose `Vec` is a list rather than a `Float32Array`.
pub trait NotF32 {}
macro_rules! listed { ($($t:ty),+) => { $(impl NotF32 for $t {})+ }; }
listed!(bool, f64, usize, u32, i32, &str, String, Vector2, Vector3, Quaternion, Color, Matrix4, Value, crate::course::Frame);
impl<T, const N: usize> NotF32 for [T; N] {}
impl<T> NotF32 for Vec<T> {}
impl<T> NotF32 for Option<T> {}

impl From<&Geometry> for Value {
    fn from(g: &Geometry) -> Self {
        let three = |pick: fn(&Vertex) -> [f32; 3]| Value::F32(g.vertices.iter().flat_map(pick).collect());
        let only = |has: bool, v: Value| if has { v } else { Value::Null };
        Self::object([
            ("position", three(|v| v.position)),
            ("normal", only(g.has.normal, three(|v| v.normal))),
            ("uv", only(g.has.uv, Value::F32(g.vertices.iter().flat_map(|v| v.uv).collect()))),
            ("color", only(g.has.color, three(|v| v.color))),
            ("index", Value::Int(g.indices.iter().map(|i| *i as i64).collect())),
            ("groups", g.groups.iter().map(|q| nums(&[q.start as f64, q.count as f64, q.material_index as f64])).collect::<Vec<_>>().into()),
            ("morphs", g.morphs.iter().map(|m| Value::F32(m.iter().flatten().copied().collect())).collect::<Vec<_>>().into()),
            ("extra", Value::Object(g.extra.iter().map(|e| (e.name.into(), extra(&e.data))).collect())),
        ])
    }
}
fn extra(data: &ExtraData) -> Value {
    match data {
        ExtraData::F32(v) => Value::F32(v.clone()),
        ExtraData::U8(v) => Value::Int(v.iter().map(|x| *x as i64).collect()),
        ExtraData::I16(v) => Value::Int(v.iter().map(|x| *x as i64).collect()),
    }
}
fn coach(vertices: &[CoachVertex], indices: &[u32]) -> Value {
    let ints = |pick: &dyn Fn(&CoachVertex) -> Vec<i64>| Value::Int(vertices.iter().flat_map(pick).collect());
    Value::object([
        ("position", Value::F32(vertices.iter().flat_map(|v| v.position).collect())),
        ("normal", ints(&|v| v.normal[..3].iter().map(|x| *x as i64).collect())),
        ("uv", Value::F32(vertices.iter().flat_map(|v| v.uv).collect())),
        ("color", ints(&|v| v.color[..3].iter().map(|x| *x as i64).collect())),
        ("index", Value::Int(indices.iter().map(|i| *i as i64).collect())),
        ("groups", Value::List(vec![])),
        ("morphs", Value::List(vec![])),
        (
            "extra",
            Value::object([
                ("railFinish", ints(&|v| v.finish.iter().map(|x| *x as i64).collect())),
                ("railSlide", ints(&|v| v.slide.iter().map(|x| *x as i64).collect())),
            ]),
        ),
    ])
}
impl From<&Shape> for Value {
    fn from(s: &Shape) -> Self {
        match s {
            Shape::Standard(g) => (&**g).into(),
            Shape::Coach(g) => coach(&g.vertices, &g.indices),
        }
    }
}
/// The draws of a model beside those of a web group. `name` gives the web
/// name of each material.
pub fn model(m: &Model, kit: &crate::material::Surfaces) -> Value {
    let mut looks = std::collections::HashMap::new();
    let mut seen = |d: &Draw| {
        let make = || {
            let m = if d.vertex_colors { kit.vertex_material(d.material) } else { kit.material(d.material) };
            look(&m)
        };
        looks.entry((d.material, d.vertex_colors)).or_insert_with(make).clone()
    };
    Value::List(m.draws.iter().map(|d| draw(m, d, kit, seen(d))).collect())
}
/// The values of a material, with a sum in place of the pixels.
fn look(m: &Material) -> Value {
    // By the id of the texture.
    static SUMS: std::sync::Mutex<std::collections::BTreeMap<u64, u32>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
    material(m, |t| {
        let sum = |data: &[u8]| data.iter().fold(0x811c9dc5u32, |a, b| (a ^ *b as u32).wrapping_mul(0x01000193));
        texture(t, |data| (*SUMS.lock().unwrap().entry(t.id).or_insert_with(|| sum(data)) as f64).into())
    })
}
fn draw(m: &Model, d: &Draw, kit: &crate::material::Surfaces, look: Value) -> Value {
    let shown = |mut node: usize| loop {
        if !m.nodes[node].visible {
            return false;
        }
        match m.nodes[node].parent {
            Some(p) => node = p,
            None => return true,
        }
    };
    let instances: &[f32] = bytemuck::cast_slice(&d.instances);
    Value::object([
        ("geometry", (&d.shape).into()),
        ("material", kit.material(d.material).name.as_str().into()),
        ("vertexColors", (d.vertex_colors || kit.material(d.material).vertex_colors).into()),
        ("look", look),
        ("instances", if d.instances.is_empty() { Value::Null } else { Value::F32(instances.to_vec()) }),
        ("sphere", d.sphere.into()),
        ("group", d.group.into()),
        ("world", m.world(d.node).into()),
        ("cast", d.cast_shadow.into()),
        ("receive", d.receive_shadow.into()),
        ("culled", d.culled.into()),
        ("order", d.order.into()),
        ("depth", d.depth.is_some().into()),
        ("layers", d.layers.into()),
        ("visible", (d.visible && shown(d.node)).into()),
        ("range", d.range.map(|r| nums(&[r.center.x, r.center.y, r.center.z, r.near, r.far, r.hysteresis])).into()),
    ])
}
fn side(s: Side) -> Value {
    match s {
        Side::Front => "front",
        Side::Back => "back",
        Side::Double => "double",
    }
    .into()
}
impl From<&Material> for Value {
    fn from(m: &Material) -> Self {
        material(m, |t| t.into())
    }
}
fn material(m: &Material, texture: impl Fn(&Texture) -> Value) -> Value {
    let l = m.lighting;
    let lit = matches!(l, Lighting::Standard | Lighting::Lambert);
    let only = |has: bool, v: Value| if has { v } else { Value::Null };
    let standard = l == Lighting::Standard;
    let mut out = vec![];
    let mut put = |k: &str, v: Value| out.push((k.to_string(), v));
    put("name", m.name.as_str().into());
    let kind = match l {
        Lighting::Standard => "MeshStandardMaterial",
        Lighting::Lambert => "MeshLambertMaterial",
        Lighting::Basic => "MeshBasicMaterial",
        Lighting::Points => "PointsMaterial",
        Lighting::Sprite => "SpriteMaterial",
        Lighting::Depth => "MeshDepthMaterial",
        Lighting::Custom => "ShaderMaterial",
    };
    put("type", kind.into());
    put("color", only(l != Lighting::Custom, m.color.into()));
    put("emissive", only(lit, m.emissive.into()));
    put("emissiveIntensity", only(lit, m.emissive_intensity.into()));
    put("roughness", only(standard, m.roughness.into()));
    put("metalness", only(standard, m.metalness.into()));
    put("opacity", m.opacity.into());
    put("transparent", m.transparent.into());
    put("alphaTest", m.alpha_test.into());
    put("side", side(m.side));
    put("forceSinglePass", m.force_single_pass.into());
    let blending = match m.blending {
        Blending::Off => 0.,
        Blending::Normal => 1.,
        Blending::Additive => 2.,
        Blending::Multiply => 4.,
        Blending::Custom => 5.,
    };
    put("blending", blending.into());
    put("depthWrite", m.depth_write.into());
    put("depthTest", m.depth_test.into());
    put("colorWrite", m.color_write.into());
    put("vertexColors", m.vertex_colors.into());
    put("fog", m.fog.into());
    put("toneMapped", m.tone_mapped.into());
    put("polygonOffset", m.polygon_offset.into());
    put("normalScale", only(lit, m.normal_scale.into()));
    put("bumpScale", only(lit, m.bump_scale.into()));
    put("aoMapIntensity", only(l != Lighting::Custom && l != Lighting::Points, m.ao_map_intensity.into()));
    put("envMapIntensity", only(lit, m.env_map_intensity.into()));
    put("program", m.program.map(|p| p.0).into());
    for (k, t) in [
        ("map", &m.map),
        ("normalMap", &m.normal_map),
        ("roughnessMap", &m.roughness_map),
        ("metalnessMap", &m.metalness_map),
        ("emissiveMap", &m.emissive_map),
        ("alphaMap", &m.alpha_map),
        ("aoMap", &m.ao_map),
        ("bumpMap", &m.bump_map),
    ] {
        if let Some(t) = t {
            put(k, texture(t));
        }
    }
    Value::Object(out)
}
impl From<&Texture> for Value {
    fn from(t: &Texture) -> Self {
        texture(t, |data| Value::Int(data.iter().map(|b| *b as i64).collect()))
    }
}
fn texture(t: &Texture, pixels: impl Fn(&[u8]) -> Value) -> Value {
    let wrap = |w| match w {
        Wrap::Repeat => 1000.,
        Wrap::Clamp => 1001.,
        Wrap::Mirror => 1002.,
    };
    let filter = |f| match f {
        Filter::Nearest => 1003.,
        Filter::NearestMipNearest => 1004.,
        Filter::NearestMipLinear => 1005.,
        Filter::Linear => 1006.,
        Filter::LinearMipNearest => 1007.,
        Filter::LinearMipLinear => 1008.,
    };
    let image: Value = match &t.image {
        Image::File(p) => format!("./{p}").into(),
        Image::Canvas(_) => "canvas".into(),
        Image::Pixels { data, .. } => pixels(data),
        Image::Baked(b) => pixels(b.data),
        Image::Target(_) => Value::Null,
    };
    Value::object([
        ("image", image),
        ("srgb", t.srgb.into()),
        ("wrap", t.wrap.map(wrap).into()),
        ("mag", filter(t.mag).into()),
        ("min", filter(t.min).into()),
        ("anisotropy", t.anisotropy.into()),
        ("flipY", t.flip_y.into()),
        ("mipmaps", t.mipmaps.into()),
        ("matrix", t.matrix().into()),
    ])
}

/// Differences between two values, first those met first.
fn compare(path: &str, web: &Value, port: &Value, out: &mut Vec<String>) {
    let row = |i: usize, a: f64, b: f64| format!("{path}[{i}]: web {a:?} port {b:?}");
    let mut many = |list: Vec<String>, n: usize| {
        if let Some(first) = list.first() {
            out.push(if list.len() > 1 { format!("{first} ({} of {n} differ)", list.len()) } else { first.clone() });
        }
    };
    match (web, port) {
        (Value::Num(a), Value::Num(b)) if a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan() => {}
        // `==` would take 0 and -0 for the same.
        (Value::Num(a), Value::Num(b)) => out.push(format!("{path}: web {a:?} port {b:?}")),
        (Value::F32(a), Value::F32(b)) if a.len() == b.len() => {
            let bad = |(_, (a, b)): &(usize, (&f32, &f32))| a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan());
            many(a.iter().zip(b).enumerate().filter(bad).map(|(i, (a, b))| row(i, *a as f64, *b as f64)).collect(), a.len());
        }
        (Value::F64(a), Value::F64(b)) if a.len() == b.len() => {
            let bad = |(_, (a, b)): &(usize, (&f64, &f64))| a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan());
            many(a.iter().zip(b).enumerate().filter(bad).map(|(i, (a, b))| row(i, *a, *b)).collect(), a.len());
        }
        (Value::Int(a), Value::Int(b)) if a.len() == b.len() => {
            let bad = |(_, (a, b)): &(usize, (&i64, &i64))| a != b;
            many(a.iter().zip(b).enumerate().filter(bad).map(|(i, (a, b))| row(i, *a as f64, *b as f64)).collect(), a.len());
        }
        (Value::List(a), Value::List(b)) if a.len() == b.len() => {
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                compare(&format!("{path}[{i}]"), a, b, out);
            }
        }
        (Value::Object(a), Value::Object(_)) => {
            for (k, v) in a {
                compare(&format!("{path}.{k}"), v, &port[k.as_str()], out);
            }
            for (k, v) in port.entries() {
                if *v != Value::Null && !a.iter().any(|e| e.0 == *k) {
                    out.push(format!("{path}.{k}: only in the port"));
                }
            }
        }
        (Value::Brief(a), b) => match Brief::of(b) {
            Some(b) if *a == b => {}
            Some(b) => out.push(format!("{path}: web {a:?} port {b:?}")),
            None => out.push(format!("{path}: web {a:?} port {}", short(b))),
        },
        (a, b) if a == b => {}
        (Value::List(a), Value::List(b)) if a.iter().chain(b).all(|d| matches!(d, Value::Object(_)) && matches!(d["material"], Value::Text(_))) => {
            // The materials that only one side has, or has more of.
            let mut left: Vec<String> = b.iter().map(|d| d["material"].text().to_owned()).collect();
            let mut lost = vec![];
            for name in a.iter().map(|d| d["material"].text()) {
                match left.iter().position(|n| n == name) {
                    Some(i) => drop(left.remove(i)),
                    None => lost.push(name),
                }
            }
            out.push(format!("{path}: web {} draws port {}, only the web {lost:?}, only the port {left:?}", a.len(), b.len()));
        }
        (a, b) => out.push(format!("{path}: web {} port {}", short(a), short(b))),
    }
}
fn short(v: &Value) -> String {
    match v {
        Value::F32(v) => format!("{} floats", v.len()),
        Value::F64(v) => format!("{} doubles", v.len()),
        Value::Int(v) => format!("{} integers", v.len()),
        Value::List(v) => format!("list of {}", v.len()),
        Value::Object(v) => format!("object with {:?}", v.iter().map(|e| e.0.as_str()).collect::<Vec<_>>()),
        v => format!("{v:?}"),
    }
}

/// Read what scripts/port/encode.mjs wrote.
pub fn read(bytes: &mut &[u8]) -> Value {
    fn take<'a>(bytes: &mut &'a [u8], n: usize) -> &'a [u8] {
        let (head, rest) = bytes.split_at(n);
        *bytes = rest;
        head
    }
    fn count(bytes: &mut &[u8]) -> usize {
        u32::from_le_bytes(take(bytes, 4).try_into().unwrap()) as usize
    }
    fn text(bytes: &mut &[u8]) -> String {
        let n = count(bytes);
        String::from_utf8(take(bytes, n).to_vec()).unwrap()
    }
    macro_rules! array {
        ($t:ty) => {{
            let n = count(bytes);
            take(bytes, n * size_of::<$t>()).chunks_exact(size_of::<$t>()).map(|b| <$t>::from_le_bytes(b.try_into().unwrap()))
        }};
    }
    match take(bytes, 1)[0] {
        0 => Value::Null,
        1 => Value::Bool(false),
        2 => Value::Bool(true),
        3 => Value::Num(f64::from_le_bytes(take(bytes, 8).try_into().unwrap())),
        4 => Value::Text(text(bytes)),
        5 => Value::F32(array!(f32).collect()),
        6 => Value::F64(array!(f64).collect()),
        7 => Value::Int(array!(u32).map(i64::from).collect()),
        8 => Value::Int(array!(i32).map(i64::from).collect()),
        9 => Value::Int(array!(u16).map(i64::from).collect()),
        10 => Value::Int(array!(i16).map(i64::from).collect()),
        11 => Value::Int(array!(u8).map(i64::from).collect()),
        12 => Value::Int(array!(i8).map(i64::from).collect()),
        13 => {
            let n = count(bytes);
            Value::List((0..n).map(|_| read(bytes)).collect())
        }
        14 => {
            let n = count(bytes);
            Value::Object((0..n).map(|_| (text(bytes), read(bytes))).collect())
        }
        15 => {
            let kind = take(bytes, 1)[0];
            let count = count(bytes);
            let mut word = || u64::from_le_bytes(take(bytes, 8).try_into().unwrap());
            let (least, most) = (f64::from_bits(word()), f64::from_bits(word()));
            Value::Brief(Brief { kind, count, least, most, hash: word() })
        }
        16 => shared(u64::from_le_bytes(take(bytes, 8).try_into().unwrap())),
        tag => panic!("tag {tag}"),
    }
}
/// The reverse of `read`.
fn write(v: &Value, out: &mut Vec<u8>) {
    put(v, out, true);
}
/// `apart` keeps lines and tracks in files of their own, see `share`.
fn put(v: &Value, out: &mut Vec<u8>, apart: bool) {
    fn count(tag: u8, n: usize, out: &mut Vec<u8>) {
        out.push(tag);
        out.extend(u32::try_from(n).unwrap().to_le_bytes());
    }
    match v {
        Value::Null => out.push(0),
        Value::Bool(v) => out.push(1 + u8::from(*v)),
        Value::Num(v) => {
            out.push(3);
            out.extend(v.to_le_bytes());
        }
        Value::Text(v) => {
            count(4, v.len(), out);
            out.extend(v.as_bytes());
        }
        Value::F32(v) => {
            count(5, v.len(), out);
            out.extend(v.iter().flat_map(|x| x.to_le_bytes()));
        }
        Value::F64(v) => {
            count(6, v.len(), out);
            out.extend(v.iter().flat_map(|x| x.to_le_bytes()));
        }
        Value::Int(v) if v.iter().all(|x| u32::try_from(*x).is_ok()) => {
            count(7, v.len(), out);
            out.extend(v.iter().flat_map(|x| (*x as u32).to_le_bytes()));
        }
        Value::Int(v) => {
            count(8, v.len(), out);
            out.extend(v.iter().flat_map(|x| i32::try_from(*x).unwrap().to_le_bytes()));
        }
        Value::List(v) => {
            count(13, v.len(), out);
            v.iter().for_each(|v| put(v, out, apart));
        }
        Value::Object(v) => {
            count(14, v.len(), out);
            for (k, v) in v {
                out.extend(u32::try_from(k.len()).unwrap().to_le_bytes());
                out.extend(k.as_bytes());
                if apart && matches!(k.as_str(), "line" | "track") && matches!(v, Value::Object(_)) {
                    share(v, out);
                } else {
                    put(v, out, apart);
                }
            }
        }
        Value::Brief(b) => {
            out.extend([15, b.kind]);
            out.extend(u32::try_from(b.count).unwrap().to_le_bytes());
            for word in [b.least.to_bits(), b.most.to_bits(), b.hash] {
                out.extend(word.to_le_bytes());
            }
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}
/// seoul-math for Node, built once for all tests of a run.
fn chrome_math() -> PathBuf {
    static FILE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    FILE.get_or_init(|| {
        if let Some(file) = std::env::var_os("PORT_MATH_WASM") {
            return file.into();
        }
        // A folder of its own: the build that runs this test may hold the other.
        let exe = std::env::current_exe().unwrap();
        let target = exe.ancestors().nth(3).unwrap().join("oracle-math");
        // Cargo and rustc from elsewhere may come first in PATH, but only those
        // of rustup have the standard library for WebAssembly.
        let tool = |name: &str| {
            let out = Command::new("rustup").args(["which", "--toolchain", "stable", name]).output().unwrap();
            assert!(out.status.success(), "rustup has no {name}");
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        let status = Command::new(tool("cargo"))
            .env("RUSTC", tool("rustc"))
            .args(["build", "-q", "-p", "seoul-math", "--release", "--target", "wasm32-unknown-unknown", "--target-dir"])
            .arg(&target)
            .current_dir(root().join("native/metal"))
            .status()
            .unwrap();
        assert!(status.success(), "could not build seoul-math for Node");
        target.join("wasm32-unknown-unknown/release/seoul_math.wasm")
    })
    .clone()
}
/// Results of the web code, recorded when the two were last developed
/// together. `PORT_WEB=record` writes them and `PORT_WEB=run` compares with
/// the web code in place of them; both need Node.js and `src/`.
fn records() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/web")
}
fn keep(file: &Path, bytes: &[u8]) {
    let mut pack = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::best());
    std::io::Write::write_all(&mut pack, bytes).unwrap();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // Two tests may keep the same file at once.
    static TURN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let turn = TURN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let part = file.with_extension(format!("{}-{turn}", std::process::id()));
    std::fs::write(&part, pack.finish().unwrap()).unwrap();
    std::fs::rename(part, file).unwrap();
}
fn kept(file: &Path) -> Vec<u8> {
    let open = std::fs::File::open(file).unwrap_or_else(|e| panic!("{}: {e}. PORT_WEB=record writes it", file.display()));
    let mut out = vec![];
    std::io::Read::read_to_end(&mut flate2::read::DeflateDecoder::new(open), &mut out).unwrap();
    out
}
/// Lines and tracks are in hundreds of cases. Each is kept once, by its hash.
fn share(v: &Value, out: &mut Vec<u8>) {
    let mut bytes = vec![];
    write(v, &mut bytes);
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3));
    let file = records().join(format!("shared/{hash:016x}.bin"));
    if !file.exists() {
        keep(&file, &bytes);
    }
    out.push(16);
    out.extend(hash.to_le_bytes());
}
fn shared(hash: u64) -> Value {
    read(&mut kept(&records().join(format!("shared/{hash:016x}.bin"))).as_slice())
}
/// The cases of a file as `{name: {input, output}}`, with every value.
pub fn web(name: &str) -> Value {
    recorded(name, false)
}
fn recorded(name: &str, brief: bool) -> Value {
    let file = records().join(format!("{name}{}.bin", if brief { "" } else { ".whole" }));
    let mode = std::env::var("PORT_WEB").unwrap_or_default();
    match mode.as_str() {
        "" if file.exists() || !root().join("scripts/port/oracle.mjs").exists() => read(&mut kept(&file).as_slice()),
        // Nothing is recorded yet, but the web code is still here.
        "" | "run" => run(name, false),
        "record" => {
            let mut cases = run(name, false);
            if brief && let Value::Object(cases) = &mut cases {
                for part in cases.iter_mut().filter_map(|c| if let Value::Object(v) = &mut c.1 { Some(v) } else { None }).flatten() {
                    if part.0 == "output" {
                        part.1 = std::mem::replace(&mut part.1, Value::Null).brief();
                    }
                }
            }
            let mut bytes = vec![];
            write(&cases, &mut bytes);
            keep(&file, &bytes);
            cases
        }
        other => panic!("PORT_WEB={other}"),
    }
}
fn run(name: &str, canvases: bool) -> Value {
    let run = Command::new("node")
        // The stations of all lines take more than the usual 4 GB.
        .arg("--max-old-space-size=12288")
        .arg(root().join("scripts/port/oracle.mjs"))
        .arg(name)
        .env("PORT_MATH_WASM", chrome_math())
        .env("PORT_CANVAS", if canvases { "1" } else { "" })
        .output()
        .expect("Node.js is required for comparisons");
    assert!(run.status.success(), "{name}: {}", String::from_utf8_lossy(&run.stderr));
    read(&mut run.stdout.as_slice())
}
/// Cases in which the app has gone past the web to meet the photographs. They
/// are compared with what the app made at the last release instead, see
/// `ahead`. Each is listed in docs/web-port-list.md.
const AHEAD: &[(&str, &str)] = &[
    // The yard of Gwangmyeong comes from the map, see scene/gwangmyeong_yard.rs.
    ("scene/clearance", "K1G+"),
    ("scene/clearance", "K1G-"),
    ("scene/intercity", "K1G 1"),
    ("scene/intercity", "K1G -1"),
    ("scene/seoul-tunnel", "K1G+"),
    ("scene/seoul-tunnel", "K1G-"),
    ("scene/wayside", "K1G+"),
    ("scene/wayside", "K1G-"),
    ("scene/way", "K1G+"),
    ("scene/way", "K1G-"),
    ("seoul/network", "lines"),
    ("seoul/network", "K1G"),
    ("seoul/network", "K1G 0"),
    ("seoul/network", "K1G 1"),
    ("scene/station", "K1G P144-1 광명"),
    ("scene/world", "world K1G 광명 1"),
    ("scene/world", "world K1G 광명 -1"),
    ("scene/world", "stream K1G 광명 1"),
    ("scene/world", "stream K1G 광명 -1"),
    // The roads there are 47 mm longer, and all of the line is measured on them.
    ("scene/traffic", "K1G"),
    ("scene/traffic", "K1G clock"),
    ("scene/traffic", "K1G 0"),
    ("scene/traffic", "K1G 1"),
    ("session", "K1G 독산 -1 drive branch 3 restart"),
    // The sheets on one row of posts open over the stairs to the hall.
    ("scene/station", "K1 100-2 전곡"),
    ("scene/station", "K1 116 창동"),
    ("scene/station", "K1S P147 안양: 지면 높이"),
    ("scene/station", "K1S P163 서정리"),
    // The exit ends before the wall of the hall.
    ("scene/station", "K1 142 구일"),
    // The beams of the deck stop at the openings of the stairs.
    ("scene/station", "K4 453 안산"),
    ("scene/station", "K4 445 수리산: 가운데가 열린 지붕"),
    ("scene/station", "Ki  둘째 역"),
    // The land opens over the stairs and halls below the platforms (scene/pits.rs).
    ("scene/seoul-land", "K1"),
    ("scene/seoul-land", "K1 reverse"),
    ("scene/seoul-land", "Kc reverse"),
    // Hands, sleeves, backpacks, shoes and uncovered ears of the riders.
    ("scene/passengers", "models"),
    // Benches, hydrants, vents, lamps and the roof slab. Duller tactile paving.
    ("scene/station", "K2 209 한양대: 흰 천장"),
    ("scene/station", "K2 역방향 209 한양대"),
    // Raised stations of Line 2: rails and notices on the screen doors, brown
    // glass in the low ones, and no painted lines beside the doors.
    ("scene/station", "K2 237 당산"),
    ("scene/station", "K2 역방향 237 당산"),
    ("scene/station", "K2 역방향 211 성수"),
    ("scene/station", "K2 역방향 212 건대입구"),
    ("scene/station", "K2 214 강변"),
    ("scene/station", "K2S 211-2 신답: 승강장 정원"),
    ("scene/station", "K2 211 성수: 녹색 지붕"),
    ("scene/station", "K2 212 건대입구: 지하 통로 둘"),
    ("scene/station", "K2 213 구의: 녹색 지붕"),
    ("scene/station", "K2 210 뚝섬: 마루 채광과 벽돌 바닥"),
    ("scene/station", "K2 역방향 210 뚝섬"),
    ("scene/station", "K2 역방향 214 강변: 낮은 안전문"),
    ("scene/station", "K2 215 잠실나루"),
    ("scene/station", "K2 231 신대방: 석판 벽과 둥근 기둥"),
    ("scene/station", "K2 232 구로디지털단지: 물결 타일"),
    ("scene/station", "K2 역방향 233 대림: 꺾은 줄 타일"),
    ("scene/station", "K2S 211-1 용답"),
    ("scene/station", "K2S 211 성수 지선"),
    // Duller tactile paving only.
    ("scene/station", "K3 335 옥수"),
    ("scene/station", "K3 역방향 335 옥수"),
    ("scene/station", "K3 역방향 316 원당: 누런 채광판"),
    // Trussed and girdered canopy, conifers behind the fence, upright sheets, outer benches.
    ("scene/station", "K4 449 한대앞"),
    ("scene/station", "K4 454 신길온천"),
    ("scene/station", "K4 431 동작: 한쪽 기둥"),
    ("scene/station", "K4 역방향 431 동작"),
    ("scene/station", "K3 325 안국: 노선색 띠 역명판"),
    ("scene/station", "K4 428 삼각지"),
    // Ogeum has a framed board where the web still letters the wall.
    ("scene/signs", "K3 0 1"),
    ("scene/signs", "K3 -1 -1"),
    // Paving of Yangpyeong.
    ("scene/platform-details", "values"),
    // The stairwell is as wide as the stairs with the escalator beside them.
    ("scene/station", "Kk Y112 지석: 오르는 지붕"),
    ("scene/station", "Kk 역방향 Y116 초당"),
    // The hall below the platforms has a floor at the foot of the stairs, as at
    // the two above.
    ("scene/station", "Kk Y118 김량장: 둥근 지붕"),
    ("scene/station", "Kk 역방향 Y120 고진"),
    // Shelters and signals make way for the exits of the subway.
    ("scene/seoul-roads", "center"),
    ("scene/road-traffic", "traffic"),
    // The lintel over the tunnel stays below the stairs of the exits.
    ("scene/station", "Km G102 마산: 세 자리 의자"),
    // More steps in front of an exit on a slope, down to the pavement.
    ("scene/subway-entrances", "part 0"),
    ("scene/subway-entrances", "part 1"),
    ("scene/subway-entrances", "part 2"),
    ("scene/subway-entrances", "part 3"),
    ("scene/subway-entrances", "part 4"),
    ("scene/subway-entrances", "part 5"),
    // The board over the stairs hangs before the first step.
    ("scene/station", "Ke A10 공항화물청사"),
    ("scene/station", "Ke A10 인천공항1터미널"),
    // Station buildings and exits turned the way they stand on the map.
    ("scene/station", "Ke 역방향 A08 운서"),
    ("scene/station", "K9 901 개화"),
    ("scene/station", "K9 역방향 901 개화"),
    ("scene/gaehwa", "K91"),
    ("scene/gaehwa", "K9-1"),
    ("scene/gaehwa", "K91 나무"),
    ("scene/gaehwa", "K9-1 나무"),
];

/// What the app itself made of the cases in `AHEAD` when they were last meant to
/// change. `why.txt` has a line for each: file, case, sum and the reason.
/// `PORT_AHEAD="reason"` keeps those that differ anew, with that reason.
mod ahead {
    use super::*;
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn folder() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ahead")
    }
    fn file(name: &str, case: &str) -> PathBuf {
        let plain = |t: &str| t.replace(|c: char| !c.is_alphanumeric() && c != '+' && c != '-', "_");
        folder().join(format!("{}/{}.bin", plain(name), plain(case)))
    }
    fn sum(bytes: &[u8]) -> String {
        format!("{:016x}", bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)))
    }
    /// The lines of `why.txt` by file and case.
    pub fn reasons() -> std::collections::BTreeMap<(String, String), (String, String)> {
        let text = std::fs::read_to_string(folder().join("why.txt")).unwrap_or_default();
        let row = |line: &str| {
            let v: Vec<_> = line.splitn(4, '\t').map(String::from).collect();
            let [name, case, sum, why] = v.try_into().unwrap_or_else(|_| panic!("why.txt: {line}"));
            ((name, case), (sum, why))
        };
        text.lines().map(row).collect()
    }
    /// How a case differs from what was kept. Nothing if it does not.
    pub fn changes(name: &str, case: &str, made: Value) -> Vec<String> {
        let (file, key) = (file(name, case), (name.to_string(), case.to_string()));
        let mut out = vec![];
        if file.exists() {
            let bytes = kept(&file);
            compare("", &read(&mut bytes.as_slice()), &made, &mut out);
            if reasons().get(&key).is_none_or(|(s, why)| *s != sum(&bytes) || why.trim().is_empty()) {
                out.push("why.txt does not give the reason of what is kept".into());
            }
        } else {
            out.push("nothing is kept of it".into());
        }
        let Some(why) = std::env::var("PORT_AHEAD").ok().filter(|_| !out.is_empty()) else { return out };
        assert!(!why.trim().is_empty() && !why.contains(['\t', '\n']), "PORT_AHEAD is the reason, on one line");
        let mut bytes = vec![];
        put(&made.brief(), &mut bytes, false);
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        keep(&file, &bytes);
        let mut all = reasons();
        all.insert(key, (sum(&bytes), why));
        let text: String = all.iter().map(|((name, case), (sum, why))| format!("{name}\t{case}\t{sum}\t{why}\n")).collect();
        std::fs::write(folder().join("why.txt"), text).unwrap();
        println!("{name} {case}: kept anew");
        vec![]
    }
    /// A case that is listed but never met would pass unseen.
    #[test]
    fn every_case_ahead_is_kept_with_its_reason() {
        let listed: std::collections::BTreeSet<_> = AHEAD.iter().map(|(name, case)| (name.to_string(), case.to_string())).collect();
        let kept: std::collections::BTreeSet<_> = reasons().into_keys().collect();
        let (new, old): (Vec<_>, Vec<_>) = (listed.difference(&kept).collect(), kept.difference(&listed).collect());
        assert!(new.is_empty() && old.is_empty(), "not kept yet: {new:?}\nno longer listed, take them out of tests/ahead: {old:?}");
        assert!(listed.iter().all(|(name, case)| file(name, case).exists()));
    }
}

/// Compare every case of a file with what `port` makes of its input.
///
/// With `PORT_CANVAS=1` the pictures drawn on the way are compared instead,
/// call by call. Text is then measured as the recorder of the web does.
pub fn check(name: &str, port: impl Fn(&str, &Value) -> Value) {
    check_with(name, Pictures::Equal, port)
}
/// What `PORT_CANVAS=1` expects of the pictures of a case file.
#[derive(Clone, Copy, PartialEq)]
pub enum Pictures {
    /// Each one drawn here is on the web.
    Equal,
    /// This many are drawn on by the web where the port starts pictures of
    /// their own, which another test compares. The rest are equal.
    Continued(usize),
    /// The two sides set out to draw different things. Only the values count.
    Apart,
}
pub fn check_with(name: &str, pictures: Pictures, port: impl Fn(&str, &Value) -> Value) {
    #[cfg(test)]
    if std::env::var_os("PORT_CANVAS").is_some() {
        match pictures {
            Pictures::Apart => println!("{name}: skipped, its pictures are not those of the web"),
            Pictures::Continued(n) => canvases(name, n, port),
            Pictures::Equal => canvases(name, 0, port),
        }
        return;
    }
    let _ = pictures;
    let cases = recorded(name, true);
    println!("{name}: {} cases", cases.entries().len());
    let mut failed = vec![];
    for (case, value) in cases.entries() {
        let mut out = vec![];
        let made = port(case, &value["input"]);
        compare("", &value["output"], &made, &mut out);
        if AHEAD.contains(&(name, &**case)) {
            // Take the case off the list once the web has caught up.
            if out.is_empty() {
                failed.push(format!("  {case}\n    is listed as ahead of the web but equals it"));
            }
            // What still separates it from the web, to judge a change by before keeping it.
            if std::env::var_os("PORT_AHEAD_WEB").is_some() {
                println!("{name} | {case} | 웹과 다른 값 {}개\n    {}", out.len(), out.join("\n    "));
            }
            let new = ahead::changes(name, case, made);
            if !new.is_empty() {
                let some = new[..new.len().min(12)].join("\n    ");
                failed.push(format!("  {case}\n    is not as at the last release (here in place of the web), {} changes\n    {some}", new.len()));
            }
            continue;
        }
        if !out.is_empty() {
            let more = if out.len() > 12 { format!("\n    and {} more", out.len() - 12) } else { String::new() };
            failed.push(format!("  {case}\n    {}{more}", out[..out.len().min(12)].join("\n    ")));
        }
    }
    assert!(failed.is_empty(), "{name}: {} of {} cases differ\n{}", failed.len(), cases.entries().len(), failed.join("\n"));
}
#[cfg(test)]
fn canvases(name: &str, continued: usize, port: impl Fn(&str, &Value) -> Value) {
    use seoul_canvas::trace;
    let cases = recorded(name, true);
    let drawn = trace::recorded(&format!("scenes/{name}"), || run(name, true)["#canvases"].text().as_bytes().to_vec());
    let ((), ours) = trace::collect(|| {
        for (case, value) in cases.entries() {
            port(case, &value["input"]);
        }
    });
    let web = serde_json::from_slice(&drawn).unwrap();
    let found = trace::pair(&web, ours);
    let equal: usize = found.equal.values().sum();
    println!("{name}: {equal} canvases equal, {} differ, {} only on the web", found.wrong.len(), found.missing.len());
    for (place, n) in &found.equal {
        println!("equal {n} {place}");
    }
    for picture in &found.missing {
        println!("missing {name} {picture}");
    }
    for place in &found.continued {
        println!("continued on the web {place}");
    }
    let wrong: Vec<_> = if found.continued.len() == continued { vec![] } else { found.continued.clone() };
    assert!(wrong.is_empty(), "{name}: {} canvases end before those of the web, not {continued}\n{}", wrong.len(), wrong.join("\n"));
    assert!(found.wrong.is_empty(), "{name}: {} canvases differ\n{}", found.wrong.len(), found.wrong.join("\n"));
}
fn f(v: &Value) -> Option<f64> {
    v.some().map(Value::num)
}
fn t(v: &Value) -> Option<String> {
    v.some().map(|v| v.text().into())
}
fn at(v: &Value) -> usize {
    v.num() as usize
}
pub fn train_spec(v: &Value) -> crate::train::fleet::TrainSpec {
    let n = |k: &str| v[k].num();
    let s = |k: &str| v[k].text().to_string();
    crate::train::fleet::TrainSpec {
        code: s("code"),
        series: s("series"),
        count: n("count"),
        length: n("length"),
        width: n("width"),
        height: n("height"),
        floor: n("floor"),
        gauge: n("gauge"),
        wire: n("wire"),
        doors: v["doors"].nums(),
        door_width: n("doorWidth"),
        body: n("body"),
        band: n("band"),
        accent: n("accent"),
        seat: n("seat"),
        back: n("back"),
        deck: n("deck"),
        grip: n("grip"),
        number: s("number"),
    }
}
pub fn line(v: &Value) -> Line {
    let n = |k: &str| v[k].num();
    let s = |k: &str| v[k].text().to_string();
    let triple = |p: &Value| [p[0].num(), p[1].num(), p[2].num()];
    Line {
        code: s("code"),
        shared: false,
        name: s("name"),
        en: s("en"),
        color: s("color"),
        ink: s("ink"),
        operator: s("operator"),
        max: n("max"),
        accel: n("accel"),
        brake: n("brake"),
        train: train_spec(&v["train"]),
        model: s("model"),
        home: at(&v["home"]),
        stops: v["stops"]
            .list()
            .iter()
            .map(|s| Stop {
                name: s["name"].text().into(),
                en: t(&s["en"]).unwrap_or_default(),
                code: t(&s["code"]).unwrap_or_default(),
                d: s["d"].num(),
                x: s["x"].num(),
                y: s["y"].num(),
                id: t(&s["id"]),
                transfers: s["transfers"].some().map(|l| l.list().iter().map(|t| t.text().into()).collect()),
            })
            .collect(),
        path: v["path"].list().iter().map(triple).collect(),
        length: n("length"),
    }
}
/// The track without its timetable; `service` stays empty.
pub fn track(v: &Value) -> Track {
    let triples = |k: &str| v[k].list().iter().map(|p| [p[0].num(), p[1].num(), p[2].num()]).collect();
    let pair = |p: &Value| [p[0].num(), p[1].num()];
    Track {
        rise: None,
        beside_run: None,
        spread: None,
        trunks: vec![],
        facing: None,
        others: None,
        fork: None,
        guests: vec![],
        seongsu: None,
        lane: None,
        sections: v["sections"].some().map(|l| {
            l.list().iter().map(|s| RunningSection { metres: s["metres"].num(), single: s["single"].some().map(pair) }).collect()
        }),
        han: v["han"].some().map(|h| HanCrossing {
            north: h["north"].num(),
            south: h["south"].num(),
            yongsan: h["yongsan"].num(),
            noryangjin: h["noryangjin"].num(),
            road: h["road"].text().into(),
        }),
        service: None,
        opposite: f(&v["opposite"]),
        change_at: f(&v["changeAt"]),
        path: triples("path"),
        stops: v["stops"]
            .list()
            .iter()
            .map(|s| TrackStop {
                edge: None,
                d: s["d"].num(),
                i: at(&s["i"]),
                side: s["side"].num(),
                src: f(&s["src"]).unwrap_or(0.),
                span: f(&s["span"]),
                platform_length: f(&s["platformLength"]),
                width: f(&s["width"]),
                level: t(&s["level"]),
                layout: t(&s["layout"]),
                platform: t(&s["platform"]),
                siding: t(&s["siding"]),
                isle: None,
                parallel: s["parallel"].some().is_some_and(Value::bool),
                reach: s["reach"].some().map(pair),
                absent: s["absent"].some().is_some_and(Value::bool),
                ground: f(&s["ground"]),
                rail_z: f(&s["railZ"]),
                platform_depth: f(&s["platformDepth"]),
                elevation_source: t(&s["elevationSource"]),
            })
            .collect(),
        zones: triples("zones"),
        profile: triples("profile"),
        rails: v["rails"].some().map(|r| crate::seoul::rail_map::Rails {
            from: r["from"].num(),
            to: r["to"].num(),
            level: r["level"].list().iter().map(pair).collect(),
        }),
        surface: v["surface"].some().map_or(vec![], |l| l.list().iter().map(|leg| leg.list().iter().map(pair).collect()).collect()),
        water: v["water"].some().map(|l| l.list().iter().map(pair).collect()),
        ground: v["ground"].some().map(|l| l.list().iter().map(pair).collect()),
    }
}
/// The course of `trip(..).input` in scripts/port/fixture.mjs.
pub fn course(input: &Value) -> Arc<Course> {
    let line = Arc::new(line(&input["line"]));
    let track = Arc::new(track(&input["track"]));
    let tracks = [(line.code.clone(), [track.clone(), track])].into();
    Arc::new(Course::new(&line, input["dir"].num(), &tracks))
}

/// The course of a case, with the tracks around Seongsu on Line 2.
pub fn joined(input: &Value) -> Arc<Course> {
    let mut c = Arc::into_inner(course(input)).unwrap();
    if let [a, b, d, e] = input["roads"].some().map_or(&[][..], Value::list) {
        let roads = [a, b, d, e].map(course);
        Arc::make_mut(&mut c.track).seongsu = Some(crate::seoul::seongsu::Roads::new(move || roads.each_ref().map(Arc::clone)));
    }
    Arc::new(c)
}

/// The numbers of a seed as the case files draw them.
pub fn sequence(rng: &Random, n: usize) -> Vec<f64> {
    (0..n).map(|_| rng.next()).collect()
}

#[test]
fn a_record_notices_a_single_bit() {
    let values: Vec<f32> = (0..100).map(|i| i as f32 * 0.1 - 3.).collect();
    let web = Value::object([
        ("long", values.clone().into()),
        ("short", vec![1., -0.].into()),
        ("count", Value::Int(vec![-1, 7])),
        ("none", Value::Null),
        ("said", "말".into()),
        ("list", Value::List((0..40).map(|i| Value::Num(i as f64)).collect())),
    ]);
    let mut bytes = vec![];
    write(&web.clone().brief(), &mut bytes);
    let kept = read(&mut bytes.as_slice());
    let differences = |port: &Value| {
        let mut out = vec![];
        compare("", &kept, port, &mut out);
        out
    };
    assert!(matches!((&kept["long"], &kept["list"], &kept["short"]), (Value::Brief(_), Value::Brief(_), Value::List(_))));
    assert!(differences(&web).is_empty());
    for (key, i) in [("long", 0), ("long", 57), ("long", 99), ("list", 39), ("count", 1)] {
        let mut port = web.clone();
        let Value::Object(fields) = &mut port else { unreachable!() };
        match &mut fields.iter_mut().find(|f| f.0 == key).unwrap().1 {
            Value::F32(v) => v[i] = f32::from_bits(v[i].to_bits() ^ 1),
            Value::Int(v) => v[i] += 1,
            Value::List(v) => v[i] = Value::Num(39.000_000_000_000_01),
            _ => unreachable!(),
        }
        assert_eq!(differences(&port).len(), 1, "{key} {i}");
    }
}

#[test]
fn a_single_bit_is_noticed() {
    let differences = |a: Value, b: Value| {
        let mut out = vec![];
        compare("", &a, &b, &mut out);
        out.len()
    };
    let next = f32::from_bits(0.3f32.to_bits() + 1);
    assert_eq!(differences(Value::F32(vec![0.3, 1.]), Value::F32(vec![0.3, 1.])), 0);
    assert_eq!(differences(Value::F32(vec![0.3, 1.]), Value::F32(vec![next, 1.])), 1);
    assert_eq!(differences(Value::Num(0.), Value::Num(-0.)), 1);
    assert_eq!(differences(Value::F32(vec![1.]), Value::F32(vec![1., 1.])), 1);
    assert_eq!(differences(Value::object([("a", true.into())]), Value::object([])), 1);
    assert_eq!(differences(Value::object([]), Value::object([("a", true.into())])), 1);
}
