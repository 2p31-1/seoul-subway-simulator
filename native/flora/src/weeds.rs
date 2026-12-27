//! 보도 틈과 빈터의 잡초. Poly Haven의 스캔 모형(CC0)은 한 포기가 수만 삼각형이므로 위와 옆에서 본
//! 그림을 구워 몇 장의 판에 단다. 모형을 두는 곳은 README.md에 적혀 있다.
use crate::raster::*;
use serde_json::Value;
use std::f32::consts::PI;

const CELL: usize = 256;
/// 모형 파일의 이름과 그 안에서 쓸 개체, 한 포기로 묶을지.
const PLANTS: [(&str, &str, &[usize]); 6] = [
    ("dandelion", "dandelion_01", &[0]),
    ("dandelion", "dandelion_01", &[1]),
    ("dandelion", "dandelion_01", &[2]),
    ("weed", "weed_plant_02", &[0]),
    ("weed", "weed_plant_02", &[1]),
    ("weed", "shrub_sorrel_01", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
];

fn png(path: &str, cut: bool) -> Picture {
    let mut reader = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap_or_else(|e| panic!("{path}: {e}")))).read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut data).unwrap();
    let step = info.color_type.samples();
    let mut out = Picture::new(info.width as usize, info.height as usize);
    for (t, p) in out.texels.iter_mut().zip(data.chunks_exact(step)) {
        let line = |v: u8| (v as f32 / 255.).powf(2.2);
        // 잎 바깥은 검게 칠해져 있고 투명도는 따로 없다.
        *t = [line(p[0]), line(p[1]), line(p[2]), if cut && p[..3].iter().all(|v| *v < 14) { 0. } else { 1. }];
    }
    out
}
/// glTF의 메시들을 하나로 모은다. `pick`은 마디의 번호다.
/// `cut`이면 검은 바탕을 투명하게 본다.
pub fn read(folder: &str, name: &str, pick: &[usize], cut: bool) -> (Mesh, Picture) {
    let g: Value = serde_json::from_slice(&std::fs::read(format!("{folder}/{name}/{name}.gltf")).unwrap()).unwrap();
    let bin = std::fs::read(format!("{folder}/{name}/{name}.bin")).unwrap();
    let start = |a: &Value| {
        let v = &g["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        assert!(v["byteStride"].is_null());
        (v["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0)) as usize
    };
    let floats = |i: &Value, wide: usize| -> Vec<Vec<f32>> {
        let a = &g["accessors"][i.as_u64().unwrap() as usize];
        assert_eq!(a["componentType"], 5126);
        let from = start(a);
        let n = a["count"].as_u64().unwrap() as usize;
        bin[from..from + n * wide * 4].chunks_exact(wide * 4).map(|c| c.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect()).collect()
    };
    let mut mesh = Mesh { picture: Some(0), thin: 0.4, ..Mesh::default() };
    for n in pick {
        let node = &g["nodes"][*n];
        // 여럿을 모을 때만 흩어진 자리를 살린다.
        let shift = [0, 1, 2].map(|k| if pick.len() > 1 { node["translation"][k].as_f64().unwrap_or(0.) as f32 } else { 0. });
        for p in g["meshes"][node["mesh"].as_u64().unwrap() as usize]["primitives"].as_array().unwrap() {
            let (at, normal, uv) = (floats(&p["attributes"]["POSITION"], 3), floats(&p["attributes"]["NORMAL"], 3), floats(&p["attributes"]["TEXCOORD_0"], 2));
            let base = mesh.corners.len() as u32;
            for i in 0..at.len() {
                mesh.corners.push(Corner { at: [0, 1, 2].map(|k| at[i][k] + shift[k]), normal: [0, 1, 2].map(|k| normal[i][k]), uv: [uv[i][0], uv[i][1]], tone: [1.; 3] });
            }
            let a = &g["accessors"][p["indices"].as_u64().unwrap() as usize];
            let (from, count) = (start(a), a["count"].as_u64().unwrap() as usize);
            let index: Vec<u32> = match a["componentType"].as_u64() {
                Some(5123) => bin[from..from + count * 2].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]) as u32).collect(),
                _ => bin[from..from + count * 4].chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect(),
            };
            mesh.faces.extend(index.chunks_exact(3).map(|f| [f[0] + base, f[1] + base, f[2] + base]));
        }
    }
    (mesh, png(&format!("{folder}/png/{name}.png"), cut))
}

/// 첫 줄은 위에서, 둘째 줄은 옆에서 본 그림이다. 모형은 낮은 지붕 꼴의 판과 세워 엇댄 판 셋이다.
pub fn bake(folder: &str) -> (Picture, Vec<(String, Mesh)>) {
    let mut sheet = Picture::new(CELL * PLANTS.len(), CELL * 2);
    let mut models = vec![];
    for (i, (kind, file, pick)) in PLANTS.into_iter().enumerate() {
        let (mut mesh, picture) = read(folder, file, pick, true);
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for c in &mesh.corners {
            for k in 0..3 {
                low[k] = low[k].min(c.at[k]);
                high[k] = high[k].max(c.at[k]);
            }
        }
        let (cx, cz) = ((low[0] + high[0]) / 2., (low[2] + high[2]) / 2.);
        mesh.corners.iter_mut().for_each(|c| (c.at[0], c.at[2]) = (c.at[0] - cx, c.at[2] - cz));
        let r = ((high[0] - low[0]).max(high[2] - low[2])) / 2. * 1.06;
        let tall = high[1];
        let scene = Scene { meshes: vec![mesh], pictures: vec![picture] };
        let light = |toward: V3| Light { toward: unit(toward), sun: [0.75; 3], sky: [0.95; 3], ground: [0.6; 3] };
        let shot = |cam: &Camera, toward: V3| {
            let mut p = draw(&scene, cam, CELL, CELL, 4, Show::Lit, &light(toward));
            for (n, t) in p.texels.iter_mut().enumerate() {
                if n % CELL < 3 || n % CELL >= CELL - 3 || n / CELL < 3 || n / CELL >= CELL - 3 {
                    t[3] = 0.;
                }
            }
            crate::paint::bleed(&mut p);
            p
        };
        // 위에서 본 그림의 아래쪽이 +z다.
        sheet.paste(&shot(&Camera::flat([0., 2., 0.0001], [0., 0., 0.], r), [0.2, 1., 0.3]), [i * CELL, 0]);
        sheet.paste(&shot(&Camera::flat([0., r, 2.], [0., r, 0.], r), [0.2, 1., 0.6]), [i * CELL, CELL]);
        let uv = |u: f32, v: f32, row: usize| [(i as f32 + u) / PLANTS.len() as f32, (row as f32 + v) / 2.];
        let mut out = Mesh::default();
        let steps = 4;
        for a in 0..=steps {
            for b in 0..=steps {
                let (u, v) = (a as f32 / steps as f32, b as f32 / steps as f32);
                let (x, z) = (u * 2. - 1., v * 2. - 1.);
                let far = x.hypot(z).min(1.);
                let y = tall * 0.42 * (1. - far * far) + 0.012;
                out.corners.push(Corner { at: [x * r, y, z * r], normal: unit([x * 0.4, 1., z * 0.4]), uv: uv(u, v, 0), tone: [1.; 3] });
            }
        }
        let n = steps as u32 + 1;
        for a in 0..steps as u32 {
            for b in 0..steps as u32 {
                let k = a * n + b;
                out.faces.extend([[k, k + 1, k + n + 1], [k, k + n + 1, k + n]]);
            }
        }
        for turn in 0..3 {
            let (s, c) = (turn as f32 * PI / 3.).sin_cos();
            let start = out.corners.len() as u32;
            for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                let x = (u * 2. - 1.) * r;
                out.corners.push(Corner { at: [x * c, v * 2. * r - 0.004, x * s], normal: [0., 1., 0.], uv: uv(u, 1. - v, 1), tone: [1.; 3] });
            }
            out.faces.extend([[start, start + 1, start + 2], [start, start + 2, start + 3]]);
        }
        // 옆 그림의 빈 위쪽은 판에서 자른다.
        for c in &mut out.corners[25..] {
            if c.at[1] > tall + 0.01 {
                let v = (tall + 0.01) / (2. * r);
                c.at[1] = tall + 0.01;
                c.uv[1] = uv(0., 1. - v, 1)[1];
            }
        }
        println!("{kind} {file}: 너비 {:.2} m, 키 {tall:.2} m, 삼각형 {}", r * 2., out.faces.len());
        models.push((format!("{kind}-{i}"), out));
    }
    (sheet, models)
}
