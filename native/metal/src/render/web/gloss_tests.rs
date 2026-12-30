//! 고른 바닥에서 뒤집어 그린 그림을 읽는 시험.
use super::*;
use crate::{
    motion::nudged,
    scene::Renderer,
    texture::{from_half, to_half},
};
use glam::DVec3;

/// 셰이더의 `place`와 `project`를 그대로 셈한다. 밀어 그린 그림에서도 화소와 자리가 서로 맞는다.
#[test]
fn a_nudged_picture_is_read_where_it_was_drawn() {
    let (at, size) = (DVec3::new(0.3, -0.2, -4.), [640, 360]);
    let straight = DMat4::perspective_rh_gl(1., 16. / 9., 0.1, 100.);
    let read = |nudge| numbers(&Lens { view: DMat4::IDENTITY, projection: nudged(&straight, nudge, size), near: 0.1, far: 100. }, size);
    let still = read([0.; 2]);
    assert_eq!(still[4..8], [640., 360., 0., 0.]);
    for nudge in [[0.; 2], [0.4, -0.3]] {
        let n = read(nudge);
        // 민 화소 수 말고는 밀지 않은 것과 같다.
        assert_eq!((&n[..6], &n[8..]), (&still[..6], &still[8..]));
        let clip = nudged(&straight, nudge, size) * at.extend(1.);
        for k in 0..2 {
            let [scale, side, push] = [n[k], n[4 + k], n[6 + k]].map(f64::from);
            let pixel = (clip[k] / clip.w * 0.5 + 0.5) * side;
            let place = ((pixel - push) / side * 2. - 1.) / scale * -at.z;
            let project = (at[k] * scale / -at.z * 0.5 + 0.5) * side + push;
            assert!((place - at[k]).abs() < 1e-5 && (project - pixel).abs() < 1e-3, "{nudge:?} {place} {project}");
        }
    }
    let planar = seoul_shaders::planar();
    for part in ["(at - c.nudge) / c.size", "* c.size + c.nudge;", "(pixel.xy * 2. - c.nudge) / c.size"] {
        assert!(planar.contains(part), "{part}");
    }
}

/// 화면의 맨 끝까지 비치고, 고른 면에서 조금 벗어난 바닥은 천천히 넘어가며, 다른 높이의 바닥은 비추지 않는다.
/// 화소 안에서 밀어 그린 화면에서는 비친 그림도 그만큼 함께 밀린다.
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
    // 오른쪽으로 갈수록 고르게 밝아지는 그림. 좌우가 뒤집혀 비치므로 0.4화소를 밀면 그만큼 밝아진다.
    let ramp: Vec<u8> = (0..SIDE * SIDE).flat_map(|k| [((k % SIDE) as f32 + 0.5) / SIDE as f32; 4]).flat_map(|v| to_half(v).to_le_bytes()).collect();
    let ramp = make(&renderer.gpu, HDR, 8, &ramp);
    let depth = make(&renderer.gpu, g::TextureFormat::R32Float, 4, bytemuck::cast_slice(&rows));
    let gloss = Gloss::new(&renderer.gpu.device, &renderer.gpu.gate, [SIDE; 2], None);
    let projection = DMat4::perspective_rh_gl(std::f64::consts::FRAC_PI_2, 1., near, far);
    let lens = Lens { view: DMat4::IDENTITY, projection, near, far };
    // 바닥이 고른 면에서 `off`만큼 떠 있을 때, 절반 크기 그림의 아래 열 줄.
    let mut shot = |lens: &Lens, image: &g::TextureView, off: f64| -> Vec<f64> {
        let floor = Floor { plane: [0., 1., 0., HEIGHT + off], image: image.clone() };
        let mut encoder = renderer.gpu.device.create_command_encoder(&Default::default());
        gloss.draw(&mut renderer.gpu, &mut encoder, &scene, &depth, [SIDE; 2], (lens, Some(&floor), None));
        renderer.gpu.queue.submit([encoder.finish()]);
        let bytes = renderer.read(gloss.halves[0].texture(), 8);
        // `read`는 위에서 아래로 준다.
        let last = &bytes[bytes.len() - (SIDE / 2 * 10 * 8) as usize..];
        last.chunks_exact(8).map(|t| f64::from(from_half(u16::from_le_bytes([t[0], t[1]])))).collect()
    };
    let pushed = Lens { projection: nudged(&projection, [0.4, 0.], [SIDE; 2]), ..lens };
    let (before, after) = (shot(&lens, &ramp, 0.), shot(&pushed, &ramp, 0.));
    for (k, (a, b)) in before.iter().zip(&after).enumerate().filter(|(k, _)| (4..28).contains(&(k % 32))) {
        assert!((b - a - 0.4 / f64::from(SIDE)).abs() < 0.002, "{k} {a} {b}");
    }
    // 가장 어두운 값과 가장 밝은 값.
    let mut seen = |off: f64| shot(&lens, &below, off).into_iter().fold([f64::INFINITY, 0.], |[a, b], v| [a.min(v), b.max(v)]);
    let [least, most] = seen(0.);
    assert!(least > 0.99 && most < 1.01, "{least} {most}");
    let [least, most] = seen(0.037);
    assert!(least > 0.1 && most < 0.95, "{least} {most}");
    assert_eq!(seen(3.5), [0.; 2]);
}
