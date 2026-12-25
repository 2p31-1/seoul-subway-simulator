//! A quick look at the bodies of a train, without the app or a GPU.
//! Flat daylight and no reflections, so judge shapes and colours, not gloss.
//!
//! ```sh
//! cargo run --release --example coach-view -- <folder> K4 K1:5111 K3/front,side,roof
//! ```
//!
//! The views `saloon`, `seats`, `bay`, `back` and `ceiling` are from inside.
//! `NEAR=1` draws the car you stand beside, `FAR=1` the one at the end of the line.
//! Writes `<code>-<car>-<view>.png`. The cars are lead, coach and rear, seen
//! as in the depot: every cab points away from its own body.
use rayon::prelude::*;
use seoul_port::texture::Image;
use seoul_port::train::fleet::get_train_spec;
use seoul_port::train::index::{Role, build_coach};
use seoul_port::train::printing::{RunLabels, StopLabel, printing};
use std::io::Write;

const SIZE: [usize; 2] = [1100, 760];
/// Samples a side of each pixel.
const FINE: usize = 2;
type V = [f32; 3];

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V) -> V {
    let n = dot(a, a).sqrt().max(1e-9);
    a.map(|x| x / n)
}
/// Eye, target and the vertical field of view in degrees, for a car whose cab is at `-l`.
fn view(name: &str, l: f32, floor: f32) -> Option<(V, V, f32)> {
    let mid = floor + 0.85;
    Some(match name {
        "front" => ([0., 1.9, -l - 9.], [0., mid, -l], 26.),
        "left" => ([-5.2, 2.2, -l - 6.], [-0.6, mid, -l + 1.4], 34.),
        "right" => ([5.2, 2.2, -l - 6.], [0.6, mid, -l + 1.4], 34.),
        "cab" => ([-6.5, 1.9, -l + 1.3], [0., mid, -l + 1.3], 38.),
        "cabr" => ([6.5, 1.9, -l + 1.3], [0., mid, -l + 1.3], 38.),
        "chin" => ([-1.6, 1.1, -l - 3.4], [0., floor - 0.2, -l], 34.),
        "side" => ([-24., 2., 0.], [0., mid, 0.], 29.),
        "roof" => ([-7., 8.5, -l - 4.], [0., mid + 1.2, -l + 6.], 42.),
        "under" => ([-6., 0.9, -l + 4.2], [0., 0.6, -l + 4.2], 38.),
        "end" => ([-6., 1.9, l - 0.6], [0., mid, l - 0.6], 38.),
        // Square to a doorway of a four-door car, then along the sill.
        "door" => ([-9., mid, -2.45], [0., mid, -2.45], 20.),
        "sill" => ([-4., 2.6, -4.6], [-1.5, floor + 1., -2.45], 34.),
        // Inside: from one end to the other, down on the seats, and the end wall.
        "saloon" => ([0.1, floor + 1.6, -l + 3.2], [0., floor + 1.15, l], 62.),
        "seats" => ([-0.2, floor + 1.65, -1.6], [1.1, floor + 0.55, 0.9], 62.),
        "bay" => ([0., floor + 1.55, l - 6.4], [0., floor + 1.1, l], 66.),
        "back" => ([-0.15, floor + 1.55, l - 2.9], [0., floor + 1.1, 0.], 62.),
        "ceiling" => ([0.1, floor + 1.3, -2.], [0.5, floor + 2.1, 0.8], 70.),
        _ => return None,
    })
}
/// The part of a triangle beyond the near plane as a fan, each corner with its
/// shares of the three vertices.
fn clip(p: [V; 3]) -> Vec<(V, V)> {
    const NEAR: f32 = 0.05;
    let mut out = vec![];
    for i in 0..3 {
        let j = (i + 1) % 3;
        let share = |k: usize, t: f32| [0, 1, 2].map(|n| if n == k { t } else { 0. });
        if p[i][2] >= NEAR {
            out.push((p[i], share(i, 1.)));
        }
        if (p[i][2] >= NEAR) != (p[j][2] >= NEAR) {
            let t = (NEAR - p[i][2]) / (p[j][2] - p[i][2]);
            let (a, b) = (share(i, 1. - t), share(j, t));
            out.push(([0, 1, 2].map(|n| p[i][n] + (p[j][n] - p[i][n]) * t), [0, 1, 2].map(|n| a[n] + b[n])));
        }
    }
    out
}
fn png(path: &str, w: usize, h: usize, rgb: &[u8]) {
    let mut crc = [0u32; 256];
    for (n, c) in crc.iter_mut().enumerate() {
        *c = (0..8).fold(n as u32, |c, _| if c & 1 == 1 { 0xedb88320 ^ (c >> 1) } else { c >> 1 });
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], data: &[u8]| {
        let body = [kind, data].concat();
        let sum = !body.iter().fold(!0u32, |c, b| crc[((c ^ u32::from(*b)) & 255) as usize] ^ (c >> 8));
        out.extend((data.len() as u32).to_be_bytes());
        out.extend(&body);
        out.extend(sum.to_be_bytes());
    };
    let size = [(w as u32).to_be_bytes(), (h as u32).to_be_bytes()].concat();
    chunk(b"IHDR", &[&size[..], &[8, 2, 0, 0, 0]].concat());
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::fast());
    for row in rgb.chunks_exact(w * 3) {
        z.write_all(&[0]).unwrap();
        z.write_all(row).unwrap();
    }
    chunk(b"IDAT", &z.finish().unwrap());
    chunk(b"IEND", &[]);
    std::fs::write(path, out).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [near, far] = ["NEAR", "FAR"].map(|name| std::env::var_os(name).is_some());
    let (folder, jobs) = args.split_first().expect("a folder, then the trains");
    std::fs::create_dir_all(folder).unwrap();
    jobs.par_iter().for_each(|job| {
        let (train, views) = job.split_once('/').unwrap_or((job, "front,left,cab"));
        let (code, vehicle) = train.split_once(':').map_or((train, None), |(a, b)| (a, Some(b)));
        let spec = get_train_spec(code, vehicle);
        let stop = StopLabel { name: "당고개".into(), en: "Danggogae".into(), code: "409".into(), d: 0., x: 0., y: 0., id: None, transfers: None };
        let run = RunLabels { vehicle: vehicle.map(String::from), ..Default::default() };
        let prints = printing(&spec, "당고개", "일반", &[stop], &run, code);
        let l = spec.length as f32 / 2.;
        for (role, car) in [(Role::Lead, "lead"), (Role::Coach, "coach"), (Role::Rear, "rear")] {
            let wanted: Vec<_> = views.split(',').filter_map(|v| match v.split_once('.') {
                Some((v, c)) => (c == car).then_some(v),
                None => (car == "lead").then_some(v),
            }).collect();
            if wanted.is_empty() {
                continue;
            }
            let start = std::time::Instant::now();
            let parts = build_coach(&spec, role, near, far).parts();
            let took = start.elapsed().as_secs_f64() * 1000.;
            println!("{train} {car}: {} triangles, {took:.1} ms", parts.iter().map(|p| p.indices.len() / 3).sum::<usize>());
            for name in wanted {
                let (eye, target, fov) = view(name, l, spec.floor as f32).unwrap_or_else(|| panic!("no view {name}"));
                let [w, h] = SIZE.map(|n| n * FINE);
                let z = unit(sub(target, eye));
                let x = unit(cross(z, [0., 1., 0.]));
                let y = cross(x, z);
                let k = h as f32 / 2. / (fov.to_radians() / 2.).tan();
                let mut depth = vec![0f32; w * h];
                let mut image: Vec<V> = (0..w * h).map(|i| {
                    let t = (i / w) as f32 / h as f32;
                    [0.42 + 0.2 * t, 0.52 + 0.12 * t, 0.62]
                }).collect();
                // The glass goes last.
                for kind in [0, 2, 3, 1] {
                    let part = &parts[kind];
                    let texture = match kind {
                        2 => Some(&prints.atlas),
                        3 => Some(&prints.display),
                        _ => None,
                    };
                    let texture = texture.and_then(|t| if let Image::Canvas(b) = &t.image { Some((b.width, b.height, b.pixels()?)) } else { None });
                    for t in part.indices.chunks_exact(3) {
                        let v = [0, 1, 2].map(|i| &part.vertices[t[i] as usize]);
                        let p = v.map(|v| {
                            let d = sub(v.position, eye);
                            [dot(d, x), dot(d, y), dot(d, z)]
                        });
                        let corners = clip(p);
                        for n in 1..corners.len().saturating_sub(1) {
                        let fan = [corners[0], corners[n], corners[n + 1]];
                        let s = fan.map(|(p, _)| [w as f32 / 2. + k * p[0] / p[2], h as f32 / 2. - k * p[1] / p[2], 1. / p[2]]);
                        let area = (s[1][0] - s[0][0]) * (s[2][1] - s[0][1]) - (s[1][1] - s[0][1]) * (s[2][0] - s[0][0]);
                        if area.abs() < 1e-6 {
                            continue;
                        }
                        let lo = |i: usize| s.iter().map(|p| p[i]).fold(f32::MAX, f32::min).max(0.) as usize;
                        let hi = |i: usize, n: usize| (s.iter().map(|p| p[i]).fold(0., f32::max).ceil() as usize).min(n);
                        for py in lo(1)..hi(1, h) {
                            for px in lo(0)..hi(0, w) {
                                let (qx, qy) = (px as f32 + 0.5, py as f32 + 0.5);
                                let edge = |a: usize, b: usize| ((s[b][0] - s[a][0]) * (qy - s[a][1]) - (s[b][1] - s[a][1]) * (qx - s[a][0])) / area;
                                let b = [edge(1, 2), edge(2, 0), edge(0, 1)];
                                if b.iter().any(|b| *b < 0.) {
                                    continue;
                                }
                                let near = b[0] * s[0][2] + b[1] * s[1][2] + b[2] * s[2][2];
                                let at = py * w + px;
                                if near <= depth[at] {
                                    continue;
                                }
                                let b = [0, 1, 2].map(|i| b[i] * s[i][2] / near);
                                let b = [0, 1, 2].map(|v| b[0] * fan[0].1[v] + b[1] * fan[1].1[v] + b[2] * fan[2].1[v]);
                                let blend = |f: &dyn Fn(usize) -> f32| b[0] * f(0) + b[1] * f(1) + b[2] * f(2);
                                let mut colour = [0, 1, 2].map(|c| blend(&|i| f32::from(v[i].color[c]) / 255.));
                                let mut alpha = 1.;
                                if let Some((tw, th, texels)) = &texture {
                                    let (u, t) = (blend(&|i| v[i].uv[0]), 1. - blend(&|i| v[i].uv[1]));
                                    let (i, j) = ((u * *tw as f32) as usize, (t * *th as f32) as usize);
                                    let o = (j.min(th - 1) * tw + i.min(tw - 1)) * 4;
                                    alpha = f32::from(texels[o + 3]) / 255.;
                                    colour = [0, 1, 2].map(|c| (f32::from(texels[o + c]) / 255.).powf(2.2));
                                }
                                if alpha < 0.05 {
                                    continue;
                                }
                                let mut n = unit([0, 1, 2].map(|c| blend(&|i| f32::from(v[i].normal[c]))));
                                if dot(n, z) > 0. {
                                    n = n.map(|c| -c)
                                }
                                let sun = dot(n, unit([-0.45, 0.75, -0.6])).max(0.);
                                let light = 0.42 + 0.2 * n[1] + 0.62 * sun;
                                let glow = f32::from(v[0].finish[2]) / 32.;
                                let light = if kind == 3 || glow > 1.4 && kind == 0 { 1. } else { light };
                                if kind == 1 {
                                    alpha = 0.55
                                } else {
                                    depth[at] = near
                                }
                                for c in 0..3 {
                                    image[at][c] = image[at][c] * (1. - alpha) + (colour[c] * light).min(1.) * alpha
                                }
                            }
                        }
                        }
                    }
                }
                let mut out = Vec::with_capacity(SIZE[0] * SIZE[1] * 3);
                for y in 0..SIZE[1] {
                    for x in 0..SIZE[0] {
                        for c in 0..3 {
                            let sum: f32 = (0..FINE * FINE).map(|i| image[(y * FINE + i / FINE) * w + x * FINE + i % FINE][c]).sum();
                            out.push(((sum / (FINE * FINE) as f32).powf(1. / 2.2) * 255.).round() as u8)
                        }
                    }
                }
                png(&format!("{folder}/{}-{car}-{name}.png", train.replace(':', "-")), SIZE[0], SIZE[1], &out);
            }
        }
    });
}
