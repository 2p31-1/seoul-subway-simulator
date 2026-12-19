//! 같은 색·깊이 그림을 넣었을 때 Chrome의 후처리와 같은 화소가 나오는지 본다.
//! 자료는 `node scripts/parity/film.mjs <폴더>`가 만든다.
use super::{Film, Frame, HDR};
use crate::{gpu::DEPTH, scene::Renderer};
use serde::Deserialize;
use std::{fs, path::Path};
use wgpu as g;
use wgpu::util::DeviceExt;

#[derive(Deserialize)]
struct Case {
    size: [u32; 2],
    high: bool,
    exposure: f64,
    daylight: f64,
    near: f64,
    far: f64,
}

/// 그림을 본 화면의 색과 깊이에 화소 그대로 옮긴다.
fn paint(film: &Film, device: &g::Device, queue: &g::Queue, encoder: &mut g::CommandEncoder, half: &[u8], depth: &[u8]) {
    let [width, height] = film.size;
    let texture = |format, data| {
        let desc = g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: g::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        };
        device.create_texture_with_data(queue, &desc, Default::default(), data).create_view(&Default::default())
    };
    let (image, range) = (texture(HDR, half), texture(g::TextureFormat::R32Float, depth));
    let module = device.create_shader_module(g::ShaderModuleDescriptor {
        label: None,
        source: g::ShaderSource::Wgsl(
            "@group(0) @binding(0) var image: texture_2d<f32>;
            @group(0) @binding(1) var range: texture_2d<f32>;
            struct Out { @location(0) colour: vec4f, @builtin(frag_depth) depth: f32 };
            @vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
            }
            @fragment fn paint(@builtin(position) at: vec4f) -> Out {
                let p = vec2u(at.xy);
                return Out(textureLoad(image, p, 0), textureLoad(range, p, 0).x);
            }"
            .into(),
        ),
    });
    let pipeline = device.create_render_pipeline(&g::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: g::VertexState { module: &module, entry_point: None, buffers: &[], compilation_options: Default::default() },
        primitive: Default::default(),
        depth_stencil: Some(g::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(g::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: g::MultisampleState { count: film.samples, ..Default::default() },
        fragment: Some(g::FragmentState {
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            targets: &[Some(HDR.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let entry = |binding, view| g::BindGroupEntry { binding, resource: g::BindingResource::TextureView(view) };
    let group = device.create_bind_group(&g::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[entry(0, &image), entry(1, &range)],
    });
    let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
        color_attachments: &[Some(g::RenderPassColorAttachment {
            view: &film.colour,
            depth_slice: None,
            resolve_target: (film.samples > 1).then_some(&film.scene),
            ops: g::Operations::default(),
        })],
        depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
            view: &film.depth,
            depth_ops: Some(g::Operations { load: g::LoadOp::Clear(1.), store: g::StoreOp::Store }),
            stencil_ops: None,
        }),
        ..Default::default()
    });
    pass.set_pipeline(&pipeline);
    pass.set_bind_group(0, &group, &[]);
    pass.draw(0..3, 0..1);
}

#[test]
#[ignore = "FILM_CASES 폴더와 GPU가 필요하다"]
fn film_same_as_chrome() {
    let folder = std::env::var("FILM_CASES").expect("FILM_CASES=<scripts/parity/film.mjs가 만든 폴더>");
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../public").into()).unwrap();
    let mut names: Vec<_> = fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    names.sort();
    assert!(!names.is_empty());
    let mut wrong = vec![];
    for file in names {
        let read = |kind: &str| fs::read(Path::new(&file).with_extension(kind)).unwrap();
        let case: Case = serde_json::from_slice(&read("json")).unwrap();
        let gpu = &mut renderer.gpu;
        let film = Film::new(&gpu.device, case.size, case.size, if case.high { 4 } else { 1 });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        paint(&film, &gpu.device, &gpu.queue, &mut encoder, &read("half"), &read("depth"));
        let frame = Frame { exposure: case.exposure, daylight: case.daylight, high: case.high, size: case.size, quality: String::new() };
        film.develop(gpu, &mut encoder, &frame, case.near, case.far);
        gpu.queue.submit([encoder.finish()]);
        // `read`는 위 줄부터 주므로 웹의 그림을 뒤집는다.
        let ours = renderer.read(&film.output, 4);
        let web: Vec<u8> = read("rgba").chunks_exact(case.size[0] as usize * 4).rev().flatten().copied().collect();
        assert_eq!(ours.len(), web.len());
        let mut count = [0usize; 256];
        for (a, b) in ours.as_chunks::<4>().0.iter().zip(web.as_chunks::<4>().0) {
            count[(0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap() as usize] += 1;
        }
        let most = count.iter().rposition(|n| *n > 0).unwrap();
        let name = file.file_stem().unwrap().to_string_lossy();
        let total: usize = count.iter().sum();
        println!("{name}: 화소 {total}, 다른 화소 {}, 2단계 이상 {}, 최대 {most}", total - count[0], count[2..].iter().sum::<usize>());
        if most > 1 {
            wrong.push(name.into_owned());
        }
    }
    assert!(wrong.is_empty(), "Chrome과 다름: {wrong:?}");
}
