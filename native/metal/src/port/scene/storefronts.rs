//! src/scene/storefronts.ts
use crate::canvas::{self, Align, Baseline, Font, Pen, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::material::{Blending, Mat, Material, Surfaces, mat};
use crate::model::Draw;
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::materials::LightMode;
use crate::scene::seoul_facades::SeoulBlock;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::street_finish::on_street;
use crate::texture::Texture;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

// © OpenStreetMap contributors, Geofabrik Korea extract (ODbL 1.0).
// Ground-level shop=convenience nodes matched inside low-rise footprints
// within 220 m of surface sections. Edges and offsets are estimates from
// the nearest clear road frontage. No random substitution on other blocks.
// Brand indices are GS25, CU, 7-Eleven and emart24 respectively.
// Fields: x, z, brand, edge, offset and the OpenStreetMap node.
#[rustfmt::skip]
pub const SHOPS: [(i32, i32, usize, u8, i32, u64); 125] = [
(-42661, 8167, 1, 1, 9, 14098684032), (-26661, 16400, 1, 0, -6, 7916403885), (-26603, 16071, 2, 2, 0, 11205652491),
(-26512, 11329, 1, 0, 1, 4430414724), (-26112, 11418, 2, 0, -4, 4432237893), (-25118, 11364, 0, 0, -9, 2874031043),
(-22822, 8328, 0, 3, 0, 4520093260), (-22739, 8274, 1, 2, 0, 4520093269), (-21117, 23604, 0, 3, 0, 12686152037),
(-21064, 23641, 3, 3, 0, 12686045037), (-21000, 23671, 3, 2, -1, 12686143474), (-20755, 8546, 0, 1, 2, 12768340370),
(-19911, 8893, 1, 1, 0, 12133371169), (-19902, 8763, 0, 1, 3, 12133410945), (-19822, 8786, 2, 0, 1, 12133381094),
(-14963, 8969, 1, 0, -6, 4631389335), (-14768, 8889, 1, 3, 0, 6269451124), (-13560, 8090, 0, 3, 0, 13911614711),
(-12626, 27529, 3, 0, 14, 8123964117), (-12445, 27592, 2, 1, 3, 8088182319), (-10844, 30528, 3, 0, -2, 10788313291),
(-10360, 8183, 1, 3, -5, 6884077968), (-9608, -4169, 0, 3, 0, 11158751496), (-7922, 11124, 2, 2, -26, 13269650802),
(-7846, -2224, 1, 0, -1, 13911615369), (-7791, 6700, 2, 2, -4, 13911614661), (-7370, 7781, 1, 2, 3, 13911615243),
(-6733, 9102, 2, 1, 0, 13091179634), (-5828, 5385, 1, 0, 0, 14423778248), (-5811, 1871, 2, 3, 0, 12172303605),
(-5798, -232, 1, 1, 0, 13911615141), (-5549, 1885, 0, 2, 1, 13911615085), (-5004, 165, 2, 0, 0, 13911612605),
(-4822, 54, 0, 1, 0, 13911615125), (-4793, 178, 0, 0, -2, 6434867088), (-4651, -63, 0, 2, 1, 5193873021),
(-4578, 6015, 0, 0, 0, 4826201923), (-4497, 436, 0, 2, 2, 5836107743), (-4153, 389, 0, 2, -6, 4427725288),
(-3614, 856, 3, 0, -1, 13204403887), (-3504, 831, 2, 1, 0, 13229977766), (-3100, 21578, 0, 0, 0, 13092555773),
(-3083, 5900, 0, 2, -2, 6451244592), (-566, 2299, 0, 1, 0, 12850217027), (-429, 858, 2, 2, -1, 5968463890),
(-427, 2616, 1, 1, 6, 8493489283), (364, 29844, 0, 2, -7, 12804549697), (454, 7981, 1, 2, 3, 12816429067),
(1147, 5035, 0, 2, -1, 12850216844), (5181, 1521, 0, 2, 2, 13911616178), (5457, 128, 1, 3, 1, 13911616171),
(5630, -18841, 1, 2, 4, 13150145825), (5745, 1979, 1, 3, 0, 13911616127), (5750, 1054, 2, 3, 0, 13911612616),
(5773, -18510, 0, 0, 2, 13159361468), (5778, -18239, 0, 0, 6, 8670750764), (5784, -17909, 1, 0, -4, 8333771359),
(5802, -18848, 0, 0, -1, 13325815183), (5816, -18584, 1, 1, 0, 13158480956), (5828, -18972, 2, 0, 1, 13325812862),
(5834, 2090, 3, 0, -9, 13911616111), (5838, -18903, 1, 3, 4, 13342324662), (5876, -13496, 2, 0, -1, 13911615524),
(5908, -11359, 2, 2, 1, 13911615605), (5984, -9843, 0, 2, -3, 13911615629), (5987, -17757, 2, 1, 2, 2952531144),
(5996, -17091, 2, 0, 1, 13241136493), (6078, -17499, 2, 3, -2, 9025841759), (6083, -19459, 0, 2, 6, 12998614808),
(6110, -18794, 3, 1, 0, 13190701669), (6113, -1707, 1, 0, -3, 10121665515), (6143, -16693, 1, 0, 5, 12466395110),
(6162, -17592, 0, 0, 3, 13255480328), (6163, -18440, 0, 1, 1, 13451686421), (6169, -18321, 3, 3, -3, 13190666359),
(6221, -25171, 2, 0, 1, 10127848612), (6293, -17691, 0, 0, 0, 9027892505), (6294, -17790, 1, 2, 15, 2952531147),
(6307, -9691, 1, 1, 0, 13911615571), (6601, -1894, 1, 2, 0, 13911614583), (7158, 2451, 1, 0, 4, 7494129013),
(7189, -2536, 1, 3, 0, 10286224308), (7338, -2606, 2, 2, 3, 2246875399), (7411, -10091, 0, 2, -1, 13911615401),
(7428, -31172, 3, 0, -6, 11733892392), (7452, -31217, 1, 3, 0, 14000127564), (7519, -3172, 0, 1, -3, 13011666103),
(7579, -20199, 1, 0, -16, 6701160130), (7654, -5622, 0, 3, 0, 1795190691), (7654, -5181, 3, 0, 0, 13589066141),
(7690, -5279, 1, 0, -2, 13589066038), (7701, -3137, 1, 1, -10, 9776217529), (7717, -5228, 0, 3, 1, 11042953897),
(7759, -4550, 2, 1, 0, 13016709397), (7764, 2629, 1, 2, -2, 13911616069), (7780, -5565, 3, 3, 0, 13009430715),
(7820, -5476, 1, 0, 0, 13009430571), (7951, 2761, 2, 0, -1, 13911612559), (8023, -20549, 0, 0, 8, 10956482824),
(8069, 2939, 2, 0, 3, 13911615978), (8150, 2919, 1, 1, 3, 13911616085), (8323, -3167, 3, 0, -1, 13911614840),
(8353, -3253, 1, 2, 5, 10013753922), (8544, 3069, 0, 3, -5, 11365610922), (9191, 3255, 1, 2, -1, 13911616001),
(9335, 3046, 2, 2, -1, 3731383525), (9368, 3293, 1, 1, 0, 10829592351), (9462, -3263, 2, 1, 0, 13118183139),
(9525, -3409, 0, 0, -1, 13911612936), (9628, -19653, 1, 1, -1, 10950822163), (9634, -18588, 0, 3, 1, 4629402046),
(9987, -3793, 1, 1, 0, 9760987640), (10249, -4027, 0, 1, 0, 9701489390), (10360, -3706, 0, 3, 0, 8148136717),
(10892, -5498, 1, 2, 2, 13911615899), (11307, -4586, 0, 3, -1, 11040279126), (20203, -2288, 1, 3, 0, 10252724309),
(20277, -2505, 0, 1, 0, 13418874394), (20445, -2381, 2, 0, 0, 10261832612), (32405, 23648, 0, 2, 9, 12536249283),
(45562, 8220, 0, 3, 0, 9598705611), (45717, 8434, 1, 0, 5, 9598822639), (45788, 8384, 2, 2, 5, 9934984444),
(47422, -27614, 2, 2, 0, 11483938042), (47446, -27951, 2, 0, 0, 11490255755),
];
static LOCATIONS: LazyLock<HashMap<(i32, i32), usize>> =
    LazyLock::new(|| SHOPS.iter().enumerate().map(|(i, s)| ((s.0, s.1), i)).collect());
static AWNING: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
static POOL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(PlaneGeometry(&[]).bound()));
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub x: f64,
    pub z: f64,
    pub angle: f64,
    pub width: f64,
    pub brand: usize,
}
pub fn storefront_site(row: &SeoulBlock, height: f64) -> Option<Site> {
    let SeoulBlock { x, z, w, l, yaw, .. } = *row;
    let shop = LOCATIONS.get(&(x as i32, z as i32)).map(|i| SHOPS[*i])?;
    if row.kind == 1. || row.kind == 3. || row.outline.is_some() || height < 4.5 || height > 26. || row.floors > 7. {
        return None;
    }
    let (_, _, brand, edge, offset, _) = shop;
    let offset = offset as f64;
    let angle = yaw * 0.001 + (edge as f64 - 2.) * js::PI / 2.;
    let (dx, dz) = (js::cos(angle), js::sin(angle));
    let (length, depth) = if edge % 2 != 0 { (l, w) } else { (w, l) };
    let width = js::min(10.6, length - 1.);
    if width < 7. || depth < 6. || js::abs(offset) + width / 2. >= length / 2. {
        return None;
    }
    Some(Site { x: x + dx * offset - dz * depth / 2., z: z + dz * offset + dx * depth / 2., angle, width, brand })
}

// Shopfront photo references. All lettering, posters and goods are drawn here.
// GS25 https://www.fnnews.com/news/202308150501040933
// CU https://www.mk.co.kr/en/business/11011929
// 7-Eleven https://www.koreanwonexchange.jp/exchange/wowpass/407/
// emart24 https://www.seoulnavi.com/shop/3266/
const PANELS: [u32; 4] = [0x2d3037, 0x663589, 0x303738, 0x494b52];
const ACCENTS: [u32; 4] = [0x38c6e3, 0xaadc23, 0xe8492d, 0xffaf16];
struct Sheet(Arc<Texture>);
fn graphics(c: &Pen) {
    let rand = random(18279.);
    let rect = |x: f64, y: f64, w: f64, h: f64, col: canvas::Color| {
        c.set_fill_style(col);
        c.fill_rect(x, y, w, h);
    };
    let label = |x: f64, y: f64, size: f64, col: canvas::Color, text: &str, width: f64| {
        c.set_font(Font::new(&["Arial", "Seoul", "sans-serif"], 900, size));
        c.set_fill_style(col);
        c.set_text_align(Align::Center);
        c.set_text_baseline(Baseline::Middle);
        c.fill_text(text, x, y, width);
    };
    let pill = |x: f64, y: f64, w: f64, h: f64, color: canvas::Color| {
        c.set_fill_style(color);
        c.begin_path();
        c.round_rect(x, y, w, h, h * 0.5);
        c.fill();
    };
    let white = css("#f9ffff");
    let cyan = css("#59d4ee");
    let lime = css("#b2e51c");
    let gold = css("#ffb41c");
    for i in (0..4).map(f64::from) {
        c.save();
        c.translate(0., i * 96.);
        rect(0., 0., 1024., 96., [css("#282b31"), css("#692b90"), css("#292f31"), css("#43464d")][i as usize]);
        c.set_shadow_color(css("#15151a"));
        c.set_shadow_blur(3.);
        c.set_shadow_offset_y(3.);
        if i == 0. {
            for x in [38., 615.] {
                rect(x, 20., 252., 16., cyan);
                rect(if x == 38. { x } else { x + 236. }, 20., 16., 54., cyan);
            }
            label(403., 52., 83., white, "GS", 102.);
            label(499., 52., 83., cyan, "25", 91.);
            label(964., 32., 40., white, "GS", 80.);
            label(964., 68., 42., cyan, "25", 80.);
        } else if i == 1. {
            pill(22., 23., 177., 52., lime);
            pill(350., 25., 535., 48., lime);
            label(110., 51., 29., css("#572784"), "Nice to", 141.);
            label(273., 52., 79., white, "CU", 108.);
            pill(918., 16., 94., 63., white);
            label(965., 50., 47., css("#6e2387"), "CU", 81.);
        } else if i == 2. {
            for x in [15., 680., 921.] {
                for (i, col) in [css("#ff8625"), css("#009b68"), css("#eb3227")].into_iter().enumerate() {
                    rect(x, 12. + i as f64 * 27., if x == 921. { 86. } else { 208. }, 18., col);
                }
            }
            label(450., 53., 77., white, "7-ELEVEN", 343.);
            rect(944., 6., 43., 84., white);
            label(965., 47., 88., css("#f54d22"), "7", 47.);
        } else {
            label(408., 53., 80., white, "mart", 144.);
            label(315., 53., 83., gold, "e", 42.);
            label(522., 53., 81., gold, "24", 82.);
            label(745., 51., 22., white, "이마트24 편의점", 184.);
            label(964., 33., 43., gold, "e", 72.);
            label(964., 68., 47., gold, "24", 79.);
        }
        c.restore();
    }
    let wrapper = [
        css("#b52a1b"),
        css("#49976e"),
        css("#155c92"),
        css("#df911d"),
        css("#ebdcca"),
        css("#af5130"),
        css("#daca41"),
        css("#557f92"),
        css("#b2cc5a"),
    ];
    // Sparse highlights, label bands and price tickets still read at a distance.
    let rack = |x: f64, y: f64, w: f64, h: f64, count: f64, cold: bool| {
        rect(x, y, w, h, css("#2b3436"));
        let pitch = h / count;
        for row in (0..count as i32).map(f64::from) {
            let floor = y + (row + 1.) * pitch;
            let mut col = x + 4.;
            while col < x + w - 9. {
                let width = js::min(x + w - 3. - col, (0.19 + rand.next() * 0.21) * pitch);
                let tint = wrapper[(rand.next() * wrapper.len() as f64) as usize];
                let tall = pitch * (0.52 + rand.next() * 0.26);
                let mut k = 0.;
                // The limit is drawn again for every item.
                while k < 1. + rand.next() * 3. && col + width <= x + w - 2. {
                    rect(col, floor - tall - 4., width - 1., tall, tint);
                    if cold {
                        rect(col + width * 0.24, floor - tall - 7., width * 0.5, 4., css("#d9e6ed"));
                    }
                    rect(
                        col + 1.,
                        floor - tall * 0.63 - 4.,
                        width - 2.,
                        tall * 0.24,
                        if rand.next() < 0.68 { css("#fbf1cfb0") } else { css("#1b273a9c") },
                    );
                    rect(col + 1., floor - tall - 3., 1.3, tall * 0.8, css("#ffffff68"));
                    col += width;
                    k += 1.;
                }
            }
            rect(x, floor - 4., w, 3., css("#a4afae"));
            let mut i = 6.;
            while i < w - 10. {
                rect(x + i, floor - 4., 8., 3., css("#ffdd62"));
                i += 19.;
            }
        }
        if cold {
            rect(x, y, 2., h, css("#e0ebe9"));
            rect(x + 3., y, w - 6., 4., css("#f6ffff"));
            rect(x + 3., y + 4., w - 5., h - 5., css("#9ee3ff28"));
        }
    };
    // Back wall, refrigerator doors, central aisle and reflected light strips.
    rect(0., 384., 1024., 276., css("#a4abac"));
    for j in (0..4).map(f64::from) {
        for i in (0..7).map(f64::from) {
            let x = 600. + (i - 4.) * 180. * (1. - 0.16 * j);
            rect(x, 391. + j * 16., 116. - j * 16., 6. - j, css("#f8ffff"));
        }
    }
    for j in (0..15).map(f64::from) {
        rack(j * 69., 451., 68., 163., 6., true);
    }
    rect(0., 614., 1024., 46., css("#9a9184"));
    for j in (0..8).map(f64::from) {
        rect(12. + j * 134., 625., 76., 9., css("#d4d9c744"));
    }
    for i in (0..2).map(f64::from) {
        rack(3. + i * 512., 664., 506., 211., 5., i == 1.);
    }
    for (i, title) in ["1+1", "2+1", "커피", "택배"].into_iter().enumerate() {
        let x = i as f64 * 148. + 3.;
        rect(x, 884., 141., 138., white);
        rect(x + 4., 888., 133., 68., [css("#ad2c2b"), css("#24506e"), css("#603725"), css("#24705d")][i]);
        label(x + 69., 925., 53., white, title, 116.);
        label(x + 69., 990., 24., css("#223341"), ["행사 상품", "이달의 추천", "갓 내린 커피", "접수 가능"][i], 118.);
    }
}
fn material(kit: &Surfaces, mode: LightMode) -> Mat {
    let (name, emissive_intensity) = match mode {
        LightMode::Night => ("Convenience stores night", 1.38),
        LightMode::Dusk => ("Convenience stores dusk", 0.96),
        LightMode::Day => ("Convenience stores day", 0.31),
    };
    let key = mat(name);
    if kit.has(key) {
        return key;
    }
    let map = kit.memo.get(|| Sheet(Arc::new(canvas_map(1024., 1024., |c, _, _| graphics(c))))).0.clone();
    let lit = Material { map: Some(map.clone()), roughness: 0.62, emissive_map: Some(map), ..Material::standard() };
    kit.set(name, Material { emissive: color(0xffffff), emissive_intensity, ..lit })
}
/// The pool of light in front of a door after dark, shared by its module.
pub(super) fn glow(kit: &Surfaces, name: &str, opacity: f64) -> Mat {
    let key = mat(name);
    if !kit.has(key) {
        let map = kit.material(Mat::SHADOW).map.clone();
        let glow = Material { map, transparent: true, opacity, ..Material::basic() };
        kit.set(name, Material { blending: Blending::Additive, depth_write: false, ..glow });
    }
    key
}

// One indexed draw for all illustrated surfaces on a streamed block. The
// frames, glass and lamps use the existing instanced city materials.
#[derive(Default)]
pub struct Storefronts {
    geometry: Geometry,
    material: Option<Mat>,
}
impl Storefronts {
    pub fn add(&mut self, b: &Batch, s: &Site, ceiling: f64, land: &dyn Land, mode: LightMode) -> bool {
        let Site { x, z, angle, width: w, brand } = *s;
        let dx = js::cos(angle);
        let dz = js::sin(angle);
        if land.on_track(x, z, w + 1., 4., angle) || land.water(x, z) {
            return false;
        }
        let ax = |u: f64, v: f64| x + dx * u - dz * v;
        let az = |u: f64, v: f64| z + dz * u + dx * v;
        let mut grades = vec![];
        for u in [-w * 0.5, 0., w * 0.5] {
            // The projecting sign reaches 1.855 m from the façade.
            if on_street(&b.kit, ax(u, 1.86), az(u, 1.86), 0.12) {
                return false;
            }
            for v in [0., 1.86] {
                grades.push(pavement(land, ax(u, v), az(u, v)));
            }
        }
        let high = js::max_of(grades.iter().copied());
        let low = js::min_of(grades);
        let y = high + 0.12;
        let h = js::min(3.77, ceiling - y);
        if high - low > 0.59 || h < 2.74 {
            return false;
        }
        self.material = Some(material(&b.kit, mode));
        let box_ = |key: Mat, u: f64, v: f64, t: f64, width: f64, depth: f64, height: f64, color: u32| {
            b.block(key, ax(u, v), y + t, az(u, v), width, height, depth, color, -angle)
        };
        let mut panel = |u: f64, v: f64, t: f64, width: f64, height: f64, [a, r, c, d]: [f64; 4], turn: f64| {
            let Geometry { vertices, indices, .. } = &mut self.geometry;
            let index = vertices.len() as u32;
            let center_x = ax(u, v);
            let center_z = az(u, v);
            let e = js::cos(angle + turn);
            let f = js::sin(angle + turn);
            for q in [-1., 1.] {
                for k in [-1., 1.] {
                    let at = [center_x + e * k * width * 0.5, y + t + q * height * 0.5, center_z + f * k * width * 0.5];
                    let u = (a + if k < 0. { 1. } else { c - 1. }) / 1024.;
                    vertices.push(Vertex::at(at, [u, 1. - (r + if q > 0. { 1. } else { d - 1. }) / 1024.]));
                }
            }
            indices.extend([index, index + 1, index + 2, index + 1, index + 3, index + 2]);
        };
        let number = brand as f64;
        let shell = PANELS[brand];
        let trim = ACCENTS[brand];
        let frame = 0x343b40;
        let lintel = h - 0.79;
        let half = w * 0.5;
        // Raised skirt follows the high corner and extends into the low one.
        let depth = y - low + 0.18;
        box_(Mat::BASE, 0., 0.76, -depth * 0.5, w + 0.06, 1.56, depth, 0x96938f);
        box_(Mat::BASE, 0., 0.61, 0.02, w, 1.22, 0.04, 0xbebdb3);
        panel(0., 0.045, lintel * 0.5, w - 0.12, lintel, [1., 385., 1021., 274.], 0.);
        // Real depth between refrigerated wall, freestanding gondolas and glass.
        let door = w * [0.17, -0.13, -0.06, 0.11][brand];
        let opening = 1.68;
        for side in [-1., 1.] {
            let end = door + side * opening * 0.5;
            let span = half - side * end - 0.29;
            let mid = end + side * (span * 0.5 + 0.09);
            let rack_height = if span > 4. { 1.23 } else { 1.62 };
            box_(Mat::BASE, mid, 0.39, rack_height * 0.5, span, 0.43, rack_height, frame);
            let bays = js::max(1., js::round(span / 3.06));
            for i in (0..js::ceil(bays) as i32).map(f64::from) {
                let center = mid + span * ((i + 0.5) / bays - 0.5);
                let drinks = (number + i + (if side > 0. { 1. } else { 0. })) % 2.;
                panel(
                    center,
                    0.615,
                    rack_height * 0.5,
                    span / bays - 0.04,
                    rack_height - 0.04,
                    [3. + 512. * drinks, 665., 506., 209.],
                    0.,
                );
            }
            for i in (0..=5).map(f64::from) {
                box_(Mat::BASE, mid, 0.63, i * rack_height / 5., span, 0.097, 0.024, 0x96958c);
            }
            box_(
                Mat::BASE,
                side * (half - 0.1),
                0.45,
                lintel * 0.5,
                0.22,
                0.91,
                lintel,
                if brand == 2 { trim } else { shell },
            );
            box_(Mat::BASE, end, 0.84, lintel * 0.5, 0.086, 0.14, lintel, if brand == 3 { trim } else { frame });
            let count = js::ceil(span / 1.46);
            for i in (1..count as i32).map(f64::from) {
                box_(Mat::BASE, end + side * i * span / count, 0.835, lintel * 0.5, 0.041, 0.085, lintel, frame);
            }
            box_(Mat::GLASS, mid, 0.791, lintel * 0.5, span + 0.08, 0.013, lintel - 0.07, 0x99b8c0);
            box_(Mat::BASE, mid, 0.86, 0.12, span + 0.1, 0.1, 0.23, frame);
            box_(Mat::BASE, mid, 0.85, lintel - 0.25, span + 0.1, 0.08, 0.055, frame);
            panel(
                end + side * 0.49,
                0.862,
                0.86,
                0.58,
                0.62,
                [3. + (if side < 0. { number } else { (number + 2.) % 4. }) * 148., 884., 141., 138.],
                0.,
            );
        }
        box_(Mat::GLASS, door, 0.713, lintel * 0.5, opening - 0.04, 0.018, lintel, 0xc4e4e7);
        box_(Mat::BASE, door, 0.752, lintel * 0.5, 0.046, 0.058, lintel, frame);
        for side in [-1., 1.] {
            box_(Mat::STEEL, door + side * 0.106, 0.805, 1.05, 0.029, 0.057, 0.62, 0xafbcbe);
            box_(Mat::PAINT, door + side * 0.43, 0.764, 1.29, 0.71, 0.016, 0.085, trim);
        }
        // Fascia, canopy, underside lighting and double-faced projecting sign.
        box_(Mat::BASE, 0., 0.55, h - 0.395, w, 1.12, 0.79, shell);
        panel(0., 1.124, h - 0.395, w - 0.1, 0.767, [3., number * 96. + 2., 900., 92.], 0.);
        box_(Mat::BASE, 0., 1.23, lintel - 0.052, w + 0.06, 0.62, 0.1, if brand == 1 { shell } else { frame });
        box_(Mat::PAINT, 0., 1.55, lintel - 0.076, w + 0.06, 0.04, 0.084, trim);
        box_(
            Mat::LIGHT,
            0.,
            1.28,
            lintel - 0.108,
            w * 0.91,
            0.073,
            0.025,
            if mode == LightMode::Day { 0xfff5db } else { 0xfffcea },
        );
        if brand == 1 {
            let rotation = *Quaternion::default().set_from_euler(Euler::ordered(0.51, -angle, 0., Order::YXZ));
            let centre = v3(ax(door, 1.16), y + lintel - 0.21, az(door, 1.16));
            let lid = *Matrix4::new().compose(centre, rotation, v3(opening + 0.44, 0.09, 1.21));
            b.add(&AWNING, Mat::BASE, &lid, 0x813d85);
            box_(Mat::BASE, door, 1.68, lintel - 0.53, opening + 0.44, 0.06, 0.16, 0x79357b);
        }
        let sign = -half + 0.55;
        box_(Mat::BASE, sign, 1.47, h - 0.52, 0.145, 0.77, 0.76, shell);
        for side in [-1., 1.] {
            panel(
                sign + 0.077 * side,
                1.47,
                h - 0.52,
                0.713,
                0.713,
                [912., number * 96. + 1., 105., 94.],
                -side * js::PI * 0.5,
            );
        }
        if mode != LightMode::Day {
            let (name, opacity) =
                if mode == LightMode::Night { ("Shop entrance night", 0.34) } else { ("Shop entrance dusk", 0.14) };
            let key = glow(&b.kit, name, opacity);
            // Sample the visible terrain, not the height at the building's centre.
            let ground = |u: f64, v: f64| pavement(land, ax(u, v), az(u, v));
            let sx = ground(w * 0.5, 1.8) - ground(-w * 0.5, 1.8);
            let sz = ground(0., 4.8) - ground(0., -1.2);
            let floor = *Matrix4::new().set([
                dx * w,
                dz * 6.,
                0.,
                ax(0., 1.8),
                sx,
                -sz,
                1.,
                ground(0., 1.8) + 0.055,
                dz * w,
                -dx * 6.,
                0.,
                az(0., 1.8),
                0.,
                0.,
                0.,
                1.,
            ]);
            b.add(&POOL, key, &floor, 0xffeec4);
        }
        true
    }
    pub fn finish(&mut self, b: &Batch) {
        let Some(material) = self.material.take() else { return };
        let mut g = std::mem::take(&mut self.geometry);
        g.has.uv = true;
        b.push(Draw::new(g.compute_vertex_normals().bound(), material));
    }
}

/// What the comparisons of the street furniture share with the cases.
#[cfg(test)]
pub(super) mod testing {
    use super::*;
    use crate::canvas::Pen;
    use crate::course::{Course, Track, TrackStop};
    use crate::lines::Line;
    use crate::memo::Memo;
    use crate::oracle::Value;
    use crate::scene::land::Surface;

    /// `land` of city-kit.mjs, or the even slope of the stalls.
    pub struct Ground {
        pub even: bool,
        memo: Memo,
    }
    impl Ground {
        pub fn new(even: bool) -> Self {
            Self { even, memo: Memo::default() }
        }
    }
    impl Surface for Ground {
        fn ground(&self, x: f64, z: f64) -> f64 {
            if self.even { 20. + 0.0021 * x - 0.0013 * z } else { 20. + 0.02 * (x % 100.) + 0.015 * (z % 70.) }
        }
    }
    impl Land for Ground {
        fn memo(&self) -> &Memo {
            &self.memo
        }
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn planting_clear(&self, _: f64, _: f64, _: f64) -> bool {
            true
        }
    }
    pub fn mode(v: &Value) -> LightMode {
        match v.text() {
            "night" => LightMode::Night,
            "dusk" => LightMode::Dusk,
            _ => LightMode::Day,
        }
    }
    /// A batch on a short straight line; nothing here follows the track.
    pub fn batch() -> Batch {
        let stop = |d: f64| TrackStop { d, ..TrackStop::default() };
        let track = Arc::new(Track {
            path: vec![[0., 0., 0.], [1000., 0., 1000.]],
            stops: vec![stop(0.), stop(1000.)],
            zones: vec![[0., 0., 80.], [1000., 0., 80.]],
            profile: vec![[0., 0., 0.], [1000., 0., 0.]],
            ..Track::default()
        });
        let line = Arc::new(Line { code: "K2".into(), ..Line::default() });
        let course = Course::new(&line, 1., &[("K2".to_string(), [track.clone(), track])].into());
        Batch::new(&Arc::new(course), &Surfaces::open(), "")
    }
    pub fn block(v: &Value) -> SeoulBlock {
        let n = v["n"].nums();
        SeoulBlock {
            x: n[0],
            z: n[1],
            w: n[2],
            l: n[3],
            yaw: n[4],
            h: n[5],
            kind: n[6],
            floors: n[7],
            number: n[8],
            outline: v["outline"].some().map(Value::nums),
        }
    }
    /// The model of a batch beside `finished` of city-kit.mjs. Sheets of
    /// their own carry the number of their texture at the end of the name.
    pub fn finished(b: Batch) -> [(&'static str, Value); 2] {
        let kit = b.kit.clone();
        let model = b.finish();
        let mut keys: Vec<Mat> = vec![];
        for d in &model.draws {
            if !keys.contains(&d.material) {
                keys.push(d.material);
            }
        }
        for k in &keys {
            kit.edit(*k, false, |m| m.name = m.name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end().into());
        }
        let materials = keys.iter().map(|k| Value::from(&*kit.material(*k))).collect();
        [("draws", crate::oracle::model(&model, &kit)), ("materials", Value::List(materials))]
    }
    /// The drawings of the sheets in a model, in the order of its draws.
    pub fn sheets(b: Batch) -> Vec<Arc<Texture>> {
        let kit = b.kit.clone();
        let of = |d: &Draw| kit.material(d.material).map.clone().filter(|_| d.instances.is_empty());
        b.finish().draws.iter().filter_map(of).collect()
    }
    /// "same", or the first call that differs from the operations of the web.
    pub fn drawn(w: f64, h: f64, draw: impl FnOnce(&Pen), ops: &Value) -> Value {
        let pen = Pen::new(w, h).traced();
        draw(&pen);
        compare(&pen, ops)
    }
    pub fn compare(pen: &Pen, ops: &Value) -> Value {
        let ops = serde_json::from_str(ops.text()).unwrap();
        seoul_canvas::trace::compare(pen, &ops, &seoul_canvas::trace::NoPictures)
            .map_or_else(Value::from, |()| "same".into())
    }
}
#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;
    use crate::oracle::{Value, check};

    fn stores(v: &Value) -> (Batch, Vec<Value>) {
        let (b, land, mut fronts, mut kept) = (batch(), Ground::new(false), Storefronts::default(), vec![]);
        for row in v["rows"].list() {
            if let Some(site) = storefront_site(&block(row), 9.) {
                let ceiling =
                    crate::scene::land::Surface::ground(&land, site.x, site.z) + 3.2 + kept.len() as f64 % 4. * 0.35;
                kept.push(fronts.add(&b, &site, ceiling, &land, mode(&v["mode"])).into());
            }
        }
        fronts.finish(&b);
        (b, kept)
    }
    fn tile(t: &Value) -> Batch {
        let (b, land, mut shops) = (batch(), Ground::new(false), crate::scene::shopfronts::Shopfronts::default());
        for v in t["rows"].list() {
            let row = block(v);
            let sites = crate::scene::shop_map::shops_at(row.x, row.z);
            let layout = crate::scene::shopfronts::shop_layout(&row, sites, v["floors"].num());
            let skirt = crate::scene::land::Surface::ground(&land, row.x, row.z) + 0.4;
            shops.add(&b, &layout, skirt, 3.1, &land, mode(&t["mode"]));
        }
        shops.finish(&b);
        b
    }
    fn each(v: &Value, f: impl Fn(&Value) -> Value) -> Value {
        Value::List(v.list().iter().map(f).collect())
    }

    #[test]
    fn same_as_web() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public/data/seoul-shops.bin");
        crate::scene::shop_map::load_shop_map(&std::fs::read(file).unwrap()).unwrap();
        check("scene/shops", |case, input| match case {
            "sites" => each(input, |v| {
                let site = storefront_site(&block(v), v["h"].num());
                site.map(|s| [s.x, s.z, s.angle, s.width, s.brand as f64]).into()
            }),
            "layouts" => each(input, |v| {
                let row = block(v);
                let sites = crate::scene::shop_map::shops_at(row.x, row.z);
                let layout = crate::scene::shopfronts::shop_layout(&row, sites, v["floors"].num());
                Value::List(layout.iter().map(|s| s.value()).collect())
            }),
            "stores" => each(input, |v| {
                let (b, kept) = stores(v);
                let [draws, materials] = finished(b);
                Value::object([("kept", kept.into()), draws, materials])
            }),
            "tiles" => each(input, |t| Value::object(finished(tile(t)))),
            "drawings" => {
                let same = |t: &Arc<Texture>, ops: &Value| {
                    let crate::texture::Image::Canvas(c) = &t.image else { panic!("no canvas") };
                    compare(&c.pen, ops)
                };
                let tiles = each(&input["tiles"], |t| {
                    let sheets = sheets(tile(t));
                    assert_eq!(sheets.len(), t["ops"].list().len());
                    Value::List(sheets.iter().zip(t["ops"].list()).map(|(s, ops)| same(s, ops)).collect())
                });
                Value::object([("tiles", tiles), ("store", drawn(1024., 1024., graphics, &input["store"]))])
            }
            _ => panic!("{case}"),
        });
    }
}
