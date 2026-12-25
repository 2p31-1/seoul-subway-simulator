//! The interface over a picture in place of the scene, drawn by the same
//! pass as in the application, against what Chromium makes of both.
//!
//!     node scripts/desk-reference.mjs OUT --behind FOLDER --size ...
//!     OVER_REFERENCE=OUT OVER_BEHIND=FOLDER \
//!       cargo test -p seoul-ui -- --ignored --nocapture desk::over
//!
//! OVER_STATES narrows the states, OVER_OUTPUT receives pictures.
use super::{tests::{hands, load}, *};
use crate::core::{check, paint::Painter};
use std::{path::PathBuf, sync::Mutex};
use wgpu as g;

mod paint {
    pub use crate::core::{Glass, Shade};
}
mod view {
    pub use crate::core::Patch;
}
#[path = "../../pass.rs"]
mod pass;

struct Gpu {
    device: g::Device,
    queue: g::Queue,
    pass: pass::Pass,
}
const FORMAT: g::TextureFormat = g::TextureFormat::Rgba8UnormSrgb;
impl Gpu {
    fn new() -> Self {
        let instance = g::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
        let pass = pass::Pass::new(&device, FORMAT);
        Self { device, queue, pass }
    }
    /// Scene and interface as the window shows them.
    fn compose(&mut self, scene: &[u8], patch: &view::Patch) -> Vec<u8> {
        let (w, h) = patch.size;
        let size = g::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let texture = |usage| {
            let label = None;
            self.device.create_texture(&g::TextureDescriptor { label, size, mip_level_count: 1, sample_count: 1, dimension: g::TextureDimension::D2, format: FORMAT, usage, view_formats: &[] })
        };
        let behind = self.pass.scene(&self.device, (w, h));
        let row = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None };
        self.queue.write_texture(behind.texture().as_image_copy(), scene, row, size);
        self.pass.apply(&self.queue, patch);
        let target = texture(g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.pass.draw(&self.device, &mut encoder, &target.create_view(&Default::default()));
        let stride = (w * 4).next_multiple_of(256);
        let usage = g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ;
        let buffer = self.device.create_buffer(&g::BufferDescriptor { label: None, size: u64::from(stride * h), usage, mapped_at_creation: false });
        let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(stride), rows_per_image: None };
        encoder.copy_texture_to_buffer(target.as_image_copy(), g::TexelCopyBufferInfo { buffer: &buffer, layout }, size);
        self.queue.submit([encoder.finish()]);
        buffer.map_async(g::MapMode::Read, .., |r| r.unwrap());
        self.device.poll(g::PollType::wait_indefinitely()).unwrap();
        let data = buffer.slice(..).get_mapped_range().unwrap();
        data.chunks_exact(stride as usize).flat_map(|r| r[..w as usize * 4].to_vec()).collect()
    }
}

#[test]
#[ignore = "Chromium 기준 폴더와 GPU가 필요함"]
fn matches_chromium() {
    let folder = |name: &str| PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("{name} 폴더")));
    let (root, scenes) = (folder("OVER_REFERENCE"), folder("OVER_BEHIND"));
    let gpu = Mutex::new(Gpu::new());
    let worst = Mutex::new(Vec::new());
    let report = check::run(&root, "OVER", |file| {
        let case = load(file);
        let show = Show { journey: &case.journey, trip: &case.trip, scene: &case.scene, bare: false, layer: case.layer, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None };
        let start = std::time::Instant::now();
        let tree = frame(case.window, &show, &mut hands(&case));
        let built = start.elapsed();
        let Window { width, height, scale } = case.window;
        let mut surface = check::surface(width, height, scale);
        let mut painter = Painter::default();
        painter.paint(&tree, f64::from(scale), &mut surface);
        let drawn = start.elapsed() - built;
        let size = (surface.width as u32, surface.height as u32);
        let glass = painter.glass().to_vec();
        let patch = view::Patch { size, rect: [0, 0, size.0 as i32, size.1 as i32], pixels: surface.pixels().to_vec(), glass: glass.clone() };
        let name = file.parent().unwrap().file_name().unwrap().to_string_lossy();
        let (w, h, scene) = check::picture(&scenes.join(format!("{name}.png")));
        assert_eq!((w as u32, h as u32), size, "{name}");
        let own = gpu.lock().unwrap().compose(&scene, &patch);
        // The mean difference below each panel says more about the blur than
        // a count of single pixels.
        let (_, _, web) = check::picture(&file.with_extension("png"));
        for p in &glass {
            let [x0, y0, x1, y1] = crate::core::paint::bounds(p);
            let (xs, ys) = (x0.max(0) as usize..(x1 as usize).min(w), y0.max(0) as usize..(y1 as usize).min(h));
            let mut sum = [0i64; 2];
            for i in ys.flat_map(|y| xs.clone().map(move |x| (y * w + x) * 4)) {
                let gap: i64 = (0..3).map(|k| i64::from(own[i + k].abs_diff(web[i + k]))).sum();
                sum = [sum[0] + gap, sum[1] + 3];
            }
            let state = file.file_stem().unwrap().to_string_lossy();
            worst.lock().unwrap().push((sum[0] as f64 / sum[1].max(1) as f64, format!("{name} {state} {:?} σ{}", p.rect, p.sigma)));
        }
        surface.pixels_mut().copy_from_slice(&own);
        check::Shown { texts: check::texts(&tree), boxes: case.boxes, surface, width, fine: false, built, drawn }
    });
    let mut worst = worst.into_inner().unwrap();
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (gap, place) in worst.iter().take(12) {
        println!("  유리 평균 차이 {gap:.2} {place}");
    }
    assert_eq!(report.wrong, 0, "글자 위치가 다른 화면 {}개", report.wrong);
    assert!(report.worst < 0.1, "크게 다른 화소 {}%", report.worst);
    assert!(worst[0].0 < 1.8, "유리 평균 차이 {}", worst[0].0);
}
