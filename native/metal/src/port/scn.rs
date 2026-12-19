//! For development: put ported models into a scene packet of the web, so
//! the packet renderer draws both and the pictures can be compared. The
//! format is in docs/metal-parity/scn-format.md. The app does not use this.
use crate::geom::{ExtraData, Geometry, Vertex, v3};
use crate::material::{Blending, Material, Side, Surfaces};
use crate::model::{CoachGeometry, CoachVertex, Draw, Model, Shape, Topology};
use crate::texture::{Filter, Image, Wrap};
use serde_json::{Value as J, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Points placed as instances, as the one cloud of vertices the web has. The
/// packet renderer reads a vertex per point and leaves instances out.
fn cloud(d: &Draw) -> Option<Draw> {
    let Shape::Standard(g) = &d.shape else { return None };
    if d.topology != Topology::Points || d.instances.is_empty() {
        return None;
    }
    let mut out = Geometry::default();
    out.has.color = true;
    for i in &d.instances {
        for v in &g.vertices {
            let [x, y, z] = v.position.map(f64::from);
            let at = *v3(x, y, z).apply_matrix4(i.matrix());
            let position = [at.x, at.y, at.z].map(|c| c as f32);
            let color = std::array::from_fn(|k| v.color[k] * i.color[k]);
            out.vertices.push(Vertex { position, color, ..*v });
        }
    }
    let shape = Shape::Standard(Arc::new(out.bound()));
    Some(Draw { shape, instances: vec![], ..d.clone() })
}

pub struct Packet {
    json: J,
    blob: Vec<u8>,
    next: u64,
}
impl Packet {
    pub fn read(bytes: &[u8]) -> Self {
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(&bytes[..4], b"SCN1");
        let n = word(4);
        let start = (16 + n).next_multiple_of(16);
        // Ids of the web stay far below this.
        Self { json: serde_json::from_slice(&bytes[16..16 + n]).unwrap(), blob: bytes[start..start + word(8)].to_vec(), next: 1 << 28 }
    }
    pub fn write(&self) -> Vec<u8> {
        let head = serde_json::to_vec(&self.json).unwrap();
        let mut out = b"SCN1".to_vec();
        out.extend((head.len() as u32).to_le_bytes());
        out.extend((self.blob.len() as u32).to_le_bytes());
        out.extend([0; 4]);
        out.extend(&head);
        out.resize(out.len().next_multiple_of(16), b' ');
        out.extend(&self.blob);
        out
    }
    fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }
    fn array(&mut self, bytes: &[u8], kind: &str, size: usize, width: usize) -> J {
        let at = self.blob.len();
        self.blob.extend(bytes);
        self.blob.resize(self.blob.len().next_multiple_of(16), 0);
        json!({"at": at, "bytes": bytes.len(), "type": kind, "size": size, "count": bytes.len() / (size * width)})
    }
    fn list(&mut self, kind: &str) -> &mut Vec<J> {
        self.json[kind].as_array_mut().unwrap()
    }
    pub fn json(&mut self) -> &mut J {
        &mut self.json
    }
    /// Add the geometry of a coach and return its id.
    pub fn add_coach(&mut self, g: &CoachGeometry) -> u64 {
        let id = self.id();
        self.coach(id, g)
    }
    fn coach(&mut self, id: u64, g: &CoachGeometry) -> u64 {
        let v = &g.vertices;
        let f32s = |pick: &dyn Fn(&CoachVertex) -> Vec<f32>| v.iter().flat_map(pick).collect::<Vec<f32>>();
        let (position, uv) = (f32s(&|v| v.position.to_vec()), f32s(&|v| v.uv.to_vec()));
        let normal: Vec<i16> = v.iter().flat_map(|v| [v.normal[0], v.normal[1], v.normal[2]]).collect();
        let color: Vec<u8> = v.iter().flat_map(|v| [v.color[0], v.color[1], v.color[2]]).collect();
        let finish: Vec<u8> = v.iter().flat_map(|v| v.finish).collect();
        let slide: Vec<i16> = v.iter().flat_map(|v| v.slide).collect();
        let mut attributes = json!({
            "position": self.array(bytemuck::cast_slice(&position), "f32", 3, 4),
            "normal": self.array(bytemuck::cast_slice(&normal), "i16", 3, 2),
            "color": self.array(&color, "u8", 3, 1),
            "railFinish": self.array(&finish, "u8", 4, 1),
            "railSlide": self.array(bytemuck::cast_slice(&slide), "i16", 2, 2),
            "uv": self.array(bytemuck::cast_slice(&uv), "f32", 2, 4),
        });
        for name in ["normal", "color", "railSlide"] {
            attributes[name]["normalized"] = true.into();
        }
        let index = self.array(bytemuck::cast_slice(&g.indices), "u32", 1, 4);
        let s = g.sphere;
        let record = json!({"id": id, "version": 1, "attributes": attributes, "index": index, "groups": [], "range": [0, null],
            "instanceCount": null, "sphere": [s.center.x, s.center.y, s.center.z, s.radius], "morph": null});
        self.list("geometry").push(record);
        id
    }
    /// Give a canvas new pixels: straight RGBA, the first row on top.
    pub fn paint(&mut self, image: u64, pixels: &[u8]) {
        let pixels = self.array(pixels, "u8", 4, 1);
        let record = self.list("image").iter_mut().find(|i| i["id"] == image).expect("no such image");
        (record["pixels"], record["ops"]) = (pixels, json!([]));
    }
    fn ids(&self, array: &J) -> Vec<u32> {
        let at = array["at"].as_u64().unwrap() as usize;
        let n = array["bytes"].as_u64().unwrap() as usize;
        self.blob[at..at + n].chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect()
    }

    /// Take out the draws of some web objects and put models in their
    /// place. Returns how many draws went and came, and the names of
    /// materials the packet does not have.
    pub fn swap(&mut self, objects: &HashSet<u64>, models: &[Model], kit: &Surfaces) -> (usize, usize, Vec<String>) {
        let gone: HashMap<u64, u64> = self
            .list("draw")
            .iter()
            .filter(|d| objects.contains(&d["object"].as_u64().unwrap()))
            .map(|d| (d["id"].as_u64().unwrap(), d["material"].as_u64().unwrap()))
            .collect();
        // Materials the removed draws used come before others of one name.
        let used: HashSet<u64> = gone.values().copied().collect();
        let mut materials: HashMap<(String, bool), u64> = HashMap::new();
        for m in self.list("material").clone() {
            let key = (m["name"].as_str().unwrap_or("").to_string(), m["vertexColors"].as_bool().unwrap_or(false));
            let id = m["id"].as_u64().unwrap();
            if used.contains(&id) || !materials.contains_key(&key) {
                materials.insert(key, id);
            }
        }
        self.list("draw").retain(|d| !gone.contains_key(&d["id"].as_u64().unwrap()));
        let mut missing = vec![];
        let mut shapes: HashMap<usize, u64> = HashMap::new();
        let mut fresh = vec![];
        for model in models {
            for draw in &model.draws {
                let own = kit.material(draw.material);
                let (name, colors) = (own.name.clone(), draw.vertex_colors || own.vertex_colors);
                let Some(material) = materials.get(&(name.clone(), colors)).copied() else {
                    let note = if colors { format!("{name} (vertex colours)") } else { name };
                    if !missing.contains(&note) {
                        missing.push(note);
                    }
                    continue;
                };
                fresh.push((self.draw(model, draw, material, &mut shapes), draw.range));
            }
        }
        let count = fresh.len();
        for p in 0..self.json["pass"].as_array().unwrap().len() {
            let pass = self.json["pass"][p].clone();
            if pass["draws"].is_null() {
                continue;
            }
            let world = |i: usize| pass["camera"]["world"][i].as_f64().unwrap();
            let eye = crate::geom::v3(world(12), world(13), world(14));
            let layers = pass["camera"]["layers"].as_u64().unwrap() as u32;
            // three.js sorts opaque draws by material, then in the order they
            // were made. Where surfaces touch, that order decides the pixel,
            // so each draw goes where the first of its material was.
            // Parts that are not on screen yet appear a little later than at
            // their full distance, as with `LOD`.
            let mut left: Vec<(u32, u64)> = fresh
                .iter()
                .filter(|((_, mask, _), range)| {
                    mask & layers != 0 && range.is_none_or(|r| (r.near..r.far * (1. - r.hysteresis)).contains(&eye.distance_to(r.center)))
                })
                .map(|((id, _, material), _)| (*id as u32, *material))
                .collect();
            let mut out = vec![];
            for id in self.ids(&pass["draws"]) {
                let Some(material) = gone.get(&(id as u64)) else {
                    out.push(id);
                    continue;
                };
                left.retain(|(new, m)| {
                    if m == material {
                        out.push(*new);
                    }
                    m != material
                });
            }
            out.extend(left.iter().map(|d| d.0));
            let bytes: Vec<u8> = out.iter().flat_map(|i| i.to_le_bytes()).collect();
            self.json["pass"][p]["draws"] = self.array(&bytes, "u32", 1, 4);
        }
        (gone.len(), count, missing)
    }

    /// Names of the plain materials in the packet.
    pub fn materials(&self) -> Vec<String> {
        let list = self.json["material"].as_array().unwrap();
        list.iter().filter_map(|m| m["name"].as_str()).filter(|n| !n.is_empty()).map(String::from).collect()
    }
    /// Put the canvas of a ported sign in place of the picture of the web
    /// material with its name. Returns what else differs: the settings of
    /// the material and of its texture. `None` without such a material.
    pub fn repaint(&mut self, ours: &Material) -> Option<Vec<String>> {
        let web = self.list("material").iter().find(|m| m["name"] == *ours.name)?.clone();
        let mut out = vec![];
        let mut same = |name: &str, web: &J, ours: J| {
            let equal = match (web.as_f64(), ours.as_f64()) {
                (Some(a), Some(b)) => a == b,
                _ => *web == ours,
            };
            if !equal {
                out.push(format!("{name}: {web} / {ours}"));
            }
        };
        let side = match ours.side {
            Side::Front => "front",
            Side::Back => "back",
            Side::Double => "double",
        };
        same("type", &web["type"], if ours.lighting == crate::material::Lighting::Basic { "MeshBasicMaterial" } else { "other" }.into());
        for (i, c) in [ours.color.r, ours.color.g, ours.color.b].into_iter().enumerate() {
            same("color", &web["color"][i], c.into());
        }
        same("side", &web["side"], side.into());
        same("blending", &web["blending"], if ours.blending == Blending::Normal { "normal" } else { "other" }.into());
        for (name, v) in [("opacity", ours.opacity), ("alphaTest", ours.alpha_test)] {
            same(name, &web[name], v.into());
        }
        let flags = [
            ("transparent", ours.transparent),
            ("forceSinglePass", ours.force_single_pass),
            ("depthWrite", ours.depth_write),
            ("depthTest", ours.depth_test),
            ("colorWrite", ours.color_write),
            ("vertexColors", ours.vertex_colors),
            ("fog", ours.fog),
            ("toneMapped", ours.tone_mapped),
        ];
        for (name, v) in flags {
            same(name, &web[name], v.into());
        }
        same("maps", &web["maps"].as_object().map_or(0, |m| m.len()).into(), 1.into());
        let map = ours.map.as_ref().unwrap();
        let Image::Canvas(canvas) = &map.image else { panic!("{} is not a canvas", ours.name) };
        let texture = self.list("texture").iter().find(|t| t["id"] == web["maps"]["map"]).unwrap().clone();
        let wrap = |w| match w {
            Wrap::Clamp => "clamp",
            Wrap::Repeat => "repeat",
            Wrap::Mirror => "mirror",
        };
        let filter = |f| match f {
            Filter::Nearest => "nearest",
            Filter::Linear => "linear",
            Filter::NearestMipNearest => "nearest-mip-nearest",
            Filter::LinearMipNearest => "linear-mip-nearest",
            Filter::NearestMipLinear => "nearest-mip-linear",
            Filter::LinearMipLinear => "linear-mip-linear",
        };
        same("colorSpace", &texture["colorSpace"], if map.srgb { "srgb" } else { "linear" }.into());
        for i in 0..2 {
            same("wrap", &texture["wrap"][i], wrap(map.wrap[i]).into());
        }
        same("mag", &texture["mag"], filter(map.mag).into());
        same("min", &texture["min"], filter(map.min).into());
        same("anisotropy", &texture["anisotropy"], map.anisotropy.into());
        for (name, v) in [("flipY", map.flip_y), ("mipmaps", map.mipmaps), ("premultiply", map.premultiply)] {
            same(name, &texture[name], v.into());
        }
        same("channel", &texture["channel"], map.channel.into());
        for (i, v) in map.matrix().elements.into_iter().enumerate() {
            same("matrix", &texture["matrix"][i], v.into());
        }
        let at = self.list("image").iter().position(|i| i["id"] == texture["image"]).unwrap();
        same("width", &self.json["image"][at]["width"], canvas.width.into());
        same("height", &self.json["image"][at]["height"], canvas.height.into());
        let pixels = self.array(&canvas.pixels().unwrap(), "u8", 4, 1);
        let image = &mut self.json["image"][at];
        image["ops"] = json!([]);
        image["pixels"] = pixels;
        Some(out)
    }

    fn draw(&mut self, model: &Model, d: &Draw, material: u64, shapes: &mut HashMap<usize, u64>) -> (u64, u32, u64) {
        let cloud = cloud(d);
        let d = cloud.as_ref().unwrap_or(d);
        let key = match &d.shape {
            Shape::Standard(g) => Arc::as_ptr(g) as usize,
            Shape::Coach(g) => Arc::as_ptr(g) as usize,
        };
        // Attributes per instance belong to the geometry in the packet.
        let shared = d.instance_extra.is_empty();
        let geometry = match shapes.get(&key) {
            Some(id) if shared => *id,
            _ => {
                let id = self.geometry(d);
                if shared {
                    shapes.insert(key, id);
                }
                id
            }
        };
        let id = self.id();
        let sphere = d.sphere.map(|s| json!([s.center.x, s.center.y, s.center.z, s.radius]));
        let instances = (!d.instances.is_empty()).then(|| {
            let matrix: Vec<f32> = d.instances.iter().flat_map(|i| i.matrix().elements.map(|e| e as f32)).collect();
            let color: Vec<f32> = d.instances.iter().flat_map(|i| i.color).collect();
            let n = d.instances.len();
            let matrix = self.array(bytemuck::cast_slice(&matrix), "f32", 16, 4);
            // The web has no colours here, and a shader without them, unless it sets one.
            let color = if color.iter().all(|c| *c == 1.) { J::Null } else { self.array(bytemuck::cast_slice(&color), "f32", 3, 4) };
            let morph = (!d.morph_weights.is_empty()).then(|| {
                // The first number of a row is the share of the base shape.
                let Shape::Standard(g) = &d.shape else { unreachable!("coaches have no morph targets") };
                let size = g.morphs.len();
                let row = |w: &[f32]| {
                    let base = if g.morphs_relative { 1. } else { 1. - w.iter().sum::<f32>() };
                    std::iter::once(base).chain(w.iter().copied()).collect::<Vec<_>>()
                };
                let weights: Vec<f32> = d.morph_weights.chunks_exact(size).take(n).flat_map(row).collect();
                json!({"weights": self.array(bytemuck::cast_slice(&weights), "f32", size + 1, 4), "size": size + 1})
            });
            let record = json!({"id": id, "version": 1, "count": n, "capacity": n, "matrix": matrix, "color": color,
                "morph": morph, "sphere": sphere});
            self.list("instances").push(record);
            id
        });
        let kind = match d.topology {
            Topology::Triangles => "mesh",
            Topology::Points => "points",
            Topology::Lines => "segments",
        };
        let range = d.group.map(|g| match &d.shape {
            Shape::Standard(s) => json!([s.groups[g].start, s.groups[g].count]),
            Shape::Coach(_) => J::Null,
        });
        let world = model.world(d.node).elements;
        let record = json!({"id": id, "object": id, "name": "port", "kind": kind, "geometry": geometry, "material": material,
            "instances": instances, "range": range, "world": world, "group": 0, "order": d.order, "layers": d.layers,
            "cast": d.cast_shadow, "receive": d.receive_shadow, "culled": d.culled, "morph": null, "depth": null});
        self.list("draw").push(record);
        (id, if d.visible { d.layers } else { 0 }, material)
    }
    fn geometry(&mut self, d: &Draw) -> u64 {
        let id = self.id();
        let g = match &d.shape {
            Shape::Standard(g) => g,
            Shape::Coach(g) => return self.coach(id, g),
        };
        let mut attributes = serde_json::Map::new();
        let three = |pick: fn(&crate::geom::Vertex) -> [f32; 3]| -> Vec<f32> { g.vertices.iter().flat_map(pick).collect() };
        let mut put = |me: &mut Self, has: bool, name: &str, size: usize, data: Vec<f32>| {
            if has {
                attributes.insert(name.into(), me.array(bytemuck::cast_slice(&data), "f32", size, 4));
            }
        };
        put(self, true, "position", 3, three(|v| v.position));
        put(self, g.has.normal, "normal", 3, three(|v| v.normal));
        put(self, g.has.uv, "uv", 2, g.vertices.iter().flat_map(|v| v.uv).collect());
        put(self, g.has.color, "color", 3, three(|v| v.color));
        for (e, instanced) in g.extra.iter().map(|e| (e, false)).chain(d.instance_extra.iter().map(|e| (e, true))) {
            let (kind, width) = match e.data {
                ExtraData::F32(_) => ("f32", 4),
                ExtraData::U8(_) => ("u8", 1),
                ExtraData::I16(_) => ("i16", 2),
            };
            let mut record = self.array(e.bytes(), kind, e.size, width);
            if e.normalized {
                record["normalized"] = true.into();
            }
            if instanced {
                record["instanced"] = 1.into();
            }
            attributes.insert(e.name.into(), record);
        }
        let index = (!g.indices.is_empty()).then(|| self.array(bytemuck::cast_slice(&g.indices), "u32", 1, 4));
        let s = g.sphere.unwrap_or_else(|| g.bounding_sphere());
        let morph = (!g.morphs.is_empty()).then(|| {
            let targets: Vec<J> = g.morphs.iter().map(|m| self.array(bytemuck::cast_slice(m), "f32", 3, 4)).collect();
            json!({"relative": g.morphs_relative, "attributes": {"position": targets}})
        });
        let record = json!({"id": id, "version": 1, "attributes": attributes, "index": index, "groups": [], "range": [0, null],
            "instanceCount": null, "sphere": [s.center.x, s.center.y, s.center.z, s.radius], "morph": morph});
        self.list("geometry").push(record);
        id
    }
}
