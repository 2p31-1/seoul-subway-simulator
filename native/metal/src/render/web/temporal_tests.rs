use super::*;
use crate::{scene::Renderer, texture};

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
    // 작은 그림의 150.3에서 어두워지고, 250.7에 화소의 반이 안 되는 가는 줄이 있다.
    let pattern = |x: f64| if x < 150.3 || (250.7..251.1).contains(&x) { 0.9 } else { 0.1 };
    let grow = 1.5;
    let ideal = |o: usize| (0..64).map(|k| pattern((o as f64 + (f64::from(k) + 0.5) / 64.) / grow)).sum::<f64>() / 64.;
    let error = |way: f64| {
        let mut gather = Gather::new(device, &depth, shown).expect("scaler");
        assert!(gather.settling());
        for k in 0..gather.round * 2 {
            let nudge = gather.step();
            let half = |v: f64| texture::to_half(v as f32).to_le_bytes();
            // 그림을 민 만큼 화소의 가운데는 왼쪽의 것을 찍는다.
            let row = (0..size[0]).flat_map(|x| {
                let v = pattern(f64::from(x) + 0.5 - nudge[0]);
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
        let edge = 100. + got[100..340].iter().map(|v| (v - 0.1) / 0.8).sum::<f64>();
        let off = got.iter().enumerate().skip(20).take(560).map(|(o, v)| (v - ideal(o)).abs()).sum::<f64>();
        println!("부호 {way}: 모서리 {edge:.2}(바른 자리 {:.2}), 어긋남 {off:.3}", 150.3 * grow);
        (edge, off)
    };
    let ((edge, right), (_, wrong)) = (error(1.), error(-1.));
    assert!((edge - 150.3 * grow).abs() < 0.4, "{edge}");
    assert!(right < wrong, "{right} {wrong}");
    // 배율을 넘으면 만들지 않는다.
    assert!(Gather::new(device, &depth, size.map(|v| v * 12)).is_none());
}
