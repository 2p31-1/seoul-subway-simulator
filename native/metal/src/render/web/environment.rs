//! 환경맵. three.js `PMREMGenerator`와 `CubeCamera`의 순서를 그대로 따른다.
use super::{
    gpu::{Fill, Gpu, Shape, Values},
    program::{FILM, LIBRARY, Params, Source},
    texture::Mipper,
};
use glam::{DMat4, DVec3};
use wgpu as g;

const HALF: g::TextureFormat = g::TextureFormat::Rgba16Float;

/// 미리 거칠기별로 걸러 둔 큐브맵.
pub struct Filtered {
    pub view: g::TextureView,
    pub(super) texture: g::Texture,
    pub size: u32,
    pub lods: u32,
}

/// WebGL 좌표계의 `CubeCamera` 여섯 방향. 화각이 -90도라 상이 뒤집힌다.
pub fn face(k: u32, near: f64, far: f64) -> (DMat4, DMat4) {
    let (target, up) = [
        (DVec3::X, DVec3::Y),
        (DVec3::NEG_X, DVec3::Y),
        (DVec3::Y, DVec3::NEG_Z),
        (DVec3::NEG_Y, DVec3::Z),
        (DVec3::Z, DVec3::Y),
        (DVec3::NEG_Z, DVec3::Y),
    ][k as usize];
    (
        DMat4::look_at_rh(DVec3::ZERO, target, up),
        DMat4::perspective_rh_gl(-std::f64::consts::FRAC_PI_2, 1., near, far),
    )
}

/// 여러 프레임에 나눠 거르는 큐브맵.
pub struct Sifting {
    source: g::TextureView,
    out: g::Texture,
    size: u32,
    step: usize,
}

pub struct Filters {
    /// 거르는 동안 명령을 나눠 제출한다([`Gpu::turn`]). 같은 명령 버퍼에 아직 유니폼을 올리지 않은
    /// 다른 패스가 있으면 안 되므로 프레임을 시작할 때만 켠다.
    pub apart: bool,
    pub(super) mipper: Mipper,
    /// 큐브 사이를 잇는 선형 샘플러.
    pub smooth: g::Sampler,
    panorama: g::Sampler,
}

fn values(k: u32) -> Values {
    let (view, projection) = face(k, 1., 10.);
    let m = |m: DMat4| m.to_cols_array().to_vec();
    Values::from([
        ("modelMatrix".into(), m(DMat4::IDENTITY)),
        ("modelViewMatrix".into(), m(view)),
        ("viewMatrix".into(), m(view)),
        ("projectionMatrix".into(), m(projection)),
    ])
}

impl Filters {
    pub fn new(device: &g::Device) -> Self {
        let linear = g::SamplerDescriptor {
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            mipmap_filter: g::MipmapFilterMode::Linear,
            ..Default::default()
        };
        Self {
            apart: false,
            mipper: Mipper::new(device),
            smooth: device.create_sampler(&linear),
            panorama: device.create_sampler(&linear),
        }
    }

    fn cube(device: &g::Device, size: u32, lods: u32) -> g::Texture {
        device.create_texture(&g::TextureDescriptor {
            label: Some("cube"),
            size: g::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 6,
            },
            mip_level_count: lods,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: HALF,
            usage: g::TextureUsages::TEXTURE_BINDING
                | g::TextureUsages::RENDER_ATTACHMENT
                // 시험에서 화소를 읽는다.
                | if cfg!(test) { g::TextureUsages::COPY_SRC } else { g::TextureUsages::empty() },
            view_formats: &[],
        })
    }

    pub fn view(texture: &g::Texture) -> g::TextureView {
        texture.create_view(&g::TextureViewDescriptor {
            dimension: Some(g::TextureViewDimension::Cube),
            ..Default::default()
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn faces(
        gpu: &mut Gpu,
        encoder: &mut g::CommandEncoder,
        target: &g::Texture,
        lod: u32,
        name: &str,
        source: &Source,
        extra: &[(&str, f64)],
        textures: &[(&str, &g::TextureView, &g::Sampler)],
        sides: std::ops::Range<u32>,
    ) {
        let params = Params::faces(name);
        let shader = gpu
            .shader(&params, "", 0, source)
            .unwrap_or_else(|e| panic!("{e}"));
        for k in sides {
            let mut values = values(k);
            for (name, v) in extra {
                values.insert(name.to_string(), vec![*v]);
            }
            let view = target.create_view(&g::TextureViewDescriptor {
                dimension: Some(g::TextureViewDimension::D2),
                base_array_layer: k,
                array_layer_count: Some(1),
                base_mip_level: lod,
                mip_level_count: Some(1),
                ..Default::default()
            });
            gpu.fill(
                encoder,
                Fill {
                    label: "환경맵",
                    shader,
                    shape: Shape::Cube,
                    values: &values,
                    textures,
                    view: &view,
                    format: HALF,
                },
            );
        }
    }

    /// 배경에 쓰는 선명한 하늘 큐브. 면 크기는 파노라마의 높이와 같다. `bright`면 낮의 밝은 쪽을 누른다
    /// (`shaders/look.rs`의 `sky`).
    pub fn sky(&mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, panorama: &g::TextureView, height: u32, bright: bool) -> g::TextureView {
        let cube = Self::cube(&gpu.device, height, 1);
        let textures = [("tEquirect", panorama, &self.panorama)];
        Self::faces(gpu, encoder, &cube, 0, "CubemapFromEquirect", &LIBRARY.sky, &[("bright", bright as u8 as f64)], &textures, 0..6);
        Self::view(&cube)
    }

    pub fn panorama(&mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, image: &g::TextureView, width: u32) -> Filtered {
        let panorama = self.panorama.clone();
        let textures = [("envMap", image, &panorama)];
        self.filter(gpu, encoder, width / 4, "equirect", &[], &textures, self.apart)
    }

    /// 렌더 타깃 큐브는 방향을 뒤집지 않는다.
    pub fn cubemap(&mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, image: &g::TextureView, size: u32) -> Filtered {
        let smooth = self.smooth.clone();
        let textures = [("envMap", image, &smooth)];
        self.filter(gpu, encoder, size, "cubemap", &[("flipEnvMap", 1.)], &textures, false)
    }

    fn filter(
        &mut self,
        gpu: &mut Gpu,
        encoder: &mut g::CommandEncoder,
        size: u32,
        convert: &str,
        extra: &[(&str, f64)],
        textures: &[(&str, &g::TextureView, &g::Sampler)],
        apart: bool,
    ) -> Filtered {
        let t = self.start(gpu, encoder, size, convert, extra, textures, apart);
        for lod in 0..=Self::last(t.size) {
            if apart {
                gpu.turn(encoder);
            }
            self.level(gpu, encoder, &t, lod, 0..6);
        }
        t.done()
    }

    /// 렌더 타깃 큐브를 [`Self::sift`]로 나눠 거르기 시작한다.
    pub fn sifting(&mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, image: &g::TextureView, size: u32) -> Sifting {
        let smooth = self.smooth.clone();
        let textures = [("envMap", image, &smooth)];
        self.start(gpu, encoder, size, "cubemap", &[("flipEnvMap", 1.)], &textures, false)
    }

    /// 한 프레임의 몫만 거른다. 다 되면 참이다. 표본 수의 셋에 둘쯤이 1단계에 있어 그 면들을 나눈다.
    pub fn sift(&mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, t: &mut Sifting) -> bool {
        t.step += 1;
        match t.step {
            1 => {
                self.level(gpu, encoder, t, 0, 0..6);
                self.level(gpu, encoder, t, 1, 0..3);
            }
            2 => self.level(gpu, encoder, t, 1, 3..6),
            _ => (2..=Self::last(t.size)).for_each(|lod| self.level(gpu, encoder, t, lod, 0..6)),
        }
        t.step >= 3
    }

    /// 가장 거친 단계.
    fn last(size: u32) -> u32 {
        size.ilog2() - 3
    }

    #[allow(clippy::too_many_arguments)]
    fn start(
        &mut self,
        gpu: &mut Gpu,
        encoder: &mut g::CommandEncoder,
        size: u32,
        convert: &str,
        extra: &[(&str, f64)],
        textures: &[(&str, &g::TextureView, &g::Sampler)],
        apart: bool,
    ) -> Sifting {
        let size = 1u32 << size.max(256).ilog2();
        let source = Self::cube(&gpu.device, size, size.ilog2() + 1);
        Self::faces(gpu, encoder, &source, 0, convert, &LIBRARY.pmrem[convert], extra, textures, 0..6);
        if apart {
            gpu.turn(encoder);
        }
        self.mipper.generate(&gpu.device, encoder, &source);
        Sifting {
            source: Self::view(&source),
            out: Self::cube(&gpu.device, size, Self::last(size) + 1),
            size,
            step: 0,
        }
    }

    fn level(&self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, t: &Sifting, lod: u32, sides: std::ops::Range<u32>) {
        const SAMPLES: f64 = 256.;
        const INTEGRATION_SIZE: f64 = 16.;
        let (size, max) = (t.size, Self::last(t.size));
        let textures = [("envMap", &t.source, &self.smooth)];
        let roughness = 1. - (1. - lod as f64 / max as f64).sqrt();
        let (name, extra) = if lod > max - 3 {
            (
                "integrate",
                vec![
                    ("roughness", roughness),
                    ("sourceLod", (size as f64 / INTEGRATION_SIZE).log2()),
                    ("sourceSize", INTEGRATION_SIZE),
                ],
            )
        } else {
            let bias = if roughness > 0. {
                (size as f64).log2() + 0.5 * (6. / (SAMPLES * roughness.powi(4))).log2() + 0.5
            } else {
                0.
            };
            ("ggx", vec![("roughness", roughness), ("lodBias", bias)])
        };
        Self::faces(gpu, encoder, &t.out, lod, name, &LIBRARY.pmrem[name], &extra, &textures, sides);
    }

    /// `Film.blendProbe`: 역 경계에서 두 환경맵을 거칠기마다 섞는다. 크기가 다르면 거칠기의 단계 수도 달라 `span`으로 맞춘다.
    pub fn blend(&mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, base: &Filtered, station: &Filtered, weight: f64, yaw: f64) -> Filtered {
        let out = Self::cube(&gpu.device, base.size, base.lods);
        let textures = [
            ("baseEnv", &base.view, &self.smooth),
            ("platformEnv", &station.view, &self.smooth),
        ];
        let span = f64::from(station.lods - 1) / f64::from(base.lods - 1);
        for lod in 0..base.lods {
            let source = &FILM["dissolve"];
            let params = Params::faces("Station radiance");
            let shader = gpu.shader(&params, "", 0, source).unwrap_or_else(|e| panic!("{e}"));
            for k in 0..6 {
                let mut values = values(k);
                values.insert("weight".into(), vec![weight]);
                values.insert("lod".into(), vec![lod as f64]);
                values.insert("span".into(), vec![span]);
                values.insert("yaw".into(), vec![yaw.cos(), yaw.sin()]);
                let view = out.create_view(&g::TextureViewDescriptor {
                    dimension: Some(g::TextureViewDimension::D2),
                    base_array_layer: k,
                    array_layer_count: Some(1),
                    base_mip_level: lod,
                    mip_level_count: Some(1),
                    ..Default::default()
                });
                gpu.fill(
                    encoder,
                    Fill {
                        label: "환경맵",
                        shader,
                        shape: Shape::Cube,
                        values: &values,
                        textures: &textures,
                        view: &view,
                        format: HALF,
                    },
                );
            }
        }
        Filtered {
            view: Self::view(&out),
            texture: out,
            size: base.size,
            lods: base.lods,
        }
    }
}

impl Sifting {
    pub fn done(self) -> Filtered {
        Filtered {
            view: Filters::view(&self.out),
            texture: self.out,
            size: self.size,
            lods: Filters::last(self.size) + 1,
        }
    }
}

impl Filtered {
    /// 같은 텍스처를 가리키는 사본. 혼합 비율이 양 끝일 때 쓴다.
    pub fn share(&self) -> Self {
        Self {
            view: self.view.clone(),
            texture: self.texture.clone(),
            size: self.size,
            lods: self.lods,
        }
    }
}
