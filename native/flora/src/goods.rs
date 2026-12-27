//! 공사장과 가게 뒤, 노점에 둘 물건. Poly Haven의 모형(CC0)을 줄이고 그림을 한 장에 모은다.
use crate::raster::*;
use std::collections::HashMap;

/// 이름, 모형 파일, 가까운 모형과 먼 모형의 삼각형 수.
const GOODS: [(&str, &str, [usize; 2]); 4] = [
    ("chair", "plastic_monobloc_chair_01", [1500, 260]),
    ("crate", "plastic_crate_02", [2200, 260]),
    ("carton", "cardboard_box_01", [1300, 160]),
    ("broom", "plastic_broom", [1500, 200]),
];
const CELL: usize = 512;

/// 가까운 점들을 하나로 모은다. 그림의 이음과 모서리가 무너지지 않게 법선과 uv가 다른 점은 따로 둔다.
fn simplified(m: &Mesh, side: f32, seams: f32) -> Mesh {
    let mut held: HashMap<([i32; 3], [i32; 3], [i32; 2]), (u32, u32)> = HashMap::new();
    let mut out = Mesh { picture: m.picture, thin: 0., ..Mesh::default() };
    let map: Vec<u32> = m
        .corners
        .iter()
        .map(|c| {
            let key = (c.at.map(|v| (v / side).floor() as i32), c.normal.map(|v| (v * 1.3 * seams).round() as i32), c.uv.map(|v| (v * 9. * seams).floor() as i32));
            let next = out.corners.len() as u32;
            let e = held.entry(key).or_insert((next, 0));
            if e.1 == 0 {
                out.corners.push(Corner { at: [0.; 3], normal: [0.; 3], uv: [0.; 2], tone: [0.; 3] });
            }
            e.1 += 1;
            let o = &mut out.corners[e.0 as usize];
            o.at = add(o.at, c.at);
            o.normal = add(o.normal, c.normal);
            o.uv = [o.uv[0] + c.uv[0], o.uv[1] + c.uv[1]];
            e.0
        })
        .collect();
    for (i, n) in held.into_values() {
        let c = &mut out.corners[i as usize];
        let k = 1. / n as f32;
        *c = Corner { at: mul(c.at, k), normal: unit(c.normal), uv: c.uv.map(|v| v * k), tone: [1.; 3] };
    }
    let mut seen = std::collections::HashSet::new();
    for f in &m.faces {
        let f = f.map(|i| map[i as usize]);
        let mut key = f;
        key.sort();
        if f[0] != f[1] && f[1] != f[2] && f[0] != f[2] && seen.insert(key) {
            out.faces.push(f);
        }
    }
    out
}
fn fitted(m: &Mesh, most: usize) -> Mesh {
    // 칸을 키워도 이음 때문에 줄지 않으면 이음도 조금씩 합친다.
    let mut best = m.clone();
    for i in 0..32 {
        best = simplified(m, 0.004 * 1.13f32.powi(i), (1.4 - i as f32 * 0.05).max(0.1));
        if best.faces.len() <= most {
            break;
        }
    }
    best
}

pub fn bake(folder: &str) -> (Picture, Vec<(String, Mesh)>, Picture) {
    let mut sheet = Picture::new(CELL * 2, CELL * 2);
    let mut models = vec![];
    let mut page = Picture::new(1600, 800);
    for (i, (name, file, sizes)) in GOODS.into_iter().enumerate() {
        let (mut mesh, picture) = crate::weeds::read(folder, file, &[0], false);
        let low = mesh.corners.iter().map(|c| c.at[1]).fold(f32::MAX, f32::min);
        mesh.corners.iter_mut().for_each(|c| c.at[1] -= low);
        let half = picture.half();
        sheet.paste(&half, [i % 2 * CELL, i / 2 * CELL]);
        for (k, most) in sizes.into_iter().enumerate() {
            let mut m = fitted(&mesh, most);
            println!("{name} {k}: 삼각형 {} → {}", mesh.faces.len(), m.faces.len());
            let scene = Scene { meshes: vec![Mesh { picture: Some(0), ..m.clone() }], pictures: vec![half.clone()] };
            let tall = m.corners.iter().map(|c| c.at[1]).fold(0., f32::max);
            let far = tall.max(0.5);
            let light = Light { toward: unit([-0.5, 0.75, 0.6]), sun: [1.6; 3], sky: [0.9; 3], ground: [0.5; 3] };
            let shot = draw(&scene, &Camera::look([far * 1.2, far * 1.3, far * 1.9], [0., tall * 0.45, 0.], 34.), 400, 400, 2, Show::Lit, &light);
            page.paste(&over(&shot, hex(0xa9a8a2)), [i * 400, k * 400]);
            for c in &mut m.corners {
                c.uv = [(c.uv[0].rem_euclid(1.) + (i % 2) as f32) / 2., (c.uv[1].rem_euclid(1.) + (i / 2) as f32) / 2.];
            }
            models.push((format!("{name}-{k}"), m));
        }
    }
    (sheet, models, page)
}
