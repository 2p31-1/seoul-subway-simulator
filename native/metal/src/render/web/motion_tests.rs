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
}
