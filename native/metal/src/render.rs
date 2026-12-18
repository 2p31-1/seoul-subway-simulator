use crate::{Drive, Mesh, Route, View, coach, hud, mesh::Vertex, scenery, sim::model};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use scenery::street_walkers;
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use wgpu::{self as g, util::DeviceExt};
mod commuters;
mod freight;
mod leaves;
mod seated;
pub mod settings;
#[allow(dead_code)]
mod skins;
pub mod surface;
mod traffic;
#[allow(dead_code)]
pub mod web;
#[allow(unused_imports)]
pub use settings::{GraphicsSettings, OptionKind, RENDER_OPTIONS, RenderOption};
#[allow(unused_imports)]
pub use surface::{
    FrameOutcome, FrameStats, MemoryPressure, RenderError, SkipReason, SurfaceSource,
};
use winit::window::Window;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Camera {
    clip: Mat4,
    shadow: Mat4,
    distant: Mat4,
    headlight: Mat4,
    eye: [f32; 4],
    right: [f32; 4],
    up: [f32; 4],
    forward: [f32; 4],
    lamp: [f32; 4],
    direction: [f32; 4],
    mode: [f32; 4],
    sun: [f32; 4],
    station: [f32; 4],
    platform: [f32; 4],
    screen_plane: [f32; 4],
    coach: [f32; 4],
    coach_inverse: Mat4,
    cabin_riders: [f32; 4],
    water: [f32; 4],
    water_clip: Mat4,
}

// Only static land is mirrored. Reproject it while the eye moves a short
// distance, so a moving train need not resubmit the landscape every frame.
struct RiverView {
    clip: Mat4,
    eye: Vec3,
    night: f32,
    // Seconds of day when captured: lit windows follow the clock at night.
    clock: f32,
}
// Simulated seconds a night mirror may lag the window schedule. At the
// real-time clock this is one refresh a minute, never one per frame.
const RIVER_CLOCK_STEP: f32 = 60.;
impl RiverView {
    // Shortest way round the dial, so midnight is a one-second step.
    fn clock_lag(&self, cam: &Camera) -> f32 {
        let lag = (cam.water[2] - self.clock).rem_euclid(86400.);
        lag.min(86400. - lag)
    }
    fn reproject(&self, cam: &Camera) -> Option<Mat4> {
        let shift = Vec3::from_slice(&cam.eye) - self.eye;
        // Bound parallax by eye height even below the bridge: a fixed 2 m
        // minimum visibly drags bright reflections across nearby piers.
        let height = self.eye.y - scenery::HAN_LEVEL;
        let range = (height * 0.12).min(6.);
        (shift.length_squared() < range * range
            && shift.y.abs() < 2.
            && self.clip.abs_diff_eq(cam.clip, 0.025)
            && (self.night - cam.mode[0]).abs() < 0.01
            // By day the mirror draws no interiors, so the clock is moot.
            && (cam.mode[0] <= 0. || self.clock_lag(cam) < RIVER_CLOCK_STEP))
            .then(|| self.clip * Mat4::from_translation(shift))
    }
}
impl Camera {
    fn han_visible(&self) -> bool {
        self.mode[1] < 1.
            && scenery::han_in_view(
                Vec3::from_slice(&self.eye),
                Vec3::from_slice(&self.forward),
                Vec3::from_slice(&self.right),
                Vec3::from_slice(&self.up),
            )
    }
}
// The route projection finds the correct portal even at crossings. A
// detached eye can also leave the bore through its roof or either wall.
fn outside_bore(eye: Vec3, rail: Vec3) -> f32 {
    let delta = eye - rail;
    ((delta.y - 6.) / 3.)
        .max((delta.with_y(0.).length() - 16.) / 24.)
        .clamp(0., 1.)
}

fn camera(d: &Drive, r: &Route, aspect: f32, capture_distance: Option<f32>) -> Camera {
    let (eye, direction, up) = d.camera(r);
    let fov = d.fov.to_radians();
    let view = Mat4::look_to_rh(Vec3::ZERO, direction, up);
    let clip = Mat4::perspective_infinite_reverse_rh(fov, aspect, d.near()) * view;
    let right = direction.cross(up).normalize();
    let height = (fov * 0.5).tan();
    let lead = r.sample(d.lead(r));
    let anchor = capture_distance.unwrap_or_else(|| {
        if d.view == View::Platform {
            d.position as f32
        } else {
            d.lead(r)
        }
    });
    let stop = r
        .stops
        .iter()
        .min_by(|a, b| (a.d - anchor).abs().total_cmp(&(b.d - anchor).abs()))
        .unwrap();
    let frame = r.sample(stop.d);
    let centre = frame.at(frame.gap * frame.side * 0.5, 0., 0.);
    let campus = r.code == "K2" && stop.code == "209";
    // Local tangent through the screen doors. The railway curves by
    // several degrees over the station, so use the section by the eye.
    let span = (eye - centre)
        .dot(frame.f)
        .clamp(-stop.length * 0.5, stop.length * 0.5);
    let section = r.sample(stop.d + span);
    let east = -section.r * r.dir as f32;
    let screen_point =
        section.at(section.gap * section.side * 0.5, 0., 0.) + east * (section.gap * 0.5 + 1.77);
    // Sample around the camera rather than switching the entire lighting
    // environment as the leading bogie passes a single four-metre sample.
    let eye_d = capture_distance.unwrap_or_else(|| d.lead(r) + (eye - lead.p).dot(lead.f));
    let tunnel = if campus && eye.y > centre.y + 8. {
        0.
    } else if campus {
        let depth = (eye - centre).dot(frame.f) * -(r.dir as f32) - stop.length * 0.5;
        let t = ((depth + 6.) / 38.).clamp(0., 1.);
        t * t * (3. - 2. * t)
    } else {
        let nearest = (stop.d - eye_d).abs() - stop.length * 0.5;
        // Interpolate adjacent filtered samples to avoid a visible step.
        let grid = eye_d / 4.;
        let weight = |i: i32| {
            let centre = grid.floor() as i32 + i;
            (-4_i32..=4)
                .filter(|&j| r.sample((centre + j) as f32 * 4.).tunnel)
                .map(|j| (5 - j.abs()) as f32)
                .sum::<f32>()
                / 25.
        };
        let t = grid - grid.floor();
        (weight(0) * (1. - t) + weight(1) * t) * (0.43 + 0.57 * (nearest / 30.).clamp(0., 1.))
    };
    let open_air = capture_distance.map_or(0., |at| outside_bore(eye, r.sample(at).p));
    let tunnel = tunnel * (1. - open_air);
    // Approximate Seoul at the equinox. One light vector drives both the
    // shadow pass and the sky, from east through south to west.
    let hour = (d.clock as f32 / 3600. - 12.) * std::f32::consts::PI / 12.;
    // Reproducible spatial adaptation: a paused capture and a moving cab
    // at the same position use the same exposure. Never expose the HUD.
    let platform_depth = stop.length * 0.5 - (eye - centre).dot(frame.f).abs();
    let covered = if campus && eye.y < centre.y + 7. {
        ((platform_depth + 5.) / 21.).clamp(0., 1.) * (1. - open_air)
    } else {
        0.
    };
    // film.wgsl applies 0.83 before the same curve as the web renderer.
    // Meter open daylight at the web's 0.57, opening up under the canopy.
    let lateral = (eye - centre).dot(frame.r).abs() - frame.gap * 0.5;
    let shelter = ((platform_depth + 4.) / 16.).clamp(0., 1.)
        * ((9. - lateral) / 3.).clamp(0., 1.)
        * ((7. - (eye.y - centre.y).abs()) / 2.).clamp(0., 1.);
    let night = d.darkness();
    let outside = (1. - shelter) * (1. - tunnel) * (1. - night);
    let exposure =
        1.0 + 0.21 * night + 0.32 * tunnel + 0.12 * covered - (1. - 0.57 / 0.83) * outside;
    let elevation = hour.cos();
    let sun = Vec3::new(
        -hour.sin(),
        (0.793 * elevation).max(0.07),
        0.609 * elevation,
    )
    .normalize();
    let focus = eye + direction * 34.;
    let solar = Mat4::look_to_rh(Vec3::ZERO, -sun, Vec3::Y);
    let anchor = (solar.transform_point3(focus) * 16.).round() / 16.;
    let shadow = Mat4::orthographic_rh(-64., 64., -64., 64., 0.5, 500.)
        * Mat4::from_translation(-anchor - Vec3::Z * 300.)
        * solar;
    // Larger texels for the city beyond the near cascade. Snap the
    // projection independently so cab motion doesn't shake distant roofs.
    let city = (solar.transform_point3(eye + direction * 105.) * 4.).round() / 4.;
    let distant = Mat4::orthographic_rh(-256., 256., -256., 256., 0.5, 1200.)
        * Mat4::from_translation(-city - Vec3::Z * 700.)
        * solar;
    let lamp = lead.at(0., 1.84, r.car_length * 0.5);
    // Offset the projection origin to cover the spread of both lamps
    // close to the nose. The train itself is excluded from this pass.
    let headlight = Mat4::perspective_rh(1.15, 1., 5., 190.)
        * Mat4::look_to_rh(lamp - lead.f * 7., lead.f, lead.up);
    let scale = coach::body_scale(&r.code);
    let doors = coach::door_centres(&r.code);
    Camera {
        clip,
        shadow,
        distant,
        headlight,
        coach_inverse: model(lead, r.car_length / 20.).inverse(),
        cabin_riders: [0.; 4],
        water: [0., 0., d.clock as f32, scenery::HAN_LEVEL],
        water_clip: clip,
        eye: eye.extend(aspect).to_array(),
        right: (right * height * aspect).extend(exposure).to_array(),
        up: (right.cross(direction) * height).extend(0.).to_array(),
        forward: direction.extend(0.).to_array(),
        lamp: lamp.extend(0.).to_array(),
        direction: lead.f.extend(0.).to_array(),
        sun: sun.extend(1. - (elevation.abs() * 3.).min(1.)).to_array(),
        station: centre.extend(stop.length * 0.5).to_array(),
        screen_plane: east.extend((centre - screen_point).dot(east)).to_array(),
        coach: [
            scale.x,
            scale.y,
            doors[0].abs(),
            if doors.len() > 2 {
                doors[1].abs()
            } else {
                doors[0].abs()
            },
        ],
        platform: [
            frame.r.x,
            frame.r.z,
            frame.gap * 0.5 + 3.37,
            if campus { r.dir as f32 } else { 0. },
        ],
        mode: [
            night,
            tunnel,
            d.lights as u8 as f32,
            d.fog_lights as u8 as f32,
        ],
    }
}

struct Shape {
    v: g::Buffer,
    i: g::Buffer,
    n: u32,
    end: u32,
}
impl Shape {
    fn upload(device: &g::Device, mesh: Mesh) -> Self {
        Self::upload_with_usage(device, mesh, g::BufferUsages::VERTEX)
    }
    fn upload_with_usage(device: &g::Device, mut mesh: Mesh, usage: g::BufferUsages) -> Self {
        let n = mesh.indices.len() as u32;
        mesh.indices.append(&mut mesh.glazing);
        let v = device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("vertices"),
            contents: bytemuck::cast_slice(&mesh.vertices),
            usage,
        });
        let i = device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("triangles"),
            contents: bytemuck::cast_slice(&mesh.indices),
            usage: g::BufferUsages::INDEX,
        });
        Self {
            v,
            i,
            n,
            end: mesh.indices.len() as u32,
        }
    }
    fn draw(&self, pass: &mut g::RenderPass, d: u32) {
        self.draw_range(pass, d, 0..self.n)
    }
    fn draw_range(&self, pass: &mut g::RenderPass, d: u32, indices: std::ops::Range<u32>) {
        if indices.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.v.slice(..));
        pass.set_index_buffer(self.i.slice(..), g::IndexFormat::Uint32);
        pass.draw_indexed(indices, 0, d..d + 1);
    }
}

struct Scene {
    route: usize,
    centre: f32,
    focus: Option<Vec3>,
    land: Shape,
    river_view: Option<RiverView>,
    doors: scenery::DoorMotion,
    screens: Vec<Screen>,
    seats: Vec<(usize, Mat4)>,
    walkers: Vec<street_walkers::Walker>,
    lanes: Vec<scenery::road_traffic::Lane>,
    cab: Shape,
    nose: Shape,
    tail: Shape,
    trailer: Shape,
    motor: Shape,
    plates: Vec<Option<Shape>>,
    leaves: leaves::Leaves,
    freight: Option<freight::Freight>,
    pans: Vec<Option<(f32, Shape)>>,
    stream: Option<mpsc::Receiver<Landscape>>,
}
struct Screen {
    stop: usize,
    opening: f32,
    leaves: Shape,
}
struct Landscape {
    centre: f32,
    focus: Option<Vec3>,
    mesh: Mesh,
    leaves: Vec<(usize, Mesh)>,
}
impl Landscape {
    fn upload(
        mut self,
        device: &g::Device,
    ) -> (
        Shape,
        Vec<Screen>,
        Vec<(usize, Mat4)>,
        Vec<street_walkers::Walker>,
        Vec<scenery::road_traffic::Lane>,
    ) {
        let screens = self
            .leaves
            .into_iter()
            .map(|(stop, mesh)| Screen {
                stop,
                opening: 0.,
                leaves: Shape::upload_with_usage(
                    device,
                    mesh,
                    g::BufferUsages::VERTEX | g::BufferUsages::COPY_DST,
                ),
            })
            .collect();
        let seats = std::mem::take(&mut self.mesh.seated);
        let walkers = std::mem::take(&mut self.mesh.walkers);
        let lanes = std::mem::take(&mut self.mesh.lanes);
        (
            Shape::upload(device, self.mesh),
            screens,
            seats,
            walkers,
            lanes,
        )
    }
}
fn landscape(r: &Route, centre: f32, focus: Option<Vec3>) -> Landscape {
    let mut mesh = Mesh::default();
    let stops = scenery::build(
        &mut mesh,
        r,
        (centre - 780.).max(-230.),
        (centre + 1420.).min(r.length + 230.),
        focus,
    );
    let leaves = stops
        .into_iter()
        .map(|index| {
            let mut m = Mesh::default();
            scenery::platform_leaves(&mut m, r, &r.stops[index], 0.);
            (index, m)
        })
        .collect();
    Landscape {
        centre,
        focus,
        mesh,
        leaves,
    }
}

fn focus_shift(a: Option<Vec3>, b: Option<Vec3>) -> f32 {
    match (a, b) {
        (Some(a), Some(b)) => a.distance(b),
        (None, None) => 0.,
        _ => f32::INFINITY,
    }
}

impl Scene {
    fn build(device: &g::Device, key: usize, r: &Route, centre: f32, focus: Option<Vec3>) -> Self {
        let geometry = landscape(r, centre, focus);
        let mut cab = Mesh::default();
        let mut nose = Mesh::default();
        let mut tail = Mesh::default();
        let mut trailer = Mesh::default();
        coach::build(&mut cab, &r.code, r.color, true, r);
        coach::build(&mut nose, &r.code, r.color, false, r);
        coach::rear(&mut tail, &r.code, r.color, r);
        coach::trailer(&mut trailer, &r.code, r.color, false);
        let mut motor = Mesh::default();
        coach::trailer(&mut motor, &r.code, r.color, true);
        // End and middle cars share bodies, so each car's own number is a
        // separate small mesh drawn with the same car transform.
        let plates = (0..r.cars)
            .map(|car| {
                let number = coach::car_number(&r.code, r, car)?;
                let mut m = Mesh::default();
                let end = car == 0 || car + 1 == r.cars;
                coach::plates(&mut m, &r.code, end, &number, coach::place(&r.code, r, car));
                Some(Shape::upload(device, m))
            })
            .collect();
        println!(
            "{}  {} m   world {}   cab {}   train {} triangles",
            r.code,
            centre.round(),
            geometry.mesh.indices.len() / 3,
            cab.indices.len() / 3,
            (nose.indices.len() + trailer.indices.len()) / 3
        );
        let (land, screens, seats, walkers, lanes) = geometry.upload(device);
        Self {
            route: key,
            centre,
            focus,
            seats,
            walkers,
            lanes,
            land,
            river_view: None,
            screens,
            doors: scenery::DoorMotion::default(),
            cab: Shape::upload(device, cab),
            nose: Shape::upload(device, nose),
            tail: Shape::upload(device, tail),
            trailer: Shape::upload(device, trailer),
            motor: Shape::upload(device, motor),
            plates,
            leaves: leaves::Leaves::new(device, r),
            freight: freight::Freight::new(device, r),
            pans: (0..r.cars).map(|_| None).collect(),
            stream: None,
        }
    }
    fn body(&self, route: &Route, car: usize) -> &Shape {
        if car == 0 {
            &self.nose
        } else if car + 1 == route.cars {
            &self.tail
        } else if coach::motor(&route.code, route.cars, car) {
            &self.motor
        } else {
            &self.trailer
        }
    }
    fn train(&self, pass: &mut g::RenderPass, route: &Route) {
        for car in 0..route.cars {
            let body = self.body(route, car);
            body.draw(pass, car as u32 + 1);
            if let Some(plate) = &self.plates[car] {
                plate.draw(pass, car as u32 + 1);
            }
            self.leaves.car(route, car).draw(pass, car as u32 + 1);
            if let Some((_, panto)) = &self.pans[car] {
                panto.draw(pass, car as u32 + 1);
            }
        }
    }
    fn world(&self, pass: &mut g::RenderPass) {
        self.land.draw(pass, 0);
        for screen in &self.screens {
            screen.leaves.draw(pass, 0);
        }
    }
    fn update(
        &mut self,
        device: &g::Device,
        routes: &Arc<Vec<Route>>,
        centre: f32,
        focus: Option<Vec3>,
        redraw: Option<impl FnOnce() + Send + 'static>,
    ) {
        // Stay inside the 100 m facade / 210 m minor road LOD bands.
        // Keep the existing track prefetch and teleport distances.
        const PREFETCH: f32 = 80.;
        let shift = focus_shift(self.focus, focus);
        let along = (self.centre - centre).abs();
        // Keep the train and door state even on a teleport. A still capture
        // cannot wait for a later frame to pick up the requested city.
        let ready = if along > 650.
            || shift > 300.
            || redraw.is_none() && (shift > PREFETCH || along > 380.)
        {
            self.stream = None;
            Some(landscape(&routes[self.route], centre, focus))
        } else if let Some(rx) = &self.stream {
            match rx.try_recv() {
                Ok(mesh) => {
                    self.stream = None;
                    // The pilot may have turned back while building.
                    let error =
                        |at: f32, offset: f32| ((at - centre).abs() / 380.).max(offset / PREFETCH);
                    (error(mesh.centre, focus_shift(mesh.focus, focus)) < error(self.centre, shift))
                        .then_some(mesh)
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.stream = None;
                    None
                }
            }
        } else {
            None
        };
        if let Some(mesh) = ready {
            self.centre = mesh.centre;
            self.focus = mesh.focus;
            (
                self.land,
                self.screens,
                self.seats,
                self.walkers,
                self.lanes,
            ) = mesh.upload(device);
            self.river_view = None;
        }
        if let Some(redraw) = redraw
            && ((self.centre - centre).abs() > 380. || focus_shift(self.focus, focus) > PREFETCH)
        {
            let (tx, rx) = mpsc::sync_channel(1);
            let key = self.route;
            let runs = routes.clone();
            std::thread::spawn(move || {
                // An idle or paused window may already be in ControlFlow::Wait.
                // Wake once after publishing, never poll it at display rate.
                if tx.send(landscape(&runs[key], centre, focus)).is_ok() {
                    redraw();
                }
            });
            self.stream = Some(rx);
        }
    }
}

fn texture(
    device: &g::Device,
    w: u32,
    h: u32,
    format: g::TextureFormat,
    usage: g::TextureUsages,
    samples: u32,
) -> g::Texture {
    device.create_texture(&g::TextureDescriptor {
        label: None,
        size: g::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: g::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

// Upload the same transparent tree atlas as the WebGL route scenery.
// Weight RGB by coverage when reducing each mip to avoid pale cutout edges.
fn canopy(device: &g::Device, queue: &g::Queue) -> g::TextureView {
    let png = include_bytes!("../../../public/art/riverside-trees.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .expect("tree atlas");
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut data).expect("RGBA tree atlas");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let (mut width, mut height) = (info.width, info.height);
    let levels = 6;
    let atlas = device.create_texture(&g::TextureDescriptor {
        label: Some("Tree atlas"),
        size: g::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: g::TextureDimension::D2,
        format: g::TextureFormat::Rgba8UnormSrgb,
        usage: g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for level in 0..levels {
        let mut target = atlas.as_image_copy();
        target.mip_level = level;
        queue.write_texture(
            target,
            &data,
            g::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            g::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        if level + 1 == levels {
            break;
        }
        let mut reduced = vec![0; ((width / 2) * (height / 2) * 4) as usize];
        for y in 0..height / 2 {
            for x in 0..width / 2 {
                let mut rgb = [0u32; 3];
                let mut alpha = 0u32;
                for offset in [0, 1, width, width + 1] {
                    let i = ((2 * y * width + x * 2 + offset) * 4) as usize;
                    let a = data[i + 3] as u32;
                    alpha += a;
                    for k in 0..3 {
                        rgb[k] += a * data[i + k] as u32;
                    }
                }
                let i = ((y * (width / 2) + x) * 4) as usize;
                for k in 0..3 {
                    reduced[i + k] = (rgb[k] / alpha.max(1)) as u8;
                }
                reduced[i + 3] = (alpha / 4) as u8;
            }
        }
        data = reduced;
        width /= 2;
        height /= 2;
    }
    atlas.create_view(&Default::default())
}

const HDR: g::TextureFormat = g::TextureFormat::Rgba16Float;
const FILM: &str = include_str!("film.wgsl");

/// The film pass reads the multisampled depth for contact shadows. Without
/// MSAA the same code reads a plain depth texture and skips the extra samples.
fn film_source(samples: u32) -> std::borrow::Cow<'static, str> {
    if samples > 1 {
        return FILM.into();
    }
    let single = FILM
        .replace("texture_depth_multisampled_2d", "texture_depth_2d")
        .replace(
            "for(var sample=1;sample<4;sample++)",
            "for(var sample=1;sample<1;sample++)",
        );
    single.into()
}

fn film_pipeline(device: &g::Device, format: g::TextureFormat, samples: u32) -> g::RenderPipeline {
    let optics = device.create_shader_module(g::ShaderModuleDescriptor {
        label: Some("film.wgsl"),
        source: g::ShaderSource::Wgsl(film_source(samples)),
    });
    device.create_render_pipeline(&g::RenderPipelineDescriptor {
        label: Some("Develop HDR and contact shadows"),
        layout: None,
        vertex: g::VertexState {
            module: &optics,
            entry_point: Some("fullscreen"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(g::FragmentState {
            module: &optics,
            entry_point: Some("develop"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

const MESH_ATTRIBUTES: [g::VertexAttribute; 3] =
    g::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Uint32];
const MODEL_ATTRIBUTES: [g::VertexAttribute; 4] =
    g::vertex_attr_array![3=>Float32x4,4=>Float32x4,5=>Float32x4,6=>Float32x4];
const VERTEX_BUFFERS: [Option<g::VertexBufferLayout<'static>>; 2] = [
    Some(g::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: g::VertexStepMode::Vertex,
        attributes: &MESH_ATTRIBUTES,
    }),
    Some(g::VertexBufferLayout {
        array_stride: 64,
        step_mode: g::VertexStepMode::Instance,
        attributes: &MODEL_ATTRIBUTES,
    }),
];

/// Everything needed to rebuild the multisampled scene pipelines when the
/// sample count changes at run time.
struct Pipelines {
    shader: g::ShaderModule,
    common: g::PipelineLayout,
    sunlight: g::PipelineLayout,
    format: g::TextureFormat,
}

impl Pipelines {
    fn scene(&self, device: &g::Device, entry: &str, samples: u32) -> g::RenderPipeline {
        let reflection = matches!(entry, "mirror" | "door_mirror" | "river_mirror");
        let geometry = matches!(entry, "shade" | "glass") || reflection;
        let shader = &self.shader;
        device.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: Some(entry),
            layout: match entry {
                "overlay" => None,
                "shade" | "glass" => Some(&self.sunlight),
                _ => Some(&self.common),
            },
            vertex: g::VertexState {
                module: shader,
                entry_point: Some(match entry {
                    "door_mirror" => "reflected_door",
                    "river_mirror" => "reflected_river",
                    "mirror" => "reflected",
                    "glass" | "shade" => "vertex",
                    _ => "fullscreen",
                }),
                buffers: if geometry { &VERTEX_BUFFERS } else { &[] },
                compilation_options: Default::default(),
            },
            primitive: Default::default(),
            depth_stencil: (entry != "overlay").then_some(g::DepthStencilState {
                format: g::TextureFormat::Depth32Float,
                depth_write_enabled: Some(entry == "shade" || reflection),
                depth_compare: Some(if geometry {
                    g::CompareFunction::Greater
                } else {
                    g::CompareFunction::Always
                }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: g::MultisampleState {
                count: if entry == "overlay" || reflection {
                    1
                } else {
                    samples
                },
                ..Default::default()
            },
            fragment: Some(g::FragmentState {
                module: shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &[Some(g::ColorTargetState {
                    format: if entry == "overlay" { self.format } else { HDR },
                    blend: matches!(entry, "overlay" | "glass")
                        .then_some(g::BlendState::ALPHA_BLENDING),
                    write_mask: g::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }
}

/// Sun, city and headlight depth maps with the bind group that samples them
/// next to the two mirror targets. A 1×1 map stands in when sun shadows are
/// off; it is cleared to the far plane once, so every receiver stays lit.
struct ShadowMaps {
    shadow: g::TextureView,
    city_depth: g::TextureView,
    lamp_depth: g::TextureView,
    read: g::BindGroup,
}

fn shadow_maps(
    device: &g::Device,
    layout: &g::BindGroupLayout,
    compare: &g::Sampler,
    door_view: &g::TextureView,
    reflection: &g::TextureView,
    size: u32,
) -> ShadowMaps {
    let depth_map = |size| {
        texture(
            device,
            size,
            size,
            g::TextureFormat::Depth32Float,
            g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::RENDER_ATTACHMENT,
            1,
        )
        .create_view(&Default::default())
    };
    let shadow = depth_map(size.max(1));
    let city_depth = depth_map(size.max(1));
    let lamp_depth = depth_map(if size == 0 { 512 } else { 1024 });
    let view = g::BindingResource::TextureView;
    let entries = [
        (5, view(door_view)),
        (4, view(reflection)),
        (3, view(&city_depth)),
        (2, view(&lamp_depth)),
        (0, view(&shadow)),
        (1, g::BindingResource::Sampler(compare)),
    ]
    .map(|(binding, resource)| g::BindGroupEntry { binding, resource });
    let read = device.create_bind_group(&g::BindGroupDescriptor {
        label: Some("Shadow and mirror inputs"),
        layout,
        entries: &entries,
    });
    ShadowMaps {
        shadow,
        city_depth,
        lamp_depth,
        read,
    }
}
struct Targets {
    depth: g::TextureView,
    msaa: Option<g::TextureView>,
    frame: g::TextureView,
    inputs: g::BindGroup,
    panel: g::Texture,
    overlay_inputs: g::BindGroup,
}
#[allow(dead_code)] // Read by the host controls below.
pub struct Renderer {
    instance: g::Instance,
    source: SurfaceSource,
    settings: GraphicsSettings,
    msaa4: bool,
    suspended: bool,
    stats: FrameStats,
    shadows_cleared: bool,
    /// Set by streaming threads and state that needs another frame; read
    /// and cleared by `needs_redraw` for hosts that pace their own frames.
    wake: Arc<AtomicBool>,
    adapter_name: String,
    pipelines: Pipelines,
    shadow_layout: g::BindGroupLayout,
    compare: g::Sampler,
    surface: Option<g::Surface<'static>>,
    offscreen: Option<g::Texture>,
    config: Option<g::SurfaceConfiguration>,
    device: g::Device,
    queue: g::Queue,
    format: g::TextureFormat,
    width: u32,
    height: u32,
    targets: Targets,
    film: g::RenderPipeline,
    bindings: g::BindGroup,
    uniform: g::Buffer,
    projection: g::Buffer,
    models: g::Buffer,
    crowd: commuters::Crowd,
    traffic: traffic::Traffic,
    seated: seated::Models,
    sky: g::RenderPipeline,
    world: g::RenderPipeline,
    glass: g::RenderPipeline,
    overlay: g::RenderPipeline,
    shadows: ShadowMaps,
    reflection: g::TextureView,
    door_view: g::TextureView,
    reflection_depth: g::TextureView,
    mirror: g::RenderPipeline,
    river_mirror: g::RenderPipeline,
    door_mirror: g::RenderPipeline,
    city_pipeline: g::RenderPipeline,
    lamp_pipeline: g::RenderPipeline,
    shadow_pipeline: g::RenderPipeline,
    scene: Option<Scene>,
    hud: hud::Canvas,
    scale_factor: f64,
    last_ui: Option<Instant>,
}
impl Renderer {
    fn targets(
        device: &g::Device,
        w: u32,
        h: u32,
        film: &g::RenderPipeline,
        overlay: &g::RenderPipeline,
        projection: &g::Buffer,
        samples: u32,
    ) -> Targets {
        let render = g::TextureUsages::RENDER_ATTACHMENT;
        let sampled = render | g::TextureUsages::TEXTURE_BINDING;
        let view = |f, usage, samples| {
            texture(device, w, h, f, usage, samples).create_view(&Default::default())
        };
        let depth = view(g::TextureFormat::Depth32Float, sampled, samples);
        // Resolved every frame and never loaded: memoryless on Apple GPUs
        // (wgpu falls back to private storage where that is unsupported).
        let msaa = (samples > 1).then(|| {
            view(
                HDR,
                render | g::TextureUsages::TRANSIENT_ATTACHMENT,
                samples,
            )
        });
        let frame = view(HDR, sampled, 1);
        let sampler = device.create_sampler(&g::SamplerDescriptor {
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            ..Default::default()
        });
        let inputs = device.create_bind_group(&g::BindGroupDescriptor {
            label: Some("Film inputs"),
            layout: &film.get_bind_group_layout(0),
            entries: &[
                g::BindGroupEntry {
                    binding: 0,
                    resource: g::BindingResource::TextureView(&frame),
                },
                g::BindGroupEntry {
                    binding: 1,
                    resource: g::BindingResource::TextureView(&depth),
                },
                g::BindGroupEntry {
                    binding: 2,
                    resource: g::BindingResource::Sampler(&sampler),
                },
                g::BindGroupEntry {
                    binding: 3,
                    resource: projection.as_entire_binding(),
                },
            ],
        });
        let panel = texture(
            device,
            w,
            h,
            g::TextureFormat::Rgba8UnormSrgb,
            g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST,
            1,
        );
        let overlay_inputs = device.create_bind_group(&g::BindGroupDescriptor {
            label: Some("HUD input"),
            layout: &overlay.get_bind_group_layout(0),
            entries: &[g::BindGroupEntry {
                binding: 1,
                resource: g::BindingResource::TextureView(&panel.create_view(&Default::default())),
            }],
        });
        Targets {
            depth,
            msaa,
            frame,
            inputs,
            panel,
            overlay_inputs,
        }
    }
    pub fn new(window: Option<Arc<Window>>, width: u32, height: u32) -> Self {
        let scale_factor = window.as_ref().map_or(1.0, |w| w.scale_factor());
        let source = window.map_or(SurfaceSource::Offscreen, SurfaceSource::Window);
        Self::with_source(
            source,
            width,
            height,
            scale_factor,
            Some(GraphicsSettings::default()),
        )
        .unwrap_or_else(|e| panic!("{e}"))
    }

    /// Build the renderer for any surface. `width`/`height` are the physical
    /// pixels to render (the iOS host passes bounds × contentsScale × its
    /// render scale, and the matching `scale_factor` for HUD layout).
    /// UIKit sources must be created on the main thread. `None` settings
    /// pick the defaults for this GPU and memory size.
    pub fn with_source(
        source: SurfaceSource,
        width: u32,
        height: u32,
        scale_factor: f64,
        settings: Option<GraphicsSettings>,
    ) -> Result<Self, RenderError> {
        let (width, height) = (width.max(1), height.max(1));
        let mut desc = g::InstanceDescriptor::new_without_display_handle();
        desc.backends = g::Backends::METAL;
        let instance = g::Instance::new(desc);
        let surface = source.create(&instance)?;
        let adapter = pollster::block_on(instance.request_adapter(&g::RequestAdapterOptions {
            compatible_surface: surface.as_ref(),
            power_preference: g::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            ..Default::default()
        }))
        .map_err(|e| RenderError::NoAdapter(e.to_string()))?;
        let info = adapter.get_info();
        println!("{}  {:?}", info.name, info.backend);
        if info.backend != g::Backend::Metal {
            return Err(RenderError::NoAdapter(format!(
                "{:?} backend",
                info.backend
            )));
        }
        let msaa4 = [HDR, g::TextureFormat::Depth32Float].iter().all(|&f| {
            adapter
                .get_texture_format_features(f)
                .flags
                .sample_count_supported(4)
        });
        let settings = settings
            .unwrap_or_else(|| {
                let pixels = u64::from(width) * u64::from(height);
                settings::recommended(&info.name, settings::physical_memory(), pixels).0
            })
            .clamped(msaa4);
        // The WebGPU defaults fit every Metal GPU the app targets. Should a
        // device report less, ask for what it has and let creation fail with
        // an error the host can show instead of a panic.
        let defaults = g::Limits::default();
        let required_limits = if defaults.check_limits(&adapter.limits()) {
            defaults
        } else {
            adapter.limits()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&g::DeviceDescriptor {
            label: Some("Seoul Metal"),
            required_limits,
            ..Default::default()
        }))
        .map_err(|e| RenderError::Device(e.to_string()))?;
        let config = match &surface {
            Some(s) => {
                let mut config = s
                    .get_default_config(&adapter, width, height)
                    .ok_or(RenderError::UnsupportedSurface)?;
                if let Some(fmt) = s
                    .get_capabilities(&adapter)
                    .formats
                    .into_iter()
                    .find(|f| f.is_srgb())
                {
                    config.format = fmt;
                }
                config.desired_maximum_frame_latency = settings.frame_latency;
                config.present_mode = g::PresentMode::Fifo;
                s.configure(&device, &config);
                Some(config)
            }
            None => None,
        };
        let format = config
            .as_ref()
            .map(|c| c.format)
            .unwrap_or(g::TextureFormat::Rgba8UnormSrgb);
        let film = film_pipeline(&device, format, settings.msaa);
        let projection = device.create_buffer(&g::BufferDescriptor {
            label: Some("Film projection scale"),
            size: 16,
            usage: g::BufferUsages::UNIFORM | g::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&g::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                g::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: g::ShaderStages::VERTEX_FRAGMENT,
                    ty: g::BindingType::Buffer {
                        ty: g::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: g::TextureSampleType::Float { filterable: true },
                        view_dimension: g::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: g::TextureSampleType::Float { filterable: true },
                        view_dimension: g::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Sampler(g::SamplerBindingType::Filtering),
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: g::TextureSampleType::Float { filterable: true },
                        view_dimension: g::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Sampler(g::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let buffer = |usage, size| {
            device.create_buffer(&g::BufferDescriptor {
                label: None,
                usage: usage | g::BufferUsages::COPY_DST,
                size,
                mapped_at_creation: false,
            })
        };
        let uniform = buffer(g::BufferUsages::UNIFORM, size_of::<Camera>() as u64);
        let models = buffer(
            g::BufferUsages::VERTEX,
            64 * (32
                + commuters::MAX_RIDERS as u64
                + 2 * street_walkers::LIMIT as u64
                + freight::CARS as u64
                + traffic::LIMIT as u64
                + seated::CAPACITY as u64),
        );
        let crowd = commuters::Crowd::new(&device);
        let traffic = traffic::Traffic::new(&device);
        let seated = seated::Models::new(&device);
        let leaves = canopy(&device, &queue);
        let environment = device
            .create_texture_with_data(
                &queue,
                &g::TextureDescriptor {
                    label: Some("Seoul sky and station radiance"),
                    size: g::Extent3d {
                        width: 1024,
                        height: 512,
                        depth_or_array_layers: 3,
                    },
                    mip_level_count: 7,
                    sample_count: 1,
                    dimension: g::TextureDimension::D2,
                    format: g::TextureFormat::Rgba16Float,
                    usage: g::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                g::util::TextureDataOrder::LayerMajor,
                include_bytes!(concat!(env!("OUT_DIR"), "/environment.rgba16")),
            )
            .create_view(&Default::default());
        let materials = device
            .create_texture_with_data(
                &queue,
                &g::TextureDescriptor {
                    label: Some("Station surfaces: albedo/roughness and tangent normals"),
                    size: g::Extent3d {
                        width: 512,
                        height: 512,
                        depth_or_array_layers: 10,
                    },
                    mip_level_count: 10,
                    sample_count: 1,
                    dimension: g::TextureDimension::D2,
                    format: g::TextureFormat::Rgba8Unorm,
                    usage: g::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                g::util::TextureDataOrder::LayerMajor,
                include_bytes!(concat!(env!("OUT_DIR"), "/surfaces.rgba")),
            )
            .create_view(&Default::default());
        let repeat = device.create_sampler(&g::SamplerDescriptor {
            address_mode_u: g::AddressMode::Repeat,
            address_mode_v: g::AddressMode::Repeat,
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            mipmap_filter: g::MipmapFilterMode::Linear,
            anisotropy_clamp: 4,
            ..Default::default()
        });
        let sampler = device.create_sampler(&g::SamplerDescriptor {
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            ..Default::default()
        });
        let bindings = device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                g::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                g::BindGroupEntry {
                    binding: 6,
                    resource: g::BindingResource::TextureView(&environment),
                },
                g::BindGroupEntry {
                    binding: 4,
                    resource: g::BindingResource::TextureView(&materials),
                },
                g::BindGroupEntry {
                    binding: 5,
                    resource: g::BindingResource::Sampler(&repeat),
                },
                g::BindGroupEntry {
                    binding: 3,
                    resource: g::BindingResource::TextureView(&leaves),
                },
                g::BindGroupEntry {
                    binding: 2,
                    resource: g::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let shader = device.create_shader_module(g::include_wgsl!("scene.wgsl"));
        let common = device.create_pipeline_layout(&g::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        // The polished floor needs silhouettes and light positions, not
        // a second full-resolution copy of the scene.
        let reflection = texture(
            &device,
            720,
            405,
            HDR,
            g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
            1,
        )
        .create_view(&Default::default());
        let door_view = texture(
            &device,
            720,
            405,
            HDR,
            g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
            1,
        )
        .create_view(&Default::default());
        let reflection_depth = texture(
            &device,
            720,
            405,
            g::TextureFormat::Depth32Float,
            g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TRANSIENT_ATTACHMENT,
            1,
        )
        .create_view(&Default::default());
        let compare = device.create_sampler(&g::SamplerDescriptor {
            compare: Some(g::CompareFunction::LessEqual),
            min_filter: g::FilterMode::Linear,
            mag_filter: g::FilterMode::Linear,
            ..Default::default()
        });
        let shadow_layout = device.create_bind_group_layout(&g::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                g::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: g::TextureSampleType::Float { filterable: true },
                        view_dimension: g::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: g::TextureSampleType::Float { filterable: true },
                        view_dimension: g::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: g::TextureSampleType::Depth,
                        view_dimension: g::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: g::TextureSampleType::Depth,
                        view_dimension: g::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: g::TextureSampleType::Depth,
                        view_dimension: g::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Sampler(g::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        let shadows = shadow_maps(
            &device,
            &shadow_layout,
            &compare,
            &door_view,
            &reflection,
            settings.shadow_map,
        );
        let sunlight = device.create_pipeline_layout(&g::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout), Some(&shadow_layout)],
            immediate_size: 0,
        });
        let depth_pipeline = |entry: &str| {
            device.create_render_pipeline(&g::RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&common),
                vertex: g::VertexState {
                    module: &shader,
                    entry_point: Some(entry),
                    buffers: &VERTEX_BUFFERS,
                    compilation_options: Default::default(),
                },
                primitive: Default::default(),
                depth_stencil: Some(g::DepthStencilState {
                    format: g::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(g::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: g::DepthBiasState {
                        constant: 2,
                        slope_scale: 1.8,
                        clamp: 0.,
                    },
                }),
                multisample: Default::default(),
                fragment: Some(g::FragmentState {
                    module: &shader,
                    entry_point: Some("mask_shadow"),
                    compilation_options: Default::default(),
                    targets: &[],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let shadow_pipeline = depth_pipeline("caster");
        let city_pipeline = depth_pipeline("city_caster");
        let lamp_pipeline = depth_pipeline("lamp_caster");
        let pipelines = Pipelines {
            shader,
            common,
            sunlight,
            format,
        };
        let pipeline = |entry| pipelines.scene(&device, entry, settings.msaa);
        let (sky, world, overlay) = (pipeline("sky"), pipeline("shade"), pipeline("overlay"));
        let glass = pipeline("glass");
        let mirror = pipeline("mirror");
        let river_mirror = pipeline("river_mirror");
        let door_mirror = pipeline("door_mirror");
        let targets = Self::targets(
            &device,
            width,
            height,
            &film,
            &overlay,
            &projection,
            settings.msaa,
        );
        let adapter_name = info.name;
        Ok(Self {
            source,
            settings,
            msaa4,
            suspended: false,
            stats: FrameStats::default(),
            shadows_cleared: false,
            wake: Arc::new(AtomicBool::new(true)),
            adapter_name,
            pipelines,
            shadow_layout,
            compare,
            instance,
            surface,
            offscreen: None,
            config,
            device,
            queue,
            format,
            width,
            height,
            targets,
            film,
            bindings,
            uniform,
            projection,
            models,
            crowd,
            traffic,
            seated,
            sky,
            world,
            glass,
            overlay,
            shadows,
            reflection,
            door_view,
            reflection_depth,
            mirror,
            river_mirror,
            door_mirror,
            city_pipeline,
            lamp_pipeline,
            shadow_pipeline,
            scene: None,
            hud: hud::Canvas::new(width, height, scale_factor),
            scale_factor,
            last_ui: None,
        })
    }
    pub fn invalidate_ui(&mut self) {
        self.last_ui = None;
    }
    pub fn has_waiting_passengers(&self) -> bool {
        self.crowd.visible()
    }
    pub fn resize(&mut self, width: u32, height: u32, scale_factor: f64) {
        if width == 0 || height == 0 {
            return;
        }
        let resized = (self.width, self.height) != (width, height);
        // Keep the size even while suspended, so `resume` configures the
        // new surface to match the render targets after a rotation.
        if let Some(cfg) = &mut self.config {
            cfg.width = width;
            cfg.height = height;
            if let Some(surface) = &self.surface {
                surface.configure(&self.device, cfg);
            }
        }
        if resized {
            self.offscreen = None;
            self.width = width;
            self.height = height;
            self.rebuild_targets();
        }
        if resized || self.scale_factor != scale_factor {
            self.scale_factor = scale_factor;
            self.hud = hud::Canvas::new(width, height, scale_factor);
            self.invalidate_ui();
        }
        self.wake.store(true, Ordering::Relaxed);
    }

    fn rebuild_targets(&mut self) {
        self.targets = Self::targets(
            &self.device,
            self.width,
            self.height,
            &self.film,
            &self.overlay,
            &self.projection,
            self.settings.msaa,
        );
    }

    pub fn draw(
        &mut self,
        runs: &Arc<Vec<Route>>,
        key: usize,
        d: &Drive,
        selection: (usize, usize),
        save: Option<&Path>,
        window: Option<&Arc<Window>>,
    ) -> FrameOutcome {
        let started = Instant::now();
        if self.suspended {
            self.stats.skipped += 1;
            return FrameOutcome::Skipped(SkipReason::Suspended);
        }
        let route = &runs[key];
        let position = d.position as f32;
        let capture_distance = d.capture_distance(route);
        let centre = capture_distance.unwrap_or(position);
        let focus = d.detached_eye().and_then(|eye| {
            let rail = route.sample(centre);
            let lateral = (eye - rail.p).with_y(0.).length();
            (lateral > 64. || rail.tunnel && outside_bore(eye, rail.p) > 0.)
                .then_some(eye.with_y(0.))
        });
        if self.scene.as_ref().is_none_or(|s| s.route != key) {
            self.scene = Some(Scene::build(&self.device, key, route, centre, focus));
            self.last_ui = None;
        }
        let scene = self.scene.as_mut().unwrap();
        // Stream in the background whenever frames reach a display, so an
        // iOS view without a winit window is not stalled by a synchronous
        // city build. Offscreen captures still build what they need now.
        let redraw = (window.is_some() || !self.source.is_offscreen()).then(|| {
            let weak = window.map(Arc::downgrade);
            let wake = self.wake.clone();
            move || {
                wake.store(true, Ordering::Relaxed);
                if let Some(window) = weak.and_then(|w| w.upgrade()) {
                    window.request_redraw();
                }
            }
        });
        scene.update(&self.device, runs, centre, focus, redraw);
        scene.doors.update(d, route);
        scene
            .leaves
            .update(&self.queue, d, route, scene.doors.opening());
        if scene.doors.moving(d) {
            // Manual dwell otherwise stops redrawing as soon as the key is released.
            self.wake.store(true, Ordering::Relaxed);
            if let Some(window) = window {
                window.request_redraw();
            }
        }
        for screen in &mut scene.screens {
            let stop = &route.stops[screen.stop];
            let opening = scene.doors.at(stop.d);
            if screen.opening != opening {
                let mut mesh = Mesh::default();
                scenery::platform_leaves(&mut mesh, route, stop, opening);
                // Sliding moves vertices only. Keep both index ranges and the
                // original allocation, including the transparent glass pass.
                let vertices = bytemuck::cast_slice(&mesh.vertices);
                debug_assert_eq!(screen.leaves.v.size(), vertices.len() as u64);
                self.queue.write_buffer(&screen.leaves.v, 0, vertices);
                screen.opening = opening;
            }
        }
        let mut cam = camera(
            d,
            route,
            self.width as f32 / self.height as f32,
            capture_distance,
        );
        let relative = Vec3::from_slice(&cam.eye) - Vec3::from_slice(&cam.station);
        let side = Vec3::new(cam.platform[0], 0., cam.platform[1]);
        let longitudinal = relative.dot(Vec3::Y.cross(side)).abs();
        let optical_weight = if self.settings.reflections && cam.platform[3] != 0. {
            ((cam.station[3] + 24. - longitudinal) / 24.).clamp(0., 1.)
                * ((6.8 - relative.y) / 1.5).clamp(0., 1.)
                * ((relative.y - 1.14) / 0.45).clamp(0., 1.)
                * ((14. - relative.dot(side).abs()) / 4.).clamp(0., 1.)
        } else {
            0.
        };
        let reflect = optical_weight > 0.;
        // The platform has priority. Only one mirror ever writes this target,
        // and skipped water views never sample the platform or a stale frame.
        let river = self.settings.reflections && !reflect && cam.han_visible();
        let mut refresh_river = river;
        if river {
            cam.water[0] = 1.;
            if save.is_none()
                && let Some(clip) = scene.river_view.as_ref().and_then(|v| v.reproject(&cam))
            {
                cam.water_clip = clip;
                refresh_river = false;
            }
        } else {
            scene.river_view = None;
        }
        if reflect {
            cam.forward[3] = self.width as f32;
            cam.up[3] = self.height as f32;
        }
        let focal = 1. / (d.fov.to_radians() * 0.5).tan();
        self.queue.write_buffer(
            &self.projection,
            0,
            bytemuck::bytes_of(&[focal, optical_weight, d.near(), 0.]),
        );
        let mut transforms = vec![Mat4::IDENTITY];
        for car in 0..route.cars {
            let mut f = route.sample(d.lead(route) - car as f32 * route.car_length);
            let line5 = matches!(route.code.as_str(), "K5" | "K5M");
            let collector = if line5 {
                if route.dir == 1 {
                    matches!(car, 2 | 6)
                } else {
                    matches!(car, 1 | 5)
                }
            } else {
                car % 3 == 1 && car + 1 < route.cars
            };
            if !collector || f.wire <= 0. {
                scene.pans[car] = None;
            } else if scene.pans[car].as_ref().is_none_or(|(h, _)| *h != f.wire) {
                let mut panto = Mesh::default();
                coach::pantograph(&mut panto, &route.code, f.wire);
                if line5 && route.dir == 1 {
                    panto.scale_from(0, Vec3::new(-1., 1., -1.));
                }
                scene.pans[car] = Some((f.wire, Shape::upload(&self.device, panto)));
            }
            if car != 0 && car + 1 == route.cars {
                f.r = -f.r;
                f.f = -f.f;
            }
            // Keep the driver's desk and eye point a constant distance from
            // the windscreen, even on short light-rail vehicles.
            if d.view == View::Cab && car == 0 {
                f.p += f.f * (route.car_length * 0.5 - 10.);
                transforms.push(model(f, 1.));
            } else {
                transforms.push(model(f, route.car_length / 20.));
            }
        }
        self.crowd.update(
            route,
            d,
            &scene.walkers,
            Vec3::from_slice(&cam.eye),
            &mut transforms,
        );
        let cabin = self.seated.update(
            &scene.seats,
            route,
            d,
            Vec3::from_slice(&cam.eye),
            &mut transforms,
        );
        cam.cabin_riders = [cabin.start as f32, cabin.end as f32, 0., 0.];
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&cam));
        if let Some(freight) = &mut scene.freight {
            freight.update(route, d, &mut transforms);
        }
        // Simulation time, as the web uses `sim.elapsed`: frozen in pause
        // and menus, and continuous across landscape streaming.
        self.traffic.update(
            &scene.lanes,
            Vec3::from_slice(&cam.eye),
            d.elapsed,
            &mut transforms,
        );
        self.queue
            .write_buffer(&self.models, 0, bytemuck::cast_slice(&transforms));
        let instruments = if d.view == View::Cab {
            let mut m = Mesh::default();
            coach::instruments(
                &mut m,
                (d.speed * 3.6) as f32,
                d.notch,
                d.doors,
                &route.code,
                position,
                route,
                d.instruments,
            );
            Some(Shape::upload(&self.device, m))
        } else {
            None
        };
        if self.surface.is_none()
            || self
                .last_ui
                .is_none_or(|t| t.elapsed() > Duration::from_millis(45))
        {
            self.hud.update(d, route, &runs[selection.0], selection.1);
            self.queue.write_texture(
                self.targets.panel.as_image_copy(),
                &self.hud.pixels,
                g::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.width * 4),
                    rows_per_image: None,
                },
                self.targets.panel.size(),
            );
            self.last_ui = Some(Instant::now());
        }
        let acquire = Instant::now();
        let surface = if let Some(surface) = &self.surface {
            use g::CurrentSurfaceTexture::*;
            let skip = match surface.get_current_texture() {
                Success(t) | Suboptimal(t) => Ok(t),
                Timeout => Err(SkipReason::Timeout),
                Occluded => Err(SkipReason::Occluded),
                // Rebuild from the same source rather than panicking: iOS
                // can invalidate the layer across backgrounding or rotation.
                Lost | Outdated | Validation => match self.source.create(&self.instance) {
                    Ok(surface) => {
                        if let (Some(surface), Some(cfg)) = (&surface, &self.config) {
                            surface.configure(&self.device, cfg);
                        }
                        self.surface = surface;
                        Err(SkipReason::SurfaceRecreated)
                    }
                    Err(_) => {
                        self.surface = None;
                        Err(SkipReason::NoSurface)
                    }
                },
            };
            match skip {
                Ok(t) => Some(t),
                Err(reason) => {
                    self.stats.skipped += 1;
                    if reason != SkipReason::Occluded {
                        self.wake.store(true, Ordering::Relaxed);
                        if let Some(w) = window {
                            w.request_redraw()
                        }
                    }
                    return FrameOutcome::Skipped(reason);
                }
            }
        } else if !self.source.is_offscreen() {
            // A display source whose surface could not be recreated.
            self.stats.skipped += 1;
            return FrameOutcome::Skipped(SkipReason::NoSurface);
        } else {
            None
        };
        let acquired = acquire.elapsed();
        // Reuse the same attachment even when only the last frame is read back.
        let output = if let Some(frame) = &surface {
            &frame.texture
        } else {
            self.offscreen.get_or_insert_with(|| {
                texture(
                    &self.device,
                    self.width,
                    self.height,
                    self.format,
                    g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
                    1,
                )
            })
        };
        let target = output.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let door =
            reflect && relative.dot(Vec3::from_slice(&cam.screen_plane)) + cam.screen_plane[3] > 0.;
        for (name, view, pipeline, enabled) in [
            (
                "Platform reflection",
                &self.reflection,
                &self.mirror,
                reflect,
            ),
            ("Door reflection", &self.door_view, &self.door_mirror, door),
            (
                "Han reflection",
                &self.reflection,
                &self.river_mirror,
                refresh_river,
            ),
        ] {
            if !enabled {
                continue;
            }
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some(name),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations {
                        load: g::LoadOp::Clear(if river {
                            g::Color::TRANSPARENT
                        } else {
                            g::Color::BLACK
                        }),
                        store: g::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &self.reflection_depth,
                    depth_ops: Some(g::Operations {
                        load: g::LoadOp::Clear(0.),
                        store: g::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(1, self.models.slice(..));
            if river {
                scene.land.draw(&mut pass, 0);
                scene.river_view = Some(RiverView {
                    eye: Vec3::from_slice(&cam.eye),
                    clip: cam.clip,
                    night: cam.mode[0],
                    clock: cam.water[2],
                });
                continue;
            }
            scene.world(&mut pass);
            self.seated.draw(&mut pass);
            if self.settings.crowd {
                self.crowd.draw(&mut pass);
            }
            if let Some(freight) = &scene.freight {
                freight.draw(&mut pass);
            }
            if self.settings.traffic {
                self.traffic.draw(&mut pass, false);
            }
            if matches!(
                d.view,
                View::Chase | View::Drone | View::Platform | View::Saloon
            ) {
                scene.train(&mut pass, route);
            }
        }
        let sun = self.settings.shadow_map > 0;
        let sunlight = sun && cam.mode[0] < 1. && cam.mode[1] < 1.;
        if !sun && !self.shadows_cleared {
            // Placeholder 1×1 maps: clear to the far plane once so the
            // shader's comparison leaves every receiver in sunlight.
            for view in [&self.shadows.shadow, &self.shadows.city_depth] {
                encoder.begin_render_pass(&g::RenderPassDescriptor {
                    label: Some("Sun shadows off"),
                    depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: Some(g::Operations {
                            load: g::LoadOp::Clear(1.),
                            store: g::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
            }
            self.shadows_cleared = true;
        }
        for (name, enabled, view, pipeline, moving, train) in [
            (
                "Near sunlight",
                sunlight,
                &self.shadows.shadow,
                &self.shadow_pipeline,
                true,
                true,
            ),
            (
                "City sunlight",
                sunlight,
                &self.shadows.city_depth,
                &self.city_pipeline,
                false,
                false,
            ),
            (
                "Headlight depth",
                d.lights || d.fog_lights,
                &self.shadows.lamp_depth,
                &self.lamp_pipeline,
                true,
                false,
            ),
        ] {
            if !enabled {
                continue;
            }
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some(name),
                color_attachments: &[],
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(g::Operations {
                        load: g::LoadOp::Clear(1.),
                        store: g::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(1, self.models.slice(..));
            scene.world(&mut pass);
            if moving {
                self.seated.draw(&mut pass);
                if self.settings.crowd {
                    self.crowd.draw(&mut pass);
                }
                if let Some(freight) = &scene.freight {
                    freight.draw(&mut pass);
                }
                if self.settings.traffic {
                    self.traffic.draw(&mut pass, false);
                }
            }
            if train
                && matches!(
                    d.view,
                    View::Chase | View::Drone | View::Platform | View::Saloon
                )
            {
                scene.train(&mut pass, route);
            } else if train && d.view == View::Cab {
                scene.cab.draw(&mut pass, 1);
            }
        }
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: self.targets.msaa.as_ref().unwrap_or(&self.targets.frame),
                    depth_slice: None,
                    resolve_target: self.targets.msaa.as_ref().map(|_| &self.targets.frame),
                    ops: g::Operations {
                        load: g::LoadOp::Clear(g::Color::BLACK),
                        store: if self.targets.msaa.is_some() {
                            g::StoreOp::Discard
                        } else {
                            g::StoreOp::Store
                        },
                    },
                })],
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &self.targets.depth,
                    depth_ops: Some(g::Operations {
                        load: g::LoadOp::Clear(0.),
                        store: g::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.world);
            pass.set_bind_group(1, &self.shadows.read, &[]);
            pass.set_vertex_buffer(1, self.models.slice(..));
            scene.world(&mut pass);
            self.seated.draw(&mut pass);
            if self.settings.crowd {
                self.crowd.draw(&mut pass);
            }
            if let Some(freight) = &scene.freight {
                freight.draw(&mut pass);
            }
            if self.settings.traffic {
                self.traffic.draw(&mut pass, false);
            }
            if let Some(display) = instruments {
                scene.cab.draw(&mut pass, 1);
                display.draw(&mut pass, 1);
            } else if d.view != View::Front {
                scene.train(&mut pass, route);
            }
            // Draw single-pane architectural glass after train and track,
            // never into the sun depth map or the opaque depth buffer.
            if scene.land.n < scene.land.end
                || !scene.screens.is_empty()
                || d.view != View::Front
                || self.settings.traffic && self.traffic.count() > 0
            {
                pass.set_pipeline(&self.glass);
                if self.settings.traffic {
                    self.traffic.draw(&mut pass, true);
                }
                if !matches!(d.view, View::Cab | View::Front) {
                    for car in 0..route.cars {
                        let body = scene.body(route, car);
                        body.draw_range(&mut pass, car as u32 + 1, body.n..body.end);
                        let leaves = scene.leaves.car(route, car);
                        leaves.draw_range(&mut pass, car as u32 + 1, leaves.n..leaves.end);
                    }
                }
                scene
                    .land
                    .draw_range(&mut pass, 0, scene.land.n..scene.land.end);
                for screen in &scene.screens {
                    let leaves = &screen.leaves;
                    leaves.draw_range(&mut pass, 0, leaves.n..leaves.end);
                }
                if d.view == View::Cab {
                    scene
                        .cab
                        .draw_range(&mut pass, 1, scene.cab.n..scene.cab.end);
                }
            }
        }
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("Film and HUD"),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: &target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations {
                        load: g::LoadOp::Clear(g::Color::BLACK),
                        store: g::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.film);
            pass.set_bind_group(0, &self.targets.inputs, &[]);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.overlay);
            pass.set_bind_group(0, &self.targets.overlay_inputs, &[]);
            pass.draw(0..3, 0..1);
        }
        if let Some(frame) = surface {
            self.queue.submit([encoder.finish()]);
            if let Some(w) = window {
                w.pre_present_notify()
            }
            self.queue.present(frame);
            self.stats.record(started.elapsed(), acquired);
            FrameOutcome::Presented
        } else if let Some(path) = save {
            let stride = (self.width * 4).next_multiple_of(256);
            let data = self.device.create_buffer(&g::BufferDescriptor {
                label: None,
                size: (self.height * stride) as u64,
                usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                output.as_image_copy(),
                g::TexelCopyBufferInfo {
                    buffer: &data,
                    layout: g::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(stride),
                        rows_per_image: None,
                    },
                },
                output.size(),
            );
            self.queue.submit([encoder.finish()]);
            data.map_async(g::MapMode::Read, .., |r| r.expect("image readback"));
            self.device.poll(g::PollType::wait_indefinitely()).unwrap();
            let bytes = data.slice(..).get_mapped_range().unwrap();
            let rgba: Vec<_> = bytes
                .chunks_exact(stride as usize)
                .flat_map(|line| line[..(self.width * 4) as usize].iter().copied())
                .collect();
            let mut png = png::Encoder::new(
                std::io::BufWriter::new(std::fs::File::create(path).unwrap()),
                self.width,
                self.height,
            );
            png.set_color(png::ColorType::Rgba);
            png.set_depth(png::BitDepth::Eight);
            png.write_header().unwrap().write_image_data(&rgba).unwrap();
            println!("Saved {}", path.display());
            FrameOutcome::Saved
        } else {
            self.queue.submit([encoder.finish()]);
            self.device.poll(g::PollType::wait_indefinitely()).unwrap();
            self.stats.record(started.elapsed(), acquired);
            FrameOutcome::Rendered
        }
    }
}

/// Host controls for the iOS shell (FFI in the library target). The
/// desktop binary does not call them yet.
#[allow(dead_code)]
impl Renderer {
    /// The Metal adapter name, e.g. "Apple A17 Pro GPU".
    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    /// Defaults for this device and the suggested render scale for the host.
    /// `native_pixels` is bounds × contentsScale before any render scale.
    pub fn recommended_settings(&self, native_pixels: u64) -> (GraphicsSettings, f32) {
        let (s, scale) = settings::recommended(
            &self.adapter_name,
            settings::physical_memory(),
            native_pixels,
        );
        (s.clamped(self.msaa4), scale)
    }

    pub fn settings(&self) -> GraphicsSettings {
        self.settings
    }

    pub fn render_options() -> &'static [RenderOption] {
        RENDER_OPTIONS
    }

    /// Apply new settings; returns what was actually applied after snapping
    /// to supported values. Changing MSAA rebuilds pipelines and targets
    /// (one slow frame); changing shadows reallocates the depth maps.
    pub fn set_settings(&mut self, settings: GraphicsSettings) -> GraphicsSettings {
        let new = settings.clamped(self.msaa4);
        let old = std::mem::replace(&mut self.settings, new);
        if new.msaa != old.msaa {
            self.film = film_pipeline(&self.device, self.pipelines.format, new.msaa);
            self.sky = self.pipelines.scene(&self.device, "sky", new.msaa);
            self.world = self.pipelines.scene(&self.device, "shade", new.msaa);
            self.glass = self.pipelines.scene(&self.device, "glass", new.msaa);
            self.rebuild_targets();
            self.invalidate_ui();
        }
        if new.shadow_map != old.shadow_map {
            self.shadows = shadow_maps(
                &self.device,
                &self.shadow_layout,
                &self.compare,
                &self.door_view,
                &self.reflection,
                new.shadow_map,
            );
            self.shadows_cleared = false;
        }
        if !new.reflections {
            if let Some(scene) = &mut self.scene {
                scene.river_view = None;
            }
        }
        if new.frame_latency != old.frame_latency
            && let (Some(surface), Some(cfg)) = (&self.surface, &mut self.config)
        {
            cfg.desired_maximum_frame_latency = new.frame_latency;
            surface.configure(&self.device, cfg);
        }
        self.wake.store(true, Ordering::Relaxed);
        new
    }

    /// Set one option from `render_options()` by id (toggles take 0/1) and
    /// return the value actually applied, or `None` for an unknown id.
    pub fn set_option(&mut self, id: &str, value: u32) -> Option<u32> {
        let wanted = self.settings.with(id, value)?;
        self.set_settings(wanted).get(id)
    }

    /// Call when the app leaves the foreground: iOS kills apps that submit
    /// GPU work in the background. The surface is released; `draw` then
    /// returns `Skipped(Suspended)` until `resume`.
    pub fn suspend(&mut self) {
        self.suspended = true;
        self.surface = None;
        // Let in-flight frames finish before the layer may go away.
        let _ = self.device.poll(g::PollType::wait_indefinitely());
    }

    /// Recreate the surface from `source`, or from the previous one when
    /// `None`. On failure the renderer stays suspended and the error is
    /// returned so the host can retry with a fresh view.
    pub fn resume(&mut self, source: Option<SurfaceSource>) -> Result<(), RenderError> {
        let source = source.unwrap_or_else(|| self.source.clone());
        let surface = source.create(&self.instance)?;
        match (&surface, &self.config) {
            (Some(surface), Some(cfg)) => surface.configure(&self.device, cfg),
            // Pipelines were built for an offscreen format; a display needs
            // a renderer created with a display source.
            (Some(_), None) => return Err(RenderError::UnsupportedSurface),
            _ => {}
        }
        self.source = source;
        self.surface = surface;
        self.suspended = false;
        self.invalidate_ui();
        self.wake.store(true, Ordering::Relaxed);
        Ok(())
    }

    pub fn is_suspended(&self) -> bool {
        self.suspended
    }

    /// Respond to a memory warning. Neither level lowers quality settings;
    /// the host decides that.
    pub fn trim_memory(&mut self, pressure: MemoryPressure) {
        self.offscreen = None;
        if let Some(scene) = &mut self.scene {
            scene.river_view = None;
        }
        if pressure == MemoryPressure::Critical {
            // Rebuilt synchronously on the next frame: a visible hitch, but
            // the streamed city is the largest allocation the renderer owns.
            self.scene = None;
        }
        let _ = self.device.poll(g::PollType::wait_indefinitely());
        self.wake.store(true, Ordering::Relaxed);
    }

    /// Door leaves as last drawn: opening 0 (closed) to 1 (open), and
    /// whether they are still moving. `None` before the first frame or
    /// after `trim_memory(Critical)` until the next one.
    pub fn door_motion(&self, d: &Drive) -> Option<(f32, bool)> {
        self.scene
            .as_ref()
            .map(|s| (s.doors.opening(), s.doors.moving(d)))
    }

    pub fn frame_stats(&self) -> FrameStats {
        self.stats
    }

    /// True once since the last call when something changed that the host
    /// cannot see: a streamed landscape arrived, doors are moving, the
    /// surface was rebuilt, or settings changed. Hosts that only draw on
    /// demand (paused, idle) can poll this every display tick.
    pub fn needs_redraw(&self) -> bool {
        self.wake.swap(false, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_flight() {
        let out = Path::new("target/check/flight");
        std::fs::create_dir_all(out).unwrap();
        let runs = Arc::new(Route::catalog());
        let mut renderer = Renderer::new(None, 640, 360);
        for (code, station, target) in [
            ("K2", "212", Vec3::new(8416., 90., 2230.)),
            ("K5", "529", Vec3::new(-3905., 90., 1489.)),
        ] {
            let key = runs
                .iter()
                .position(|r| r.code == code && r.dir == 1)
                .unwrap();
            let route = &runs[key];
            let index = route.stops.iter().position(|s| s.code == station).unwrap();
            let stop = &route.stops[index];
            let mut d = Drive::new(stop);
            d.start_time(720);
            d.hud = false;
            d.toggle_doors(route);
            let cab = out.join(format!("{code}-cab.png"));
            renderer.draw(&runs, key, &d, (key, index), Some(&cab), None);
            let attached = renderer.scene.as_ref().unwrap().land.n;
            d.toggle_doors(route);
            let closing = out.join(format!("{code}-closing.png"));
            renderer.draw(&runs, key, &d, (key, index), Some(&closing), None);
            d.advance(route, 0.4);
            d.select_camera(route, 6);
            let near = d.camera(route).0.with_y(90.);
            for (label, eye) in [("near", near), ("far", target)] {
                d.look(-d.yaw, -d.pitch - 1.2);
                let delta = eye - d.camera(route).0;
                d.fly(
                    route,
                    delta * Vec3::new(1., 1., -1.),
                    delta.length() / d.flight_speed().unwrap(),
                );
                if label == "far" {
                    d.select_camera(route, 7);
                    d.advance(route, 5.);
                }
                let at = d.capture_distance(route);
                let cam = camera(&d, route, 16. / 9., at);
                let path = out.join(format!("{code}-{label}.png"));
                let start = std::time::Instant::now();
                renderer.draw(&runs, key, &d, (key, index), Some(&path), None);
                let scene = renderer.scene.as_ref().unwrap();
                println!(
                    "{code}-{label}: eye {:?}, rail {:?}, light {}, triangles {}, {:?}",
                    cam.eye,
                    at,
                    cam.mode[1],
                    scene.land.n / 3,
                    start.elapsed()
                );
                assert_eq!(cam.mode[1], 0.);
                assert_eq!(d.nearby(route).unwrap().code, station);
                assert!((scene.doors.at(stop.d) - 0.5).abs() < 1e-4);
                if label == "far" || code == "K5" {
                    assert!(scene.focus.unwrap().distance(eye.with_y(0.)) < 0.01);
                }
                if code == "K5" {
                    assert!(scene.land.n > attached);
                }
                // Catch the solid sky/ground frame, not just a successful upload.
                let mut png =
                    png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()))
                        .read_info()
                        .unwrap();
                let mut bytes = vec![0; png.output_buffer_size().unwrap()];
                png.next_frame(&mut bytes).unwrap();
                let mut luma = [0usize; 256];
                for pixel in bytes.chunks_exact(4) {
                    luma[pixel[1] as usize] += 1;
                }
                assert!(luma.iter().filter(|&&n| n > 100).count() > 40);
                d.paused = true;
            }
            // A new heading or altitude does not rebuild the same XZ tile.
            let old = renderer.scene.as_ref().unwrap().land.v.clone();
            d.look(1., 0.4);
            d.fly(route, Vec3::Y, 0.5);
            let path = out.join(format!("{code}-turn.png"));
            let start = Instant::now();
            renderer.draw(&runs, key, &d, (key, index), Some(&path), None);
            let scene = renderer.scene.as_ref().unwrap();
            println!("{code} cached draw with PNG: {:?}", start.elapsed());
            assert_eq!(scene.land.v, old);
            assert!(scene.stream.is_none());
            // Move one prefetch interval, release the keys and let the
            // event loop sleep until the worker signals completion.
            let frozen = (d.clock, d.position);
            d.fly(route, Vec3::X, 110. / d.flight_speed().unwrap());
            let eye = d.camera(route).0.with_y(0.);
            let at = d.capture_distance(route).unwrap();
            let scene = renderer.scene.as_mut().unwrap();
            let (tx, rx) = mpsc::channel();
            let started = Instant::now();
            scene.update(
                &renderer.device,
                &runs,
                at,
                Some(eye),
                Some(move || tx.send(()).unwrap()),
            );
            assert_eq!(scene.land.v, old);
            rx.recv_timeout(Duration::from_secs(30)).unwrap();
            println!("{code} async landscape CPU: {:?}", started.elapsed());
            scene.update(
                &renderer.device,
                &runs,
                at,
                Some(eye),
                Some(|| panic!("redundant stream")),
            );
            assert_eq!(scene.focus, Some(eye));
            assert_ne!(scene.land.v, old);
            assert!(scene.stream.is_none());
            let path = out.join(format!("{code}-paused.png"));
            renderer.draw(&runs, key, &d, (key, index), Some(&path), None);
            assert_eq!((d.clock, d.position), frozen);
            assert!((renderer.scene.as_ref().unwrap().doors.opening() - 0.5).abs() < 1e-4);
            d.paused = false;
            d.advance(route, 0.4);
            d.select_camera(route, 0);
            let path = out.join(format!("{code}-return.png"));
            renderer.draw(&runs, key, &d, (key, index), Some(&path), None);
            let scene = renderer.scene.as_ref().unwrap();
            assert_eq!(scene.land.n, attached);
            assert_eq!(scene.doors.opening(), 0.);
            assert!(scene.focus.is_none());
        }
    }

    #[test]
    fn tunnel_light_follows_detached_eye_not_train() {
        let runs = Route::catalog();
        for route in runs.iter().filter(|r| r.code == "K5") {
            let stop = route.stops.iter().find(|s| s.code == "529").unwrap();
            let mut drive = Drive::new(stop);
            let tunnel = |d: &Drive| camera(d, route, 1., d.capture_distance(route)).mode[1];
            let cab = tunnel(&drive);
            assert!(cab > 0.4);
            drive.select_camera(route, 7);
            let at = drive.capture_distance(route);
            assert!(tunnel(&drive) > 0.4);
            let mut last = tunnel(&drive);
            for _ in 0..32 {
                drive.fly(route, Vec3::Y, 0.01);
                assert_eq!(drive.capture_distance(route), at);
                let weight = tunnel(&drive);
                assert!(weight <= last && last - weight < 0.12);
                last = weight;
            }
            assert_eq!(last, 0.);
            drive.fly(route, Vec3::NEG_Y, 0.32);
            assert!(tunnel(&drive) > 0.4);
            drive.select_camera(route, 0);
            assert_eq!(tunnel(&drive), cab);
        }
    }

    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_river_motion() {
        let runs = Arc::new(Route::catalog());
        let key = runs.iter().position(|r| r.code == "K1").unwrap();
        let route = &runs[key];
        let index = route.default_stop;
        let mut drive = Drive::new(&route.stops[index]);
        drive.start_time(1320);
        drive.hud = false;
        let mut renderer = Renderer::new(None, 640, 360);
        let start = Vec3::new(-1730., 17., 5120.);
        let mut draw = |x, direction| {
            let eye = start + Vec3::X * x;
            drive.capture_from(eye, eye + direction).unwrap();
            // PNG captures force a fresh mirror. Exercise the live cache instead.
            renderer.draw(&runs, key, &drive, (key, index), None, None);
            let scene = renderer.scene.as_ref().unwrap();
            scene.river_view.as_ref().map(|v| v.eye)
        };
        let down = Vec3::new(0., -1., -1.);
        assert_eq!(draw(0., down), Some(start));
        // At 198 km/h the second 60 Hz step exceeds the parallax budget.
        let step = 55. / 60.;
        assert_eq!(draw(step, down), Some(start));
        assert_eq!(draw(2. * step, down), Some(start + Vec3::X * (2. * step)));
        assert_eq!(draw(2. * step, -down), None);
        assert_eq!(draw(step, down), Some(start + Vec3::X * step));

        // A fixed camera over the Han from 20:00 to 02:00. The mirror must
        // follow the window schedule without redrawing every frame, keep
        // its capture across midnight and while paused, and ignore the
        // clock by day.
        let mut fixed = |drive: &mut Drive, clock: f64| {
            drive.clock = clock;
            drive.capture_from(start, start + down).unwrap();
            renderer.draw(&runs, key, drive, (key, index), None, None);
            let scene = renderer.scene.as_ref().unwrap();
            scene.river_view.as_ref().map(|v| (v.night, v.clock))
        };
        assert_eq!(fixed(&mut drive, 72000.), Some((1., 72000.)));
        assert_eq!(fixed(&mut drive, 72030.), Some((1., 72000.)));
        assert_eq!(fixed(&mut drive, 72061.), Some((1., 72061.)));
        let mut clock = 72061.;
        let mut refreshes = 0;
        while clock < 86400. + 7200. {
            clock += 20.;
            let seen = fixed(&mut drive, clock % 86400.).unwrap();
            assert_eq!(seen.0, 1.);
            refreshes += usize::from(seen.1 == (clock % 86400.) as f32);
        }
        // At 1200x real time (20 s a frame) one frame in three redraws.
        assert!((350..=360).contains(&refreshes), "{refreshes}");
        assert_eq!(fixed(&mut drive, 86390.).map(|v| v.1), Some(86390.));
        assert_eq!(fixed(&mut drive, 20.).map(|v| v.1), Some(86390.));
        assert_eq!(fixed(&mut drive, 7200.).map(|v| v.1), Some(7200.));
        drive.paused = true;
        let held = drive.clock;
        drive.clock_step(600.);
        assert_eq!(drive.clock, held);
        for _ in 0..3 {
            assert_eq!(fixed(&mut drive, held), Some((1., 7200.)));
        }
        drive.paused = false;
        assert_eq!(fixed(&mut drive, 43200.), Some((0., 43200.)));
        assert_eq!(fixed(&mut drive, 46800.), Some((0., 43200.)));
    }

    #[test]
    fn river_reprojection_tracks_the_original_eye_and_rejects_stale_views() {
        let mut cam = Camera::zeroed();
        cam.clip = Mat4::perspective_infinite_reverse_rh(1., 1.6, 0.035);
        let old = RiverView {
            clip: cam.clip,
            eye: Vec3::new(260., 16., 5830.),
            night: 0.,
            clock: 43200.,
        };
        let eye = old.eye + Vec3::X;
        cam.eye = eye.extend(1.).to_array();
        let point = Vec3::new(290., scenery::HAN_LEVEL, 5780.);
        let projected = old.reproject(&cam).unwrap() * (point - eye).extend(1.);
        assert!(projected.abs_diff_eq(old.clip * (point - old.eye).extend(1.), 0.0001));
        cam.mode[0] = 1.;
        assert!(old.reproject(&cam).is_none());
        cam.mode[0] = 0.;
        cam.eye[0] += 2.;
        assert!(old.reproject(&cam).is_none());
        cam.eye = eye.extend(1.).to_array();
        cam.clip *= Mat4::from_rotation_y(0.1);
        assert!(old.reproject(&cam).is_none());

        let low = RiverView {
            eye: old.eye.with_y(12.),
            ..old
        };
        cam.clip = low.clip;
        cam.eye = (low.eye + Vec3::X * 0.7).extend(1.).to_array();
        assert!(low.reproject(&cam).is_some());
        cam.eye = (low.eye + Vec3::X * 0.8).extend(1.).to_array();
        assert!(low.reproject(&cam).is_none());

        let aerial = RiverView {
            eye: old.eye.with_y(60.),
            ..old
        };
        cam.clip = aerial.clip;
        cam.eye = (aerial.eye + Vec3::X * 5.).extend(1.).to_array();
        assert!(aerial.reproject(&cam).is_some());
        cam.eye[1] += 2.;
        assert!(aerial.reproject(&cam).is_none());
        cam.eye = (aerial.eye + Vec3::X * 6.).extend(1.).to_array();
        assert!(aerial.reproject(&cam).is_none());
    }

    #[test]
    fn night_river_mirror_follows_the_clock_across_midnight() {
        let mut cam = Camera::zeroed();
        cam.clip = Mat4::perspective_infinite_reverse_rh(1., 1.6, 0.035);
        cam.mode[0] = 1.;
        let view = |clock| RiverView {
            clip: cam.clip,
            eye: Vec3::new(260., 16., 5830.),
            night: 1.,
            clock,
        };
        cam.eye = view(0.).eye.extend(1.).to_array();
        let reuse = |at: f32, now: f32| {
            let mut cam = cam;
            cam.water[2] = now;
            view(at).reproject(&cam).is_some()
        };
        assert!(reuse(72000., 72000.));
        assert!(reuse(72000., 72059.));
        assert!(!reuse(72000., 72060.));
        assert!(!reuse(72000., 7200.));
        assert!(reuse(86380., 20.));
        assert!(reuse(30., 86390.));
        assert!(!reuse(86380., 60.));
        // Daylight mirrors carry no interiors: only darkness invalidates.
        let mut day = cam;
        day.mode[0] = 0.;
        day.water[2] = 50000.;
        assert!(
            RiverView {
                night: 0.,
                ..view(43200.)
            }
            .reproject(&day)
            .is_some()
        );
    }

    #[test]
    fn campus_exposure_follows_the_camera_in_both_directions() {
        for route in Route::catalog().iter().filter(|r| r.code == "K2") {
            let stop = route.stops.iter().find(|s| s.code == "209").unwrap();
            let mut d = Drive::new(stop);
            d.view(View::Front);
            let mut last = 0.;
            for north in 80..=160 {
                d.position = (stop.d
                    - north as f32 * route.dir as f32
                    - route.cars as f32 * route.car_length * 0.5)
                    as f64;
                let cam = camera(&d, route, 16. / 9., None);
                assert!(cam.mode[1] >= last && cam.mode[1] - last < 0.055);
                assert!(cam.right[3].is_finite() && cam.headlight.is_finite());
                last = cam.mode[1];
            }
            assert_eq!(last, 1.);
        }
    }

    #[test]
    fn fixed_camera_keeps_platform_lighting_with_a_remote_train() {
        for r in Route::catalog().iter().filter(|r| r.code == "K2") {
            let stop = r.stops.iter().find(|s| s.code == "209").unwrap();
            let mut drive = Drive::new(stop);
            drive.view(View::Platform);
            let (eye, direction, _) = drive.camera(r);
            drive.capture_from(eye, eye + direction).unwrap();
            drive.position = 0.;
            let anchor = drive.capture_distance(r);
            assert!((anchor.unwrap() - stop.d).abs() < stop.length * 0.5);
            let cam = camera(&drive, r, 16. / 9., anchor);
            assert_eq!(cam.platform[3], r.dir as f32);
            assert!(Vec3::from_slice(&cam.lamp).distance(eye) > 1000.);
        }
    }

    #[test]
    #[ignore = "set METAL_HUD_CAPTURE_DIR to capture HUD layouts on Metal"]
    fn metal_hud_captures() {
        let Some(out) = std::env::var_os("METAL_HUD_CAPTURE_DIR") else {
            return;
        };
        let out = Path::new(&out);
        std::fs::create_dir_all(out).unwrap();
        let runs = Arc::new(Route::catalog());
        let route = &runs[0];
        let index = route.default_stop;
        let mut drive = Drive::new(&route.stops[index]);
        drive.start_time(720);
        drive.advance(route, 0.8);
        drive.power(5);
        drive.advance(route, 22.);
        let mut renderer = Renderer::new(None, 800, 450);
        for (width, height, scale) in [
            (800, 450, 1.0),
            (1440, 810, 1.0),
            (2880, 1620, 2.0),
            (2560, 1080, 1.0),
        ] {
            // Exercise a display scale change without a physical resize.
            renderer.resize(width, height, renderer.scale_factor);
            renderer.resize(width, height, scale);
            for mode in ["menu", "help", "driving"] {
                drive.menu = mode == "menu";
                drive.help = mode == "help";
                let file = out.join(format!("{width}x{height}@{scale}x-{mode}.png"));
                renderer.draw(&runs, 0, &drive, (0, index), Some(&file), None);
                assert_eq!(renderer.hud.pixels.len(), (width * height * 4) as usize);
                let reader = std::io::BufReader::new(std::fs::File::open(file).unwrap());
                let png = png::Decoder::new(reader).read_info().unwrap();
                assert_eq!(png.info().size(), (width, height));
            }
        }
    }

    #[test]
    fn single_sample_film_reads_plain_depth() {
        let one = film_source(1);
        assert!(!one.contains("multisampled"));
        assert!(one.contains("texture_depth_2d"));
        assert!(one.contains("sample<1;"));
        assert_eq!(film_source(4), FILM);
    }

    fn mean_rgb(file: &Path) -> [f64; 3] {
        let reader = std::io::BufReader::new(std::fs::File::open(file).unwrap());
        let mut png = png::Decoder::new(reader).read_info().unwrap();
        let mut buf = vec![0; png.output_buffer_size().unwrap()];
        let info = png.next_frame(&mut buf).unwrap();
        let px = &buf[..info.buffer_size()];
        let n = (px.len() / 4) as f64;
        let mut sum = [0f64; 3];
        for p in px.chunks_exact(4) {
            for c in 0..3 {
                sum[c] += p[c] as f64;
            }
        }
        sum.map(|v| v / n / 255.)
    }

    /// Every runtime option renders on the real GPU and the frame stays
    /// close to the full-quality image; lifecycle calls never panic.
    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_quality_settings() {
        let out = std::env::temp_dir().join(format!("seoul-metal-quality-{}", std::process::id()));
        std::fs::create_dir_all(&out).unwrap();
        let (runs, key, index) = k2_212();
        let route = &runs[key];
        let mut drive = Drive::new(&route.stops[index]);
        drive.start_time(720);
        drive.view(View::Platform);
        drive.advance(route, 0.8);
        let mut r = Renderer::with_source(SurfaceSource::Offscreen, 640, 360, 1.0, None).unwrap();
        println!(
            "adapter {} recommended {:?}",
            r.adapter_name(),
            r.recommended_settings(2796 * 1290)
        );
        assert_eq!(
            r.settings(),
            GraphicsSettings::default(),
            "macOS keeps the desktop look"
        );
        let reference = out.join("reference.png");
        assert_eq!(
            r.draw(&runs, key, &drive, (key, index), Some(&reference), None),
            FrameOutcome::Saved
        );
        let base = mean_rgb(&reference);
        assert!(
            base.iter().sum::<f64>() > 0.05,
            "reference frame is black: {base:?}"
        );
        for option in Renderer::render_options() {
            for &value in option.values {
                let applied = r.set_option(option.id, value).unwrap();
                assert_eq!(applied, value, "{}", option.id);
                let file = out.join(format!("{}-{value}.png", option.id));
                assert_eq!(
                    r.draw(&runs, key, &drive, (key, index), Some(&file), None),
                    FrameOutcome::Saved
                );
                let rgb = mean_rgb(&file);
                let drift = (0..3).map(|c| (rgb[c] - base[c]).abs()).fold(0., f64::max);
                println!("{} = {value}: mean {rgb:.4?} drift {drift:.4}", option.id);
                if (option.id, value) == ("shadow", 0) {
                    // No sun shadows: the roofed platform is lit like open
                    // ground, never darkened by an uncleared map.
                    assert!(rgb.iter().zip(base).all(|(a, b)| *a >= b), "{rgb:?}");
                    assert!(drift < 0.2, "{drift}");
                } else {
                    assert!(
                        drift < 0.08,
                        "{} = {value} changed the frame too much: {drift}",
                        option.id
                    );
                }
            }
            // Restore the full-quality value before the next option.
            let full = GraphicsSettings::default().get(option.id).unwrap();
            r.set_option(option.id, full);
        }
        assert_eq!(r.set_option("bloom", 1), None);
        // Mirrors only run where the eye sees a polished floor or the Han:
        // some view must change when they are turned off.
        let mut mirrored = Vec::new();
        let campus = runs[key]
            .stops
            .iter()
            .position(|s| s.code == "209")
            .unwrap();
        let mut glossy = Drive::new(&runs[key].stops[campus]);
        glossy.start_time(720);
        for view in [View::Cab, View::Chase, View::Platform, View::Saloon] {
            glossy.view(view);
            let drive = &glossy;
            let index = campus;
            let mut means = [[0.; 3]; 2];
            for on in [0, 1] {
                r.set_option("reflections", on);
                let file = out.join(format!("{view:?}-reflections-{on}.png"));
                r.draw(&runs, key, drive, (key, index), Some(&file), None);
                means[on as usize] = mean_rgb(&file);
            }
            let drift = (0..3)
                .map(|c| (means[0][c] - means[1][c]).abs())
                .fold(0., f64::max);
            println!("{view:?} reflections drift {drift:.4}");
            if drift > 0. {
                mirrored.push(view);
            }
        }
        assert!(!mirrored.is_empty(), "no view used a mirror pass");
        let low = GraphicsSettings::for_tier(settings::DeviceTier::MobileLow);
        assert_eq!(r.set_settings(low), low);
        assert_eq!(
            r.draw(&runs, key, &drive, (key, index), None, None),
            FrameOutcome::Rendered
        );
        let (opening, _) = r.door_motion(&drive).unwrap();
        assert!((0. ..=1.).contains(&opening));
        r.suspend();
        assert_eq!(
            r.draw(&runs, key, &drive, (key, index), None, None),
            FrameOutcome::Skipped(SkipReason::Suspended)
        );
        r.resume(None).unwrap();
        r.trim_memory(MemoryPressure::Critical);
        assert!(r.door_motion(&drive).is_none());
        r.resize(800, 600, 2.0);
        assert_eq!(
            r.draw(&runs, key, &drive, (key, index), None, None),
            FrameOutcome::Rendered
        );
        let stats = r.frame_stats();
        assert!(
            stats.frames >= 2 && stats.skipped == 1 && stats.cpu_ms > 0.,
            "{stats:?}"
        );
        assert!(r.needs_redraw());
        assert!(!r.needs_redraw());
    }

    // This exercises the real Apple GPU, not a mock adapter or the browser.
    #[test]
    #[ignore = "renders every station on Metal; run explicitly for visual review"]
    fn metal_station_audit() {
        let out = Path::new("target/check/stations");
        std::fs::create_dir_all(out).unwrap();
        let runs = Arc::new(Route::catalog());
        let mut renderer = Renderer::new(None, 512, 288);
        let mut manifest = Vec::new();
        for (key, route) in runs.iter().enumerate() {
            let mut rows = Vec::new();
            for (index, stop) in route.stops.iter().enumerate() {
                let mut d = Drive::new(stop);
                d.start_time(720);
                d.hud = false;
                if stop.serve {
                    d.view(View::Platform);
                } else {
                    // Put the leading cab at the approach to a skipped stop.
                    d.view(View::Front);
                    d.position -=
                        (route.cars as f32 * route.car_length * 0.5 + stop.length * 0.5) as f64;
                }
                let (eye, forward, _) = d.camera(route);
                assert!(eye.is_finite() && forward.is_normalized());
                let file = format!("{}-{}-{index:03}.png", route.code, route.dir);
                renderer.draw(&runs, key, &d, (key, index), Some(&out.join(&file)), None);
                let frame = route.sample(stop.d);
                rows.push(serde_json::json!({
                    "route": route.code, "dir":route.dir, "index":index,
                    "code":stop.code, "name":stop.name, "serve":stop.serve,
                    "view":d.view.title(), "file":file, "tunnel":frame.tunnel,
                    "gap":frame.gap, "eye":eye.to_array()
                }));
            }
            let path = out.join(format!("{}-{}.json", route.code, route.dir));
            std::fs::write(path, serde_json::to_vec(&rows).unwrap()).unwrap();
            manifest.extend(rows);
        }
        std::fs::write(
            out.join("index.json"),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        println!("Captured {} station calls", manifest.len());
    }

    #[test]
    #[ignore = "requires macOS, Metal and the public scenery data"]
    fn metal_routes() {
        let out = Path::new("target/check/routes");
        std::fs::create_dir_all(out).unwrap();
        let runs = Arc::new(Route::catalog());
        let mut renderer = Renderer::new(None, 800, 450);
        for (key, r) in runs.iter().enumerate() {
            let index = r.default_stop;
            assert!(r.stops[index].serve && index + 1 < r.stops.len());
            let mut d = Drive::new(&r.stops[index]);
            d.start_time(if r.dir == -1 { 1320 } else { 720 });
            d.advance(r, 0.8);
            d.power(5);
            d.advance(r, 22.);
            assert!(d.speed > 1. && d.position > r.stops[index].d as f64);
            let file = out.join(format!(
                "{}-{}.png",
                r.code,
                if d.darkness() > 0.5 { "night" } else { "day" }
            ));
            renderer.draw(&runs, key, &d, (key, index), Some(&file), None);
            let scene = renderer.scene.as_ref().unwrap();
            assert!(scene.land.n > 3000 && scene.nose.n > 1500 && scene.cab.n > 1500);
            assert!(file.metadata().unwrap().len() > 10000);
        }
    }

    fn k2_212() -> (Arc<Vec<Route>>, usize, usize) {
        let runs = Arc::new(Route::catalog());
        let key = runs
            .iter()
            .position(|r| r.code == "K2" && r.dir == 1)
            .unwrap();
        let index = runs[key]
            .stops
            .iter()
            .position(|s| s.code == "212")
            .unwrap();
        (runs, key, index)
    }

    /// Wheels on the paved deck: every drawn car stands on a carriageway
    /// quad of the same landscape, within 2 cm of its plane.
    fn on_asphalt(p: Vec3, decks: &[[Vec3; 4]]) -> bool {
        decks.iter().any(|q| {
            let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero();
            if n.y.abs() < 0.9 || (p - q[0]).dot(n).abs() > 0.02 {
                return false;
            }
            (0..4).all(|i| {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                let e = (b - a).with_y(0.);
                let d = (p - a).with_y(0.);
                e.cross(d).y * n.y.signum() >= -0.01
            })
        })
    }

    #[test]
    fn road_cars_stand_on_streamed_decks_and_survive_restreaming() {
        use scenery::road_traffic::cars;
        let (runs, key, index) = k2_212();
        let route = &runs[key];
        let at = route.stops[index].d;
        let a = landscape(route, at, None);
        let b = landscape(route, at + 300., None);
        assert!(a.mesh.lanes.len() > 50, "{}", a.mesh.lanes.len());
        let decks: Vec<[Vec3; 4]> = a
            .mesh
            .vertices
            .chunks_exact(4)
            .filter(|q| q[0].color == 0x0c555658)
            .map(|q| std::array::from_fn(|i| Vec3::from_array(q[i].position)))
            .collect();
        let eye = route.sample(at + 150.).p;
        let mut total = 0;
        for time in [0., 7.25, 3600.5] {
            let first = cars(&a.mesh.lanes, eye, time);
            let second = cars(&b.mesh.lanes, eye, time);
            total += first.len();
            for car in &first {
                let p = car.pose.w_axis.truncate();
                assert!(on_asphalt(p, &decks), "{:?} {p}", car.id);
                // Upright body: no roll and only a road grade of pitch.
                assert!(car.pose.y_axis.y > 0.95 && car.pose.x_axis.y.abs() < 1e-5);
            }
            // A car seen by both streamed windows keeps its exact pose.
            let mut shared = 0;
            for car in &second {
                if let Some(old) = first.iter().find(|c| c.id == car.id) {
                    assert_eq!(old.pose, car.pose);
                    assert_eq!(old.variant, car.variant);
                    shared += 1;
                }
            }
            assert!(shared > 0);
        }
        assert!(total > 30, "{total}");
    }

    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_road_traffic() {
        use scenery::road_traffic::cars;
        let out = Path::new("target/check/traffic");
        std::fs::create_dir_all(out).unwrap();
        let (runs, key, index) = k2_212();
        let route = &runs[key];
        let stop = &route.stops[index];
        let mut renderer = Renderer::new(None, 960, 540);
        let mut d = Drive::new(stop);
        d.start_time(720);
        d.hud = false;
        // Aim a fixed camera at the street car nearest the station.
        renderer.draw(&runs, key, &d, (key, index), None, None);
        let lanes = renderer.scene.as_ref().unwrap().lanes.clone();
        let rail = route.sample(stop.d).p;
        let target = cars(&lanes, rail, d.elapsed)
            .into_iter()
            .min_by(|a, b| {
                let p = |c: &scenery::road_traffic::Car| c.pose.w_axis.truncate().distance(rail);
                p(a).total_cmp(&p(b))
            })
            .unwrap()
            .pose
            .w_axis
            .truncate();
        let eye = target + Vec3::new(18., 22., 18.);
        d.capture_from(eye, target).unwrap();
        let shot = |renderer: &mut Renderer, d: &Drive, name: &str| {
            let path = out.join(name);
            renderer.draw(&runs, key, d, (key, index), Some(&path), None);
            let mut png =
                png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).unwrap()))
                    .read_info()
                    .unwrap();
            let mut bytes = vec![0; png.output_buffer_size().unwrap()];
            png.next_frame(&mut bytes).unwrap();
            let scene = renderer.scene.as_ref().unwrap();
            let poses = cars(&scene.lanes, eye, d.elapsed);
            (bytes, poses, renderer.traffic.count())
        };
        let changed = |a: &[u8], b: &[u8]| {
            a.chunks_exact(4)
                .zip(b.chunks_exact(4))
                .filter(|(p, q)| p.iter().zip(q.iter()).any(|(x, y)| x.abs_diff(*y) > 24))
                .count()
        };
        let (t0, cars0, drawn) = shot(&mut renderer, &d, "t0.png");
        assert!(drawn > 10, "{drawn} cars drawn");
        d.advance(route, 1.5);
        let (t1, cars1, _) = shot(&mut renderer, &d, "t1.5.png");
        d.advance(route, 1.5);
        let (t2, cars2, _) = shot(&mut renderer, &d, "t3.png");
        // Two later instants: cars moved on screen and in the world.
        let (m1, m2) = (changed(&t0, &t1), changed(&t1, &t2));
        println!("traffic: {drawn} cars, {m1} and {m2} pixels changed");
        assert!(m1 > 400 && m2 > 400, "{m1} {m2}");
        for (before, after) in [(&cars0, &cars1), (&cars1, &cars2)] {
            let mut moved = 0;
            for car in after {
                if let Some(old) = before.iter().find(|c| c.id == car.id) {
                    let step = car.pose.w_axis.truncate() - old.pose.w_axis.truncate();
                    // 1.5 s at 7..30 m/s, never a jump or a reversal.
                    let ahead = step.dot(car.pose.z_axis.truncate());
                    assert!(
                        ahead > 7. && ahead < 50. && step.length() < 50.,
                        "{:?} {step}",
                        car.id
                    );
                    moved += 1;
                }
            }
            assert!(moved > 5, "{moved}");
        }
        // Pause: simulation time and every car stay frozen.
        d.paused = true;
        let frozen = d.elapsed;
        d.advance(route, 2.);
        d.clock_step(2.);
        assert_eq!(d.elapsed, frozen);
        let (paused, still, _) = shot(&mut renderer, &d, "t3-paused.png");
        assert_eq!(still, cars2);
        let diff = changed(&t2, &paused);
        println!("paused: {diff} pixels changed");
        assert_eq!(diff, 0);
        d.paused = false;
    }
}
