//! 밉의 치우침. 작게 그려 늘리는 동안 재질의 그림을 화면 크기로 그릴 때와 같은 밉에서 읽게 한다.
//!
//! Metal의 샘플러에는 iOS 26과 macOS 26부터 `lodBias`가 있지만 wgpu에는 적을 자리가 없다. `msl.rs`처럼 wgpu가 쓰는
//! 서술자의 메서드를 바꾸어, 이 스레드가 [`with`] 안에서 만드는 샘플러에만 적는다. 치우침을 처음 쓸 때 바꾸므로
//! 업스케일링을 켜지 않으면 아무것도 달라지지 않는다. 셰이더는 그대로다.
use objc2::{
    available, msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject, Imp, Sel},
    sel,
};
use std::{
    cell::Cell,
    sync::{Once, OnceLock},
};

thread_local! {
    /// 이 스레드에서 지금 만드는 샘플러의 치우침.
    static BIAS: Cell<f32> = const { Cell::new(0.) };
}

type Set = unsafe extern "C-unwind" fn(&AnyObject, Sel, f32);
static ORIGINAL: OnceLock<Set> = OnceLock::new();

/// `setLodMaxClamp:`을 대신한다. wgpu는 샘플러마다 이것을 부른다.
unsafe extern "C-unwind" fn set(descriptor: &AnyObject, name: Sel, most: f32) {
    // SAFETY: 바꾸기 전의 메서드를 받은 그대로 부른다. `lodBias`는 `able`일 때만 0이 아니다.
    unsafe {
        ORIGINAL.get().expect("set before the method was replaced")(descriptor, name, most);
        let bias = BIAS.get();
        if bias != 0. {
            let _: () = msg_send![descriptor, setLodBias: bias];
        }
    }
}

/// 이 OS의 샘플러에 `lodBias`가 있는지. 그 전의 OS에도 공개되지 않은 같은 이름이 있을 수 있어 판으로 가린다.
pub fn able() -> bool {
    available!(ios = 26.0, macos = 26.0)
}

/// `size`로 그려 `shown`으로 늘릴 때의 치우침. 화면보다 작지 않으면 0이다. 크기를 반올림해 생기는 작은 차이로
/// 샘플러를 다시 만들지 않게 1/32씩 끊는다. 한 단계보다 더 또렷하면 자갈과 철망이 반짝이므로 거기서 멈춘다.
pub fn of(size: [u32; 2], shown: [u32; 2]) -> f32 {
    let ratio = f64::from(size[0].max(1)) / f64::from(shown[0].max(1));
    ((ratio.log2().clamp(-1., 0.) * 32.).round() / 32.) as f32
}

fn descriptor() -> Retained<AnyObject> {
    let class = AnyClass::get(c"MTLSamplerDescriptor").expect("Metal");
    // SAFETY: 공개된 초기화다.
    unsafe { msg_send![class, new] }
}

fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // 속성은 이름으로 찾은 클래스가 아니라 만들어진 객체의 클래스에 있다.
        let made = descriptor();
        let method = made.class().instance_method(sel!(setLodMaxClamp:)).expect("lodMaxClamp");
        // SAFETY: 이 메서드는 공개된 속성 `float lodMaxClamp`를 적는다. 원래 것을 남긴 뒤에 서명이 같은 함수로 바꾼다.
        unsafe {
            ORIGINAL.set(std::mem::transmute::<Imp, Set>(method.implementation())).expect("only once");
            method.set_implementation(std::mem::transmute::<Set, Imp>(set));
        }
    });
}

/// `make`가 이 스레드에서 만드는 샘플러에 치우침을 준다. 0이거나 OS가 모르면 그냥 만든다.
pub fn with<T>(bias: f32, make: impl FnOnce() -> T) -> T {
    /// 만들다 패닉해도 되돌려 놓는다.
    struct Back(f32);
    impl Drop for Back {
        fn drop(&mut self) {
            BIAS.set(self.0);
        }
    }
    if bias == 0. || !able() {
        return make();
    }
    install();
    let _back = Back(BIAS.replace(bias));
    make()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texture::{self, Look};
    use wgpu as g;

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

    /// 서술자에 실제로 적힌 치우침.
    fn written() -> f32 {
        let d = descriptor();
        // SAFETY: 공개된 속성만 부른다. 부르는 쪽이 `able`을 먼저 묻는다.
        unsafe {
            let _: () = msg_send![&d, setLodMaxClamp: 7f32];
            let most: f32 = msg_send![&d, lodMaxClamp];
            assert_eq!(most, 7.);
            msg_send![&d, lodBias]
        }
    }

    #[test]
    fn the_bias_lasts_for_one_sampler() {
        if !able() {
            return;
        }
        assert_eq!(written(), 0.);
        assert_eq!(with(-0.5, written), -0.5);
        assert_eq!(with(0., written), 0.);
        assert_eq!(written(), 0.);
        std::panic::catch_unwind(|| with(-0.5, || panic!("만들지 못함"))).unwrap_err();
        assert_eq!(written(), 0.);
        // 다른 스레드가 만드는 것은 그대로다.
        assert_eq!(with(-0.5, || std::thread::spawn(written).join().unwrap()), 0.);
    }

    /// 첫 밉만 검은 그림을 반으로 줄여 그린다. 치우치지 않으면 흰 둘째 밉을, 한 단계 치우치면 첫 밉을 읽는다.
    #[test]
    fn wgpu_samples_with_the_bias() {
        if !able() {
            return;
        }
        let adapter = pollster::block_on(g::Instance::default().request_adapter(&Default::default())).unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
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
        let module = device.create_shader_module(g::ShaderModuleDescriptor {
            label: None,
            source: g::ShaderSource::Wgsl(
                "@group(0) @binding(0) var image: texture_2d<f32>;
                @group(0) @binding(1) var smp: sampler;
                struct V { @builtin(position) at: vec4f, @location(0) uv: vec2f };
                @vertex fn vertex(@builtin(vertex_index) i: u32) -> V {
                    let uv = vec2f(f32(i << 1u & 2u), f32(i & 2u));
                    return V(vec4f(uv.x * 2. - 1., 1. - uv.y * 2., 0., 1.), uv);
                }
                @fragment fn show(v: V) -> @location(0) vec4f { return textureSample(image, smp, v.uv); }"
                    .into(),
            ),
        });
        let pipeline = device.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: g::VertexState { module: &module, entry_point: Some("vertex"), buffers: &[], compilation_options: Default::default() },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(g::FragmentState {
                module: &module,
                entry_point: Some("show"),
                compilation_options: Default::default(),
                targets: &[Some(g::TextureFormat::Rgba8Unorm.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let look = Look { mipmaps: true, mip: Some(g::MipmapFilterMode::Linear), ..Look::PANORAMA };
        let shade = |look: &Look, bias: f32| {
            let target = make(64, 1, g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC);
            let group = device.create_bind_group(&g::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[
                    g::BindGroupEntry { binding: 0, resource: g::BindingResource::TextureView(&picture.create_view(&Default::default())) },
                    g::BindGroupEntry { binding: 1, resource: g::BindingResource::Sampler(&texture::sharper(&device, look, bias)) },
                ],
            });
            let read = device.create_buffer(&g::BufferDescriptor { label: None, size: 256 * 64, usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ, mapped_at_creation: false });
            let mut encoder = device.create_command_encoder(&Default::default());
            {
                let view = target.create_view(&Default::default());
                let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(g::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: Default::default() })],
                    ..Default::default()
                });
                pass.set_pipeline(&pipeline);
                pass.set_bind_group(0, &group, &[]);
                pass.draw(0..3, 0..1);
            }
            let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: None };
            encoder.copy_texture_to_buffer(target.as_image_copy(), g::TexelCopyBufferInfo { buffer: &read, layout }, target.size());
            queue.submit([encoder.finish()]);
            read.map_async(g::MapMode::Read, .., |r| r.unwrap());
            device.poll(g::PollType::wait_indefinitely()).unwrap();
            read.slice(..).get_mapped_range().unwrap().to_vec()[256 * 32 + 128]
        };
        let shades = [0., -0.5, -1.].map(|bias| shade(&look, bias));
        println!("치우침 0, -0.5, -1의 밝기 {shades:?}");
        assert!(shades[0] > 250 && (100..156).contains(&shades[1]) && shades[2] < 5, "{shades:?}");
        // 밉을 쓰지 않는 그림은 첫 단계만 읽는다.
        assert_eq!(shade(&Look { mip: None, ..look }, -1.), 0);
    }
}
