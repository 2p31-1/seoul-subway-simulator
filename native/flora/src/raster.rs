//! 앱 없이 모형을 그려 보는 작은 렌더러. 잎가지 그림과 먼 나무의 판 그림도 이것으로 굽는다.
//! 해, 하늘빛, 그림자만 있다. 앱의 빛과 같지 않으므로 모양을 보는 데만 쓴다.
use rayon::prelude::*;

pub type V3 = [f32; 3];
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn mul(a: V3, k: f32) -> V3 {
    a.map(|v| v * k)
}
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn len(a: V3) -> f32 {
    dot(a, a).sqrt()
}
pub fn unit(a: V3) -> V3 {
    mul(a, 1. / len(a).max(1e-12))
}
pub fn mix(a: V3, b: V3, t: f32) -> V3 {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

/// 선형 색과 덮는 정도.
#[derive(Clone)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub texels: Vec<[f32; 4]>,
}
impl Picture {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, texels: vec![[0.; 4]; width * height] }
    }
    /// v = 0이 첫 줄이다. 가로와 세로 모두 되풀이한다.
    pub fn at(&self, u: f32, v: f32) -> [f32; 4] {
        let wrap = |x: f32, n: usize| ((x - x.floor()) * n as f32) as usize % n;
        self.texels[wrap(v, self.height) * self.width + wrap(u, self.width)]
    }
    pub fn half(&self) -> Self {
        let mut out = Self::new(self.width / 2, self.height / 2);
        for y in 0..out.height {
            for x in 0..out.width {
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| self.texels[(y * 2 + j) * self.width + x * 2 + i]);
                let a: f32 = four.iter().map(|t| t[3]).sum();
                let c = [0, 1, 2].map(|k| if a > 0. { four.iter().map(|t| t[k] * t[3]).sum::<f32>() / a } else { four.iter().map(|t| t[k]).sum::<f32>() / 4. });
                out.texels[y * out.width + x] = [c[0], c[1], c[2], a / 4.];
            }
        }
        out
    }
    pub fn save(&self, path: &str) {
        let byte = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
        let data: Vec<u8> = self.texels.iter().flat_map(|t| [byte(display(t[0])), byte(display(t[1])), byte(display(t[2])), byte(t[3])]).collect();
        write(path, self.width, self.height, &data, true);
    }
    pub fn paste(&mut self, other: &Picture, at: [usize; 2]) {
        for y in 0..other.height.min(self.height - at[1]) {
            for x in 0..other.width.min(self.width - at[0]) {
                self.texels[(at[1] + y) * self.width + at[0] + x] = other.texels[y * other.width + x];
            }
        }
    }
}
pub fn display(v: f32) -> f32 {
    if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.max(0.).powf(1. / 2.4) - 0.055 }
}
pub fn linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
/// 0xRRGGBB를 선형으로.
pub fn hex(c: u32) -> V3 {
    [16, 8, 0].map(|s| linear((c >> s & 255) as f32 / 255.))
}
pub fn write(path: &str, width: usize, height: usize, data: &[u8], colour: bool) {
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut e = png::Encoder::new(file, width as u32, height as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    if colour {
        e.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    }
    e.write_header().unwrap().write_image_data(data).unwrap();
}

#[derive(Clone, Copy)]
pub struct Corner {
    pub at: V3,
    pub normal: V3,
    pub uv: [f32; 2],
    pub tone: V3,
}
#[derive(Clone, Default)]
pub struct Mesh {
    pub corners: Vec<Corner>,
    pub faces: Vec<[u32; 3]>,
    /// `Scene::pictures`의 자리.
    pub picture: Option<usize>,
    /// 뒤에서 비치는 빛의 몫.
    pub thin: f32,
}
#[derive(Default)]
pub struct Scene {
    pub meshes: Vec<Mesh>,
    pub pictures: Vec<Picture>,
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: V3,
    pub right: V3,
    pub up: V3,
    /// 바라보는 쪽.
    pub ahead: V3,
    /// 나란히 비추면 화면 높이의 절반(m), 아니면 시야각 절반의 탄젠트.
    pub half: f32,
    pub parallel: bool,
}
impl Camera {
    pub fn look(eye: V3, at: V3, fov: f32) -> Self {
        let ahead = unit(sub(at, eye));
        let right = unit(cross(ahead, if ahead[1].abs() > 0.99 { [0., 0., -1.] } else { [0., 1., 0.] }));
        Self { eye, right, up: cross(right, ahead), ahead, half: (fov.to_radians() / 2.).tan(), parallel: false }
    }
    pub fn flat(eye: V3, at: V3, half: f32) -> Self {
        Self { half, parallel: true, ..Self::look(eye, at, 50.) }
    }
    /// 화면의 x, y(높이가 2)와 깊이.
    fn place(&self, p: V3) -> V3 {
        let d = sub(p, self.eye);
        let z = dot(d, self.ahead);
        let k = 1. / if self.parallel { self.half } else { self.half * z.max(1e-3) };
        [dot(d, self.right) * k, dot(d, self.up) * k, z]
    }
}

#[derive(Clone, Copy)]
struct Hit {
    mesh: u32,
    face: u32,
    bary: [f32; 2],
    z: f32,
}
const MISS: Hit = Hit { mesh: u32::MAX, face: 0, bary: [0.; 2], z: f32::MAX };

fn trace(scene: &Scene, cam: &Camera, width: usize, height: usize) -> Vec<Hit> {
    let (w, h) = (width as f32, height as f32);
    let placed: Vec<Vec<V3>> = scene
        .meshes
        .par_iter()
        .map(|m| m.corners.par_iter().map(|c| cam.place(c.at)).map(|p| [p[0] * h / 2. + w / 2., h / 2. - p[1] * h / 2., p[2]]).collect())
        .collect();
    let rows = 32;
    // 띠마다 걸치는 삼각형만 모아 둔다.
    let bands = height.div_ceil(rows);
    let lists: Vec<Vec<Vec<[u32; 2]>>> = scene
        .meshes
        .iter()
        .enumerate()
        .flat_map(|(mi, m)| m.faces.chunks(1 << 16).enumerate().map(move |(part, faces)| (mi, part << 16, faces)))
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(|(mi, first, faces)| {
            let mut out = vec![vec![]; bands];
            for (i, f) in faces.iter().enumerate() {
                let [a, b, c] = f.map(|i| placed[mi][i as usize]);
                let (low, high) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
                let (left, right) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
                if high < 0. || low >= h || right < 0. || left >= w || !cam.parallel && a[2].min(b[2]).min(c[2]) < 0.02 {
                    continue;
                }
                // 화소의 가운데를 하나도 지나지 않는 것은 뺀다.
                if (low - 0.5).ceil() > (high - 0.5).floor() || (left - 0.5).ceil() > (right - 0.5).floor() {
                    continue;
                }
                for band in &mut out[low.max(0.) as usize / rows..=(high.min(h - 1.) as usize / rows)] {
                    band.push([mi as u32, (first + i) as u32]);
                }
            }
            out
        })
        .collect();
    let mut hits = vec![MISS; width * height];
    hits.par_chunks_mut(width * rows).enumerate().for_each(|(band, out)| {
        let (top, count) = (band * rows, out.len() / width);
        for &[mi, fi] in lists.iter().flat_map(|l| &l[band]) {
            let m = &scene.meshes[mi as usize];
            let picture = m.picture.map(|i| &scene.pictures[i]);
            let f = m.faces[fi as usize];
            let [a, b, c] = f.map(|i| placed[mi as usize][i as usize]);
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if area.abs() < 1e-9 {
                continue;
            }
            let span = |k: usize, least: usize, most: usize| {
                let (low, high) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k]));
                (low - 0.5).ceil().max(least as f32) as usize..((high - 0.5).floor() + 1.).clamp(0., most as f32) as usize
            };
            for y in span(1, top, top + count) {
                let py = y as f32 + 0.5;
                for x in span(0, 0, width) {
                    let px = x as f32 + 0.5;
                    let v = ((px - a[0]) * (c[1] - a[1]) - (py - a[1]) * (c[0] - a[0])) / area;
                    let t = ((b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0])) / area;
                    if v < 0. || t < 0. || v + t > 1. {
                        continue;
                    }
                    let u = 1. - v - t;
                    let (bary, z) = if cam.parallel {
                        ([v, t], u * a[2] + v * b[2] + t * c[2])
                    } else {
                        let z = 1. / (u / a[2] + v / b[2] + t / c[2]);
                        ([v / b[2] * z, t / c[2] * z], z)
                    };
                    let slot = &mut out[(y - top) * width + x];
                    if z >= slot.z {
                        continue;
                    }
                    if let Some(p) = picture {
                        let uv = blend(m, f, bary, |c| [c.uv[0], c.uv[1], 0.]);
                        if p.at(uv[0], uv[1])[3] < 0.5 {
                            continue;
                        }
                    }
                    *slot = Hit { mesh: mi, face: fi, bary, z };
                }
            }
        }
    });
    hits
}
fn blend(m: &Mesh, f: [u32; 3], [v, t]: [f32; 2], of: impl Fn(&Corner) -> V3) -> V3 {
    let [a, b, c] = f.map(|i| of(&m.corners[i as usize]));
    [0, 1, 2].map(|k| a[k] * (1. - v - t) + b[k] * v + c[k] * t)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Show {
    /// 해와 하늘빛.
    Lit,
    /// 빛이 없는 바탕색. 그림을 구울 때 쓴다.
    Plain,
    /// 카메라 쪽에서 본 법선.
    Normal,
}
pub struct Light {
    pub toward: V3,
    pub sun: V3,
    pub sky: V3,
    pub ground: V3,
}
impl Default for Light {
    fn default() -> Self {
        Self { toward: unit([-0.45, 0.75, 0.5]), sun: [2.6, 2.45, 2.2], sky: [0.62, 0.72, 0.88], ground: [0.22, 0.20, 0.17] }
    }
}
fn bounds(scene: &Scene) -> (V3, f32) {
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    for c in scene.meshes.iter().flat_map(|m| &m.corners) {
        for k in 0..3 {
            low[k] = low[k].min(c.at[k]);
            high[k] = high[k].max(c.at[k]);
        }
    }
    let mid = mul(add(low, high), 0.5);
    (mid, len(sub(high, mid)))
}

/// `fine`배로 그려 줄인다. 배경은 비워 둔다.
pub fn draw(scene: &Scene, cam: &Camera, width: usize, height: usize, fine: usize, show: Show, light: &Light) -> Picture {
    assert!(fine.is_power_of_two());
    let (w, h) = (width * fine, height * fine);
    let hits = trace(scene, cam, w, h);
    const SIDE: usize = 2048;
    let (mid, far) = bounds(scene);
    let sun = Camera::flat(add(mid, mul(light.toward, far * 2.)), mid, far);
    let shade = if show == Show::Lit { trace(scene, &sun, SIDE, SIDE) } else { vec![] };
    let grain = 2. * far / SIDE as f32;
    let mut out = Picture::new(w, h);
    out.texels.par_iter_mut().zip(&hits).for_each(|(texel, hit)| {
        if hit.mesh == u32::MAX {
            return;
        }
        let m = &scene.meshes[hit.mesh as usize];
        let f = m.faces[hit.face as usize];
        let take = |of: fn(&Corner) -> V3| blend(m, f, hit.bary, of);
        let mut tone = take(|c| c.tone);
        if let Some(i) = m.picture {
            let uv = take(|c| [c.uv[0], c.uv[1], 0.]);
            let t = scene.pictures[i].at(uv[0], uv[1]);
            tone = [0, 1, 2].map(|k| tone[k] * t[k]);
        }
        let at = take(|c| c.at);
        let mut n = unit(take(|c| c.normal));
        let toward = if cam.parallel { mul(cam.ahead, -1.) } else { unit(sub(cam.eye, at)) };
        let [a, b, c] = f.map(|i| m.corners[i as usize].at);
        let flat = cross(sub(b, a), sub(c, a));
        if dot(flat, toward) * dot(flat, n) < 0. && m.picture.is_none() {
            n = mul(n, -1.);
        }
        let c = match show {
            Show::Plain => tone,
            Show::Normal => [dot(n, cam.right), dot(n, cam.up), -dot(n, cam.ahead)].map(|v| linear(v * 0.5 + 0.5)),
            Show::Lit => {
                let p = sun.place(add(at, mul(n, grain * 1.5)));
                let mut lit = 0.;
                for (i, j) in [(-0.7, -0.4), (0.5, -0.8), (0.8, 0.5), (-0.4, 0.7)] {
                    let x = (p[0] * 0.5 + 0.5) * SIDE as f32 + i;
                    let y = (0.5 - p[1] * 0.5) * SIDE as f32 + j;
                    if x < 0. || y < 0. || x >= SIDE as f32 || y >= SIDE as f32 || shade[y as usize * SIDE + x as usize].z > p[2] - grain * 2.5 {
                        lit += 0.25;
                    }
                }
                let face = dot(n, light.toward);
                let direct = face.max(0.) + m.thin * (-face).max(0.);
                let up = n[1] * 0.5 + 0.5;
                [0, 1, 2].map(|k| tone[k] * (light.sun[k] * direct * lit + light.sky[k] * up + light.ground[k] * (1. - up)) * 0.8)
            }
        };
        *texel = [c[0], c[1], c[2], 1.];
    });
    let mut k = fine;
    while k > 1 {
        out = out.half();
        k /= 2;
    }
    out
}
/// 밝은 하늘 위에 얹는다.
pub fn over(p: &Picture, back: V3) -> Picture {
    let mut out = p.clone();
    for t in &mut out.texels {
        *t = [0, 1, 2, 3].map(|k| if k == 3 { 1. } else { t[k] * t[3] + back[k] * (1. - t[3]) });
    }
    out
}
