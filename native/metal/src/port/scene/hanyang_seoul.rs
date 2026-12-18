//! src/scene/hanyang-seoul.ts
use crate::geom::{Geometry, Vertex};
use crate::js;
use crate::lines::smoothstep;

// Seoul Line 2, not Hanyang University at Ansan. Wangsimni-ro runs below
// the west windows; the east platform backs into the campus hillside.
// https://www.newshyu.com/news/articleView.html?idxno=17816
// https://commons.wikimedia.org/wiki/Category:Hanyang_University_Station
// Approximate the mapped centreline in city coordinates, independent of
// the departure station and which track the train is on.
pub const HILL_GRID: f64 = 2.;
pub fn on_hanyang_hill(x: f64, z: f64) -> bool {
    (5728. ..=5920.).contains(&x) && (896. ..=1280.).contains(&z)
}
pub fn campus_offset(x: f64, z: f64) -> f64 {
    x - 5791.3 - (z - 1036.) * (if z < 1036. { 0.092 } else { 0.127 })
}
pub fn hill_level(x: f64, z: f64, base: f64) -> f64 {
    let east = campus_offset(x, z);
    // Keep the road cut west of the retaining wall. North of the platforms
    // the two tracks disappear into the hill together. At the south end the
    // bank falls away from the viaduct towards Jungnangcheon.
    let north = 1. - smoothstep(1000., 1028., z);
    let west = -5. - north * (5. + js::max(0., 1000. - z) * 0.2);
    let bank = smoothstep(west - (2. + 6. * north), west, east);
    let cover = 1. - smoothstep(1090., 1130., z);
    let shoulder = smoothstep(4., 10., east);
    let blend = bank
        * (1. - smoothstep(33., 65., east))
        * smoothstep(900., 954., z)
        * (1. - smoothstep(1215., 1260., z))
        * js::max(cover, shoulder);
    let crest = 31.2 + js::max(0., 1036. - z) * 0.09 + js::max(0., east - 9.) * 0.21;
    base + js::max(0., crest - base) * blend
}

// Refine only the cells under this hillside. Retain the surrounding DEM
// triangles, satellite UVs and the original terrain material/draw call.
/// The refined vertices lie at height 0 for `hill_level` to raise, and the
/// normals are to be worked out after that.
pub fn refine_hanyang(mut geometry: Geometry) -> Geometry {
    let source = std::mem::take(&mut geometry.indices);
    for cell in source.as_chunks::<6>().0 {
        let [x, _, z] = geometry.vertices[cell[0] as usize].position;
        if !on_hanyang_hill(x as f64 + 6144. + 16., z as f64 + 2048. + 16.) {
            geometry.indices.extend(cell);
        }
    }
    let stride = (192. / HILL_GRID) as u32 + 1;
    for z in js::through(896., 1280., HILL_GRID) {
        for x in js::through(5728., 5920., HILL_GRID) {
            let k = geometry.vertices.len() as u32;
            geometry.vertices.push(Vertex::at([x - 6144., 0., z - 2048.], [x / 4096. - 1., 1. - z / 4096.]));
            if x > 5728. && z > 896. {
                geometry.indices.extend([k - stride - 1, k - 1, k - stride, k - 1, k, k - stride]);
            }
        }
    }
    geometry.has.normal = false;
    geometry
}
