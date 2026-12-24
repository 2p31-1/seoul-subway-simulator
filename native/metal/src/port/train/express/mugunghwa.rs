//! 8200호대 전기 기관차와 72석 일반실. 레일면은 y=0, 진행 방향은 -z.
//! 길이와 창·좌석 피치는 공개 제원과 일반형 객차 도면, 도장 경계·하부 기기는 사진 근사.
use super::parts::{self, COATED, FRONT, IRON, RUBBERY, STEEL, TAIL, finish, indoor};
use super::*;
use crate::train::geometry::{Finish, V, flat_at, side_at, top_at};
use crate::train::util::rgb;

const IVORY: f64 = rgb(0xecece5);
const RED: f64 = rgb(0xd33735);
const BLUE: f64 = rgb(0x185398);
const GREY: f64 = rgb(0xb0b1af);
const DARK: f64 = rgb(0x202326);
const CAST: f64 = rgb(0x514e49);
const GRIME: f64 = rgb(0x695448);
const PANE: f64 = rgb(0x203844);
const PAINT: Finish = finish(0.32, 0.09, 0., 0.);
const WINDOW_NAME: &str = "mugunghwa window";
const LABEL_NAME: &str = "mugunghwa labels";
const DOOR: f64 = 10.97;
const END: f64 = 11.515;
const PITCH: f64 = 1.93;
const FIRST: f64 = -6.38;

fn mesh() -> CoachMesh {
    CoachMesh::new(false, false, false)
}

struct Shell {
    near: bool,
    body: CoachMesh,
    window: CoachMesh,
    text: CoachMesh,
}
impl Shell {
    fn new(near: bool) -> Self {
        Self { near, body: mesh(), window: mesh(), text: mesh() }
    }
    fn pack(self) -> Shapes {
        Shapes::pack(self.body, self.window, self.text)
    }
    // 중간 거리에는 유리 뒤에 객실을 만들지 않는다.
    fn pane(&self) -> &CoachMesh {
        if self.near { &self.window } else { &self.body }
    }
}

fn surfaces(kit: &Surfaces) {
    if !kit.has(mat(WINDOW_NAME)) {
        kit.set(
            WINDOW_NAME,
            Material {
                side: Side::Double,
                transparent: true,
                depth_write: false,
                opacity: 0.56,
                roughness: 0.095,
                metalness: 0.15,
                vertex_colors: true,
                ..Material::standard()
            },
        );
    }
    if kit.has(mat(LABEL_NAME)) {
        return;
    }
    let labels = canvas_map(512., 256., |c, w, h| {
        c.clear_rect(0., 0., w, h);
        c.set_text_align(Align::Center);
        c.set_text_baseline(Baseline::Middle);
        let write = |text: &str, x: f64, y: f64, px: f64, col: u32| {
            c.set_font(Font::new(LETTERS, 700, px));
            c.set_fill_style(hex(col));
            c.fill_text(text, x, y, None);
        };
        write("8224", 128., 52., 94., 0x1d2331);
        write("일반열차", 384., 50., 52., 0x183f70);
        for n in 1..=6 {
            write(&n.to_string(), 40. + 80. * (n - 1) as f64, 136., 64., 0x1a2030);
        }
        write("1–36", 128., 216., 58., 0x151820);
        write("37–72", 384., 216., 58., 0x151820);
    });
    kit.set(
        LABEL_NAME,
        Material {
            map: Some(Arc::new(labels)),
            side: Side::Double,
            transparent: true,
            depth_write: false,
            roughness: 0.44,
            polygon_offset: Some([-1., -2.]),
            ..Material::standard()
        },
    );
}

fn label(x: f64, y: f64, w: f64, h: f64) -> Rect {
    [x / 512., y / 256., w / 512., h / 256.]
}

/// 맨 앞의 8200호대는 객차 전원을 공급할 수 있다. 기존 시각표의 7량에는 발전차를 더하지 않는다.
pub(super) fn make(kit: &Surfaces) -> Detail {
    surfaces(kit);
    let mut model = Model::default();
    // 차량 마디 1~7을 먼저 확보한다. 가까움과 중간 거리의 문짝은 서로 다른 draw를 쓴다.
    for _ in 0..7 {
        model.node(0, Matrix4::new());
    }
    let engines = [true, false].map(locomotive);
    let coaches = [true, false].map(coach);
    let ends = [false, true].map(|tail| [true, false].map(|near| end_wall(near, tail)));
    let leaves = SIDES.map(|s| [true, false].map(|near| leaf(near, s, -1.)));
    let mut cars = Vec::with_capacity(7);
    for i in 0..7 {
        let node = i + 1;
        let mut car = Car::default();
        let add = |model: &mut Model, car: &mut Car, node, k: usize, shapes: &Shapes| {
            let list = if k == 0 { &mut car.near } else { &mut car.middle };
            for (g, material) in [(&shapes.body, BODY[(i == 6) as usize]), (&shapes.glass, mat(WINDOW_NAME)), (&shapes.text, mat(LABEL_NAME))] {
                if g.indices.is_empty() {
                    continue;
                }
                let mut draw = Draw::new(Shape::Coach(g.clone()), material);
                (draw.node, draw.visible, draw.receive_shadow) = (node, false, true);
                draw.cast_shadow = Arc::ptr_eq(g, &shapes.body);
                list.push(model.push(draw));
            }
        };
        if i == 0 {
            for (k, shape) in engines.iter().enumerate() {
                add(&mut model, &mut car, node, k, shape);
            }
        } else {
            for (k, shape) in coaches.iter().enumerate() {
                add(&mut model, &mut car, node, k, shape);
                add(&mut model, &mut car, node, k, &ends[(i == 6) as usize][k]);
            }
            let number = |s: f64, e: f64| {
                let t = mesh();
                let rect = label((i - 1) as f64 * 80., 96., 80., 80.);
                t.sticker(COATED, rect, &|u, y| [s * 1.616, y, DOOR * e - s * u], 0., 1.605, 0.138, 0.138);
                Shapes::pack(mesh(), mesh(), t)
            };
            // 공용 문 제어기의 한쪽당 마디 하나가 +z로 밀린다. 반대편 끝은 닫힌 채 둔다.
            let hinges = SIDES.map(|_| (model.node(node, Matrix4::new()), Matrix4::new()));
            for (k, s) in SIDES.into_iter().enumerate() {
                for lod in 0..2 {
                    add(&mut model, &mut car, hinges[k].0, lod, &leaves[k][lod]);
                }
                add(&mut model, &mut car, hinges[k].0, 0, &number(s, -1.));
                add(&mut model, &mut car, node, 0, &number(s, 1.));
            }
            car.leaves = Some(hinges);
        }
        cars.push(car);
    }
    Detail { model, cars }
}

/// 8200호대는 축거 3 m, 차륜 지름 1.25 m. 객차와 발전차는 짧은 비동력 대차.
fn bogie(shell: &Shell, z: f64, spacing: f64, r: f64) {
    let m = &shell.body;
    let powered = r > 0.5;
    let y = r + 0.11;
    m.box_(IRON, DARK, [0., y, z], [1.94, 0.28, spacing + 0.36]);
    for s in SIDES {
        let x = s * 1.035;
        m.box_(IRON, CAST, [x, y, z], [0.24, 0.235, spacing + 0.58]);
        if shell.near {
            m.box_(STEEL, CAST, [x, y + 0.13, z], [0.31, 0.038, spacing + 0.65]);
            m.box_(IRON, GRIME, [x, y - 0.13, z], [0.29, 0.039, spacing + 0.59]);
            // 2차 현가와 사선 댐퍼
            for d in SIDES {
                let p = z + d * spacing * 0.125;
                let top = if powered { 1.16 } else { 1.02 };
                m.rod(RUBBERY, DARK, [x, y + 0.14, p], [x, top, p], 0.154, 12., 0.145, true);
                for k in 0..5 {
                    let h = y + 0.14 + (top - y - 0.17) * k as f64 / 4.;
                    m.rod(IRON, CAST, [x, h, p], [x, h + 0.023, p], 0.173, 12., 0.167, true);
                }
                m.rod(STEEL, GREY, [x * 1.19, y, p], [x * 1.19, top, p + d * 0.28], 0.03, 8., 0.03, true);
                m.rod(IRON, GRIME, [x * 1.19, y, p], [x * 1.19, (y + top) * 0.5, p + d * 0.14], 0.057, 8., 0.057, true);
            }
        }
    }
    for d in SIDES {
        let p = z + d * spacing / 2.;
        if shell.near {
            m.rod(IRON, CAST, [-1., r, p], [1., r, p], 0.11, 12., 0.11, true);
            if powered {
                m.rod(IRON, CAST, [-0.57, 0.58, p - d * 0.46], [0.57, 0.58, p - d * 0.46], 0.345, 16., 0.345, true);
            }
        }
        for s in SIDES {
            let disk = |f, col, x: f64, width: f64, radius, n| {
                m.rod(f, col, [x * s, r, p], [(x + width) * s, r, p], radius, n, radius, true);
            };
            disk(STEEL, rgb(0x95928b), 0.70, 0.13, r, if shell.near { 28. } else { 10. });
            if !shell.near {
                continue;
            }
            disk(IRON, CAST, 0.68, 0.026, r + 0.024, 28.);
            disk(IRON, GRIME, 0.83, 0.011, r - 0.045, 24.);
            disk(IRON, DARK, 0.841, 0.013, r - 0.103, 24.);
            disk(STEEL, CAST, 0.854, 0.20, 0.145, 18.);
            disk(IRON, DARK, 1.075, 0.156, 0.156, 16.);
            disk(IRON, GRIME, 1.231, 0.04, 0.109, 16.);
            for k in 0..6 {
                let theta = k as f64 * js::PI / 3.;
                let q = [1.285 * s, r + 0.075 * theta.cos(), p + 0.075 * theta.sin()];
                m.box_(STEEL, CAST, q, [0.028; 3]);
            }
            // 축상 스프링과 바깥쪽 제륜자
            for sign in SIDES {
                let a = p + sign * 0.21;
                m.rod(RUBBERY, DARK, [s * 1.109, r - 0.10, a], [s * 1.109, r + 0.26, a], 0.07, 8., 0.07, true);
                for k in 0..6 {
                    let h = r - 0.08 + 0.055 * k as f64;
                    m.rod(IRON, CAST, [s * 1.109, h, a], [s * 1.109, h + 0.028, a], 0.106, 9., 0.106, true);
                }
            }
            let brake = p + d * (r + 0.06);
            m.box_(IRON, GRIME, [s * 0.77, r, brake], [0.18, 0.30, 0.085]);
            m.rod(IRON, CAST, [s * 0.85, r - 0.09, brake], [s * 1.05, y + 0.08, p + d * 0.23], 0.042, 7., 0.042, true);
        }
    }
}

fn equipment(shell: &Shell, span: f64) {
    let m = &shell.body;
    let h = if span < 2.5 { 0.66 } else { 0.58 };
    for (j, f) in [-0.75, -0.25, 0.25, 0.75].into_iter().enumerate() {
        let z = span * f;
        let depth = span * 0.455;
        if j == 1 {
            for s in SIDES {
                m.rod(IRON, CAST, [s * 0.79, h, z - depth / 2.], [s * 0.79, h, z + depth / 2.], 0.26, 12., 0.26, true);
                if shell.near {
                    for d in SIDES {
                        let p = z + d * depth * 0.31;
                        m.rod(STEEL, GRIME, [s * 0.79, h, p], [s * 0.79, h, p + 0.035], 0.276, 12., 0.276, true);
                        m.box_(IRON, CAST, [s * 1.023, h + 0.22, p], [0.055, 0.51, 0.035]);
                    }
                }
            }
            continue;
        }
        let x = if j == 3 { 0.93 } else { 1.14 };
        m.box_(IRON, CAST, [0., h + 0.085, z], [x * 2., 0.72, depth]);
        if !shell.near {
            continue;
        }
        for s in SIDES {
            let face = side_at(s * (x + 0.004));
            m.ring(STEEL, GRIME, &face, z, h + 0.09, depth * 0.92, 0.63, 0.035, 0.024);
            for k in 0..9 {
                let u = z + (k as f64 - 4.) * depth * 0.065;
                m.sheet(IRON, DARK, &face, u - 0.008, h - 0.10, u + 0.008, h + 0.27, None);
            }
            m.box_(STEEL, GREY, [s * (x + 0.015), h + 0.29, z + depth * 0.37], [0.03, 0.048, 0.14]);
        }
    }
}

/// 880 mm 높이의 연결기와 양쪽의 공기관, 제어선. z의 절대값은 연결면까지의 거리.
fn coupling(shell: &Shell, d: f64, z: f64, engine: bool) {
    let m = &shell.body;
    let p = |x, y, a: f64| [x, y, d * (z - a)];
    m.box_(IRON, DARK, p(0., 0.88, 0.35), [0.275, 0.22, 0.68]);
    m.box_(IRON, CAST, p(0., 0.88, 0.125), [0.355, 0.32, 0.245]);
    if !shell.near {
        return;
    }
    m.box_(IRON, GRIME, p(-0.15, 0.89, 0.065), [0.094, 0.35, 0.13]);
    m.box_(IRON, DARK, p(0.05, 0.875, 0.007), [0.146, 0.15, 0.012]);
    m.rod(STEEL, GRIME, p(-0.088, 0.675, 0.14), p(-0.088, 1.069, 0.14), 0.055, 10., 0.055, true);
    let b = if engine { 0.405 } else { 0.23 };
    for s in SIDES {
        for (i, x) in [0.43, 0.86, 1.035].into_iter().enumerate() {
            let point = |a: f64, y, u| p(s * (x + a), y, u);
            let h = if engine { 1.085 } else { 0.95 };
            let r = if i == 0 { 0.041 } else { 0.026 };
            m.box_(IRON, CAST, point(0., h, b), [0.115, 0.143, 0.086]);
            m.rod(STEEL, GREY, point(0., h, b), point(0., h - 0.09, b * 0.6), r * 1.45, 9., r * 1.45, true);
            let v = 0.28 + i as f64 * 0.057;
            m.tube(
                RUBBERY,
                DARK,
                &[
                    point(0., h - 0.09, b * 0.6),
                    point(0.045, 0.61, 0.12),
                    point(0.04, v + 0.07, 0.10),
                    point(-0.05, v, 0.11),
                    point(-0.17, v + 0.025, 0.15),
                    point(-0.25, 0.49, 0.18),
                    point(-0.245, 0.77, b),
                ],
                r,
                8.,
                false,
            );
        }
    }
}

/// 액자형 2연 전조등과 그 가운데 위쪽의 단독등. 뒤 운전실은 객차와 맞닿아 소등한다.
fn lamp(shell: &Shell, p: V, d: f64, r: f64, lit: Option<Finish>, lens: f64) {
    let [x, y, z] = p;
    let m = &shell.body;
    let at = |u| [x, y, z + d * u];
    let n = if shell.near { 20. } else { 8. };
    m.rod(STEEL, GREY, at(0.), at(0.024), r, n, r * 0.95, true);
    if shell.near {
        m.rod(RUBBERY, DARK, at(0.024), at(0.028), r * 0.86, n, r * 0.86, true);
        m.rod(STEEL, IVORY, at(0.028), at(0.032), r * 0.77, n, r * 0.77, true);
    }
    m.rod(lit.unwrap_or(COATED), lens, at(0.024), at(0.041), r * 0.68, n, r * 0.59, true);
}

fn cab(shell: &Shell, d: f64) {
    let m = &shell.body;
    let nose = |y: f64| 9.38 - (y - 2.38).max(0.) * 0.61;
    let edge = |y: f64| 8.70 - (y - 2.38).max(0.) * 0.55;
    let half = |y: f64| 1.5 - (y - 3.28).max(0.) * 0.5;
    let face = |x, y| [x, y, d * nose(y)];
    let glazing = |x: f64, y| [x, y, d * (nose(y) - 0.025 + 0.01 * (1. - x * x))];
    let forward = d < 0.;
    let lit = forward.then_some(FRONT);
    // 3개의 면이 꺾여 만나는 앞머리. 옆 모따기와 창은 따로 남긴다.
    for (a, b, c) in [(0.45, 1.32, BLUE), (1.32, 2.38, IVORY), (2.38, 2.78, RED), (2.78, 3.28, RED), (3.28, 3.63, RED), (3.63, 3.86, GREY)] {
        if !(2.78..3.63).contains(&a) {
            m.sheet(PAINT, c, &face, -1.18, a, 1.18, b, None);
        }
        for s in SIDES {
            let corner = |y| [s * half(y), y, d * edge(y)];
            m.quad(PAINT, c, face(s * 1.18, a), corner(a), corner(b), face(s * 1.18, b), None, None, None);
        }
    }
    m.sheet(COATED, DARK, &face, -0.036, 2.78, 0.036, 3.63, None);
    m.box_(IRON, DARK, [0., 0.905, d * 9.392], [0.902, 0.527, 0.033]);
    m.box_(COATED, GREY, [0., 3.652, d * (nose(3.652) + 0.019)], [2.391, 0.052, 0.124]);
    m.box_(RUBBERY, DARK, [0., 3.615, d * (nose(3.615) + 0.016)], [2.345, 0.022, 0.058]);
    m.box_(STEEL, CAST, [0., 1.275, d * 9.438], [2.32, 0.061, 0.142]);
    m.box_(COATED, RED, [0., 2.55, d * (nose(2.55) + 0.03)], [0.327, 0.28, 0.130]);
    lamp(shell, [0., 2.555, d * (nose(2.55) + 0.098)], d, 0.115, lit, rgb(0xfff3dc));
    // 배장기의 경사진 판과 하단 볼트 자리
    m.quad(IRON, CAST, [-1.14, 0.45, d * 9.25], [1.14, 0.45, d * 9.25], [1.24, 0.108, d * 9.62], [-1.24, 0.108, d * 9.62], None, None, None);
    m.box_(IRON, GRIME, [0., 0.104, d * 9.602], [2.47, 0.039, 0.095]);
    m.box_(IRON, DARK, [0., 0.515, d * 8.41], [2.91, 0.13, 1.275]);
    let number = label(0., 0., 256., 96.);
    if shell.near {
        shell.text.sticker(COATED, number, &|x, y| [d * x, y, d * 9.388], 0., 1.642, 0.61, 0.224);
        shell.text.sticker(COATED, label(256., 0., 256., 96.), &|x, y| [d * x, y, d * 9.388], 0., 2.095, 1.23, 0.405);
        m.box_(indoor(0.19), rgb(0x4b555c), [0., 2.57, d * 8.42], [2.41, 0.36, 0.66]);
        m.box_(indoor(0.12), DARK, [0., 2.825, d * 6.87], [2.97, 1.77, 0.06]);
        m.box_(indoor(0.2), CAST, [0., 2.095, d * 7.88], [2.98, 0.1, 1.93]);
    }
    for s in SIDES {
        let sx = |x: f64| s * x;
        m.box_(IRON, DARK, [sx(0.976), 0.881, d * 9.392], [0.465, 0.524, 0.056]);
        m.box_(PAINT, rgb(0xac2025), [sx(0.878), 1.615, d * 9.405], [0.54, 0.299, 0.054]);
        lamp(shell, [sx(0.754), 1.615, d * 9.43], d, 0.112, lit, if forward { rgb(0xfff5e5) } else { GREY });
        lamp(shell, [sx(1.002), 1.615, d * 9.43], d, 0.112, None, rgb(0x793738));
        m.ring_with(RUBBERY, DARK, &face, sx(0.607), 3.205, 1.146, 0.85, 0.002, 0.041, &glazing, 0.018, 2.);
        shell.pane().sheet(COATED, PANE, &glazing, sx(0.06), 2.81, sx(1.15), 3.60, None);
        let wall = |z, y| [sx(half(y)), y, d * z];
        let section = |a, b, c, l: f64, u: f64| {
            m.quad(PAINT, c, wall(l, a), wall(edge(a), a), wall(edge(b), b), wall(u, b), None, None, None);
        };
        section(1.32, 2.38, IVORY, 0., 0.);
        section(2.38, 2.65, RED, 8.017, 7.91);
        section(2.65, 3.28, RED, 7.91, 7.78);
        section(3.28, 3.86, RED, 6.92, 7.21);
        // 흰 옆판, 운전실의 작은 옆창, 파란 지붕 어깨
        m.quad(PAINT, IVORY, wall(0., 2.38), wall(8.017, 2.38), wall(7.91, 2.65), wall(0., 2.65), None, None, None);
        m.sheet(PAINT, IVORY, &wall, 0., 2.65, 7.11, 3.28, None);
        m.tri(PAINT, IVORY, wall(7.78, 2.65), wall(7.91, 2.65), wall(7.78, 3.28));
        m.quad(PAINT, BLUE, wall(0., 3.28), wall(6.92, 3.28), wall(7.21, 3.86), wall(0., 3.86), None, None, None);
        m.sheet(PAINT, BLUE, &wall, 0., 0.978, 6.88, 1.32, None);
        m.fill(PAINT, BLUE, &wall, &[[6.88, 0.978], [7.85, 0.45], [8.70, 0.45], [8.70, 1.32], [6.88, 1.32]]);
        m.ring_with(RUBBERY, DARK, &wall, 7.445, 2.965, 0.67, 0.63, 0.001, 0.041, &|z, y| [sx(1.472), y, d * z], 0.056, 3.);
        shell.pane().sheet(COATED, PANE, &|z, y| [sx(1.472), y, d * z], 7.14, 2.68, 7.75, 3.25, None);
        let side = side_at(sx(1.51));
        m.sheet(IRON, DARK, &side, d * 6.15, 1.079, d * 6.84, 3.26, None);
        m.sheet(PAINT, IVORY, &side_at(sx(1.517)), d * 6.172, 1.105, d * 6.818, 3.242, None);
        m.box_(IRON, DARK, [sx(1.528), 1.066, d * 6.492], [0.059, 0.153, 0.686]);
        // 기계실 흡기 그릴
        let slope = |z, y| [sx(half(y) + 0.013), y, d * z];
        m.sheet(IRON, DARK, &slope, 4.71, 3.33, 5.75, 3.818, None);
        if !shell.near {
            continue;
        }
        for x in [0.848, 1.059] {
            m.rod(IRON, CAST, [sx(x), 0.962, d * 9.416], [sx(x), 0.962, d * 9.541], 0.097, 12., 0.084, true);
            m.rod(RUBBERY, DARK, [sx(x), 0.962, d * 9.541], [sx(x), 0.962, d * 9.55], 0.065, 12., 0.065, true);
        }
        for x in [0.242, 0.682, 1.038] {
            m.rod(STEEL, GREY, [sx(x), 1.275, d * 9.507], [sx(x), 1.275, d * 9.524], 0.024, 6., 0.024, true);
        }
        let handle = |y| [sx(1.265), y, d * 9.212];
        m.tube(STEEL, GREY, &[handle(1.736), [sx(1.292), 1.761, d * 9.239], [sx(1.292), 2.012, d * 9.239], handle(2.037)], 0.011, 7., false);
        m.box_(IRON, GREY, [sx(0.407), 2.425, d * 9.383], [0.074, 0.127, 0.092]);
        for k in 0..8 {
            let y = 3.363 + k as f64 * 0.057;
            m.sheet(STEEL, CAST, &|z, y| [sx(half(y) + 0.023), y, d * z], 4.73, y, 5.73, y + 0.014, None);
        }
        for z in [6.088, 6.903] {
            m.tube(
                STEEL,
                GREY,
                &[[sx(1.51), 1.103, d * z], [sx(1.58), 1.159, d * z], [sx(1.58), 2.801, d * z], [sx(1.51), 2.845, d * z]],
                0.017,
                8.,
                false,
            );
        }
        for y in [0.39, 0.715, 1.029] {
            m.box_(STEEL, CAST, [sx(1.434), y, d * 6.49], [0.195, 0.037, 0.48]);
        }
        m.box_(STEEL, GREY, [sx(1.547), 2.088, d * 6.71], [0.056, 0.04, 0.133]);
        m.box_(PAINT, RED, [sx(1.509), 3.314, d * 7.392], [0.064, 0.032, 1.022]);
        m.box_(STEEL, GRIME, [sx(1.534), 1.313, d * 6.495], [0.044, 0.125, 0.645]);
        for z in [0.675, 2.89, 5.56] {
            m.box_(IRON, rgb(0xc7c8c1), [sx(1.502), 2.276, d * z], [0.004, 1.942, 0.006]);
            m.box_(IRON, DARK, [sx(1.506), 1.207, d * z], [0.013, 0.123, 0.08]);
        }
        // 축과 두 갈래 암이 따로 보이는 유리 닦개.
        let wiper = |x, y| [sx(x), y, d * (nose(y) + 0.043)];
        for x in [0.82, 1.007] {
            m.rod(IRON, DARK, wiper(x, 2.692), wiper(x - 0.21, 3.17), 0.012, 7., 0.011, true);
            m.rod(STEEL, CAST, wiper(x, 2.692), [sx(x), 2.692, d * nose(2.692)], 0.026, 8., 0.026, true);
        }
        m.rod(RUBBERY, DARK, wiper(0.455, 3.511), wiper(0.799, 2.866), 0.019, 7., 0.019, true);
        m.rod(IRON, DARK, wiper(0.61, 3.17), wiper(0.797, 3.17), 0.012, 7., 0.012, true);
        parts::seat(m, [sx(0.653), 2.14, d * 7.497], d, rgb(0x3f5165), 0.515);
    }
    coupling(shell, d, 9.79, true);
}

fn locomotive(near: bool) -> Shapes {
    let shell = Shell::new(near);
    let m = &shell.body;
    let half = 9.38 - (3.86 - 2.38) * 0.61;
    m.box_(IRON, CAST, [0., 1.221, 0.], [2.95, 0.14, 15.15]);
    m.sheet(IRON, GREY, &top_at(3.86), -1.21, -half, 1.21, half, None);
    // 하단 파란 치마판을 양끝의 배장기까지 잇는다.
    for d in SIDES {
        cab(&shell, d);
        bogie(&shell, d * 4.95, 3., 0.625);
        for x in SIDES {
            m.box_(IRON, DARK, [x * 1.391, 1.035, d * 3.39], [0.206, 0.104, 6.83]);
            m.box_(COATED, GREY, [x * 0.935, 3.897, d * 4.71], [0.18, 0.074, 4.08]);
            for a in SIDES {
                let u = x * (0.45 + a * 0.067);
                m.rod(IRON, DARK, [u, 3.954, d * 7.48], [u, 3.954, d * 7.969], 0.031, 10., 0.059, true);
            }
            m.box_(IRON, CAST, [x * 0.45, 3.892, d * 7.646], [0.232, 0.065, 0.076]);
        }
    }
    equipment(&shell, 2.31);
    if near {
        for s in SIDES {
            let side = |u, y| [s * 1.509, y, -s * u];
            shell.text.sticker(COATED, label(256., 0., 256., 96.), &side, 0., 2.343, 2.125, 0.736);
            shell.text.sticker(COATED, label(0., 0., 256., 96.), &side, 0., 1.925, 0.371, 0.139);
        }
    }
    for (z, w) in [(-2.31, 1.05), (0., 2.81), (2.31, 1.05)] {
        m.box_(IRON, CAST, [0., 3.935, z], [1.36, 0.149, w]);
        if near {
            for k in 0..11 {
                let a = (k as f64 - 5.) * w * 0.085 + z;
                m.box_(STEEL, GREY, [0., 4.018, a], [1.28, 0.018, 0.031]);
            }
        }
    }
    // 앞쪽 집전기는 접고 뒤쪽만 전차선에 닿게 한다.
    if near {
        parts::pantograph(m, 5.24, -1., 3.86);
    } else {
        m.rod(IRON, DARK, [0., 3.95, 5.72], [0., 4.28, 4.45], 0.051, 6., 0.045, true);
        m.rod(IRON, DARK, [0., 4.28, 4.45], [0., 4.57, 5.56], 0.043, 6., 0.038, true);
        m.box_(IRON, DARK, [0., 4.58, 5.56], [1.42, 0.039, 0.08]);
    }
    m.box_(IRON, CAST, [0., 4.042, -5.24], [1.09, 0.088, 1.71]);
    for s in SIDES {
        m.rod(IRON, DARK, [s * 0.22, 4.05, -5.88], [s * 0.04, 4.186, -4.12], 0.033, 8., 0.04, true);
        m.rod(STEEL, DARK, [s * 0.04, 4.186, -4.12], [s * 0.23, 4.285, -5.56], 0.025, 8., 0.022, true);
        m.box_(STEEL, DARK, [0., 4.31, -5.56 + s * 0.14], [1.46, 0.031, 0.055]);
        m.box_(STEEL, GREY, [s * 0.22, 4.29, -5.56], [0.053, 0.033, 0.36]);
    }
    if near {
        for (i, z) in [-5.86, -4.62, -3.41, -1.74, 1.42, 3.45].into_iter().enumerate() {
            let base = if i < 2 { 3.86 } else { 3.94 };
            for s in SIDES {
                let x = s * 0.46;
                let h = if i < 2 { 4.02 } else { 4.291 };
                m.rod(IRON, CAST, [x, 3.86, z], [x, h, z], 0.057, 8., 0.057, true);
                for k in 0..6 {
                    let y = base + (h - base) * k as f64 / 6.;
                    m.rod(COATED, rgb(0x733c29), [x, y, z], [x, y + 0.023, z], 0.096, 10., 0.063, true);
                }
            }
        }
        for s in SIDES {
            m.tube(
                STEEL,
                GRIME,
                &[[s * 0.46, 4.133, -4.62], [s * 0.46, 4.305, -3.41], [s * 0.46, 4.305, 3.45], [s * 0.42, 4.1, 4.61]],
                0.016,
                7.,
                false,
            );
            m.rod(IRON, DARK, [s * 0.69, 3.86, s * 7.13], [s * 0.69, 4.449, s * 7.13], 0.021, 8., 0.01, true);
        }
    }
    shell.pack()
}

/// 차체와 지붕의 둥근 접합부. 윗면은 중앙으로 갈수록 완만해진다.
fn crown(m: &CoachMesh, end: f64, x: f64) {
    let arc = [[x, 3.24], [x - 0.013, 3.361], [x - 0.052, 3.461], [x - 0.13, 3.537], [x - 0.268, 3.598], [0.78, 3.668], [0., 3.693]];
    for s in SIDES {
        let row = |z| arc.map(|[u, y]| [u * s, y, z]);
        m.loft(COATED, rgb(0xcacac6), &row(-end), &row(end), false);
        for d in SIDES {
            let mut cap = vec![[0., 3.24]];
            cap.extend(arc.map(|[u, y]| [u * s, y]));
            m.fill(COATED, IVORY, &flat_at(d * end), &cap);
        }
        m.box_(STEEL, GREY, [s * (x + 0.008), 3.35, 0.], [0.028, 0.052, 2. * end]);
    }
}

fn cooler(shell: &Shell, z: f64, length: f64) {
    let m = &shell.body;
    let row = |w: f64, h: f64, l: f64| [[-w, h, z - l], [w, h, z - l], [w, h, z + l], [-w, h, z + l]];
    let base = row(0.91, 3.637, length / 2.);
    let rim = row(0.866, 3.741, length / 2. - 0.035);
    let top = row(0.768, 4.138, length / 2. - 0.376);
    m.loft(IRON, CAST, &base, &rim, true);
    m.loft(COATED, rgb(0xd2d1cc), &rim, &top, true);
    m.sheet(COATED, rgb(0xbdbcba), &top_at(4.138), -0.768, top[0][2], 0.768, top[2][2], None);
    for s in SIDES {
        let side = |p, y| [s * (0.872 - (y - 3.741) * 0.247), y, p];
        for d in SIDES {
            let p = z + d * length * 0.258;
            m.sheet(IRON, DARK, &side, p - 0.23, 3.832, p + 0.23, 4.062, None);
            if !shell.near {
                continue;
            }
            for k in 0..4 {
                let y = 3.873 + k as f64 * 0.05;
                m.sheet(IRON, CAST, &|p, y| [s * (0.877 - (y - 3.741) * 0.247), y, p], p - 0.23, y, p + 0.23, y + 0.016, None);
            }
        }
        if !shell.near {
            continue;
        }
        let p = z + s * length * 0.18;
        m.rod(IRON, DARK, [0., 4.139, p], [0., 4.151, p], 0.477, 24., 0.477, true);
        m.rod(STEEL, GREY, [0., 4.151, p], [0., 4.164, p], 0.106, 12., 0.106, true);
        for k in 0..13 {
            let x = (k as f64 - 6.) * 0.072;
            let span = (0.227 - x * x).sqrt();
            m.box_(IRON, GREY, [x, 4.169, p], [0.017, 0.011, 2. * span]);
        }
        m.box_(IRON, CAST, [0., 4.145, z + s * 0.013], [1.53, 0.017, 0.016]);
    }
}

/// 유리 자리에는 판을 대지 않고 외판과 내장 사이를 고무 테두리로 잇는다.
fn side_window(shell: &Shell, s: f64, z: f64, y: f64, w: f64, h: f64, matte: bool) {
    let m = &shell.body;
    let face = side_at(1.60 * s);
    let r = if matte { 0.09 } else { 0.056 };
    if shell.near {
        let seat = side_at(1.548 * s);
        m.ring_with(RUBBERY, DARK, &face, z, y, w, h, 0.002, 0.036, &seat, r, 4.);
        m.ring_with(STEEL, CAST, &side_at(1.609 * s), z, y, w - 0.008, h - 0.008, r, 0.011, &face, r - 0.008, 4.);
        m.ring_with(indoor(0.35), GREY, &seat, z, y, w - 0.072, h - 0.072, r, 0.015, &side_at(s * 1.487), r - 0.016, 4.);
        if matte {
            m.round(COATED, GREY, &seat, z, y, w - 0.067, h - 0.067, r, 4.);
        } else {
            shell.window.round(COATED, PANE, &seat, z, y, w - 0.067, h - 0.067, r, 4.);
        }
    } else {
        m.sheet(RUBBERY, DARK, &face, z - w / 2., y - h / 2., z + w / 2., y + h / 2., None);
        m.round(
            if matte { COATED } else { finish(0.09, 0., 1., 30.) },
            if matte { GREY } else { rgb(0x556063) },
            &side_at(1.609 * s),
            z,
            y,
            w - 0.087,
            h - 0.087,
            r,
            2.,
        );
    }
}

fn coach_side(shell: &Shell, s: f64) {
    let m = &shell.body;
    let side = side_at(s * 1.60);
    let stripe = |c, z0, z1, y0, y1| m.sheet(PAINT, c, &side, z0, y0, z1, y1, None);
    let lower = |slope: f64, c, z0, z1| {
        let wall = |z, y| [s * (1.6 - slope * (1.89 - y)), y, z];
        m.sheet(PAINT, c, &wall, z0, 1.014, z1, 1.89, None);
    };
    lower(0.046, IVORY, -10.51, 10.51);
    stripe(RED, -10.51, 10.51, 1.89, 1.995);
    stripe(RED, -10.51, 10.51, 2.765, 3.04);
    stripe(BLUE, -END, END, 3.04, 3.24);
    let mut edge = -10.51;
    if s < 0. {
        let (a, b) = (-10.145, -9.445);
        stripe(RED, edge, a, 1.995, 2.765);
        stripe(RED, a, b, 1.995, 2.49);
        stripe(RED, a, b, 2.711, 2.765);
        side_window(shell, s, (a + b) / 2., 2.6005, b - a, 0.221, true);
        edge = b;
    }
    for i in 0..9 {
        let z = FIRST + i as f64 * PITCH;
        stripe(RED, edge, z - 0.83, 1.995, 2.765);
        side_window(shell, s, z, 2.38, 1.66, 0.77, false);
        edge = z + 0.83;
    }
    stripe(RED, edge, 10.51, 1.995, 2.765);
    for e in SIDES {
        let z = DOOR * e;
        stripe(BLUE, e * 10.51, e * 10.546, 1.89, 3.04);
        stripe(BLUE, e * 11.394, e * END, 1.89, 3.04);
        stripe(IVORY, e * 10.51, e * 10.546, 0.51, 1.89);
        stripe(IVORY, e * 11.394, e * END, 0.51, 1.89);
        m.ring_with(RUBBERY, DARK, &side, z, 1.775, 0.848, 2.53, 0.003, 0.025, &side_at(s * 1.477), 0.023, 2.);
        m.box_(STEEL, CAST, [s * 1.57, 0.483, z], [0.162, 0.055, 0.835]);
        if shell.near {
            m.box_(STEEL, GREY, [s * 1.613, 3.043, z], [0.044, 0.041, 0.934]);
            m.rod(IRON, DARK, [s * 1.599, 3.156, z], [s * 1.64, 3.156, z], 0.052, 12., 0.042, true);
            m.rod(COATED, rgb(0xb76821), [s * 1.64, 3.156, z], [s * 1.65, 3.156, z], 0.033, 12., 0.028, true);
            m.tube(
                STEEL,
                GREY,
                &[[s * 1.61, 1.332, e * 11.445], [s * 1.655, 1.37, e * 11.445], [s * 1.655, 2.51, e * 11.445], [s * 1.61, 2.55, e * 11.445]],
                0.013,
                8.,
                false,
            );
        }
    }
    if !shell.near {
        return;
    }
    // 음각 환기 격자, 행선표 꽂이. 운행 구간을 임의로 특정하지 않는다.
    m.box_(STEEL, CAST, [s * 1.604, 1.714, 1.34], [0.022, 0.215, 0.716]);
    m.box_(COATED, IVORY, [s * 1.617, 1.714, 1.34], [0.009, 0.187, 0.68]);
    m.box_(PAINT, RED, [s * 1.624, 1.714, 1.34 + s * 0.253], [0.008, 0.187, 0.167]);
    shell.text.sticker(COATED, label(256., 0., 256., 96.), &|u, y| [s * 1.627, y, 1.34 - s * (u + 0.081)], 0., 1.714, 0.462, 0.178);
    m.box_(STEEL, CAST, [s * 1.59, 1.439, 1.221], [0.029, 0.19, 0.417]);
    for i in 0..4 {
        m.box_(STEEL, GREY, [s * 1.607, 1.389 + i as f64 * 0.035, 1.221], [0.014, 0.018, 0.366]);
    }
}

fn door(shell: &Shell, s: f64, end: f64) {
    let m = &shell.body;
    let z = DOOR * end;
    let face = side_at(s * 1.609);
    let seam = |f, c, a, b, y0, y1| m.sheet(f, c, &face, z + a, y0, z + b, y1, None);
    seam(STEEL, rgb(0xbfc1c0), -0.41, 0.41, 0.517, 1.89);
    seam(PAINT, BLUE, -0.41, 0.41, 1.89, 1.968);
    seam(PAINT, BLUE, -0.41, 0.41, 2.713, 3.03);
    for k in SIDES {
        seam(PAINT, BLUE, k * 0.41, k * 0.238, 1.968, 2.713);
        m.box_(RUBBERY, DARK, [s * 1.583, 1.773, z + k * 0.407], [0.059, 2.514, 0.01]);
    }
    m.ring_with(RUBBERY, DARK, &face, z, 2.3405, 0.476, 0.745, 0.003, 0.038, &side_at(s * 1.569), 0.074, 3.);
    shell.pane().round(COATED, PANE, &side_at(s * 1.569), z, 2.3405, 0.412, 0.68, 0.076, 3.);
    if !shell.near {
        return;
    }
    let h = z + end * 0.255;
    m.box_(IRON, CAST, [s * 1.615, 1.564, h], [0.018, 0.233, 0.166]);
    m.box_(STEEL, GREY, [s * 1.629, 1.564, h], [0.015, 0.208, 0.14]);
    m.box_(STEEL, DARK, [s * 1.638, 1.564, h - end * 0.041], [0.005, 0.144, 0.024]);
    m.box_(STEEL, IVORY, [s * 1.612, 1.605, z], [0.006, 0.149, 0.149]);
    let seats = label(if end < 0. { 0. } else { 256. }, 176., 256., 80.);
    shell.text.sticker(COATED, seats, &|u, y| [s * 1.616, y, z - s * u], 0., 1.773, 0.277, 0.091);
}
fn leaf(near: bool, s: f64, end: f64) -> Shapes {
    let shell = Shell::new(near);
    door(&shell, s, end);
    shell.pack()
}

/// 끝벽만 바꿔 객차 여섯 칸이 객실 메시를 공유한다.
fn gangway(shell: &Shell, d: f64, end: f64, width: f64, exposed: bool) {
    let m = &shell.body;
    let face = |p: f64| flat_at(d * (end + p));
    let wall = face(0.);
    m.sheet(COATED, IVORY, &wall, -width, 3.071, width, 3.24, None);
    m.sheet(COATED, IVORY, &wall, -width, 1.04, width, 1.181, None);
    for s in SIDES {
        m.sheet(COATED, IVORY, &wall, s * 0.48, 1.181, s * width, 3.071, None);
        m.fill(COATED, IVORY, &wall, &[[s * (width - 0.27), 1.04], [s * width, 1.04], [s * (width - 0.116), 0.53], [s * (width - 0.227), 0.53]]);
        if exposed {
            lamp(shell, [s * (width - 0.132), 3.137, d * end], d, 0.047, Some(TAIL), rgb(0xef331c));
            if shell.near {
                for y in [0.87, 1.135, 1.282] {
                    m.box_(STEEL, CAST, [s * (width - 0.181), y, d * (end + 0.006)], [0.073, 0.059, 0.013]);
                }
            }
        }
    }
    if exposed {
        m.ring_with(RUBBERY, DARK, &face(0.06), 0., 2.135, 1.098, 2.04, 0.17, 0.121, &face(-0.059), 0.112, 4.);
        m.ring(STEEL, GREY, &face(0.069), 0., 2.135, 1.115, 2.062, 0.197, 0.039);
        m.round(STEEL, rgb(0xbebebb), &face(-0.055), 0., 2.134, 0.847, 1.814, 0.132, 4.);
        m.round(RUBBERY, DARK, &face(-0.05), 0., 2.465, 0.452, 0.769, 0.094, 4.);
        m.round(COATED, PANE, &face(-0.045), 0., 2.465, 0.398, 0.718, 0.088, 4.);
        m.box_(STEEL, CAST, [0., 1.233, d * (end - 0.019)], [0.694, 0.067, 0.093]);
        if shell.near {
            for s in SIDES {
                for k in 0..7 {
                    m.box_(STEEL, CAST, [s * 0.49, 1.36 + 0.254 * k as f64, d * (end + 0.071)], [0.071, 0.054, 0.031]);
                }
            }
            m.box_(STEEL, CAST, [-0.317, 2.014, d * (end - 0.026)], [0.037, 0.187, 0.063]);
        }
    } else {
        let n = if shell.near { 5 } else { 1 };
        for k in 0..n {
            let u = 0.233 * k as f64 / n as f64;
            let peak = face(u + 0.089 / n as f64);
            for v in [u, u + 0.233 / n as f64] {
                m.ring_with(RUBBERY, if u == v { CAST } else { DARK }, &peak, 0., 2.123, 1.284, 2.226, 0.146, 0.068, &face(v), 0.117, 2.);
            }
        }
        m.sheet(RUBBERY, DARK, &face(-0.021), -0.502, 1.147, 0.502, 3.09, None);
    }
    coupling(shell, d, end + 0.235, false);
}

fn end_wall(near: bool, tail: bool) -> Shapes {
    let shell = Shell::new(near);
    gangway(&shell, 1., END, 1.6, tail);
    shell.pack()
}

fn vestibule(m: &CoachMesh, d: f64) {
    // 옆문 안쪽 3단 발판. 문 마디를 움직이면 실제로 드러나는 공간이다.
    m.box_(indoor(0.41), rgb(0x889693), [0., 1.148, d * 10.946], [1.525, 0.094, 1.112]);
    for s in SIDES {
        for k in 0..3 {
            let h = 0.548 + k as f64 * 0.216;
            let x = s * (1.436 - k as f64 * 0.269);
            m.box_(indoor(0.44), rgb(0x77858b), [x, h + 0.109, d * DOOR], [0.27, 0.214, 0.872]);
            m.box_(STEEL, rgb(0xd6c794), [x + s * 0.118, h + 0.216, d * DOOR], [0.045, 0.021, 0.869]);
        }
        for z in [DOOR - 0.47, DOOR + 0.47] {
            m.box_(indoor(0.38), rgb(0xbabec3), [s * 1.154, 1.812, z * d], [0.79, 2.54, 0.059]);
            m.tube(
                STEEL,
                GREY,
                &[
                    [s * 1.42, 1.472, z * d],
                    [s * 1.42, 1.472, (z + (DOOR - z) * 0.143) * d],
                    [s * 0.823, 1.966, (z + (DOOR - z) * 0.143) * d],
                    [s * 0.823, 1.966, z * d],
                ],
                0.023,
                7.,
                false,
            );
        }
    }
    m.box_(indoor(1.8), IVORY, [0., 3.085, d * DOOR], [0.921, 0.052, 0.22]);
}

fn saloon(m: &CoachMesh) {
    let blue = rgb(0x263669);
    let ivory = rgb(0xe3dcc8);
    m.box_(indoor(0.39), rgb(0x6c8684), [0., 1.131, 0.], [3.024, 0.128, 20.98]);
    m.box_(indoor(0.47), ivory, [0., 3.156, 0.], [3.122, 0.096, 20.98]);
    for z in [-7.716, 10.43] {
        m.box_(indoor(0.43), ivory, [0., 2.182, z], [3.087, 1.989, 0.058]);
        m.box_(indoor(0.38), GREY, [0., 2.159, z], [0.807, 1.918, 0.11]);
        m.box_(indoor(0.19), PANE, [0., 2.417, z], [0.485, 0.698, 0.121]);
    }
    for s in SIDES {
        vestibule(m, s);
        m.box_(indoor(0.42), ivory, [s * 1.486, 1.585, 1.348], [0.102, 0.785, 18.10]);
        m.box_(indoor(0.42), ivory, [s * 1.49, 2.96, 1.348], [0.095, 0.375, 18.10]);
        m.box_(indoor(0.42), GREY, [s * 1.162, 2.796, 1.348], [0.599, 0.054, 18.10]);
        m.box_(indoor(0.43), RED, [s * 0.866, 2.831, 1.348], [0.027, 0.039, 18.10]);
        for k in 0..9 {
            let z = FIRST + k as f64 * PITCH;
            m.box_(indoor(1.91), IVORY, [s * 0.768, 3.104, z], [0.137, 0.021, 1.781]);
            m.box_(indoor(0.27), CAST, [s * 0.306, 3.101, z], [0.178, 0.019, 0.678]);
            for d in SIDES {
                m.box_(indoor(0.44), rgb(0xb7a98e), [s * 1.434, 2.368, z + d * 0.783], [0.06, 0.778, 0.128]);
            }
            if (k + (s > 0.) as usize) % 4 == 1 {
                m.housing(indoor(0.29), if k == 1 { BLUE } else { CAST }, [s * 1.133, 2.941, z], [0.389, 0.225, 0.526], 0.043, 'z', 2.);
                m.box_(indoor(0.35), GRIME, [s * 0.935, 2.94, z], [0.021, 0.214, 0.057]);
            }
        }
        for row in 0..18 {
            let z = FIRST - PITCH * 0.25 + row as f64 * 0.965;
            for (col, x) in [0.558, 1.113].into_iter().enumerate() {
                let at = [s * x, 1.195, z];
                parts::seat(m, at, -1., blue, 0.531);
                m.tube(
                    IRON,
                    DARK,
                    &[
                        [s * x - 0.10, 2.37, z + 0.38],
                        [s * x - 0.066, 2.418, z + 0.38],
                        [s * x + 0.066, 2.418, z + 0.38],
                        [s * x + 0.1, 2.37, z + 0.38],
                    ],
                    0.012,
                    6.,
                    false,
                );
                // 2+2 배치에서 창가와 통로를 번갈아 비운다.
                let i = (row * 3 + col * 5 + if s > 0. { 4 } else { 0 }) % 11;
                if i < 2 {
                    parts::passenger(m, at, -1., if i == 0 { rgb(0x506076) } else { rgb(0x8b554a) }, DARK);
                }
            }
        }
    }
}

fn coach(near: bool) -> Shapes {
    let shell = Shell::new(near);
    crown(&shell.body, END, 1.6);
    for s in SIDES {
        coach_side(&shell, s);
        door(&shell, s, 1.);
        bogie(&shell, s * 7.95, 2.10, 0.43);
    }
    for z in [-4.673, 1.346, 7.365] {
        cooler(&shell, z, 4.385);
    }
    gangway(&shell, -1., END, 1.6, false);
    shell.body.box_(IRON, CAST, [0., 1.025, 0.], [3.093, 0.128, 20.98]);
    equipment(&shell, 5.853);
    if near {
        saloon(&shell.body);
    }
    shell.pack()
}

/// 객차 전원을 별도 공급하는 17.97 m 발전차. 발전차를 편성한 운행표가 생길 때만 연결한다.
/// 스테인리스 골판 띠와 중앙의 차광 그릴 3개, 냉방기 하나가 일반 객차와 다르다.
#[allow(dead_code)]
pub(super) fn generator(near: bool) -> Shapes {
    let shell = Shell::new(near);
    let m = &shell.body;
    let end = 8.75;
    let x = 1.5;
    crown(m, end, x);
    cooler(&shell, 5.02, 2.46);
    m.box_(IRON, CAST, [0., 1.037, 0.], [2.819, 0.12, 17.49]);
    equipment(&shell, 3.26);
    for s in SIDES {
        bogie(&shell, s * 5.7, 2.5, 0.43);
        gangway(&shell, s, end, x, s > 0.);
        let wall = side_at(s * x);
        let panel = side_at(s * 1.514);
        m.sheet(PAINT, IVORY, &wall, -end, 1.015, end, 1.202, None);
        m.sheet(STEEL, rgb(0x827d76), &wall, -end, 1.202, end, 1.917, None);
        m.sheet(PAINT, rgb(0xb74140), &wall, -end, 1.917, end, 3.09, None);
        m.sheet(PAINT, BLUE, &wall, -end, 3.09, end, 3.24, None);
        m.sheet(PAINT, IVORY, &wall, -3.51, 0.627, 3.51, 1.015, None);
        if near {
            for k in 0..8 {
                let y = 1.236 + k as f64 * 0.087;
                m.box_(STEEL, CAST, [s * 1.505, y, 0.], [0.013, 0.016, 17.492]);
            }
        }
        for d in SIDES {
            let z = d * 7.17;
            m.sheet(RUBBERY, DARK, &panel, z - 0.48, 1.026, z + 0.48, 3.101, None);
            m.sheet(PAINT, rgb(0xbc4644), &side_at(s * 1.522), z - 0.451, 1.912, z + 0.451, 3.071, None);
            m.sheet(STEEL, rgb(0x847e77), &side_at(s * 1.523), z - 0.451, 1.086, z + 0.451, 1.912, None);
            m.round(RUBBERY, DARK, &side_at(s * 1.532), z, 2.525, 0.476, 0.795, 0.079, 3.);
            m.round(COATED, PANE, &side_at(s * 1.537), z, 2.525, 0.411, 0.73, 0.067, 3.);
            if near {
                for a in SIDES {
                    let q = z + a * 0.528;
                    m.tube(
                        STEEL,
                        GREY,
                        &[[s * 1.522, 0.986, q], [s * 1.586, 1.044, q], [s * 1.586, 2.127, q], [s * 1.522, 2.19, q]],
                        0.018,
                        8.,
                        false,
                    );
                }
                m.box_(IRON, CAST, [s * 1.431, 1.088, z], [0.29, 0.034, 0.86]);
            }
        }
        for (z, vent) in [(-4.491, true), (-2.33, true), (0.275, false), (1.54, true), (2.89, false), (4.82, false)] {
            m.round(RUBBERY, DARK, &panel, z, 2.429, 0.819, 0.809, 0.094, 3.);
            if vent {
                if near {
                    for k in 0..12 {
                        let y = 2.105 + k as f64 * 0.059;
                        m.box_(STEEL, CAST, [s * 1.531, y, z], [0.036, 0.023, 0.709]);
                    }
                }
            } else {
                m.round(COATED, PANE, &side_at(s * 1.525), z, 2.429, 0.734, 0.728, 0.078, 3.);
                m.box_(STEEL, GREY, [s * 1.533, 2.55, z], [0.014, 0.024, 0.741]);
            }
        }
    }
    for z in [-4.08, 0.421] {
        m.box_(IRON, CAST, [0., 3.734, z], [2.042, 0.312, 2.697]);
        m.box_(IRON, DARK, [0., 3.915, z], [1.876, 0.072, 2.462]);
        if near {
            for k in 0..26 {
                m.box_(STEEL, CAST, [0., 3.958, z + (k as f64 - 12.5) * 0.089], [1.787, 0.025, 0.029]);
            }
            m.rod(IRON, DARK, [0., 3.918, z + 1.043], [0., 4.016, z + 1.043], 0.149, 18., 0.149, true);
        }
    }
    shell.pack()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_fits_drawing() {
        for near in [true, false] {
            let g = generator(near);
            let bounds = Shape::Coach(g.body.clone()).bounding_box();
            let triangles = g.body.indices.len() / 3;
            println!("발전차 near={near} 삼각형 {triangles} {bounds:?}");
            assert!(triangles < if near { 170_000 } else { 9_000 });
            assert!(bounds.min.z >= -8.986 && bounds.max.z <= 8.986);
            assert!(bounds.min.x >= -1.61 && bounds.max.x <= 1.61);
            assert!(bounds.min.y > -0.05 && bounds.max.y < 4.20);
        }
    }

    #[test]
    fn mugunghwa_consist_and_geometry() {
        let set = make(&Surfaces::default());
        let lengths = [19.58, 23.50, 23.50, 23.50, 23.50, 23.50, 23.50];
        assert_eq!(set.cars.len(), lengths.len());
        let mut seen = std::collections::HashMap::new();
        for (i, car) in set.cars.iter().enumerate() {
            assert_eq!(car.leaves.is_some(), i > 0);
            assert!(car.near.iter().all(|d| !car.middle.contains(d)));
            if i > 0 {
                let closed = car.doors([0., 0.]).unwrap();
                let open = car.doors([1., 0.]).unwrap();
                assert!(open[0].1.elements[12] < 0.);
                assert!((open[0].1.elements[14] - 0.97).abs() < 1e-6);
                assert_eq!(closed[1].1.elements, open[1].1.elements);
            }
            for (list, limit) in [(&car.near, 170_000), (&car.middle, 9_000)] {
                let mut triangles = 0;
                for d in list {
                    let draw = &set.model.draws[*d];
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    assert!(!draw.visible);
                    triangles += g.indices.len() / 3;
                    seen.insert(Arc::as_ptr(g), g.vertices.len() * 40 + g.indices.len() * 4);
                    let size = draw.shape.bounding_box();
                    assert!(size.min.y > -0.05 && size.max.y < 4.75, "{i} {size:?}");
                    assert!(size.min.x >= -1.68 && size.max.x <= 1.68, "{i} {size:?}");
                    let half = lengths[i] * 0.5 + 0.005;
                    assert!(size.min.z > -half && size.max.z < half, "{i} {size:?}");
                    assert!(g.vertices.iter().all(|v| v.position.iter().all(|n| n.is_finite())));
                }
                println!("무궁화호 {i} 삼각형 {triangles}/{limit}");
                assert!(triangles > 0 && triangles < limit);
            }
        }
        let bytes: usize = seen.values().sum();
        println!("무궁화호 중복 제외 메시 {bytes} B, 512×256 RGBA 1장");
        assert!(bytes < 40_000_000);
    }
}
