//! Letters that stand off the panel of a shop sign, cut from the outlines of
//! the font the flat lettering (`lettering` in shopfronts.rs) is drawn with.
//! The flat picture stays on the panel. Each letter stands on its own print,
//! so nothing shows twice, and from 25 m on the print is left alone.
//!
//! Depth and shade are estimates. Letters on the cladding of upper storeys, with
//! no panel, need a lettering sheet without a ground and are not made here.
use super::super::form::{Form, GLOSSY, Made};
use super::super::platform_korail::TextFace;
use super::*;
use crate::geom::{Geometry, Has, Vector2, Vertex, color, triangulate_shape, v2};
use crate::material::{Mat, Material, Surfaces, mat};
use crate::operators;
use crate::scene::evening_glow::{Glow, follow};
use crate::scene::materials::LightMode;
use crate::scene::shop_map::ShopKind;
use crate::scene::shopfronts::{Front, SERIF_DROP, shut_sign_light, sign_light};
use seoul_canvas::ffi::{CGPathApply, CGPathCreateCopyByStrokingPath, Cf, Element, Ref};
use seoul_canvas::font::{Spec, primary, words};
use seoul_canvas::surface::outline;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

/// From the panel to the faces, est. `shop_frames_kr` has 0.08 m for lit ones.
const DEPTH: f64 = 0.05;
/// Triangles of one sign, faces and sides.
const MOST: usize = 1800;
/// Sides against the face, est.
const SIDE: f64 = 0.55;
/// The horizontal sign in a cell of the sheet: left, top, width, height.
const CELL: [f64; 4] = [3., 2., 234., 36.];

/// Made-up names of shop-chains.tsv around the dressed stations. Most other
/// shops there carry their real names and keep the flat sign. Cafes and
/// bakeries mostly have fronts of their own (korean_cafes.rs).
const NAMES: [&str; 66] = [
    "가을볕옷가게", "개나리전자", "까치밥반점", "꽃마중고깃집", "꽃마중사진관", "나루터반점", "나루터분식", "너울미용실",
    "너울커피", "너울화장품", "다락치킨", "다람쥐버거", "다래고깃집", "다래커피", "단비분식", "달무리고깃집",
    "달무리피자", "도토리국밥", "도토리분식", "도토리생활용품", "돌담길피자", "모과나무옷가게", "무지개골샌드위치", "미루나무고깃집",
    "민들레고깃집", "민들레분식", "바람골죽집", "배꽃버거", "버들잎국밥", "버들잎생활용품", "별마루마트", "산마루옷가게",
    "살구나무마트", "살구나무상점", "새벽별옷가게", "소금쟁이아이스크림", "소나기옷가게", "솔방울세탁소", "솔방울치킨", "솔빛샌드위치",
    "솔빛옷가게", "솔빛은행", "솜구름호프", "아침결피자", "앵두도시락", "여울목안경", "여울목호프", "오솔길커피",
    "온새미생활용품", "은가비은행", "은방울버거", "잣나무식탁", "조약돌고깃집", "조약돌버거", "종이배고깃집", "종이배치킨",
    "징검다리김밥", "징검다리옷가게", "참나리김밥", "참나리미용실", "푸른솔옷가게", "푸른솔화장품", "풀벌레분식", "해거름도넛",
    "해오름고깃집", "해오름은행",
];

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    /// Outlines that do not cross. Bold faces overlap their own strokes.
    fn CGPathCreateCopyByNormalizing(p: Ref, even_odd: bool) -> Ref;
    /// Straight segments instead of curves, `threshold` off at most.
    fn CGPathCreateCopyByFlattening(p: Ref, threshold: f64) -> Ref;
    fn CGPathCreateCopyByUnioningPath(p: Ref, with: Ref, even_odd: bool) -> Ref;
}
/// The bold the canvas makes of a font that has none (`extra` in surface.rs):
/// a stroke of this width around the outline.
fn stroke(size: f64) -> f64 {
    let k = js::max(0., js::min(1., (size - 9.) / 27.));
    size * (1. / 24. + (1. / 32. - 1. / 24.) * k)
}

/// The words of a sign as `lettering` sets them, in pixels of its sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Setting {
    size: f64,
    /// Longer words are squeezed to this.
    room: f64,
    center: f64,
    serif: bool,
}
fn setting(s: &Front) -> Setting {
    let dining = matches!(s.kind, ShopKind::Restaurant | ShopKind::Fastfood | ShopKind::Bar);
    let marked = dining || s.kind == ShopKind::Market;
    let right = s.known && s.floor > 1.;
    let center = if marked && s.seed % 2. == 0. && !right {
        103.
    } else if marked || matches!(s.kind, ShopKind::Pharmacy | ShopKind::Clinic) {
        138.
    } else {
        120.
    };
    Setting {
        size: if js::length(s.name) <= 6 { 29. } else { 25. },
        room: if right { 155. } else { 185. },
        center: center - if right { 13. } else { 0. },
        serif: dining && s.seed % 3. != 0.,
    }
}

fn area(ring: &[Vector2]) -> f64 {
    (0..ring.len())
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            (a.x * b.y - b.x * a.y) / 2.
        })
        .sum()
}
fn inside(p: Vector2, ring: &[Vector2]) -> bool {
    let mut within = false;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            within = !within;
        }
    }
    within
}
/// Leaves out corners nearer than `off` to the line between their neighbours.
fn thin(mut ring: Vec<Vector2>, off: f64) -> Vec<Vector2> {
    if ring.len() > 1 && js::hypot(&[ring[0].x - ring[ring.len() - 1].x, ring[0].y - ring[ring.len() - 1].y]) < 1e-6 {
        ring.pop();
    }
    let mut i = 0;
    let mut kept = 0;
    // Until a whole round has nothing to drop.
    while ring.len() > 3 && kept < ring.len() {
        let n = ring.len();
        i %= n;
        let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
        let (dx, dy) = (c.x - a.x, c.y - a.y);
        let long = js::hypot(&[dx, dy]);
        if long < 1e-9 || js::abs((b.x - a.x) * dy - (b.y - a.y) * dx) / long < off {
            ring.remove(i);
            // The one before has a new neighbour.
            i = (i + n - 2) % (n - 1);
            kept = 0;
        } else {
            i += 1;
            kept += 1;
        }
    }
    ring
}

/// Outlines of a text on the sheet, y down, within `off` pixels.
fn rings(name: &str, set: Setting, off: f64) -> Vec<Vec<Vector2>> {
    let families = if set.serif { ["AppleMyungjo", "Batang", "serif"] } else { ["Seoul", "Malgun Gothic", "sans-serif"] };
    let families: Vec<String> = families.map(String::from).to_vec();
    let spec = Spec::new(families.into(), if set.serif { 800. } else { 900. }, false, set.size as f32, false);
    let shape = words(&spec, name);
    let path = outline(&shape, 0., 0., 0.);
    let flat = || {
        let mut whole = Cf::own(unsafe { CGPathCreateCopyByNormalizing(path.0.0, false) })?;
        if shape.runs.iter().any(|r| r.font.embolden) {
            // Apart first: the two may turn in opposite ways and cancel out.
            let edge = Cf::own(unsafe { CGPathCreateCopyByStrokingPath(path.0.0, std::ptr::null(), stroke(set.size), 0, 0, 4.) })?;
            let edge = Cf::own(unsafe { CGPathCreateCopyByNormalizing(edge.0, false) })?;
            whole = Cf::own(unsafe { CGPathCreateCopyByUnioningPath(whole.0, edge.0, false) })?;
        }
        Cf::own(unsafe { CGPathCreateCopyByFlattening(whole.0, off) })
    };
    let Some(flat) = flat() else { return vec![] };
    unsafe extern "C" fn step(out: *mut c_void, e: *const Element) {
        let (out, e) = unsafe { (&mut *out.cast::<Vec<Vec<Vector2>>>(), &*e) };
        // Move or line; the rest of a flat path only closes a ring.
        if e.kind < 2 {
            let p = unsafe { *e.points };
            if e.kind == 0 || out.is_empty() {
                out.push(vec![]);
            }
            out.last_mut().unwrap().push(v2(p.x, p.y));
        }
    }
    let mut out: Vec<Vec<Vector2>> = vec![];
    unsafe { CGPathApply(flat.0, (&raw mut out).cast(), step) };
    // As `label` in shopfronts.rs places it: centred, on the middle of the em
    // box, and the serif lower.
    let width = f64::from(shape.width());
    let k = js::min(1., set.room / js::max(width, 1e-6));
    let (above, below) = primary(&spec).em_box();
    let middle = 20. + (above - below) / 2. + if set.serif { set.size * SERIF_DROP } else { 0. };
    let place = |p: Vector2| v2(set.center + (p.x - width / 2.) * k, middle + p.y);
    out.into_iter()
        .map(|ring| thin(ring.into_iter().map(place).collect(), off / 3.))
        .filter(|ring| ring.len() > 2 && js::abs(area(ring)) > 0.02)
        .collect()
}

/// About the middle of the panel, with the panel at z = 0.
struct Letters {
    face: Arc<Geometry>,
    sides: Made,
}
impl Letters {
    fn triangles(&self) -> usize {
        self.face.triangles() + self.sides.triangles()
    }
    /// `size` is that of the panel, in metres.
    fn cut(name: &str, set: Setting, size: [f64; 2]) -> Option<Self> {
        [0.25, 0.4, 0.7].into_iter().find_map(|off| Self::solid(&rings(name, set, off), size).filter(|l| l.triangles() <= MOST))
    }
    fn solid(rings: &[Vec<Vector2>], [w, h]: [f64; 2]) -> Option<Self> {
        let [left, top, across, tall] = CELL;
        let metres = |p: &Vector2| v2((p.x - left - across / 2.) * w / across, (top + tall / 2. - p.y) * h / tall);
        let mut rings: Vec<Vec<Vector2>> = rings.iter().map(|r| r.iter().map(metres).collect()).collect();
        // The flat sign cuts off what leaves the panel. Letters are made smaller.
        let over = |of: fn(&Vector2) -> f64, half: f64| rings.iter().flatten().map(|p| js::abs(of(p))).fold(0., js::max) / (half * 0.995);
        // Each way on its own, to stay on the picture of the flat sign below.
        let [kx, ky] = [over(|p| p.x, w / 2.), over(|p| p.y, h / 2.)].map(|k| 1. / js::max(1., k));
        // As the vertices keep them, so that the turn of a sliver is that of
        // the triangle drawn.
        let kept = |v: f64| f64::from(v as f32);
        rings.iter_mut().flatten().for_each(|p| (p.x, p.y) = (kept(p.x * kx), kept(p.y * ky)));
        // In how many others each one lies: an odd number makes it a hole.
        let depth: Vec<usize> = (0..rings.len()).map(|i| (0..rings.len()).filter(|&j| j != i && inside(rings[i][0], &rings[j])).count()).collect();
        let turned = |ring: &Vec<Vector2>, sign: f64| {
            let mut ring = ring.clone();
            if area(&ring) * sign < 0. {
                ring.reverse();
            }
            ring
        };
        let (mut face, mut sides) = (vec![], Form::default());
        for (i, ring) in rings.iter().enumerate().filter(|(i, _)| depth[*i] % 2 == 0) {
            let mut contour = turned(ring, 1.);
            let mut holes: Vec<Vec<Vector2>> = (0..rings.len())
                .filter(|&j| depth[j] == depth[i] + 1 && inside(rings[j][0], ring))
                .map(|j| turned(&rings[j], -1.))
                .collect();
            let faces = triangulate_shape(&mut contour, &mut holes);
            let points: Vec<Vector2> = contour.iter().chain(holes.iter().flatten()).copied().collect();
            for [a, b, c] in faces {
                let t = [points[a], points[b], points[c]];
                let t = if area(&t) < 0. { [t[0], t[2], t[1]] } else { t };
                face.extend(t.map(|p| Vertex::at([p.x, p.y, DEPTH], [0., 0.]).with_normal([0., 0., 1.])));
            }
            for ring in std::iter::once(&contour).chain(&holes) {
                for (i, a) in ring.iter().enumerate() {
                    let b = ring[(i + 1) % ring.len()];
                    sides.quad(GLOSSY, 0xffffff, [[a.x, a.y, 0.], [b.x, b.y, 0.], [b.x, b.y, DEPTH], [a.x, a.y, DEPTH]]);
                }
            }
        }
        if face.is_empty() {
            return None;
        }
        let has = Has { normal: true, uv: true, color: false };
        Some(Self { face: Arc::new(Geometry { vertices: face, has, ..Geometry::default() }.bound()), sides: sides.done() })
    }
}
/// Shops of a kind have panels in steps of 5 cm, so a sign seen again is found.
fn letters(s: &Front, size: [f64; 2]) -> Option<Arc<Letters>> {
    type Key = (&'static str, [i32; 5]);
    type Cell = Arc<OnceLock<Option<Arc<Letters>>>>;
    static CACHE: LazyLock<Mutex<HashMap<Key, Cell>>> = LazyLock::new(Default::default);
    let set = setting(s);
    let whole = |v: f64| js::round(v) as i32;
    let key = (s.name, [whole(size[0] * 1e3), whole(size[1] * 1e3), whole(set.center), whole(set.room), i32::from(set.serif)]);
    // Cut outside the lock, so that other signs do not wait.
    let cell = CACHE.lock().unwrap_or_else(|e| e.into_inner()).entry(key).or_default().clone();
    cell.get_or_init(|| Letters::cut(s.name, set, size).map(Arc::new)).clone()
}

/// As bright as the sheet of the flat signs (`finish` in shopfronts.rs).
/// `dark`면 영업이 끝나 꺼진 간판이다.
fn lit(kit: &Surfaces, ink: u32, mode: LightMode, dark: bool) -> Mat {
    let light = match mode {
        LightMode::Night => "night",
        LightMode::Dusk => "dusk",
        LightMode::Day => "day",
    };
    let name = format!("Raised letters {ink:06x} {light}{}", if dark { " shut" } else { "" });
    let key = mat(&name);
    if kit.has(key) {
        return key;
    }
    let paint = Material { color: color(ink), emissive: color(ink), roughness: 0.56, ..Material::standard() };
    let (emissive_intensity, glow) = if dark { (shut_sign_light(mode), Glow::ShutSign) } else { (sign_light(mode), Glow::Sign) };
    follow(kit, kit.set(&name, Material { emissive_intensity, ..paint }), glow)
}
fn darker(ink: u32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |c, k| c | ((f64::from(ink >> k & 255) * SIDE) as u32) << k)
}
/// A name of the list, in the words the app itself gave it.
fn ours(s: &Front) -> bool {
    NAMES.contains(&s.name) && !operators::sign(s.name).1
}

/// Stands the words of a sign on its panel `face`. For the level of detail up
/// to 25 m only. `ink` is the colour of the flat letters.
pub(super) fn raise(b: &Batch, s: &Front, face: &TextFace, ink: u32, mode: LightMode, dark: bool) {
    if !ours(s) {
        return;
    }
    let Some(letters) = letters(s, [face.width, face.height]) else { return };
    let (p, one) = (face.center, v3(1., 1., 1.));
    letters.sides.scaled(b, p, face.yaw, one, darker(ink));
    b.solid(&letters.face, lit(&b.kit, ink, mode, dark), p.x, p.y, p.z, 1., 1., 1., 0xffffff, face.yaw);
}

#[cfg(test)]
mod tests {
    use super::super::super::shop_frames_kr::{Frontage, model};
    use super::*;
    use crate::scene::storefronts::testing::batch;

    const KINDS: [ShopKind; 7] =
        [ShopKind::Restaurant, ShopKind::Fastfood, ShopKind::Bar, ShopKind::Market, ShopKind::Fashion, ShopKind::Bank, ShopKind::Clinic];
    fn shop(name: &'static str, kind: ShopKind, seed: f64) -> Front {
        Front {
            x: 40., z: -70., angle: 0.7, width: 6., offset: 0., edge: 0., name, kind, density: 2., floor: 1., floors: 4., known: true, seed,
        }
    }

    #[test]
    fn signs_stay_within_their_triangles() {
        let (mut most, mut sum, mut n) = (0, 0, 0);
        for name in NAMES {
            for serif in [false, true] {
                let set = Setting { serif, ..setting(&shop(name, ShopKind::Bar, 1.)) };
                let made = Letters::cut(name, set, [3.4, 0.46]).unwrap_or_else(|| panic!("{name} has no letters"));
                let count = made.triangles();
                // Every syllable has some strokes.
                assert!((name.chars().count() * 12..=MOST).contains(&count), "{name} {count}");
                (most, sum, n) = (most.max(count), sum + count, n + 1);
            }
        }
        println!("{most} at most, {} on average", sum / n);
    }

    /// Everything closed but the back, which lies in the plane of the origin
    /// and adds nothing to the volume.
    #[test]
    fn letters_are_solid_and_face_the_street() {
        for name in NAMES {
            for seed in [1., 3.] {
                let made = Letters::cut(name, setting(&shop(name, ShopKind::Bar, seed)), [3.4, 0.46]).unwrap();
                let mut ink = 0.;
                for t in made.face.vertices.chunks_exact(3) {
                    let part = area(&[0, 1, 2].map(|i| v2(t[i].position[0].into(), t[i].position[1].into())));
                    // The corners are rounded to 32 bits, so a sliver may turn over.
                    assert!(part > -1e-7, "{name}: {part}");
                    ink += part;
                }
                let volume = super::super::super::form::volume(&made.sides) + ink * DEPTH / 3.;
                assert!(js::abs(volume - ink * DEPTH) < ink * DEPTH * 0.01, "{name}: {volume} of {}", ink * DEPTH);
                // Between thin strokes and a full bar.
                assert!((0.03..0.6).contains(&(ink / (3.4 * 0.46))), "{name}: {ink}");
            }
        }
    }

    /// On the panel of the real frame, seen as distances from the wall.
    #[test]
    fn letters_stand_on_the_panel_and_out_of_the_street() {
        for (n, kind) in KINDS.into_iter().enumerate() {
            for (i, name) in NAMES.into_iter().enumerate() {
                let s = shop(name, kind, (n * 7 + i) as f64);
                let size = [[3., 0.6], [3.75, 0.7], [4.8, 0.8]][i % 3];
                let (sin, cos) = js::sin_cos(-s.angle);
                // The cladding behind the frames is 0.04 m thick.
                let hung = v3(s.x + sin * 0.04, 3., s.z + cos * 0.04);
                let panel = model(&batch(), hung, -s.angle, Lod::Near, Frontage::Plate, size, 0x335577, true).remove(0);
                let b = batch();
                raise(&b, &s, &panel, 0xfff3d9, LightMode::Night, false);
                let m = b.finish();
                assert_eq!(m.draws.len(), 2, "{name}");
                let (mut near, mut far) = (f64::MAX, f64::MIN);
                for d in &m.draws {
                    let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                    for (i, v) in d.instances.iter().flat_map(|i| shape.vertices.iter().map(move |v| (i, v))) {
                        let axis = |k: usize| (0..3).map(|c| f64::from(i.columns[c][k]) * f64::from(v.position[c])).sum::<f64>() + f64::from(i.columns[3][k]);
                        let (x, z) = (axis(0) - s.x, axis(2) - s.z);
                        let (along, out) = (cos * x - sin * z, sin * x + cos * z);
                        (near, far) = (js::min(near, out), js::max(far, out));
                        assert!(js::abs(along) < panel.width / 2., "{name}: {along:.3}");
                        assert!(js::abs(axis(1) - panel.center.y) < panel.height / 2., "{name}: {:.3}", axis(1) - panel.center.y);
                    }
                }
                // The panel is at 0.163 m, the city allows 0.30 m.
                assert!(near > 0.16 && far > near + DEPTH - 1e-3 && far < 0.30, "{name}: {near:.3} to {far:.3}");
            }
        }
    }

    #[test]
    fn only_made_up_names_are_raised() {
        let list = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../scripts/seoul/shop-chains.tsv");
        let list = std::fs::read_to_string(list).unwrap();
        let made_up: Vec<&str> = list.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split('\t').next()).collect();
        for (i, name) in NAMES.iter().enumerate() {
            assert!(made_up.contains(name) && !NAMES[..i].contains(name), "{name}");
        }
        let b = batch();
        let face = TextFace { center: v3(0., 3., 0.), yaw: 0., width: 3.4, height: 0.46 };
        raise(&b, &shop("다른가게", ShopKind::Fashion, 1.), &face, 0xffffff, LightMode::Day, false);
        assert!(b.finish().draws.is_empty());
    }

    #[test]
    fn faces_glow_like_the_flat_signs() {
        let kit = Surfaces::open();
        for (mode, light) in [(LightMode::Night, 1.19), (LightMode::Dusk, 0.73), (LightMode::Day, 0.2)] {
            let m = kit.material(lit(&kit, 0xffca48, mode, false));
            assert_eq!((m.emissive_intensity, m.emissive, m.color), (light, color(0xffca48), color(0xffca48)));
        }
        assert_eq!(kit.material(lit(&kit, 0xffca48, LightMode::Night, true)).emissive_intensity, 0.);
        assert_eq!(darker(0xff8000), 0x8c4600);
    }
}
