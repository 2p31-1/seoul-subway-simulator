//! Hands people to the renderer: one instanced draw for each material, which
//! shows every piece made of it as finely as its distance asks for, with a row
//! of bones and colours for each time somebody wears one.
use super::glow::Glow;
use super::look::Look;
use super::portrait::{self, Coat, LAYERS};
use super::rig::{ZONES, BONES, ROW, Skeleton, Stance, V3, Zone};
use super::hand::Fingers;
use super::laps::{self, Lying};
use super::thin::Rack;
use super::ground::{self, Ground};
use super::wardrobe::{CLOTHES, FITTED, LODS, PADDED, PIECES, Piece, SLING, SLUNG, drapes, hands, is_pack};
use crate::geom::{Geometry, Later, Matrix4, Sphere, Vector3, v3};
use crate::material::{Mat, Material, Param, Program, Side, Surfaces, mat};
use crate::model::{Draw, Instance, Model, ModelId, Part, SceneSink};
use rayon::prelude::*;
use seoul_math::{cos, sin};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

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
    ground::set_material(kit);
}

/// Beyond these distances people are drawn more coarsely, as `thin` made
/// them for a view of 65 degrees.
const NEARER: [f64; LODS - 1] = [1.1, 1.8, 2.9, 4.6, 7.6, 12., 18.5, 32.];
/// Up to the fourth of them one sees single hairs, and the light on the skin.
pub(super) const CLOSE: usize = 4;
/// Nobody goes back and forth between two of them at the least movement.
const KEPT: f64 = 1.06;
/// So far away heads are the plain ones, and nobody casts a shadow.
const FAR: usize = LODS - 1;
/// How much coarser the shadow is than the one who casts it.
const VAGUE: usize = 2;

/// The clothes, the hands, and each layer of the heads.
const KINDS: usize = 2 + LAYERS.len();
/// What people are made of, for everybody in every place. The meshes, which take 146 MB, are not
/// in it: they wait in `READY` until the renderer has them.
static RACKS: LazyLock<Vec<Rack>> = LazyLock::new(|| {
    let mut ready = READY.lock().unwrap();
    let racks = make().into_iter().enumerate().map(|(k, rack)| {
        let later = Later { make: Arc::new(move || take(k)), triangles: rack.mesh.triangles() };
        let mesh = Geometry { has: rack.mesh.has, sphere: rack.mesh.sphere, later: Some(later), ..Geometry::default() };
        ready[k] = Some(rack.mesh);
        Rack { mesh: Arc::new(mesh), ..rack }
    });
    racks.collect()
});
/// Meshes for the renderer to take.
static READY: Mutex<[Option<Arc<Geometry>>; KINDS]> = Mutex::new([const { None }; KINDS]);
/// How many models show each of them. While there is one the renderer keeps the mesh.
static SHOWN: [AtomicUsize; KINDS] = [const { AtomicUsize::new(0) }; KINDS];
/// Makes those again that are neither here nor with the renderer, but `asked` in any case.
fn refill(ready: &mut [Option<Arc<Geometry>>; KINDS], asked: Option<usize>) {
    let gone = |k: usize, r: &Option<Arc<Geometry>>| r.is_none() && (asked == Some(k) || SHOWN[k].load(Ordering::Relaxed) == 0);
    if !ready.iter().enumerate().any(|(k, r)| gone(k, r)) {
        return;
    }
    for (k, rack) in make().into_iter().enumerate() {
        if gone(k, &ready[k]) {
            ready[k] = Some(rack.mesh);
        }
    }
}
fn take(k: usize) -> Geometry {
    let mut ready = READY.lock().unwrap();
    if ready[k].is_none() {
        refill(&mut ready, Some(k));
    }
    Arc::unwrap_or_clone(ready[k].take().expect("just made"))
}
fn make() -> Vec<Rack> {
    let pieces: Vec<_> = Piece::all().collect::<Vec<_>>().into_par_iter().map(Piece::whole).collect();
    // The thighs that bags lie on are measured on the same meshes.
    laps::prepare();
    let heads = portrait::modelled();
    let layers = (0..LAYERS.len()).into_par_iter().map(|k| Rack::new(PIECES + k, LAYERS.len(), heads.iter().map(|head| head.mesh(LAYERS[k]))));
    let [clothes, hands] = [(0, &pieces[..CLOTHES]), (CLOTHES, &pieces[CLOTHES..])].map(|(first, p)| Rack::new(first, 1, p.iter().map(|g| Some(&**g))));
    let all = [clothes, hands].into_iter().chain(layers.collect::<Vec<_>>()).collect();
    // Everything that is drawn of the heads is in these now.
    portrait::release();
    all
}
/// The slots before those of the heads.
const WORN: usize = 0;
const HANDS: usize = 1;
const NEAR_HANDS: usize = 2;
pub(super) const HEADS: usize = 3;

/// Everything with the same materials.
#[derive(Default)]
pub(super) struct Slot {
    /// The mesh, how finely it is drawn, and whose it is.
    list: Vec<(u32, u32, u32)>,
    /// Shown by the renderer, with room for so many.
    model: Option<(ModelId, usize)>,
    /// A draw of the model for each.
    coats: Vec<Coat>,
    /// It has instances on screen.
    shown: bool,
}
impl Slot {
    /// Which of the racks.
    fn kind(slot: usize) -> usize {
        match slot {
            WORN => 0,
            HANDS | NEAR_HANDS => 1,
            _ => 2 + (slot - HEADS) % LAYERS.len(),
        }
    }
    pub(super) fn coats(slot: usize) -> Vec<Coat> {
        let plain = |material| vec![Coat { material, shadow: Some(SHADOW), reach: LODS }];
        match slot {
            WORN | HANDS => plain(RIDERS),
            NEAR_HANDS => plain(portrait::BARE_SKIN),
            _ => LAYERS[(slot - HEADS) % LAYERS.len()].coats((slot - HEADS) / LAYERS.len()),
        }
    }
}
/// How the lamps of a car fall on somebody. Its two rows of tubes hang at the
/// same place over the floor in every car, so `rider.rs` of the renderer needs
/// no more than this to light people like the seats and walls round them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lamps {
    /// 1 in the car and 0 outside. In a doorway some of the light of both.
    pub inside: f64,
    /// How far to the side of the middle of the car.
    pub x: f64,
    /// Which way they face in the space of the car.
    pub yaw: f64,
    /// 0 when the current is off, and -1 in the street.
    pub power: f64,
    /// From the fittings over a platform.
    pub glow: Glow,
}
impl Lamps {
    /// Nothing but the sky and the lamps of the scene, as on the pavement:
    /// clothes are not kept as bright as in a station when the sun goes down.
    pub const STREET: Self = Self { inside: 0., x: 0., yaw: 0., power: -1., glow: Glow { light: [0.; 3], share: 0. } };
}
/// People in one space: that of a car, or the world around the eye.
pub struct Cast {
    slots: Vec<Slot>,
    /// Where everybody is, with the bones and colours of each in turn. Who has
    /// a bag on the lap or luggage is here again, for these go their own way.
    places: Vec<Instance>,
    /// Whose each place is, from one frame to the next.
    names: Vec<u64>,
    rows: Vec<[f32; 4]>,
    people: usize,
    /// Around everybody, when they cannot leave a car.
    bounds: Option<Sphere>,
    shadows: bool,
    ground: Ground,
    /// What the instances are relative to.
    base: Matrix4,
    /// How much nearer everything looks through the lens.
    zoom: f64,
    /// How finely everybody was drawn last time and is now, by `Look::phase`,
    /// which no two share.
    before: HashMap<u64, usize>,
    now: HashMap<u64, usize>,
}
impl Cast {
    pub fn new(shadows: bool) -> Self {
        let slots = (0..HEADS + portrait::heads().len() * LAYERS.len()).map(|_| Slot::default()).collect();
        Self { slots, places: vec![], names: vec![], rows: vec![], people: 0, bounds: None, shadows, ground: Ground::default(), base: Matrix4::new(), zoom: 1., before: HashMap::new(), now: HashMap::new() }
    }
    pub fn bounds(&mut self, bounds: Sphere) {
        self.bounds = Some(bounds);
    }
    /// The height of the view, in degrees. Whether it is another one.
    pub fn look_through(&mut self, fov: f64) -> bool {
        let half = |fov: f64| seoul_math::tan(fov.to_radians() / 2.);
        let zoom = half(65.) / half(fov);
        std::mem::replace(&mut self.zoom, zoom) != zoom
    }
    /// Start over, in the space of `base`.
    pub fn begin(&mut self, base: Matrix4) {
        self.base = base;
        self.before = std::mem::take(&mut self.now);
        self.places.clear();
        self.names.clear();
        self.rows.clear();
        self.people = 0;
        self.ground.clear();
        self.slots.iter_mut().for_each(|s| s.list.clear());
    }
    /// A place that keeps what is near the eye precise in 32 bits.
    pub fn around(eye: Vector3) -> Matrix4 {
        let round = |v: f64| (v / 32.).round() * 32.;
        *Matrix4::new().make_translation(round(eye.x), 0., round(eye.z))
    }
    pub fn is_empty(&self) -> bool {
        self.people == 0
    }
    pub fn count(&self) -> usize {
        self.people
    }
    /// Where everybody stands, in the space of the base.
    pub fn places(&self) -> impl Iterator<Item = V3> {
        self.places.iter().map(|i| i.columns[3].map(f64::from))
    }
    /// Somebody at `at` in the space of the base, facing `yaw`, `far` from
    /// the eye. `lap` puts the bag there instead of on the back.
    #[allow(clippy::too_many_arguments)]
    pub fn add(&mut self, l: &Look, s: &Stance, at: V3, yaw: f64, far: f64, lap: bool, lamps: Lamps) {
        let bones = Skeleton::new(&l.build, s);
        let row = self.rows.len();
        bones.write(&l.build, &mut self.rows);
        self.rows.extend(l.paint);
        // A quarter more is of a coat that comes to lie on the thighs: see `rig::drape`.
        let coat = if drapes(&l.pieces) { 0.25 } else { 0. };
        self.rows.push([l.hem as f32, l.cloth[0] as u8 as f32 + coat, l.cloth[1] as u8 as f32, f32::from(l.woven[0] as u8 + 8 * l.woven[1] as u8)]);
        self.rows.push([lamps.inside, lamps.x, lamps.yaw, lamps.power].map(|v| v as f32));
        let [gx, gy, gz] = lamps.glow.light;
        self.rows.push([gx, gy, gz, lamps.glow.share].map(|v| v as f32));
        let (y, c) = (sin(yaw), cos(yaw));
        let columns = [[c, 0., -y], [0., 1., 0.], [y, 0., c], at];
        let instance = Instance { columns: columns.map(|c| c.map(|v| v as f32)), color: [1.; 3] };
        let level = |far: f64| NEARER.iter().filter(|d| far / self.zoom >= **d).count();
        let who = l.phase.to_bits();
        let lod = self.before.get(&who).map_or(level(far), |old| (*old).clamp(level(far / KEPT), level(far * KEPT)));
        self.now.insert(who, lod);
        let me = self.places.len() as u32;
        self.places.push(instance);
        self.names.push(who);
        self.people += 1;
        self.ground.add(s, l.build.height, at, yaw, far / self.zoom);
        let slots = &mut self.slots;
        let mut fill = |slot: usize, mesh: usize, who: u32| slots[slot].list.push((mesh as u32, lod as u32, who));
        // Up close a head of its own takes the place of the plain one.
        let portrait = l.portrait.filter(|_| lod < FAR || l.hat.is_some());
        if let Some(head) = portrait {
            for (k, layer) in LAYERS.iter().enumerate() {
                if layer.seen(lod) {
                    let nth = head * LAYERS.len() + k;
                    fill(HEADS + nth, PIECES + nth, me);
                }
            }
        }
        let mut put = |p: Piece, who: u32| {
            let slot = match p {
                Piece::Hands(_) if lod < CLOSE => NEAR_HANDS,
                Piece::Hands(_) => HANDS,
                _ => WORN,
            };
            fill(slot, p.index(), who);
        };
        for p in l.pieces.iter().filter(|p| !matches!(p, Piece::Hat(_))) {
            let replaced = portrait.is_some() && matches!(p, Piece::Face(_) | Piece::Hair(_));
            // Nobody sees the glasses of people far away.
            if !replaced && (lod < FAR - 2 || !matches!(p, Piece::Glasses(_))) {
                put(if let (Piece::Glasses(i), Some(head)) = (*p, portrait) { Piece::Glasses(FITTED + head * 2 + i) } else if let (Piece::Mask(_), Some(head)) = (*p, portrait) { Piece::Mask(1 + head) } else { *p }, me);
            }
        }
        if s.fingers != Fingers::Pockets {
            put(hands(l.woman, s.fingers), me);
        }
        let phone = matches!(s.fingers, Fingers::Watching | Fingers::Typing | Fingers::StrapWatching);
        if phone && lod < FAR {
            put(Piece::Phone(usize::from(l.phase % 0.1 < 0.035)), me);
        }
        match l.bag {
            Some(bag) if lap => {
                // The whole bag moves as one, straps and all.
                let worn = bag;
                let (bag, flat) = (bag % PADDED, laps::lies(bag, s.fingers));
                let on = if flat && !is_pack(bag) { Lying::over(bag, &bones, &l.build, &l.pieces) } else { Lying::new(bag, s.hips, l.build.height, flat, &l.pieces) };
                let (turn, o) = (on.turn, on.origin());
                let rigid: Vec<[f32; 4]> = (0..BONES).flat_map(|_| [0, 1, 2].map(|i| [turn.0[i][0] as f32, turn.0[i][1] as f32, turn.0[i][2] as f32, o[i] as f32])).collect();
                let slung = laps::slung(l, s.fingers);
                put(Piece::Bag(if slung { SLUNG } else { on.piece }), me + 1);
                if slung {
                    put(Piece::Bag(SLING + worn / PADDED), me);
                }
                self.places.push(instance);
                self.names.push(who.wrapping_add(1));
                self.rows.extend(rigid);
                self.rows.extend_from_within(row + BONES * 3..row + ROW);
            }
            Some(bag) => put(Piece::Bag(bag), me),
            None => {}
        }
        if let (Some(on), Some((_, paint))) = (s.load, l.load) {
            let nth = self.places.len() as u32;
            let rigid: Vec<[f32; 4]> = (0..BONES).flat_map(|_| [0, 1, 2].map(|i| [on.turn.0[i][0] as f32, on.turn.0[i][1] as f32, on.turn.0[i][2] as f32, on.at[i] as f32])).collect();
            put(Piece::Load(on.piece), nth);
            self.places.push(instance);
            self.names.push(who.wrapping_add(2));
            self.rows.extend(rigid);
            let own = self.rows.len();
            self.rows.extend_from_within(row + BONES * 3..row + ROW);
            [Zone::Bag, Zone::Shoes].iter().for_each(|z| self.rows[own + *z as usize] = paint);
        }
        // A hat is cloth like a coat, but of its own colour.
        if let (Some(hat), Some((paint, cloth))) = (l.pieces.iter().find(|p| matches!(p, Piece::Hat(_))), l.hat) {
            put(*hat, self.places.len() as u32);
            self.places.push(instance);
            self.names.push(who.wrapping_add(3));
            let own = self.rows.len();
            self.rows.extend_from_within(row..row + ROW);
            self.rows[own + BONES * 3 + Zone::Outer as usize] = paint;
            let woven = &mut self.rows[own + BONES * 3 + ZONES];
            (woven[1], woven[3]) = (cloth as u8 as f32, 0.);
        }
    }
    /// Hand everything to the renderer.
    pub fn sync(&mut self, sink: &mut dyn SceneSink) {
        self.ground.sync(sink, self.base, self.bounds);
        let (mut instances, mut poses, mut names) = (vec![], vec![], vec![]);
        let follows = sink.follows();
        for (i, s) in self.slots.iter_mut().enumerate() {
            let n = s.list.len();
            if n == 0 {
                if std::mem::take(&mut s.shown) {
                    let (id, _) = s.model.unwrap();
                    (0..s.coats.len()).for_each(|draw| sink.set_instance_count(id, draw, 0));
                }
                continue;
            }
            let rack = &RACKS[Slot::kind(i)];
            if s.model.is_none_or(|m| m.1 < n) {
                s.coats = Slot::coats(i);
                let room = n.next_power_of_two().max(8);
                let mut model = Model::default();
                let node = model.node(0, self.base);
                for coat in &s.coats {
                    let mut draw = Draw::new(rack.mesh.clone(), coat.material);
                    draw.instances = vec![Instance { columns: [[0.; 3]; 4], color: [1.; 3] }; room];
                    draw.poses = vec![[0.; 4]; room * ROW];
                    draw.receive_shadow = true;
                    draw.cast_shadow = self.shadows && coat.shadow.is_some();
                    draw.depth = coat.shadow;
                    draw.culled = self.bounds.is_some();
                    // On foot they can be anywhere.
                    draw.sphere = Some(self.bounds.unwrap_or(Sphere::new(v3(0., 0., 0.), 1e6)));
                    draw.node = node;
                    model.push(draw);
                }
                // First, so that nobody makes the mesh again once it is taken.
                SHOWN[Slot::kind(i)].fetch_add(1, Ordering::Relaxed);
                // The old one goes last, or the geometry would go with it.
                if let Some((old, _)) = s.model.replace((sink.insert(model.under_roof()), room)) {
                    sink.remove(old);
                    SHOWN[Slot::kind(i)].fetch_sub(1, Ordering::Relaxed);
                }
            }
            s.list.sort_unstable();
            instances.clear();
            poses.clear();
            for (.., who) in &s.list {
                let who = *who as usize;
                instances.push(self.places[who]);
                poses.extend_from_slice(&self.rows[who * ROW..][..ROW]);
            }
            names.clear();
            if follows {
                // The same person wears several pieces here.
                names.extend(s.list.iter().map(|(mesh, _, who)| self.names[*who as usize].wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(u64::from(*mesh))));
            }
            let (id, _) = s.model.unwrap();
            for (draw, coat) in s.coats.iter().enumerate() {
                let (mut seen, mut thrown, mut at) = (vec![], vec![], 0);
                for alike in s.list.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
                    let (mesh, lod) = (alike[0].0 as usize, alike[0].1 as usize);
                    let instances = [at, at + alike.len() as u32];
                    let mut part = |to: &mut Vec<Part>, lod: usize| {
                        let indices = rack.list(mesh, lod);
                        if indices[0] < indices[1] {
                            to.push(Part { indices, instances });
                        }
                    };
                    if lod < coat.reach {
                        part(&mut seen, lod);
                    }
                    if lod < FAR {
                        part(&mut thrown, (lod + VAGUE).min(FAR));
                    }
                    at = instances[1];
                }
                if follows {
                    sink.name_instances(id, draw, &names);
                }
                sink.write_instances(id, draw, 0, &instances);
                sink.write_poses(id, draw, &poses);
                sink.set_parts(id, draw, &seen, &thrown);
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
        self.ground.place(sink, &self.base);
    }
    /// The space moves on without anybody moving in it.
    pub fn carry(&mut self, base: Matrix4) {
        self.base = base;
    }
    pub fn base(&self) -> &Matrix4 {
        &self.base
    }
    pub fn models(&self) -> impl Iterator<Item = ModelId> {
        self.slots.iter().filter_map(|s| s.model.map(|m| m.0)).chain(self.ground.model())
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        for (i, s) in self.slots.iter_mut().enumerate() {
            if let Some((id, _)) = s.model.take() {
                sink.remove(id);
                SHOWN[Slot::kind(i)].fetch_sub(1, Ordering::Relaxed);
            }
            s.shown = false;
        }
        self.ground.dispose(sink);
    }
    /// Builds every mesh ahead of time, for a worker thread. After a trip the renderer has
    /// dropped them, and the next one finds them made again.
    pub fn prepare() {
        LazyLock::force(&RACKS);
        refill(&mut READY.lock().unwrap(), None);
    }
    /// The meshes as the renderer gets them, with how many triangles it was told of.
    #[cfg(test)]
    pub fn taken() -> Vec<(Geometry, usize)> {
        RACKS.iter().map(|r| (r.mesh.whole().into_owned(), r.mesh.triangles())).collect()
    }
    /// The rows of everyone's pieces, for tests.
    #[cfg(test)]
    pub fn worn(&self) -> Vec<(Piece, &Instance, &[[f32; 4]])> {
        let pieces: Vec<_> = Piece::all().collect();
        let list = self.slots[..HEADS].iter().flat_map(|s| &s.list);
        list.map(|(mesh, _, who)| (pieces[*mesh as usize], &self.places[*who as usize], &self.rows[*who as usize * ROW..][..ROW])).collect()
    }
}
