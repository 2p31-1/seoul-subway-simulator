use super::{Drive, Mat4, Mesh, Route, Shape, Vec3, Vertex, g};
use std::ops::Range;

const OUTFITS: usize = 10;
pub(super) const MAX_RIDERS: usize = 80;
pub(super) struct Crowd {
    models: [Shape; OUTFITS],
    ranges: [Range<u32>; OUTFITS],
}

fn models() -> [Mesh; OUTFITS] {
    let mut data = &include_bytes!(concat!(env!("OUT_DIR"), "/commuters.bin"))[..];
    let mesh = std::array::from_fn(|_| {
        let counts: [u32; 2] = bytemuck::pod_read_unaligned(data.split_off(..8).unwrap());
        let vertices = data
            .split_off(..counts[0] as usize * size_of::<Vertex>())
            .unwrap();
        let indices = data.split_off(..counts[1] as usize * 4).unwrap();
        Mesh {
            vertices: vertices
                .chunks_exact(size_of::<Vertex>())
                .map(bytemuck::pod_read_unaligned)
                .collect(),
            indices: indices
                .chunks_exact(4)
                .map(bytemuck::pod_read_unaligned)
                .collect(),
            ..Default::default()
        }
    });
    assert!(data.is_empty());
    mesh
}

// Leave the platform edge, doors and central stair flights unobstructed.
// Use the station's train-length grid, not the moving train, as the seed.
fn waiting(route: &Route, drive: &Drive) -> [Vec<Mat4>; OUTFITS] {
    let mut groups = std::array::from_fn(|_| Vec::new());
    let eye = drive.lead(route);
    let Some(stop) = route.stops.iter().find(|s| {
        route.code == "K2" && s.code == "209" && (s.d - eye).abs() < s.length * 0.5 + 130.
    }) else {
        return groups;
    };
    let time = drive.clock as f32;
    let hour = time / 3600.;
    let density = match hour as u32 {
        7..=9 | 17..=19 => 10,
        6..=21 => 6,
        _ => 3,
    };
    for i in 0..MAX_RIDERS {
        let seed = (i as u32 + 1).wrapping_mul(0x9e3779b9);
        if (seed >> 9) % 10 >= density {
            continue;
        }
        let along = (i / 2) as f32 * 5. - 97.5 + ((seed >> 16) % 15) as f32 * 0.1 - 0.7;
        if along.abs() < 10. || (stop.d + along - eye).abs() > 125. {
            continue;
        }
        let f = route.sample(stop.d + along);
        let side = if i % 2 == 0 { -f.side } else { f.side };
        let rail = if i % 2 == 0 { 0. } else { f.side * f.gap };
        let x = rail + side * (2.8 + (seed % 9) as f32 * 0.09);
        let phase = (seed % 87) as f32;
        let turn = (phase * 0.39).sin() * 0.47 + 0.045 * (time * 0.68 + phase).sin();
        let forward = -side * f.r * turn.cos() + f.f * turn.sin();
        let right = f.up.cross(forward);
        let height = 0.93 + (seed % 17) as f32 * 0.009;
        let sway = (time * 1.29 + phase).sin() * 0.009;
        let pos = f.at(x, 1.15, 0.);
        let basis = Mat4::from_cols(
            right.extend(0.),
            f.up.extend(0.),
            forward.extend(0.),
            pos.extend(1.),
        );
        groups[(seed >> 18) as usize % OUTFITS]
            .push(basis * Mat4::from_rotation_z(sway) * Mat4::from_scale(Vec3::splat(height)));
    }
    groups
}

impl Crowd {
    pub(super) fn new(device: &g::Device) -> Self {
        Self {
            models: models().map(|mesh| Shape::upload(device, mesh)),
            ranges: std::array::from_fn(|_| 0..0),
        }
    }
    pub(super) fn update(&mut self, route: &Route, drive: &Drive, matrices: &mut Vec<Mat4>) {
        for (range, group) in self.ranges.iter_mut().zip(waiting(route, drive)) {
            let start = matrices.len() as u32;
            matrices.extend(group);
            *range = start..matrices.len() as u32;
        }
    }
    pub(super) fn draw(&self, pass: &mut g::RenderPass) {
        for (model, range) in self.models.iter().zip(&self.ranges) {
            if range.is_empty() {
                continue;
            }
            pass.set_vertex_buffer(0, model.v.slice(..));
            pass.set_index_buffer(model.i.slice(..), g::IndexFormat::Uint32);
            pass.draw_indexed(0..model.n, 0, range.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outfits_and_waiting_positions_are_bounded() {
        for m in models() {
            assert!(
                !m.indices.is_empty() && m.indices.iter().all(|&i| (i as usize) < m.vertices.len())
            );
        }
        for r in Route::catalog().iter().filter(|r| r.code == "K2") {
            let s = r.stops.iter().find(|s| s.code == "209").unwrap();
            let mut d = Drive::new(s);
            d.start_time(8 * 60);
            let peak = waiting(r, &d);
            let count = peak.iter().map(Vec::len).sum::<usize>();
            assert!((20..=MAX_RIDERS).contains(&count));
            for transform in peak.iter().flatten() {
                assert!(transform.is_finite());
                let p = transform.w_axis.truncate();
                let f = r.sample(s.d);
                let x = (p - f.p).dot(f.r);
                assert!(x.abs().min((x - f.gap * f.side).abs()) > 2.1);
            }
            d.start_time(23 * 60);
            assert!(waiting(r, &d).iter().map(Vec::len).sum::<usize>() < count);
        }
    }
}
