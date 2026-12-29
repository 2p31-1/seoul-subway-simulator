use super::*;
use crate::{scene::Renderer, texture};
use glam::DVec3;

#[test]
fn only_pictures_close_in_time_belong_together() {
    // 120 Hz, 60 Hz, 30 Hz 화면에서 이어 그린 두 장.
    assert!([1. / 120., 1. / 60., 1. / 30., 0.099].into_iter().all(joined));
    // 같은 때를 다시 그린 것, 앱을 떠났다 온 것, 시계가 뒤로 간 것.
    assert!(![0., 0.2, 9., -0.01, f64::NAN].into_iter().any(joined));
}

#[test]
fn the_angle_comes_from_the_projection() {
    for (angle, aspect) in [(50f64, 0.46), (75., 2.17)] {
        let p = DMat4::perspective_rh_gl(angle.to_radians(), aspect, 0.1, 3000.);
        // 그림을 밀어 그려도 같다.
        for p in [p, DMat4::from_translation(DVec3::new(0.001, -0.002, 0.)) * p] {
            let [a, b] = angles(&p);
            assert!((a - angle).abs() < 1e-9 && (b - aspect).abs() < 1e-9, "{a} {b}");
        }
    }
}

/// 옆으로 간 줄무늬가 가운데 장에서는 간 거리의 반에 있다. 화면이 장면보다 커도 벡터는 장면의 화소 수다.
/// 흰색을 넘는 밝기도 남는다. 끊긴 장의 앞에는 만들지 않는다.
#[test]
#[ignore = "GPU와 macOS 26이 필요하다"]
fn a_moving_edge_is_halfway_between() {
    let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let (device, queue) = (&renderer.gpu.device, &renderer.gpu.queue);
    assert_eq!(lack(device), None);
    let size = [400u32, 300];
    let lens = Lens { view: DMat4::IDENTITY, projection: DMat4::perspective_rh_gl(1., 4. / 3., 0.1, 1000.), near: 0.1, far: 1000. };
    for (shown, format, bright) in [(size, g::TextureFormat::Rgba8Unorm, 0.9), ([600, 450], g::TextureFormat::Rgba8Unorm, 0.9), ([600, 450], HDR, 1.9)] {
        let make = |[width, height]: [u32; 2], format| {
            device.create_texture(&g::TextureDescriptor {
                label: None,
                size: g::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format,
                usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST | g::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        };
        let fill = |to: &g::Texture, row: Vec<u8>| {
            let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row.len() as u32), rows_per_image: None };
            queue.write_texture(to.as_image_copy(), &row.repeat(to.height() as usize), layout, to.size());
        };
        let half = |v: f64| texture::to_half(v as f32).to_le_bytes();
        let wide = format == HDR;
        let texel = if wide { 8 } else { 4 };
        let (colour, motion, flat) = (make(shown, format), make(size, motion::FORMAT), make(size, g::TextureFormat::R32Float));
        fill(&flat, 0.9f32.to_le_bytes().repeat(size[0] as usize));
        let flat = flat.create_view(&Default::default());
        let mut between = Between::new(device, &renderer.gpu.gate, size, &colour, None).expect("interpolator");
        assert!(between.fits(size, &colour) && !between.fits(shown.map(|v| v + 1), &colour));
        // 장면의 화소로 한 장에 여덟 칸을 간다.
        let (step, grow) = (8., f64::from(shown[0]) / f64::from(size[0]));
        let start = 100.;
        let mut show = |k: u32, cut| {
            let edge = (start + step * f64::from(k)) * grow;
            let row = (0..shown[0]).flat_map(|x| {
                let v = 0.1 + (bright - 0.1) * (edge - f64::from(x)).clamp(0., 1.);
                [v, v, v, 1.].into_iter().flat_map(|v| if wide { half(v).to_vec() } else { vec![(v * 255.).round() as u8] }).collect::<Vec<_>>()
            });
            fill(&colour, row.collect());
            let back = if k == 0 { 0. } else { -step };
            fill(&motion, [half(back), half(0.)].concat().repeat(size[0] as usize));
            queue.submit(between.encode(device, &flat, &motion, &lens, [0.; 2], 1. + f64::from(k) / 60., cut));
            renderer.wait();
            if let Some(ms) = between.took() {
                println!("  보간 {ms:.2} ms");
            }
            let bytes = renderer.read(between.picture()?, texel);
            let row = &bytes[(shown[1] / 2 * shown[0] * texel) as usize..][..(shown[0] * texel) as usize];
            let value = |p: &[u8]| if wide { f64::from(texture::from_half(u16::from_le_bytes([p[0], p[1]]))) } else { f64::from(p[0]) / 255. };
            let got: Vec<f64> = row.chunks_exact(texel as usize).map(value).collect();
            Some((got.iter().map(|v| (v - 0.1) / (bright - 0.1)).sum::<f64>(), got[20]))
        };
        assert!(show(0, false).is_none(), "앞 장이 없다");
        for k in 1..6 {
            let (edge, light) = show(k, false).expect("a picture between");
            let right = (start + step * (f64::from(k) - 0.5)) * grow;
            println!("{shown:?} {format:?}: 모서리 {edge:.2}(바른 자리 {right:.2}), 밝기 {light:.3}");
            assert!((edge - right).abs() < 1.5, "{edge} {right}");
            assert!((light - bright).abs() < 0.05 * bright, "{light}");
        }
        assert!(show(6, true).is_none(), "이어지지 않는다");
        assert!(show(7, false).is_some());
        assert!(show(60, false).is_none(), "너무 오래 뒤의 장이다");
    }
}
