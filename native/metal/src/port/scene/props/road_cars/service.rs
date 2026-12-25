//! 소방펌프차, 구급차, 경찰차. 구급차와 경찰차는 거리의 승합차와 승용차
//! 차체를 색으로 나누고, 펌프차는 따로 만든다. 단위는 m, +Z가 앞이다.
//! 펌프차 7.41 × 2.43 × 3.08 m: https://www.tradekorea.com/product/detail/P785130/firefighting-pump-truck-middle-size.html
//! 모양과 색은 위키미디어 공용의 사진을 보고 정했다. 안쪽 치수는 추정이다.
//! 펌프차: File:2020-04-23 14.13.31 소방펌프차.jpg 과 같은 날의 연속 사진
//! 구급차: File:스타리아 구급차.jpg, File:2020-04-23 14.21.38 둔내119안전센터 119구급차 외부.jpg
//! 경찰차: File:뉴라이즈 쏘나타 경찰차.jpg
//! 기관의 휘장과 지역 이름, 차 제조사 표지는 넣지 않는다.
use super::common::{arched_body, bevel, body, cabin, quad};
use super::wheels::WheelKind;
use super::*;
use crate::canvas::{Align, Font, Pen, Stack, css};
use crate::geom::{Extra, ExtraData, Has, Vertex, color};

/// 글자를 뺀 바탕은 뚫려 있다.
pub const SHEET: f64 = 1024.;
const SEOUL: Stack = &["Seoul", "sans-serif"];
/// 그림판 안의 자리: x, y, 폭, 높이.
type Cell = [f64; 4];
const RESCUE: Cell = [0., 0., 640., 160.];
const AMBULANCE: Cell = [0., 160., 480., 64.];
const POLICE: Cell = [480., 160., 320., 80.];
const GYEONGCHAL: Cell = [640., 0., 224., 112.];
const SOBANG: Cell = [0., 240., 448., 128.];
const LOGO: Cell = [448., 240., 384., 176.];
const PLEDGE: Cell = [0., 380., 448., 48.];
const PUMP: Cell = [0., 440., 384., 96.];
const CHEVRON: Cell = [0., 544., 1024., 96.];
const STRIPES: Cell = [0., 648., 1024., 64.];
const PULSE: Cell = [864., 0., 160., 440.];
const CALL: Cell = [400., 440., 256., 96.];

const RED: &str = "#c8202a";
const NAVY: &str = "#1d2f63";

pub fn draw_sheet(c: &Pen) {
    c.set_text_align(Align::Center);
    // 기울인 글자. 칸의 가운데에 앉힌다.
    let word = |[x, y, w, h]: Cell, text: &str, ink: &str, slant: f64| {
        c.save();
        c.translate(x + w * 0.5, y + h * 0.5);
        c.transform(1., 0., -slant, 1., 0., 0.);
        c.set_fill_style(css(ink));
        c.set_font(Font::new(SEOUL, 700, h * 0.80));
        c.fill_text(text, 0., h * 0.29, w * 0.94);
        c.restore();
    };
    word([RESCUE[0], RESCUE[1], 350., 160.], "119", RED, 0.22);
    word([RESCUE[0] + 345., RESCUE[1] + 56., 290., 100.], "구급대", RED, 0.);
    word(AMBULANCE, "AMBULANCE", "#ffffff", 0.);
    word(POLICE, "POLICE", NAVY, 0.);
    word(GYEONGCHAL, "경찰", NAVY, 0.);
    word(SOBANG, "소    방", "#ffffff", 0.);
    word(LOGO, "119", RED, 0.24);
    word(PLEDGE, "화재·구조·구급은 119", RED, 0.);
    word(PUMP, "펌프 1호", "#ffffff", 0.);
    word(CALL, "112", NAVY, 0.12);
    let slanted = |[x, y, w, h]: Cell, pitch: f64, wide: f64, inks: [Option<&str>; 2], mirrored: bool| {
        c.save();
        c.begin_path();
        c.rect(x, y, w, h);
        c.clip();
        if let Some(under) = inks[0] {
            c.set_fill_style(css(under));
            c.fill_rect(x, y, w, h);
        }
        c.set_fill_style(css(inks[1].unwrap_or("#ffffff")));
        let n = (w / pitch) as i32 + 3;
        for i in -2..n {
            let u = x + i as f64 * pitch;
            // 가운데에서 갈라져 아래로 벌어지는 무늬.
            let lean = if mirrored && u < x + w * 0.5 { -h } else { h };
            c.begin_path();
            c.move_to(u, y);
            c.line_to(u + wide, y);
            c.line_to(u + wide + lean, y + h);
            c.line_to(u + lean, y + h);
            c.close_path();
            c.fill();
        }
        c.restore();
    };
    slanted(CHEVRON, 128., 64., [Some("#e8c21c"), Some("#cf2a22")], true);
    slanted(STRIPES, 92., 46., [None, Some("#f1f1ee")], false);
    // 맥박 무늬.
    let [x, y, w, h] = PULSE;
    c.set_stroke_style(css(RED));
    c.set_line_width(15.);
    c.begin_path();
    for (i, [u, v]) in [[0.02, 0.62], [0.2, 0.62], [0.36, 0.2], [0.52, 0.93], [0.68, 0.05], [0.8, 0.62], [0.98, 0.62]].into_iter().enumerate() {
        if i == 0 { c.move_to(x + u * w, y + v * h) } else { c.line_to(x + u * w, y + v * h) }
    }
    c.stroke();
}

/// 정점 하나에 딸린 모든 것.
#[derive(Clone, Copy)]
struct Knot {
    p: Point,
    n: Point,
    uv: [f64; 2],
    tint: Point,
    finish: [f64; 2],
}
type Face = [Knot; 3];

fn faces(g: &Geometry) -> Vec<Face> {
    let ExtraData::F32(finish) = &g.extra[0].data else { panic!("finish of the fleet") };
    let knot = |i: u32| {
        let (v, i) = (&g.vertices[i as usize], i as usize * 2);
        Knot {
            p: v.position.map(f64::from),
            n: v.normal.map(f64::from),
            uv: v.uv.map(f64::from),
            tint: v.color.map(f64::from),
            finish: [finish[i], finish[i + 1]].map(f64::from),
        }
    };
    g.indices.chunks_exact(3).map(|t| [knot(t[0]), knot(t[1]), knot(t[2])]).collect()
}
fn whole(list: &[Face]) -> Geometry {
    let (mut vertices, mut finish) = (vec![], vec![]);
    for k in list.iter().flatten() {
        vertices.push(Vertex::at(k.p, k.uv).with_normal(k.n).with_color(k.tint));
        finish.extend(k.finish.map(|v| v as f32));
    }
    let indices = (0..vertices.len() as u32).collect();
    let has = Has { normal: true, uv: true, color: true };
    Geometry { vertices, indices, has, extra: vec![Extra::f32("finish", 2, finish)], ..Geometry::default() }
}
fn mix<const N: usize>(a: [f64; N], b: [f64; N], t: f64) -> [f64; N] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// 도장면을 평면 `x·a + y·b + z·c = d`에서 나눈다. 색의 경계가 판의
/// 모서리와 상관없이 곧게 지나간다.
fn cut(list: Vec<Face>, [a, b, c, d]: [f64; 4]) -> Vec<Face> {
    let mut out = vec![];
    for f in list {
        let side = f.map(|k| k.p[0] * a + k.p[1] * b + k.p[2] * c - d);
        if f[0].finish[0] != 1. || side.iter().all(|s| *s > -1e-5) || side.iter().all(|s| *s < 1e-5) {
            out.push(f);
            continue;
        }
        for keep in [1., -1.] {
            let mut ring = vec![];
            for i in 0..3 {
                let j = (i + 1) % 3;
                let (s, t) = (side[i] * keep, side[j] * keep);
                if s >= 0. {
                    ring.push(f[i]);
                }
                if (s > 0. && t < 0.) || (s < 0. && t > 0.) {
                    let (k, l, u) = (&f[i], &f[j], s / (s - t));
                    ring.push(Knot { p: mix(k.p, l.p, u), n: mix(k.n, l.n, u), uv: mix(k.uv, l.uv, u), tint: mix(k.tint, l.tint, u), ..*k });
                }
            }
            for i in 2..ring.len() {
                out.push([ring[0], ring[i - 1], ring[i]]);
            }
        }
    }
    out
}

/// 도장면마다 가운데 자리와 방향으로 색을 정한다.
fn coloured(list: &mut [Face], tone: impl Fn(Point, Point) -> u32) {
    for f in list.iter_mut().filter(|f| f[0].finish[0] == 1.) {
        let middle = |get: fn(&Knot) -> Point| std::array::from_fn(|i| (get(&f[0])[i] + get(&f[1])[i] + get(&f[2])[i]) / 3.);
        let c = color(tone(middle(|k| k.p), middle(|k| k.n))).to_array();
        for k in f {
            k.tint = std::array::from_fn(|i| k.tint[i] * c[i]);
        }
    }
}

/// 차체의 바깥 면에 붙인 필름. 면을 따라 휘도록 칸칸이 나눠 앉힌다.
struct Film<'a> {
    list: &'a [Face],
    out: Geometry,
}
#[derive(Clone, Copy)]
enum On {
    /// 부호가 가리키는 옆면. 두 옆면 모두 왼쪽에서 오른쪽으로 읽힌다.
    Side(f64),
    /// 부호가 가리키는 앞면이나 뒷면.
    End(f64),
}
impl Film<'_> {
    /// 옆이나 앞뒤에서 들여다보아 처음 닿는 자리.
    fn touch(&self, on: On, u: f64, y: f64) -> Option<f64> {
        let (axis, across, sign) = match on {
            On::Side(s) => (0, 2, s),
            On::End(s) => (2, 0, s),
        };
        let mut best = f64::NEG_INFINITY;
        for f in self.list {
            let [a, b, c] = f.map(|k| [k.p[across] - u, k.p[1] - y, k.p[axis] * sign]);
            let area = |p: Point, q: Point| p[0] * q[1] - p[1] * q[0];
            let (i, j, k) = (area(b, c), area(c, a), area(a, b));
            let sum = i + j + k;
            if sum.abs() > 1e-9 && [i, j, k].iter().all(|v| v * sum >= 0.) {
                best = best.max((i * a[2] + j * b[2] + k * c[2]) / sum);
            }
        }
        (best > 0.).then_some(best * sign)
    }
    /// 가운데 `u`, 아래 끝 `y`, 폭 `w`. 높이는 그림의 비율을 따른다.
    fn lay(&mut self, on: On, [x, top, cw, ch]: Cell, u: f64, y: f64, w: f64) {
        let h = w * ch / cw;
        let (n, m) = (((w / 0.16).ceil() as usize).max(1), ((h / 0.12).ceil() as usize).max(1));
        // 읽는 방향이 가리키는 축의 방향.
        let way = match on {
            On::Side(s) => -s,
            On::End(s) => s,
        };
        let mut grid = vec![];
        for j in 0..=m {
            for i in 0..=n {
                let (s, t) = (i as f64 / n as f64, j as f64 / m as f64);
                let (a, b) = (u + way * (s - 0.5) * w, y + t * h);
                let at = self.touch(on, a, b);
                let p = at.map(|d| match on {
                    On::Side(s) => [d + s * 0.004, b, a],
                    On::End(s) => [a, b, d + s * 0.004],
                });
                grid.push(p.map(|p| Vertex::at(p, [(x + s * cw) / SHEET, 1. - (top + (1. - t) * ch) / SHEET])));
            }
        }
        for j in 0..m {
            for i in 0..n {
                let k = j * (n + 1) + i;
                let [Some(a), Some(b), Some(c), Some(d)] = [k, k + 1, k + n + 2, k + n + 1].map(|k| grid[k]) else { continue };
                let first = self.out.vertices.len() as u32;
                self.out.vertices.extend([a, b, c, d]);
                self.out.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
            }
        }
    }
    fn done(self) -> Geometry {
        Geometry { has: Has { normal: true, uv: true, color: false }, ..self.out }.compute_vertex_normals()
    }
}

/// 차체와 그 위의 글자.
pub struct Dressed {
    pub body: Geometry,
    pub films: Geometry,
}
fn dressed(list: &[Face], lay: impl Fn(&mut Film)) -> Dressed {
    let mut film = Film { list, out: Geometry::default() };
    lay(&mut film);
    Dressed { films: film.done(), body: whole(list) }
}

const WHITE: u32 = 0xf4f5f3;
const LENS: i32 = 0x8f1420;

/// 등의 갓. 도막처럼 하늘이 비치는 단단한 색이다.
fn glossy(list: &mut [Face]) {
    let lens = color(LENS).to_array();
    for f in list {
        if (0..3).all(|i| (f[0].tint[i] - lens[i]).abs() < 1e-4) {
            f.iter_mut().for_each(|k| k.finish = [0., 0.002]);
        }
    }
}

/// 119구급차: 형광 연두 아래, 빨간 띠, 흰 위와 등이 든 높은 지붕.
pub fn ambulance() -> Dressed {
    let mut list = faces(&road_body(RoadVehicle::Van, false, None));
    // 뒤 옆창과 뒤창은 흰 필름으로 덮는다. 운전석 옆창만 남는다.
    let plain = [0.5, 1. - 32. / crate::scene::road_models::atlas_height()];
    for f in &mut list {
        if f[0].finish[1] == -1. && f.iter().all(|k| k.p[2] < 0.42) {
            f.iter_mut().for_each(|k| (k.finish, k.tint, k.uv) = ([1., 0.], [1.; 3], plain));
        }
    }
    let kit = road_kit(false, false);
    kit_macros!(kit);
    // 지붕 위의 덮개. 앞은 낮게 눕고 뒤는 곧다.
    let cap = [
        [1.88, 0.850, -2.44, 1.18, 0.22, 0.12],
        [1.96, 0.905, -2.53, 1.34, 0.26, 0.14],
        [2.10, 0.905, -2.54, 1.25, 0.26, 0.14],
        [2.28, 0.835, -2.49, 0.86, 0.24, 0.14],
        [2.35, 0.740, -2.42, 0.62, 0.22, 0.14],
        [2.385, 0.560, -2.26, 0.34, 0.20, 0.14],
    ];
    body(&kit, false, PAINT, &cap);
    for s in [-1., 1.] {
        let edge = |y: f64, z: f64| [s * (0.905 - (y - 2.10) * 0.07 / 0.18 + 0.004), y, z];
        for [a, b] in [[-2.30, -1.28], [-0.62, 0.52]] {
            quad(&kit, TRIM, [edge(2.112, a - 0.03), edge(2.112, b + 0.03), edge(2.268, b - 0.05), edge(2.268, a + 0.01)], [s, 0., 0.]);
            let lift = |p: Point| [p[0] + s * 0.004, p[1], p[2]];
            quad(&kit, LENS, [edge(2.126, a), edge(2.126, b), edge(2.254, b - 0.07), edge(2.254, a + 0.04)].map(lift), [s, 0., 0.]);
        }
        // 가운데의 흰 작업등.
        quad(&kit, 0xdfe6e8, [edge(2.14, -1.10), edge(2.14, -0.80), edge(2.24, -0.80), edge(2.24, -1.10)], [s, 0., 0.]);
        // 옆 발판.
        bevel(&kit, false, TRIM, [s * 0.985, 0.30, 0.05], [0.13, 0.05, 1.95], 0.02);
    }
    let brow = |x: f64, y: f64, out: f64| [x, y, 1.25 - (y - 2.10) * 0.39 / 0.18 + out];
    for (from, to, tone) in [(-0.60, -0.16, LENS), (0.16, 0.60, LENS), (-0.13, 0.13, 0xdfe6e8)] {
        quad(&kit, tone, [brow(from, 2.125, 0.006), brow(to, 2.125, 0.006), brow(to, 2.235, 0.006), brow(from, 2.235, 0.006)], [0., 0.4, 1.]);
    }
    let tail = |x: f64, y: f64| [x, y, -2.54 + (y - 2.10) * 0.05 / 0.18 - 0.006];
    quad(&kit, LENS, [tail(-0.66, 2.125), tail(0.66, 2.125), tail(0.62, 2.245), tail(-0.62, 2.245)], [0., 0., -1.]);
    let mut roof = faces(&kit.complete());
    // 덮개의 접힌 곳은 판마다 어두워지는 아래 모서리를 없앤다.
    roof.iter_mut().flatten().filter(|k| k.finish[0] == 1.).for_each(|k| k.tint = [1.; 3]);
    list.extend(roof);
    for y in [0.925, 1.005, 1.022, 1.046] {
        list = cut(list, [0., 1., 0., y]);
    }
    coloured(&mut list, |[x, y, z], n| {
        let bonnet = z > 1.3 && n[1] > 0.45 && y > 0.80;
        if bonnet && x.abs() < 0.80 || y > 1.046 || (1.005..1.022).contains(&y) {
            WHITE
        } else if y > 0.925 {
            0xc3202b
        } else {
            0xd3ea1b
        }
    });
    glossy(&mut list);
    dressed(&list, |f| {
        for s in [-1., 1.] {
            f.lay(On::Side(s), RESCUE, -1.72, 1.30, 0.94);
            f.lay(On::Side(s), PULSE, -0.62, 0.74, 0.30);
            f.lay(On::Side(s), AMBULANCE, -1.75, 0.929, 0.54);
        }
        f.lay(On::End(-1.), RESCUE, 0., 1.33, 0.98);
        f.lay(On::End(-1.), AMBULANCE, 0., 0.929, 0.54);
        f.lay(On::End(-1.), CHEVRON, 0., 0.36, 1.10);
    })
}

/// 순찰차: 흰 차체에 파란 어깨와 앞 펜더, 노란 테두리.
pub fn police() -> Dressed {
    let mut list = faces(&road_body(RoadVehicle::Sedan, false, None));
    let kit = road_kit(false, false);
    // 지붕의 가로 등받침. 등 자체는 깜박이는 별도 상자다.
    bevel(&kit, false, TRIM, [0., 1.505, -0.18], [1.16, 0.045, 0.27], 0.03);
    for s in [-1., 1.] {
        bevel(&kit, false, TRIM, [s * 0.46, 1.465, -0.18], [0.07, 0.07, 0.18], 0.01);
    }
    bevel(&kit, false, PAINT, [0., 1.585, -0.18], [0.20, 0.115, 0.25], 0.03);
    list.extend(faces(&kit.complete()));
    // 띠의 아래 끝은 앞으로 갈수록 내려간다.
    let line = |z: f64| 0.735 - 0.045 * (z + 1.9) / 4.2;
    let slope = 0.045 / 4.2;
    let base = 0.735 - slope * 1.9;
    list = cut(list, [0., 1., slope, base]);
    list = cut(list, [0., 1., slope, base - 0.026]);
    list = cut(list, [0., 0., 1., -1.95]);
    // 보닛의 흰 가운데는 앞으로 갈수록 좁아진다.
    let half = |z: f64| 0.64 - 0.13 * (z - 0.9);
    for s in [-1., 1.] {
        for d in [0., 0.024] {
            list = cut(list, [s, 0., 0.13, 0.64 + 0.117 + d]);
        }
    }
    coloured(&mut list, |[x, y, z], n| {
        const BLUE: u32 = 0x1c57b8;
        const YELLOW: u32 = 0xf0c21a;
        if y > 1.02 || z < -1.95 {
            return WHITE;
        }
        if z > 0.8 && n[1] > 0.5 {
            let edge = x.abs() - half(z);
            return if edge > 0.024 { BLUE } else if edge > 0. { YELLOW } else { WHITE };
        }
        if x.abs() < 0.70 {
            return WHITE;
        }
        let over = y - line(z);
        if over > 0. { BLUE } else if over > -0.026 { YELLOW } else { WHITE }
    });
    dressed(&list, |f| {
        for s in [-1., 1.] {
            // 앞문의 한글, 뒷문의 영문.
            f.lay(On::Side(s), GYEONGCHAL, 0.36, 0.47, 0.42);
            f.lay(On::Side(s), POLICE, -0.72, 0.49, 0.66);
        }
        f.lay(On::End(-1.), CALL, -0.42, 0.79, 0.24);
        f.lay(On::End(-1.), GYEONGCHAL, 0.40, 0.79, 0.22);
    })
}

const ZINC: i32 = 0xb4babd;
/// 켜지지 않은 붉은 경광 판. 차체보다 밝다.
const BEAM: i32 = 0xe8332c;
const NOSE: f64 = 3.705;
const BACK: f64 = -3.62;
/// 앞뒤 차축. 앞바퀴는 운전석 문 바로 아래에 있다.
const AXLES: [f64; 2] = [-1.50, 2.38];
const TYRE: f64 = 0.43;

/// 중형 펌프차: 두 줄 좌석의 운전실과 셔터 달린 적재함.
pub fn engine() -> Dressed {
    let kit = road_kit(false, false);
    cab(&kit);
    hull(&kit);
    let mut list = faces(&shape::pressed_flat(kit.complete()));
    // 셔터의 살은 살마다 아래가 어두워야 하므로 다듬지 않는다.
    let kit = road_kit(false, false);
    shutters(&kit);
    list.extend(faces(&kit.complete()));
    for y in [1.13, 1.175, 1.215, 1.60, 1.92] {
        list = cut(list, [0., 1., 0., y]);
    }
    coloured(&mut list, |[x, y, z], n| {
        // 적재함의 흰 띠는 운전실보다 높다.
        let top = if z > 0.9 { 1.60 } else { 1.92 };
        let band = (1.215..top).contains(&y) || (1.13..1.175).contains(&y);
        // 앞면과 운전실 뒤의 벽은 온통 붉다.
        let face = n[2] > 0.5 || z > 3.45 && x.abs() < 1.0;
        if band && !face { WHITE } else { 0x98121c }
    });
    dressed(&list, |f| {
        for s in [-1., 1.] {
            f.lay(On::Side(s), LOGO, -1.56, 1.36, 0.94);
            f.lay(On::Side(s), PLEDGE, 1.62, 1.34, 0.70);
            f.lay(On::Side(s), PUMP, -1.2, 2.46, 0.52);
            f.lay(On::Side(s), STRIPES, -0.18, 0.64, 1.30);
            f.lay(On::Side(s), STRIPES, -2.84, 0.64, 1.10);
        }
        f.lay(On::End(1.), SOBANG, 0., 1.12, 0.92);
        f.lay(On::End(-1.), PUMP, 0., 2.32, 0.56);
        f.lay(On::End(-1.), CHEVRON, 0., 0.53, 1.18);
    })
}

fn cab(k: &RoadKit) {
    kit_macros!(k);
    let rows = [
        [0.66, 1.120, 0.98, 3.58, 0.16, 0.03],
        [0.80, 1.150, 0.96, 3.63, 0.17, 0.03],
        [1.20, 1.160, 0.95, 3.63, 0.17, 0.03],
        [1.52, 1.160, 0.95, 3.60, 0.17, 0.03],
        [1.60, 1.145, 0.96, 3.57, 0.17, 0.03],
    ];
    arched_body(k, false, PAINT, &rows, &[[AXLES[1], TYRE, 0.78]]);
    cabin(
        k,
        false,
        PAINT,
        &[
            [1.60, 1.130, 0.97, 3.54, 1.22, 3.30],
            [2.06, 1.110, 0.98, 3.47, 1.24, 3.24],
            [2.46, 1.080, 1.00, 3.36, 1.26, 3.12],
            [2.66, 0.980, 1.05, 3.10, 0., 0.],
        ],
        &[2.10],
    );
    // 뒷자리 위로 높인 지붕.
    body(k, false, PAINT, &[[2.60, 1.00, 1.03, 2.78, 0.10, 0.06], [2.74, 0.965, 1.05, 2.62, 0.10, 0.06], [2.79, 0.88, 1.12, 2.46, 0.10, 0.06]]);
    for s in [-1., 1.] {
        // 두 문 사이의 넓은 기둥. 유리는 문마다 하나씩이다.
        let post = |y: f64, z: f64| [s * (1.130 - (y - 1.60) * 0.050 / 0.86 + 0.010), y, z];
        quad(k, PAINT, [post(1.60, 1.92), post(1.60, 2.28), post(2.46, 2.28), post(2.46, 1.92)], [s, 0., 0.]);
        for (z, low) in [(1.02, 0.72), (2.10, 1.02), (3.26, 0.98)] {
            side!(s * 1.1635, z, low, 0.012, 1.58 - low, 0x2a1214);
        }
        for z in [1.95, 2.24] {
            bevel(k, false, TRIM, [s * 1.170, 1.40, z], [0.030, 0.07, 0.17], 0.01);
        }
        for z in [1.08, 2.32] {
            bevel(k, false, ZINC, [s * 1.205, 1.86, z], [0.030, 0.66, 0.030], 0.008);
        }
        // 바퀴 위의 검은 흙받기.
        for i in 0..8 {
            let at = |i: usize, r: f64| {
                let t = js::PI * i as f64 / 8.;
                [s * 1.185, TYRE + 0.10 + js::sin(t) * r, AXLES[1] + js::cos(t) * r]
            };
            quad(k, TRIM, [at(i, 0.475), at(i + 1, 0.475), at(i + 1, 0.555), at(i, 0.555)], [s, 0., 0.]);
            let inner = |p: Point| [s * 1.12, p[1], p[2]];
            quad(k, TRIM, [at(i, 0.555), at(i + 1, 0.555), inner(at(i + 1, 0.555)), inner(at(i, 0.555))], [0., 1., 0.]);
        }
        parts::head(k, false, [s * 0.80, 0.90, 3.648], 0.42, 0.20);
        // 큰 거울 둘과 앞 유리 구석의 둥근 거울.
        parts::mirror_painted(k, false, [s * 1.29, 2.14, 3.40], [0.20, 0.36, 0.13], TRIM);
        parts::mirror_painted(k, false, [s * 1.29, 1.76, 3.40], [0.20, 0.24, 0.13], TRIM);
        bevel(k, false, TRIM, [s * 1.18, 2.36, 3.42], [0.26, 0.030, 0.030], 0.);
        // 발판과 연료통.
        bevel(k, false, ZINC, [s * 1.04, 0.42, 1.62], [0.24, 0.05, 0.46], 0.);
        bevel(k, false, 0x2b2f33, [s * 0.92, 0.62, 1.12], [0.40, 0.42, 0.46], 0.06);
        bevel(k, false, TRIM, [s * 1.09, 0.50, 3.22], [0.10, 0.05, 0.34], 0.);
        // 와이퍼.
        let glass = |x: f64, y: f64| [x, y, 3.565 - (y - 1.60) * 0.155];
        quad(k, RUBBER, [glass(s * 0.62 - 0.36, 1.655), glass(s * 0.62 + 0.36, 1.70), glass(s * 0.62 + 0.36, 1.725), glass(s * 0.62 - 0.36, 1.68)], [0., 0., 1.]);
        // 안개등.
        end!(3.7065, s * 0.86, 0.50, 0.17, 0.085, 0xdde6ea, 0.5);
    }
    // 앞판의 이음과 유리 옆의 검은 통풍구.
    end!(3.6355, 0., 1.085, 1.62, 0.010, 0x2a1214);
    for s in [-1., 1.] {
        end!(3.6355, s * 0.81, 1.085, 0.010, 0.40, 0x2a1214);
        let slot = |u: f64, y: f64| [s * (0.955 + u), y, 3.625 - (0.955 + u - 0.93).max(0.) * 0.9];
        quad(k, TRIM, [slot(-0.05, 1.16), slot(0.03, 1.16), slot(0.03, 1.50), slot(-0.05, 1.50)], [0., 0., 1.]);
        side!(s * 1.166, 3.10, 1.03, 0.14, 0.055, 0xea9f44, 0.3);
    }
    // 앞 유리 위의 검은 차양.
    let visor = [[2.41, 1.06, 3.10, 3.47, 0.16, 0.02], [2.56, 1.04, 3.10, 3.46, 0.16, 0.02], [2.60, 1.00, 3.10, 3.36, 0.16, 0.02]];
    body(k, false, TRIM, &visor);
    // 범퍼와 그릴.
    let bumper = [[0.37, 1.10, 3.10, 3.67, 0.20, 0.02], [0.43, 1.15, 3.10, NOSE, 0.20, 0.02], [0.70, 1.15, 3.10, NOSE, 0.20, 0.02], [0.75, 1.12, 3.10, 3.68, 0.20, 0.02]];
    body(k, false, PAINT, &bumper);
    end!(3.640, 0., 0.885, 1.10, 0.230, CHROME);
    end!(3.644, 0., 0.905, 1.04, 0.190, 0x0c0e10);
    for i in 0..4 {
        end!(3.648, 0., 0.925 + 0.045 * i as f64, 1.02, 0.013, 0x4a5054);
    }
    end!(3.7065, 0., 0.45, 0.90, 0.035, 0x0c0e10);
    parts::plate(k, false, [0., 0.60, 3.712], 11.);
}

fn hull(k: &RoadKit) {
    kit_macros!(k);
    wheels::axle(k, false, AXLES[1], TYRE, 1.11, 0.245, WheelKind::Steel);
    wheels::axle(k, false, AXLES[0], TYRE, 1.16, 0.235, WheelKind::Dual);
    bevel(k, false, 0x24272a, [0., 0.62, -0.1], [0.86, 0.30, 6.6], 0.);
    let half = 1.205;
    let rows = [
        [0.46, 1.185, -3.60, 0.86, 0.03, 0.03],
        [0.52, half, BACK, 0.88, 0.03, 0.03],
        [1.13, half, BACK, 0.88, 0.03, 0.03],
        [1.60, half, BACK, 0.88, 0.03, 0.03],
        [2.70, half, BACK, 0.88, 0.03, 0.03],
        [2.76, 1.185, -3.60, 0.86, 0.03, 0.03],
    ];
    arched_body(k, false, PAINT, &rows, &[[AXLES[0], TYRE, 0.62]]);
    for s in [-1., 1.] {
        let x = s * (half + 0.004);
        // 셔터 둘레의 알루미늄 틀.
        for [a, b] in SHUTTERS {
            let mid = (a + b) * 0.5;
            side!(x, mid, 1.02, b - a + 0.08, 0.04, ZINC);
            side!(x, mid, 2.36, b - a + 0.08, 0.05, ZINC);
            for z in [a - 0.02, b + 0.02] {
                side!(x, z, 1.06, 0.04, 1.30, ZINC);
            }
            bevel(k, false, TRIM, [s * (half + 0.022), 1.12, mid], [0.028, 0.035, 0.20], 0.);
        }
        // 셔터 아래 함의 이음과 걸쇠.
        side!(x, -1.37, 1.005, 4.4, 0.010, 0x2a1214);
        for z in [-3.1, -2.25, -0.78, 0.0, 0.66] {
            side!(x, z, 0.80, 0.085, 0.115, ZINC);
            side!(x + s * 0.002, z, 0.83, 0.045, 0.055, 0x50565a);
        }
        for z in [-2.18, -0.86, -0.10] {
            side!(x, z, 0.54, 0.010, 0.46, 0x2a1214);
        }
        // 옆 위의 붉고 흰 경광 판.
        for (z, tone) in [(-3.36, BEAM), (-2.70, 0xe2e8ea), (0.02, 0xe2e8ea), (0.60, BEAM)] {
            bevel(k, false, ZINC, [s * (half + 0.014), 2.56, z], [0.028, 0.165, 0.245], 0.);
            side!(s * (half + 0.0295), z, 2.49, 0.215, 0.140, tone, 0.18);
        }
        // 지붕 가장자리의 난간.
        for z in [-3.45, -2.5, -1.5, -0.5, 0.5] {
            bevel(k, false, ZINC, [s * 1.12, 2.83, z], [0.03, 0.16, 0.03], 0.);
        }
        bevel(k, false, ZINC, [s * 1.12, 2.92, -1.475], [0.035, 0.035, 4.0], 0.);
        // 뒤.
        parts::tail(k, false, [s * 0.93, 0.68, BACK - 0.012], 0.44, 0.17);
        end!(BACK - 0.008, s * 0.98, 2.48, 0.22, 0.17, BEAM, 0.18);
        end!(BACK - 0.008, s * 0.44, 2.48, 0.22, 0.17, 0xe2e8ea);
        bevel(k, false, ZINC, [s * 0.70, 1.62, BACK - 0.04], [0.030, 0.80, 0.030], 0.008);
    }
    bevel(k, false, TRIM, [0., 2.565, BACK - 0.02], [0.50, 0.17, 0.04], 0.);
    for x in [-0.155, 0., 0.155] {
        end!(BACK - 0.0415, x, 2.50, 0.135, 0.13, 0xe08a1c, 0.25);
    }
    parts::plate(k, false, [-0.90, 1.32, BACK - 0.012], 11.);
    // 뒤 셔터의 틀.
    end!(BACK - 0.004, 0., 0.94, 1.22, 0.05, ZINC);
    end!(BACK - 0.004, 0., 2.18, 1.22, 0.06, ZINC);
    for x in [-0.585, 0.585] {
        end!(BACK - 0.004, x, 0.99, 0.05, 1.19, ZINC);
    }
    // 왼쪽 뒤의 오르는 사다리.
    for x in [0.76, 1.08] {
        bevel(k, false, ZINC, [x, 2.02, -3.685], [0.045, 1.96, 0.030], 0.);
    }
    for i in 0..6 {
        bevel(k, false, ZINC, [0.92, 1.16 + 0.31 * i as f64, -3.685], [0.30, 0.030, 0.030], 0.);
    }
    // 지붕: 미끄럼막이 바닥, 두 단 사다리, 방수포, 조명 기둥.
    quad(k, 0x8e9497, [[-1.10, 2.764, -3.5], [1.10, 2.764, -3.5], [1.10, 2.764, 0.78], [-1.10, 2.764, 0.78]], [0., 1., 0.]);
    for (y, a, b, from, to) in [(2.86, -1.00, -0.52, -3.35, 0.62), (2.95, -0.95, -0.57, -3.10, 0.50)] {
        for x in [a, b] {
            bevel(k, false, 0xcfd4d6, [x, y, (from + to) * 0.5], [0.030, 0.070, to - from], 0.);
        }
        let n = ((to - from) / 0.33) as i32;
        for i in 0..n {
            bevel(k, false, 0xcfd4d6, [(a + b) * 0.5, y, from + 0.17 + 0.33 * i as f64], [b - a, 0.026, 0.026], 0.);
        }
    }
    bevel(k, false, 0xa8121d, [0.25, 2.84, -0.55], [0.24, 0.16, 0.24], 0.06);
    bevel(k, false, 0x9a1a22, [0.25, 2.98, -0.38], [0.11, 0.11, 0.72], 0.03);
    bevel(k, false, 0x2a2d30, [0.25, 2.98, 0.06], [0.14, 0.14, 0.20], 0.04);
    bevel(k, false, ZINC, [0.90, 2.88, 0.66], [0.05, 0.24, 0.05], 0.);
    for z in [0.56, 0.76] {
        bevel(k, false, 0x33383b, [0.90, 3.00, z], [0.17, 0.14, 0.15], 0.04);
        end!(z + 0.076, 0.90, 2.945, 0.13, 0.11, 0xe9f0f2, 0.2);
    }
    // 뒷문 앞쪽의 감아 둔 호스함.
    bevel(k, false, 0x595f63, [0.62, 2.83, -2.35], [0.62, 0.13, 1.60], 0.04);
}

/// 옆 셔터의 앞뒤 끝.
const SHUTTERS: [[f64; 2]; 3] = [[-3.42, -2.32], [-2.20, -0.92], [-0.78, 0.76]];
fn shutters(k: &RoadKit) {
    const SLAT: f64 = 0.074;
    for s in [-1., 1.] {
        for [a, b] in SHUTTERS {
            let mut y = 1.06;
            while y < 2.35 {
                let top = js::min(y + SLAT, 2.36);
                k.side(s * 1.2085, (a + b) * 0.5, y, b - a, top - y, PAINT, 0., 0.);
                y += SLAT;
            }
        }
    }
    let mut y = 0.99;
    while y < 2.17 {
        let top = js::min(y + SLAT, 2.18);
        // 두 줄로 나눠 살의 아래쪽 그늘을 만든다.
        k.end(BACK - 0.0035, 0., y, 1.12, 0.016, 0x7d8488, 0., 0.);
        k.end(BACK - 0.0035, 0., y + 0.016, 1.12, top - y - 0.016, 0xb9bfc2, 0., 0.);
        y += SLAT;
    }
}

/// 깜박이는 등: 자리와 크기, 파란 것인지. 짝수째가 -X 쪽이다.
pub const ENGINE_LAMPS: [([f64; 6], bool); 4] = [
    ([-0.47, 2.765, 2.98, 0.86, 0.15, 0.27], false),
    ([0.47, 2.765, 2.98, 0.86, 0.15, 0.27], false),
    ([-0.95, 2.86, -3.50, 0.17, 0.17, 0.17], false),
    ([0.95, 2.86, -3.50, 0.17, 0.17, 0.17], false),
];
pub const AMBULANCE_LAMPS: [([f64; 6], bool); 4] = [
    ([-0.845, 2.19, -0.08, 0.080, 0.105, 0.98], false),
    ([0.845, 2.19, -0.08, 0.080, 0.105, 0.98], false),
    ([-0.845, 2.19, -1.80, 0.080, 0.105, 0.86], false),
    ([0.845, 2.19, -1.80, 0.080, 0.105, 0.86], false),
];
/// 오른쪽이 파랗고 왼쪽이 붉다.
pub const POLICE_LAMPS: [([f64; 6], bool); 2] =
    [([-0.34, 1.583, -0.18, 0.46, 0.105, 0.24], true), ([0.34, 1.583, -0.18, 0.46, 0.105, 0.24], false)];

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(g: &Geometry) -> [[f64; 3]; 2] {
        let mut out = [[f64::MAX; 3], [f64::MIN; 3]];
        for v in &g.vertices {
            for i in 0..3 {
                out[0][i] = out[0][i].min(v.position[i] as f64);
                out[1][i] = out[1][i].max(v.position[i] as f64);
            }
        }
        out
    }
    #[test]
    fn engine_keeps_its_published_size() {
        let made = engine();
        let [low, high] = bounds(&made.body);
        assert!((high[2] - low[2] - 7.41).abs() < 0.03, "{low:?} {high:?}");
        // 옆 등과 거울을 뺀 폭은 2.41 m이다.
        assert!(low[1].abs() < 0.01 && high[1] < 3.09, "{low:?} {high:?}");
        assert!(made.body.indices.len() / 3 < 16_000, "{}", made.body.indices.len() / 3);
    }
    #[test]
    fn films_lie_on_the_body() {
        for made in [engine(), ambulance(), police()] {
            assert!(made.films.indices.len() > 60);
            let [low, high] = bounds(&made.body);
            for v in &made.films.vertices {
                for i in 0..3 {
                    let p = v.position[i] as f64;
                    assert!(p > low[i] - 0.01 && p < high[i] + 0.01, "{p} on axis {i}");
                }
            }
            for n in made.body.vertices.iter().chain(&made.films.vertices) {
                assert!(n.position.iter().chain(&n.normal).chain(&n.uv).all(|v| v.is_finite()));
            }
        }
    }
    #[test]
    fn cutting_keeps_the_area() {
        let area = |list: &[Face]| {
            list.iter()
                .map(|f| {
                    let [a, b, c] = f.map(|k| v3(k.p[0], k.p[1], k.p[2]));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum::<f64>()
        };
        let list = faces(&road_body(RoadVehicle::Van, false, None));
        let before = area(&list);
        let after = cut(cut(list, [0., 1., 0., 0.9]), [1., 0., 0.2, 0.4]);
        assert!((area(&after) - before).abs() < 1e-3);
    }
}
