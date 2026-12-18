//! src/scene/concrete-weathering.ts. The shaders are translated when the app
//! is built; here are their names and the noise they read.
use crate::material::{Mat, Material, Program, Surfaces};
use crate::scene::geometry::random;
use crate::texture::{Filter, Format, Texture};
use std::sync::Arc;

// A small filtered field of independent values. Sample it at different
// physical scales for water paths, patches and pores. Share it across
// streamed batches and allocate it only when one of these surfaces is used.
struct Field(Arc<Texture>);
fn field(kit: &Surfaces) -> Arc<Texture> {
    let field = kit.memo.get(|| {
        let rng = random(248103.);
        let data = (0..128 * 128).map(|_| (rng.next() * 256.) as u8).collect();
        let mut map = Texture::pixels(data, 128, 128, Format::R8).repeating();
        map.mag = Filter::Linear;
        map.min = Filter::LinearMipLinear;
        map.mipmaps = true;
        Field(Arc::new(map))
    });
    field.0.clone()
}

/// `kind` is `SEOUL_PIER` or `CAST_PANEL`.
pub fn cast_finish(kit: &Surfaces, kind: Mat) {
    let pier = kind == Mat::SEOUL_PIER;
    let name = if pier { "seoul-pier" } else { "cast-panel" };
    kit.set(name, Material { roughness: 0.89, ..Material::standard() });
    let noise = field(kit);
    kit.edit(kind, !pier, |m| {
        m.program = Some(Program(name));
        m.params = vec![("castNoise", (&noise).into())];
    });
}

// Perforated metal retains the panel's own fine opening pattern. Only
// the stains follow the long continuous wall, across all its batches.
pub fn weather_absorber(kit: &Surfaces) {
    let noise = field(kit);
    kit.edit(crate::material::mat("absorber"), true, |m| {
        m.program = Some(Program("seoul-absorber"));
        m.params = vec![("castNoise", (&noise).into())];
    });
}
