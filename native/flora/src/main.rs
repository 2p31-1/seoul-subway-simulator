//! 나무와 풀을 기르고, 사진과 견줄 그림을 뽑고, 앱이 읽을 자료로 굽는다. 쓰는 법은 README.md.
mod bake;
mod grow;
mod herbs;
mod paint;
mod raster;
use grow::{Species, Tree, grow};
use raster::*;

/// 자란 그대로의 나무. 잎을 한 장씩 그린다.
fn whole(tree: &Tree, leaves: bool) -> Scene {
    let m = &tree.material;
    let bark = [m.bark_red, m.bark_green, m.bark_blue].map(|v| v as f32);
    let front = [m.leaf_front_red, m.leaf_front_green, m.leaf_front_blue].map(|v| v as f32);
    let mut scene = Scene::default();
    if let Some(w) = &tree.wood {
        let corners = w.positions.chunks_exact(3).zip(w.normals.chunks_exact(3)).map(|(p, n)| Corner { at: [p[0], p[1], p[2]], normal: [n[0], n[1], n[2]], uv: [0.; 2], tone: bark }).collect();
        let faces = w.indices.chunks_exact(3).map(|f| [f[0], f[1], f[2]]).collect();
        scene.meshes.push(Mesh { corners, faces, picture: None, thin: 0. });
    }
    if leaves {
        let mut mesh = Mesh { thin: 0.45, ..Mesh::default() };
        for (i, leaf) in tree.leaves.iter().enumerate() {
            let start = mesh.corners.len() as u32;
            let vary = 0.8 + 0.4 * ((i as f32 * 0.618_034) % 1.);
            let b = &tree.blade;
            mesh.corners.extend(b.points.iter().zip(&b.normals).map(|(p, n)| Corner { at: leaf.point(*p), normal: leaf.turn(*n), uv: [0.; 2], tone: mul(front, vary * (0.55 + 0.45 * leaf.sky)) }));
            mesh.faces.extend(b.faces.iter().map(|f| f.map(|i| i + start)));
        }
        scene.meshes.push(mesh);
    }
    scene
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let option = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let out = option("--out").unwrap_or_else(|| "target/look".into());
    match args.first().map(String::as_str) {
        Some("look") => {
            let mut species = Species::read(&args[1]);
            for pair in args.iter().filter(|a| a.starts_with('/') && a.contains('=')) {
                let (k, v) = pair.split_once('=').unwrap();
                species.set(k, v);
            }
            let seeds: Vec<u32> = option("--seeds").unwrap_or("1,2,3".into()).split(',').map(|s| s.parse().unwrap()).collect();
            let side = 640;
            let mut sheet = Picture::new(side * seeds.len(), side * 2);
            for (i, seed) in seeds.iter().enumerate() {
                let start = std::time::Instant::now();
                let tree = grow(&species, *seed);
                let wide = tree.leaves.iter().map(|l| l.at()[0].hypot(l.at()[2])).fold(0., f32::max);
                println!(
                    "{} {seed}: 높이 {:.1} m, 수관 반지름 {wide:.1} m, 밑동 반지름 {:.2} m, 가지 {}, 잎 {} (한 장 삼각형 {}), 목질부 삼각형 {}, {:.1}초",
                    species.name,
                    tree.height,
                    tree.limbs.first().and_then(|l| l.points.get(l.points.len().min(4) - 1)).map_or(0., |p| p.1),
                    tree.limbs.len(),
                    tree.leaves.len(),
                    tree.blade.faces.len(),
                    tree.wood.as_ref().map_or(0, |w| w.indices.len() / 3),
                    start.elapsed().as_secs_f32()
                );
                let h = tree.height;
                let cam = Camera::look([0., 1.7, h * 1.9], [0., h * 0.5, 0.], 40.);
                for (row, leaves) in [true, false].into_iter().enumerate() {
                    let picture = draw(&whole(&tree, leaves), &cam, side, side, 2, Show::Lit, &Light::default());
                    sheet.paste(&over(&picture, [0.62, 0.70, 0.78]), [i * side, row * side]);
                }
            }
            let path = format!("{out}/{}.png", species.name);
            sheet.save(&path);
            println!("{path}");
        }
        Some("herbs") => {
            let sheet = herbs::atlas();
            sheet.save(&format!("{out}/herbs-atlas.png"));
            let pick = args.get(1).filter(|a| !a.starts_with("--"));
            let chosen: Vec<_> = herbs::PLANTS.iter().filter(|p| pick.is_none_or(|n| n.split(',').any(|n| n == p.name))).collect();
            let side = 480;
            let columns = chosen.len().min(5);
            let mut page = Picture::new(side * columns, side * chosen.len().div_ceil(columns));
            for (i, p) in chosen.iter().enumerate() {
                let mesh = Mesh { picture: Some(0), thin: 0.4, ..(p.build)(0).mesh };
                let (low, high) = mesh.corners.iter().fold((f32::MAX, 0f32), |(l, h), c| (l.min(c.at[1]), h.max(c.at[1])));
                let wide = mesh.corners.iter().map(|c| c.at[0].hypot(c.at[2])).fold(0., f32::max);
                println!("{}: 키 {high:.2} (밑 {low:.2}), 반지름 {wide:.2}, 삼각형 {}", p.name, mesh.faces.len());
                let scene = Scene { meshes: vec![mesh], pictures: vec![sheet.clone()] };
                let far = high.max(wide * 1.7);
                let cam = Camera::look([0., high * 0.5 + far * 0.6, far * 1.75], [0., high * 0.46, 0.], 34.);
                let light = Light { toward: unit([-0.2, 1., 0.45]), sun: [1.1; 3], sky: [1.15; 3], ground: [0.55; 3] };
                let shot = over(&draw(&scene, &cam, side, side, 4, Show::Lit, &light), hex(0xc9cacb));
                page.paste(&shot, [i % columns * side, i / columns * side]);
            }
            page.save(&format!("{out}/herbs.png"));
        }
        Some("bake-herbs") => {
            let root = format!("{}/..", env!("CARGO_MANIFEST_DIR"));
            herbs::atlas().save(&format!("{root}/assets/art/flora-herbs.png"));
            let models: Vec<_> = herbs::PLANTS.iter().flat_map(|p| (0..p.kinds).map(|k| (format!("{}-{k}", p.name), (p.build)(k).mesh))).collect();
            let data = bake::pack(&models);
            println!("모형 {}개, {} KB", models.len(), data.len() / 1024);
            std::fs::write(format!("{root}/metal/src/port/data/flora-herbs.bin"), data).unwrap();
        }
        _ => println!("쓰는 법: seoul-flora look <수종> [--seeds 1,2,3] [--out 폴더] [/경로=값 …]"),
    }
}
