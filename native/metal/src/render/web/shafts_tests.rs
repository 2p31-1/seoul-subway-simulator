//! 빛줄기의 시험.
use super::*;
use crate::{
    scene::Renderer,
    scn::{Camera, Fog, Light, Shadow, ShadowCamera},
    texture,
};
use glam::DVec4;

/// 터널의 전조등. 시점은 운전석이고 등은 1.5 m 앞, 0.3 m 아래에 있다.
fn cab(intensity: f64, thick: f64) -> Pass {
    let at = DVec3::new(-3058.3, 43.9, 21495.7);
    let view = DMat4::look_at_rh(at, at + DVec3::X, DVec3::Y);
    let position = at + DVec3::new(1.5, -0.3, 0.);
    let lamp = Light {
        id: 7,
        kind: "spot".into(),
        color: DVec3::new(1., 0.9, 0.7),
        ground: DVec3::ZERO,
        intensity,
        position,
        target: position + DVec3::new(29., -1.2, 0.),
        distance: 260.,
        decay: 0.95,
        angle: 0.38,
        penumbra: 0.64,
        shadow: Some(Shadow {
            size: [1024; 2],
            bias: -0.00026,
            normal_bias: 0.021,
            radius: 2.1,
            disc: 0.,
            camera: ShadowCamera { left: None, right: None, top: None, bottom: None, near: 0.5, far: 260. },
        }),
    };
    Pass {
        name: "main".into(),
        target: None,
        clear: true,
        camera: Camera { world: view.inverse(), view, projection: DMat4::perspective_rh_gl(1., 1., 0.1, 1000.), near: 0.1, far: 1000., layers: 1 },
        background: None,
        background_intensity: 1.,
        background_rotation: [0.; 3],
        environment: None,
        environment_intensity: 1.,
        environment_rotation: [0.; 3],
        open: None,
        fog: Some(Fog { color: [0.; 3], density: thick }),
        shadows: true,
        lights: vec![lamp],
        draws: None,
        list: vec![],
        hidden: vec![],
    }
}

/// 세기는 `lighting.rs`에서, 짙기는 `lighting.rs`와 `weather.rs`에서 셈한 값이다.
#[test]
fn clear_days_have_none_and_tunnels_nights_and_fog_do() {
    for (what, intensity, thick) in [("맑은 낮", 4.47, 0.00104), ("흐린 낮", 4.47, 0.00144), ("끈 등", 0., 0.0102)] {
        assert_eq!(visible(intensity, thick), 0., "{what}");
        assert!(Beam::new(&cab(intensity, thick), [1206, 2622], 0.).is_none(), "{what}");
    }
    for (what, intensity, thick) in [("터널", 73.7, 0.0045), ("맑은 밤", 40., 0.00104), ("안개 낀 낮", 4.47, 0.0102), ("비 오는 밤", 40., 0.00292)] {
        assert_eq!(visible(intensity, thick), 1., "{what}");
        assert_eq!(drops(intensity, thick, 1.) > 1., what == "비 오는 밤", "{what}");
        assert_eq!(drops(intensity, thick, 0.), 1., "{what}");
    }
}

/// 등의 세기와 공기의 짙기는 굴에서 밖으로 나오는 몫 `out`에 따라 `lighting.rs`처럼 섞인다.
fn mouth(outdoors: [f64; 2], out: f64) -> [f64; 2] {
    let mix = |a: f64, b: f64| a + (b - a) * out;
    [mix(73.7, outdoors[0]), mix(0.0045, outdoors[1])]
}

/// 마른 지하역(세기 32.4, 짙기 0.0033)과 낮의 굴 어귀에서 빗속처럼 여덟 배로 밝아지지 않는다.
#[test]
fn dry_stations_and_mouths_are_no_brighter_than_the_tunnel() {
    let power = |[intensity, thick]: [f64; 2], wet| intensity * visible(intensity, thick) * drops(intensity, thick, wet);
    let tunnel = power([73.7, 0.0045], 0.);
    assert!(power([32.4, 0.0033], 0.) < tunnel);
    for step in 0..=100 {
        let out = f64::from(step) / 100.;
        assert!(power(mouth([4.47, 0.00104], out), 0.) <= tunnel, "맑은 낮 {out}");
        // 비 오는 낮에도 어귀에서 번쩍이지 않는다.
        assert!(power(mouth([4.47, 0.00292], out), out) <= tunnel, "비 오는 낮 {out}");
    }
    // 빗속의 밤은 전과 같다.
    assert_eq!(drops(40., 0.00292, 1.), 8.);
}

#[test]
fn a_lamp_without_a_shadow_or_air_has_none() {
    let size = [1206, 2622];
    assert!(Beam::new(&cab(74., 0.0045), size, 0.).is_some());
    let mut p = cab(74., 0.0045);
    p.lights[0].shadow = None;
    assert!(Beam::new(&p, size, 0.).is_none());
    let mut p = cab(74., 0.0045);
    p.fog = None;
    assert!(Beam::new(&p, size, 0.).is_none());
}

/// 시점 좌표의 한 점이 그림자 지도의 제자리에 온다.
#[test]
fn the_middle_of_the_beam_falls_on_the_middle_of_its_map() {
    let p = cab(74., 0.0045);
    let beam = Beam::new(&p, [1206, 2622], 0.).unwrap();
    assert_eq!((beam.map, beam.numbers.len()), (7, NUMBERS));
    let n: Vec<f64> = beam.numbers.iter().map(|v| f64::from(*v)).collect();
    let [lamp, axis] = [8, 12].map(|k| DVec3::new(n[k], n[k + 1], n[k + 2]));
    // 등은 시점의 앞 아래에 있고 앞을 비춘다.
    assert!((lamp - DVec3::new(0., -0.3, -1.5)).length() < 1e-4, "{lamp}");
    assert!(axis.z < -0.99 && n[16] < n[17]);
    let shadow = DMat4::from_cols_slice(&n[32..]);
    let mut last = 0.;
    for far in [2., 10., 60., 200.] {
        let h = shadow * DVec4::from((lamp + axis * far, 1.));
        let s = h.truncate() / h.w;
        assert!((s.x - 0.5).abs() < 1e-3 && (s.y - 0.5).abs() < 1e-3, "{far} {s}");
        assert!(s.z > last && s.z < 1., "{far} {s}");
        last = s.z;
    }
}

/// 시간 방식이 화소 안에서 밀어 그린 그림에서도 등을 보는 시선은 등이 그려진 화소를 지난다.
#[test]
fn a_nudged_picture_keeps_the_beam_in_its_place() {
    let size = [1206, 2622];
    for nudge in [[0.; 2], [0.4, -0.3]] {
        let mut p = cab(74., 0.0045);
        p.camera.projection = super::super::motion::nudged(&p.camera.projection, nudge, size);
        let n: Vec<f64> = Beam::new(&p, size, 0.).unwrap().numbers.iter().map(|v| f64::from(*v)).collect();
        let lamp = DVec3::new(n[8], n[9], n[10]);
        let clip = p.camera.projection * lamp.extend(1.);
        for k in 0..2 {
            assert!((n[6 + k] - nudge[k]).abs() < 1e-3, "{nudge:?} {}", n[6 + k]);
            let pixel = (clip[k] / clip.w * 0.5 + 0.5) * n[4 + k];
            // 셰이더의 `sight`.
            let way = ((pixel - n[6 + k]) / n[4 + k] * 2. - 1.) / n[k];
            assert!((way * -lamp.z - lamp[k]).abs() < 1e-5, "{nudge:?} {way} {lamp}");
        }
    }
}

/// 아이폰 15 Pro Max를 세운 크기에서 더 드는 메모리.
#[test]
fn the_small_pictures_stay_under_two_megabytes() {
    let [w, h] = reduced([1206, 2622]);
    assert_eq!([w, h], [302, 656]);
    assert!(2 * w * h * 4 < 2_000_000);
    assert_eq!(reduced([1, 1]), [1, 1]);
}

/// 가까운 운전대에는 빛이 한 톨도 없고, 그 옆으로 보이는 터널에는 있다. 그림자 안의 공기에는 없다.
#[test]
#[ignore = "GPU가 필요하다"]
fn the_cab_stays_dark_beside_the_beam() {
    const SIDE: u32 = 64;
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let make = |gpu: &Gpu, side, format, usage| {
        gpu.device.create_texture(&g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: usage | g::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    };
    let target = g::TextureUsages::RENDER_ATTACHMENT;
    let scene = make(&renderer.gpu, SIDE, HDR, target | g::TextureUsages::COPY_SRC);
    let depth = make(&renderer.gpu, SIDE, g::TextureFormat::R32Float, g::TextureUsages::COPY_DST);
    let map = make(&renderer.gpu, 1024, crate::gpu::DEPTH, target);
    // 왼쪽은 1 m 앞의 운전대, 오른쪽은 80 m 앞의 벽이다.
    let stored = |z: f64| ((1000. - 0.1 * 1000. / z) / (1000. - 0.1)) as f32;
    let row: Vec<f32> = (0..SIDE).map(|x| stored(if x < SIDE / 2 { 1. } else { 80. })).collect();
    let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIDE * 4), rows_per_image: None };
    renderer.gpu.queue.write_texture(depth.as_image_copy(), bytemuck::cast_slice(&row.repeat(SIDE as usize)), layout, depth.size());
    let mut shafts = Shafts::new(&renderer.gpu.device, &renderer.gpu.gate);
    let beam = Beam::new(&cab(74., 0.0045), [SIDE; 2], 0.).unwrap();
    let mut shone = |nearest: f32| {
        let [scene_view, depth_view, map_view] = [&scene, &depth, &map].map(|t| t.create_view(&Default::default()));
        let mut encoder = renderer.gpu.device.create_command_encoder(&Default::default());
        drop(encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(g::RenderPassColorAttachment {
                view: &scene_view,
                depth_slice: None,
                resolve_target: None,
                ops: g::Operations { load: g::LoadOp::Clear(g::Color::BLACK), store: g::StoreOp::Store },
            })],
            ..Default::default()
        }));
        drop(encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: None,
            depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                view: &map_view,
                depth_ops: Some(g::Operations { load: g::LoadOp::Clear(nearest), store: g::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        }));
        shafts.draw(&mut renderer.gpu, &mut encoder, &scene_view, &depth_view, &map_view, [SIDE; 2], &beam);
        renderer.gpu.queue.submit([encoder.finish()]);
        let bytes = renderer.read(&scene, 8);
        let red = |x: u32| {
            let i = ((SIDE / 2 * SIDE + x) * 8) as usize;
            f64::from(texture::from_half(u16::from_le_bytes([bytes[i], bytes[i + 1]])))
        };
        [0, SIDE / 2 - 1, SIDE / 2 + 2].map(red)
    };
    let [edge, beside, ahead] = shone(1.);
    println!("운전대 {edge} {beside}, 터널 {ahead}");
    assert_eq!((edge, beside), (0., 0.));
    assert!(ahead > 0.0005 && ahead < MOST, "{ahead}");
    // 등 앞이 막혔다.
    assert_eq!(shone(0.), [0.; 3]);
}
