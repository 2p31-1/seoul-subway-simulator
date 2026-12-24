//! For development: a `SceneSink` that keeps the scene in memory, to
//! compare it with the web or to count what a frame costs.
use crate::geom::Matrix4;
use crate::material::Mat;
use crate::model::{Instance, Model, ModelId, SceneSink};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Stage {
    models: BTreeMap<u64, (Model, Vec<Option<usize>>)>,
    next: u64,
    pub calls: Calls,
    /// Materials and whether with vertex colours, in the order they were
    /// first drawn with. Opaque draws in one plane are settled by it.
    pub materials: Vec<(Mat, bool)>,
}
/// What the renderer was told since the last `take`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Calls {
    pub inserted: usize,
    pub removed: usize,
    pub moved: usize,
    pub shown: usize,
    /// Instances written, and the calls that brought them.
    pub instances: usize,
    pub writes: usize,
    pub textures: usize,
    pub pixels: usize,
}
impl Stage {
    fn model(&mut self, id: ModelId) -> &mut Model {
        &mut self.models.get_mut(&id.0).expect("a model that is gone").0
    }
    pub fn take(&mut self) -> Calls {
        std::mem::take(&mut self.calls)
    }
    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }
    /// All that can be seen, as one model.
    pub fn whole(&self) -> Model {
        let mut out = Model::default();
        for (model, counts) in self.models.values() {
            let mut model = model.clone();
            let mut seen = vec![true; model.nodes.len()];
            for (i, n) in model.nodes.iter().enumerate() {
                seen[i] = n.visible && n.parent.is_none_or(|p| seen[p]);
            }
            let mut counts = counts.iter();
            model.draws.retain_mut(|d| {
                let count = *counts.next().unwrap();
                d.instances.truncate(count.unwrap_or(usize::MAX));
                d.visible && seen[d.node] && count != Some(0)
            });
            out.append(0, model);
        }
        out
    }
}
impl SceneSink for Stage {
    fn insert(&mut self, model: Model) -> ModelId {
        self.next += 1;
        self.calls.inserted += 1;
        for d in &model.draws {
            if !self.materials.contains(&(d.material, d.vertex_colors)) {
                self.materials.push((d.material, d.vertex_colors));
            }
        }
        let counts = vec![None; model.draws.len()];
        self.models.insert(self.next, (model, counts));
        ModelId(self.next)
    }
    fn remove(&mut self, id: ModelId) {
        self.calls.removed += 1;
        self.models.remove(&id.0).expect("removed twice");
    }
    fn set_transform(&mut self, id: ModelId, node: usize, local: &Matrix4) {
        self.calls.moved += 1;
        self.model(id).nodes[node].local = *local;
    }
    fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool) {
        self.calls.shown += 1;
        self.model(id).nodes[node].visible = visible;
    }
    fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
        self.calls.shown += 1;
        self.model(id).draws[draw].visible = visible;
    }
    fn set_draw_shadow(&mut self, id: ModelId, draw: usize, cast: bool, receive: bool) {
        let d = &mut self.model(id).draws[draw];
        (d.cast_shadow, d.receive_shadow) = (cast, receive);
    }
    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
        self.calls.writes += 1;
        self.calls.instances += instances.len();
        let room = &mut self.model(id).draws[draw].instances;
        room[first..first + instances.len()].copy_from_slice(instances);
    }
    fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize) {
        self.models.get_mut(&id.0).expect("a model that is gone").1[draw] = Some(count);
    }
    fn write_morph_weights(&mut self, id: ModelId, draw: usize, weights: &[f32]) {
        self.model(id).draws[draw].morph_weights[..weights.len()].copy_from_slice(weights);
    }
    fn write_poses(&mut self, id: ModelId, draw: usize, poses: &[[f32; 4]]) {
        self.model(id).draws[draw].poses[..poses.len()].copy_from_slice(poses);
    }
    fn write_texture(&mut self, _: u64, rect: [u32; 4], pixels: &[u8]) {
        self.calls.textures += 1;
        self.calls.pixels += (rect[2] * rect[3]) as usize;
        assert_eq!(pixels.len(), (rect[2] * rect[3] * 4) as usize);
    }
}
