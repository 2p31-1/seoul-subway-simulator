//! 밉의 치우침. 작게 그려 늘리는 동안 재질의 그림을 화면 크기로 그릴 때와 같은 밉에서 읽게 한다.
//!
//! Metal의 샘플러에 적는 `lodBias`는 듣지 않아(M2 Pro, macOS 27.0.1) 셰이더에서 치우친다. 끈 때의 셰이더는 그대로
//! 두고, 켠 동안 본 화면에 보이는 것만 치우쳐 읽는 짝(`Params::sharp`)을 뒤에서 만들어 다 된 것부터 바꿔 쓴다. 그때까지는
//! 원래 것으로 그리므로 켜는 순간에 기다리지 않는다. 치우침은 유니폼이라 배율이 바뀌어도 짝은 그대로다.
use super::{
    gate::Gate,
    gpu::{Shader, State, build},
    program::{Params, Source},
    ready::translate,
    warm::{behind, survive},
};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc,
    },
};
use wgpu as g;

/// `size`로 그려 `shown`으로 늘릴 때의 치우침. 화면보다 작지 않으면 0이다. 크기를 반올림해 생기는 작은 차이로
/// 값이 흔들리지 않게 1/32씩 끊는다. 한 단계보다 더 또렷하면 자갈과 철망이 반짝이므로 거기서 멈춘다.
pub fn of(size: [u32; 2], shown: [u32; 2]) -> f32 {
    let ratio = f64::from(size[0].max(1)) / f64::from(shown[0].max(1));
    ((ratio.log2().clamp(-1., 0.) * 32.).round() / 32.) as f32
}

/// 만들 짝 하나.
pub struct Ask {
    /// 원래 파이프라인의 번호.
    pub plain: usize,
    pub params: Params,
    pub key: String,
    pub origin: u64,
    pub source: Source,
    /// 원래 파이프라인의 것. 셰이더의 번호는 쓰지 않는다.
    pub state: State,
}

type Made = (Ask, Result<(Shader, g::RenderPipeline), String>);

/// 짝을 만드는 스레드 하나. 급하지 않으므로 화면을 그리는 스레드와, 처음 나온 물체의 셰이더를 만드는 스레드에 자리를
/// 내준다. 놓으면 남은 것은 만들지 않는다.
pub struct Maker {
    ask: mpsc::Sender<Ask>,
    got: mpsc::Receiver<Made>,
    left: usize,
    stop: Arc<AtomicBool>,
}

impl Maker {
    pub fn new(device: g::Device, gate: Arc<Gate>) -> Self {
        let (ask, jobs) = mpsc::channel::<Ask>();
        let (give, got) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let work = move || {
            behind();
            // 파이프라인만 다른 것이 셰이더를 나눠 쓴다.
            let mut shaders: HashMap<(Params, u64), Shader> = HashMap::new();
            while let Ok(ask) = jobs.recv() {
                if stopped.load(Relaxed) {
                    return;
                }
                let made = survive(|| {
                    let name = (ask.params.clone(), ask.origin);
                    let shader = match shaders.get(&name) {
                        Some(shader) => shader.clone(),
                        None => {
                            let program = translate(&ask.params, &ask.key, ask.origin, &ask.source)?;
                            let shader = Shader::new(&device, &ask.key, program);
                            shaders.insert(name, shader.clone());
                            shader
                        }
                    };
                    let pipeline = build(&device, &gate, &shader, &ask.state);
                    Ok((shader, pipeline))
                });
                if give.send((ask, made)).is_err() {
                    return;
                }
            }
        };
        std::thread::Builder::new().name("sharper".into()).spawn(work).expect("shader compiler");
        Self { ask, got, left: 0, stop }
    }

    pub fn ask(&mut self, ask: Ask) {
        self.left += 1;
        self.ask.send(ask).expect("shader compiler");
    }

    pub fn left(&self) -> usize {
        self.left
    }

    pub fn collect(&mut self, wait: bool) -> Vec<Made> {
        let mut out = vec![];
        while self.left > 0 {
            let next = if wait { self.got.recv().ok() } else { self.got.try_recv().ok() };
            let Some(made) = next else {
                break;
            };
            self.left -= 1;
            out.push(made);
        }
        out
    }
}

impl Drop for Maker {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        frame::Frame,
        gpu::{Fill, Gpu, Shape, Values},
        scene::Renderer,
        texture::{self, Look},
        upscale::{self, Upscale},
    };
    use seoul_port::{
        canvas::Canvas,
        geom::{Matrix4, PlaneGeometry, Quaternion, rgb, v3},
        material::{Material, Side, Surfaces},
        model::{Draw, Model, SceneSink},
        scene::{
            weather::WeatherEffects,
            world::{
                lighting::{Lighting, Sun},
                view::Eye,
            },
        },
        texture::Texture,
    };

    #[test]
    fn a_smaller_picture_reads_sharper_levels() {
        assert_eq!(of([1206, 2622], [1206, 2622]), 0.);
        assert_eq!(of([2412, 5244], [1206, 2622]), 0.);
        assert_eq!(of([603, 1311], [1206, 2622]), -1.);
        assert_eq!(of([400, 870], [1206, 2622]), -1.);
        assert!((of([804, 1748], [1206, 2622]) - (2f32 / 3.).log2()).abs() <= 1. / 64.);
        // 반올림으로 한 화소 달라져도 같다.
        assert_eq!(of([928, 2017], [1206, 2622]), of([927, 2016], [1206, 2622]));
    }

    /// 첫 밉만 검은 그림을 반으로 줄여 그린다. 치우치지 않으면 흰 둘째 밉을, 한 단계 치우치면 첫 밉을 읽는다.
    /// 재질의 셰이더처럼 GLSL에서 옮긴 것으로 그린다.
    #[test]
    fn wgpu_samples_with_the_bias() {
        let adapter = pollster::block_on(g::Instance::default().request_adapter(&Default::default())).unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&Renderer::device(&adapter))).unwrap();
        let mut gpu = Gpu::new(device.clone(), queue.clone());
        let make = |side: u32, levels, usage| {
            device.create_texture(&g::TextureDescriptor {
                label: None,
                size: g::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
                mip_level_count: levels,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format: g::TextureFormat::Rgba8Unorm,
                usage,
                view_formats: &[],
            })
        };
        let picture = make(128, 8, g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST);
        for level in 0..8u32 {
            let side = 128u32 >> level;
            queue.write_texture(
                g::TexelCopyTextureInfo { mip_level: level, ..picture.as_image_copy() },
                &vec![if level == 0 { 0 } else { 255 }; (side * side * 4) as usize],
                g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(side * 4), rows_per_image: None },
                g::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
            );
        }
        let picture = picture.create_view(&Default::default());
        // `bias`가 없으면 끈 때의 셰이더로 그린다.
        let mut shade = |(origin, read): (u64, &str), look: &Look, bias: Option<f32>| {
            let source = Source {
                vertex: "varying vec2 vUv; void main(){vUv=uv;gl_Position=vec4(position.xy,0.,1.);}".into(),
                fragment: format!("uniform sampler2D map; varying vec2 vUv; void main(){{gl_FragColor={read};}}").into(),
                defines: Default::default(),
            };
            let params = Params { sharp: bias.is_some(), ..Params::film("bias test") };
            let shader = gpu.shader(&params, "", origin, &source).unwrap();
            let target = make(64, 1, g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC);
            let view = target.create_view(&Default::default());
            let values: Values = bias.map(|b| ("web_sharp".to_string(), vec![f64::from(b)])).into_iter().collect();
            let mut encoder = device.create_command_encoder(&Default::default());
            gpu.fill(
                &mut encoder,
                Fill {
                    label: "bias test",
                    shader,
                    shape: Shape::Quad,
                    values: &values,
                    textures: &[("map", &picture, &texture::sampler(&device, look))],
                    view: &view,
                    format: g::TextureFormat::Rgba8Unorm,
                },
            );
            let read = device.create_buffer(&g::BufferDescriptor { label: None, size: 256 * 64, usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ, mapped_at_creation: false });
            let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: None };
            encoder.copy_texture_to_buffer(target.as_image_copy(), g::TexelCopyBufferInfo { buffer: &read, layout }, target.size());
            queue.submit([encoder.finish()]);
            read.map_async(g::MapMode::Read, .., |r| r.unwrap());
            device.poll(g::PollType::wait_indefinitely()).unwrap();
            read.slice(..).get_mapped_range().unwrap().to_vec()[256 * 32 + 128]
        };
        let look = Look { mipmaps: true, mip: Some(g::MipmapFilterMode::Linear), ..Look::PANORAMA };
        let own = (1, "texture2D( map, vUv )");
        // 건물의 벽은 미분을 스스로 준다.
        let given = (2, "textureGrad( map, vUv, vec2( 1. / 64., 0. ), vec2( 0., 1. / 64. ) )");
        for read in [own, given] {
            for anisotropy in [1, 4] {
                let look = Look { anisotropy, ..look };
                let shades = [None, Some(0.), Some(-0.5), Some(-1.)].map(|bias| shade(read, &look, bias));
                println!("{} 비등방 {anisotropy}: 끈 때와 치우침 0, -0.5, -1의 밝기 {shades:?}", read.1);
                assert!(shades[0] > 250 && shades[1] == shades[0], "{shades:?}");
                assert!((100..156).contains(&shades[2]) && shades[3] < 5, "{shades:?}");
            }
        }
        // 밉을 쓰지 않는 그림은 첫 단계만 읽는다.
        assert_eq!(shade(own, &Look { mip: None, ..look }, Some(-1.)), 0);
    }

    /// 켠 첫 장은 원래 셰이더로 그리고 짝이 다 되면 바꾼다. 크기가 바뀌어도 새로 만들지 않고, 끄면 처음의 화소로 돌아온다.
    #[test]
    #[ignore = "GPU가 필요하다"]
    fn the_twin_takes_over_when_it_is_ready() {
        let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
        assert!(upscale::supported(&renderer.gpu.device));
        renderer.reach = upscale::reach(&renderer.gpu.device);
        let kit = Surfaces::open();
        renderer.begin(&kit);
        // 네 칸마다 밝기가 바뀌는 무늬. 한 단계 먼 밉에서는 옅어진다.
        let side = 1024;
        let pixels = (0..side * side).flat_map(|i| if (i % side / 4 + i / side / 4) % 2 == 0 { [230, 230, 230, 255] } else { [30, 30, 30, 255] }).collect();
        let map = Texture { srgb: true, ..Texture::canvas(Canvas { width: side, height: side, pixels }) };
        let wall = kit.set("sharp test wall", Material { map: Some(Arc::new(map)), side: Side::Double, ..Material::basic() });
        let mut model = Model::default();
        let node = model.node(0, *Matrix4::new().make_translation(0., 0., -7.));
        model.push(Draw { node, culled: false, ..Draw::new(PlaneGeometry(&[10., 10.]), wall) });
        renderer.insert(model);
        renderer.settle();

        let shown = [1200u32, 675];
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
        // 그린 화소, 짝의 셰이더 수, 파이프라인 수, 남은 일이 있는지.
        let mut shoot = |way, size| {
            renderer.upscale = way;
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
            let twins = renderer.gpu.shaders.iter().filter(|s| s.variant.0.sharp).count();
            (renderer.pixels(), twins, renderer.gpu.pipelines(), renderer.gpu.makes_twins())
        };
        let small = [800, 450];
        shoot(Upscale::Off, small);
        let off = shoot(Upscale::Off, small);
        assert_eq!((off.1, off.3), (0, false));
        let first = shoot(Upscale::Spatial, small);
        assert_eq!((first.1, first.3), (0, true));
        let sharp = shoot(Upscale::Spatial, small);
        assert_eq!((sharp.1, sharp.2, sharp.3), (1, first.2 + 1, false));
        assert!(sharp.0 != first.0, "치우쳐도 그림이 같다");
        // 자동 화질이 크기를 바꾼다.
        let other = shoot(Upscale::Spatial, [960, 540]);
        assert_eq!((other.1, other.2, other.3), (1, sharp.2, false));
        // 시간 방식은 표본 수가 달라 파이프라인만 더 만들고 셰이더는 함께 쓴다.
        assert!(shoot(Upscale::Temporal, small).3);
        let gathered = shoot(Upscale::Temporal, small);
        assert_eq!((gathered.1, gathered.3), (1, false));
        shoot(Upscale::Off, small);
        let back = shoot(Upscale::Off, small);
        assert_eq!((back.1, back.3), (1, false));
        assert!(back.0 == off.0, "끈 그림이 처음과 다르다");
    }
}
