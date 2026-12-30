//! 화면 밖에서 도는 필름 시험.
use super::Film;
use crate::{scene::Renderer, upscale::Upscale};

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
    warmer.start(&gpu.device, &gate, [first, vec![]]);
    let (send, done) = channel();
    let waits = Duration::from_millis(1500);
    thread::scope(|s| {
        let film = send.clone();
        let (device, shared) = (gpu.device.clone(), gate.clone());
        s.spawn(move || {
            Film::new(&device, &shared, [64, 64], [32, 32], 4, true, false, Upscale::Off, None);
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

/// 시간 방식은 표본 하나로도 광택을 만들고, 늘린 장면에서 바로 화면 크기로 끝낸다. 끄면 아무것도 남기지 않는다.
#[test]
#[ignore = "GPU가 필요하다"]
fn only_the_temporal_way_gathers_pictures() {
    let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let (device, gate) = (&renderer.gpu.device, &renderer.gpu.gate);
    let mut old: Option<Film> = None;
    for (way, samples) in [(Upscale::Off, 4), (Upscale::Temporal, 1), (Upscale::Spatial, 4), (Upscale::Off, 4)] {
        let film = Film::new(device, gate, [400, 300], [600, 450], samples, true, false, way, old.take().map(Film::spare));
        assert_eq!((film.gather.is_some(), film.scaler.is_some()), (way == Upscale::Temporal, way == Upscale::Spatial));
        assert_eq!(film.small.is_none(), way == Upscale::Temporal);
        assert!(film.gloss.is_some());
        assert_eq!([film.output.width(), film.output.height()], [600, 450]);
        old = Some(film);
    }
    renderer.wait();
}

/// 앱을 열 때 만든 파이프라인을 첫 필름이 그대로 쓰고, 그림은 제 크기로 새로 잡는다.
#[test]
#[ignore = "GPU가 필요하다"]
fn the_first_film_takes_what_was_made_ahead() {
    let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let (device, gate) = (&renderer.gpu.device, &renderer.gpu.gate);
    for (high, samples) in [(true, 4), (false, 1)] {
        let early = super::ahead(device, gate, high).unwrap().join().unwrap();
        assert_eq!(early.gloss.is_some(), high);
        let pipelines = (early.stretch.clone(), early.resolve.clone());
        let film = Film::new(device, gate, [400, 300], [400, 300], samples, high, false, Upscale::Off, Some(early));
        assert_eq!([film.output.width(), film.output.height()], [400, 300]);
        assert_eq!([film.linear_scene.width(), film.linear_scene.height()], [400, 300]);
        assert!((film.stretch, film.resolve) == pipelines);
    }
}

/// 새 필름을 만들기 전에 옛 그림의 메모리가 GPU에서 풀리고, 파이프라인은 그대로 이어 쓴다.
#[test]
#[ignore = "GPU가 필요하다"]
fn the_old_pictures_go_before_the_new_ones_come() {
    use objc2::{msg_send, runtime::ProtocolObject};
    use objc2_metal::MTLDevice;
    let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let (device, gate) = (&renderer.gpu.device, &renderer.gpu.gate);
    let held = || {
        // SAFETY: 기기를 빌려 공개된 속성을 읽기만 한다.
        let metal = unsafe { device.as_hal::<wgpu::hal::api::Metal>() }.unwrap();
        let raw: &ProtocolObject<dyn MTLDevice> = metal.raw_device();
        let size: usize = unsafe { msg_send![raw, currentAllocatedSize] };
        size
    };
    // 함께 도는 다른 시험의 텍스처에 묻히지 않게 크게 만든다. 광택을 뺀 그림이 화소마다 20바이트를 넘는다.
    let size = [4000u32, 3000];
    let film = Film::new(device, gate, size, size, 1, true, false, Upscale::Off, None);
    let pipelines = (film.stretch.clone(), film.resolve.clone());
    let before = held();
    let old = film.spare();
    renderer.wait();
    let after = held();
    println!("필름 {:.0} MB 가운데 {:.0} MB를 놓음", before as f64 / 1e6, before.saturating_sub(after) as f64 / 1e6);
    assert!(before.saturating_sub(after) > 150 << 20, "{before} {after}");
    let film = Film::new(device, gate, [300, 400], [300, 400], 1, true, false, Upscale::Off, Some(old));
    assert!((film.stretch, film.resolve) == pipelines);
}

/// HDR로 끝낸 프레임도 GPU 시간이 나온다. 이름이 달라 시간이 없던 때는 자동 해상도가 아무리 느려도 내려가지 않았다.
#[test]
#[ignore = "GPU가 필요하다"]
fn every_last_pass_tells_the_time_of_the_frame() {
    use wgpu as g;
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let gpu = &mut renderer.gpu;
    let view = gpu
        .device
        .create_texture(&g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width: 512, height: 512, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: g::TextureFormat::Rgba16Float,
            usage: g::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default());
    // 아무것도 그리지 않은 패스에는 끝 눈금이 남지 않는다. 앱의 마지막 패스처럼 화면을 채운다.
    let module = gpu.device.create_shader_module(g::ShaderModuleDescriptor {
        label: None,
        source: g::ShaderSource::Wgsl(
            "@vertex fn v(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{return vec4f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.,0.,1.);}
             @fragment fn f()->@location(0) vec4f{return vec4f(.5);}"
                .into(),
        ),
    });
    let fill = gpu.device.create_render_pipeline(&g::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: g::VertexState { module: &module, entry_point: None, compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(g::FragmentState {
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            targets: &[Some(g::TextureFormat::Rgba16Float.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    for last in ["composite", "composite-wide", "composite-wide-grown"] {
        gpu.clock = crate::profile::Clock::new(&gpu.device, &gpu.queue);
        let mut took = None;
        // 값은 두세 프레임 뒤에 나온다.
        for _ in 0..6 {
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            gpu.clock.begin(&mut encoder, false);
            for name in ["main", last] {
                let stamp = gpu.clock.stamp(name);
                assert!(stamp.is_some(), "{last}: {name}");
                let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(g::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: g::Operations { load: g::LoadOp::Clear(g::Color::BLACK), store: g::StoreOp::Store },
                    })],
                    timestamp_writes: stamp.as_ref().map(|s| s.writes()),
                    ..Default::default()
                });
                pass.set_pipeline(&fill);
                pass.draw(0..3, 0..1);
            }
            gpu.queue.submit([encoder.finish()]);
            gpu.clock.sent();
            gpu.device.poll(g::PollType::wait_indefinitely()).unwrap();
            took = took.or(gpu.clock.take());
        }
        println!("{last}: {took:?} ms");
        assert!(took.is_some_and(|ms| ms > 0.), "{last}: {took:?}");
    }
}
