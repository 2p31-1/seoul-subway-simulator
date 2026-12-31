//! src/scene/geometry.ts
use super::platform_access::Face;
use crate::course::{Course, Frame};
use crate::geom::*;
use crate::js;
use crate::material::{KeyMap, Mat, Surfaces};
use crate::model::{Draw, Instance, Model, Range, Shape};
use crate::seoul::trunk::Home;
use std::cell::{Cell, RefCell};
use std::sync::{Arc, LazyLock};

pub use crate::js::PI;
pub const HALF: f64 = PI / 2.;
/// A sheet bent round a column covers this angle, centred on +z.
pub const WRAP_ANGLE: f64 = 1.7;
/// Lateral, height and brightness. Leaving out the brightness means 1.
pub type ProfilePoint = [f64; 3];
/// `[x, y]`
#[allow(non_snake_case)]
pub const fn P(x: f64, y: f64) -> ProfilePoint {
    [x, y, 1.]
}
/// `[x, y, brightness]`
#[allow(non_snake_case)]
pub const fn P3(x: f64, y: f64, k: f64) -> ProfilePoint {
    [x, y, k]
}
/// The default colour.
pub const WHITE: Color = rgb(1., 1., 1.);

/// The shared unit shapes of geometry.ts.
pub struct Units {
    pub unit_box: Arc<Geometry>,
    pub tube: Arc<Geometry>,
    pub pillar: Arc<Geometry>,
    pub octagon: Arc<Geometry>,
    pub hoop: Arc<Geometry>,
    pub plane: Arc<Geometry>,
    pub wrap: Arc<Geometry>,
}
pub static UNITS: LazyLock<Units> = LazyLock::new(|| {
    let share = |g: Geometry| Arc::new(g.bound());
    Units {
        unit_box: share(BoxGeometry(&[])),
        tube: share(CylinderGeometry(&[0.5, 0.5, 1., 10., 1.])),
        pillar: share(CylinderGeometry(&[0.5, 0.5, 1., 28., 1.])),
        // Eight flat sides, two of them square to the track. The radius of the
        // inscribed circle is .5.
        octagon: share({
            let r = 0.5 / js::cos(PI / 8.);
            CylinderGeometry(&[r, r, 1., 8., 1.]).rotate_y(PI / 8.).to_non_indexed().compute_vertex_normals()
        }),
        // Bands and joints on a pillar. The caps would only touch the shaft.
        hoop: share(CylinderGeometry(&[0.5, 0.5, 1., 28., 1., 1.])),
        plane: share(PlaneGeometry(&[])),
        wrap: share(CylinderGeometry(&[0.5, 0.5, 1., 14., 1., 1., -WRAP_ANGLE / 2., WRAP_ANGLE])),
    }
});

/// `random(seed)`. Call `next()` where the web calls the closure.
#[derive(Clone, Debug)]
pub struct Random(Cell<i32>);
pub fn random(seed: f64) -> Random {
    Random(Cell::new(js::to_int32(seed)))
}
impl Random {
    pub fn next(&self) -> f64 {
        let n = self.0.get().wrapping_mul(1664525).wrapping_add(1013904223);
        self.0.set(n);
        n as u32 as f64 / 4294967296.
    }
}

pub fn tint<'a>(s: impl Into<Shade<'a>>, b: f64) -> Color {
    *color(s).multiply_scalar(b)
}
/// 배치를 옮기는 곳에서 단면을 뜨는 간격.
const WARP_STEP: f64 = 4.;
pub fn coord(p: &Frame, x: f64, y: f64) -> Vector3 {
    let x = p.onto(x);
    v3(p.x - p.dz * x, p.y + y, p.z + p.dx * x)
}

/// A light fitting seen from below: its middle, its underside and its outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub d: f64,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub l: f64,
}
/// Dark casings share the unlit finish of the lamps.
fn luminous(key: Mat, c: Color) -> bool {
    (key == Mat::LAMP || key == Mat::STRIP) && c.r + c.g + c.b > 1.5
}

/// Instances of one shape in one material.
struct Collection {
    shape: Arc<Geometry>,
    material: Mat,
    instances: Vec<Instance>,
}

/// Things drawn in full within `edge` of a point and plain beyond it.
struct Forms {
    center: Vector3,
    edge: f64,
    parts: [Batch; 2],
}
/// Whether the rest of a section goes along in both forms where it has the same shape and
/// material, so that the walls bring no draws of their own. It takes some memory.
const SHARE: bool = true;

/// The rarely used arguments of `sweep`, in their original order. They may
/// call the batch again: nothing is borrowed while they run.
#[derive(Clone, Copy, Default)]
pub struct Sweep<'a> {
    /// Lateral shift at a distance.
    pub shift: Option<&'a dyn Fn(f64) -> f64>,
    /// Brightness at (d, x, y).
    pub lum: Option<&'a dyn Fn(f64, f64, f64) -> f64>,
    pub banked: bool,
    /// 단면을 `shift`의 자리에서 제 모양대로 놓는다. 다른 높이로 비껴 지나는 선로의 옮김에 끌려가지 않는다.
    pub rigid: bool,
    /// Width factor at a distance.
    pub stretch: Option<&'a dyn Fn(f64) -> f64>,
    pub uv_origin: f64,
    /// Counts the texture against the distances. See `Batch::back`.
    pub back: bool,
    /// Metres across the texture before the first point.
    pub u_start: f64,
    /// Height at (d, x, y), in place of the profile's.
    pub height: Option<&'a dyn Fn(f64, f64, f64) -> f64>,
    /// 열차의 선로와 비스듬한 선로가 1 m에 옆으로 가는 거리(askew.rs). 무늬의 가로줄을 단면이 아니라 그 선로에 직각으로 놓는다.
    pub skew: Option<&'a dyn Fn(f64) -> f64>,
    /// (d, x)에서 단면의 점을 옮겨 놓을 x. 단면의 한쪽 끝만 자를 때 쓴다.
    pub cut: Option<&'a dyn Fn(f64, f64) -> f64>,
}
/// A road and how far its rails lie above the player's at a distance.
pub type Lift = (usize, fn(&Course, usize, f64) -> f64);
/// The opposite road, where it runs at a level of its own in the same structure.
pub const BESIDE: usize = usize::MAX;
/// Whether a point lies within `gap` metres of a road on screen.
pub type OnStreet = Arc<dyn Fn(f64, f64, f64) -> bool + Send + Sync>;
/// The line turned by half a circle: its distances run backwards from `turn[0]`
/// and its axis lies `turn[1]` to the side.
pub fn turned_frame(c: &Course, turn: Option<[f64; 2]>, d: f64) -> Frame {
    let Some([at, side]) = turn else { return c.frame(d) };
    let q = 2. * at - d;
    let p = c.place(q, side * c.layout_sign(q), 0.);
    Frame { dx: -p.dx, dz: -p.dz, yaw: p.yaw + PI, pitch: -p.pitch, roll: -p.roll, warp: p.warp.back(), ..p }
}
pub fn turned_sign(c: &Course, turn: Option<[f64; 2]>, d: f64) -> f64 {
    c.layout_sign(turn.map_or(d, |[at, _]| 2. * at - d))
}
/// Collects the parts of one chunk and turns them into a `Model`. Every
/// method takes `&self`, so closures can share a batch. One thread fills
/// it; build chunks in parallel with a batch each.
pub struct Batch {
    pub course: Arc<Course>,
    pub kit: Arc<Surfaces>,
    pub name: &'static str,
    /// Where the batch sees the line turned by half a circle, and the lateral
    /// place of the axis there. See `Hall::turn`.
    turn: Option<[f64; 2]>,
    /// The face where the train stops, for a station on the reference course
    /// seen from the lane beside it.
    pub far: Option<Face>,
    /// Distances along an axis of the map instead of the line. Sides then keep
    /// their sign, whichever way the train runs.
    axis: Cell<Option<fn(f64) -> Frame>>,
    frame: Cell<(f64, Frame)>,
    lift: Cell<Option<Lift>>,
    /// Index into `collections` by shape and material.
    index: RefCell<KeyMap<(usize, Mat), usize>>,
    collections: RefCell<Vec<Collection>>,
    meshes: RefCell<Vec<(Mat, Geometry)>>,
    signs: RefCell<Vec<Mat>>,
    /// Draws added whole. They come first, as children the web adds to the
    /// group before `finish` do.
    model: RefCell<Model>,
    /// Upright boxes placed by `box_`, when a station asks for them.
    pub boxes: RefCell<Option<Vec<BoxCall>>>,
    /// Columns of a roof that things can hang on: distance, lateral place, half
    /// the depth and the floor. See `props::placing::platform`.
    pub uprights: RefCell<Vec<[f64; 4]>>,
    /// Cameras that wait for the roof: distance, lateral place, the side away from the edge,
    /// the way they look, the floor and the roof. See `platform::overhead`.
    pub hung: RefCell<Vec<[f64; 6]>>,
    /// Every column that `platform::Columns` had, in the order of `uprights`.
    pub shafts: RefCell<Vec<[f64; 4]>>,
    /// Lights placed so far, where a floor is going to mirror them.
    pub lamps: RefCell<Option<Vec<Lamp>>>,
    /// The same in the world with their areas, where they are to light people.
    pub fittings: RefCell<Option<Vec<[f64; 4]>>>,
    /// Ballast laid so far, to find where two roads share it.
    pub(super) beds: RefCell<Vec<super::ballast::Bed>>,
    /// The ties of the roads of Line 1, by the bits of the distance: the roads of a section lay theirs at the
    /// same ones. See `way::known_ties`.
    pub(super) ties: RefCell<std::collections::HashMap<u64, Arc<super::way::TieGroups>>>,
    /// `tie_tops`의 답. 한 토막의 선로마다 같은 침목을 본다.
    pub(super) tie_tops: RefCell<std::collections::HashMap<u64, Arc<[super::way::TieTop]>>>,
    /// `way::buried_roads`의 답. 침목마다 앞뒤의 침목들을 본다.
    pub(super) buried: RefCell<std::collections::HashMap<u64, Arc<[super::way::Buried]>>>,
    /// Trees of solid models, drawn together at the end.
    pub(super) stands: RefCell<Vec<super::avenue_trees::Stand>>,
    /// Where the stop displays of the trains on the other roads stand: distance,
    /// offset, and 1 for a train running with the distances or -1. The screens
    /// leave an opening around them.
    pub displays: Vec<[f64; 3]>,
    /// `onStreet` for this chunk, set by the tile that builds it.
    pub streets: Option<OnStreet>,
    /// The station of another line, drawn beside the one the player's train calls at
    /// (`other_lines::partners`). What both lines share is left to that one.
    pub part: bool,
    /// Ends of the section of track that it holds, for one that holds a section.
    pub section: Option<[f64; 2]>,
    /// The walls, once in full and once plain. See `in_forms`.
    forms: RefCell<Vec<Forms>>,
    /// The train whose signals stand beside this track, and where its course has the track.
    /// `None` where they are those of `course`.
    pub train: Option<(Arc<Course>, Home)>,
    /// Takes the plain wire fence. Where it is set the rest of this batch is thrown away: only
    /// the fences of another line are wanted. See `between_lines::drawn_apart`.
    pub wire: Option<Box<Batch>>,
    /// 옆 노선의 노반과 난간만 받는다. 있으면 이 배치의 나머지는 버린다. `between_lines::bedded_apart`를 보라.
    pub under: Option<Box<Batch>>,
    /// Doors for the other trains that call here.
    pub(super) gates: RefCell<Vec<super::gates::Gates>>,
    _building: crate::material::Building,
}
/// The arguments of one `box` call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxCall {
    pub key: Mat,
    pub d: f64,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub l: f64,
    pub ry: f64,
    pub rx: f64,
    pub rz: f64,
}

#[cfg(test)]
thread_local! {
    /// Every flat picture placed while a test listens: along, across, height, width, height of the picture and turn.
    pub static FACES: std::cell::RefCell<Option<Vec<(Mat, [f64; 6])>>> = const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
pub fn heard(key: Mat, face: [f64; 6]) {
    FACES.with_borrow_mut(|faces| {
        if let Some(faces) = faces {
            faces.push((key, face));
        }
    });
}
/// `Batch::grid_gap` at a place `far` metres from the origin along either axis.
fn grid_gap_at(far: f64) -> f64 {
    match far {
        // Seonghwan to Sinchang, and Namchuncheon.
        _ if far >= 65536. && !crate::material::WEB_LOOK => 0.03,
        _ if far >= 32768. => 0.015,
        _ if far >= 16384. && !crate::material::WEB_LOOK => 0.008,
        _ => 0.,
    }
}

#[allow(clippy::too_many_arguments)]
impl Batch {
    pub fn new(course: &Arc<Course>, kit: &Arc<Surfaces>, name: &'static str) -> Self {
        Self {
            course: course.clone(),
            kit: kit.clone(),
            name,
            turn: None,
            far: None,
            axis: Cell::default(),
            frame: Cell::new((f64::NAN, Frame::default())),
            lift: Cell::default(),
            index: RefCell::default(),
            collections: RefCell::default(),
            meshes: RefCell::default(),
            signs: RefCell::default(),
            model: RefCell::default(),
            boxes: RefCell::default(),
            uprights: RefCell::default(),
            shafts: RefCell::default(),
            hung: RefCell::default(),
            lamps: RefCell::default(),
            fittings: RefCell::default(),
            beds: RefCell::default(),
            ties: RefCell::default(),
            tie_tops: RefCell::default(),
            buried: RefCell::default(),
            stands: RefCell::default(),
            streets: None,
            part: false,
            section: None,
            forms: RefCell::default(),
            train: None,
            wire: None,
            under: None,
            displays: vec![],
            gates: RefCell::default(),
            _building: kit.build(),
        }
    }
    /// Turns distances and sides: `[distance, side]` as in `turned_frame`.
    pub fn turned(mut self, turn: Option<[f64; 2]>) -> Self {
        self.turn = turn;
        self
    }
    /// Draw a place of the map on an axis of its own.
    pub fn on_axis(&self, axis: fn(f64) -> Frame, draw: impl FnOnce()) {
        self.along(Some(axis), draw);
    }
    /// Draw something of the line in the middle of `on_axis`.
    pub fn on_line(&self, draw: impl FnOnce()) {
        self.along(None, draw);
    }
    fn along(&self, axis: Option<fn(f64) -> Frame>, draw: impl FnOnce()) {
        let known = self.frame.replace((f64::NAN, Frame::default()));
        let line = self.axis.replace(axis);
        draw();
        self.axis.set(line);
        self.frame.set(known);
    }
    /// Whether the train runs up the line. What is counted along a wall then begins at the
    /// far end, so that a place looks the same from both directions. The web does not do it.
    pub fn back(&self) -> bool {
        !crate::material::WEB_LOOK && self.course.dir < 0.
    }
    /// `course.layoutSign(d)` of the line as the batch sees it.
    pub fn layout_sign(&self, d: f64) -> f64 {
        if self.axis.get().is_some() {
            return 1.;
        }
        turned_sign(&self.course, self.turn, d)
    }
    /// Where Line 4 changes sides between `a` and `b`. Nothing may be drawn in
    /// one piece across it: it would swing over the road from hand to hand.
    fn side_change(&self, a: f64, b: f64) -> Option<f64> {
        if self.axis.get().is_some() || self.turn.is_some() {
            return None;
        }
        self.course.track.change_at.filter(|at| *at > a + 0.0001 && *at < b - 0.0001)
    }
    /// False where no tile has set `streets`.
    pub fn on_street(&self, x: f64, z: f64, gap: f64) -> bool {
        self.streets.as_ref().is_some_and(|near| near(x, z, gap))
    }
    pub fn own_sign(&self, key: Mat) {
        let mut signs = self.signs.borrow_mut();
        if !signs.contains(&key) {
            signs.push(key);
            self.kit.own_sign(key);
        }
    }
    pub fn frame(&self, d: f64) -> Frame {
        // Parts of one thing share their distance, so the last frame serves
        // most calls.
        let (at, last) = self.frame.get();
        if at == d {
            return last;
        }
        let mut p = self.axis.get().map_or_else(|| turned_frame(&self.course, self.turn, d), |axis| axis(d));
        if let Some((road, rise)) = self.lift.get() {
            p.y += rise(&self.course, road, d);
            p.roll = 0.;
        }
        self.frame.set((d, p));
        p
    }
    /// Draw something that lies level at its own height beside the track.
    pub fn raised(&self, lift: Lift, draw: impl FnOnce()) {
        let known = self.frame.take();
        self.frame.set((f64::NAN, Frame::default()));
        self.lift.set(Some(lift));
        draw();
        self.lift.set(None);
        self.frame.set(known);
    }
    /// Draw from now on at the height at which `other` draws.
    pub fn at_height_of(&self, other: &Self) {
        self.lift.set(other.lift.get());
        self.frame.set((f64::NAN, Frame::default()));
    }
    /// Whether the draw calls now belong to a road over the player's tunnel.
    pub fn above(&self) -> bool {
        self.lift.get().is_some_and(|lift| lift.0 != BESIDE)
    }
    /// Whether the draw calls now lie at a height of their own, which a batch made for a part does not know.
    pub fn lifted(&self) -> bool {
        self.lift.get().is_some()
    }
    /// `a`와 `b` 사이에서 배치를 선로의 중심선으로 옮기는가.
    fn warped(&self, a: f64, b: f64) -> bool {
        let on = |d: f64| self.turn.map_or(d, |[at, _]| 2. * at - d);
        self.axis.get().is_none() && self.course.warped(on(a), on(b))
    }
    pub fn coord(&self, d: f64, x: f64, y: f64) -> Vector3 {
        coord(&self.frame(d), x * self.layout_sign(d), y)
    }
    /// d = distance along track, x = right, y = railhead height.
    pub fn place<'a>(
        &self,
        shape: &Arc<Geometry>,
        material: Mat,
        d: f64,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        length: f64,
        color: impl Into<Shade<'a>>,
    ) {
        self.place_r(shape, material, d, x, y, w, h, length, color, 0., 0., 0.);
    }
    /// `place` with the angles `ry, rx, rz`.
    pub fn place_r<'a>(
        &self,
        shape: &Arc<Geometry>,
        material: Mat,
        d: f64,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        length: f64,
        color: impl Into<Shade<'a>>,
        ry: f64,
        rx: f64,
        rz: f64,
    ) {
        let p = self.frame(d);
        let side = self.layout_sign(d);
        let (x, ry, rz) = (x * side, ry * side, rz * side);
        let [x, w, ry] = if p.warp.moves() { self.fitted(d, x, w, length, ry) } else { [x, w, ry] };
        let q = *Quaternion::default().set_from_euler(Euler::ordered(rx, p.yaw + ry, rz, Order::YXZ));
        let m = *Matrix4::new().compose(v3(p.x - p.dz * x, p.y + y, p.z + p.dx * x), q, v3(w, h, length));
        self.add(shape, material, &m, color);
    }
    /// 배치를 옮기는 곳에서 상자 하나의 자리, 너비, 방향. 너른 것은 두 끝을 맞추고, 긴 것은 옮겨 가는 비탈을 따라 돌린다.
    fn fitted(&self, d: f64, x: f64, w: f64, length: f64, ry: f64) -> [f64; 3] {
        /// 이보다 좁은 물건은 모양 그대로 옮긴다.
        const WIDE: f64 = 2.5;
        let p = self.frame(d);
        let across = js::abs(js::sin(ry));
        if across > 0.02 {
            // 선로와 나란한 글자 면은 그 판의 몸통과 함께 돌린다. 따로 돌리면 한쪽이 몸통 속에 묻힌다.
            return [p.onto(x), w, if across > 0.98 { ry - self.slant(d, x, w) } else { ry }];
        }
        let (at, w) = if w > WIDE {
            let (left, right) = (p.onto(x - w / 2.), p.onto(x + w / 2.));
            ((left + right) / 2., right - left)
        } else {
            (p.onto(x), w)
        };
        [at, w, ry - self.slant(d, x, length)]
    }
    /// `x`에 놓인 길이 `length`의 물건이 옮겨 가는 비탈을 따라 도는 각.
    fn slant(&self, d: f64, x: f64, length: f64) -> f64 {
        /// 이보다 짧은 물건은 돌리지 않아도 표가 나지 않는다.
        const SHORT: f64 = 0.4;
        if length < SHORT {
            return 0.;
        }
        let [back, ahead] = [-0.5, 0.5].map(|k| self.frame(d + k * length).onto(x));
        js::atan((ahead - back) / length)
    }
    pub fn add<'a>(&self, shape: &Arc<Geometry>, key: Mat, matrix: &Matrix4, color: impl Into<Shade<'a>>) {
        // Narrow tunnel columns and fence posts share the original finish.
        // Split the pier batch before looking up the instanced mesh.
        let e = &matrix.elements;
        let pier = key == Mat::COLUMN && self.course.line.code.starts_with('K') && js::hypot(&e[..3]) >= 0.8;
        let key = if pier { Mat::SEOUL_PIER } else { key };
        let instance = Instance::new(matrix, Color::of(color).to_array());
        let mut list = self.collections.borrow_mut();
        let at = *self.index.borrow_mut().entry((Arc::as_ptr(shape) as usize, key)).or_insert_with(|| {
            list.push(Collection { shape: shape.clone(), material: key, instances: vec![] });
            list.len() - 1
        });
        list[at].instances.push(instance);
    }
    /// Notes a column that stands clear of the stairs.
    pub fn upright(&self, d: f64, x: f64, r: f64, floor: f64) {
        self.uprights.borrow_mut().push([d, x, r, floor]);
    }
    /// `box(key, d, x, y, w, h, l, c)`. Pass `WHITE` for the default colour.
    pub fn box_<'a>(&self, key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, c: impl Into<Shade<'a>>) {
        // One picture of studs would be stretched over a wide pad. Lay whole
        // plates of about .3 m instead, level with the strips along the edge.
        if key == Mat::BUMPS && h < 0.05 {
            let plate = w / js::max(1., js::round(w / 0.3));
            let half = plate * js::max(1., js::round(l / 0.3)) / 2.;
            let line = [P(x - w / 2., y), P(x + w / 2., y)];
            return self.sweep_with(key, d - half, d + half, &line, c, plate, 3.2, Sweep { uv_origin: d - half, ..Sweep::default() });
        }
        self.box_r(key, d, x, y, w, h, l, c, 0., 0., 0.);
    }
    /// `box` with the angles `ry, rx, rz`.
    pub fn box_r<'a>(&self, key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, c: impl Into<Shade<'a>>, ry: f64, rx: f64, rz: f64) {
        let c = Color::of(c);
        // 옆 선로의 콘크리트 침목도 본선과 같은 꼴이다. 네모난 상자로 놓던 것을 여기서 한 번에 바꾼다.
        let sleeper = !crate::material::WEB_LOOK && key == Mat::SLEEPER && h == 0.18 && js::abs(w - 2.47) < 0.03;
        let shape = if sleeper { super::ballast::concrete_tie() } else { &UNITS.unit_box };
        self.place_r(shape, key, d, x, y, w, h, l, c, ry, rx, rz);
        if h < 0.16 && ry == 0. && rx == 0. && rz == 0. {
            self.light(key, c, Lamp { d, x, y: y - h / 2., w, l });
        }
        if let Some(list) = &mut *self.boxes.borrow_mut() {
            list.push(BoxCall { key, d, x, y, w, h, l, ry, rx, rz });
        }
    }
    fn light(&self, key: Mat, c: Color, lamp: Lamp) {
        if let Some(list) = &mut *self.fittings.borrow_mut()
            && (luminous(key, c) || key == super::platform_finish::CANOPY_LAMP)
            && js::min(lamp.w, lamp.l) >= 0.03
        {
            let n = js::ceil(lamp.l / 2.);
            let x = lamp.x * self.layout_sign(lamp.d);
            list.extend(js::range(0., n).map(|i| {
                let p = self.frame(lamp.d + ((i + 0.5) / n - 0.5) * lamp.l);
                let x = p.onto(x);
                [p.x - p.dz * x, p.y + lamp.y, p.z + p.dx * x, lamp.w * lamp.l / n]
            }));
        }
        if let Some(list) = &mut *self.lamps.borrow_mut()
            && luminous(key, c)
        {
            list.push(lamp);
        }
    }
    /// `block` of another shape.
    pub fn solid<'a>(
        &self,
        shape: &Arc<Geometry>,
        key: Mat,
        x: f64,
        y: f64,
        z: f64,
        w: f64,
        h: f64,
        l: f64,
        c: impl Into<Shade<'a>>,
        yaw: f64,
    ) {
        // The shared helper object of the web keeps the order of `place`.
        let q = *Quaternion::default().set_from_euler(Euler::ordered(0., yaw, 0., Order::YXZ));
        self.add(shape, key, Matrix4::new().compose(v3(x, y, z), q, v3(w, h, l)), c);
    }
    /// World coordinates, turned by `yaw` about the vertical.
    pub fn block<'a>(&self, key: Mat, x: f64, y: f64, z: f64, w: f64, h: f64, l: f64, c: impl Into<Shade<'a>>, yaw: f64) {
        self.solid(&UNITS.unit_box, key, x, y, z, w, h, l, c, yaw);
    }
    pub fn pole<'a>(&self, key: Mat, d: f64, x: f64, y: f64, r: f64, h: f64, c: impl Into<Shade<'a>>) {
        let c = Color::of(c);
        self.place(if r > 0.16 { &UNITS.pillar } else { &UNITS.tube }, key, d, x, y, r * 2., h, r * 2., c);
        if h < 0.16 {
            self.light(key, c, Lamp { d, x, y: y - h / 2., w: r * 1.8, l: r * 1.8 });
        }
    }
    pub fn octagon<'a>(&self, key: Mat, d: f64, x: f64, y: f64, r: f64, h: f64, c: impl Into<Shade<'a>>) {
        self.place(&UNITS.octagon, key, d, x, y, r * 2., h, r * 2., c);
    }
    pub fn hoop<'a>(&self, key: Mat, d: f64, x: f64, y: f64, r: f64, h: f64, c: impl Into<Shade<'a>>) {
        self.place(&UNITS.hoop, key, d, x, y, r * 2., h, r * 2., c);
    }
    pub fn face<'a>(&self, key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, yaw: f64, c: impl Into<Shade<'a>>, rx: f64) {
        #[cfg(test)]
        heard(key, [d, x, y, w, h, yaw]);
        self.place_r(&UNITS.plane, key, d, x, y, w, h, 1., c, yaw, rx, 0.);
    }
    /// 배치의 `x`에서 땅 위의 거리로 `out`만큼 떨어진 자리의 배치 좌표. 승강장이 좁아지거나 넓어진 곳에서도 기둥이나 판의
    /// 폭은 그대로이므로, 거기 붙는 글자 면은 배치의 거리로 놓으면 몸통에 묻힌다.
    pub fn beside(&self, d: f64, x: f64, out: f64) -> f64 {
        let (p, side) = (self.frame(d), self.layout_sign(d));
        p.flat(p.onto(x * side) + out * side) * side
    }
    /// What a picture needs beyond its gap of some millimetres to stay before its
    /// board. From 2^15 m the f32 grid of the places is 3.9 mm, and 7.8 mm from
    /// 2^16 m, so either may land behind the other, as at Asin, Yongmun, Cheonan,
    /// Namchuncheon or Dongducheon. From 2^14 m it is 2 mm, and moving the corners to the eye
    /// rounds several times over: the board of Singiloncheon hid a tenth of its picture.
    pub fn grid_gap(&self, d: f64) -> f64 {
        let p = self.frame(d);
        grid_gap_at(js::max(js::abs(p.x), js::abs(p.z)))
    }
    /// 판에서 몇 mm만 띄운 글자 면에 더할 `grid_gap`. 웹의 모습은 그대로 둔다.
    pub fn print_gap(&self, d: f64) -> f64 {
        if crate::material::WEB_LOOK { 0. } else { self.grid_gap(d) }
    }
    /// Face mounted on an object at `d`, raised along its own normal by `out`.
    /// Offsetting `d` instead sinks the face into its board on the inside of
    /// a curve.
    pub fn plate<'a>(&self, key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, yaw: f64, out: f64, c: impl Into<Shade<'a>>) {
        #[cfg(test)]
        heard(key, [d, x, y, w, h, yaw]);
        let p = self.frame(d);
        let side = self.layout_sign(d);
        let slant = if p.warp.moves() && js::abs(js::sin(yaw)) > 0.98 { self.slant(d, x * side, w) } else { 0. };
        let (x, turn) = (p.onto(x * side), p.yaw + yaw * side - slant);
        let at = v3(p.x - p.dz * x + js::sin(turn) * out, p.y + y, p.z + p.dx * x + js::cos(turn) * out);
        let q = *Quaternion::default().set_from_euler(Euler::ordered(0., turn, 0., Order::YXZ));
        self.add(&UNITS.plane, key, Matrix4::new().compose(at, q, v3(w, h, 1.)), c);
    }
    /// Print bent round a column of radius `r`. The arc is `r × WRAP_ANGLE` long.
    pub fn wrap<'a>(&self, key: Mat, d: f64, x: f64, y: f64, r: f64, h: f64, yaw: f64, c: impl Into<Shade<'a>>) {
        self.place_r(&UNITS.wrap, key, d, x, y, r * 2., h, r * 2., c, yaw, 0., 0.);
    }
    /// Round when `width` is 0, else a flat bar.
    pub fn rod<'a>(&self, key: Mat, a: Vector3, b: Vector3, r: f64, color: impl Into<Shade<'a>>, width: f64) {
        let mut axis = *b.clone().sub(a);
        let len = axis.length();
        if len < 0.00001 {
            return;
        }
        let q = *Quaternion::default().set_from_unit_vectors(v3(0., 1., 0.), *axis.normalize());
        let middle = *a.clone().add(b).multiply_scalar(0.5);
        let flat = js::truthy(width);
        let m = *Matrix4::new().compose(middle, q, v3(if flat { width } else { 2. * r }, len, 2. * r));
        self.add(if flat { &UNITS.unit_box } else { &UNITS.tube }, key, &m, color);
    }
    pub fn pipe<'a>(&self, key: Mat, start: f64, end: f64, x: f64, y: f64, r: f64, color: impl Into<Shade<'a>>) {
        let shade = color.into();
        let ends = [Some(start), self.side_change(js::min(start, end), js::max(start, end)), Some(end)];
        let mut ends = ends.into_iter().flatten();
        let mut a = ends.next().unwrap();
        for b in ends {
            let x = x * self.layout_sign((a + b) / 2.);
            // 선로를 따라 옮겨 가는 곳에서는 짧게 이어 붙인다.
            let parts = if self.warped(a, b) { js::ceil(js::abs(b - a) / WARP_STEP) } else { 1. };
            for i in js::range(0., parts) {
                let [from, to] = [i, i + 1.].map(|k| coord(&self.frame(a + (b - a) * k / parts), x, y));
                self.rod(key, from, to, r, shade, 0.);
            }
            a = b;
        }
    }
    /// World-space corners in perimeter order, with U along AB and V along AD.
    pub fn quad<'a>(&self, key: Mat, a: Vector3, b: Vector3, c: Vector3, d: Vector3, color: impl Into<Shade<'a>>, tile: f64) {
        let rgb = Color::of(color);
        let u = a.distance_to(b) / tile;
        let v = a.distance_to(d) / tile;
        self.mesh(key, |g| {
            let i = g.vertices.len() as u32;
            for (p, uv) in [(a, [0., 0.]), (b, [u, 0.]), (c, [u, v]), (d, [0., v])] {
                g.vertices.push(Vertex::at([p.x, p.y, p.z], uv).with_color(rgb.to_array()));
            }
            g.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        });
    }
    /// A `quad` on a floor, turned face up whichever way round its corners go.
    /// Floors are drawn from above only.
    pub fn floor_quad<'a>(&self, key: Mat, [p, q, r, s]: [Vector3; 4], color: impl Into<Shade<'a>>, tile: f64) {
        let up = (q.z - p.z) * (s.x - p.x) - (q.x - p.x) * (s.z - p.z);
        let [p, q, r, s] = if up < 0. { [q, p, s, r] } else { [p, q, r, s] };
        self.quad(key, p, q, r, s, color, tile);
    }
    /// `quad` with its own place on the picture for every corner, so that a
    /// pattern runs on across neighbouring quads.
    pub fn quad_uv<'a>(&self, key: Mat, corners: [(Vector3, [f64; 2]); 4], color: impl Into<Shade<'a>>) {
        let rgb = Color::of(color);
        self.mesh(key, |g| {
            let i = g.vertices.len() as u32;
            for (p, uv) in corners {
                g.vertices.push(Vertex::at([p.x, p.y, p.z], uv).with_color(rgb.to_array()));
            }
            g.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        });
    }
    /// The mesh of a material, in the order of the first use.
    fn mesh(&self, key: Mat, change: impl FnOnce(&mut Geometry)) {
        let mut meshes = self.meshes.borrow_mut();
        let at = meshes.iter().position(|m| m.0 == key).unwrap_or_else(|| {
            meshes.push((key, Geometry { has: Has { normal: true, uv: true, color: true }, ..Geometry::default() }));
            meshes.len() - 1
        });
        change(&mut meshes[at].1);
    }
    /// Sweep a profile through a curve. UVs in metres keep texture detail
    /// constant. Web defaults: white, tile 1, step 3.2.
    pub fn sweep<'a>(&self, key: Mat, a: f64, b: f64, points: &[ProfilePoint], color: impl Into<Shade<'a>>, tile: f64, step: f64) {
        self.sweep_with(key, a, b, points, color, tile, step, Sweep::default());
    }
    pub fn sweep_with<'a>(
        &self,
        key: Mat,
        a: f64,
        b: f64,
        points: &[ProfilePoint],
        color: impl Into<Shade<'a>>,
        tile: f64,
        step: f64,
        o: Sweep,
    ) {
        if b <= a + 0.0001 {
            return;
        }
        // The order of the meshes follows the first call for a key.
        self.mesh(key, |_| ());
        let rgb = Color::of(color);
        if let Some(at) = self.side_change(a, b) {
            self.sweep_with(key, a, at, points, rgb, tile, step, o);
            self.sweep_with(key, at, b, points, rgb, tile, step, o);
            return;
        }
        let sign = self.layout_sign((a + b) / 2.);
        if (self.lamps.borrow().is_some() || self.fittings.borrow().is_some()) && o.shift.is_none() && o.stretch.is_none() && o.height.is_none() {
            let of = |i: usize| points.iter().map(move |p| p[i]);
            let (l, r, low) = (js::min_of(of(0)), js::max_of(of(0)), js::min_of(of(1)));
            if js::max_of(of(1)) - low < 0.16 {
                self.light(key, rgb, Lamp { d: (a + b) / 2., x: (l + r) / 2., y: low, w: r - l, l: b - a });
            }
        }
        // Far along a line 32-bit coordinates are as coarse as the joints of
        // tiles, which then fray. Whole repeats are left out of the count.
        let whole = tile * 40.;
        let origin = match () {
            _ if crate::material::WEB_LOOK || o.uv_origin != 0. => o.uv_origin,
            // From the other end of the line, where the trains down it begin to count.
            _ if o.back => self.course.length - js::floor((self.course.length - b) / whole) * whole,
            _ => js::floor(a / whole) * whole,
        };
        let way = if o.back { -1. } else { 1. };
        let step = if self.warped(a, b) { js::min(step, WARP_STEP) } else { step };
        let parts = ((b - a) / step).ceil();
        let span = points.len();
        let mut diffs = vec![0.; span];
        for j in 1..span {
            diffs[j] = diffs[j - 1] + js::hypot(&[points[j][0] - points[j - 1][0], points[j][1] - points[j - 1][1]]);
        }
        // Stones and concrete keep their size however wide the sheet grows. Its texture
        // is counted in metres to the side, so that sheets beside each other agree.
        let level = points.iter().all(|p| js::abs(p[1] - points[0][1]) < 0.8);
        let spread = !crate::material::WEB_LOOK && o.stretch.is_some() && level && (key == super::ballast::BALLAST || key == super::ballast::SHOULDER || key == Mat::STONE || key == Mat::CEMENT || key == super::rail_ground::RAIL_BANK || key == super::loop_bed::DRY_SOIL);
        let run: Vec<f64> = if spread { points.iter().map(|p| p[0] - points[0][0]).collect() } else { vec![] };
        let rings = parts as usize + 1;
        let mut out = Vec::with_capacity(rings * span);
        for i in 0..rings {
            let d = a + (b - a) * i as f64 / parts;
            let p = self.frame(d);
            let offset = o.shift.map_or(0., |f| f(d));
            let width = o.stretch.map_or(1., |f| f(d));
            let (sine, cosine) = if o.banked { js::sin_cos(p.roll) } else { (0., 1.) };
            let lean = o.skew.map_or(0., |f| f(d));
            let middle = if lean == 0. { 0. } else { p.onto(offset * sign) };
            for j in 0..span {
                let [xx, h, k] = points[j];
                let xx = o.cut.map_or(xx, |f| f(d, xx));
                let y = o.height.map_or(h, |f| f(d, xx, h));
                let x = (xx * width * cosine + offset) * sign - y * sine;
                let brightness = k * o.lum.map_or(1., |f| f(d, x, y));
                let right = if o.rigid { p.onto(offset * sign) + x - offset * sign } else { p.onto(x) };
                let at = [p.x - p.dz * right, p.y + y * cosine + xx * sign * sine, p.z + p.dx * right];
                let u = if spread { points[0][0] * width + offset + run[j] * width.abs() } else { diffs[j] + o.u_start };
                // 이 점에서 그 선로에 내린 수선이 닿는 거리의 무늬를 읽는다.
                let foot = if lean == 0. { d } else { d + (right - middle) * sign * lean / (1. + lean * lean) };
                let uv = [u / tile, way * (foot - origin) / tile];
                out.push(Vertex::at(at, uv).with_color([rgb.r * brightness, rgb.g * brightness, rgb.b * brightness]));
            }
        }
        let mut kept = vec![];
        if let Some(bore) = super::byeongjeom_dive::Hollow::near(self, key, [a, b]) {
            let mut whole = vec![true; rings * span];
            for i in 1..rings {
                for j in 1..span {
                    let index = i * span + j;
                    let corners = [index - span - 1, index - span, index - 1, index].map(|v| out[v]);
                    if let Some(rest) = bore.cut(&corners) {
                        whole[index] = false;
                        kept.push(rest);
                    }
                }
            }
            if !kept.is_empty() {
                self.mesh(key, |g| {
                    let first = g.vertices.len() as u32;
                    g.vertices.append(&mut out);
                    for index in (span..rings * span).filter(|v| v % span > 0 && whole[*v]) {
                        let quad = [index - span - 1, index - span, index, index - span - 1, index, index - 1];
                        g.indices.extend(quad.map(|v| first + v as u32));
                    }
                    for (mut vertices, indices) in kept {
                        let first = g.vertices.len() as u32;
                        g.vertices.append(&mut vertices);
                        g.indices.extend(indices.into_iter().map(|v| first + v));
                    }
                });
                return;
            }
        }
        self.mesh(key, |g| {
            let first = g.vertices.len();
            g.vertices.append(&mut out);
            // Vertical winding also works for the inside of arches with DoubleSide.
            for i in 1..rings {
                for j in 1..span {
                    let index = first + i * span + j;
                    let quad = [index - span - 1, index - span, index, index - span - 1, index, index - 1];
                    g.indices.extend(quad.map(|v| v as u32));
                }
            }
        });
    }
    /// Add a finished draw, such as `group.add(mesh)` of the web. For one
    /// the web adds after `finish`, push it to the returned model.
    pub fn push(&self, draw: Draw) {
        self.model.borrow_mut().push(draw);
    }
    /// Parts seen only within a distance of a point (`LOD`).
    pub fn push_within(&self, mut draw: Draw, range: Range) {
        draw.range = Some(range);
        self.push(draw);
    }
    /// `b.group.add(other.finish().group)`.
    pub fn append(&self, other: Model) {
        self.model.borrow_mut().append(0, other);
    }
    /// Whether nothing drawn so far reaches into a space beside the wall `x`:
    /// `half` metres to both sides of `d`, from `near` to `far` in front of the
    /// wall on its side `s`, between the heights `low` and `high`.
    pub fn clear(&self, d: f64, x: f64, s: f64, half: f64, [near, far]: [f64; 2], [low, high]: [f64; 2]) -> bool {
        let p = self.frame(d);
        let k = self.layout_sign(d);
        // Along the wall, out from it and up.
        let axis = |q: Vector3, i: usize| {
            let (u, v) = (q.x - p.x, q.z - p.z);
            match i {
                0 => u * p.dx + v * p.dz,
                1 => ((v * p.dx - u * p.dz) * k - x) * s,
                _ => q.y - p.y,
            }
        };
        let (from, to) = ([-half, near, low], [half, far, high]);
        // 거의 모두 첫 축에서 갈리므로 나머지 축은 물을 때만 셈한다.
        let outside = |corners: &[Vector3]| (0..3).any(|i| corners.iter().all(|c| axis(*c, i) <= from[i]) || corners.iter().all(|c| axis(*c, i) >= to[i]));
        let empty = |shape: &Geometry, at: Option<&Instance>| {
            let shape = &*shape.whole();
            let point = |v: &Vertex| {
                let [a, b, c] = v.position;
                let q = at.map_or([a, b, c], |i| std::array::from_fn(|r| i.columns[0][r] * a + i.columns[1][r] * b + i.columns[2][r] * c + i.columns[3][r]));
                v3(q[0] as f64, q[1] as f64, q[2] as f64)
            };
            // A shape that lies outside as a whole needs no closer look.
            if at.is_some() && outside(&shape.vertices.iter().map(point).collect::<Vec<_>>()) {
                return true;
            }
            if shape.indices.is_empty() {
                return shape.vertices.chunks_exact(3).all(|t| outside(&[point(&t[0]), point(&t[1]), point(&t[2])]));
            }
            shape.indices.chunks_exact(3).all(|t| outside(&[0, 1, 2].map(|i| point(&shape.vertices[t[i] as usize]))))
        };
        // Far instances are left out by their place alone.
        let close = |i: &Instance| {
            let [a, b, c] = &i.columns[3];
            let long = |v: &[f32; 3]| js::hypot(&[v[0] as f64, v[1] as f64, v[2] as f64]);
            let q = v3(*a as f64, *b as f64, *c as f64);
            let at = [0, 1, 2].map(|i| axis(q, i));
            // 빗변은 한 변보다 짧지 않고, 세 열의 길이는 성분의 합보다 길지 않다. 1 cm는 반올림의 몫이다.
            let sum: f64 = i.columns[..3].iter().flatten().map(|v| js::abs(*v as f64)).sum();
            if at.iter().any(|v| js::abs(*v) > half + far + js::abs(low) + js::abs(high) + 2. * sum + 0.01) {
                return false;
            }
            js::hypot(&at) - half - far - js::abs(low) - js::abs(high) < 2. * (long(&i.columns[0]) + long(&i.columns[1]) + long(&i.columns[2]))
        };
        self.collections.borrow().iter().all(|c| c.instances.iter().filter(|i| close(i)).all(|i| empty(&c.shape, Some(i))))
            && self.meshes.borrow().iter().all(|(_, g)| empty(g, None))
            && self.model.borrow().draws.iter().all(|draw| match &draw.shape {
                Shape::Standard(g) if draw.instances.is_empty() => empty(g, None),
                Shape::Standard(g) => draw.instances.iter().all(|i| empty(g, Some(i))),
                Shape::Coach(_) => true,
            })
    }
    /// Whether anything so far has this material.
    pub fn uses(&self, key: Mat) -> bool {
        self.index.borrow().keys().any(|k| k.1 == key)
            || self.meshes.borrow().iter().any(|m| m.0 == key)
            || self.model.borrow().draws.iter().any(|d| d.material == key)
            || self.forms.borrow().iter().any(|f| f.parts[0].uses(key))
    }
    /// Builds something in full and once more with `true`, plain. All that has the same
    /// centre and edge is drawn together, one form at a time.
    pub fn in_forms(&self, center: Vector3, edge: f64, build: impl Fn(&Batch, bool)) {
        // Nothing is borrowed while it runs.
        let mut forms = self.forms.take();
        let at = forms.iter().position(|f| f.center == center && f.edge == edge).unwrap_or_else(|| {
            let parts = [(); 2].map(|_| Batch::new(&self.course, &self.kit, "Wall").turned(self.turn));
            forms.push(Forms { center, edge, parts });
            forms.len() - 1
        });
        for (part, plain) in forms[at].parts.iter().zip([false, true]) {
            part.axis.set(self.axis.get());
            part.frame.set((f64::NAN, Frame::default()));
            // The list of upright boxes takes the full form alone, in the order of the calls.
            if !plain {
                part.boxes.replace(self.boxes.take());
            }
            build(part, plain);
            if !plain {
                self.boxes.replace(part.boxes.take());
            }
        }
        self.forms.replace(forms);
    }
    /// Moves what has the shape and the material of a wall into both of its forms.
    fn share(&self, Forms { parts, .. }: &Forms) {
        self.meshes.borrow_mut().retain(|(key, from)| {
            let own = !parts.iter().any(|p| p.meshes.borrow().iter().any(|m| m.0 == *key));
            for part in parts.iter().filter(|_| !own) {
                part.mesh(*key, |g| {
                    let first = g.vertices.len() as u32;
                    g.vertices.extend(from.vertices.iter().cloned());
                    g.indices.extend(from.indices.iter().map(|i| i + first));
                });
            }
            own
        });
        self.collections.borrow_mut().retain(|from| {
            let same = |c: &Collection| c.material == from.material && Arc::ptr_eq(&c.shape, &from.shape);
            let own = !parts.iter().any(|p| p.collections.borrow().iter().any(same));
            for part in parts.iter().filter(|_| !own) {
                let mut list = part.collections.borrow_mut();
                let instances = from.instances.iter().cloned();
                match list.iter().position(same) {
                    Some(at) => list[at].instances.extend(instances),
                    None => list.push(Collection { shape: from.shape.clone(), material: from.material, instances: instances.collect() }),
                }
            }
            own
        });
    }
    /// The triangles drawn so far that come near one of these places, `reach` metres to its
    /// sides, below it and above it. Without what is only seen from afar, and the shadows.
    pub fn around(&self, places: &[[f64; 3]], reach: [f64; 3]) -> Vec<(Mat, [[f64; 3]; 3])> {
        use super::props::placing::platform::overhead::touches;
        let [wide, low, high] = reach;
        // Most of a station is below all of the places: rails, floors, seats and doors.
        let level = |up: f64| places.iter().map(|p| p[1] * up).fold(f64::NEG_INFINITY, js::max) * up;
        let (bottom, top) = (level(-1.) - low, level(1.) + high);
        let mut out = vec![];
        let long = |g: &Geometry| g.vertices.iter().map(|v| js::hypot(&v.position.map(f64::from))).fold(0., js::max);
        // `long` is that of the shape, which its instances share.
        let mut take = |key: Mat, g: &Geometry, instance: Option<(&Instance, f64)>| {
            if let Some((i, long)) = instance {
                let far = long * i.columns[..3].iter().map(|c| js::hypot(&c.map(f64::from))).sum::<f64>();
                let at = i.columns[3].map(f64::from);
                let beside = |p: &[f64; 3], k: usize| js::abs(p[k] - at[k]) < far + wide;
                let level = |p: &[f64; 3]| at[1] + far > p[1] - low && at[1] - far < p[1] + high;
                if !places.iter().any(|p| level(p) && beside(p, 0) && beside(p, 2)) {
                    return;
                }
            }
            let instance = instance.map(|(i, _)| i);
            let point = |n: usize| {
                let p = g.vertices[n].position.map(f64::from);
                instance.map_or(p, |i| {
                    let c = i.columns.map(|c| c.map(f64::from));
                    std::array::from_fn(|k| c[0][k] * p[0] + c[1][k] * p[1] + c[2][k] * p[2] + c[3][k])
                })
            };
            let count = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() };
            for n in 0..count / 3 {
                let corner = |k: usize| g.indices.get(3 * n + k).map_or(3 * n + k, |i| *i as usize);
                if instance.is_none() {
                    let y = [0, 1, 2].map(|k| f64::from(g.vertices[corner(k)].position[1]));
                    if y.iter().all(|y| *y < bottom) || y.iter().all(|y| *y > top) {
                        continue;
                    }
                }
                let t: [[f64; 3]; 3] = std::array::from_fn(|k| point(corner(k)));
                if places.iter().any(|p| touches(&t, *p, reach)) {
                    out.push((key, t));
                }
            }
        };
        for c in self.collections.borrow().iter().filter(|c| c.material != Mat::SHADOW) {
            let long = long(&c.shape);
            c.instances.iter().for_each(|i| take(c.material, &c.shape, Some((i, long))));
        }
        for (key, g) in self.meshes.borrow().iter().filter(|m| m.0 != Mat::SHADOW) {
            take(*key, g, None);
        }
        for draw in &self.model.borrow().draws {
            let near = draw.visible && draw.range.as_ref().is_none_or(|r| r.near == 0.);
            let Shape::Standard(g) = &draw.shape else { continue };
            if !near || draw.material == Mat::SHADOW || draw.topology != crate::model::Topology::Triangles {
                continue;
            }
            if draw.instances.is_empty() {
                take(draw.material, g, None);
            }
            let long = if draw.instances.is_empty() { 0. } else { long(g) };
            draw.instances.iter().for_each(|i| take(draw.material, g, Some((i, long))));
        }
        out
    }
    /// The buffers for the renderer. Shadows follow the web rules.
    pub fn finish(self) -> Model {
        let forms = self.forms.take();
        // Two centres would switch at different places.
        if let ([only], true) = (&forms[..], SHARE && self.section.is_some()) {
            self.share(only);
        }
        let mut out = self.model.into_inner();
        for c in self.collections.into_inner() {
            let material = self.kit.material(c.material);
            let mut draw = Draw::instanced(&c.shape, c.material, c.instances);
            draw.receive_shadow = material.lighting == crate::material::Lighting::Standard;
            draw.cast_shadow = draw.receive_shadow && !material.transparent;
            super::props::road_cars::street::banded(draw).into_iter().for_each(|d| {
                out.push(d);
            });
        }
        for (key, g) in self.meshes.into_inner() {
            self.kit.vertex_material(key);
            let mut draw = Draw::new(g.compute_vertex_normals().bound(), key);
            draw.vertex_colors = true;
            draw.receive_shadow = true;
            out.push(draw);
        }
        super::avenue_trees::plant(self.stands.into_inner(), &mut out);
        out.signs.extend(self.signs.into_inner());
        for Forms { center, edge, parts: [full, plain] } in forms {
            for (part, [near, far]) in [(full, [0., edge]), (plain, [edge, f64::INFINITY])] {
                let mut model = part.finish();
                super::props::road_cars::street::one_band(&mut model);
                for draw in &mut model.draws {
                    draw.range = Some(Range { center, near, far, hysteresis: 0. });
                }
                out.append(0, model);
            }
        }
        out
    }
}
/// `Batch.slide`: translate all of a gate's leaves along their local Z axes.
/// `moved` is the distance of the previous call.
pub fn slide(instances: &mut [Instance], moved: &mut f64, distance: f64) -> bool {
    let delta = distance - *moved;
    if delta.abs() < 0.00001 {
        return false;
    }
    *moved = distance;
    for i in instances {
        let z = i.columns[2].map(|v| v as f64);
        let k = delta / js::hypot(&[z[0], z[2]]);
        for axis in [0, 2] {
            i.columns[3][axis] = (i.columns[3][axis] as f64 - k * z[axis]) as f32;
        }
    }
    true
}
/// For every flat print among the leaves of a gate, the Z axis of the nearest
/// box, which runs along the track. Empty for everything else.
pub fn track_ways(model: &Model) -> Vec<Vec<[f64; 2]>> {
    let flat = |d: &Draw| matches!(&d.shape, Shape::Standard(g) if Arc::ptr_eq(g, &UNITS.plane));
    let at = |i: &Instance| [i.columns[3][0] as f64, i.columns[3][1] as f64, i.columns[3][2] as f64];
    let boxes = |d: &Draw| matches!(&d.shape, Shape::Standard(g) if Arc::ptr_eq(g, &UNITS.unit_box));
    let solid: Vec<_> = model.draws.iter().filter(|d| boxes(d)).flat_map(|d| &d.instances).map(|i| (at(i), i.columns[2])).collect();
    let nearest = |p: [f64; 3]| {
        let far = |q: &[f64; 3]| (0..3).map(|k| (p[k] - q[k]) * (p[k] - q[k])).sum::<f64>();
        let z = solid.iter().min_by(|a, b| far(&a.0).total_cmp(&far(&b.0))).map_or([0.; 3], |s| s.1);
        let long = js::hypot(&[z[0] as f64, z[2] as f64]);
        [z[0] as f64 / long, z[2] as f64 / long]
    };
    let ways = |d: &Draw| if flat(d) && !solid.is_empty() { d.instances.iter().map(|i| nearest(at(i))).collect() } else { vec![] };
    model.draws.iter().map(ways).collect()
}
/// `slide` along the given directions.
pub fn slide_along(instances: &mut [Instance], ways: &[[f64; 2]], moved: &mut f64, distance: f64) -> bool {
    let delta = distance - *moved;
    if delta.abs() < 0.00001 {
        return false;
    }
    *moved = distance;
    for (i, way) in instances.iter_mut().zip(ways) {
        for (axis, along) in [(0, way[0]), (2, way[1])] {
            i.columns[3][axis] = (i.columns[3][axis] as f64 - delta * along) as f32;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// A corner is rounded to the grid of its place, then twice more on its way to the eye. A board and its picture, 4 mm
    /// apart at the least, are both off by that much.
    #[test]
    fn pictures_stay_before_their_boards_far_from_the_origin() {
        if crate::material::WEB_LOOK {
            return;
        }
        for far in [16384., 25000., 32767., 32768., 65535., 65536., 100000.] {
            let grid = f64::from((far as f32).next_up() - far as f32);
            assert!(0.004 + grid_gap_at(far) > 4. * grid, "{far}: {grid}");
        }
        assert_eq!(grid_gap_at(9000.), 0.);
    }

    fn slow(b: &Batch, d: f64, x: f64, s: f64, half: f64, [near, far]: [f64; 2], [low, high]: [f64; 2]) -> bool {
        let p = b.frame(d);
        let k = b.layout_sign(d);
        // Along the wall, out from it and up.
        let local = |q: Vector3| {
            let (u, v) = (q.x - p.x, q.z - p.z);
            [u * p.dx + v * p.dz, ((v * p.dx - u * p.dz) * k - x) * s, q.y - p.y]
        };
        let (from, to) = ([-half, near, low], [half, far, high]);
        let outside = |corners: &[Vector3]| {
            let mut span = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
            for &c in corners {
                for (i, v) in local(c).into_iter().enumerate() {
                    span[0][i] = js::min(span[0][i], v);
                    span[1][i] = js::max(span[1][i], v);
                }
            }
            (0..3).any(|i| span[1][i] <= from[i] || span[0][i] >= to[i])
        };
        let empty = |shape: &Geometry, at: Option<&Instance>| {
            let shape = &*shape.whole();
            let point = |v: &Vertex| {
                let [a, b, c] = v.position;
                let q = at.map_or([a, b, c], |i| std::array::from_fn(|r| i.columns[0][r] * a + i.columns[1][r] * b + i.columns[2][r] * c + i.columns[3][r]));
                v3(q[0] as f64, q[1] as f64, q[2] as f64)
            };
            // A shape that lies outside as a whole needs no closer look.
            if at.is_some() && outside(&shape.vertices.iter().map(point).collect::<Vec<_>>()) {
                return true;
            }
            if shape.indices.is_empty() {
                return shape.vertices.chunks_exact(3).all(|t| outside(&[point(&t[0]), point(&t[1]), point(&t[2])]));
            }
            shape.indices.chunks_exact(3).all(|t| outside(&[0, 1, 2].map(|i| point(&shape.vertices[t[i] as usize]))))
        };
        // Far instances are left out by their place alone.
        let close = |i: &Instance| {
            let [a, b, c] = &i.columns[3];
            let long = |v: &[f32; 3]| js::hypot(&[v[0] as f64, v[1] as f64, v[2] as f64]);
            let at = local(v3(*a as f64, *b as f64, *c as f64));
            js::hypot(&at) - half - far - js::abs(low) - js::abs(high) < 2. * (long(&i.columns[0]) + long(&i.columns[1]) + long(&i.columns[2]))
        };
        b.collections.borrow().iter().all(|c| c.instances.iter().filter(|i| close(i)).all(|i| empty(&c.shape, Some(i))))
            && b.meshes.borrow().iter().all(|(_, g)| empty(g, None))
            && b.model.borrow().draws.iter().all(|draw| match &draw.shape {
                Shape::Standard(g) if draw.instances.is_empty() => empty(g, None),
                Shape::Standard(g) => draw.instances.iter().all(|i| empty(g, Some(i))),
                Shape::Coach(_) => true,
            })
    }
    /// 먼 것을 먼저 거른 답이 모든 축과 거리를 셈한 답과 같다.
    #[test]
    fn far_parts_are_passed_over_without_a_change() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K3", 5, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let d = c.stations[3].d;
        let rng = random(35.);
        let near = |r: f64| (rng.next() * 2. - 1.) * r;
        let mut seen = [0; 2];
        for round in 0..40 {
            let b = Batch::new(&c, &Arc::new(Surfaces::default()), "test");
            for _ in 0..30 {
                let size = [(); 3].map(|_| 0.05 + rng.next() * rng.next() * 4.);
                b.box_r(Mat::BASE, d + near(30.), near(8.), near(4.), size[0], size[1], size[2], 0xffffff, near(3.), near(1.), near(1.));
            }
            let (x, y) = (near(6.), near(3.));
            b.sweep(Mat::BASE, d - 20., d + near(15.), &[P(x, y), P(x + near(2.), y + near(2.))], 0xffffff, 1., 3.2);
            if round % 2 == 0 {
                let moved = b.collections.borrow()[0].instances.iter().take(9).cloned().collect();
                b.push(Draw::instanced(&UNITS.tube, Mat::BASE, moved));
            }
            for _ in 0..200 {
                let (d, x, s) = (d + near(24.), near(7.), if rng.next() < 0.5 { 1. } else { -1. });
                let (half, from, low) = (0.1 + rng.next(), near(0.5), near(2.));
                let ask = ([from, from + 0.1 + rng.next() * 2.], [low, low + 0.1 + rng.next() * 2.]);
                let clear = b.clear(d, x, s, half, ask.0, ask.1);
                assert_eq!(clear, slow(&b, d, x, s, half, ask.0, ask.1), "{round} {d} {x} {s} {half} {ask:?}");
                seen[usize::from(clear)] += 1;
            }
        }
        assert!(seen.iter().all(|n| *n > 200), "{seen:?}");
    }
}
