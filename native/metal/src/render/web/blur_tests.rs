use super::*;
use crate::{motion::Moves, scene::Renderer, texture};
use glam::{DVec3, DVec4};
use seoul_port::geom::Matrix4;

fn lens(eye: DVec3, yaw: f64) -> Lens {
    let world = DMat4::from_translation(eye) * DMat4::from_rotation_y(yaw);
    Lens { view: world.inverse(), projection: DMat4::perspective_rh_gl(1.1, 0.46, 0.1, 3000.), near: 0.1, far: 3000. }
}
fn cabin(car: DMat4) -> Cabin {
    Cabin { car: Matrix4 { elements: car.to_cols_array() }, low: [-1.6, -0.2, -10.], high: [1.6, 4., 10.] }
}

/// 셔터가 반만 열리므로 한 장의 움직임의 절반만 늘어나고, 그 가운데가 지금의 그림이다.
#[test]
fn the_shutter_is_open_for_half_a_frame() {
    let n = numbers(&lens(DVec3::ZERO, 0.), None, [1206, 2622], false);
    assert_eq!(n.len(), NUMBERS);
    assert_eq!(n[40..48], [1206., 2622., 0.1, 3000., 0.25, 16., 0., 0.]);
}

/// 만든 장이 사이에 들면 화면의 한 장은 벡터의 절반이다. 셔터만 줄고 다른 수는 그대로다.
#[test]
fn a_made_picture_halves_the_shutter() {
    let l = lens(DVec3::ZERO, 0.);
    let [alone, paired] = [false, true].map(|between| numbers(&l, None, [1206, 2622], between));
    assert_eq!([alone[44], paired[44]], [0.25, 0.125]);
    assert!((0..NUMBERS).all(|k| k == 44 || alone[k] == paired[k]));
}

/// 만든 장이 없으면 전과 같은 것만 붙잡는다.
#[test]
fn letters_of_trains_are_held_only_beside_a_made_picture() {
    use seoul_port::steady::steady;
    let both = |name: &str| [false, true].map(|between| holds(steady(name), between));
    assert_eq!(both("express print"), [None, Some(1.)]);
    assert_eq!(both("kr-way-lens"), [Some(4.); 2]);
    assert_eq!(both("Rolling stock K2 / screen"), [Some(1.); 2]);
    assert_eq!(both("Rolling stock K2 / body"), [None; 2]);
}

/// 원점에서 60 km 떨어진 곳에서 고개를 돌려도 운전대는 상자의 안에 있다.
#[test]
fn the_box_follows_the_car_and_not_the_eye() {
    let car = DMat4::from_translation(DVec3::new(60_000., 12., -41_000.)) * DMat4::from_rotation_y(0.7);
    let eye = car.transform_point3(DVec3::new(-0.6, 2.4, -8.7));
    for yaw in [0.7, 1.5, -2.] {
        let l = lens(eye, yaw);
        let n = numbers(&l, Some(&cabin(car)), [100, 200], false);
        let to_car = glam::Mat4::from_cols_slice(&n[16..32]);
        for (p, aboard) in [([-0.6, 1.9, -9.4], true), ([0., 1.1, 9.], true), ([2.2, 3., -11.], false), ([0., 0., -40.], false)] {
            let seen = l.view.transform_point3(car.transform_point3(DVec3::from(p))).as_vec3();
            let q = to_car.transform_point3(seen);
            assert!((q.as_dvec3() - DVec3::from(p)).length() < 1e-3, "{yaw} {p:?} {q}");
            assert_eq!((0..3).all(|k| q[k] > n[32 + k] && q[k] < n[36 + k]), aboard, "{yaw} {p:?}");
        }
    }
}

/// 셰이더가 따로 적은 수가 여기의 것과 같다. 이웃한 칸보다 멀리 늘이면 칸의 경계가 드러난다.
#[test]
fn the_shader_uses_the_same_tiles() {
    assert!(seoul_shaders::BLUR.contains(&format!("const TILE = {TILE};")));
    assert!(MOST <= f64::from(TILE));
    assert_eq!(tiles([1206, 2622]), [76, 164]);
    assert_eq!(tiles([1, 1]), [1, 1]);
}

/// 켰을 때 더 드는 메모리: 벡터 4바이트, 표시 1바이트와 두 장의 칸. 흐린 장면은 있던 그림에 담는다.
#[test]
fn five_bytes_for_every_pixel() {
    let bytes = |size: [u32; 2]| {
        let [w, h] = tiles(size);
        size[0] * size[1] * 5 + w * h * 4 * 2
    };
    assert!((15_000_000..16_500_000).contains(&bytes([1206, 2622])));
    assert!(bytes([2732, 1536]) < 21_500_000);
}

#[test]
fn only_lamps_reach_around_themselves() {
    let deep = |name: &str| slack(seoul_port::steady::steady(name));
    assert_eq!([deep("kr-way-lens"), deep("Road signals")], [HOUSING; 2]);
    // 표지는 제 면만 붙잡고 바로 뒤의 벽은 흐리게 둔다.
    assert!(deep("kr-way-speed-65") < 0.05);
}

/// 벽의 흰 줄은 움직인 쪽으로만 번지고 빛의 합은 그대로다. 차 안의 흰 줄은 한 톨도 번지지 않는다.
#[test]
#[ignore = "GPU가 필요하다"]
fn the_wall_smears_and_the_cab_does_not() {
    let mean = wall(false);
    // 24화소의 절반이 앞뒤로 6화소씩 나뉜다.
    assert!(mean[LINE] < 0.5 && mean[LINE - 4] > 0.01 && mean[LINE + 4] > 0.01);
    assert!(mean[LINE - 8] == 0. && mean[LINE + 8] == 0.);
}

/// 만든 장이 사이에 들면 앞뒤로 3화소씩만 번진다.
#[test]
#[ignore = "GPU가 필요하다"]
fn the_wall_smears_half_as_far_beside_a_made_picture() {
    let mean = wall(true);
    assert!(mean[LINE] < 0.6 && mean[LINE - 2] > 0.01 && mean[LINE + 2] > 0.01);
    assert!(mean[LINE - 5] == 0. && mean[LINE + 5] == 0.);
}

/// 벽의 흰 줄이 있는 세로줄.
const LINE: usize = 72;

/// 한 장에 24화소 움직인 벽을 흐린다. 돌려주는 것은 세로줄마다의 평균 밝기다.
fn wall(between: bool) -> Vec<f64> {
    const SIDE: u32 = 96;
    let size = [SIDE; 2];
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let make = |gpu: &Gpu, format, usage| {
        gpu.device.create_texture(&g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: usage | g::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    };
    // 왼쪽 반은 1 m 앞의 창틀, 오른쪽 반은 20 m 앞의 벽이다. 줄은 저마다 한 화소다.
    let (frame_line, wall_line) = (20u32, LINE as u32);
    let was = lens(DVec3::ZERO, 0.);
    // 벽이 한 장에 24화소 움직이는 거리.
    let far = 20.;
    let shift = 24. / f64::from(SIDE) * 2. * far / was.projection.x_axis.x;
    let now = lens(DVec3::new(shift, 0., 0.), 0.);
    let stored = |z: f64| {
        let c: DVec4 = now.projection * DVec4::new(0., 0., -z, 1.);
        ((c.z / c.w) * 0.5 + 0.5) as f32
    };
    let row: Vec<f32> = (0..SIDE).map(|x| stored(if x < SIDE / 2 { 1. } else { far })).collect();
    let half = |x: u32| if x == frame_line || x == wall_line { [0x3c00u16, 0x3c00, 0x3c00, 0x3800] } else { [0, 0, 0, 0x3800] };
    let bright: Vec<[u16; 4]> = (0..SIDE).map(half).collect();
    let depth = make(&renderer.gpu, g::TextureFormat::R32Float, g::TextureUsages::COPY_DST);
    let scene = make(&renderer.gpu, HDR, g::TextureUsages::COPY_DST);
    let out = make(&renderer.gpu, HDR, g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC);
    let layout = |bytes| g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIDE * bytes), rows_per_image: None };
    renderer.gpu.queue.write_texture(depth.as_image_copy(), bytemuck::cast_slice(&row.repeat(SIDE as usize)), layout(4), depth.size());
    renderer.gpu.queue.write_texture(scene.as_image_copy(), bytemuck::cast_slice(&bright.repeat(SIDE as usize)), layout(8), scene.size());
    let [depth, image, to] = [&depth, &scene, &out].map(|t| t.create_view(&Default::default()));
    let room = Cabin { car: Matrix4 { elements: now.view.inverse().to_cols_array() }, low: [-3.; 3], high: [3.; 3] };
    let (mut moves, mut blur) = (Moves::default(), Blur { between, ..Blur::default() });
    let mut encoder = renderer.gpu.device.create_command_encoder(&Default::default());
    let mut step = |renderer: &mut Renderer, encoder: &mut g::CommandEncoder, lens: &Lens| {
        moves.draw(&renderer.gpu.device, &renderer.gpu.gate, None, encoder, &depth, size, lens, [0.; 2]);
        blur.draw(&mut renderer.gpu, encoder, &image, &to, &depth, &moves, size, lens, Some(&room))
    };
    // 첫 장은 앞 장이 없고, 끝 장은 아무것도 움직이지 않는다.
    assert!(!step(&mut renderer, &mut encoder, &was));
    assert!(step(&mut renderer, &mut encoder, &now));
    assert!(!step(&mut renderer, &mut encoder, &now));
    renderer.gpu.queue.submit([encoder.finish()]);
    let bytes = renderer.read(&out, 8);
    let value = |x: u32, y: u32, k: u32| {
        let i = ((y * SIDE + x) * 8 + k * 2) as usize;
        f64::from(texture::from_half(u16::from_le_bytes([bytes[i], bytes[i + 1]])))
    };
    // 줄마다 읽는 자리가 어긋나므로 세로로 고른다.
    let mean = |x: u32| (0..SIDE).map(|y| value(x, y, 0)).sum::<f64>() / f64::from(SIDE);
    for x in 0..SIDE / 2 {
        assert_eq!(mean(x), if x == frame_line { 1. } else { 0. }, "{x}");
    }
    let sum: f64 = (SIDE / 2..SIDE).map(mean).sum();
    println!("번진 줄 {:?}, 합 {sum}", (wall_line - 8..=wall_line + 8).map(mean).collect::<Vec<_>>());
    assert!((sum - 1.).abs() < 0.15, "{sum}");
    assert!((0..SIDE).all(|x| value(x, 5, 3) == 0.5));
    (0..SIDE).map(mean).collect()
}
