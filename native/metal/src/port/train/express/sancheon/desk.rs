//! 110000호대 산천의 운전대. 후기형 140751의 사진은 기구의 상대 위치 참고용이다.
//! https://www.korea.net/upload/content/editImage/Seoul_Gyeonggang_Line_KTX_03.jpg
//! 실제 16호의 좌우 손 위치, 원형계별 기능, 레버 각도와 지침 범위는 미확인이다.
//! 지정 속도나 특정 주행 상태를 고정 표시하지 않는다.
use super::super::Control;
use super::*;
use crate::train::intercity::{cross, minus, normalize};

const PAPER_X: f64 = 0.043;
const INK: f64 = rgb(0x13191e);
const IVORY: f64 = rgb(0xe3e7de);
const METER: Finish = display(0.72, 7.);
const SCALE: Finish = display(1.12, 7.);

// SRT와 공유하는 네 화면의 꼭짓점은 그대로다. 실제 두 삼각형의 공통 대각선은 a→c다.
pub(super) fn screen_at(i: usize, u: f64, v: f64, dz: f64) -> V {
    let [a, b, c, d] = SCREENS[i].corners;
    let mut p = [0, 1, 2].map(|j| {
        if u >= v {
            (1. - u) * a[j] + (u - v) * b[j] + v * c[j]
        } else {
            (1. - v) * a[j] + (v - u) * d[j] + u * c[j]
        }
    });
    p[2] += dz;
    p
}

#[derive(Clone, Copy)]
struct Face {
    origin: V,
    right: V,
    up: V,
    normal: V,
}

impl Face {
    fn new(origin: V, h: V, v: V) -> Self {
        let right = normalize(h);
        let normal = normalize(cross(h, v));
        Self {
            origin,
            right,
            up: cross(normal, right),
            normal,
        }
    }
    fn point(self, x: f64, y: f64, d: f64) -> V {
        [0, 1, 2].map(|i| self.origin[i] + x * self.right[i] + y * self.up[i] + d * self.normal[i])
    }
    fn home(self, depth: f64) -> Matrix4 {
        let (u, v, n) = (self.right, self.up, self.normal);
        let [x, y, z] = self.point(0., 0., depth);
        Matrix4 {
            elements: [u[0], u[1], u[2], 0., v[0], v[1], v[2], 0., n[0], n[1], n[2], 0., x, y, z, 1.],
        }
    }
}

// 원판은 휘어진 상판의 접평면에 둔다. 전자 지침은 중앙 왼쪽 LCD 면 안에서만 돈다.
#[derive(Clone, Copy)]
struct Dial {
    key: &'static str,
    face: Face,
    r: f64,
    half: f64,
    depth: f64,
}

fn dials() -> [Dial; 4] {
    let meter = |key: &'static str, x: f64, y: f64, r: f64| {
        let at = |u, v| console_face(x + u, y + v, 0.022);
        let face = Face::new(at(0., 0.), minus(at(0.001, 0.), at(-0.001, 0.)), minus(at(0., 0.001), at(0., -0.001)));
        Dial {
            key,
            face,
            r,
            half: 2.38,
            depth: 0.005,
        }
    };
    let lcd = |u, v| screen_at(1, u, v, 0.004);
    let face = Face::new(lcd(0.46, 0.47), minus(lcd(1., 0.47), lcd(0., 0.47)), minus(lcd(0.46, 0.), lcd(0.46, 1.)));
    [
        meter("pressure_main", -0.619, 2.685, 0.055),
        meter("pressure_brake", -0.619, 2.562, 0.044),
        meter("current", 0.362, 2.688, 0.044),
        Dial {
            key: "speed",
            face,
            r: 0.054,
            half: js::PI * 0.72,
            depth: 0.003,
        },
    ]
}

impl Dial {
    fn color(self) -> f64 {
        if self.key == "speed" { IVORY } else { rgb(0xb83421) }
    }
    fn ticks(self, m: &CoachMesh, n: i32, ink: f64) {
        for j in 0..=n {
            let a = self.half * (2. * f64::from(j) / f64::from(n) - 1.);
            let (s, c) = a.sin_cos();
            let len = if j % 4 == 0 { 0.66 } else { 0.77 };
            let p = |d: f64, w: f64| self.face.point(self.r * d * s + w * c, self.r * d * c - w * s, 0.0016);
            m.quad(
                SCALE,
                ink,
                p(len, -0.0008),
                p(len, 0.0008),
                p(0.88, 0.0008),
                p(0.88, -0.0008),
                None,
                None,
                None,
            );
        }
        m.rod(
            METER,
            ink,
            self.face.origin,
            self.face.point(0., 0., self.depth + 0.001),
            0.004,
            10.,
            0.0035,
            true,
        );
    }
}

pub(super) fn meters(m: &CoachMesh) {
    for dial in dials().into_iter().take(3) {
        let Dial { face, r, .. } = dial;
        let pale = face.origin[0] < 0.;
        let center = face.origin;
        m.rod(
            indoor(0.17),
            DARK,
            face.point(0., 0., -0.028),
            face.point(0., 0., -0.0018),
            r,
            24.,
            r * 0.99,
            true,
        );
        m.rod(
            METER,
            if pale { rgb(0xd1d3c4) } else { rgb(0x20242a) },
            face.point(0., 0., -0.002),
            center,
            r * 0.94,
            24.,
            r * 0.92,
            true,
        );
        dial.ticks(m, 16, if pale { INK } else { IVORY });
    }
}

// 왼쪽 가로 화면의 세 반원 눈금과 하단 표시 칸, 오른쪽 가로 화면의 10량 구성도.
// 중앙 오른쪽은 사진에서 내용이 확인되지 않아 키와 외곽 표시등만 남긴다.
pub(super) fn lcd(m: &CoachMesh, i: usize) {
    let surface = |u, v| screen_at(i, u, v, 0.004);
    let line = |c: f64, l: f64, t: f64, r: f64, b: f64| m.sheet(METER, c, &surface, l, t, r, b, None);
    if i == 0 || i == 3 {
        for k in 0..10 {
            let u = 0.04 + f64::from(k) * 0.092;
            line(rgb(0x458599), u, 0.052, u + 0.092, 0.117);
        }
        for k in 0..6 {
            let u = 0.042 + k as f64 * 0.154;
            line(rgb([0x5577a8, 0x548898, 0x577486][k % 3]), u, 0.864, u + 0.144, 0.935);
        }
        if i == 0 {
            for x in [0.192, 0.50, 0.808] {
                for k in 0..=16 {
                    let (s, c) = (js::PI * f64::from(k) / 16.).sin_cos();
                    let p = |r: f64, t: f64| surface(x - 0.131 * r * c + t * s, 0.382 - 0.15 * r * s - t * c);
                    let r = if k % 4 == 0 { 0.69 } else { 0.82 };
                    m.quad(SCALE, IVORY, p(r, -0.003), p(1., -0.003), p(1., 0.003), p(r, 0.003), None, None, None);
                }
                line(rgb(0x438597), x - 0.11, 0.421, x + 0.11, 0.452);
            }
            for k in 0..5 {
                let v = 0.52 + f64::from(k) * 0.063;
                line(rgb(0x82a3ac), 0.068, v, 0.222, v + 0.029);
                for j in 0..12 {
                    let u = 0.273 + f64::from(j) * 0.055;
                    line(rgb(0x526677), u, v, u + 0.046, v + 0.027);
                }
            }
        } else {
            for k in 0..10 {
                let u = 0.050 + f64::from(k) * 0.091;
                line(rgb(0x81afa7), u, 0.245, u + 0.080, 0.385);
                line(rgb(0x708690), u + 0.012, 0.401, u + 0.068, 0.427);
                for j in 0..3 {
                    let v = 0.515 + f64::from(j) * 0.094;
                    line(rgb(0x566b78), u, v, u + 0.080, v + 0.062);
                }
            }
        }
    } else {
        if i == 1 {
            dials()[3].ticks(m, 28, IVORY);
            for k in 0..3 {
                let u = 0.185 + f64::from(k) * 0.178;
                line(rgb(0x386a5d), u, 0.837, u + 0.164, 0.922);
            }
            for k in 0..7 {
                let v = 0.115 + f64::from(k) * 0.108;
                line(rgb(0x78969f), 0.885, v, 0.96, v + 0.061);
            }
        }
        // 두 줄의 기존 키를 비스듬한 패널까지 잇는다. 키 중심은 화면보다 5 mm 앞으로 온다.
        let backing = |depth| {
            [
                screen_at(i, -0.025, 1.062, depth),
                screen_at(i, 1.025, 1.062, depth),
                screen_at(i, 1.025, 1.230, depth),
                screen_at(i, -0.025, 1.230, depth),
            ]
        };
        let face = backing(0.0025);
        m.loft(indoor(0.14), INK, &backing(-0.024), &face, true);
        let [a, b, c, d] = face;
        m.quad(indoor(0.18), DARK, a, b, c, d, None, None, None);
        // 양쪽 세로 베젤의 기능 키와 위쪽 작은 유색 램프.
        for k in 0..9 {
            let y = 0.074 + 0.106 * f64::from(k);
            let key = |out: f64| {
                [
                    screen_at(i, 1.01, y - 0.036, out),
                    screen_at(i, 1.083, y - 0.036, out),
                    screen_at(i, 1.083, y + 0.036, out),
                    screen_at(i, 1.01, y + 0.036, out),
                ]
            };
            let cap = key(0.011);
            m.loft(indoor(0.23), INK, &key(0.002), &cap, true);
            let [a, b, c, d] = cap;
            m.quad(indoor(0.35), rgb(0x999f9a), a, b, c, d, None, None, None);
        }
        let p = |out| screen_at(i, 0.075, -0.026, out);
        m.rod(METER, rgb(0x76b786), p(0.005), p(0.010), 0.0036, 8., 0.0033, true);
    }
}

struct Handle {
    key: &'static str,
    x: f64,
    d: f64,
    height: f64,
    width: f64,
    r: f64,
    rest: f64,
    span: f64,
}

const HANDLES: [Handle; 3] = [
    Handle {
        key: "reverser",
        x: -0.396,
        d: 3.079,
        height: 0.064,
        width: 0.068,
        r: 0.015,
        rest: 0.,
        span: -0.22,
    },
    Handle {
        key: "brake",
        x: -0.194,
        d: 3.090,
        height: 0.068,
        width: 0.096,
        r: 0.019,
        rest: -0.17,
        span: 0.45,
    },
    Handle {
        key: "throttle",
        x: 0.303,
        d: 3.108,
        height: 0.108,
        width: 0.108,
        r: 0.020,
        rest: 0.18,
        span: -0.37,
    },
];

impl Handle {
    fn pivot(&self) -> V {
        [
            self.x,
            2.455 + (3.27 - self.d) * 0.134 + 0.036,
            TIP + self.d + 0.20 * (self.x / 1.05).powi(2),
        ]
    }

    fn build(&self, m: &CoachMesh) {
        let stop = self.key == "reverser";
        let [x, y, z] = self.pivot();
        let d = if stop { 0.067 } else { 0.098 };
        m.housing(
            indoor(0.19),
            rgb(0x303439),
            [x, y - 0.031, z],
            [if stop { 0.084 } else { 0.114 }, 0.054, 2. * d + 0.022],
            0.013,
            'y',
            2.,
        );
        m.box_(indoor(0.18), INK, [x, y - 0.004, z], [0.028, 0.008, 2. * d - 0.012]);
        let n = if stop { 2 } else { 8 };
        let plate = |a: f64, b: f64| [x + a, y - 0.003, z - b];
        for i in 0..=n {
            let p = (d - 0.01) * (2. * f64::from(i) / f64::from(n) - 1.);
            m.sheet(
                METER,
                IVORY,
                &plate,
                0.019,
                p - 0.001,
                if i % 2 == 0 { 0.030 } else { 0.025 },
                p + 0.001,
                None,
            );
        }
    }

    fn grip(&self, m: &CoachMesh) {
        let at = |x: f64| [x, self.height, 0.];
        m.rod(STEEL, SILVER, [0., -0.004, 0.], at(0.), 0.011, 8., 0.009, true);
        m.rod(indoor(0.24), DARK, [0., self.height - 0.025, 0.], at(0.), 0.012, 10., self.r, true);
        let w = self.width * 0.5;
        m.rod(indoor(0.22), INK, at(-w + 0.006), at(w - 0.006), self.r, 12., self.r, false);
        for s in SIDES {
            m.rod(indoor(0.29), FRAME, at(s * (w - 0.006)), at(s * w), self.r, 12., self.r - 0.004, true);
        }
    }
}

// 앞쪽을 낮춘 경사 서류대. 원래의 고정 종이는 하단 키를 가리고 활자 막대가 종이에서 떠 있었다.
fn tray(x: f64, t: f64, h: f64) -> V {
    [PAPER_X + x, 2.488 + 0.040 * t + h, TIP + 3.243 - 0.294 * t]
}

pub(super) fn support(m: &CoachMesh) {
    covered_support(m, FRAME);
}

pub(super) fn covered_support(m: &CoachMesh, cover: f64) {
    let edge = |h| [tray(-0.159, 0., h), tray(0.159, 0., h), tray(0.159, 1., h), tray(-0.159, 1., h)];
    let upper = edge(0.);
    m.loft(indoor(0.19), DARK, &edge(-0.041), &upper, true);
    let [a, b, c, d] = upper;
    m.quad(indoor(0.22), cover, a, b, c, d, None, None, None);
    for s in SIDES {
        let page = |x: f64, t: f64| tray(x, t, 0.001 + 0.018 * x.abs());
        let ink = |x: f64, t: f64| tray(x, t, 0.0017 + 0.018 * x.abs());
        m.sheet(
            indoor(0.48),
            rgb(0xe1ded3),
            &page,
            s * 0.075 - 0.074,
            0.037,
            s * 0.075 + 0.074,
            0.963,
            None,
        );
        for i in 0..9 {
            let t = 0.110 + f64::from(i) * 0.098;
            let c = if i == 6 && s < 0. { rgb(0xb67065) } else { rgb(0x95999a) };
            let x = 0.075 * s;
            m.sheet(indoor(0.38), c, &ink, x - 0.066, t, x - 0.035, t + 0.010, None);
            m.sheet(indoor(0.38), c, &ink, x - 0.025, t, x + 0.065, t + 0.010, None);
        }
        m.rod(
            indoor(0.22),
            DARK,
            tray(s * 0.155, 0., 0.003),
            tray(s * 0.155, 1., 0.003),
            0.004,
            8.,
            0.004,
            true,
        );
    }
    for handle in HANDLES {
        handle.build(m);
    }
}

fn moving_mesh() -> CoachMesh {
    let m = mesh();
    m.surface.set(Some(cab_finish));
    m
}

pub(super) fn install(model: &mut Model, car: &mut Car, index: usize, node: usize, look: &Look, controls: &mut Vec<Control>) {
    debug_assert!(index == 0 || index == 9);
    let mut put = |name: &'static str, m: CoachMesh, home: Matrix4, motion: Motion| {
        let pivot = model.node(node, home);
        attach(model, &mut car.near, &Shapes::pack(m, mesh(), mesh()), pivot, car.turned, look);
        controls.push((index, name, pivot, home, motion));
    };
    // 역전기만 ±1, 나머지는 0..1. 바깥 주름대는 기능 미상이라 console에 고정한다.
    for handle in HANDLES {
        let m = moving_mesh();
        handle.grip(&m);
        let [x, y, z] = handle.pivot();
        let home = posed(v3(x, y, z), Euler::new(handle.rest, 0., 0.));
        put(handle.key, m, home, Motion::Turn([1., 0., 0.], handle.span));
    }
    for dial in dials() {
        let m = moving_mesh();
        let (s, c) = (-dial.half).sin_cos();
        let p = |r: f64, w: f64| [r * dial.r * s + w * c, r * dial.r * c - w * s, 0.];
        m.quad(
            SCALE,
            dial.color(),
            p(-0.15, -0.0019),
            p(-0.15, 0.0019),
            p(0.76, 0.0008),
            p(0.76, -0.0008),
            None,
            None,
            None,
        );
        put(dial.key, m, dial.face.home(dial.depth), Motion::Turn([0., 0., 1.], -2. * dial.half));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VARIANTS: [Look; 2] = [LOOK, super::super::super::srt::LOOK];

    fn parts(look: &Look, index: usize) -> (Model, Vec<Control>) {
        let mut model = Model::default();
        let mut controls = Vec::new();
        let mut car = Car {
            turned: index == 9,
            ..Car::default()
        };
        install(&mut model, &mut car, index, 0, look, &mut controls);
        assert_eq!((car.near.len(), controls.len()), (7, 7));
        assert!(car.joints.is_empty() && car.middle.is_empty());
        (model, controls)
    }

    fn point(pose: Matrix4, [x, y, z]: V) -> V {
        let p = *v3(x, y, z).apply_matrix4(pose);
        [p.x, p.y, p.z]
    }

    #[test]
    fn both_variants_share_the_seven_axes_at_each_end() {
        for index in [0, 9] {
            let (_, a) = parts(&VARIANTS[0], index);
            let (_, b) = parts(&VARIANTS[1], index);
            assert_eq!(a, b);
            for key in ["reverser", "brake", "throttle", "pressure_main", "pressure_brake", "current", "speed"] {
                assert_eq!(b.iter().filter(|c| c.0 == index && c.1 == key).count(), 1);
            }
        }
    }

    #[test]
    fn physical_and_lcd_needles_track_their_own_faces() {
        for look in &VARIANTS {
            check_dials(look);
        }
    }

    fn check_dials(look: &Look) {
        let (model, controls) = parts(look, 0);
        for dial in dials() {
            let &(_, key, node, home, motion) = controls.iter().find(|c| c.1 == dial.key).unwrap();
            let draw = model.draws.iter().find(|d| d.node == node).unwrap();
            let Shape::Coach(g) = &draw.shape else { panic!() };
            let tip = along(g.vertices[2].position.map(f64::from), g.vertices[3].position.map(f64::from), 0.5);
            let n = if key == "speed" { 28 } else { 16 };
            for i in 0..=n {
                let t = f64::from(i) / f64::from(n);
                let (s, c) = ((2. * t - 1.) * dial.half).sin_cos();
                let expect = dial.face.point(dial.r * 0.76 * s, dial.r * 0.76 * c, dial.depth);
                let p = point(motion.at(home, t), tip);
                assert!(js::hypot(&minus(p, expect)) < 1e-6, "{key} {i} {p:?}");
                if key == "speed" {
                    let [a, b, _, d] = SCREENS[1].corners;
                    let u = (p[0] - a[0]) / (b[0] - a[0]);
                    let v = (p[1] - a[1]) / (d[1] - a[1]);
                    assert!((0.03..0.87).contains(&u) && (0.05..0.65).contains(&v));
                    assert!(p[2] > screen_at(1, u, v, 0.005)[2]);
                }
            }
        }
    }

    #[test]
    fn desk_tags_follow_the_correct_end_and_light() {
        for look in &VARIANTS {
            check_circuits(look);
        }
    }

    fn check_circuits(look: &Look) {
        for index in [0, 9] {
            let (model, controls) = parts(look, index);
            let rear = index == 9;
            for (_, key, node, home, _) in controls {
                assert_eq!(model.nodes[node].local.elements, home.elements);
                let draw = model.draws.iter().find(|d| d.node == node).unwrap();
                assert!(draw.material == SKIN[rear as usize]);
                let Shape::Coach(g) = &draw.shape else { panic!() };
                // sancheon-body.glsl에서 5와 7은 각각 innerLamps.y와 .z를 받는다.
                let handle = HANDLES.iter().any(|h| h.key == key);
                let tag = if handle { 5 } else { 7 };
                assert!(g.vertices.iter().any(|v| v.finish[3] == tag && v.finish[2] > 0));
                assert!(g.vertices.iter().all(|v| v.finish[3] == tag || v.finish[2] == 0));
                for (cab, desk) in [(false, true), (true, false), (true, true), (false, false)] {
                    let lights = Lights {
                        cab,
                        desk,
                        ..Lights::running(rear)
                    };
                    let params = lights.params();
                    let (_, Param::Numbers(inner)) = params.iter().find(|p| p.0 == "innerLamps").unwrap() else {
                        panic!()
                    };
                    assert_eq!(inner[if tag == 5 { 1 } else { 2 }] > 0., if handle { cab } else { desk });
                }
            }
        }
    }

    #[test]
    fn tray_and_controls_clear_keys_screens_and_shell() {
        for look in &VARIANTS {
            check_view(look);
        }
    }

    fn check_view(look: &Look) {
        let eye = CAB.eyes[0];
        let view = |[x, y, z]: V| [(x - eye[0]) / (eye[2] - z), (y - eye[1]) / (eye[2] - z)];
        let m = moving_mesh();
        instrument_panel(&m, look);
        let panel = m.take().body;
        let mut targets = Vec::new();
        let mut keys = 0;
        for vertex in &panel.vertices {
            let p = vertex.position.map(f64::from);
            assert!(p[0].abs() + 0.016 < width_at(p[2] - TIP, p[1]));
            if p[0].abs() < 0.18 && (2.51..2.55).contains(&p[1]) {
                keys += 1;
                targets.push(view(p));
            }
        }
        assert!(keys >= 24 * 8);
        for i in 0..=64 {
            let t = f64::from(i) / 64.;
            let (s, c) = (t * TAU).sin_cos();
            for screen in SCREENS {
                targets.push(view(along(screen.corners[3], screen.corners[2], t)));
            }
            for dial in dials().into_iter().take(3) {
                targets.push(view(dial.face.point(dial.r * c, dial.r * s, 0.0016)));
            }
        }
        let edge = tray(0., 1., 0.007);
        for &[_, slope] in &targets[..keys] {
            assert!(eye[1] + (eye[2] - edge[2]) * slope > edge[1] + 0.010);
        }
        let (model, controls) = parts(look, 0);
        for (_, key, node, home, motion) in controls {
            if !HANDLES.iter().any(|h| h.key == key) {
                continue;
            }
            let draw = model.draws.iter().find(|d| d.node == node).unwrap();
            let Shape::Coach(g) = &draw.shape else { panic!() };
            for i in 0..=20 {
                let t = f64::from(i) / 20.;
                let pose = motion.at(home, if key == "reverser" { 2. * t - 1. } else { t });
                let (mut l, mut r, mut top) = (f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                for vertex in &g.vertices {
                    let p = point(pose, vertex.position.map(f64::from));
                    let [u, v] = view(p);
                    l = l.min(u);
                    r = r.max(u);
                    top = top.max(v);
                    assert!((p[0] - PAPER_X).abs() > 0.18 && p[0] < 0.41);
                    assert!(p[0].abs() + 0.016 < width_at(p[2] - TIP, p[1]));
                    assert!((2.96..3.26).contains(&(p[2] - TIP)));
                }
                for &[u, v] in &targets {
                    assert!(u < l - 0.006 || u > r + 0.006 || v > top + 0.006, "{key} {i} {u} {v}");
                }
            }
        }

        // 오른쪽 별도 수직봉도 큰 가로 화면의 우하단을 가리지 않아야 한다.
        let m = moving_mesh();
        console(&m, look);
        let mut pole = false;
        for vertex in &m.take().body.vertices {
            let p = vertex.position.map(f64::from);
            if (p[0] - 0.48).abs() < 0.025 && p[1] > 2.60 {
                pole = true;
                let [_, v] = view(p);
                assert!(v + 0.006 < view(SCREENS[3].corners[2])[1]);
            }
        }
        assert!(pole);
    }
}
