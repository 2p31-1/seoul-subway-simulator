//! 웹 `src/scene/post.ts`의 `Film`. 셰이더 원문은 빌드 때 그 파일에서 가져온다.
use super::{
    blur::Blur,
    gate::Gate,
    gloss::{Floor, Gloss, Lens},
    gpu::{Fill, Gpu, Shape, Values, firm},
    motion::Moves,
    program::{FILM, Params},
    scn::Frame,
    shafts::{Beam, Shafts},
    temporal::Gather,
    upscale::{self, Upscale, Upscaler},
    windscreen::Windscreen,
};
use seoul_port::scene::{windscreen::Drops, world::cabin::Cabin};
use std::sync::Arc;
use wgpu as g;

pub const HDR: g::TextureFormat = g::TextureFormat::Rgba16Float;

/// 크기에 묶인 그림 버퍼.
pub struct Film {
    /// 장면을 그리는 크기.
    pub size: [u32; 2],
    /// 화면에 보이는 크기. 다르면 브라우저가 캔버스를 늘리듯 부호화된 값을 선형 보간한다.
    pub shown: [u32; 2],
    /// 화면의 흰색인 1을 넘는 값도 담는다.
    pub wide: bool,
    /// 늘리는 방법. 지원하지 않으면 골랐어도 [`Film::scaler`]나 [`Film::gather`]가 없다.
    pub way: Upscale,
    pub scaler: Option<Arc<Upscaler>>,
    /// 시간 방식으로 늘릴 때만 있다. 그때는 [`Film::develop`]이 화면 크기에서 돈다.
    pub gather: Option<Gather>,
    /// 화면보다 작게 그릴 때의 그림.
    small: Option<g::Texture>,
    stretch: g::RenderPipeline,
    pub samples: u32,
    /// 높은 화질이다.
    pub high: bool,
    pub colour: g::TextureView,
    pub depth: g::TextureView,
    /// 다중 표본을 합친 장면.
    pub scene: g::TextureView,
    pub linear_scene: g::Texture,
    /// 첫 표본만 남긴 깊이. [`Film::deep`]이거나 높은 화질일 때, 또는 앞유리가 젖었을 때 채운다.
    pub flat_depth: g::TextureView,
    /// 화질과 상관없이 [`Film::flat_depth`]를 채운다.
    pub deep: bool,
    glow: [g::TextureView; 2],
    occlusion: g::TextureView,
    pub output: g::Texture,
    resolve: g::RenderPipeline,
    /// 높은 화질에서만 있다.
    gloss: Option<Gloss>,
    linear: g::Sampler,
    nearest: g::Sampler,
}

impl Film {
    /// `old`는 크기가 바뀌기 전의 것이다. 거기 있는 파이프라인을 다시 써 화면이 멈추지 않게 한다.
    #[expect(clippy::too_many_arguments)]
    pub fn new(device: &g::Device, gate: &Gate, size: [u32; 2], shown: [u32; 2], samples: u32, high: bool, wide: bool, way: Upscale, old: Option<&Self>) -> Self {
        let display = if wide { HDR } else { g::TextureFormat::Rgba8Unorm };
        let made = |w: u32, h: u32, format, samples, extra| {
            device.create_texture(&g::TextureDescriptor {
                label: Some("film"),
                size: g::Extent3d {
                    width: w.max(1),
                    height: h.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: samples,
                dimension: g::TextureDimension::D2,
                format,
                usage: extra
                    | g::TextureUsages::RENDER_ATTACHMENT
                    | g::TextureUsages::TEXTURE_BINDING
                    | if samples == 1 {
                        g::TextureUsages::COPY_SRC
                    } else {
                        g::TextureUsages::empty()
                    },
                view_formats: if format == g::TextureFormat::Rgba8Unorm {
                    &[g::TextureFormat::Rgba8UnormSrgb]
                } else {
                    &[]
                },
            })
        };
        let texture = |w, h, format, samples| made(w, h, format, samples, g::TextureUsages::empty());
        let [w, h] = size;
        let view = |w, h, format, samples| texture(w, h, format, samples).create_view(&Default::default());
        let resolve = || {
        let module = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("depth resolve"),
            // WebGL의 깊이 블릿처럼 첫 표본을 고른다.
            source: g::ShaderSource::Wgsl(
                format!(
                    "@group(0) @binding(0) var depth: {};
                    @vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {{
                        return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
                    }}
                    @fragment fn first(@builtin(position) at: vec4f) -> @location(0) vec4f {{
                        return vec4f(textureLoad(depth, vec2u(at.xy), 0));
                    }}",
                    if samples > 1 {
                        "texture_depth_multisampled_2d"
                    } else {
                        "texture_depth_2d"
                    }
                )
                .into(),
            ),
        });
        firm(device, gate, "depth resolve", || device.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: Some("depth resolve"),
            layout: None,
            vertex: g::VertexState {
                module: &module,
                entry_point: Some("vertex"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(g::FragmentState {
                module: &module,
                entry_point: Some("first"),
                compilation_options: Default::default(),
                targets: &[Some(g::TextureFormat::R32Float.into())],
            }),
            multiview_mask: None,
            cache: None,
        }))
        };
        let stretch = || {
            let module = device.create_shader_module(g::ShaderModuleDescriptor {
                label: Some("stretch"),
                source: g::ShaderSource::Wgsl(
                    "@group(0) @binding(0) var image: texture_2d<f32>;
                    @group(0) @binding(1) var smp: sampler;
                    struct V { @builtin(position) at: vec4f, @location(0) uv: vec2f };
                    @vertex fn vertex(@builtin(vertex_index) i: u32) -> V {
                        let uv = vec2f(f32(i << 1u & 2u), f32(i & 2u));
                        return V(vec4f(uv.x * 2. - 1., 1. - uv.y * 2., 0., 1.), uv);
                    }
                    @fragment fn stretch(v: V) -> @location(0) vec4f {
                        return textureSampleLevel(image, smp, v.uv, 0.);
                    }"
                    .into(),
                ),
            });
            firm(device, gate, "stretch", || device.create_render_pipeline(&g::RenderPipelineDescriptor {
                label: Some("stretch"),
                layout: None,
                vertex: g::VertexState {
                    module: &module,
                    entry_point: Some("vertex"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(g::FragmentState {
                    module: &module,
                    entry_point: Some("stretch"),
                    compilation_options: Default::default(),
                    targets: &[Some(display.into())],
                }),
                multiview_mask: None,
                cache: None,
            }))
        };
        let depth = view(w, h, super::gpu::DEPTH, samples);
        let gather = (way == Upscale::Temporal).then(|| Gather::new(device, depth.texture(), shown)).flatten();
        let small = (shown != size && gather.is_none()).then(|| texture(w, h, display, 1));
        let grows = way == Upscale::Spatial && small.is_some();
        let output = made(shown[0], shown[1], display, 1, if grows { upscale::USAGE } else { g::TextureUsages::empty() });
        let scaler = small.as_ref().filter(|_| grows).and_then(|s| Upscaler::new(device, s, &output)).map(Arc::new);
        let scene = texture(w, h, HDR, 1);
        let sampler = |filter| {
            device.create_sampler(&g::SamplerDescriptor {
                mag_filter: filter,
                min_filter: filter,
                ..Default::default()
            })
        };
        Self {
            size,
            shown,
            wide,
            way,
            scaler,
            gather,
            small,
            stretch: old.filter(|f| f.wide == wide).map_or_else(stretch, |f| f.stretch.clone()),
            samples,
            high,
            colour: if samples > 1 {
                view(w, h, HDR, samples)
            } else {
                scene.create_view(&Default::default())
            },
            depth,
            scene: scene.create_view(&Default::default()),
            linear_scene: scene,
            flat_depth: view(w, h, g::TextureFormat::R32Float, 1),
            deep: false,
            glow: std::array::from_fn(|_| view(w >> 2, h >> 2, HDR, 1)),
            occlusion: view(w, h, g::TextureFormat::Rg16Float, 1),
            output,
            resolve: old.filter(|f| f.samples == samples).map_or_else(resolve, |f| f.resolve.clone()),
            gloss: high.then(|| Gloss::new(device, gate, size, old.and_then(|f| f.gloss.as_ref()))),
            linear: sampler(g::FilterMode::Linear),
            nearest: sampler(g::FilterMode::Nearest),
        }
    }

    /// 깊이의 표본을 하나로 줄이고, 비친 것과 빛줄기와 앞유리의 방울을 더한 장면을 돌려준다.
    /// `shine`는 광택에 주변을 비출 때 있고, 바닥을 골라 따로 그렸으면 그 그림도 담는다. `glass`는 앞유리가 젖었을 때만 있다.
    /// `blur`는 움직임 흐림을 켰을 때만 있다.
    /// `air`는 빛줄기를 켰고 보일 때만 있다. `air`의 끝은 전조등의 그림자 지도다.
<<<<<<< /Volumes/SSD1/scratch/metal-parity/claude1/merge-ours
    pub fn light(
        &self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, frame: &Frame, shine: Option<(&Lens, Option<&Floor>)>,
        air: Option<(&mut Shafts, &Beam, &g::TextureView)>, glass: Option<(&mut Windscreen, &Lens, &Drops)>,
    ) -> g::TextureView {
||||||| /Volumes/SSD1/scratch/metal-parity/claude1/merge-base
    #[expect(clippy::too_many_arguments)]
    pub fn develop(
        &self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, frame: &Frame, near: f64, far: f64, shine: Option<(&Lens, Option<&Floor>)>,
        air: Option<(&mut Shafts, &Beam, &g::TextureView)>, glass: Option<(&mut Windscreen, &Lens, &Drops)>, peak: f64,
    ) -> Option<g::CommandBuffer> {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let run = |gpu: &mut Gpu,
                       encoder: &mut g::CommandEncoder,
                       name: &str,
                       values: &[(&str, &[f64])],
                       textures: &[(&str, &g::TextureView, &g::Sampler)],
                       view: &g::TextureView,
                       format| {
            let params = Params::film(name);
            let shader = gpu
                .shader(&params, "", 0, &FILM[name])
                .unwrap_or_else(|e| panic!("{e}"));
            let values: Values = values.iter().map(|(k, v)| (k.to_string(), v.to_vec())).collect();
            gpu.fill(
                encoder,
                Fill {
                    label: name,
                    shader,
                    shape: Shape::Quad,
                    values: &values,
                    textures,
                    view,
                    format,
                },
            );
        };
=======
    #[expect(clippy::too_many_arguments)]
    pub fn develop(
        &self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, frame: &Frame, near: f64, far: f64, shine: Option<(&Lens, Option<&Floor>)>,
        air: Option<(&mut Shafts, &Beam, &g::TextureView)>, blur: Option<(&mut Moves, &mut Blur, &Lens, Option<&Cabin>)>, glass: Option<(&mut Windscreen, &Lens, &Drops)>, peak: f64,
    ) -> Option<g::CommandBuffer> {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let run = |gpu: &mut Gpu,
                       encoder: &mut g::CommandEncoder,
                       name: &str,
                       values: &[(&str, &[f64])],
                       textures: &[(&str, &g::TextureView, &g::Sampler)],
                       view: &g::TextureView,
                       format| {
            let params = Params::film(name);
            let shader = gpu
                .shader(&params, "", 0, &FILM[name])
                .unwrap_or_else(|e| panic!("{e}"));
            let values: Values = values.iter().map(|(k, v)| (k.to_string(), v.to_vec())).collect();
            gpu.fill(
                encoder,
                Fill {
                    label: name,
                    shader,
                    shape: Shape::Quad,
                    values: &values,
                    textures,
                    view,
                    format,
                },
            );
        };
>>>>>>> /Volumes/SSD1/scratch/metal-parity/claude1/merge-theirs
        if frame.high || glass.is_some() || self.deep {
            let source = gpu.device.create_bind_group(&g::BindGroupDescriptor {
                label: None,
                layout: &self.resolve.get_bind_group_layout(0),
                entries: &[g::BindGroupEntry {
                    binding: 0,
                    resource: g::BindingResource::TextureView(&self.depth),
                }],
            });
            {
                let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                    label: Some("depth resolve"),
                    color_attachments: &[Some(g::RenderPassColorAttachment {
                        view: &self.flat_depth,
                        depth_slice: None,
                        resolve_target: None,
                        ops: g::Operations {
                            load: g::LoadOp::Clear(g::Color::WHITE),
                            store: g::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                });
                pass.set_pipeline(&self.resolve);
                pass.set_bind_group(0, &source, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        // 광택 있는 재질이 보일 때만 비친 것을 더한다.
        let scene = match (&self.gloss, shine) {
            (Some(gloss), Some(shine)) if frame.high => {
                gloss.draw(gpu, encoder, &self.scene, &self.flat_depth, self.size, shine);
                &gloss.scene
            }
            _ => &self.scene,
        };
        // 앞유리의 방울에도 비치도록 먼저 더한다.
        if let Some((shafts, beam, map)) = air.filter(|_| frame.high) {
            shafts.draw(gpu, encoder, scene, &self.flat_depth, map, self.size, beam);
        }
        // 방울은 유리와 함께 움직이므로 흐린 장면 위에 또렷이 놓인다. 장면을 담는 두 그림 가운데 지금 쓰지 않는 쪽에
        // 그려 메모리를 더 들이지 않는다.
        let scene = match (blur, &self.gloss) {
            (Some((moves, blur, lens, cabin)), Some(gloss)) => {
                let stamp = gpu.stamp("움직임");
                moves.draw(&gpu.device, &gpu.gate, stamp, encoder, &self.flat_depth, self.size, lens);
                let out = if std::ptr::eq(scene, &self.scene) { &gloss.scene } else { &self.scene };
                if blur.draw(gpu, encoder, scene, out, &self.flat_depth, moves, self.size, lens, cabin) { out } else { scene }
            }
            _ => scene,
        };
        if let Some((windscreen, lens, drops)) = glass {
            windscreen.draw(gpu, encoder, scene, &self.flat_depth, self.size, lens, drops);
        }
        scene.clone()
    }

    /// 틈의 그늘을 [`Film::occlusion`]에 그린다. 그리지 않는 화질이면 거짓이다.
    fn occlude(&self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, frame: &Frame, near: f64, far: f64) -> bool {
        let shaded = frame.high && !frame.flat;
        if shaded {
            let [w, h] = self.size.map(f64::from);
            run(
                gpu,
                encoder,
                "occlusion",
                &[("px", &[1. / w, 1. / h]), ("planes", &[near, far]), ("radius", &[h * 0.085])],
                &[("zMap", &self.flat_depth, &self.nearest)],
                &self.occlusion,
                g::TextureFormat::Rg16Float,
            );
        }
        shaded
    }

    /// [`Film::light`]가 준 장면에 그늘을 넣어 앞의 장들과 합쳐 늘린다. 결과는 [`Gather::grown`]에 남는다.
    /// 돌려주는 명령은 `encoder`의 바로 뒤에 보낸다. `cut`이면 앞의 장들을 버린다.
    #[expect(clippy::too_many_arguments)]
    pub fn grow(
        &mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, frame: &Frame, near: f64, far: f64, scene: &g::TextureView, motion: &g::Texture,
        nudge: [f64; 2], cut: bool,
    ) -> Option<g::CommandBuffer> {
        let lit = self.gather.as_ref()?.lit.clone();
        let shaded = self.occlude(gpu, encoder, frame, near, far);
        let [w, h] = self.size.map(f64::from);
        run(
            gpu,
            encoder,
            "shade",
            &[("px", &[1. / w, 1. / h]), ("exposure", &[frame.exposure]), ("contrast", &[frame.contrast]), ("fx", &[shaded as u8 as f64])],
            &[("frame", scene, &self.nearest), ("occlusionMap", &self.occlusion, &self.nearest)],
            &lit,
            HDR,
        );
        Some(self.gather.as_mut()?.encode(&gpu.device, encoder, motion, nudge, frame.exposure, cut))
    }

    /// 장면에 번짐과 톤 곡선, 디더를 넣어 [`Film::output`]에 남긴다. 작게 그렸으면 늘린다.
    /// `peak`는 [`Film::wide`]일 때 가장 밝은 빛이 화면의 흰색의 몇 배인지다.
    /// 돌려주는 명령은 `encoder`의 바로 뒤에 보낸다.
    /// 시간 방식으로 늘렸으면 `scene`은 늘린 것이고 `nudge`는 그 장면을 밀어 그린 화소 수다.
    #[expect(clippy::too_many_arguments)]
    pub fn develop(
        &self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, frame: &Frame, near: f64, far: f64, scene: &g::TextureView, nudge: [f64; 2], peak: f64,
    ) -> Option<g::CommandBuffer> {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let pixel = [1. / w, 1. / h];
        let [a, b] = &self.glow;
        let small = [((self.size[0] >> 2).max(1)) as f64, ((self.size[1] >> 2).max(1)) as f64];
        run(
            gpu,
            encoder,
            "bright",
            &[("pixel", &pixel)],
            &[("inputFrame", scene, &self.linear)],
            a,
            HDR,
        );
        for k in if frame.high { &[0.8, 2.4][..] } else { &[1.5] } {
            run(
                gpu,
                encoder,
                "blur",
                &[("delta", &[k / small[0], 0.])],
                &[("inputFrame", a, &self.linear)],
                b,
                HDR,
            );
            run(
                gpu,
                encoder,
                "blur",
                &[("delta", &[0., k / small[1]])],
                &[("inputFrame", b, &self.linear)],
                a,
                HDR,
            );
        }
        // 늘린 장면에는 그늘이 이미 들어 있다.
        let shaded = self.gather.is_none() && self.occlude(gpu, encoder, frame, near, far);
        let dot = if self.gather.is_some() { self.shown.map(|v| 1. / f64::from(v)) } else { pixel };
        let nudge = [nudge[0] / w, nudge[1] / h];
        let (exposure, daylight, contrast) = ([frame.exposure], [frame.daylight], [frame.contrast]);
        let (fx, peak) = ([shaded as u8 as f64], [peak]);
        let mut values: Vec<(&str, &[f64])> =
            vec![("px", &dot), ("exposure", &exposure), ("daylight", &daylight), ("contrast", &contrast), ("fx", &fx)];
        if self.wide {
            values.push(("peak", &peak));
        }
        let mut textures = vec![("frame", scene, &self.linear), ("halo", a, &self.linear), ("occlusionMap", &self.occlusion, &self.nearest)];
        let mut name = if self.wide { "composite-wide" } else { "composite" };
        if let Some(gather) = self.gather.as_ref().filter(|_| self.wide) {
            values.push(("nudge", &nudge));
            textures.push(("mark", &gather.lit, &self.linear));
            name = "composite-wide-grown";
        }
        run(
            gpu,
            encoder,
            name,
            &values,
            &textures,
            &self
                .small
                .as_ref()
                .unwrap_or(&self.output)
                .create_view(&Default::default()),
            self.output.format(),
        );
        let small = self.small.as_ref()?;
        if let Some(scaler) = &self.scaler {
            return Some(scaler.encode(&gpu.device, encoder));
        }
        let pipeline = &self.stretch;
        let group = gpu.device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                g::BindGroupEntry {
                    binding: 0,
                    resource: g::BindingResource::TextureView(&small.create_view(&Default::default())),
                },
                g::BindGroupEntry {
                    binding: 1,
                    resource: g::BindingResource::Sampler(&self.linear),
                },
            ],
        });
        let output = self.output.create_view(&Default::default());
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: Some("stretch"),
            color_attachments: &[Some(g::RenderPassColorAttachment {
                view: &output,
                depth_slice: None,
                resolve_target: None,
                ops: g::Operations {
                    load: g::LoadOp::Clear(g::Color::BLACK),
                    store: g::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        None
    }
}

/// 후처리 한 단계.
fn run(
    gpu: &mut Gpu, encoder: &mut g::CommandEncoder, name: &str, values: &[(&str, &[f64])], textures: &[(&str, &g::TextureView, &g::Sampler)],
    view: &g::TextureView, format: g::TextureFormat,
) {
    let params = Params::film(name);
    let shader = gpu
        .shader(&params, "", 0, &FILM[name])
        .unwrap_or_else(|e| panic!("{e}"));
    let values: Values = values.iter().map(|(k, v)| (k.to_string(), v.to_vec())).collect();
    gpu.fill(
        encoder,
        Fill {
            label: name,
            shader,
            shape: Shape::Quad,
            values: &values,
            textures,
            view,
            format,
        },
    );
}

#[cfg(test)]
#[path = "film_tests.rs"]
mod tests;
