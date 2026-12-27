//! 앱이 읽을 자료. 정점은 16바이트로 줄인다. 읽는 쪽은 `native/metal/src/port/scene/flora.rs`다.
//!
//! 파일은 zlib로 누른 것이고(거리의 나무는 누르지 않는다), 풀면 `FLR1`, 모형의 수, 모형들이 차례로 온다. 모형 하나는 이름의
//! 길이와 이름, 정점 수, 번호 수, 상자의 낮은 모서리와 크기(f32 여섯), 정점들, 번호들(u16)이다.
use crate::raster::{Mesh, display};
use std::io::Write;

/// 누르지 않은 자료. 앱이 풀어 두지 않고 그 자리에서 읽는다.
pub fn raw(models: &[(String, Mesh)]) -> Vec<u8> {
    let mut out = b"FLR1".to_vec();
    out.extend((models.len() as u32).to_le_bytes());
    for (name, m) in models {
        assert!(m.corners.len() < 65536, "{name}: 정점이 너무 많음 {}", m.corners.len());
        out.push(name.len() as u8);
        out.extend(name.as_bytes());
        out.extend((m.corners.len() as u32).to_le_bytes());
        out.extend((m.faces.len() as u32 * 3).to_le_bytes());
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for c in &m.corners {
            for k in 0..3 {
                low[k] = low[k].min(c.at[k]);
                high[k] = high[k].max(c.at[k]);
            }
        }
        let size = [0, 1, 2].map(|k| (high[k] - low[k]).max(1e-6));
        low.iter().chain(&size).for_each(|v| out.extend(v.to_le_bytes()));
        for c in &m.corners {
            for k in 0..3 {
                out.extend((((c.at[k] - low[k]) / size[k] * 65535. + 0.5) as u16).to_le_bytes());
            }
            for v in c.uv {
                out.extend(((v.clamp(0., 1.) * 65535. + 0.5) as u16).to_le_bytes());
            }
            out.extend(c.normal.map(|v| (v * 127.).round().clamp(-127., 127.) as i8 as u8));
            // 1보다 밝은 색도 담도록 절반으로 줄여 적는다.
            out.extend(c.tone.map(|v| (display((v * 0.5).clamp(0., 1.)) * 255. + 0.5) as u8));
        }
        for i in m.faces.iter().flatten() {
            out.extend((*i as u16).to_le_bytes());
        }
    }
    out
}
pub fn pack(models: &[(String, Mesh)]) -> Vec<u8> {
    let out = raw(models);
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::best());
    z.write_all(&out).unwrap();
    z.finish().unwrap()
}
