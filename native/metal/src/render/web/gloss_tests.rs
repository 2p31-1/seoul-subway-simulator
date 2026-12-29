//! 고른 바닥에서 뒤집어 그린 그림을 읽는 시험.
use super::*;
use crate::{
    scene::Renderer,
    texture::{from_half, to_half},
};

/// 화면의 맨 끝까지 비치고, 고른 면에서 조금 벗어난 바닥은 천천히 넘어가며, 다른 높이의 바닥은 비추지 않는다.
#[test]
#[ignore = "GPU가 필요하다"]
fn the_floor_is_mirrored_up_to_the_edge_of_the_screen() {
    const SIDE: u32 = 64;
    const HEIGHT: f64 = 1.6;
    let (near, far): (f64, f64) = (0.1, 100.);
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let make = |gpu: &Gpu, format, texel: u32, data: &[u8]| {
        let texture = gpu.device.create_texture(&g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: g::TextureUsages::COPY_DST | g::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIDE * texel), rows_per_image: None };
        gpu.queue.write_texture(texture.as_image_copy(), data, layout, texture.size());
        texture.create_view(&Default::default())
    };
    let plain = |colour: [f32; 4]| {
        let texel: Vec<u8> = colour.iter().flat_map(|v| to_half(*v).to_le_bytes()).collect();
        texel.repeat((SIDE * SIDE) as usize)
    };
    // 수평으로 앞을 본다. 0행이 아래쪽이고 아래 절반이 바닥이다.
    let stored = |row: u32| {
        let down = 1. - (f64::from(row) + 0.5) / f64::from(SIDE) * 2.;
        let z = if down > 0. { (HEIGHT / down).min(far) } else { far };
        ((far - near * far / z) / (far - near)) as f32
    };
    let rows: Vec<f32> = (0..SIDE).flat_map(|row| [stored(row); SIDE as usize]).collect();
    // 광택은 0.94다. 비친 그림은 온통 흰색이고 화면에는 비칠 것이 없다.
    let scene = make(&renderer.gpu, HDR, 8, &plain([0., 0., 0., 0.06]));
    let below = make(&renderer.gpu, HDR, 8, &plain([1.; 4]));
    let depth = make(&renderer.gpu, g::TextureFormat::R32Float, 4, bytemuck::cast_slice(&rows));
    let gloss = Gloss::new(&renderer.gpu.device, &renderer.gpu.gate, [SIDE; 2], None);
    let projection = DMat4::perspective_rh_gl(std::f64::consts::FRAC_PI_2, 1., near, far);
    let lens = Lens { view: DMat4::IDENTITY, projection, near, far };
    // 바닥이 고른 면에서 `off`만큼 떠 있을 때, 절반 크기 그림의 아래 열 줄에서 가장 어두운 값과 가장 밝은 값.
    let mut seen = |off: f64| {
        let floor = Floor { plane: [0., 1., 0., HEIGHT + off], image: below.clone() };
        let mut encoder = renderer.gpu.device.create_command_encoder(&Default::default());
        gloss.draw(&mut renderer.gpu, &mut encoder, &scene, &depth, [SIDE; 2], (&lens, Some(&floor), None));
        renderer.gpu.queue.submit([encoder.finish()]);
        let bytes = renderer.read(gloss.halves[0].texture(), 8);
        // `read`는 위에서 아래로 준다.
        let last = &bytes[bytes.len() - (SIDE / 2 * 10 * 8) as usize..];
        let red = last.chunks_exact(8).map(|t| f64::from(from_half(u16::from_le_bytes([t[0], t[1]]))));
        red.fold([f64::INFINITY, 0.], |[a, b], v| [a.min(v), b.max(v)])
    };
    let [least, most] = seen(0.);
    assert!(least > 0.99 && most < 1.01, "{least} {most}");
    let [least, most] = seen(0.037);
    assert!(least > 0.1 && most < 0.95, "{least} {most}");
    assert_eq!(seen(3.5), [0.; 2]);
}
