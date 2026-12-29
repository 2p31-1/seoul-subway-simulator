//! src/train/geometry.ts. `CoachMesh` methods take `&self`: the web keeps the
//! mesh inside closures while also calling it directly. Callers pass every
//! JavaScript default explicitly.
use crate::geom::{Sphere, Vector3};
use crate::js;
use crate::model::{CoachGeometry, CoachVertex, Leaf, Wiper};
use std::cell::{Cell, RefCell};
use std::sync::LazyLock;

pub type V = [f64; 3];
pub type UV = [f64; 2];
pub type Rect = [f64; 4];
pub type Surface<'a> = &'a dyn Fn(f64, f64) -> V;

/// Roughness, metal, indirect illumination, texture. The web compares these
/// arrays by reference, and some have equal numbers, so the exported ones
/// carry an identity. Finishes local to one module have `id` 0 and land in the body.
#[derive(Clone, Copy, Debug)]
pub struct Finish {
    pub v: [f64; 4],
    pub id: u8,
}
impl PartialEq for Finish {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && (self.id != 0 || self.v == other.v)
    }
}
impl Finish {
    /// A finish declared outside this module.
    pub const fn new(v: [f64; 4]) -> Self {
        Self { v, id: 0 }
    }
}
macro_rules! finishes {
    ($($name:ident = $id:literal $v:expr;)+) => { $(pub const $name: Finish = Finish { v: $v, id: $id };)+ };
}
finishes! {
    PAINT = 1 [0.255, 0.13, 0.045, 1.];
    ALLOY = 2 [0.38, 0.58, 0.047, 2.];
    CHROME = 3 [0.19, 0.84, 0.065, 2.];
    TRIM = 4 [0.32, 0.52, 0.046, 2.];
    ENAMEL = 5 [0.49, 0.08, 0.045, 0.];
    RUBBER = 6 [0.69, 0.025, 0.035, 7.];
    WINDOW = 7 [0.085, 0.13, 0.018, 0.];
    LINING = 8 [0.355, 0.038, 0.69, 15.];
    GEL = 9 [0.3, 0.14, 0.52, 0.];
    RAIL = 10 [0.175, 0.84, 0.27, 2.];
    UPHOLSTERY = 11 [0.82, 0.02, 0.8, 3.];
    VINYL = 12 [0.35, 0.08, 0.67, 4.];
    PLANK = 13 [0.39, 0.035, 0.64, 5.];
    DESK = 14 [0.51, 0.08, 0.19, 6.];
    CONTROL = 15 [0.34, 0.075, 0.34, 7.];
    LIGHT = 16 [0.25, 0.025, 2.2, 0.];
    LED = 17 [0.22, 0.02, 7.5, 0.];
    DOOR_LAMP = 18 [0.22, 0.02, 1.5, 8.];
    LOOP = 19 [0.28, 0.11, 0.52, 9.];
    REAR_LAMP = 20 [0.22, 0.02, 1.5, 10.];
    STRAP = 21 [0.53, 0.03, 0.58, 9.];
    REVERSE_LOOP = 22 [0.28, 0.11, 0.52, 12.];
    REVERSE_STRAP = 23 [0.53, 0.03, 0.58, 12.];
    STICKER = 24 [0.5, 0.02, 0.54, 0.];
    MONITOR = 25 [0.31, 0.02, 1.5, 0.];
    BOARD = 26 [0.53, 0.025, 0.22, 0.];
    GLYPH = 27 [0.36, 0.33, 0.16, 0.];
    DARK_GLYPH = 28 [0.36, 0.33, 0.16, 6.];
    GLASS_NOTE = 29 [0.57, 0.02, 0.51, 11.];
    INK = 30 [0.51, 0.05, 0.10, 0.];
    PANE = 31 [0.09, 0.01, 0.01, 0.];
    FRIT = 32 [0.26, 0.015, 0.01, 13.];
    // Even frosted acrylic in its own colour.
    FROST = 33 [0.42, 0.015, 0.01, 16.];
}

pub const KINDS: [&str; 4] = ["body", "glass", "atlas", "screen"];
pub const TAU: f64 = js::PI * 2.;
pub const SIDES: [f64; 2] = [-1., 1.];
pub const WHITE: f64 = 0xffffff as f64;
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// The web's defaults are `lo = 0`, `hi = 1`.
pub fn clamp(n: f64, lo: f64, hi: f64) -> f64 {
    js::min(hi, js::max(lo, n))
}
pub fn along(a: V, b: V, t: f64) -> V {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}
fn minus(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(v: V) -> V {
    let n = js::or(js::hypot(&v), 1.);
    [v[0] / n, v[1] / n, v[2] / n]
}
pub fn side_at(x: f64) -> impl Fn(f64, f64) -> V + Copy {
    move |z, y| [x, y, z]
}
pub fn flat_at(z: f64) -> impl Fn(f64, f64) -> V + Copy {
    move |x, y| [x, y, z]
}
pub fn top_at(y: f64) -> impl Fn(f64, f64) -> V + Copy {
    move |x, z| [x, y, z]
}
pub fn tint(c: f64, f: f64) -> f64 {
    let c = js::to_int32(c);
    let part = |n: i32| js::to_int32(js::min(255., js::round((n & 255) as f64 * f)));
    (part(c >> 16) << 16 | part(c >> 8) << 8 | part(c)) as f64
}
/// `steps` is 5 by default.
pub fn rounded(x: f64, y: f64, w: f64, h: f64, r: f64, steps: f64) -> Vec<UV> {
    let mut out = vec![];
    let r = js::min(js::min(r, w / 2.), h / 2.);
    for i in 0..4 {
        let cx = x + (if i == 0 || i == 3 { 1. } else { -1. }) * (w / 2. - r);
        let cy = y + (if i < 2 { 1. } else { -1. }) * (h / 2. - r);
        let mut j = 0.;
        while j <= steps {
            let a = (i as f64 + j / steps) * js::PI / 2.;
            out.push([cx + r * js::cos(a), cy + r * js::sin(a)]);
            j += 1.;
        }
    }
    out
}

/// sRGB byte to linear light, as `Color.setHex`.
static LINEAR: LazyLock<[f64; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let c = i as f64 / 255.;
        if c < 0.04045 { c * 0.0773993808 } else { js::pow(c * 0.9478672986 + 0.0521327014, 2.4) }
    })
});
pub(crate) fn linear(c: f64) -> V {
    let c = js::to_int32(c);
    [c >> 16, c >> 8, c].map(|n| LINEAR[(n & 255) as usize])
}

/// The four draw calls of one shell, ready for the GPU.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CoachBuffers {
    pub body: CoachGeometry,
    pub glass: CoachGeometry,
    pub atlas: CoachGeometry,
    pub screen: CoachGeometry,
}
impl CoachBuffers {
    /// In the order of `KINDS`.
    pub fn parts(self) -> [CoachGeometry; 4] {
        [self.body, self.glass, self.atlas, self.screen]
    }
}
/// `BufferGeometry.computeBoundingSphere`: around the centre of the box.
pub(crate) fn sphere(vertices: &[CoachVertex]) -> Sphere {
    if vertices.is_empty() {
        return Sphere::default();
    }
    let points = || vertices.iter().map(|v| v.position.map(f64::from));
    let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in points() {
        for k in 0..3 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    let center = [0, 1, 2].map(|k| (min[k] + max[k]) * 0.5);
    let far = points().fold(0f64, |far, p| {
        let [x, y, z] = [0, 1, 2].map(|k| center[k] - p[k]);
        far.max(x * x + y * y + z * z)
    });
    Sphere { center: Vector3::new(center[0], center[1], center[2]), radius: far.sqrt() }
}

fn snorm(n: f64) -> i16 {
    js::round(n * 32767.) as i16
}
/// The attributes every corner of one face shares.
struct Skin {
    light: V,
    finish: [u8; 4],
    slide: [i16; 2],
    /// Set while drawing the switchable white emitters of the leading face.
    front: bool,
}
impl Skin {
    fn new(c: f64, f: Finish, slide: UV, front: bool) -> Self {
        let [rough, metal, glow, texture] = f.v;
        let finish = [rough * 255., metal * 255., glow * 32., texture].map(|n| js::round(n) as i32 as u8);
        // Emitters are told apart before rounding.
        let front = front && glow >= LIGHT.v[2] && texture == 0.;
        Self { light: linear(c), finish, slide: slide.map(snorm), front }
    }
    fn vertex(&self, v: V, n: V, uv: UV, k: f64) -> CoachVertex {
        let [r, g, b] = self.light.map(|c| c * k);
        let mut finish = self.finish;
        // Red and amber signals have very little green compared with a warm
        // incandescent headlamp. Test the ratio so vertex shading cancels out.
        if self.front && g > 0.42 * r {
            finish[3] = 14
        }
        let byte = |c: f64| js::round(clamp(c, 0., 1.) * 255.) as u8;
        CoachVertex {
            position: v.map(|x| x as f32),
            uv: uv.map(|x| x as f32),
            normal: [snorm(n[0]), snorm(n[1]), snorm(n[2]), 0],
            color: [byte(r), byte(g), byte(b), 255],
            finish,
            slide: self.slide,
        }
    }
}

/// 정점에 적히는 마감의 값. 그려진 면이 무엇으로 되어 있는지 가릴 때 쓴다.
pub(crate) fn finish_bytes(f: Finish) -> [u8; 4] {
    Skin::new(0., f, [0., 0.], false).finish
}

const BLANK_UV: UV = [0., 0.];
const CORNERS: [UV; 4] = [[0., 1.], [1., 1.], [1., 0.], [0., 0.]];
/// Blender mesh of one sitting position: vertices of seven numbers, triangles.
pub type CushionData = (&'static [i16], &'static [u16]);

/// Pack each shell into four draw calls. Door leaves carry a signed
/// displacement in local metres, evaluated on the GPU. No per-window or
/// per-strap Object3D.
pub struct CoachMesh {
    data: [RefCell<CoachGeometry>; 4],
    front: Cell<bool>,
    pub slide: Cell<UV>,
    pub detailed: bool,
    pub distant: bool,
    /// Whether this is the last car, which runs turned round.
    pub reversed: bool,
    /// For the web's subclass that overrides `quad` (`Railcar`): the finish
    /// used instead of the given one.
    pub surface: Cell<Option<fn(Finish) -> Finish>>,
    /// 안팎을 정한 삼각형의 끝.
    settled: Cell<usize>,
}
impl CoachMesh {
    /// The web's defaults are `true, false, false`.
    pub fn new(detailed: bool, distant: bool, reversed: bool) -> Self {
        Self { data: Default::default(), front: Cell::new(false), slide: Cell::new([0., 0.]), detailed, distant, reversed, surface: Cell::new(None), settled: Cell::new(0) }
    }
    /// 지난번에 안팎을 정한 뒤 그린 면 가운데 `test`를 지나는 것을 하늘 밑에 드러난 것으로 적는다.
    pub fn expose(&self, test: impl Fn([&CoachVertex; 3]) -> bool) {
        let CoachGeometry { vertices, indices, .. } = &mut *self.data[0].borrow_mut();
        for t in indices[self.settled.get()..].chunks_exact(3) {
            if test([0, 1, 2].map(|k| &vertices[t[k] as usize])) {
                t.iter().for_each(|i| vertices[*i as usize].expose());
            }
        }
        self.settled.set(indices.len());
    }
    /// 그 사이에 그린 것이 모두 바깥이다.
    pub fn outdoors(&self) {
        self.expose(|_| true)
    }
    /// 그 사이에 그린 것이 모두 차 안이다.
    pub fn indoors(&self) {
        self.settled.set(self.mark())
    }
    /// Only the leading face's white emitters are switchable. Tag this span
    /// while packing so cab lamps, red markers and print slots stay independent.
    pub fn front_lamps(&self, draw: impl FnOnce()) {
        self.front.set(true);
        draw();
        self.front.set(false);
    }
    /// A parked windscreen wiper which turns with its arm. `blade` is both
    /// ends of the rubber. What `draw` adds can be swept over the glass.
    pub fn wiper(&self, pivot: V, blade: [V; 2], draw: impl FnOnce()) {
        self.upright_wiper(&[[pivot, along(blade[0], blade[1], 0.5)]], blade, draw)
    }
    /// The same with two parallel links, each from its spindle to the blade,
    /// which then does not turn.
    pub fn upright_wiper(&self, links: &[[V; 2]], blade: [V; 2], draw: impl FnOnce()) {
        let from = self.data[0].borrow().vertices.len();
        draw();
        let mut body = self.data[0].borrow_mut();
        let vertices = from..body.vertices.len();
        body.wipers.push(Wiper { links: links.to_vec(), blade, vertices });
    }
    /// A door to the next car. What `draw` adds slides aside as a whole.
    pub fn leaf(&self, end: f64, slide: f64, draw: impl FnOnce()) {
        let count = || [0, 1].map(|k| self.data[k].borrow().vertices.len());
        let from = count();
        draw();
        for (k, (from, to)) in from.into_iter().zip(count()).enumerate().filter(|(_, (a, b))| a < b) {
            self.data[k].borrow_mut().leaves.push(Leaf { end, slide, vertices: from..to });
        }
    }
    /// The finished buffers. The mesh is empty afterwards.
    pub fn take(&self) -> CoachBuffers {
        self.settled.set(0);
        let [body, glass, atlas, screen] = [0, 1, 2, 3].map(|k| {
            let mut part = self.data[k].take();
            part.sphere = sphere(&part.vertices);
            // Pushing one by one leaves up to half of the room empty.
            part.vertices.shrink_to_fit();
            part.indices.shrink_to_fit();
            part
        });
        CoachBuffers { body, glass, atlas, screen }
    }

    /// Indexed Blender mesh. Local X spans one seat, Y points from the window
    /// towards the aisle, Z is measured from the floor. Reflecting the left/right
    /// bench changes the sign of the determinant, hence the swapped winding.
    pub fn upholstered_pad(&self, data: CushionData, color: f64, side: f64, half: f64, floor: f64, start: f64, end: f64) {
        let (vertices, faces) = data;
        let pack = &mut *self.data[0].borrow_mut();
        let offset = pack.vertices.len() as u32;
        let skin = Skin::new(color, UPHOLSTERY, self.slide.get(), false);
        let mid = (start + end) * 0.5;
        let pitch = end - start;
        let normal_scale = 0.45725 / pitch;
        for row in vertices.chunks_exact(7) {
            let at = |k: usize| row[k] as f64;
            let p = [side * (half - at(1) * 0.0005), floor + at(2) * 0.0005, mid + pitch * at(0) / 2048.];
            let n = unit([-side * at(4), at(5), normal_scale * at(3)]);
            pack.vertices.push(skin.vertex(p, n, BLANK_UV, at(6) / 255.));
        }
        for row in faces.chunks_exact(3) {
            let [a, b, c] = [row[0] as u32, row[1] as u32, row[2] as u32];
            pack.indices.extend([offset + a, offset + if side > 0. { c } else { b }, offset + if side > 0. { b } else { c }]);
        }
    }
    /// A smooth mesh with a linear colour of its own at every corner.
    pub fn moulded(&self, f: Finish, corners: impl Iterator<Item = [V; 3]>, indices: &[u32]) {
        let f = self.surface.get().map_or(f, |surface| surface(f));
        let pack = &mut *self.data[0].borrow_mut();
        let first = pack.vertices.len() as u32;
        let base = Skin::new(0., f, self.slide.get(), false);
        pack.vertices.extend(corners.map(|[at, normal, light]| Skin { light, ..base }.vertex(at, normal, BLANK_UV, 1.)));
        pack.indices.extend(indices.iter().map(|i| first + i));
    }
    fn pack(
        &self, mut f: Finish, c: f64, [a, b, d, e]: [V; 4], triangle: bool,
        tex: Option<&[UV]>, normals: Option<&[V]>, weights: Option<&[f64]>,
    ) {
        if let Some(surface) = self.surface.get() {
            f = surface(f)
        }
        if self.reversed && f == LOOP {
            f = REVERSE_LOOP
        }
        if self.reversed && f == STRAP {
            f = REVERSE_STRAP
        }
        let kind = if [PANE, WINDOW, FRIT, FROST].contains(&f) {
            1
        } else if [STICKER, INK, BOARD, GLYPH, DARK_GLYPH, GLASS_NOTE].contains(&f) {
            2
        } else if f == MONITOR {
            3
        } else {
            0
        };
        let pack = &mut *self.data[kind].borrow_mut();
        let i = pack.vertices.len() as u32;
        let n = normals.map_or_else(|| unit(cross(minus(d, a), minus(e, b))), |n| n[0]);
        let skin = Skin::new(c, f, self.slide.get(), kind == 0 && self.front.get());
        for (k, v) in [a, b, d, e].into_iter().enumerate() {
            let normal = if k == 0 { n } else { normals.map_or(n, |list| list[k]) };
            pack.vertices.push(skin.vertex(v, normal, tex.map_or(BLANK_UV, |t| t[k]), weights.map_or(1., |w| w[k])));
        }
        pack.indices.extend([i, i + 1, i + 2]);
        if !triangle {
            pack.indices.extend([i, i + 2, i + 3])
        }
    }
    /// The web skips the second triangle when the last two corners are the same
    /// array (`d === e`, by reference). Write those calls as `tri`.
    pub fn quad(&self, f: Finish, c: f64, a: V, b: V, d: V, e: V, tex: Option<&[UV]>, normals: Option<&[V]>, weights: Option<&[f64]>) {
        self.pack(f, c, [a, b, d, e], false, tex, normals, weights)
    }
    /// `quad(f, c, a, b, d, d)`. Four vertices, one triangle.
    pub fn tri(&self, f: Finish, c: f64, a: V, b: V, d: V) {
        self.pack(f, c, [a, b, d, d], true, None, None, None)
    }
    /// The same with texture coordinates.
    pub fn tri_textured(&self, f: Finish, c: f64, a: V, b: V, d: V, [u, v, w]: [UV; 3]) {
        self.pack(f, c, [a, b, d, d], true, Some(&[u, v, w, w]), None, None)
    }
    pub fn box_(&self, f: Finish, c: f64, [x, y, z]: V, [w, h, d]: V) {
        let [l, r, b, t, a, v] = [x - w / 2., x + w / 2., y - h / 2., y + h / 2., z - d / 2., z + d / 2.];
        #[allow(non_snake_case)]
        let [A, B, C, D, E, F, G, H] =
            [[l, b, a], [r, b, a], [r, t, a], [l, t, a], [l, b, v], [r, b, v], [r, t, v], [l, t, v]];
        for p in [[A, D, C, B], [E, F, G, H], [A, E, H, D], [B, C, G, F], [A, B, F, E], [D, H, G, C]] {
            self.pack(f, c, p, false, None, None, None)
        }
    }
    /// Injection-moulded housing with rounded corners and a small rolled edge.
    /// The web's defaults are `axis = 'z'`, `steps = 4`.
    pub fn housing(&self, f: Finish, c: f64, [x, y, z]: V, [w, h, d]: V, r: f64, axis: char, steps: f64) {
        let (a, b, len) = match axis {
            'z' => (w, h, d),
            'y' => (w, d, h),
            _ => (d, h, w),
        };
        let at = |s: f64| {
            move |u: f64, v: f64| match axis {
                'z' => [x + u, y + v, z + s],
                'y' => [x + u, y + s, z + v],
                _ => [x + s, y + v, z + u],
            }
        };
        let bevel = js::min(js::min(js::min(r * 0.62, len * 0.285), a * 0.18), b * 0.18);
        let outline = rounded(0., 0., a, b, r, steps);
        let cap = rounded(0., 0., a - bevel * 2., b - bevel * 2., js::max(0., r - bevel), steps);
        let side = |t: f64| outline.iter().map(|[u, v]| at(t)(*u, *v)).collect::<Vec<V>>();
        self.loft(f, c, &side(-len / 2. + bevel), &side(len / 2. - bevel), true);
        for sign in SIDES {
            let face = at(sign * len / 2.);
            let rim: Vec<V> = cap.iter().map(|[u, v]| face(*u, *v)).collect();
            self.loft(f, c, &side(sign * (len / 2. - bevel)), &rim, true);
            self.fill(f, c, &face, &cap);
        }
    }
    pub fn sheet(&self, f: Finish, c: f64, s: Surface, x0: f64, y0: f64, x1: f64, y1: f64, weights: Option<&[f64]>) {
        self.quad(f, c, s(x0, y0), s(x1, y0), s(x1, y1), s(x0, y1), None, None, weights)
    }
    /// Top left, top right, bottom right, bottom left. Atlas is defined in texture coordinates.
    pub fn card(&self, f: Finish, rect: Rect, tl: V, tr: V, br: V, bl: V) {
        self.quad(f, WHITE, tl, tr, br, bl, Some(&Self::crop(rect)), None, None)
    }
    /// `card(f, rect, tl, tr, br, br)` with the same array twice.
    pub fn card_tri(&self, f: Finish, rect: Rect, tl: V, tr: V, br: V) {
        self.pack(f, WHITE, [tl, tr, br, br], true, Some(&Self::crop(rect)), None, None)
    }
    fn crop([x, y, w, h]: Rect) -> [UV; 4] {
        CORNERS.map(|[u, v]| [x + u * w, 1. - y - (1. - v) * h])
    }
    pub fn sticker(&self, f: Finish, rect: Rect, s: Surface, x: f64, y: f64, w: f64, h: f64) {
        self.card(
            f, rect,
            s(x - w / 2., y + h / 2.), s(x + w / 2., y + h / 2.), s(x + w / 2., y - h / 2.), s(x - w / 2., y - h / 2.),
        )
    }
    /// `closed` is false by default.
    pub fn loft(&self, f: Finish, c: f64, a: &[V], b: &[V], closed: bool) {
        let len = a.len();
        for i in 0..if closed { len } else { len.saturating_sub(1) } {
            let j = (i + 1) % len;
            self.quad(f, c, a[i], a[j], b[j], b[i], None, None, None)
        }
    }
    /// Convex panel.
    pub fn fill(&self, f: Finish, c: f64, s: Surface, points: &[UV]) {
        let p: Vec<V> = points.iter().map(|[x, y]| s(*x, *y)).collect();
        for i in 1..p.len().saturating_sub(1) {
            self.tri(f, c, p[0], p[i], p[i + 1])
        }
    }
    /// `n` is 5 by default.
    pub fn round(&self, f: Finish, c: f64, s: Surface, x: f64, y: f64, w: f64, h: f64, r: f64, n: f64) {
        self.fill(f, c, s, &rounded(x, y, w, h, r, n))
    }
    /// Frame with independent inside/outside corner radii and limits. The web's
    /// defaults are `s1 = s`, `inner_radius = max(.001, r - margin)`, `steps = 5`;
    /// `ring` uses them.
    pub fn ring_with(
        &self, f: Finish, c: f64, s: Surface, x: f64, y: f64, w: f64, h: f64, r: f64, margin: f64,
        s1: Surface, inner_radius: f64, steps: f64,
    ) {
        let p: Vec<V> = rounded(x, y, w, h, r, steps).iter().map(|[u, v]| s(*u, *v)).collect();
        let q: Vec<V> =
            rounded(x, y, w - 2. * margin, h - 2. * margin, inner_radius, steps).iter().map(|[u, v]| s1(*u, *v)).collect();
        self.loft(f, c, &p, &q, true)
    }
    pub fn ring(&self, f: Finish, c: f64, s: Surface, x: f64, y: f64, w: f64, h: f64, r: f64, margin: f64) {
        self.ring_with(f, c, s, x, y, w, h, r, margin, s, js::max(0.001, r - margin), 5.)
    }
    /// The web's defaults are `n = 8`, `r2 = r`, `cap = true`.
    pub fn rod(&self, f: Finish, c: f64, a: V, b: V, r: f64, n: f64, r2: f64, cap: bool) {
        let t = unit(minus(b, a));
        let u = unit(cross(t, if t[1].abs() < 0.99 { [0., 1., 0.] } else { [1., 0., 0.] }));
        let v = cross(t, u);
        let normal = |i: f64| {
            let x = js::cos(TAU * i / n);
            let y = js::sin(TAU * i / n);
            [u[0] * x + v[0] * y, u[1] * x + v[1] * y, u[2] * x + v[2] * y]
        };
        let point = |p: V, k: f64, d: V| [p[0] + k * d[0], p[1] + k * d[1], p[2] + k * d[2]];
        let mut d = normal(0.);
        let mut p = point(a, r, d);
        let mut q = point(b, r2, d);
        let mut i = 1.;
        while i <= n {
            let e = normal(i);
            let p1 = point(a, r, e);
            let q1 = point(b, r2, e);
            self.quad(f, c, p, p1, q1, q, None, Some(&[d, e, e, d]), None);
            if cap {
                self.tri(f, c, p1, p, a);
                self.tri(f, c, q, q1, b);
            }
            p = p1;
            q = q1;
            d = e;
            i += 1.;
        }
    }
    /// Sweep a tube, sharing rings and tangents across every bend. The web's
    /// defaults are `n = 6`, `closed = false`.
    /// Sleeve round a rail along z. Its ends slope down to the rail: a flat
    /// polished end mirrors one bright lamp over its whole face.
    pub fn sleeve(&self, f: Finish, c: f64, [x, y, z]: V, half: f64, rail: f64, r: f64, n: f64) {
        let slope = r - rail;
        self.rod(f, c, [x, y, z - half + slope], [x, y, z + half - slope], r, n, r, false);
        for side in [-1., 1.] {
            let (thin, thick) = ([x, y, z + side * half], [x, y, z + side * (half - slope)]);
            if side < 0. {
                self.rod(f, c, thin, thick, rail, n, r, false);
            } else {
                self.rod(f, c, thick, thin, r, n, rail, false);
            }
        }
    }

    pub fn tube(&self, f: Finish, c: f64, points: &[V], r: f64, n: f64, closed: bool) {
        let mut u: V = [0., 0., 0.];
        let count = points.len();
        let sides = n as usize;
        let rings: Vec<(Vec<V>, Vec<V>)> = points
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let a = points[if i > 0 { i - 1 } else if closed { count - 1 } else { i }];
                let b = points[if i + 1 < count { i + 1 } else if closed { 0 } else { i }];
                let t = unit(minus(b, a));
                if i == 0 {
                    u = if t[1].abs() < 0.9 { [0., 1., 0.] } else { [1., 0., 0.] }
                }
                let v = unit(cross(t, u));
                u = unit(cross(v, t));
                (0..sides)
                    .map(|j| {
                        let x = js::cos(TAU * j as f64 / n);
                        let y = js::sin(TAU * j as f64 / n);
                        let d = [u[0] * x + v[0] * y, u[1] * x + v[1] * y, u[2] * x + v[2] * y];
                        (d, [p[0] + r * d[0], p[1] + r * d[1], p[2] + r * d[2]])
                    })
                    .unzip()
            })
            .collect();
        for i in 0..if closed { count } else { count.saturating_sub(1) } {
            let (a_dirs, a) = &rings[i];
            let (b_dirs, b) = &rings[(i + 1) % count];
            for j in 0..sides {
                let k = (j + 1) % sides;
                self.quad(f, c, a[j], a[k], b[k], b[j], None, Some(&[a_dirs[j], a_dirs[k], b_dirs[k], b_dirs[j]]), None)
            }
        }
    }
    /// Smooth rectangular parametric patch, useful for windscreens and shaped fasciae.
    pub fn patch(&self, f: Finish, c: f64, s: Surface, nu: f64, nv: f64) {
        let (cu, cv) = (nu as usize, nv as usize);
        let clamp = |n: f64| clamp(n, 0., 1.);
        let mut grid: Vec<Vec<V>> = vec![];
        let mut normals: Vec<Vec<V>> = vec![];
        for i in 0..=cu {
            let (points, normal): (Vec<V>, Vec<V>) = (0..=cv)
                .map(|j| {
                    let (u, v, h) = (i as f64 / nu, j as f64 / nv, 0.002);
                    let du = minus(s(clamp(u + h), v), s(clamp(u - h), v));
                    let dv = minus(s(u, clamp(v + h)), s(u, clamp(v - h)));
                    (s(u, v), unit(cross(du, dv)))
                })
                .unzip();
            grid.push(points);
            normals.push(normal);
        }
        for i in 0..cu {
            for j in 0..cv {
                let (a, b, c1, d) = (&grid[i], &grid[i + 1], &normals[i], &normals[i + 1]);
                self.quad(f, c, a[j], b[j], b[j + 1], a[j + 1], None, Some(&[c1[j], d[j], d[j + 1], c1[j + 1]]), None)
            }
        }
    }
    /// How much has been drawn so far, for `line_inside`.
    pub fn mark(&self) -> usize {
        self.data[0].borrow().indices.len()
    }
    /// Return the front edge of the ceiling to the opaque brow over the windscreen.
    /// Intersect the actual nose at the fold, including the dark surround above the
    /// glass. The shape of the rake and the two cheeks varies between cars.
    pub(super) fn cab_header(&self, from: usize, front: f64, ceiling: f64, half: f64) {
        let lip = ceiling - 0.018;
        let width = half - 0.008;
        const STEPS: usize = 128;
        let x = |i: usize| mix(-width, width, i as f64 / STEPS as f64);
        let mut edge = [f64::NEG_INFINITY; STEPS + 1];
        let body = self.data[0].borrow();
        let lining = finish_bytes(LINING);
        for t in body.indices[from..].chunks_exact(3) {
            if body.vertices[t[0] as usize].finish == lining {
                continue;
            }
            let p = [0, 1, 2].map(|i| body.vertices[t[i] as usize].position.map(f64::from));
            let mut cuts = [(0, 1), (1, 2), (2, 0)].into_iter().filter_map(|(i, j)| {
                let (a, b) = (p[i], p[j]);
                ((a[1] < lip) != (b[1] < lip)).then(|| along(a, b, (lip - a[1]) / (b[1] - a[1])))
            });
            let (Some(a), Some(b)) = (cuts.next(), cuts.next()) else { continue };
            let (a, b) = if a[0] < b[0] { (a, b) } else { (b, a) };
            if b[0] - a[0] < 1e-8 {
                continue;
            }
            // Keep the inboard surface where the shell carries raised trim.
            for (i, z) in edge.iter_mut().enumerate() {
                if a[0] <= x(i) && x(i) <= b[0] {
                    *z = z.max(mix(a[2], b[2], (x(i) - a[0]) / (b[0] - a[0])));
                }
            }
        }
        drop(body);
        // Start just inside the shell. The rear edge tucks into the ceiling
        // panel, whose underside is 3 mm below the nominal ceiling.
        let rim = |i: usize| [x(i), lip, edge[i] + 0.002];
        let back = |i: usize| [x(i), ceiling - 0.002, front + 0.012];
        for i in 0..STEPS {
            if edge[i].is_finite() && edge[i + 1].is_finite() && edge[i].max(edge[i + 1]) < front {
                self.quad(LINING, 0xe7e6e0 as f64, rim(i), rim(i + 1), back(i + 1), back(i), None, None, None);
            }
        }
    }
    /// Lining behind the painted shell drawn since `from`, so that the livery
    /// does not show in the cab. Copies the painted faces, cut off at `low`, `gap`
    /// towards the middle of a car `half` wide on either side. The black surrounds
    /// of the glass are the same on both sides and stay as they are. The deck ends
    /// at `deck`, short of a curved nose. A sheet in the colour given with it goes on
    /// from there to the lining, or the shell below the floor would show.
    pub fn line_inside(&self, from: usize, low: f64, gap: f64, half: f64, color: f64, [deck, tread]: UV) {
        let gap = gap as f32;
        let ground = Skin::new(tread, LINING, [0., 0.], false).vertex([0.; 3], [0., 1., 0.], BLANK_UV, 1.);
        let finishes = crate::train::photo::COATS.map(finish_bytes);
        let skin = Skin::new(color, LINING, [0., 0.], false).vertex([0.; 3], [0.; 3], BLANK_UV, 1.);
        let narrow = 1. - gap / half as f32;
        let pack = &mut *self.data[0].borrow_mut();
        let faces: Vec<[u32; 3]> = pack.indices[from..].chunks_exact(3).map(|t| [t[0], t[2], t[1]]).collect();
        for face in faces {
            let corners = face.map(|i| pack.vertices[i as usize]);
            let painted = finishes.contains(&corners[0].finish) && corners[0].color[..3].iter().any(|c| *c > 18);
            if !painted {
                continue;
            }
            let first = pack.vertices.len() as u32;
            let inner = |[x, y, z]: [f32; 3]| [x * narrow, y, z - gap * z.signum()];
            let mut add = |at: [f32; 3], [x, y, z, _]: [i16; 4]| {
                let normal = [x.saturating_neg(), y.saturating_neg(), z.saturating_neg(), 0];
                pack.vertices.push(CoachVertex { position: inner(at), normal, ..skin });
            };
            let mut cuts = vec![];
            for (a, b) in [(0, 1), (1, 2), (2, 0)].map(|(a, b)| (corners[a], corners[b])) {
                let [up, down] = [a, b].map(|v| v.position[1] - low as f32);
                if up >= 0. {
                    add(a.position, a.normal);
                }
                if (up >= 0.) != (down >= 0.) {
                    let t = up / (up - down);
                    let at = [0, 1, 2].map(|k| a.position[k] + (b.position[k] - a.position[k]) * t);
                    add(at, a.normal);
                    cuts.push(inner(at));
                }
            }
            // What is left has three or four corners, or none.
            for k in first + 2..pack.vertices.len() as u32 {
                pack.indices.extend([first, k - 1, k]);
            }
            if let [a, b] = cuts[..]
                && a[2].abs().max(b[2].abs()) > deck as f32
            {
                // Seen from above, whichever way round the cut was found.
                let [a, b] = if (b[0] - a[0]) * a[2].signum() < 0. { [b, a] } else { [a, b] };
                let n = pack.vertices.len() as u32;
                let back = |[x, y, z]: [f32; 3]| [x, y, z.signum() * deck as f32];
                pack.vertices.extend([a, b, back(b), back(a)].map(|position| CoachVertex { position, ..ground }));
                pack.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lining_is_cut_off_level() {
        let m = CoachMesh::new(true, false, false);
        let from = m.mark();
        let corners = [[-1., 0., -5.], [1., 0.6, -5.], [1., 2., -5.], [-1., 2., -5.]];
        let [a, b, c, d] = corners;
        m.quad(PAINT, 0x3060c0 as f64, a, b, c, d, None, None, None);
        let shell = m.data[0].borrow().vertices.len();
        m.line_inside(from, 0.5, 0.014, 1.4, 0xe0e0e0 as f64, [4.8, 0x404040 as f64]);
        let body = m.take().body;
        let lining = &body.vertices[shell..];
        assert!(lining.iter().all(|v| v.position[1] >= 0.4999 && v.position[2] > -5.));
        // From the cut on to the edge of the deck.
        assert!(lining.iter().any(|v| v.position[2] == -4.8));
        for t in body.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| body.vertices[t[k] as usize].position)) {
            if t.iter().any(|p| p[2] == -4.8) {
                let [u, v] = [1, 2].map(|k| [t[k][0] - t[0][0], t[k][2] - t[0][2]]);
                assert!(u[1] * v[0] - u[0] * v[1] > 0., "{t:?}");
            }
        }
        // It reaches down to the cut on both sides, leaving no torn edge.
        for side in [-1., 1.] {
            let foot = lining.iter().filter(|v| v.position[0] * side > 0.9).map(|v| v.position[1]).fold(9., f32::min);
            assert!((foot - if side < 0. { 0.5 } else { 0.6 }).abs() < 1e-3, "{foot}");
        }
        assert!(body.indices.iter().all(|i| (*i as usize) < body.vertices.len()));
    }
    /// A curved nose is made of narrow strips. The paint must not show between them.
    #[test]
    fn small_faces_are_lined_too() {
        let m = CoachMesh::new(true, false, false);
        let from = m.mark();
        m.quad(PAINT, 0xd0d010 as f64, [0., 1., -5.], [0.02, 1., -5.], [0.02, 1.01, -5.], [0., 1.01, -5.], None, None, None);
        let shell = m.mark();
        m.line_inside(from, 0.5, 0.014, 1.4, 0xe0e0e0 as f64, [4.8, 0x404040 as f64]);
        assert_eq!(m.mark(), 2 * shell);
    }
}
