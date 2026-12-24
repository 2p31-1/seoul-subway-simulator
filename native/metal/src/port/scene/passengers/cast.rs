//! Hands people to the renderer: one instanced draw for each piece and
//! distance, with a row of bones and colours for everyone who wears it.
use super::look::Look;
use super::portrait::{self, Coat, LAYERS};
use super::rig::{self, BONES, ROW, Skeleton, Stance, V3};
use super::hand::Fingers;
use super::wardrobe::{BACKPACKS, BARE, FITTED, LODS, PADDED, PIECES, Piece, hands, is_pack};
use crate::geom::{Matrix4, Sphere, Vector3, v3};
use crate::material::{Mat, Material, Param, Program, Side, Surfaces, mat};
use crate::model::{Draw, Instance, Model, ModelId, SceneSink};
use seoul_math::{cos, sin};

/// All people share one vertex-coloured material and its shadow.
pub const RIDERS: Mat = mat("riders");
pub(super) const SHADOW: Mat = mat("riders-depth");

pub fn set_material(kit: &Surfaces) {
    let own = |program| (Program(program), Vec::<(&'static str, Param)>::new());
    let (program, params) = own("rider");
    kit.set("riders", Material { vertex_colors: true, roughness: 0.9, ..Material::standard() }.with_program(program, params));
    // Materials of the kit are two-sided, this one is not.
    kit.edit(RIDERS, false, |m| {
        m.side = Side::Front;
        m.force_single_pass = false;
    });
    let (program, params) = own("rider-depth");
    kit.set("riders-depth", Material::depth().with_program(program, params));
    portrait::set_material(kit);
}

/// Beyond these distances people are drawn more coarsely.
const NEAR: f64 = 9.;
const MIDDLE: f64 = 32.;

#[derive(Default)]
struct Slot {
    instances: Vec<Instance>,
    poses: Vec<[f32; 4]>,
    /// Shown by the renderer, with room for so many.
    model: Option<(ModelId, usize)>,
    /// How many draws the model has.
    draws: usize,
    /// It has instances on screen.
    shown: bool,
}
/// People in one space: that of a car, or the world around the eye.
pub struct Cast {
    slots: Vec<Slot>,
    /// Around everybody, when they cannot leave a car.
    bounds: Option<Sphere>,
    shadows: bool,
    /// What the instances are relative to.
    base: Matrix4,
}
impl Cast {
    pub fn new(shadows: bool) -> Self {
        let slots = (0..PIECES * LODS + portrait::heads().len() * LAYERS.len()).map(|_| Slot::default()).collect();
        Self { slots, bounds: None, shadows, base: Matrix4::new() }
    }
    pub fn bounds(&mut self, bounds: Sphere) {
        self.bounds = Some(bounds);
    }
    /// Start over, in the space of `base`.
    pub fn begin(&mut self, base: Matrix4) {
        self.base = base;
        for s in &mut self.slots {
            s.instances.clear();
            s.poses.clear();
        }
    }
    /// A place that keeps what is near the eye precise in 32 bits.
    pub fn around(eye: Vector3) -> Matrix4 {
        let round = |v: f64| (v / 32.).round() * 32.;
        *Matrix4::new().make_translation(round(eye.x), 0., round(eye.z))
    }
    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(|s| s.instances.is_empty())
    }
    pub fn count(&self) -> usize {
        // Everyone has exactly one top.
        (0..LODS).flat_map(|lod| (0..super::wardrobe::TOPS).map(move |i| (Piece::Top(i), lod))).map(|(p, l)| self.slots[slot(p, l)].instances.len()).sum()
    }
    /// Somebody at `at` in the space of the base, facing `yaw`, `far` from
    /// the eye. `lap` puts the bag there instead of on the back.
    pub fn add(&mut self, l: &Look, s: &Stance, at: V3, yaw: f64, far: f64, lap: bool) {
        let bones = Skeleton::new(&l.build, s);
        let mut row = Vec::with_capacity(ROW);
        bones.write(&l.build, &mut row);
        row.extend(l.paint);
        row.push([l.hem as f32, l.cloth[0] as u8 as f32, l.cloth[1] as u8 as f32, 0.]);
        let (y, c) = (sin(yaw), cos(yaw));
        let columns = [[c, 0., -y], [0., 1., 0.], [y, 0., c], at];
        let instance = Instance { columns: columns.map(|c| c.map(|v| v as f32)), color: [1.; 3] };
        let lod = if far < NEAR { 0 } else if far < MIDDLE { 1 } else { 2 };
        let slots = &mut self.slots;
        let mut fill = |slot: usize, row: &[[f32; 4]]| {
            let s = &mut slots[slot];
            s.instances.push(instance);
            s.poses.extend_from_slice(row);
        };
        // Up close a head of its own takes the place of the plain one.
        let portrait = l.portrait.filter(|_| lod < 2);
        if let Some(head) = portrait {
            for k in 0..LAYERS.len() {
                fill(PIECES * LODS + head * LAYERS.len() + k, &row);
            }
        }
        let mut put = |p: Piece, row: &[[f32; 4]]| fill(slot(p, lod), row);
        for p in &l.pieces {
            let replaced = portrait.is_some() && matches!(p, Piece::Face(_) | Piece::Hair(_));
            // Nobody sees the glasses of people far away.
            if !replaced && (lod < 2 || !matches!(p, Piece::Glasses(_))) {
                put(if let (Piece::Glasses(i), true) = (*p, portrait.is_some()) { Piece::Glasses(FITTED + i) } else { *p }, &row);
            }
        }
        if s.fingers != Fingers::Pockets {
            put(hands(l.woman, s.fingers), &row);
        }
        let phone = matches!(s.fingers, Fingers::Watching | Fingers::Typing);
        if phone && lod < 2 {
            put(Piece::Phone(usize::from(l.phase % 0.1 < 0.035)), &row);
        }
        // Flat on the thighs, out of the way of the phone, rather than
        // standing there in both arms.
        let lies = phone && l.bag.is_some_and(is_pack);
        match l.bag {
            Some(bag) if lap => {
                let bag = bag % PADDED;
                // The whole bag moves as one, straps and all.
                let (from, tilt) = if bag < BACKPACKS { ([0., 0.985, -0.21], -0.22) } else { ([-0.105, 0.865, 0.17], -0.15) };
                let bag = if bag < BACKPACKS { bag } else { 3 };
                let hips = s.hips;
                let to = [0., hips[1] + 0.085 * l.build.height, 0.215 * l.build.height];
                let turn = rig::Turn::x(tilt).after(&rig::Turn::y(if bag < BACKPACKS { std::f64::consts::PI } else { 0. }));
                // Flat on the thighs a soft bag settles a little.
                let (from, to, turn, soft) = if lies {
                    let to = [0., hips[1] + 0.090 * l.build.height, 0.085 * l.build.height];
                    ([0., 0.985, -0.128], to, rig::Turn::x(std::f64::consts::FRAC_PI_2), [1.04, 0.92, 0.80])
                } else {
                    (from, to, turn, [1.; 3])
                };
                let turn = rig::Turn(turn.0.map(|r| std::array::from_fn(|k| r[k] * soft[k])));
                let o = rig::sub(to, turn.apply(from));
                let rigid: Vec<[f32; 4]> = (0..BONES).flat_map(|_| [0, 1, 2].map(|i| [turn.0[i][0] as f32, turn.0[i][1] as f32, turn.0[i][2] as f32, o[i] as f32])).collect();
                let bag = if lies { BARE + bag } else { bag };
                put(Piece::Bag(bag), &[&rigid[..], &row[BONES * 3..]].concat());
            }
            Some(bag) => put(Piece::Bag(bag), &row),
            None => {}
        }
    }
    /// Hand everything to the renderer.
    pub fn sync(&mut self, sink: &mut dyn SceneSink) {
        for (i, s) in self.slots.iter_mut().enumerate() {
            let n = s.instances.len();
            if n == 0 {
                if std::mem::take(&mut s.shown) {
                    let (id, _) = s.model.unwrap();
                    for draw in 0..s.draws {
                        sink.set_instance_count(id, draw, 0);
                    }
                }
                continue;
            }
            if s.model.is_none_or(|m| m.1 < n) {
                if let Some((old, _)) = s.model.take() {
                    sink.remove(old);
                }
                let room = n.next_power_of_two().max(8);
                let (mesh, coats) = match i.checked_sub(PIECES * LODS) {
                    None => {
                        let (piece, lod) = (Piece::all().nth(i / LODS).unwrap(), i % LODS);
                        let material = if lod == 0 && matches!(piece, Piece::Hands(_)) { portrait::BARE_SKIN } else { RIDERS };
                        (Some(piece.mesh(lod)), vec![Coat { material, shadow: Some(SHADOW) }])
                    }
                    Some(k) => {
                        let (head, layer) = (k / LAYERS.len(), LAYERS[k % LAYERS.len()]);
                        (portrait::mesh(head, layer), layer.coats(head))
                    }
                };
                let near = i >= PIECES * LODS || i % LODS < 2;
                let mut model = Model::default();
                let node = model.node(0, self.base);
                // A bald head has no hair to draw.
                for (coat, mesh) in coats.into_iter().zip(mesh.into_iter().cycle()) {
                    let mut draw = Draw::new(mesh, coat.material);
                    draw.instances = vec![Instance { columns: [[0.; 3]; 4], color: [1.; 3] }; room];
                    draw.poses = vec![[0.; 4]; room * ROW];
                    draw.receive_shadow = true;
                    draw.cast_shadow = self.shadows && near && coat.shadow.is_some();
                    draw.depth = coat.shadow;
                    draw.culled = self.bounds.is_some();
                    // On foot they can be anywhere.
                    draw.sphere = Some(self.bounds.unwrap_or(Sphere::new(v3(0., 0., 0.), 1e6)));
                    draw.node = node;
                    model.push(draw);
                }
                s.draws = model.draws.len();
                s.model = Some((sink.insert(model), room));
            }
            let (id, _) = s.model.unwrap();
            for draw in 0..s.draws {
                sink.write_instances(id, draw, 0, &s.instances);
                sink.write_poses(id, draw, &s.poses);
                sink.set_instance_count(id, draw, n);
            }
            s.shown = true;
        }
    }
    /// Move everybody with what they stand in.
    pub fn place(&self, sink: &mut dyn SceneSink) {
        for (id, _) in self.slots.iter().filter(|s| s.shown).filter_map(|s| s.model) {
            sink.set_transform(id, 1, &self.base);
        }
    }
    /// The space moves on without anybody moving in it.
    pub fn carry(&mut self, base: Matrix4) {
        self.base = base;
    }
    pub fn base(&self) -> &Matrix4 {
        &self.base
    }
    pub fn models(&self) -> impl Iterator<Item = ModelId> {
        self.slots.iter().filter_map(|s| s.model.map(|m| m.0))
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        for s in &mut self.slots {
            if let Some((id, _)) = s.model.take() {
                sink.remove(id);
            }
            s.shown = false;
        }
    }
    /// Builds every mesh ahead of time, for a worker thread.
    pub fn prepare() {
        for head in 0..portrait::heads().len() {
            portrait::mesh(head, LAYERS[0]);
        }
        for p in Piece::all() {
            for lod in 0..LODS {
                p.mesh(lod);
            }
        }
    }
    /// The rows of everyone's pieces, for tests.
    #[cfg(test)]
    pub fn worn(&self) -> Vec<(Piece, &Instance, &[[f32; 4]])> {
        let list = Piece::all().flat_map(|p| (0..LODS).map(move |l| (p, l)));
        list.zip(&self.slots).flat_map(|((p, _), s)| s.instances.iter().zip(s.poses.chunks(ROW)).map(move |(i, r)| (p, i, r))).collect()
    }
}
fn slot(p: Piece, lod: usize) -> usize {
    p.index() * LODS + lod
}
