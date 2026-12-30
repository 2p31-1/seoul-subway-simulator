use super::*;
use crate::{frame::Frame, scene::Renderer, texture, upscale::Upscale};
use seoul_port::{
    geom::{Matrix4, PlaneGeometry, Quaternion, rgb, v3},
    material::{Material, Side, Surfaces},
    model::{Draw, Model, SceneSink},
    scene::{
        weather::{Clouds, Field, WeatherEffects},
        world::{
            lighting::{Lighting, Sun},
            view::Eye,
        },
    },
};

#[test]
fn the_pictures_of_a_round_fill_a_pixel_evenly() {
    // 1.5배면 화소 하나에 2.25 화소가 들고, 거기에 표본을 여덟 개씩 준다.
    assert_eq!(round([804, 1748], [1206, 2622]), 18);
    assert_eq!(round([600, 600], [1200, 1200]), 32);
    assert_eq!((round([600, 600], [600, 600]), round([100, 100], [900, 900])), (8, 64));
    for all in [8, 18, 32, 64] {
        let list: Vec<_> = (0..all).map(|k| nudge(k, all)).collect();
        assert!(list.iter().flatten().all(|v| (-0.5..0.5).contains(v)));
        assert!(list.iter().enumerate().all(|(i, a)| list[..i].iter().all(|b| a != b)));
        for axis in 0..2 {
            let middle = list.iter().map(|n| n[axis]).sum::<f64>() / f64::from(all);
            assert!(middle.abs() < 0.08, "{all}: {middle}");
        }
        // 한 바퀴를 돌면 처음으로 돌아온다.
        assert_eq!(nudge(all, all), nudge(0, all));
    }
    assert_eq!([1, 2, 3, 4].map(|k| halton(k, 2)), [0.5, 0.25, 0.75, 0.125]);
}

/// 멈춘 그림을 장마다 밀어 찍으면 제자리에서 고와진다. 민 쪽을 거꾸로 알리면 더 흐리다.
///
/// 섞기는 밝은 표본을 덜 쳐서 밝은 쪽이 줄어든다. 밝고 어두운 쪽을 뒤집으면 그 치우침만 반대가 되므로, 두 모서리의
/// 가운데가 그림의 자리이고 둘의 차이의 반이 밝기의 치우침이다.
#[test]
#[ignore = "GPU가 필요하다"]
fn a_still_line_stays_and_gets_finer() {
    let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let (device, queue) = (&renderer.gpu.device, &renderer.gpu.queue);
    println!("늘릴 수 있는 배율 {:?}", reach(device));
    let (size, shown) = ([400u32, 300], [600u32, 450]);
    let make = |format, usage| {
        device.create_texture(&g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING | usage,
            view_formats: &[],
        })
    };
    let depth = make(DEPTH, g::TextureUsages::empty());
    let motion = make(motion::FORMAT, g::TextureUsages::COPY_DST);
    let fill = |to: &g::Texture, texel: usize, row: Vec<u8>| {
        assert_eq!(row.len(), size[0] as usize * texel);
        let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row.len() as u32), rows_per_image: None };
        queue.write_texture(to.as_image_copy(), &row.repeat(size[1] as usize), layout, to.size());
    };
    fill(&motion, 4, vec![0; size[0] as usize * 4]);
    // 작은 그림의 150.3에서 어두워지고, 250.7에 화소의 반이 안 되는 가는 줄이 있다. `dark`면 밝고 어두운 쪽을 뒤집는다.
    let pattern = |x: f64, dark: bool| if (x < 150.3 || (250.7..251.1).contains(&x)) != dark { 0.9 } else { 0.1 };
    let grow = 1.5;
    let ideal = |o: usize, dark| (0..64).map(|k| pattern((o as f64 + (f64::from(k) + 0.5) / 64.) / grow, dark)).sum::<f64>() / 64.;
    let error = |way: f64, dark: bool| {
        let mut gather = Gather::new(device, &depth, shown).expect("scaler");
        assert!(gather.settling());
        for k in 0..gather.round * 2 {
            let nudge = gather.step();
            let half = |v: f64| texture::to_half(v as f32).to_le_bytes();
            // 그림을 민 만큼 화소의 가운데는 왼쪽의 것을 찍는다.
            let row = (0..size[0]).flat_map(|x| {
                let v = pattern(f64::from(x) + 0.5 - nudge[0], dark);
                [v, v, v, 1.].map(half).concat()
            });
            fill(gather.lit.texture(), 8, row.collect());
            let mut encoder = device.create_command_encoder(&Default::default());
            encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: None,
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &depth.create_view(&Default::default()),
                    depth_ops: Some(g::Operations { load: g::LoadOp::Clear(0.5), store: g::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            let made = gather.encode(device, &mut encoder, &motion, nudge.map(|v| v * way), 1., k == 0);
            queue.submit([encoder.finish(), made]);
            renderer.wait();
        }
        assert!(!gather.settling());
        let bytes = renderer.read(gather.grown.texture(), 8);
        let middle = &bytes[shown[0] as usize * 8 * 225..][..shown[0] as usize * 8];
        let got: Vec<f64> = middle.as_chunks::<8>().0.iter().map(|p| f64::from(texture::from_half(u16::from_le_bytes([p[0], p[1]])))).collect();
        let edge = 100. + got[100..340].iter().map(|v| (if dark { 0.9 - v } else { v - 0.1 }) / 0.8).sum::<f64>();
        let off = got.iter().enumerate().skip(20).take(560).map(|(o, v)| (v - ideal(o, dark)).abs()).sum::<f64>();
        println!("부호 {way}, 왼쪽이 {}: 모서리 {edge:.2}(바른 자리 {:.2}), 어긋남 {off:.3}", if dark { "어두움" } else { "밝음" }, 150.3 * grow);
        (edge, off)
    };
    let [(place, bias, right), (_, _, wrong)] = [1., -1.].map(|way| {
        let ((a, x), (b, y)) = (error(way, false), error(way, true));
        let (place, bias) = ((a + b) / 2. - 150.3 * grow, (b - a) / 2.);
        println!("부호 {way}: 자리의 어긋남 {place:.3}, 밝은 쪽이 줄어든 폭 {bias:.3} 화소");
        (place, bias, x + y)
    });
    // 곧은 세로줄 하나를 표본 하나로 찍은 이 무늬는 왼쪽으로 0.42화소 치우친다. 까닭은 모른다. 실제 장면을 끈 그림과 견주면
    // 0.04화소 안이다.
    assert!(place.abs() < 0.5, "자리 {place}");
    // 한쪽만 잰 치우침이 0.58이었다. 화면의 한 화소를 넘지 않게 지킨다.
    assert!(bias.abs() < 0.8, "밝기 {bias}");
    assert!(right < wrong, "{right} {wrong}");
    // 배율을 넘으면 만들지 않는다.
    assert!(Gather::new(device, &depth, size.map(|v| v * 12)).is_none());
}

/// 비는 장마다 다른 곳에 있어 앞 장들과 섞으면 지워진다. 시간 방식에서도 네 표본으로 그린 것만큼 보이고, 가까운 벽에 가린다.
#[test]
#[ignore = "GPU가 필요하다"]
fn the_rain_is_not_gathered_away() {
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    renderer.reach = reach(&renderer.gpu.device);
    assert!(renderer.reach.is_some());
    let kit = Surfaces::open();
    renderer.begin(&kit);
    // 화면의 왼쪽 반을 눈앞에서 가린다.
    let wall = kit.set("temporal test wall", Material { color: rgb(0.1, 0.1, 0.1), side: Side::Double, ..Material::basic() });
    let mut model = Model::default();
    let node = model.node(0, *Matrix4::new().make_translation(-5., 0., -0.3));
    model.push(Draw { node, culled: false, ..Draw::new(PlaneGeometry(&[10., 10.]), wall) });
    renderer.insert(model);
    renderer.settle();

    let (size, shown) = ([800u32, 450], [1200u32, 675]);
    let position = v3(0., 0., 0.);
    let eye = Eye { position, rotation: Quaternion::default(), fov: 60., aspect: 16. / 9., near: 0.1, far: 1000. };
    let lighting = Lighting {
        sun: Sun { position: v3(4., 7., -6.), extent: 24., far: 60., ..Sun::default() },
        backdrop_color: rgb(0.05, 0.05, 0.05),
        backdrop_intensity: 1.,
        exposure: 1.,
        daylight: 1.,
        outside: 1.,
        ..Lighting::default()
    };
    let field = Field {
        snow: false,
        color: rgb(0.6, 0.7, 0.8),
        amount: 1.,
        dense: 1.,
        speed: 20.,
        roof_y: -100.,
        track: [0., 0., 0., -1.],
        opening: [-40., 40.],
        platform: [0.; 3],
        sky: [[0.; 4]; 3],
        half_coach: [1.; 2],
        coaches: [[0.; 4]; 12],
        car_count: 0,
    };
    let clouds = Some(Clouds { horizon: rgb(0.05, 0.05, 0.05), cover: 0., texture: 0. });
    let mut shoot = |way, field| {
        renderer.upscale = way;
        let weather = WeatherEffects { clouds, field, ..WeatherEffects::default() };
        // 한 바퀴를 다 모은다.
        for k in 0..24 {
            let frame = Frame {
                eye: &eye,
                lighting: &lighting,
                weather: &weather,
                glass: None,
                seconds: 5. + f64::from(k) / 60.,
                mirror: None,
                feed: None,
                probe: position,
                settings: 0,
                hidden_from_probe: &[],
                size,
                low: false,
                grade: Default::default(),
            };
            let stats = renderer.frame(&frame, shown);
            renderer.wait();
            assert!(stats.skipped.is_empty(), "{:?}", stats.skipped);
        }
        assert_eq!(renderer.film.as_ref().is_some_and(|f| f.gather.is_some()), way == Upscale::Temporal);
        renderer.pixels()
    };
    // 비가 있고 없는 두 장의 차이의 평균. 가린 왼쪽과 열린 오른쪽을 따로 잰다.
    let mut fall = |way| {
        let (dry, wet) = (shoot(way, None), shoot(way, Some(field)));
        let middle = shown[0] as usize / 2;
        let mut sum = [0f64; 2];
        for (i, (a, b)) in dry.as_chunks::<4>().0.iter().zip(wet.as_chunks::<4>().0).enumerate() {
            let x = i % shown[0] as usize;
            // 가장자리의 몇 화소는 늘리는 방법마다 다르다.
            if x.abs_diff(middle) > 8 {
                sum[usize::from(x > middle)] += (0..3).map(|c| f64::from(a[c].abs_diff(b[c]))).sum::<f64>() / 3.;
            }
        }
        let [hidden, open] = sum.map(|v| v / f64::from(shown[1]) / (middle - 8) as f64);
        println!("{way:?}: 열린 쪽 {open:.3}, 가린 쪽 {hidden:.3}");
        [hidden, open]
    };
    let ([_, plain], [hidden, open]) = (fall(Upscale::Off), fall(Upscale::Temporal));
    assert!(plain > 0.1, "비가 보이지 않는다: {plain}");
    // 가는 줄을 찍는 화소의 크기가 달라 똑같지는 않다. 폭은 어림이다.
    assert!((0.6..1.7).contains(&(open / plain)), "{open} {plain}");
    assert!(hidden < 0.05 * open, "{hidden} {open}");
}

/// 갑자기 나타났다 사라지는 먼지. 앞 장들과 섞지 않으므로 나타난 그 장에 다 보이고, 사라진 뒤에 남지 않는다.
#[test]
#[ignore = "GPU가 필요하다"]
fn dust_leaves_no_trail() {
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    renderer.reach = reach(&renderer.gpu.device);
    assert!(renderer.reach.is_some());
    let kit = Surfaces::open();
    renderer.begin(&kit);
    let wall = kit.set("dust test wall", Material { color: rgb(0.1, 0.1, 0.1), side: Side::Double, ..Material::basic() });
    let dust = Material { color: rgb(0.6, 0.6, 0.6), transparent: true, depth_write: false, opacity: 0.5, airy: true, ..Material::basic() };
    let dust = kit.set("dust test puff", dust);
    let (mut back, mut puff) = (Model::default(), Model::default());
    let node = back.node(0, *Matrix4::new().make_translation(0., 0., -20.));
    back.push(Draw { node, culled: false, ..Draw::new(PlaneGeometry(&[90., 90.]), wall) });
    let node = puff.node(0, *Matrix4::new().make_translation(0., 0., -5.));
    puff.push(Draw { node, culled: false, order: 7., ..Draw::new(PlaneGeometry(&[2., 2.]), dust) });
    renderer.insert(back);
    let puff = renderer.insert(puff);
    renderer.settle();

    let (size, shown) = ([800u32, 450], [1200u32, 675]);
    let position = v3(0., 0., 0.);
    let eye = Eye { position, rotation: Quaternion::default(), fov: 60., aspect: 16. / 9., near: 0.1, far: 1000. };
    let lighting = Lighting {
        sun: Sun { position: v3(4., 7., -6.), extent: 24., far: 60., ..Sun::default() },
        backdrop_color: rgb(0.05, 0.05, 0.05),
        backdrop_intensity: 1.,
        exposure: 1.,
        daylight: 1.,
        outside: 1.,
        ..Lighting::default()
    };
    let weather = WeatherEffects::default();
    renderer.upscale = Upscale::Temporal;
    // `count`장을 그리고 한가운데의 밝기를 읽는다.
    let mut middle = |seen: bool, count: usize| {
        renderer.set_node_visible(puff, 0, seen);
        for _ in 0..count {
            let frame = Frame {
                eye: &eye,
                lighting: &lighting,
                weather: &weather,
                glass: None,
                seconds: 5.,
                mirror: None,
                feed: None,
                probe: position,
                settings: 0,
                hidden_from_probe: &[],
                size,
                low: false,
                grade: Default::default(),
            };
            let stats = renderer.frame(&frame, shown);
            renderer.wait();
            assert!(stats.skipped.is_empty(), "{:?}", stats.skipped);
        }
        assert!(renderer.film.as_ref().is_some_and(|f| f.gather.is_some()));
        f64::from(renderer.pixels()[(shown[1] as usize / 2 * shown[0] as usize + shown[0] as usize / 2) * 4])
    };
    let (bare, first, dusty, after) = (middle(false, 24), middle(true, 1), middle(true, 24), middle(false, 1));
    println!("없을 때 {bare}, 나타난 장 {first}, 오래 있을 때 {dusty}, 사라진 장 {after}");
    assert!(dusty > bare + 20., "먼지가 보이지 않는다");
    // 디더와 번짐의 몫만 봐준다.
    assert!((first - dusty).abs() < 4. && (after - bare).abs() < 4., "{bare} {first} {dusty} {after}");
}
