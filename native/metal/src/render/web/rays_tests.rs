//! 가속 구조에 담을 것을 고르는 규칙과, GPU에서 실제로 쏘는 시험.
use super::{super::scene::COMMON, *};
use crate::texture::from_half;

fn found(id: u32, away: f64) -> Found {
    Found { key: (id, 0, 3), away, place: [0.; 12], paint: Paint::default() }
}

#[test]
fn places_are_rows_seen_from_the_eye() {
    // 세계의 먼 곳에서도 cm가 남는다.
    let world = DMat4::from_cols_array(&[1., 2., 3., 0., 4., 5., 6., 0., 7., 8., 9., 0., 20_000.01, 5., -30_000.02, 1.]);
    let got = rows(&world, DVec3::new(20_000., 4., -30_000.));
    let want = [1., 4., 7., 0.01, 2., 5., 8., 1., 3., 6., 9., -0.02];
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-5), "{got:?}");
}

#[test]
fn an_instance_is_a_matrix_of_columns() {
    let p: Placed = [1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 11., 12., 0., 0., 0.];
    let p = spots(&[p]).next().unwrap();
    assert_eq!(placed(&p).transform_point3(DVec3::ZERO), DVec3::new(10., 11., 12.));
    assert_eq!(placed(&p).transform_vector3(DVec3::X), DVec3::new(1., 2., 3.));
}

#[test]
fn the_gap_grows_with_the_scale() {
    let m = DMat4::from_translation(DVec3::X * 10.) * DMat4::from_scale(DVec3::new(1., 3., 1.));
    assert!((gap(DVec3::ZERO, &m, [0., 0., 0., 2.]) - 4.).abs() < 1e-9);
    assert_eq!(gap(DVec3::X * 9., &m, [0., 0., 0., 2.]), 0.);
}

#[test]
fn the_nearest_things_stay() {
    let mut list: Vec<_> = (0..MOST as u32 + 10).rev().map(|k| found(k, f64::from(k))).collect();
    nearest(&mut list);
    assert_eq!((list.len(), list[0].key.0, list[MOST - 1].key.0), (MOST, 0, MOST as u32 - 1));
}

fn light(body: u64) -> Weight {
    Weight { body, scratch: 0 }
}

#[test]
fn building_stays_within_the_memory_and_the_frame() {
    let big = TRIANGLES * 3;
    // 큰 것도 혼자라면 만든다. 다음 것은 다음 프레임으로 미룬다.
    let (one, two) = ((1, 0, big * 2), (2, 0, 3));
    let list = [(one, 1., light(10)), (two, 2., light(10))];
    assert_eq!(plan(&list, &[], 100, 0), Plan { build: vec![one], drop: vec![], later: true });
    // 하나의 한도를 넘는 것과 어떻게 해도 들어가지 않는 것은 건너뛰고 작은 것을 마저 담는다.
    let list = [((1, 0, 3), 1., light(ONE + 1)), ((2, 0, 3), 2., light(200)), ((3, 0, 3), 3., light(100))];
    assert_eq!(plan(&list, &[], 100, 0), Plan { build: vec![(3, 0, 3)], ..Default::default() });
    assert_eq!(plan(&[(two, 0., Weight { body: u64::MAX, scratch: 9 })], &[], 100, 0), Plan::default());
}

#[test]
fn scratch_counts_until_it_comes_back() {
    let list = [((1, 0, 3), 1., Weight { body: 40, scratch: 40 }), ((2, 0, 3), 2., light(50)), ((3, 0, 3), 3., light(5))];
    // 둘째는 첫째의 임시 버퍼가 돌아오면 들어간다. 그동안 더 먼 셋째가 자리를 채우지 않는다.
    assert_eq!(plan(&list, &[], 100, 0), Plan { build: vec![(1, 0, 3)], drop: vec![], later: true });
    assert_eq!(plan(&list[1..], &[], 60, 0).build, [(2, 0, 3), (3, 0, 3)]);
}

#[test]
fn the_farthest_give_way_to_the_near() {
    let held = [((9, 0, 3), f64::INFINITY, 30), ((8, 0, 3), 20., 30), ((7, 0, 3), 6., 30)];
    let near = |body| [((1, 0, 3), 5., light(body))];
    assert_eq!(plan(&near(50), &held, 0, 0), Plan { build: vec![], drop: vec![(9, 0, 3), (8, 0, 3)], later: true });
    // 돌아올 것으로 넉넉하면 버리지 않고 기다린다.
    assert_eq!(plan(&near(50), &held, 0, 50), Plan { later: true, ..Default::default() });
    // 거리가 비슷한 것은 내주지 않고, 다 비워도 모자라면 아무것도 버리지 않는다.
    assert_eq!(plan(&near(80), &held, 0, 0), Plan::default());
    // 만들 것이 없어도 넘친 만큼은 비운다.
    assert_eq!(plan(&[], &held, -40, 0).drop, [(9, 0, 3), (8, 0, 3)]);
}

#[test]
fn a_nudged_picture_is_seen_from_the_same_place() {
    use crate::motion::nudged;
    let (at, size) = (DVec3::new(0.3, -0.2, -4.), [640, 360]);
    let straight = DMat4::perspective_rh_gl(1., 16. / 9., 0.1, 100.);
    for nudge in [[0.; 2], [0.4, -0.3]] {
        let p = nudged(&straight, nudge, size);
        let clip = p * at.extend(1.);
        // 셰이더의 `place`와 같은 셈이다.
        let back = |k: usize| (clip[k] / clip.w + p.z_axis[k]) / p.col(k)[k] * -at.z;
        assert!((back(0) - at.x).abs() < 1e-9 && (back(1) - at.y).abs() < 1e-9, "{nudge:?}");
    }
}

/// 광선을 쓰도록 연 GPU. 하드웨어가 없어도 소프트웨어로 돈다.
fn gpu() -> Gpu {
    let mut desc = g::InstanceDescriptor::new_without_display_handle();
    desc.backends = g::Backends::METAL;
    let adapter = pollster::block_on(g::Instance::new(desc).request_adapter(&Default::default())).unwrap();
    let mut wanted = Renderer::device(&adapter);
    wanted.required_features |= g::Features::EXPERIMENTAL_RAY_QUERY;
    // SAFETY: 시험에서만 쓰는 기기다.
    wanted.experimental_features = unsafe { g::ExperimentalFeatures::enabled() };
    let (device, queue) = pollster::block_on(adapter.request_device(&wanted)).unwrap();
    Gpu::new(device, queue)
}

/// 삼각형 하나의 바이트를 적는다. [`ALL`]을 정하는 근거다.
#[test]
#[ignore = "GPU가 필요하다"]
fn a_structure_is_weighed_before_it_is_made() {
    let gpu = gpu();
    let mut last = 0;
    for triangles in [12, 1_000, 10_000, 100_000] {
        let size = g::BlasTriangleGeometrySizeDescriptor {
            vertex_format: g::VertexFormat::Float32x3,
            vertex_count: triangles * 2,
            index_format: Some(g::IndexFormat::Uint32),
            index_count: Some(triangles * 3),
            flags: g::AccelerationStructureGeometryFlags::OPAQUE,
        };
        let Weight { body, scratch } = weigh(&gpu.device, &size, COMMON.stride).unwrap();
        println!("삼각형 {triangles}개 {body}바이트, 하나에 {:.0}, 임시 {scratch}바이트", body as f64 / f64::from(triangles));
        assert!(body > last && scratch > 0);
        last = body;
    }
    println!("위 단계 {:?}, 늘 드는 것 {}바이트", weigh_top(&gpu.device).unwrap(), top(&gpu.device));
}

/// 2 m 앞의 벽을 보고, 화면에는 보이지 않는 바닥이 벽 아래에 닿아 있다.
#[test]
#[ignore = "GPU가 필요하다"]
fn a_floor_shades_the_foot_of_a_wall() {
    const N: u32 = 64;
    let mut gpu = gpu();
    let mut vertices = vec![];
    for [x, z] in [[-5f32, 0.], [5., 0.], [5., -2.], [-5., -2.]] {
        vertices.extend([x, -0.5, z, 0., 1., 0., 0., 0., 1., 1., 1.]);
    }
    let buffer = |data: &[u8], usage| gpu.device.create_buffer_init(&g::util::BufferInitDescriptor { label: None, contents: data, usage: usage | g::BufferUsages::BLAS_INPUT });
    let indices = [0u32, 1, 2, 0, 2, 3];
    let shape = Geometry {
        woven: buffer(bytemuck::cast_slice(&vertices), g::BufferUsages::VERTEX),
        layout: &COMMON,
        base: 0,
        attributes: Default::default(),
        streams: Default::default(),
        index: Some(crate::scene::Indices { buffer: buffer(bytemuck::cast_slice(&indices), g::BufferUsages::INDEX), format: g::IndexFormat::Uint32, first: 0, count: 6 }),
        vertices: 4,
        range: (0, None),
        instances: None,
        sphere: None,
        morph: None,
    };
    let mut geometry = Map::default();
    geometry.insert(NATIVE, shape);
    let texture = |format, usage| {
        gpu.device.create_texture(&g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width: N, height: N, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: usage | g::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    };
    let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(N * 4), rows_per_image: None };
    let (near, far, z) = (0.1, 100., 2.);
    let depth = texture(g::TextureFormat::R32Float, g::TextureUsages::COPY_DST);
    let wall = vec![(far * (z - near) / (z * (far - near))) as f32; (N * N) as usize];
    gpu.queue.write_texture(depth.as_image_copy(), bytemuck::cast_slice(&wall), layout, depth.size());
    let shade = texture(SHADE, g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC);
    let view = shade.create_view(&Default::default());

    let mut rays = Rays::new(&gpu.device, &gpu.gate, Recalled::default());
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let clear = |color| g::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: g::Operations { load: g::LoadOp::Clear(color), store: g::StoreOp::Store } };
    encoder.begin_render_pass(&g::RenderPassDescriptor { color_attachments: &[Some(clear(g::Color::WHITE))], ..Default::default() });
    let list = vec![Found { key: (NATIVE, 0, 6), away: 0., place: rows(&DMat4::IDENTITY, DVec3::ZERO), paint: Paint::default() }];
    assert_eq!(rays.fill(&gpu, &mut encoder, list, &geometry, [N; 2], true), Ok(true));
    assert!(rays.settled() && rays.bytes([N; 2]) < ALL);
    let lens = Lens { view: DMat4::IDENTITY, projection: DMat4::from_scale(DVec3::new(2., 2., 1.)), near, far };
    rays.draw(&mut gpu, &mut encoder, &depth.create_view(&Default::default()), &view, [N; 2], &lens);
    let read = gpu.device.create_buffer(&g::BufferDescriptor { label: None, size: u64::from(N * N * 4), usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ, mapped_at_creation: false });
    encoder.copy_texture_to_buffer(shade.as_image_copy(), g::TexelCopyBufferInfo { buffer: &read, layout }, shade.size());
    gpu.gate.submit(&gpu.queue, encoder);
    read.slice(..).map_async(g::MapMode::Read, |r| r.unwrap());
    gpu.device.poll(g::PollType::wait_indefinitely()).unwrap();
    let data = read.slice(..).get_mapped_range().unwrap();
    let at = |row: u32, k: usize| {
        let from = ((row * N + N / 2) * 4) as usize + k * 2;
        from_half(u16::from_le_bytes([data[from], data[from + 1]]))
    };
    // 화면의 세로는 2 m고 0행이 아래쪽이다. 바닥은 벽의 16행에 닿는다.
    let (foot, top) = (at(18, 0), at(60, 0));
    assert!(foot < 0.85, "벽 아래 {foot}");
    assert!(top > 0.98, "벽 위 {top}");
    assert!((at(18, 1) - 1.).abs() < 1e-3, "거리는 그대로 남는다");

    // 장면을 비우면 그리지 않아도 놓고, 다음 장면에서 다시 만든다.
    rays.leave(&gpu.device);
    assert!(rays.solids.is_empty() && rays.filled == 0 && rays.due() > 0 && !rays.settled());
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let list = vec![Found { key: (NATIVE, 0, 6), away: 0., place: rows(&DMat4::IDENTITY, DVec3::ZERO), paint: Paint::default() }];
    assert_eq!(rays.fill(&gpu, &mut encoder, list, &geometry, [N; 2], true), Ok(true));
    assert_eq!((rays.solids.len(), rays.due()), (1, 0));
}

/// 유리가 눈 뒤의 붉은 벽을 비춘다. 벽은 화면에 없으므로 평균색으로 보이고, 광선이 없으면 아무것도 비치지 않는다.
#[test]
#[ignore = "GPU가 필요하다"]
fn a_pane_mirrors_the_wall_behind_the_eye() {
    use crate::{film::HDR, gloss::Gloss};
    const N: u32 = 64;
    let opened = gpu();
    let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets");
    let mut renderer = Renderer::new(opened.device.clone(), opened.queue.clone(), assets.into());
    let (device, queue) = (renderer.gpu.device.clone(), renderer.gpu.queue.clone());
    let buffer = |data: &[u8], usage: g::BufferUsages| device.create_buffer_init(&g::util::BufferInitDescriptor { label: None, contents: data, usage: usage | g::BufferUsages::BLAS_INPUT });
    let mut vertices = vec![];
    for [x, y] in [[-9f32, -9.], [9., -9.], [9., 9.], [-9., 9.]] {
        vertices.extend([x, y, 3., 0., 0., -1., 0., 0., 1., 0., 0.]);
    }
    let shape = Geometry {
        woven: buffer(bytemuck::cast_slice(&vertices), g::BufferUsages::VERTEX),
        layout: &COMMON,
        base: 0,
        attributes: Default::default(),
        streams: Default::default(),
        index: Some(crate::scene::Indices { buffer: buffer(bytemuck::cast_slice(&[0u32, 1, 2, 0, 2, 3]), g::BufferUsages::INDEX), format: g::IndexFormat::Uint32, first: 0, count: 6 }),
        vertices: 4,
        range: (0, None),
        instances: None,
        sphere: None,
        morph: None,
    };
    renderer.geometry.insert(NATIVE, shape);
    let make = |format, size: [u32; 3], data: &[u8]| {
        device.create_texture_with_data(
            &queue,
            &g::TextureDescriptor {
                label: None,
                size: g::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format,
                usage: g::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            Default::default(),
            data,
        )
    };
    // 2 m 앞에 화면을 가득 채운 검은 유리가 있다. 알파 0은 광택 1이다.
    let (near, far, z) = (0.1, 100., 2.);
    let pane = vec![(far * (z - near) / (z * (far - near))) as f32; (N * N) as usize];
    let depth = make(g::TextureFormat::R32Float, [N, N, 1], bytemuck::cast_slice(&pane)).create_view(&Default::default());
    let scene = make(HDR, [N, N, 1], &vec![0; (N * N * 8) as usize]).create_view(&Default::default());
    let white = make(g::TextureFormat::Rgba8Unorm, [1, 1, 6], &[255; 24]);
    let sky = white.create_view(&g::TextureViewDescriptor { dimension: Some(g::TextureViewDimension::Cube), ..Default::default() });

    let mut rays = Rays::new(&device, &renderer.gpu.gate, Recalled::default());
    let paint = Paint::known([1.; 3]);
    let list = vec![Found { key: (NATIVE, 0, 6), away: 0., place: rows(&DMat4::IDENTITY, DVec3::ZERO), paint }];
    let mut encoder = device.create_command_encoder(&Default::default());
    assert_eq!(rays.fill(&renderer.gpu, &mut encoder, list, &renderer.geometry, [N; 2], true), Ok(true));
    let numbers = mirror::numbers(DVec3::ZERO, &[], [1., 0.], &mut vec![]);
    assert!(!rays.mirror.fill(&renderer, &mut encoder, &rays.painted, &numbers, true));
    let lens = Lens { view: DMat4::IDENTITY, projection: DMat4::perspective_rh_gl(1., 1., near, far), near, far };
    let gloss = Gloss::new(&device, &renderer.gpu.gate, [N; 2], None);
    let mut shot = |mut encoder: g::CommandEncoder, seen: Option<&Seen>| {
        gloss.draw(&mut renderer.gpu, &mut encoder, &scene, &depth, [N; 2], (&lens, None, seen));
        renderer.gpu.gate.submit(&renderer.gpu.queue, encoder);
        let bytes = renderer.read(gloss.scene.texture(), 8);
        let middle = ((N / 2 * N + N / 2) * 8) as usize;
        [0, 2].map(|k| from_half(u16::from_le_bytes([bytes[middle + k], bytes[middle + k + 1]])))
    };
    let seen = rays.seen(&sky);
    let [red, green] = shot(encoder, Some(&seen));
    assert!(red > 0.04 && red < 0.2 && green < 0.005, "{red} {green}");
    assert_eq!(shot(device.create_command_encoder(&Default::default()), None), [0.; 2]);
}
