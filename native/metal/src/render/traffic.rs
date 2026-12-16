//! Instanced moving road cars. Positions come from scenery::road_traffic;
//! this file only uploads bodies and draws one instance range per body.
use super::{Mat4, Mesh, Shape, Vec3, g};
use crate::scenery::road_traffic::{self, BODIES, BUS, Lane};
use std::ops::Range;

pub(super) const LIMIT: usize = road_traffic::LIMIT;

/// The single join with the body module. Bodies are baked once at the
/// origin (+Z heading, +Y up, wheels at y = 0) and moved by instance
/// matrices, so the body code must not depend on world state.
fn body(seed: u32, distance: f32) -> Mesh {
    let mut m = Mesh::default();
    if seed as usize == BUS {
        road_traffic::bus_body(&mut m);
    } else {
        crate::scenery::road_car::draw(&mut m, Vec3::ZERO, Vec3::Z, Vec3::Y, seed, distance);
    }
    m
}

pub(super) struct Traffic {
    /// Near bodies 0..BODIES (cars, then the bus), then far bodies.
    models: Vec<Shape>,
    ranges: [Range<u32>; 2 * BODIES],
}

impl Traffic {
    pub(super) fn new(device: &g::Device) -> Self {
        let models = [20., 120.]
            .into_iter()
            .flat_map(|distance| (0..BODIES as u32).map(move |seed| (seed, distance)))
            .map(|(seed, distance)| Shape::upload(device, body(seed, distance)))
            .collect();
        Self {
            models,
            ranges: std::array::from_fn(|_| 0..0),
        }
    }
    pub(super) fn update(
        &mut self,
        lanes: &[Lane],
        eye: Vec3,
        elapsed: f64,
        matrices: &mut Vec<Mat4>,
    ) {
        let mut groups: [Vec<Mat4>; 2 * BODIES] = Default::default();
        road_traffic::append(lanes, eye, elapsed, &mut groups);
        for (range, group) in self.ranges.iter_mut().zip(groups) {
            let start = matrices.len() as u32;
            matrices.extend(group);
            *range = start..matrices.len() as u32;
        }
    }
    pub(super) fn count(&self) -> u32 {
        self.ranges.iter().map(|r| r.len() as u32).sum()
    }
    /// Opaque triangles, or with `glass` the transparent-pass indices.
    pub(super) fn draw(&self, pass: &mut g::RenderPass, glass: bool) {
        for (model, range) in self.models.iter().zip(&self.ranges) {
            let indices = if glass {
                model.n..model.end
            } else {
                0..model.n
            };
            if range.is_empty() || indices.is_empty() {
                continue;
            }
            pass.set_vertex_buffer(0, model.v.slice(..));
            pass.set_index_buffer(model.i.slice(..), g::IndexFormat::Uint32);
            pass.draw_indexed(indices, 0, range.clone());
        }
    }
}
