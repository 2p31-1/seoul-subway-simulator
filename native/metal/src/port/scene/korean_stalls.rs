//! src/scene/korean-stalls.ts
use crate::canvas::{Align, Baseline, Font, Gradient, Ink, Pen, Stack, canvas_map, css, rgba};
use crate::geom::*;
use crate::js;
use crate::material::{Blending, Mat, Material, Surfaces, WEB_LOOK, mat};
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::props::form::finishes;
use crate::scene::props::weathered::OPEN;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::street_finish::{LED, after_dark};
use std::fmt;
use std::sync::{Arc, LazyLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Cup,
    Pocha,
    Cloth,
    Fruit,
}
impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Cup => "cup",
            Self::Pocha => "pocha",
            Self::Cloth => "cloth",
            Self::Fruit => "fruit",
        })
    }
}
struct Row {
    kind: Kind,
    x: f64,
    z: f64,
    angle: f64,
    width: f64,
    depth: f64,
    count: f64,
}

// Same metre grid as seoul-streets. The centres and frontage directions are
// fitted to the mapped street edges. Module counts/widths are estimates, not
// a vendor register. Positive local az is the customer side.
#[rustfmt::skip]
const ROWS: [Row; 6] = [
  // 노량진로 174–178. The perforated steel BACK faces the railway.
  // https://korean.visitkorea.or.kr/detail/ms_detail.do?cotid=e334df57-cdd3-4b6c-80fc-e38284021042
  // https://map.kakao.com/?panoid=1212071323&pan=196&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=487963.0&urlY=1115042.0
  // https://map.kakao.com/?panoid=1212071332&pan=181&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=488036.0&urlY=1115022.0
  // Keep a walking aisle between the counters and the simplified blocks.
  Row { kind: Kind::Cup, x: -2875.31, z: 5820.91, angle: 0.247, width: 3.25, depth: 1.42, count: 5. }, 
  Row { kind: Kind::Cup, x: -2849.9, z: 5828.65, angle: 0.282, width: 3.25, depth: 1.42, count: 6. }, 
  // 석계역 1번 출구. The low row along the west side of the railway.
  // https://map.kakao.com/?panoid=1197569988&pan=105&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=514400.0&urlY=1143308.0
  // https://dalsoon-jang.tistory.com/211
  Row { kind: Kind::Pocha, x: 7718., z: -5491., angle: 1.268, width: 6.2, depth: 4.65, count: 3. }, 
  // 동인천역 북광장 중앙시장, 양키시장 아치 옆. Bedding at the corner.
  // https://map.kakao.com/?panoid=1214030454&pan=186&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=418774.0&urlY=1104736.0
  Row { kind: Kind::Cloth, x: -30533., z: 10003., angle: 0.833 - js::PI, width: 5.4, depth: 4.2, count: 3. }, 
  // 송현시장 west approach (OSM 870799834). The red parasol and fruit
  // crates are on the north shopfront, clear of the narrow lane.
  // https://map.kakao.com/?panoid=1214032075&pan=82.2&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=418983.0&urlY=1104946.0
  // Red valance, parasol, produce crates and curb, August 2026:
  // https://map.kakao.com/?panoid=1214032085&pan=335&zoom=0&map_type=TYPE_MAP&map_attribute=ROADVIEW&urlX=419033.0&urlY=1104948.0
  Row { kind: Kind::Fruit, x: -30427., z: 9906.98, angle: -0.032, width: 3.1, depth: 1.76, count: 1. }, 
  // Leave the utility pole between the parasol and the other two counters.
  Row { kind: Kind::Fruit, x: -30421.6, z: 9906.81, angle: -0.032, width: 3.1, depth: 1.76, count: 2. },
];

// Only the app has these. Goods and clothes under awnings below the viaduct of
// Guro Digital Complex, at the crossing towards Sindaebang (#15037 to #15041).
// They stand on both sides of an aisle there. Between the two roads of the map
// is room for one, clear of the piers. Number and widths are estimates.
const BELOW: [Row; 1] = [Row { kind: Kind::Cloth, x: -6660.01, z: 8992.58, angle: -3.1071, width: 5.4, depth: 4.2, count: 3. }];

static ROOF: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
static ROUND: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(SphereGeometry(&[0.5, 8., 5.]).bound()));
static PARASOL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(ConeGeometry(&[0.5, 1., 8.]).bound()));
static CYLINDER: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 10.]).bound()));
static SIGN_FACE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(PlaneGeometry(&[]).bound()));
static PRODUCE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(IcosahedronGeometry(0.5, 1).bound()));
fn menus(kind: Kind) -> [&'static str; 3] {
    match kind {
        Kind::Cup => ["컵밥  •  볶음밥", "김치제육  컵밥", "덮밥  •  라면"],
        Kind::Pocha => ["산오징어   물회   꼼장어", "닭발   오돌뼈   잔치국수", "모둠회   해물파전   조개탕"],
        Kind::Fruit => ["청과", "야채", "송현재래시장"],
        Kind::Cloth => ["이불  •  침구", "생활 잡화", "원단  •  홈패션"],
    }
}

const LETTERS: Stack = &["Apple SD Gothic Neo", "Malgun Gothic", "sans-serif"];
fn draw_valance(ctx: &Pen, w: f64, h: f64, kind: Kind, index: f64) {
    let title = menus(kind)[(index % 3.) as usize];
    if kind == Kind::Fruit {
        ctx.set_fill_style(if index == 1. { css("#bd4220") } else { css("#ac1734") });
        ctx.fill_rect(0., 0., w, h);
        ctx.set_fill_style(css("#ffe9d5"));
        ctx.set_font(Font::new(LETTERS, 700, 37.));
        ctx.set_text_align(Align::Right);
        ctx.fill_text(title, w - 22., 46., None);
        return;
    }
    ctx.set_fill_style(if kind == Kind::Pocha {
        css("#f3e8d8")
    } else if kind == Kind::Cup {
        css("#852920")
    } else {
        css("#f9edb9")
    });
    ctx.fill_rect(0., 0., w, h);
    ctx.set_fill_style(if kind == Kind::Cup {
        css("#fff8da")
    } else if kind == Kind::Pocha {
        css("#352728")
    } else {
        css("#8f2318")
    });
    ctx.set_text_align(Align::Center);
    ctx.set_text_baseline(Baseline::Middle);
    ctx.set_font(Font::new(LETTERS, 700, 44.));
    ctx.fill_text(title, w / 2., 35., w - 20.);
}
// Reuse a small set of Korean valances across the row. Lettering describes
// the merchandise; it does not assign a fictitious business to an address.
fn valance(b: &Batch, kind: Kind, index: f64) -> Mat {
    let title = menus(kind)[(index % 3.) as usize];
    let name = format!("시장 {title}");
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(512., 64., |c, w, h| draw_valance(c, w, h, kind, index))), 0.72);
    }
    b.own_sign(key);
    key
}
fn draw_shelves(c: &Pen, kind: Kind) {
    let fill = |x: f64, y: f64, w: f64, h: f64, color: Ink| {
        c.set_fill_style(color);
        c.fill_rect(x, y, w, h);
    };
    fill(0., 0., 512., 160., css("#342a25"));
    let bar = kind == Kind::Pocha;
    let cloth = kind == Kind::Cloth;
    let goods = if cloth {
        [css("#9d8f8a"), css("#9a6458"), css("#6b7f81"), css("#e1c997")]
    } else if kind == Kind::Fruit {
        [css("#697542"), css("#a55031"), css("#a38548"), css("#77533d")]
    } else {
        [css("#43725c"), css("#556042"), css("#9c7137"), css("#8c4e39")]
    };
    for i in (0..3).map(f64::from) {
        let y = 41. + i * 49.;
        fill(0., y, 512., 5., css("#898074"));
        let width = if cloth {
            49.
        } else if bar {
            13.
        } else {
            25.
        };
        for j in (0..js::ceil(512. / width) as i32).map(f64::from) {
            let x = j * width + 1.;
            let h = 13. + ((i + 3.) * 17. + j * 13.) % 10.;
            let color = goods[((i + j * 3.) % 4.) as usize];
            fill(x, y - h, width - 2., h, color);
            if bar {
                fill(x + 4., y - h - 9., 4., 10., color);
            }
            fill(x, y - h * 0.68, width - 2., if bar { 7. } else { 3. }, css("#c1b39d"));
        }
    }
    for x in [0., 170., 340., 505.] {
        fill(x, 0., 7., 160., css("#5e534c"));
    }
    if bar || kind == Kind::Cup {
        for i in (0..4).map(f64::from) {
            let x = 182. + 36. * i;
            fill(x, 14., 31., 91., css("#e7d5a8"));
            c.set_text_align(Align::Center);
            c.set_font(Font::new(&["sans-serif"], 700, 19.));
            c.set_fill_style(css("#722a1b"));
            let words = if bar {
                ["잔치국수", "닭발", "물회", "해물파전"]
            } else {
                ["컵밥", "제육", "라면", "김치"]
            };
            for (k, s) in words[i as usize].chars().enumerate() {
                c.fill_text(&s.to_string(), x + 16., 35. + k as f64 * 20., None);
            }
        }
        fill(0., 110., 512., 50., css("#6c6560"));
    }
}
// The shaded recess has a warm strip over the preparation bench. Shelves
// share one small map per merchandise type, including after a tile reload.
fn shelves(b: &Batch, kind: Kind) -> Mat {
    let name = format!("시장 진열대 {kind}");
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(512., 160., |c, _, _| draw_shelves(c, kind))), 0.53);
    }
    b.own_sign(key);
    key
}
// type Ground=Pick<SeoulLand,'ground'|'plantingClear'>
fn draw_paving(c: &Pen, w: f64, h: f64, kind: Kind) {
    let (fruit, cloth) = (kind == Kind::Fruit, kind == Kind::Cloth);
    let rng = random(7326.);
    let red = kind == Kind::Pocha;
    c.set_fill_style(css("#736d64"));
    c.fill_rect(0., 0., w, h);
    let tile = if red { 14. } else { 20. };
    let step = if cloth { 9. } else { 16. };
    for j in (0..js::ceil(h / step) as i32).map(f64::from) {
        for k in (-1..js::ceil(w / tile) as i32).map(f64::from) {
            let x = k * tile + (j % 2.) * tile * 0.5;
            let y = j * step;
            let level = js::round(
                (if red {
                    122.
                } else if cloth {
                    140.
                } else {
                    177.
                }) + rng.next() * 32.,
            );
            let level = level as f32;
            c.set_fill_style(if red { rgba(level, 93., 75., 1.) } else { rgba(level, level - 5., level - 13., 1.) });
            c.fill_rect(x, y, tile - 1., step - 1.);
            c.set_fill_style(css("#ffffff37"));
            c.fill_rect(x, y, tile - 1., 1.);
        }
    }
    if fruit {
        let start = 119.;
        c.set_fill_style(css("#6d6964"));
        c.fill_rect(0., start, w, h - 2. * start);
        for _ in 0..80000 {
            c.set_fill_style(if rng.next() > 0.5 { css("#29272230") } else { css("#eeeae026") });
            c.fill_rect(rng.next() * w, start + rng.next() * (h - 2. * start), 1.5, 1.5);
        }
        for y in [start, h - start - 12.] {
            c.set_fill_style(css("#413e3990"));
            c.fill_rect(0., y, w, 12.);
            let mut x = 4.;
            while x < w {
                c.set_fill_style(css("#343637"));
                c.fill_rect(x, y, 30., 12.);
                c.set_fill_style(css("#888681"));
                let mut i = 1.;
                while i < 30. {
                    c.fill_rect(x + i, y, 1., 12.);
                    i += 3.;
                }
                x += 239.;
            }
        }
    }
    let mut shadow = Gradient::linear(0., 0., 0., h);
    shadow.add_color_stop(0., css("#241e1ab5"));
    shadow.add_color_stop(0.22, css("#27211a65"));
    shadow.add_color_stop(0.36, css("#29241800"));
    shadow.add_color_stop(0.83, css("#29241800"));
    shadow.add_color_stop(1., css("#2e29226f"));
    c.set_fill_style(&shadow);
    c.fill_rect(0., 0., w, h);
}
// Fit walkways to the rendered terrain triangles. In Songhyeon the packed
// street layer omits the narrow alley between the two shop fronts. Preserve
// its clear centre strip, with a granite curb and drainage channel each side.
fn frontage(b: &Batch, land: &dyn Land, row: &Row) -> Matrix4 {
    let Row { kind, angle, .. } = *row;
    let fruit = kind == Kind::Fruit;
    let cloth = kind == Kind::Cloth;
    let dx = js::cos(angle);
    let dz = js::sin(angle);
    let along = if fruit { 4. } else { (row.count - 1.) * (row.width + 0.12) * (if cloth { -0.5 } else { 0.5 }) };
    let length = if fruit { 20. } else { row.count * (row.width + 0.12) + 1.2 };
    let width = if fruit {
        10.7
    } else if cloth {
        10.
    } else if kind == Kind::Cup {
        3.3
    } else {
        6.1
    };
    let back = if fruit {
        -1.
    } else if cloth {
        -3.
    } else if kind == Kind::Cup {
        -1.4
    } else {
        -2.9
    };
    let point = |u: f64, v: f64| {
        let x = row.x + u * dx - v * dz;
        let z = row.z + u * dz + v * dx;
        v3(x, pavement(land, x, z), z)
    };
    let strip = |v: f64, span: f64, h: f64, key: Mat, color: u32| {
        let mut centre = point(along, v);
        let a = *point(along + length / 2., v).sub(point(along - length / 2., v));
        let mut d = *point(along, v + span / 2.).sub(point(along, v - span / 2.));
        // Local Y points to the back of the shop, so canvas Y runs toward
        // the street. Keep the paving slightly above the terrain.
        let mut plane = *Matrix4::new().make_basis(a, *d.negate(), v3(0., 1., 0.));
        centre.y += h;
        plane.set_position(centre.x, centre.y, centre.z);
        b.add(&SIGN_FACE, key, &plane, color);
        plane
    };
    let name = format!("Market paving {kind}");
    let key = mat(&name);
    if !b.kit.has(key) {
        let map = Arc::new(canvas_map(1024., 512., |c, w, h| draw_paving(c, w, h, kind)));
        b.kit.set(&name, Material { map: Some(map), roughness: 0.92, ..Material::standard() });
    }
    let mut surface = strip(back + width / 2., width, 0.045, key, 0xffffff);
    if fruit {
        for v in [back + 2.41, back + width - 2.41] {
            for i in (0..20).map(f64::from) {
                let p = point(along + i - 9.5, v);
                b.block(
                    Mat::BASE,
                    p.x,
                    p.y + 0.021,
                    p.z,
                    0.986,
                    0.148,
                    0.18,
                    if i % 3. != 0. { 0xb5afa3 } else { 0xc2bcb1 },
                    -angle,
                );
            }
        }
    }
    // Return the same ground in metres, with +Z toward customers and the
    // origin 32.5 cm beyond the first 3.25 m counter, off the walking aisle.
    surface.multiply(*Matrix4::new().make_rotation_x(js::PI / 2.));
    surface.scale(v3(1. / length, 1., 1. / width));
    surface.multiply(*Matrix4::new().make_translation(-along - 1.95, 0., 0.31 - (back + width / 2.)));
    surface
}
fn draw_glow(c: &Pen) {
    let mut g = Gradient::radial(64., 64., 0., 64., 64., 64.);
    g.add_color_stop(0., css("#ffd79ea8"));
    g.add_color_stop(0.47, css("#ffca8145"));
    g.add_color_stop(1., css("#fca84400"));
    c.set_fill_style(&g);
    c.fill_rect(0., 0., 128., 128.);
}
pub const COUNTERS: Mat = mat("Market counter glow");
/// The light before a counter. `street_lighting` puts it out by day.
pub fn counter_glow(kit: &Surfaces) -> Mat {
    if !kit.has(COUNTERS) {
        let map = Arc::new(canvas_map(128., 128., |c, _, _| draw_glow(c)));
        let pool = Material { map: Some(map), transparent: true, depth_write: false, ..Material::basic() };
        kit.set("Market counter glow", Material { blending: Blending::Additive, ..pool });
    }
    COUNTERS
}
pub fn korean_stalls(b: &Batch, land: &dyn Land, i: f64, j: f64) {
    for (surface, west) in draw_list(b, land, i, j, &ROWS, !WEB_LOOK) {
        super::props::street_sites::at_market(b, surface, west);
    }
    if !WEB_LOOK {
        draw_list(b, land, i, j, &BELOW, true);
    }
}

// Keep the shared rows separate from their camera-range-dependent details.
// Only rows that passed the land and clearance checks return a surface.
#[cfg(test)]
fn draw_rows(b: &Batch, land: &dyn Land, i: f64, j: f64) -> Vec<(Matrix4, bool)> {
    draw_list(b, land, i, j, &ROWS, false)
}
/// The middles of the stalls that only the app has.
#[cfg(test)]
pub(super) fn below() -> Vec<[f64; 2]> {
    let at = |row: &Row, k: i32| {
        let along = -f64::from(k) * (row.width + 0.12);
        [row.x + js::cos(row.angle) * along, row.z + js::sin(row.angle) * along]
    };
    BELOW.iter().flat_map(|row| (0..row.count as i32).map(move |k| at(row, k))).collect()
}
/// `own` lays out the goods of every stall by its place. The web has them alike.
fn draw_list(b: &Batch, land: &dyn Land, i: f64, j: f64, rows: &[Row], own: bool) -> Vec<(Matrix4, bool)> {
    let mut markets = Vec::new();
    for row in rows {
        let Row { angle, count, width: w, depth: l, kind, .. } = *row;
        let dx = js::cos(angle);
        let dz = js::sin(angle);
        for k in (0..count as i32).map(f64::from) {
            let offset = (if kind == Kind::Cloth { -k } else { k }) * (w + 0.12);
            let x = row.x + dx * offset;
            let z = row.z + dz * offset;
            if js::floor(x / 250.) != i || js::floor(z / 250.) != j {
                continue;
            }
            let mix = if own { js::floor(random(x * 211. + z * 1319.).next() * 20.) } else { 0. };
            let ax = |u: f64, v: f64| x + u * dx - v * dz;
            let az = |u: f64, v: f64| z + u * dz + v * dx;
            // Sample the oriented footprint, not the enclosing circle: some
            // kiosks fit a narrow footway between a divided road and a shop.
            let mut high = f64::NEG_INFINITY;
            let mut low = f64::INFINITY;
            let mut clear = true;
            let n = js::ceil(w / 0.6);
            let m = js::ceil(l / 0.6);
            let mut a = 0.;
            while a <= n && clear {
                for h in (0..=js::floor(m) as i32).map(f64::from) {
                    let u = w * (a / n - 0.5);
                    let v = l * (h / m - 0.5);
                    let px = ax(u, v);
                    let pz = az(u, v);
                    if !land.planting_clear(px, pz, 0.05) {
                        clear = false;
                        break;
                    }
                    let y = pavement(land, px, pz);
                    high = js::max(high, y);
                    low = js::min(low, y);
                }
                a += 1.;
            }
            if !clear || high - low > 0.75 {
                continue;
            }
            if k == 0. && (kind != Kind::Fruit || count == 1.) {
                let surface = frontage(b, land, row);
                if kind == Kind::Cup {
                    markets.push((surface, row.x < -2860.));
                }
            }
            let base = high + 0.09;
            let f = l / 2.;
            let side = w / 2.;
            let box_ = |u: f64, y: f64, v: f64, width: f64, height: f64, depth: f64, color: u32, key: Mat| {
                b.block(key, ax(u, v), base + y, az(u, v), width, height, depth, color, -angle)
            };
            let part = |g: &Arc<Geometry>,
                        key: Mat,
                        u: f64,
                        y: f64,
                        v: f64,
                        width: f64,
                        height: f64,
                        depth: f64,
                        color: u32,
                        pitch: f64| {
                let q = *Quaternion::default().set_from_euler(Euler::ordered(pitch, -angle, 0., Order::YXZ));
                let m = *Matrix4::new().compose(v3(ax(u, v), base + y, az(u, v)), q, v3(width, height, depth));
                b.add(&g, key, &m, color);
            };
            let cup = kind == Kind::Cup;
            let cloth = kind == Kind::Cloth;
            let bar = kind == Kind::Pocha;
            let fruit = kind == Kind::Fruit;
            let index = if fruit && count == 2. { k + 1. } else { k };
            let metal = 0xadb2ad;
            let red = 0xac3029;
            let ivory = 0xe3d6bd;
            let shade = if cup {
                0x858982
            } else if bar {
                [0xb38a73, 0x873527, 0x2a544c][k as usize]
            } else if cloth && row.x > -7000. {
                // Weathered greys (#15037 to #15041).
                [0x8e9ea2, 0xb7bdbb, 0x7f9198][k as usize]
            } else if cloth {
                [0xb52537, 0x74473f, 0xb6ac97][k as usize]
            } else if index == 1. {
                0xc54b24
            } else {
                0xd22442
            };
            let overhang = if cup {
                0.54
            } else if bar {
                1.95
            } else if cloth {
                1.64
            } else {
                1.38
            };
            let front = f - overhang;
            let rear = l - overhang;
            let footing = base - low + 0.12;
            box_(0., -footing / 2., 0., w, footing, l, 0x928b7f, Mat::BASE);
            box_(
                0.,
                1.22,
                -overhang / 2.,
                w - 0.08,
                2.44,
                rear,
                if cup {
                    metal
                } else if bar {
                    0x717771
                } else {
                    0x9f968b
                },
                Mat::BASE,
            );
            part(&SIGN_FACE, shelves(b, kind), 0., 1.33, front + 0.016, w - 0.19, 1.87, 1., 0xffffff, 0.);
            // Rain and snow lie on the roof.
            let cover = if WEB_LOOK {
                Mat::RUBBER
            } else {
                finishes(&b.kit);
                OPEN
            };
            box_(0., 2.49, -overhang / 2., w, 0.13, rear, if bar { 0x52728a } else { shade }, cover);
            part(&ROOF, cover, 0., 2.33, f - overhang / 2., w, 0.055, overhang, shade, 0.28 / overhang);
            box_(0., 2.106, f - 0.04, w, 0.18, 0.06, shade, Mat::RUBBER);
            part(
                &SIGN_FACE,
                valance(b, kind, index),
                0.,
                2.066,
                f - 0.005,
                w - 0.1,
                if bar {
                    0.38
                } else if fruit {
                    0.21
                } else {
                    0.29
                },
                1.,
                0xffffff,
                0.,
            );
            // A broad, soft pool under the fluorescent strips. The textured
            // additive pass keeps the pavers visible without a light per stall.
            let glow = counter_glow(&b.kit);
            // The strips burn with the street lamps.
            let tube = if !WEB_LOOK && b.kit.has(LED) { LED } else { Mat::LAMP };
            part(&SIGN_FACE, glow, 0., 0.012, f, w * 1.25, if bar { 3.45 } else { 2.8 }, 1., 0xa68767, -js::PI / 2.);
            for s in [-1., 1.] {
                box_(s * (side - 0.085), 1.17, front + 0.065, 0.08, 2.34, 0.09, metal, Mat::STEEL);
                box_(s * (side - 0.09), 1.16, -f + 0.07, 0.11, 2.32, 0.18, metal, Mat::BASE);
                box_(s * w * 0.26, 1.81, front + 0.135, w * 0.28, 0.047, 0.1, 0xffcd85, tube);
                if fruit || cloth {
                    let bulb = after_dark(&b.kit, Mat::STRIP);
                    part(&ROUND, bulb, s * w * 0.27, 1.865, f - 0.32, 0.135, 0.114, 0.135, 0xffdd89, 0.);
                    box_(s * w * 0.27, 2.055, f - 0.32, 0.023, 0.27, 0.023, 0x514c45, Mat::BASE);
                    part(&SIGN_FACE, glow, s * w * 0.27, 1.865, f - 0.27, 0.78, 0.75, 1., 0xffdd9e, 0.);
                }
            }
            if cup {
                // Slotted vents, inspection window, stainless counter, trays and
                // stacks of coated paper cups.
                box_(0., 1.45, -f - 0.005, w - 0.34, 0.52, 0.025, if k % 3. == 1. { 0x405152 } else { 0x747771 }, Mat::BASE);
                if k % 3. != 1. {
                    for r in (0..4).map(f64::from) {
                        box_(0., 1.28 + r * 0.11, -f - 0.025, w - 0.42, 0.055, 0.05, metal, Mat::BASE);
                    }
                }
                box_(0., 0.49, front + 0.16, w - 0.12, 0.98, 0.3, 0xa1412f, Mat::BASE);
                box_(0., 1., f - 0.25, w - 0.08, 0.065, 0.48, metal, Mat::STEEL);
                for r in (0..4).map(f64::from) {
                    box_(-0.9 + 0.43 * r, 1.075, f - 0.26, 0.39, 0.09, 0.33, metal, Mat::BASE);
                    box_(
                        -0.9 + 0.43 * r,
                        1.123,
                        f - 0.26,
                        0.34,
                        0.018,
                        0.27,
                        [0xb16b2d, 0xe8d3a4, 0x74984c, 0xc14422][((r + mix) % 4.) as usize],
                        Mat::BASE,
                    );
                }
                for r in (0..3).map(f64::from) {
                    part(&CYLINDER, Mat::BASE, 0.79 + r * 0.18, 1.19, f - 0.2, 0.15, 0.32, 0.15, ivory, 0.);
                }
            } else if bar {
                box_(0., 1.18, -f - 0.015, w - 0.45, 0.92, 0.03, 0x47534f, Mat::BASE);
                for r in (-2..=2).map(f64::from) {
                    box_(r * 1.17, 1.18, -f - 0.035, 0.065, 1., 0.05, metal, Mat::BASE);
                }
                box_(0., 0.42, front + 0.22, w - 0.22, 0.84, 0.4, 0x8f4538, Mat::BASE);
                box_(0., 0.87, front + 0.22, w - 0.18, 0.06, 0.47, 0xb4a590, Mat::BASE);
                for u in [-1.86, 0., 1.86] {
                    box_(u, 0.36, f - 0.77, 0.11, 0.72, 0.11, 0x41403d, Mat::BASE);
                    part(
                        &CYLINDER,
                        Mat::PAINT,
                        u,
                        0.74,
                        f - 0.77,
                        0.92,
                        0.065,
                        0.92,
                        if k == 0. { 0xab502d } else { 0x807468 },
                        0.,
                    );
                    for s in [-1., 1.] {
                        let seat = f - 0.61 + s * 0.17;
                        for t in [-1., 1.] {
                            box_(u + s * 0.65 + t * 0.119, 0.2, seat, 0.055, 0.4, 0.23, red, Mat::PAINT);
                        }
                        part(&CYLINDER, Mat::PAINT, u + s * 0.65, 0.41, seat, 0.39, 0.092, 0.39, 0xcf4533, 0.);
                    }
                    part(&ROUND, Mat::BASE, u, 0.815, f - 0.8, 0.23, 0.09, 0.23, ivory, 0.);
                    part(&CYLINDER, Mat::PAINT, u + 0.27, 0.86, f - 0.74, 0.084, 0.17, 0.084, 0x497056, 0.);
                    part(&CYLINDER, Mat::PAINT, u + 0.27, 0.98, f - 0.74, 0.04, 0.09, 0.04, 0x497056, 0.);
                    part(&CYLINDER, Mat::BASE, u + 0.27, 0.85, f - 0.74, 0.085, 0.085, 0.085, ivory, 0.);
                }
            } else if cloth {
                let counter = 0.46;
                box_(0., counter / 2., f - 0.63, w - 0.3, counter, 1.16, 0x7e7669, Mat::BASE);
                for h in [0.08, 0.39] {
                    box_(0., h, f - 0.036, w - 0.29, 0.034, 0.03, metal, Mat::STEEL);
                }
                for r in (0..5).map(f64::from) {
                    let u = (r - 2.) * (w - 0.35) / 5.;
                    let t = (w - 0.45) / 5.;
                    for h in (0..js::ceil(3. + (k + r * 3.) % 5.) as i32).map(f64::from) {
                        let height = counter + 0.061 + 0.122 * h;
                        box_(
                            u,
                            height,
                            f - 0.65,
                            t - 0.07,
                            0.116,
                            1. - 0.025 * h,
                            [0xcfc3ae, 0x708596, 0x967277, 0xdddcd6, 0xa7a79c][((h + r + k + mix) % 5.) as usize],
                            Mat::RUBBER,
                        );
                        box_(u, height, f - 0.145 - 0.0125 * h, t - 0.1, 0.024, 0.018, ivory, Mat::BASE);
                    }
                }
            } else {
                let rng = random(index * 449. + 177.);
                // Market cartons are stacked directly below the inclined display.
                // Leave one gap to reach the shop, next to the green harvest crates.
                let crates: &[f64] = if index == 2. { &[-1.03, 0.47, 1.08] } else { &[-1.17, -0.59, 0., 0.59, 1.17] };
                for (n, &u) in crates.iter().enumerate() {
                    let n = n as f64;
                    let green = index == 2.;
                    let level = 0.45 + 0.075 * ((n + index) % 4.);
                    let stock = if green {
                        0x306654
                    } else if index == 1. {
                        0x874139
                    } else {
                        0x897141
                    };
                    let layers = if green { 2. } else { 3. };
                    for j in (0..layers as i32).map(f64::from) {
                        let height = (j + 0.5) * level / layers;
                        box_(
                            u,
                            height,
                            f - 0.62,
                            0.54,
                            level / layers - 0.012,
                            1.03,
                            if green {
                                stock
                            } else if j % 2. != 0. {
                                0xb59b71
                            } else {
                                0x81483d
                            },
                            Mat::BASE,
                        );
                        box_(
                            u,
                            height,
                            f - 0.095,
                            0.53,
                            0.074,
                            0.023,
                            if j % 2. != 0. { stock } else { 0xdaba7b },
                            Mat::BASE,
                        );
                        box_(
                            u,
                            height,
                            f - 0.08,
                            0.15,
                            0.051,
                            0.025,
                            if j % 2. != 0. { ivory } else { 0xa33e28 },
                            Mat::BASE,
                        );
                    }
                    box_(u, level + 0.074, f - 0.1, 0.56, 0.154, 0.035, stock, Mat::BASE);
                    for s in [-1., 1.] {
                        part(&ROOF, Mat::BASE, u + s * 0.267, level + 0.154, f - 0.63, 0.033, 0.175, 1.08, stock, 0.16);
                        box_(u + s * 0.216, level + 0.069, f - 0.076, 0.036, 0.151, 0.018, stock, Mat::BASE);
                    }
                    part(&ROOF, Mat::BASE, u, level + 0.117, f - 0.62, 0.52, 0.03, 1.06, 0x382920, 0.16);
                    // Compact squash, cucumbers, apples and mandarins. The individual
                    // fruit are 8–14 cm across; stagger the rows and vary ripeness.
                    let type_ = if green { 3. + n % 2. } else { (n + index) % 3. };
                    let palette = [
                        [0xb6271d, 0xde4732, 0xc33317],
                        [0xe9911f, 0xffb128, 0xed7122],
                        [0xb5bb67, 0xdab953, 0xe3cf79],
                        [0x395735, 0x687d3c, 0x314f30],
                        [0x467637, 0x728944, 0x3d6934],
                    ][type_ as usize];
                    let nx = if type_ == 4. {
                        6.
                    } else if type_ == 3. {
                        3.
                    } else {
                        4.
                    };
                    let nz = if type_ == 4. {
                        4.
                    } else if type_ == 3. {
                        5.
                    } else {
                        7.
                    };
                    for a in (0..js::ceil(nx) as i32).map(f64::from) {
                        for h in (0..js::ceil(nz) as i32).map(f64::from) {
                            let px = u + ((a + 0.5) / nx - 0.5) * 0.48 + (rng.next() - 0.5) * 0.023;
                            let pz = ((h + 0.5) / nz - 0.5) * 0.95 + (rng.next() - 0.5) * 0.022;
                            let diameter = (0.46 / nx) * (0.84 + rng.next() * 0.21);
                            let py = level + 0.133 - pz * 0.16 + diameter * 0.46;
                            part(
                                &PRODUCE,
                                Mat::RUBBER,
                                px,
                                py,
                                f - 0.62 + pz,
                                diameter,
                                diameter * (if type_ == 1. { 0.86 } else { 1. }),
                                if type_ == 4. { 0.218 } else { diameter * 1.1 },
                                palette[js::floor(rng.next() * 3.) as usize],
                                rng.next() * 0.37,
                            );
                            if type_ == 3. || (type_ == 0. && h % 3. == 0.) {
                                box_(px, py + diameter * 0.53, f - 0.62 + pz, 0.016, 0.031, 0.016, 0x624929, Mat::BASE);
                            }
                        }
                    }
                    if green {
                        for t in (0..8).map(f64::from) {
                            box_(u - 0.196 + t * 0.056, level + 0.078, f - 0.079, 0.028, 0.066, 0.013, 0x203e32, Mat::BASE);
                        }
                    }
                }
                if index == 0. {
                    box_(-0.45, 0.99, f - 0.59, 0.045, 1.98, 0.045, metal, Mat::BASE);
                    part(&PARASOL, Mat::RUBBER, -0.45, 1.79, f - 0.59, 1.72, 0.36, 1.72, 0xd1213a, 0.);
                }
            }
        }
    }
    markets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, model};
    use crate::scene::park_bikes::bike_rack;
    use crate::scene::storefronts::testing::{Ground, batch, drawn, finished};

    #[test]
    fn cup_street_details_stay_next_to_the_two_counters() {
        let land = Ground::new(true);
        let b = batch();
        korean_stalls(&b, &land, -12., 23.);
        let model = b.finish();
        let mut seen = [[false; 2]; 2];
        for draw in &model.draws {
            let Some(r) = draw.range else { continue };
            let row = &ROWS[usize::from(r.center.x > -2860.)];
            let (s, c) = row.angle.sin_cos();
            let to_local = |p: Vector3| {
                let (x, z) = (p.x - row.x, p.z - row.z);
                (x * c + z * s, z * c - x * s)
            };
            let (x, z) = to_local(r.center);
            assert!((x + 1.95).abs() < 0.001 && (z - 0.31).abs() < 0.001);
            seen[usize::from(r.center.x > -2860.)][usize::from(r.near == 25.)] = true;
            let world = model.world(draw.node);
            for instance in &draw.instances {
                let p = *v3(0., 0., 0.).apply_matrix4(instance.matrix()).apply_matrix4(world);
                let (x, z) = to_local(p);
                assert!((-2.29..=-0.80).contains(&x) && (-0.35..=1.52).contains(&z));
            }
        }
        assert_eq!(seen, [[true; 2]; 2]);
    }

    /// The bulbs of the three stalls with cloth burn with the street lamps, as do
    /// the tubes: two of each to a stall. None is left that shines by day.
    #[test]
    fn the_bulbs_follow_the_street_lamps() {
        use crate::scene::street_finish::street_materials;
        for streets in [true, false] {
            let b = batch();
            if streets {
                street_materials(&b.kit);
            }
            korean_stalls(&b, &Ground::new(true), -123_f64, 40_f64);
            let draws = b.finish().draws;
            let count = |key: Mat| draws.iter().filter(|d| d.material == key).map(|d| d.instances.len()).sum::<usize>();
            let burns = streets && !WEB_LOOK;
            assert_eq!([LED, Mat::LAMP, Mat::STRIP].map(count), if burns { [12_usize, 0, 0] } else { [0_usize, 6, 6] });
        }
    }

    #[test]
    fn counters_light_the_ground_only_after_dark() {
        use crate::scene::materials::LightMode;
        use crate::scene::street_finish::{street_lighting, street_materials};
        let kit = Surfaces::open();
        street_materials(&kit);
        let glow = counter_glow(&kit);
        for (mode, lit) in [(LightMode::Day, false), (LightMode::Dusk, true), (LightMode::Night, true)] {
            street_lighting(&kit, mode, 0.);
            assert_eq!(kit.material(glow).visible, lit || WEB_LOOK);
        }
    }

    #[test]
    fn same_as_web() {
        let land = Ground::new(true);
        let tile = |p: &Value| {
            let b = batch();
            // Compare all shared stalls and paving against the original web geometry.
            draw_rows(&b, &land, p[0].num(), p[1].num());
            b
        };
        check("scene/stalls", |case, input| match case {
            "stalls" => Value::List(input.list().iter().map(|p| Value::object(finished(tile(p)))).collect()),
            "racks" => {
                let one = |r: &Value| {
                    let b = batch();
                    bike_rack(&b, v3(r[0].num(), r[1].num(), r[2].num()), r[3].num());
                    let kit = b.kit.clone();
                    model(&b.finish(), &kit)
                };
                Value::List(input.list().iter().map(one).collect())
            }
            "drawings" => {
                let kinds = [Kind::Cup, Kind::Pocha, Kind::Cloth, Kind::Fruit];
                let one = |v: &Value| {
                    let (name, ops) = (v[0].text(), &v[1]);
                    if name == "Market counter glow" {
                        return drawn(128., 128., draw_glow, ops);
                    }
                    for kind in kinds {
                        if name == format!("시장 진열대 {kind}") {
                            return drawn(512., 160., |c| draw_shelves(c, kind), ops);
                        }
                        if name == format!("Market paving {kind}") {
                            return drawn(1024., 512., |c| draw_paving(c, 1024., 512., kind), ops);
                        }
                        if let Some(i) = menus(kind).iter().position(|t| name.strip_prefix("시장 ") == Some(t)) {
                            return drawn(512., 64., |c| draw_valance(c, 512., 64., kind, i as f64), ops);
                        }
                    }
                    panic!("{name}")
                };
                Value::List(input.list().iter().map(one).collect())
            }
            _ => panic!("{case}"),
        });
    }
}
