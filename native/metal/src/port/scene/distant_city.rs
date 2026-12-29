//! `src/scene/distant-city.ts`: mapped high rises beyond the streamed tiles.
use super::geometry::UNITS;
use super::materials::LightMode;
use super::seoul_facades::{MIRROR_LAYER, SeoulBlock};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Program, Side, Surfaces, mat};
use crate::model::{Draw, Instance, Model, ModelId, SceneSink};
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The street and station meshes take over inside the existing 176 m and
/// 250 m neighbourhoods. Index only mapped high rises for distant views.
const SPAN: f64 = 1408.;
pub const BLOCKS: Mat = mat("distant-seoul");

pub fn tower_visible(distance: f64, h: f64, low: bool) -> bool {
    distance < 11800. && h >= js::max(22., (distance - 1800.) * if low { 0.0072 } else { 0.0053 } + 22.)
}

#[derive(Clone, Copy)]
struct Tower {
    x: f64,
    z: f64,
    w: f64,
    l: f64,
    yaw: f64,
    h: f64,
    kind: f64,
    background: bool,
}
impl Tower {
    fn instance(&self, ground: f64) -> Instance {
        let Self { x, z, w, l, yaw, h, kind, .. } = *self;
        let top = ground + h;
        // Sink the base into the coarser terrain while keeping the roof at
        // the same elevation as its detailed counterpart.
        let depth = h + js::max(14., js::min(55., top - h - 2.));
        let mut m = Matrix4::new();
        m.make_rotation_y(-yaw * 0.001).scale(v3(w, depth, l)).set_position(x, top - depth * 0.5, z);
        let seed = (js::imul(js::to_int32(x), 13829) ^ js::imul(js::to_int32(z), 9743)) as u32;
        let mut tone = color(if kind == 2. || h > 100. { 0x788997 } else { 0xb4b3ad });
        tone.multiply_scalar(0.61 + (seed % 54) as f64 * 0.01);
        Instance::new(&m, tone.to_array())
    }
}
#[derive(Default)]
struct Tile {
    towers: Vec<Tower>,
    /// Placed on the ground when the tile first comes into range.
    placed: OnceLock<Vec<Instance>>,
}

/// Where the city is seen from, and how much of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x: f64,
    pub z: f64,
    pub mode: LightMode,
    pub visible: bool,
    /// The low quality setting.
    pub low: bool,
}
/// How far the windows of the towers have come on and their walls have gone dark.
pub fn evening(mode: LightMode) -> f64 {
    match mode {
        LightMode::Day => 0.,
        LightMode::Night => 1.,
        LightMode::Dusk => 0.48,
    }
}
/// 넘어가는 동안과 저녁의 `evening`. 같은 값은 다시 쓰지 않는다.
pub fn dim(kit: &Surfaces, evening: f64) {
    if kit.has(BLOCKS) && !kit.material(BLOCKS).params.contains(&("evening", evening.into())) {
        kit.edit(BLOCKS, false, |m| m.set_param("evening", evening));
    }
}
#[derive(Default)]
pub struct DistantCity {
    tiles: HashMap<(i32, i32), Tile>,
    model: Option<(ModelId, usize)>,
    shown: bool,
    previous: Option<(f64, f64, bool)>,
    night: Option<f64>,
}
impl DistantCity {
    pub fn add(&mut self, row: &SeoulBlock, background: bool) {
        let SeoulBlock { x, z, w, l, yaw, h, kind, .. } = *row;
        if h < 22. || w < 1. || l < 1. {
            return;
        }
        let tile = self.tiles.entry(((x / SPAN).floor() as i32, (z / SPAN).floor() as i32)).or_default();
        tile.towers.push(Tower { x, z, w, l, yaw, h, kind, background });
    }
    /// The towers seen from a point. `detailed` tells which are drawn in
    /// full elsewhere: (x, z, height, background).
    pub fn select(
        &self, cx: f64, cz: f64, low: bool, ground: &(dyn Fn(f64, f64) -> f64 + Sync),
        detailed: &(dyn Fn(f64, f64, f64, bool) -> bool + Sync),
    ) -> Vec<Instance> {
        let (a, b) = ((cx / SPAN).floor() as i32, (cz / SPAN).floor() as i32);
        let near: Vec<&Tile> = (a - 9..=a + 9).flat_map(|i| (b - 9..=b + 9).map(move |j| (i, j))).filter_map(|k| self.tiles.get(&k)).collect();
        near.par_iter()
            .flat_map_iter(|tile| {
                let placed = tile.placed.get_or_init(|| tile.towers.iter().map(|t| t.instance(ground(t.x, t.z))).collect());
                tile.towers.iter().zip(placed).filter_map(|(t, at)| {
                    let distance = js::hypot(&[cx - t.x, cz - t.z]);
                    (tower_visible(distance, t.h, low) && !detailed(t.x, t.z, t.h, t.background)).then_some(*at)
                })
            })
            .collect()
    }
    pub fn update(
        &mut self, sink: &mut dyn SceneSink, kit: &Surfaces, view: View, ground: &(dyn Fn(f64, f64) -> f64 + Sync),
        detailed: &(dyn Fn(f64, f64, f64, bool) -> bool + Sync),
    ) {
        if let Some((id, _)) = self.model
            && self.shown != view.visible
        {
            self.shown = view.visible;
            sink.set_draw_visible(id, 0, view.visible);
        }
        if !view.visible {
            return;
        }
        let night = evening(view.mode);
        if self.night != Some(night) {
            self.night = Some(night);
            if kit.has(BLOCKS) {
                kit.edit(BLOCKS, false, |m| m.set_param("evening", night));
            } else {
                kit.set("distant-seoul", Material::basic().with_program(Program("distant-seoul"), vec![("evening", night.into()), ("windowDark", 0f64.into())]));
                // Not one of the shared surfaces on the web, which are double sided.
                kit.edit(BLOCKS, false, |m| (m.side, m.force_single_pass) = (Side::Front, false));
            }
        }
        let id = (view.x, view.z, view.low);
        if self.previous == Some(id) {
            return;
        }
        self.previous = Some(id);
        let mut towers = self.select(view.x, view.z, view.low, ground, detailed);
        let count = towers.len();
        if let Some((id, capacity)) = self.model
            && count <= capacity
        {
            sink.write_instances(id, 0, 0, &towers);
            sink.set_instance_count(id, 0, count);
            return;
        }
        if let Some((id, _)) = self.model.take() {
            sink.remove(id);
        }
        let capacity = 256.max((count as f64 * 1.25).ceil() as usize);
        towers.resize(capacity, Instance::new(&Matrix4::new(), [1.; 3]));
        let mut draw = Draw::new(UNITS.unit_box.clone(), BLOCKS);
        draw.instances = towers;
        draw.culled = false;
        draw.layers |= MIRROR_LAYER;
        let mut model = Model::default();
        model.push(draw);
        let id = sink.insert(model);
        sink.set_instance_count(id, 0, count);
        self.model = Some((id, capacity));
        self.shown = true;
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        if let Some((id, _)) = self.model.take() {
            sink.remove(id);
        }
        *self = Self::default();
    }
}
