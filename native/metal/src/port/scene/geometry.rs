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
pub fn coord(p: &Frame, x: f64, y: f64) -> Vector3 {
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
    /// Width factor at a distance.
    pub stretch: Option<&'a dyn Fn(f64) -> f64>,
    pub uv_origin: f64,
    /// Counts the texture against the distances. See `Batch::back`.
    pub back: bool,
    /// Metres across the texture before the first point.
    pub u_start: f64,
    /// Height at (d, x, y), in place of the profile's.
    pub height: Option<&'a dyn Fn(f64, f64, f64) -> f64>,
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
    Frame { dx: -p.dx, dz: -p.dz, yaw: p.yaw + PI, pitch: -p.pitch, roll: -p.roll, ..p }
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
    /// Ballast laid so far, to find where two roads share it.
    pub(super) beds: RefCell<Vec<super::ballast::Bed>>,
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
            beds: RefCell::default(),
            streets: None,
            part: false,
            section: None,
            forms: RefCell::default(),
            train: None,
            displays: vec![],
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
    /// Whether the draw calls now belong to a road over the player's tunnel.
    pub fn above(&self) -> bool {
        self.lift.get().is_some_and(|lift| lift.0 != BESIDE)
    }
    /// Whether the draw calls now lie at a height of their own, which a batch made for a part does not know.
    pub fn lifted(&self) -> bool {
        self.lift.get().is_some()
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
        let q = *Quaternion::default().set_from_euler(Euler::ordered(rx, p.yaw + ry, rz, Order::YXZ));
        let m = *Matrix4::new().compose(v3(p.x - p.dz * x, p.y + y, p.z + p.dx * x), q, v3(w, h, length));
        self.add(shape, material, &m, color);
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
        self.place_r(&UNITS.unit_box, key, d, x, y, w, h, l, c, ry, rx, rz);
        if h < 0.16 && ry == 0. && rx == 0. && rz == 0. {
            self.light(key, c, Lamp { d, x, y: y - h / 2., w, l });
        }
        if let Some(list) = &mut *self.boxes.borrow_mut() {
            list.push(BoxCall { key, d, x, y, w, h, l, ry, rx, rz });
        }
    }
    fn light(&self, key: Mat, c: Color, lamp: Lamp) {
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
        self.place_r(&UNITS.plane, key, d, x, y, w, h, 1., c, yaw, rx, 0.);
    }
    /// Face mounted on an object at `d`, raised along its own normal by `out`.
    /// Offsetting `d` instead sinks the face into its board on the inside of
    /// a curve.
    pub fn plate<'a>(&self, key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, yaw: f64, out: f64, c: impl Into<Shade<'a>>) {
        let p = self.frame(d);
        let side = self.layout_sign(d);
        let (x, turn) = (x * side, p.yaw + yaw * side);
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
            self.rod(key, coord(&self.frame(a), x, y), coord(&self.frame(b), x, y), r, shade, 0.);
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
        if self.lamps.borrow().is_some() && o.shift.is_none() && o.stretch.is_none() && o.height.is_none() {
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
        let parts = ((b - a) / step).ceil();
        let span = points.len();
        let mut diffs = vec![0.; span];
        for j in 1..span {
            diffs[j] = diffs[j - 1] + js::hypot(&[points[j][0] - points[j - 1][0], points[j][1] - points[j - 1][1]]);
        }
        // Stones and concrete keep their size however wide the sheet grows. Its texture
        // is counted in metres to the side, so that sheets beside each other agree.
        let level = points.iter().all(|p| js::abs(p[1] - points[0][1]) < 0.8);
        let spread = !crate::material::WEB_LOOK && o.stretch.is_some() && level && (key == super::ballast::BALLAST || key == Mat::STONE || key == Mat::CEMENT);
        let run: Vec<f64> = if spread { points.iter().map(|p| p[0] - points[0][0]).collect() } else { vec![] };
        let rings = parts as usize + 1;
        let mut out = Vec::with_capacity(rings * span);
        for i in 0..rings {
            let d = a + (b - a) * i as f64 / parts;
            let p = self.frame(d);
            let offset = o.shift.map_or(0., |f| f(d));
            let width = o.stretch.map_or(1., |f| f(d));
            let (sine, cosine) = if o.banked { js::sin_cos(p.roll) } else { (0., 1.) };
            for j in 0..span {
                let [xx, h, k] = points[j];
                let y = o.height.map_or(h, |f| f(d, xx, h));
                let x = (xx * width * cosine + offset) * sign - y * sine;
                let brightness = k * o.lum.map_or(1., |f| f(d, x, y));
                let at = [p.x - p.dz * x, p.y + y * cosine + xx * sign * sine, p.z + p.dx * x];
                let u = if spread { points[0][0] * width + offset + run[j] * width.abs() } else { diffs[j] + o.u_start };
                let uv = [u / tile, way * (d - origin) / tile];
                out.push(Vertex::at(at, uv).with_color([rgb.r * brightness, rgb.g * brightness, rgb.b * brightness]));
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
            super::props::road_cars::banded(draw).into_iter().for_each(|d| {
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
        out.signs.extend(self.signs.into_inner());
        for Forms { center, edge, parts: [full, plain] } in forms {
            for (part, [near, far]) in [(full, [0., edge]), (plain, [edge, f64::INFINITY])] {
                let mut model = part.finish();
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
    use crate::oracle::{check, course, model};

    #[test]
    fn same_as_web() {
        let kit = Surfaces::open();
        let octahedron = Arc::new(OctahedronGeometry(0.4, 0));
        check("scene/geometry", |_, input| {
            let at = input["at"].num();
            let b = Batch::new(&course(input), &kit, "");
            let r = random(91.);
            for i in 0..60 {
                let i = i as f64;
                let d = at + i * 1.7;
                let x = (r.next() - 0.5) * 12.;
                let y = r.next() * 5.;
                let w = 0.2 + r.next();
                let (ry, rx, rz) = (r.next(), r.next() * 0.3, -r.next() * 0.2);
                b.box_r(Mat::STEEL, d, x, y, w, 0.3, 1.1, 0x8899aa, ry, rx, rz);
                b.pole(Mat::PAINT, d, x, y, 0.05 + r.next() * 0.3, 2.2, "#c84");
                b.face(Mat::LIGHT, d, x, y, 1., 2., 0.7, WHITE, 0.2);
                let w = 0.1 + r.next();
                let c = tint(0xffffff, r.next());
                b.block(Mat::COLUMN, i, y, -i, w, 3., 0.2, c, r.next());
                b.rod(Mat::CHROME, b.coord(d, x, y), b.coord(d + 2., -x, y + 1.), 0.04, 0x112233, 0.);
                b.rod(Mat::BASE, b.coord(d, x, 0.), b.coord(d, x, 3.), 0.05, 0xffffff, 0.3);
                b.pipe(Mat::RUBBER, d, d + 3., x, y, 0.02, WHITE);
                b.place(&octahedron, Mat::GRANITE, d, x, y, 1., 2., 3., rgb(0.1, 0.2, 0.3));
                let q = |d, y| b.coord(d, 0., y);
                b.quad(Mat::TILE, q(d, 0.), q(d + 1., 0.), q(d + 1., 1.), q(d, 1.), 0xddeeff, 1.27);
            }
            let profile = [P(-2., 0.), P3(-1., 0.4, 0.6), P3(1., 0.4, 0.8), P3(2., 0., 1.1)];
            b.sweep(Mat::CEMENT, at, at + 97., &profile, WHITE, 1., 3.2);
            b.sweep(Mat::CEMENT, at + 97., at + 97.00001, &profile, WHITE, 1., 3.2);
            let options = Sweep {
                shift: Some(&|d| js::sin(d * 0.02)),
                lum: Some(&|_, x, y| 1. - 0.01 * x.abs() - 0.02 * y),
                banked: true,
                stretch: Some(&|d| 1. + 0.001 * d),
                uv_origin: at,
                height: Some(&|d, x, y| y + 0.1 * js::cos(x + d)),
                ..Sweep::default()
            };
            b.sweep_with(Mat::RAIL_WEB, at, at + 60., &profile, 0x8a7766, 2.6, 1.5, options);
            model(&b.finish(), &kit)
        });
    }

    /// `cargo test -p seoul-port --release -- --ignored --nocapture cost`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_a_chunk() {
        let web = crate::oracle::web("scene/geometry");
        let course = course(&web["straight"]["input"]);
        let kit = Surfaces::open();
        let profile: Vec<_> = (0..12).map(|i| P(i as f64 * 0.3, (i % 3) as f64 * 0.1)).collect();
        let mut times = vec![];
        let (mut instances, mut vertices) = (0, 0);
        for round in 0..60 {
            let at = 900. + round as f64 * 60.;
            let start = std::time::Instant::now();
            let b = Batch::new(&course, &kit, "");
            // About what a chunk of open track holds: sleepers, fastenings,
            // posts and a dozen swept surfaces.
            for i in 0..5000 {
                let d = at + (i / 50) as f64 * 0.6;
                let key = [Mat::STEEL, Mat::BASE, Mat::RUBBER, Mat::SLEEPER][i % 4];
                b.box_(key, d, (i % 50) as f64 * 0.1, 0.1, 0.1, 0.2, 0.3, 0x8899aa);
            }
            for key in [Mat::CEMENT, Mat::STONE, Mat::BED, Mat::TILE] {
                for _ in 0..3 {
                    b.sweep(key, at, at + 60., &profile, WHITE, 1., 3.2);
                }
            }
            let model = b.finish();
            times.push(start.elapsed().as_secs_f64() * 1000.);
            instances = model.draws.iter().map(|d| d.instances.len()).sum();
            vertices = model
                .draws
                .iter()
                .filter(|d| d.instances.is_empty())
                .map(|d| if let crate::model::Shape::Standard(g) = &d.shape { g.vertices.len() } else { 0 })
                .sum();
        }
        times.sort_by(f64::total_cmp);
        println!("{instances} instances, {vertices} vertices: median {:.2} ms, worst {:.2} ms", times[30], times[59]);
    }
}
