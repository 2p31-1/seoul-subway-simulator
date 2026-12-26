//! 같은 색·깊이 그림을 넣었을 때 Chrome의 후처리와 같은 화소가 나오는지 본다.
//! 자료는 `node scripts/parity/film.mjs <폴더>`가 만든다.
use super::{Film, Frame, HDR};
use crate::{environment::{Filtered, Filters}, gpu::DEPTH, scene::Renderer, texture::from_half};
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
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let mut names: Vec<_> = fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    names.sort();
    assert!(!names.is_empty());
    let mut wrong = vec![];
    for file in names {
        let read = |kind: &str| fs::read(Path::new(&file).with_extension(kind)).unwrap();
        let case: Case = serde_json::from_slice(&read("json")).unwrap();
        let gpu = &mut renderer.gpu;
        let film = Film::new(&gpu.device, &gpu.gate, case.size, case.size, if case.high { 4 } else { 1 }, None);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        paint(&film, &gpu.device, &gpu.queue, &mut encoder, &read("half"), &read("depth"));
        let frame = Frame { exposure: case.exposure, daylight: case.daylight, contrast: 0., high: case.high, size: case.size, quality: String::new() };
        film.develop(gpu, &mut encoder, &frame, case.near, case.far, None, None);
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

#[derive(Deserialize)]
struct Radiance {
    size: [u32; 2],
    weight: f64,
    yaw: f64,
    cubes: Vec<(String, u32, u32)>,
}

/// 거칠기 단계, 면 순서로 모든 화소를 읽는다.
fn cube(device: &g::Device, queue: &g::Queue, cube: &Filtered) -> Vec<f32> {
    let mut out = vec![];
    for lod in 0..cube.lods {
        let side = cube.size >> lod;
        let stride = (side * 8).next_multiple_of(g::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = device.create_buffer(&g::BufferDescriptor {
            label: None,
            size: u64::from(stride * side * 6),
            usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            g::TexelCopyTextureInfo { mip_level: lod, ..cube.texture.as_image_copy() },
            g::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(stride), rows_per_image: Some(side) },
            },
            g::Extent3d { width: side, height: side, depth_or_array_layers: 6 },
        );
        queue.submit([encoder.finish()]);
        buffer.map_async(g::MapMode::Read, .., |r| r.unwrap());
        device.poll(g::PollType::wait_indefinitely()).unwrap();
        let data = buffer.slice(..).get_mapped_range().unwrap();
        for row in data.chunks_exact(stride as usize) {
            out.extend(row[..side as usize * 8].as_chunks().0.iter().map(|b| from_half(u16::from_le_bytes(*b))));
        }
    }
    out
}

/// `PMREMGenerator`로 거른 환경맵과 `Film.blendProbe`로 섞은 것.
#[test]
#[ignore = "FILM_CASES 폴더와 GPU가 필요하다"]
fn film_radiance_same_as_chrome() {
    let folder = std::env::var("FILM_CASES").expect("FILM_CASES=<scripts/parity/film.mjs가 만든 폴더>");
    let read = |kind: &str| fs::read(Path::new(&folder).join("radiance").with_extension(kind)).unwrap();
    let set: Radiance = serde_json::from_slice(&read("set")).unwrap();
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let gpu = &mut renderer.gpu;
    let mut filters = Filters::new(&gpu.device);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let [width, height] = set.size;
    let images = read("half");
    let [base, station] = [0, 1].map(|k| {
        let desc = g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: HDR,
            usage: g::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        };
        let data = images.chunks_exact(images.len() / 2).nth(k).unwrap();
        let image = gpu.device.create_texture_with_data(&gpu.queue, &desc, Default::default(), data);
        filters.panorama(gpu, &mut encoder, &image.create_view(&Default::default()), width)
    });
    let mixed = filters.blend(gpu, &mut encoder, &base, &station, set.weight, set.yaw);
    gpu.queue.submit([encoder.finish()]);
    let web = read("f32");
    let mut web = web.as_chunks().0.iter().map(|b| f32::from_le_bytes(*b));
    let mut worst = 0f32;
    for ((name, size, lods), ours) in set.cubes.iter().zip([&base, &station, &mixed]) {
        assert_eq!((ours.size, ours.lods), (*size, *lods), "{name}");
        let ours = cube(&gpu.device, &gpu.queue, ours);
        let mut at = 0;
        for lod in 0..*lods {
            let n = ((size >> lod) * (size >> lod) * 4) as usize;
            for face in 0..6 {
                // 절댓값이 작은 화소는 0.01을 기준으로 잰다.
                let (mut off, mut most) = (0, 0f32);
                for a in &ours[at..at + n] {
                    let b = web.next().unwrap();
                    let d = (a - b).abs() / b.abs().max(0.01);
                    off += usize::from(d > 0.002);
                    most = most.max(d);
                }
                at += n;
                worst = worst.max(most);
                if off > 0 {
                    println!("{name} 단계 {lod} 면 {face}: 0.2% 넘게 다른 값 {off}/{n}, 최대 {:.3}%", most * 100.);
                }
            }
        }
        println!("{name}: 여기까지 최대 차이 {:.4}%", worst * 100.);
    }
    assert!(web.next().is_none());
    assert!(worst < 0.01, "Chrome과 {:.2}% 다름", worst * 100.);
}

/// 앱이 화면에 없으면 셰이더와 필터가 기다리고, 돌아오면 이어서 끝난다.
#[test]
#[ignore = "GPU가 필요하다"]
fn nothing_is_compiled_or_sent_while_the_gate_is_closed() {
    use crate::warm::{Origin, Warmer, order};
    use std::{sync::mpsc::channel, thread, time::Duration};
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let gpu = &mut renderer.gpu;
    let gate = gpu.gate.clone();
    let warmer = Warmer::default();
    let [mut first, _] = order(Origin::Native, false);
    first.truncate(3);
    gate.close();
    warmer.start(&gpu.device, &gate, &gpu.memo, [first, vec![]]);
    let (send, done) = channel();
    let waits = Duration::from_millis(1500);
    thread::scope(|s| {
        let film = send.clone();
        let (device, shared) = (gpu.device.clone(), gate.clone());
        s.spawn(move || {
            Film::new(&device, &shared, [64, 64], [32, 32], 4, None);
            film.send("film").unwrap();
        });
        s.spawn(move || {
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            gpu.turn(&mut encoder);
            send.send("turn").unwrap();
        });
        let early = done.recv_timeout(waits);
        let left = warmer.left();
        // 실패해도 스레드가 끝나도록 문부터 연다.
        gate.open();
        assert!(early.is_err(), "{early:?}");
        assert!(left > 0);
        for _ in 0..2 {
            done.recv_timeout(Duration::from_secs(60)).unwrap();
        }
    });
    for _ in 0..600 {
        if warmer.left() == 0 {
            return;
        }
        thread::sleep(Duration::from_millis(100));
    }
    panic!("{}개가 남았습니다.", warmer.left());
}
