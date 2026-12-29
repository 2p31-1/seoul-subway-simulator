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

/// 한 크기와 형식의 보간기에 그림을 차례로 넣는다.
struct Bench<'a> {
    renderer: &'a Renderer,
    colour: g::Texture,
    motion: g::Texture,
    flat: g::TextureView,
    lens: Lens,
    between: Between,
}

/// 장면을 그린 크기, 어두운 쪽의 밝기, 한 장에 옆으로 가는 화소 수, 줄의 처음 자리.
const SIZE: [u32; 2] = [400, 300];
const DIM: f64 = 0.1;
const STEP: f64 = 8.;
const START: f64 = 100.;

fn half(v: f64) -> [u8; 2] {
    texture::to_half(v as f32).to_le_bytes()
}

impl<'a> Bench<'a> {
    fn new(renderer: &'a Renderer, shown: [u32; 2], format: g::TextureFormat) -> Self {
        let device = &renderer.gpu.device;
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
        let (colour, motion, flat) = (make(shown, format), make(SIZE, motion::FORMAT), make(SIZE, g::TextureFormat::R32Float));
        let between = Between::new(device, &renderer.gpu.gate, SIZE, &colour, None).expect("interpolator");
        assert!(between.fits(SIZE, &colour) && !between.fits(shown.map(|v| v + 1), &colour));
        let lens = Lens { view: DMat4::IDENTITY, projection: DMat4::perspective_rh_gl(1., 4. / 3., 0.1, 1000.), near: 0.1, far: 1000. };
        let out = Self { renderer, colour, motion, flat: flat.create_view(&Default::default()), lens, between };
        out.fill(&flat, &0.9f32.to_le_bytes().repeat((SIZE[0] * SIZE[1]) as usize));
        out
    }

    fn fill(&self, to: &g::Texture, bytes: &[u8]) {
        let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes.len() as u32 / to.height()), rows_per_image: None };
        self.renderer.gpu.queue.write_texture(to.as_image_copy(), bytes, layout, to.size());
    }

    fn wide(&self) -> bool {
        self.colour.format() == HDR
    }

    /// 텍스처에 담긴 뒤의 밝기.
    fn stored(&self, v: f64) -> f64 {
        if self.wide() { f64::from(texture::from_half(texture::to_half(v as f32))) } else { (v * 255.).round() / 255. }
    }

    /// `k`번째 그림을 넣고 가운데 장의 밝기를 자료의 줄 차례대로 받는다. `value`는 장면의 화소 자리에서 본 밝기이고
    /// `back`은 벡터의 가로다. 뒤의 값은 만든 장이 이번 장과 다른 평균이다. 0이면 이번 장을 그대로 내놓은 것이다.
    fn show(&mut self, k: u32, back: f64, cut: bool, value: &dyn Fn(f64, f64) -> f64) -> Option<(Vec<f64>, f64)> {
        let shown = [self.colour.width(), self.colour.height()];
        let grow = f64::from(shown[0]) / f64::from(SIZE[0]);
        let wide = self.wide();
        let mut now = vec![];
        for y in 0..shown[1] {
            for x in 0..shown[0] {
                let at = |s: f64| value((f64::from(x) + s) / grow, (f64::from(y) + 0.5) / grow);
                now.push([0.125, 0.375, 0.625, 0.875].map(at).iter().sum::<f64>() / 4.);
            }
        }
        let texel = |v: &f64| [*v, *v, *v, 1.].into_iter().flat_map(|v| if wide { half(v).to_vec() } else { vec![(v * 255.).round() as u8] }).collect::<Vec<_>>();
        self.fill(&self.colour, &now.iter().flat_map(texel).collect::<Vec<_>>());
        self.fill(&self.motion, &[half(back), half(0.)].concat().repeat((SIZE[0] * SIZE[1]) as usize));
        let made = self.between.encode(&self.renderer.gpu.device, &self.flat, &self.motion, &self.lens, [0.; 2], 1. + f64::from(k) / 60., cut);
        self.renderer.gpu.queue.submit(made);
        self.renderer.wait();
        if let Some(ms) = self.between.took() {
            println!("  보간 {ms:.2} ms");
        }
        let texel = if wide { 8 } else { 4 };
        let bytes = self.renderer.read(self.between.picture()?, texel);
        let value = |p: &[u8]| if wide { f64::from(texture::from_half(u16::from_le_bytes([p[0], p[1]]))) } else { f64::from(p[0]) / 255. };
        // `read`는 위에서 아래로 읽고, 자료의 0행은 아래쪽이다.
        let rows = bytes.chunks_exact((shown[0] * texel) as usize).rev();
        let got: Vec<f64> = rows.flat_map(|row| row.chunks_exact(texel as usize).map(value)).collect();
        let apart = got.iter().zip(&now).map(|(a, b)| (a - self.stored(*b)).abs()).sum::<f64>() / got.len() as f64;
        Some((got, apart))
    }
}

/// 화면을 돌리면 앞 크기의 장과 잇지 않고 새로 시작한다. 시간 방식과 함께 켜도 같다. 놓은 뒤에는 만든 장이 없다.
#[test]
#[ignore = "GPU와 macOS 26이 필요하다"]
fn a_turned_screen_starts_anew() {
    use crate::{frame::Frame, temporal, upscale::Upscale};
    use seoul_port::{
        geom::{Quaternion, rgb, v3},
        material::Surfaces,
        model::SceneSink,
        scene::{
            weather::WeatherEffects,
            world::{
                lighting::{Lighting, Sun},
                view::Eye,
            },
        },
    };
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    renderer.reach = temporal::reach(&renderer.gpu.device);
    let kit = Surfaces::open();
    renderer.begin(&kit);
    let position = v3(0., 0., 0.);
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
    let mut count = 0;
    // 한 장을 그리고, 가운데 장이 있으면 그 크기를 준다.
    let mut shoot = |renderer: &mut Renderer, [w, h]: [u32; 2]| {
        count += 1;
        renderer.clock = 1. + f64::from(count) / 60.;
        renderer.interpolate = true;
        let eye = Eye { position, rotation: Quaternion::default(), fov: 60., aspect: f64::from(w) / f64::from(h), near: 0.1, far: 1000. };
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
            size: [w * 2 / 3, h * 2 / 3],
            low: false,
            grade: Default::default(),
        };
        renderer.frame(&frame, [w, h]);
        renderer.wait();
        assert!(renderer.interpolate, "만들지 못했다");
        renderer.between().map(|t| [t.width(), t.height()])
    };
    for way in [Upscale::Off, Upscale::Spatial, Upscale::Temporal] {
        renderer.upscale = way;
        for size in [[600, 900], [900, 600]] {
            let made = [(); 4].map(|()| shoot(&mut renderer, size));
            assert_eq!(made, [None, None, Some(size), Some(size)], "{way:?}");
        }
    }
    renderer.drop_between();
    assert!(renderer.between().is_none() && !renderer.interpolate);
    assert_eq!([(); 3].map(|()| shoot(&mut renderer, [900, 600])), [None, None, Some([900, 600])]);
}

/// 크기가 같은 칸마다 밝기가 다른 무늬. 0부터 1까지다.
fn speckle(x: f64, y: f64) -> f64 {
    let cell = |v: f64, wide: f64| (v / wide).floor() as i64 as u64;
    let mut h = cell(x, 13.).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ cell(y, 9.).wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    h = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    ((h ^ (h >> 32)) & 0xffff) as f64 / 65535.
}

/// 무늬가 이번 장보다 옆으로 몇 화소 밀려 있는지. 장면의 화소 수이고, 가운데 장이면 간 거리의 반만큼 음수다.
fn slip(got: &[f64], shown: [u32; 2], value: &dyn Fn(f64, f64) -> f64) -> f64 {
    let grow = f64::from(shown[0]) / f64::from(SIZE[0]);
    let off = |by: f64| {
        let mut sum = 0.;
        for y in (15..shown[1] - 15).step_by(15) {
            for x in (40..shown[0] - 40).step_by(3) {
                let at = |s: f64| value((f64::from(x) + s) / grow - by, (f64::from(y) + 0.5) / grow);
                let want = [0.125, 0.375, 0.625, 0.875].map(at).iter().sum::<f64>() / 4.;
                sum += (got[(y * shown[0] + x) as usize] - want).powi(2);
            }
        }
        sum
    };
    (-48..=48).map(|k| f64::from(k) / 4.).map(|by| (off(by), by)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1
}

/// 옆으로 간 무늬가 가운데 장에서는 간 거리의 반에 있다. 화면이 장면보다 커도 벡터는 장면의 화소 수다.
/// 흰색을 넘는 밝기도 남는다. 끊긴 장의 앞에는 만들지 않는다.
///
/// 줄 하나뿐인 벽은 맞출 무늬가 거의 없다. 자리는 무늬로 단언하고, 벽의 모서리는 재어 찍되 두 장 사이를 벗어나지 않는지만 본다.
#[test]
#[ignore = "GPU와 macOS 26이 필요하다"]
fn a_moving_edge_is_halfway_between() {
    let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    assert_eq!(lack(&renderer.gpu.device), None);
    let mut wrong = vec![];
    for (shown, format, bright) in [(SIZE, g::TextureFormat::Rgba8Unorm, 0.9), ([600, 450], g::TextureFormat::Rgba8Unorm, 0.9), ([600, 450], HDR, 1.9)] {
        let grow = f64::from(shown[0]) / f64::from(SIZE[0]);
        println!("{shown:?} {format:?}");
        let mut bench = Bench::new(&renderer, shown, format);
        let raw = &bench.between.engine.raw;
        // SAFETY: macOS 27의 머리 파일에 있는 속성을 있을 때만 읽는다.
        unsafe {
            let new: bool = msg_send![raw, respondsToSelector: objc2::sel!(contentWidth)];
            if new {
                let area: [usize; 2] = [msg_send![raw, contentWidth], msg_send![raw, contentHeight]];
                println!("  읽는 넓이 {area:?}");
            }
        }

        let line = |k: u32| move |x: f64, _: f64| if x < START + STEP * f64::from(k) { bright } else { DIM };
        assert!(bench.show(0, 0., false, &line(0)).is_none(), "앞 장이 없다");
        let (low, high) = (bench.stored(DIM), bench.stored(bright));
        assert!(bench.show(1, -STEP, false, &line(1)).is_none(), "이은 뒤의 첫 짝은 이번 장과 같다");
        for k in 2..6 {
            let (got, apart) = bench.show(k, -STEP, false, &line(k)).expect("a picture between");
            let row = &got[(shown[1] / 2 * shown[0]) as usize..][..shown[0] as usize];
            let (edge, light) = (row.iter().map(|v| (v - low) / (high - low)).sum::<f64>() / grow, row[20]);
            let now = START + STEP * f64::from(k);
            println!("  벽 {k}: 모서리 {edge:.2}(앞 {:.0}, 가운데 {:.0}, 이번 {now:.0}), 밝기 {light:.3}, 이번 장과의 차이 {apart:.5}", now - STEP, now - STEP / 2.);
            if edge < now - STEP - 1. || edge > now + 1. {
                wrong.push(format!("{shown:?} {format:?} 벽 {k}: 모서리 {edge}"));
            }
            if (light - bright).abs() >= 0.05 * bright {
                wrong.push(format!("{shown:?} {format:?} 벽 {k}: 밝기 {light}"));
            }
        }
        assert!(bench.show(6, -STEP, true, &line(6)).is_none(), "이어지지 않는다");
        assert!(bench.show(7, -STEP, false, &line(7)).is_none());
        assert!(bench.show(8, -STEP, false, &line(8)).is_some());
        assert!(bench.show(60, -STEP, false, &line(60)).is_none(), "너무 오래 뒤의 장이다");

        // 앞 장을 가리키는 벡터와 그 반대. 이런 무늬는 보간기가 벡터 없이도 맞추어 자리로는 부호를 가리지 못한다. 부호는
        // motion_tests.rs가 지킨다.
        for back in [-STEP, STEP] {
            let mut bench = Bench::new(&renderer, shown, format);
            let board = |k: u32| move |x: f64, y: f64| DIM + (bright - DIM) * speckle(x - STEP * f64::from(k), y);
            assert!(bench.show(0, 0., false, &board(0)).is_none());
            assert!(bench.show(1, back, false, &board(1)).is_none());
            for k in 2..6 {
                let (got, apart) = bench.show(k, back, false, &board(k)).expect("a picture between");
                let by = slip(&got, shown, &board(k));
                println!("  무늬 {k}, 벡터 {back:+}: 이번 장에서 {by:+.2}(바른 자리 {:+.2}), 이번 장과의 차이 {apart:.5}", -STEP / 2.);
                if back < 0. && (by + STEP / 2.).abs() > 1. {
                    wrong.push(format!("{shown:?} {format:?} 무늬 {k}: {by}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
