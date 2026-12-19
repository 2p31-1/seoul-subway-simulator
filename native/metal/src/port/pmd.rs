//! For development: write a model as a PMD1 file, which
//! `scripts/port/coverage.mjs` compares with the web scene module by module.
//! The layout is described in docs/metal-parity/port-progress.md.
use crate::geom::ExtraData;
use crate::material::{Blending, Material, Param, Side, Surfaces};
use crate::model::{Model, Shape, Topology};
use serde_json::{Map, Value as J, json};
use std::path::PathBuf;

#[derive(Default)]
struct Blob(Vec<u8>);
impl Blob {
    fn put(&mut self, bytes: &[u8], kind: &str, size: usize) -> J {
        let width = match kind {
            "f32" | "u32" => 4,
            "i16" => 2,
            _ => 1,
        };
        let at = self.0.len();
        self.0.extend(bytes);
        self.0.resize(self.0.len().next_multiple_of(16), 0);
        json!({"at": at, "bytes": bytes.len(), "type": kind, "size": size, "count": bytes.len() / (size * width)})
    }
    fn f32(&mut self, data: impl Iterator<Item = f32>, size: usize) -> J {
        self.put(bytemuck::cast_slice(&data.collect::<Vec<_>>()), "f32", size)
    }
    fn extra(&mut self, e: &crate::geom::Extra) -> J {
        let kind = match e.data {
            ExtraData::F32(_) => "f32",
            ExtraData::U8(_) => "u8",
            ExtraData::I16(_) => "i16",
        };
        self.put(e.bytes(), kind, e.size)
    }
}

/// The values under the names of a `.scn` material. Textures go without their
/// pictures: `PORT_CANVAS=1` compares those.
fn material(m: &Material) -> J {
    let side = |s: Side| match s {
        Side::Front => "front",
        Side::Back => "back",
        Side::Double => "double",
    };
    let blending = match m.blending {
        Blending::Off => "none",
        Blending::Normal => "normal",
        Blending::Additive => "additive",
        Blending::Multiply => "multiply",
        Blending::Custom => "custom",
    };
    let uniforms: Map<String, J> = (m.params.iter())
        .filter_map(|(k, p)| match p {
            Param::Texture(_) => None,
            Param::Number(v) => Some((k.to_string(), json!(v))),
            Param::Numbers(v) => Some((k.to_string(), json!(v))),
        })
        .collect();
    let maps = [
        ("map", &m.map),
        ("normalMap", &m.normal_map),
        ("roughnessMap", &m.roughness_map),
        ("metalnessMap", &m.metalness_map),
        ("emissiveMap", &m.emissive_map),
        ("alphaMap", &m.alpha_map),
        ("aoMap", &m.ao_map),
        ("bumpMap", &m.bump_map),
    ];
    let maps: Map<String, J> = (maps.into_iter())
        .filter_map(|(k, t)| {
            let t = t.as_ref()?;
            Some((k.into(), json!({"colorSpace": if t.srgb { "srgb" } else { "linear" }, "anisotropy": t.anisotropy})))
        })
        .collect();
    let mut out = json!({
        "name": m.name, "color": m.color.to_array(), "roughness": m.roughness, "metalness": m.metalness, "opacity": m.opacity,
        "transparent": m.transparent, "alphaTest": m.alpha_test, "vertexColors": m.vertex_colors, "side": side(m.side),
        "shadowSide": m.shadow_side.map(side), "blending": blending, "depthWrite": m.depth_write, "depthTest": m.depth_test,
        "colorWrite": m.color_write, "emissive": m.emissive.to_array(), "emissiveIntensity": m.emissive_intensity,
        "toneMapped": m.tone_mapped, "fog": m.fog, "envMapIntensity": m.env_map_intensity,
        "normalScale": [m.normal_scale.x, m.normal_scale.y], "bumpScale": m.bump_scale, "aoMapIntensity": m.ao_map_intensity,
        "polygonOffset": m.polygon_offset, "flatShading": m.flat_shading, "maps": maps, "uniforms": uniforms,
    });
    // Only a transparent surface with two sides can be drawn in two passes.
    if m.transparent && m.side == Side::Double {
        out["forceSinglePass"] = m.force_single_pass.into();
    }
    out
}
/// `module` is the web path of the only module that ran, such as
/// `src/scene/way.ts`; None for a whole scene.
pub fn bytes(input: &str, module: Option<&str>, model: &Model, kit: &Surfaces) -> Vec<u8> {
    let mut blob = Blob::default();
    let mut draws = vec![];
    for d in &model.draws {
        let mut attributes = Map::new();
        let indices = match &d.shape {
            Shape::Standard(g) => {
                attributes.insert("position".into(), blob.f32(g.vertices.iter().flat_map(|v| v.position), 3));
                if g.has.normal {
                    attributes.insert("normal".into(), blob.f32(g.vertices.iter().flat_map(|v| v.normal), 3));
                }
                if g.has.uv {
                    attributes.insert("uv".into(), blob.f32(g.vertices.iter().flat_map(|v| v.uv), 2));
                }
                if g.has.color {
                    attributes.insert("color".into(), blob.f32(g.vertices.iter().flat_map(|v| v.color), 3));
                }
                for e in &g.extra {
                    attributes.insert(e.name.into(), blob.extra(e));
                }
                &g.indices
            }
            Shape::Coach(g) => {
                let v = &g.vertices;
                attributes.insert("position".into(), blob.f32(v.iter().flat_map(|v| v.position), 3));
                attributes.insert("uv".into(), blob.f32(v.iter().flat_map(|v| v.uv), 2));
                // The fourth numbers only fill up the vertex.
                let normal: Vec<i16> = v.iter().flat_map(|v| [v.normal[0], v.normal[1], v.normal[2]]).collect();
                let slide: Vec<i16> = v.iter().flat_map(|v| v.slide).collect();
                let color: Vec<u8> = v.iter().flat_map(|v| [v.color[0], v.color[1], v.color[2]]).collect();
                let finish: Vec<u8> = v.iter().flat_map(|v| v.finish).collect();
                attributes.insert("normal".into(), blob.put(bytemuck::cast_slice(&normal), "i16", 3));
                attributes.insert("color".into(), blob.put(&color, "u8", 3));
                attributes.insert("railSlide".into(), blob.put(bytemuck::cast_slice(&slide), "i16", 2));
                attributes.insert("railFinish".into(), blob.put(&finish, "u8", 4));
                &g.indices
            }
        };
        let index = if indices.is_empty() { J::Null } else { blob.put(bytemuck::cast_slice(indices), "u32", 1) };
        let instances =
            if d.instances.is_empty() { J::Null } else { blob.put(bytemuck::cast_slice(&d.instances), "f32", 15) };
        let m = if d.vertex_colors { kit.vertex_material(d.material) } else { kit.material(d.material) };
        let mut node = Some(d.node);
        let mut visible = d.visible && m.visible;
        while let Some(i) = node {
            visible &= model.nodes[i].visible;
            node = model.nodes[i].parent;
        }
        let kind = match d.topology {
            Topology::Triangles => "mesh",
            Topology::Points => "points",
            Topology::Lines => "segments",
        };
        let range = d.range.map(|r| {
            // JSON has no infinity.
            let far = r.far.is_finite().then_some(r.far);
            json!({"center": [r.center.x, r.center.y, r.center.z], "near": r.near, "far": far, "hysteresis": r.hysteresis})
        });
        let extra: Vec<J> = d.instance_extra.iter().map(|e| json!({"name": e.name, "data": blob.extra(e)})).collect();
        draws.push(json!({
            "shape": {"attributes": attributes, "index": index},
            "instances": instances,
            "material": material(&m),
            "world": model.world(d.node).elements,
            "kind": kind,
            "order": d.order,
            "layers": d.layers,
            "cast": d.cast_shadow,
            "receive": d.receive_shadow,
            "culled": d.culled,
            "visible": visible,
            "range": range,
            "instance_extra": extra,
        }));
    }
    let head = serde_json::to_vec(&json!({"input": input, "module": module, "draws": draws})).unwrap();
    let mut out = b"PMD1".to_vec();
    out.extend((head.len() as u32).to_le_bytes());
    out.extend((blob.0.len() as u32).to_le_bytes());
    out.extend([0; 4]);
    out.extend(&head);
    out.resize(out.len().next_multiple_of(16), b' ');
    out.extend(&blob.0);
    out
}

/// Write `<PORT_DUMP>/<input>/<name>.pmd`. Does nothing without `PORT_DUMP`.
pub fn dump(input: &str, name: &str, module: Option<&str>, model: &Model, kit: &Surfaces) {
    let Some(dir) = std::env::var_os("PORT_DUMP") else { return };
    let dir = PathBuf::from(dir).join(input);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{name}.pmd")), bytes(input, module, model, kit)).unwrap();
}
