//! Reads the heads and pictures in `faces/`, which `scripts/passengers/faces.py`
//! makes. The formats are in `docs/metal-parity/passengers.md`.
use super::figure::{Grip, share_of};
use super::portrait::{Head, Layer, Sheet};
use super::rig::{self, Zone};
use crate::geom::{Extra, Geometry, Has, Vertex};
use crate::texture::Baked;

/// Those in the files.
pub const BARE: usize = 36;
/// With those that wear a hat after them: see `hats`.
pub const HEADS: usize = BARE + super::hats::HATS.len();
const FILES: [&[u8]; BARE] = [
    include_bytes!("faces/head-0.bin"),
    include_bytes!("faces/head-1.bin"),
    include_bytes!("faces/head-2.bin"),
    include_bytes!("faces/head-3.bin"),
    include_bytes!("faces/head-4.bin"),
    include_bytes!("faces/head-5.bin"),
    include_bytes!("faces/head-6.bin"),
    include_bytes!("faces/head-7.bin"),
    include_bytes!("faces/head-8.bin"),
    include_bytes!("faces/head-9.bin"),
    include_bytes!("faces/head-10.bin"),
    include_bytes!("faces/head-11.bin"),
    include_bytes!("faces/head-12.bin"),
    include_bytes!("faces/head-13.bin"),
    include_bytes!("faces/head-14.bin"),
    include_bytes!("faces/head-15.bin"),
    include_bytes!("faces/head-16.bin"),
    include_bytes!("faces/head-17.bin"),
    include_bytes!("faces/head-18.bin"),
    include_bytes!("faces/head-19.bin"),
    include_bytes!("faces/head-20.bin"),
    include_bytes!("faces/head-21.bin"),
    include_bytes!("faces/head-22.bin"),
    include_bytes!("faces/head-23.bin"),
    include_bytes!("faces/head-24.bin"),
    include_bytes!("faces/head-25.bin"),
    include_bytes!("faces/head-26.bin"),
    include_bytes!("faces/head-27.bin"),
    include_bytes!("faces/head-28.bin"),
    include_bytes!("faces/head-29.bin"),
    include_bytes!("faces/head-30.bin"),
    include_bytes!("faces/head-31.bin"),
    include_bytes!("faces/head-32.bin"),
    include_bytes!("faces/head-33.bin"),
    include_bytes!("faces/head-34.bin"),
    include_bytes!("faces/head-35.bin"),
];
const PICTURES: [&[u8]; 21] = [
    include_bytes!("faces/picture-00.bin"),
    include_bytes!("faces/picture-01.bin"),
    include_bytes!("faces/picture-02.bin"),
    include_bytes!("faces/picture-03.bin"),
    include_bytes!("faces/picture-04.bin"),
    include_bytes!("faces/picture-05.bin"),
    include_bytes!("faces/picture-06.bin"),
    include_bytes!("faces/picture-07.bin"),
    include_bytes!("faces/picture-08.bin"),
    include_bytes!("faces/picture-09.bin"),
    include_bytes!("faces/picture-10.bin"),
    include_bytes!("faces/picture-11.bin"),
    include_bytes!("faces/picture-12.bin"),
    include_bytes!("faces/picture-13.bin"),
    include_bytes!("faces/picture-14.bin"),
    include_bytes!("faces/picture-15.bin"),
    include_bytes!("faces/picture-16.bin"),
    include_bytes!("faces/picture-17.bin"),
    include_bytes!("faces/picture-18.bin"),
    include_bytes!("faces/picture-19.bin"),
    include_bytes!("faces/picture-20.bin"),
];

struct Reader(&'static [u8]);
impl Reader {
    fn take(&mut self, n: usize) -> &'static [u8] {
        let (own, rest) = self.0.split_at(n);
        self.0 = rest;
        own
    }
    fn byte(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn short(&mut self) -> u16 {
        u16::from_le_bytes(self.take(2).try_into().unwrap())
    }
    fn shorts<const N: usize>(&mut self) -> [u16; N] {
        std::array::from_fn(|_| self.short())
    }
    fn signed(&mut self) -> [f32; 3] {
        self.shorts().map(|v| f32::from(v as i16))
    }
    fn float(&mut self) -> f32 {
        f32::from_le_bytes(self.take(4).try_into().unwrap())
    }
}

pub fn picture(i: usize) -> Baked {
    let mut r = Reader(PICTURES[i]);
    assert_eq!(r.take(4), b"SRP1");
    let [block, levels] = [r.byte(), r.byte()].map(u32::from);
    let [width, height] = r.shorts().map(u32::from);
    Baked { block, width, height, levels, data: r.0 }
}

/// One of the files.
pub fn head(i: usize) -> Head {
    let mut r = Reader(FILES[i]);
    assert_eq!(r.take(4), b"SRF1");
    let [woman, senior] = [r.byte(), r.byte()].map(|v| v == 1);
    let sheets = (0..r.byte()).map(|_| sheet(&mut r)).collect();
    Head { woman, senior, sheets, hat: None }
}
fn sheet(r: &mut Reader) -> Sheet {
    let (layer, zone, grip) = match r.byte() {
        0 => (Layer::Skin, Zone::Skin, Grip::Trunk),
        1 => (Layer::Eyes, Zone::Fixed, Grip::Bone(rig::HEAD)),
        2 => (Layer::Lashes, Zone::Hair, Grip::Bone(rig::HEAD)),
        3 => (Layer::Brows, Zone::Hair, Grip::Bone(rig::HEAD)),
        4 => (Layer::Hair, Zone::Hair, Grip::Bone(rig::HEAD)),
        n => panic!("layer {n}"),
    };
    let picture = usize::from(r.byte());
    let mean = [r.float(), r.float(), r.float()].map(f64::from);
    let [points, triangles] = r.shorts().map(usize::from);
    let (mut bones, mut weights) = (Vec::with_capacity(points * 4), Vec::with_capacity(points * 3));
    let vertices = (0..points).map(|_| {
        // Hundredths of a millimetre from the height of the mouth.
        let [x, y, z] = r.signed().map(|v| v * 1e-5);
        let position = [x, y + 1.5, z];
        let normal = r.signed().map(|v| v / 32767.);
        let uv = r.shorts().map(|v| f32::from(v) / 65535.);
        Vertex { position, normal, uv, ..Vertex::default() }
    });
    let vertices: Vec<Vertex> = vertices.collect();
    // Hair that reaches the back stays on it when the head turns.
    let long = layer == Layer::Hair && vertices.iter().any(|v| v.position[1] < 1.3);
    let grip = if long { Grip::Trunk } else { grip };
    for v in &vertices {
        let (b, w) = share_of(grip, v.position.map(f64::from));
        bones.extend([b[0], b[1], b[2], zone as u8].map(f32::from));
        weights.extend(w);
    }
    let indices = (0..triangles * 3).map(|_| u32::from(r.short())).collect();
    let mesh = Geometry {
        vertices,
        indices,
        has: Has { normal: true, uv: true, color: true },
        extra: vec![Extra::f32("riderBones", 4, bones), Extra::f32("riderWeights", 3, weights)],
        ..Geometry::default()
    };
    Sheet { layer, mesh, picture, mean }
}

#[cfg(test)]
mod tests {
    use super::super::portrait::LAYERS;
    use super::*;

    #[test]
    fn heads_and_pictures_are_whole() {
        let mut used = [false; PICTURES.len()];
        for i in 0..BARE {
            let h = head(i);
            assert_eq!(h.sheets.iter().map(|s| s.layer).collect::<Vec<_>>(), LAYERS);
            for s in &h.sheets {
                used[s.picture] = true;
                assert!(s.mean.iter().all(|m| *m > 0. && *m <= 1.));
                assert!(s.mesh.indices.iter().all(|v| (*v as usize) < s.mesh.vertices.len()));
                for v in &s.mesh.vertices {
                    let [x, y, z] = v.position;
                    // A head and its neck, and nothing further down but long hair.
                    let low = if s.layer == Layer::Hair { 1.2 } else { 1.33 };
                    assert!(x.abs() < 0.16 && (low..1.76).contains(&y) && z.abs() < 0.17, "{i} {:?} {:?}", s.layer, v.position);
                    let n = v.normal.iter().map(|n| n * n).sum::<f32>();
                    assert!((n - 1.).abs() < 0.01);
                    assert!(v.color.iter().all(|c| *c == 1.));
                }
            }
        }
        assert!(used.iter().all(|u| *u));
        let mut bytes = 0;
        for i in 0..PICTURES.len() {
            let p = picture(i);
            assert_eq!([p.width % p.block, p.height % p.block], [0, 0], "the GPU takes whole blocks alone");
            assert_eq!(p.levels, p.width.max(p.height).ilog2() + 1);
            assert_eq!(p.sizes().map(|[w, h]| w * h * 16).sum::<u32>() as usize, p.data.len());
            bytes += p.data.len();
        }
        println!("{} pictures of {bytes} bytes", PICTURES.len());
    }
}
