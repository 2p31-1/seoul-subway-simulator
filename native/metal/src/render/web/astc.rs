//! 사진과 표지를 GPU에서 ASTC로 줄인다. 화소 하나가 4바이트에서 1바이트가 된다. 애플의 GPU는 모두 이 형식을
//! 그대로 읽는다. 밉은 압축하기 전에 만들므로 멀리서 보이는 것도 전과 같은 그림에서 온다.
//!
//! 한 색뿐인 블록은 값이 그대로 남고, 나머지는 두 끝 색 사이의 10~12단계로 적힌다.
use super::gate::Gate;
use wgpu::{self as g, util::DeviceExt};

/// 이보다 작은 그림은 줄여도 얻는 것이 없다.
const LEAST: u32 = 64 * 64;
/// 한 블록의 바이트.
const BLOCK: u32 = 16;

pub struct Packer {
    pipeline: g::ComputePipeline,
}

/// 3진수 다섯을 담은 8비트를 푼다.
fn trits(t: u32) -> [u32; 5] {
    let bit = |v: u32, k: u32| v >> k & 1;
    let (c, t3, t4);
    if t >> 2 & 7 == 7 {
        (c, t3, t4) = ((t >> 5 & 7) << 2 | t & 3, 2, 2);
    } else if t >> 5 & 3 == 3 {
        (c, t3, t4) = (t & 31, bit(t, 7), 2);
    } else {
        (c, t3, t4) = (t & 31, t >> 5 & 3, bit(t, 7));
    }
    let [t0, t1, t2] = if c & 3 == 3 {
        [bit(c, 3) << 1 | bit(c, 2) & !bit(c, 3) & 1, bit(c, 4), 2]
    } else if c >> 2 & 3 == 3 {
        [c & 3, 2, 2]
    } else {
        [bit(c, 1) << 1 | bit(c, 0) & !bit(c, 1) & 1, c >> 2 & 3, bit(c, 4)]
    };
    [t0, t1, t2, t3, t4]
}

/// 5진수 셋을 담은 7비트를 푼다.
fn quints(q: u32) -> [u32; 3] {
    if q >> 1 & 3 == 3 && q >> 5 & 3 == 0 {
        let low = q & 1;
        return [4, 4, low << 2 | (q >> 4 & !low & 1) << 1 | q >> 3 & !low & 1];
    }
    let (c, q2) = if q >> 1 & 3 == 3 { ((q >> 3 & 3) << 3 | (!(q >> 5) & 3) << 1 | q & 1, 4) } else { (q & 31, q >> 5 & 3) };
    if c & 7 == 5 { [c >> 3 & 3, 4, q2] } else { [c & 7, c >> 3 & 3, q2] }
}

/// 묶음을 푸는 규칙을 뒤집은 표. 같은 값이 여럿이면 가장 작은 것이라, 뒤쪽 값이 0이면 뒤쪽 비트도 0이다.
fn inverse<const N: usize>(base: u32, codes: u32, read: impl Fn(u32) -> [u32; N]) -> Vec<u32> {
    let mut out = vec![u32::MAX; base.pow(N as u32) as usize];
    for code in (0..codes).rev() {
        let at = read(code).iter().rev().fold(0, |sum, v| sum * base + v);
        out[at as usize] = code;
    }
    out
}

/// 3진수 하나와 4비트로 적는 48단계의 색을 8비트로.
fn level48(code: u32) -> u32 {
    let (digit, a, high) = (code >> 4, code & 1, code >> 1 & 7);
    let a = a * 0x1ff;
    let v = digit * 22 + (high << 6 | high) ^ a;
    a & 0x80 | v >> 2
}

/// 5진수 하나와 5비트로 적는 160단계의 색을 8비트로.
fn level160(code: u32) -> u32 {
    let (digit, a, high) = (code >> 5, code & 1, code >> 1 & 15);
    let a = a * 0x1ff;
    let v = digit * 6 + (high << 5 | high >> 3) ^ a;
    a & 0x80 | v >> 2
}

/// 8비트 값마다 가장 가까운 단계의 색(위 8비트)과 그 번호.
fn nearest(steps: u32, level: impl Fn(u32) -> u32) -> Vec<u32> {
    let near = |v: u32| (0..steps).min_by_key(|c| level(*c).abs_diff(v)).unwrap();
    (0..256).map(near).map(|c| level(c) << 8 | c).collect()
}

fn source() -> String {
    let table = |name: &str, v: Vec<u32>| {
        let list: Vec<String> = v.iter().map(|v| format!("{v}u")).collect();
        format!("const {name} = array<u32, {}>({});\n", v.len(), list.join(","))
    };
    let tables = [
        ("TRITS", inverse(3, 256, trits)),
        ("QUINTS", inverse(5, 128, quints)),
        ("NEAR48", nearest(48, level48)),
        ("NEAR160", nearest(160, level160)),
    ];
    tables.map(|(name, v)| table(name, v)).concat() + include_str!("astc.wgsl")
}

/// 줄일 수 있는 그림인지. wgpu는 블록의 배수인 크기만 받는다.
fn fits(t: &g::Texture) -> bool {
    use g::TextureFormat::{Rgba8Unorm, Rgba8UnormSrgb};
    let (w, h) = (t.width(), t.height());
    matches!(t.format(), Rgba8Unorm | Rgba8UnormSrgb) && w.is_multiple_of(4) && h.is_multiple_of(4) && w * h >= LEAST
}

impl Packer {
    /// ASTC를 읽지 못하는 기기에는 없다.
    pub fn new(device: &g::Device) -> Option<Self> {
        if !device.features().contains(g::Features::TEXTURE_COMPRESSION_ASTC) {
            return None;
        }
        let module = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("astc"),
            source: g::ShaderSource::Wgsl(source().into()),
        });
        let pipeline = device.create_compute_pipeline(&g::ComputePipelineDescriptor {
            label: Some("astc"),
            layout: None,
            module: &module,
            entry_point: Some("encode"),
            compilation_options: Default::default(),
            cache: None,
        });
        Some(Self { pipeline })
    }

    pub fn fits(&self, t: &g::Texture) -> bool {
        fits(t)
    }

    /// `from`의 모든 밉을 줄인 텍스처. 줄일 수 없는 것은 그대로 돌려준다.
    pub fn pack(&self, device: &g::Device, queue: &g::Queue, gate: &Gate, from: g::Texture) -> g::Texture {
        if !fits(&from) {
            return from;
        }
        let across = |v: u32, level: u32| (v >> level).max(1).div_ceil(4);
        // 옮기는 명령은 한 줄이 256바이트의 배수여야 한다.
        let row = |level| across(from.width(), level).next_multiple_of(g::COPY_BYTES_PER_ROW_ALIGNMENT / BLOCK);
        let mut start = 0;
        let starts: Vec<u32> = (0..from.mip_level_count())
            .map(|level| {
                let at = start;
                start += row(level) * across(from.height(), level);
                at
            })
            .collect();
        let blocks = device.create_buffer(&g::BufferDescriptor {
            label: Some("astc"),
            size: (start * BLOCK) as u64,
            usage: g::BufferUsages::STORAGE | g::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let channel = if from.format().is_srgb() { g::AstcChannel::UnormSrgb } else { g::AstcChannel::Unorm };
        let out = device.create_texture(&g::TextureDescriptor {
            label: Some("packed texture"),
            size: from.size(),
            mip_level_count: from.mip_level_count(),
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: g::TextureFormat::Astc { block: g::AstcBlock::B4x4, channel },
            usage: g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            for (level, at) in (0..).zip(&starts) {
                let size = [(from.width() >> level).max(1), (from.height() >> level).max(1)];
                let values = device.create_buffer_init(&g::util::BufferInitDescriptor {
                    label: Some("astc"),
                    contents: bytemuck::cast_slice(&[size[0], size[1], row(level), *at]),
                    usage: g::BufferUsages::UNIFORM,
                });
                let view = from.create_view(&g::TextureViewDescriptor {
                    // 저장된 값 그대로 읽는다.
                    format: Some(g::TextureFormat::Rgba8Unorm),
                    usage: Some(g::TextureUsages::TEXTURE_BINDING),
                    base_mip_level: level,
                    mip_level_count: Some(1),
                    ..Default::default()
                });
                let group = device.create_bind_group(&g::BindGroupDescriptor {
                    label: Some("astc"),
                    layout: &self.pipeline.get_bind_group_layout(0),
                    entries: &[
                        g::BindGroupEntry { binding: 0, resource: g::BindingResource::TextureView(&view) },
                        g::BindGroupEntry { binding: 1, resource: blocks.as_entire_binding() },
                        g::BindGroupEntry { binding: 2, resource: values.as_entire_binding() },
                    ],
                });
                pass.set_bind_group(0, &group, &[]);
                pass.dispatch_workgroups(across(from.width(), level).div_ceil(8), across(from.height(), level).div_ceil(8), 1);
            }
        }
        for (level, at) in (0..).zip(&starts) {
            let (w, h) = (across(from.width(), level), across(from.height(), level));
            encoder.copy_buffer_to_texture(
                g::TexelCopyBufferInfo {
                    buffer: &blocks,
                    layout: g::TexelCopyBufferLayout { offset: (at * BLOCK) as u64, bytes_per_row: Some(row(level) * BLOCK), rows_per_image: None },
                },
                g::TexelCopyTextureInfo { mip_level: level, ..out.as_image_copy() },
                g::Extent3d { width: w * 4, height: h * 4, depth_or_array_layers: 1 },
            );
        }
        gate.submit(queue, encoder);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::texture::{Look, Mipper, upload, upload_packed};
    use super::*;

    fn look(srgb: bool) -> Look {
        Look { srgb, mipmaps: true, mip: Some(g::MipmapFilterMode::Linear), ..Look::PANORAMA }
    }
    fn open() -> Option<(g::Device, g::Queue, Mipper)> {
        let adapter = pollster::block_on(g::Instance::default().request_adapter(&Default::default())).unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&super::super::scene::Renderer::device(&adapter))).unwrap();
        let mut mipper = Mipper::new(&device);
        mipper.packer = Packer::new(&device);
        mipper.packer.is_some().then_some((device, queue, mipper))
    }
    /// 첫 단계의 화소. 압축한 것은 GPU가 푼 값이다.
    fn read(device: &g::Device, queue: &g::Queue, mipper: &mut Mipper, t: &g::Texture, look: &Look) -> Vec<u8> {
        let plain = device.create_texture(&g::TextureDescriptor {
            label: None,
            size: t.size(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: if look.srgb { g::TextureFormat::Rgba8UnormSrgb } else { g::TextureFormat::Rgba8Unorm },
            usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let row = (t.width() * 4).next_multiple_of(256);
        let buffer = device.create_buffer(&g::BufferDescriptor {
            label: None,
            size: (row * t.height()) as u64,
            usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        mipper.reduce(device, &mut encoder, (t, 0), (&plain, 0), 0);
        let t = &plain;
        let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
        encoder.copy_texture_to_buffer(t.as_image_copy(), g::TexelCopyBufferInfo { buffer: &buffer, layout }, g::Extent3d { width: t.width(), height: t.height(), depth_or_array_layers: 1 });
        queue.submit([encoder.finish()]);
        buffer.map_async(g::MapMode::Read, .., |r| r.unwrap());
        device.poll(g::PollType::wait_indefinitely()).unwrap();
        let data = buffer.slice(..).get_mapped_range().unwrap();
        data.chunks_exact(row as usize).flat_map(|line| line[..t.width() as usize * 4].iter().copied()).collect()
    }
    /// 원래 그림과의 PSNR(dB). 알파가 0인 화소의 색은 세지 않는다.
    fn psnr(a: &[u8], b: &[u8]) -> f64 {
        let seen = |p: &[u8]| p[3] > 0;
        let sum: f64 = a.chunks(4).zip(b.chunks(4)).filter(|(p, _)| seen(p)).flat_map(|(p, q)| p.iter().zip(q)).map(|(x, y)| (*x as f64 - *y as f64).powi(2)).sum();
        10. * (255f64.powi(2) * a.len() as f64 / sum.max(1e-9)).log10()
    }

    #[test]
    fn tables_undo_the_rules_of_reading() {
        for (n, code) in inverse(3, 256, trits).into_iter().enumerate() {
            let [a, b, c, d, e] = trits(code);
            assert_eq!(a + 3 * b + 9 * c + 27 * d + 81 * e, n as u32);
        }
        for (n, code) in inverse(5, 128, quints).into_iter().enumerate() {
            let [a, b, c] = quints(code);
            assert_eq!(a + 5 * b + 25 * c, n as u32);
        }
        assert_eq!([level48(0), level48(1)], [0, 255]);
        for (most, near) in [(3, nearest(48, level48)), (1, nearest(160, level160))] {
            assert!(near.iter().zip(0u32..).all(|(v, k)| (v >> 8).abs_diff(k) <= most));
        }
    }

    #[test]
    fn one_colour_stays_and_gradients_come_close() {
        let Some((device, queue, mut mipper)) = open() else { return };
        let size = 128u32;
        let pictures: [(&str, f64, Box<dyn Fn(u32, u32) -> [u8; 4]>); 5] = [
            ("한 색", 90., Box::new(|x, y| [(x / 4 * 7) as u8, (y / 4 * 5) as u8, 77, 255])),
            ("비탈", 44., Box::new(|x, y| [x as u8 * 2, y as u8, 200 - x as u8, 255])),
            ("검은 글자", 40., Box::new(|x, y| if (x * 3 + y * 2) % 11 < 4 { [20, 20, 24, 255] } else { [240, 236, 230, 255] })),
            ("반투명", 38., Box::new(|x, y| [x as u8, 90, 60, (y * 2) as u8])),
            ("오려 낸 것", 34., Box::new(|x, y| [60 + (x % 8) as u8 * 6, 90 + (y % 8) as u8 * 5, 40, if (x * x + y * 7) % 13 < 6 { 255 } else { 0 }])),
        ];
        for (name, least, paint) in &pictures {
            for srgb in [false, true] {
                let look = look(srgb);
                let data: Vec<u8> = (0..size * size).flat_map(|k| paint(k % size, k / size)).collect();
                let plain = upload(&device, &queue, &mut mipper, (size, size, false), &data, &look);
                let packed = upload_packed(&device, &queue, &mut mipper, (size, size, false), &data, &look);
                assert!(packed.format().is_compressed() && packed.mip_level_count() == plain.mip_level_count());
                let [a, b] = [&plain, &packed].map(|t| read(&device, &queue, &mut mipper, t, &look));
                let found = psnr(&a, &b);
                println!("{name} {srgb}: {found:.1} dB");
                assert!(found > *least, "{name} {srgb}: {found}");
            }
        }
    }

    /// 앱의 사진을 모두 압축해 견준다. 값을 볼 때 --nocapture로 부른다.
    #[test]
    fn photographs_come_close() {
        let Some((device, queue, mut mipper)) = open() else { return };
        let public = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets"));
        let folders = ["materials", "art"].map(|d| std::fs::read_dir(public.join(d)).unwrap());
        let mut files: Vec<_> = folders.into_iter().flatten().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "jpg" || e == "png")).collect();
        files.sort();
        for file in files {
            let p = super::super::texture::open(public, file.strip_prefix(public).unwrap().to_str().unwrap()).unwrap();
            let look = look(!file.to_str().unwrap().contains("nor_gl"));
            let size = (p.width, p.height, false);
            let start = std::time::Instant::now();
            let packed = upload_packed(&device, &queue, &mut mipper, size, &p.data, &look);
            device.poll(g::PollType::wait_indefinitely()).unwrap();
            let took = start.elapsed().as_secs_f64() * 1e3;
            if !packed.format().is_compressed() {
                continue;
            }
            let plain = upload(&device, &queue, &mut mipper, size, &p.data, &look);
            let [a, b] = [&plain, &packed].map(|t| read(&device, &queue, &mut mipper, t, &look));
            let found = psnr(&a, &b);
            println!("{:32} {}x{} {found:.1} dB {took:.0} ms", file.file_name().unwrap().to_str().unwrap(), p.width, p.height);
            assert!(found > 30., "{file:?}: {found}");
        }
    }
}
