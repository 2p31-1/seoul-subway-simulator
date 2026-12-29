use super::*;
use crate::{scene::Renderer, texture};
use glam::{DVec3, DVec4};

fn lens(eye: DVec3, yaw: f64) -> Lens {
    let world = DMat4::from_translation(eye) * DMat4::from_rotation_y(yaw);
    Lens { view: world.inverse(), projection: DMat4::perspective_rh_gl(1.1, 0.46, 0.1, 3000.), near: 0.1, far: 3000. }
}

/// 화면의 자리(-1~1).
fn seen(l: &Lens, p: DVec3) -> DVec4 {
    let c = l.projection * l.view * p.extend(1.);
    c / c.w
}

#[test]
fn a_still_point_is_found_where_it_was() {
    // 원점에서 60 km 떨어진 곳에서도 f32로 넘긴 뒤 화소의 백분의 일 안에 든다.
    let home = DVec3::new(60_000., 12., -41_000.);
    let (was, now) = (lens(home, 0.02), lens(home + DVec3::new(0.3, 0.01, -1.2), 0.0));
    let [back, past, sky] = paths(&now, &was).map(|m| m.as_mat4());
    for p in [DVec3::new(1., -1., -6.), DVec3::new(-9., 4., -80.), DVec3::new(30., 20., -900.)] {
        let (here, there) = (seen(&now, home + p), seen(&was, home + p));
        let found = past * here.as_vec4();
        assert!(((found / found.w).as_dvec4() - there).truncate().truncate().length() * 1300. < 0.01, "{p}");
        let near = back * (now.view * (home + p).extend(1.)).as_vec4();
        assert!(((near / near.w).as_dvec4() - there).truncate().truncate().length() * 1300. < 0.01, "{p}");
    }
    // 하늘은 돌기만 하고 옮겨지지 않는다.
    let far = DVec3::new(0.2, 0.3, -1.) * 1e9;
    let found = sky * DVec4::new(seen(&now, now.view.inverse().w_axis.truncate() + far).x, seen(&now, now.view.inverse().w_axis.truncate() + far).y, 1., 1.).as_vec4();
    let there = seen(&was, was.view.inverse().w_axis.truncate() + far);
    assert!(((found / found.w).as_dvec4() - there).truncate().truncate().length() * 1300. < 0.01);
}

/// 멈춘 시점에서 그림만 밀면 움직임이 없고, 움직인 시점에서는 밀지 않은 만큼이 나온다.
#[test]
fn the_nudge_of_a_picture_is_not_a_motion() {
    let size = [860u32, 1864];
    let place = |c: DVec4| [(c.x / c.w * 0.5 + 0.5) * f64::from(size[0]), (c.y / c.w * 0.5 + 0.5) * f64::from(size[1])];
    let home = DVec3::new(60_000., 12., -41_000.);
    let now = lens(home, 0.);
    for was in [now, lens(home + DVec3::new(0.1, 0., -0.4), 0.01)] {
        for nudge in [[0., 0.], [0.31, -0.44], [-0.5, 0.25]] {
            let shaken = Lens { projection: nudged(&now.projection, nudge, size), ..now };
            let [_, past, sky] = paths(&shaken, &was).map(|m| m.as_mat4());
            for p in [DVec3::new(1., -1., -6.), DVec3::new(-9., 4., -80.), DVec3::new(30., 20., -900.)] {
                let (plain, here) = (place(seen(&now, home + p)), place(seen(&shaken, home + p)));
                // 그림이 화소 수만큼 밀린다.
                assert!((0..2).all(|k| (here[k] - plain[k] - nudge[k]).abs() < 1e-6), "{p}");
                // 셰이더의 `still`과 같은 셈이다.
                let there = place((past * seen(&shaken, home + p).as_vec4()).as_dvec4());
                let want = place(seen(&was, home + p));
                for k in 0..2 {
                    let got = there[k] - here[k] + nudge[k];
                    assert!((got - (want[k] - plain[k])).abs() < 0.02, "{p} {nudge:?}: {got}");
                }
            }
            let far = place((sky * DVec4::new(0.2, 0.3, 1., 1.).as_vec4()).as_dvec4());
            if was.view == now.view {
                let here = place(DVec4::new(0.2, 0.3, 1., 1.));
                assert!((0..2).all(|k| (far[k] - here[k] + nudge[k]).abs() < 0.02));
            }
        }
    }
}

#[test]
fn only_a_jump_of_the_eye_is_a_cut() {
    let home = DVec3::new(500., 2., 0.);
    let at = lens(home, 0.);
    assert!(!cuts(&at, &at));
    // 시속 300 km를 초당 10장으로, 그리고 한 장에 20도를 돌아본다.
    assert!(!cuts(&lens(home + DVec3::Z * 8.4, 0.35), &at));
    assert!(cuts(&lens(home + DVec3::X * 40., 0.), &at));
    assert!(cuts(&lens(home, 2.), &at));
    let zoomed = Lens { projection: DMat4::perspective_rh_gl(0.5, 0.46, 0.1, 3000.), ..at };
    assert!(cuts(&zoomed, &at));
}

#[test]
fn people_keep_their_places_when_the_row_shifts() {
    let run = |from, to, count| Run { from, to, count };
    assert_eq!(pair(&[1, 2, 3], &[1, 2, 3]), [run(Some(0), 0, 3)]);
    // 앞에 새 사람이 오고 가운데가 나갔다.
    assert_eq!(pair(&[1, 2, 3, 4], &[9, 8, 1, 3, 4]), [run(None, 0, 2), run(Some(0), 2, 1), run(Some(2), 3, 2)]);
    assert_eq!(pair(&[], &[5, 6]), [run(None, 0, 2)]);
    assert!(pair(&[1], &[]).is_empty());
}

#[test]
fn a_door_is_known_by_the_values_of_its_car() {
    let mut values = Values::new();
    assert_eq!(Rail::of(&values), None);
    values.insert("railDoors".into(), vec![0.4, 0.]);
    values.insert("railMotion".into(), vec![1., 2., 3., 4.]);
    values.insert("railSize".into(), vec![1.5, 2.5, 9.75, 0.]);
    values.insert("railPlug".into(), vec![0.6]);
    assert_eq!(Rail::of(&values), Some(Rail { doors: [0.4, 0.], sway: [1., 2., 3.], height: 2.5, plug: 0.6 }));
}

/// 고칠 때마다 앞 장의 정점이 바로 앞 장의 것과 같다. 고치지 않은 장이 끼어도, 한 장에 두 번 고쳐도 같다.
#[test]
fn bent_vertices_stay_one_picture_behind() {
    let (mut now, mut old) = (vec![0u32; 12], vec![9u32; 12]);
    let mut spans = Spans { last: vec![[0, 12]], now: vec![] };
    let frames: [&[Span]; 7] = [&[[2, 3]], &[[2, 3], [7, 2]], &[], &[[7, 2]], &[[0, 4], [2, 3], [2, 3]], &[], &[[10, 2]]];
    for (k, writes) in frames.into_iter().enumerate() {
        let before = now.clone();
        for (n, span) in writes.iter().enumerate() {
            for [at, size] in spans.touch(*span) {
                let part = at as usize..(at + size) as usize;
                old[part.clone()].copy_from_slice(&now[part]);
            }
            now[span[0] as usize..(span[0] + span[1]) as usize].fill((k * 10 + n + 1) as u32);
        }
        assert_eq!(spans.now.is_empty(), writes.is_empty());
        assert!(writes.is_empty() || old == before, "{k}: {old:?} {before:?}");
        spans.turn();
    }
}

/// 앞으로 간 시점에서 벽의 화소가 앞 장의 자리를 가리킨다. 옆으로 움직인 판은 제 움직임을 더한다.
#[test]
#[ignore = "GPU가 필요하다"]
fn a_wall_and_a_moving_board_point_back() {
    let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let (device, queue) = (&renderer.gpu.device, &renderer.gpu.queue);
    let size = [92u32, 200];
    // 눈앞 10 m의 벽.
    let (was, now) = (lens(DVec3::ZERO, 0.), lens(DVec3::new(0.1, 0.2, -0.5), 0.));
    let deep = (seen(&now, DVec3::new(0.1, 0.2, -10.5)).z * 0.5 + 0.5) as f32;
    let depth = device.create_texture_with_data(
        queue,
        &g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: g::TextureFormat::R32Float,
            usage: g::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        g::util::TextureDataOrder::LayerMajor,
        bytemuck::cast_slice(&vec![deep; (size[0] * size[1]) as usize]),
    );
    let view = depth.create_view(&Default::default());
    // 화면의 오른쪽 반을 덮는 판. 앞 장보다 0.3 m 위에 있다.
    let corners: Vec<[f32; 11]> = [[0., -20.], [20., -20.], [0., 20.], [0., 20.], [20., -20.], [20., 20.]]
        .map(|[x, y]| [x, y, 0., 0., 0., 0., 0., 0., 0., 0., 0.])
        .to_vec();
    let vertices = device.create_buffer_init(&g::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&corners), usage: g::BufferUsages::VERTEX });
    let place = |y: f64| DMat4::from_translation(DVec3::new(0.1, 0.2 + y, -10.5));
    let board = Mover {
        vertices,
        bent: None,
        stride: 44,
        base: 0,
        index: None,
        placed: None,
        rider: None,
        rail: None,
        world: [place(0.), place(-0.3)],
        named: false,
        runs: vec![[(0, 6), (0, 1)]],
    };
    // 같은 만큼을 정점으로 고쳐 쓴 판.
    let coach = |lift: f32| {
        let woven: Vec<[f32; 10]> = corners.iter().map(|c| [c[0], c[1] + lift, 0., 0., 0., 0., 0., 0., 0., 0.]).collect();
        device.create_buffer_init(&g::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&woven), usage: g::BufferUsages::VERTEX })
    };
    let bent = Mover {
        vertices: coach(0.),
        bent: Some(coach(-0.3)),
        stride: 40,
        base: 0,
        index: None,
        placed: None,
        rider: None,
        rail: None,
        world: [place(0.); 2],
        named: false,
        runs: vec![[(0, 6), (0, 1)]],
    };
    for board in [board, bent] {
        let mut moves = Moves::default();
        let gate = Gate::default();
        let mut encoder = device.create_command_encoder(&Default::default());
        moves.draw(device, &gate, None, &mut encoder, &view, size, &was, [0.; 2]);
        assert!(moves.cut);
        moves.list = vec![board];
        moves.draw(device, &gate, None, &mut encoder, &view, size, &now, [0.; 2]);
        assert!(!moves.cut);
        queue.submit([encoder.finish()]);
        // `read`는 위에서 아래로 읽고, 자료의 0행은 아래쪽이다.
        let bytes = renderer.read(moves.texture().unwrap(), 4);
        let half = |b: &[u8]| f64::from(texture::from_half(u16::from_le_bytes([b[0], b[1]])));
        for (x, y, lift) in [(20u32, 60u32, 0.), (70, 150, 0.3)] {
            let i = (((size[1] - 1 - y) * size[0] + x) * 4) as usize;
            let got = [half(&bytes[i..]), half(&bytes[i + 2..])];
            let [w, h] = size.map(f64::from);
            let flat = [(f64::from(x) + 0.5) / w * 2. - 1., (f64::from(y) + 0.5) / h * 2. - 1.];
            let p = &now.projection;
            let there = DVec3::new(0.1 + flat[0] * 10. / p.x_axis.x, 0.2 + flat[1] * 10. / p.y_axis.y - lift, -10.5);
            let old = seen(&was, there);
            let want = [(old.x - flat[0]) * 0.5 * w, (old.y - flat[1]) * 0.5 * h];
            assert!((got[0] - want[0]).abs() < 0.02 && (got[1] - want[1]).abs() < 0.02, "{x} {y}: {got:?} {want:?}");
        }
        // 시점을 바꾸면 가까워도 잇지 않는다.
        let mut encoder = device.create_command_encoder(&Default::default());
        moves.forget();
        moves.draw(device, &gate, None, &mut encoder, &view, size, &now, [0.; 2]);
        assert!(moves.cut);
    }
}

/// 눈과 함께 움직이는 판은 가장자리까지 움직임이 없다. 네 표본의 깊이에서 첫 표본만 남기므로, 그 자리를 맞추지 않으면
/// 가장자리의 화소가 땅에 서 있는 것의 벡터를 받는다.
#[test]
#[ignore = "GPU가 필요하다"]
fn the_edge_of_what_rides_along_is_still() {
    let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let (device, queue) = (&renderer.gpu.device, &renderer.gpu.queue);
    let size = [230u32, 500];
    let (was, now) = (lens(DVec3::ZERO, 0.), lens(DVec3::new(0., 0., -0.5), 0.));
    let corners = [[-0.4f32, -0.7, 0.], [0.5, -0.5, 0.], [0.1, 0.9, 0.]];
    let place = |l: &Lens| l.view.inverse() * DMat4::from_translation(DVec3::new(0., 0., -2.));
    // 장면처럼 세로를 뒤집어 그린다.
    let clip: Vec<[f32; 4]> = corners
        .iter()
        .map(|c| {
            let p = now.projection * now.view * place(&now) * DVec4::new(c[0].into(), c[1].into(), 0., 1.);
            [p.x, -p.y, (p.z + p.w) * 0.5, p.w].map(|v| v as f32)
        })
        .collect();
    let make = |format, samples, usage| {
        let made = device.create_texture(&g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: samples,
            dimension: g::TextureDimension::D2,
            format,
            usage: g::TextureUsages::RENDER_ATTACHMENT | usage,
            view_formats: &[],
        });
        made.create_view(&Default::default())
    };
    let deep = make(DEPTH, 4, g::TextureUsages::TEXTURE_BINDING);
    let flat = make(g::TextureFormat::R32Float, 1, g::TextureUsages::TEXTURE_BINDING);
    let module = device.create_shader_module(g::ShaderModuleDescriptor {
        label: None,
        source: g::ShaderSource::Wgsl(
            "@group(0) @binding(0) var deep: texture_depth_multisampled_2d;
            @vertex fn board(@location(0) p: vec4f) -> @builtin(position) vec4f { return p; }
            @vertex fn whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
            }
            @fragment fn one(@builtin(position) at: vec4f) -> @location(0) vec4f { return vec4f(textureLoad(deep, vec2u(at.xy), 0)); }"
                .into(),
        ),
    });
    let whole_target = [Some(g::TextureFormat::R32Float.into())];
    let build = |entry, buffers: &[Option<g::VertexBufferLayout>], samples| {
        let solid = samples > 1;
        device.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: g::VertexState { module: &module, entry_point: Some(entry), buffers, compilation_options: Default::default() },
            primitive: Default::default(),
            depth_stencil: solid.then(|| g::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(g::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: g::MultisampleState { count: samples, ..Default::default() },
            fragment: (!solid).then(|| g::FragmentState { module: &module, entry_point: Some("one"), compilation_options: Default::default(), targets: &whole_target }),
            multiview_mask: None,
            cache: None,
        })
    };
    let attributes = [g::VertexAttribute { format: g::VertexFormat::Float32x4, offset: 0, shader_location: 0 }];
    let board = build("board", &[Some(g::VertexBufferLayout { array_stride: 16, step_mode: g::VertexStepMode::Vertex, attributes: &attributes })], 4);
    let whole = build("whole", &[], 1);
    let buffer = |contents: &[u8]| device.create_buffer_init(&g::util::BufferInitDescriptor { label: None, contents, usage: g::BufferUsages::VERTEX });
    let drawn = buffer(bytemuck::cast_slice(&clip));
    let group = device.create_bind_group(&g::BindGroupDescriptor {
        label: None,
        layout: &whole.get_bind_group_layout(0),
        entries: &[g::BindGroupEntry { binding: 0, resource: g::BindingResource::TextureView(&deep) }],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: None,
            depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                view: &deep,
                depth_ops: Some(g::Operations { load: g::LoadOp::Clear(1.), store: g::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&board);
        pass.set_vertex_buffer(0, drawn.slice(..));
        pass.draw(0..3, 0..1);
    }
    {
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(g::RenderPassColorAttachment { view: &flat, depth_slice: None, resolve_target: None, ops: Default::default() })],
            ..Default::default()
        });
        pass.set_pipeline(&whole);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
    queue.submit([encoder.finish()]);

    let woven: Vec<[f32; 11]> = corners.iter().map(|c| [c[0], c[1], c[2], 0., 0., 0., 0., 0., 0., 0., 0.]).collect();
    let vertices = buffer(bytemuck::cast_slice(&woven));
    // 앞으로만 갔으니 하늘도 판도 벡터가 0이다. 0이 아닌 화소는 판의 깊이를 땅에 서 있는 것으로 읽은 것이다.
    let wrong = [first(4), [0.; 2]].map(|nudge| {
        let mut moves = Moves::default();
        let gate = Gate::default();
        let mut encoder = device.create_command_encoder(&Default::default());
        moves.draw(device, &gate, None, &mut encoder, &flat, size, &was, nudge);
        moves.list = vec![Mover {
            vertices: vertices.clone(),
            bent: None,
            stride: 44,
            base: 0,
            index: None,
            placed: None,
            rider: None,
            rail: None,
            world: [place(&now), place(&was)],
            named: false,
            runs: vec![[(0, 3), (0, 1)]],
        }];
        moves.draw(device, &gate, None, &mut encoder, &flat, size, &now, nudge);
        assert!(!moves.cut);
        queue.submit([encoder.finish()]);
        let bytes = renderer.read(moves.texture().unwrap(), 4);
        let far = |b: &[u8]| texture::from_half(u16::from_le_bytes([b[0], b[1]])).abs();
        bytes.chunks_exact(4).filter(|p| far(p) > 0.05 || far(&p[2..]) > 0.05).count()
    });
    println!("벡터가 틀린 화소: 첫 표본에 맞추면 {}, 가운데로 보면 {}", wrong[0], wrong[1]);
    // 가장자리에 꼭 걸친 표본은 반올림으로 갈릴 수 있다.
    assert!(wrong[1] > 40 && wrong[0] * 20 <= wrong[1], "{wrong:?}");
}
