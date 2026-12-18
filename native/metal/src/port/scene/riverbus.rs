//! src/scene/riverbus.ts
use crate::js;
use crate::scene::materials::LightMode;
use crate::scene::riverbus_route::{river_sailings, JAMSIL_BUOYS, PIERS};
use crate::three::{color, Context};

type Point = [f64; 3];
const LEVEL: f64 = 5.7;
const HULL: u32 = 0xf0f2f2;
const WHITE: u32 = 0xfafaf8;
const BLUE: u32 = 0x133674;
const SEAL: u32 = 0x18222a;
const GLASS: u32 = 0x172738;
const SILVER: u32 = 0xaebac3;
const METAL: u32 = 0x677682;
const BOARD: u32 = 0x35444d;
const RED: u32 = 0xda3b2b;

// Merge flat panels with shared materials instead of drawing every post,
// window, sill and handrail separately. X is forward, Z is starboard.
#[derive(Clone, Debug, Default)]
pub struct Panels {
    pub position: Vec<[f32; 3]>,
    pub normal: Vec<[f32; 3]>,
    /// Linear.
    pub color: Vec<[f32; 3]>,
    /// Only for the panels of the sign atlas.
    pub uv: Vec<[f32; 2]>,
    pub index: Vec<u32>,
    tint: (u32, [f32; 3]),
}
impl Panels {
    fn quad(&mut self, a: Point, b: Point, c: Point, d: Point, col: u32) {
        if self.tint.0 != col || self.position.is_empty() {
            let c = color(col);
            self.tint = (col, [c.r as f32, c.g as f32, c.b as f32]);
        }
        let n = self.position.len() as u32;
        let corners = [a, b, c, d].map(|p| p.map(|v| v as f32));
        self.position.extend(corners);
        self.normal.extend(quad_normals(corners));
        self.color.extend([self.tint.1; 4]);
        self.index.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    fn quad_strip(&mut self, a: Point, b: Point, c: Point, d: Point, strip: f64) {
        self.quad(a, b, c, d, WHITE);
        let index = strip.floor();
        let unit = if index < 20. || index >= 30. { 1. } else { 1. / 16. };
        let left = (strip - index + 0.004) as f32;
        let right = (strip - index + unit - 0.004) as f32;
        let top = (1. - (index + 0.025) / 32.) as f32;
        let bottom = (1. - (index + 0.975) / 32.) as f32;
        self.uv.extend([[left, bottom], [right, bottom], [right, top], [left, top]]);
    }
    fn box_(&mut self, x: f64, y: f64, z: f64, w: f64, h: f64, l: f64, col: u32) {
        let (a, b) = (x - w / 2., x + w / 2.);
        let (u, v) = (y - h / 2., y + h / 2.);
        let (m, n) = (z - l / 2., z + l / 2.);
        self.quad([a, u, n], [b, u, n], [b, v, n], [a, v, n], col);
        self.quad([b, u, m], [a, u, m], [a, v, m], [b, v, m], col);
        self.quad([a, u, m], [a, u, n], [a, v, n], [a, v, m], col);
        self.quad([b, u, n], [b, u, m], [b, v, m], [b, v, n], col);
        self.quad([a, v, n], [b, v, n], [b, v, m], [a, v, m], col);
        self.quad([a, u, m], [b, u, m], [b, u, n], [a, u, n], col);
    }
    fn side(&mut self, x: f64, y: f64, z: f64, w: f64, h: f64, id: f64) {
        let a = x - z.signum() * w / 2.;
        let b = 2. * x - a;
        let (low, high) = (y - h / 2., y + h / 2.);
        self.quad_strip([a, low, z], [b, low, z], [b, high, z], [a, high, z], id);
    }
    fn end(&mut self, x: f64, y: f64, z: f64, w: f64, h: f64, id: f64) {
        let a = z + x.signum() * w / 2.;
        let b = 2. * z - a;
        let (low, high) = (y - h / 2., y + h / 2.);
        self.quad_strip([x, low, a], [x, low, b], [x, high, b], [x, high, a], id);
    }
}

/// Vertex normals of the triangles abc and acd, summed in single precision
/// and then normalised.
fn quad_normals([a, b, c, d]: [[f32; 3]; 4]) -> [[f32; 3]; 4] {
    let face = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| {
        let [a, b, c] = [a, b, c].map(|p| p.map(f64::from));
        let (u, v) = ([c[0] - b[0], c[1] - b[1], c[2] - b[2]], [a[0] - b[0], a[1] - b[1], a[2] - b[2]]);
        [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    };
    let (first, second) = (face(a, b, c).map(|v| v as f32), face(a, c, d));
    let both = std::array::from_fn(|i| (first[i] as f64 + second[i]) as f32);
    [both, first, both, second.map(|v| v as f32)].map(|n| {
        let [x, y, z] = n.map(f64::from);
        let length = (x * x + y * y + z * z).sqrt();
        let scale = 1. / if length == 0. { 1. } else { length };
        [(x * scale) as f32, (y * scale) as f32, (z * scale) as f32]
    })
}

/// One model, split by material: lit shell, lamps and sign atlas.
#[derive(Clone, Debug, Default)]
pub struct Parts {
    pub shell: Panels,
    pub lights: Panels,
    pub signs: Panels,
}

// Both identification boards and the advertising strips share a single
// atlas. The billboards are original river graphics, not captured ads.
/// The sign atlas, 1024 × 2048 and drawn at half height.
pub fn lettering(p: &Context) {
    p.scale(1., 0.5);
    let row = |i: f64, bg: &str, ink: &str, s: &str, size: f64| {
        p.set_fill_style(bg);
        p.fill_rect(0., i * 128., 1024., 128.);
        p.set_fill_style(ink);
        p.set_font(&format!(r#"bold {}px "Apple SD Gothic Neo",sans-serif"#, js::string(size)));
        p.set_text_align("center");
        p.set_text_baseline("middle");
        p.fill_text(s, 512., i * 128. + 67., 985.);
    };
    for (i, p) in PIERS.iter().enumerate() {
        row(i as f64, "#394550", "#fff", &format!("{}  {}", p.name, p.latin), 82.);
    }
    row(8., "#0000", "#0a367a", "Hangang Bus", 114.);
    row(9., "#16336d", "#ffffff", "Hangang Bus", 82.);
    row(10., "#16336d", "#ffffff", "한강버스     HANGANG BUS", 80.);
    row(11., "#362658", "#d3fe7c", "Nice to   CU", 102.);
    let sky = p.create_linear_gradient(0., 12. * 128., 0., 13. * 128.);
    sky.add_color_stop(0., "#1168aa");
    sky.add_color_stop(0.72, "#efabaa");
    sky.add_color_stop(1., "#4284af");
    p.set_fill_style(&sky);
    p.fill_rect(0., 12. * 128., 1024., 128.);
    for i in (0..40).map(f64::from) {
        let h = 17. + (i * 83.) % 37.;
        p.set_fill_style(if i % 3. != 0. { "#365d82" } else { "#5285a6" });
        p.fill_rect(i * 26., 13. * 128. - h, 25., h);
    }
    p.set_fill_style("#fff");
    p.fill_text("한강에서 만나는 서울", 512., 12. * 128. + 57., 950.);
    row(13., "#283742", "#ffe9c4", "bb.q CHICKEN", 88.);
    row(14., "#234c39", "#fff", "STARBUCKS", 98.);
    row(15., "#342821", "#fff", "TERAROSA", 98.);
    row(16., "#2d3848", "#fff", "Vinyl.", 108.);
    row(17., "#303438", "#fff", "BITE & REST", 94.);
    row(18., "#283242", "#ffdfbe", "Newcase", 95.);
    row(19., "#394550", "#fff", "여객 대기실", 84.);
    // Interior depth behind the dark glass. The 16 neighbouring panes
    // in each strip share a horizon, bright ceiling and reflected sky.
    for i in (20..30).map(f64::from) {
        let y = i * 128.;
        let cabin = i >= 28.;
        let sky = p.create_linear_gradient(0., y, 0., y + 128.);
        sky.add_color_stop(0., if cabin { "#182730" } else { "#1c222a" });
        sky.add_color_stop(
            0.28,
            if cabin {
                "#304454"
            } else if i % 2. != 0. {
                "#998d7e"
            } else {
                "#788085"
            },
        );
        sky.add_color_stop(0.72, if cabin { "#213748" } else { "#444e50" });
        sky.add_color_stop(1., if cabin { "#172c3b" } else { "#6d7171" });
        p.set_fill_style(&sky);
        p.fill_rect(0., y, 1024., 128.);
        let mut x = 0.;
        while x < 1024. {
            let k = x / 64. + i;
            if !cabin {
                p.set_fill_style("#fff3d4");
                p.fill_rect(x + 6., y + 21. + k % 3. * 4., 44., 5.);
                p.set_fill_style("#102332");
                p.fill_rect(x + 15., y + 27., 4., 76.);
                if k % 5. == 1. || k % 7. == 3. {
                    p.set_fill_style(["#edb386", "#ffe2d2", "#a8ddff"][(k % 3.) as usize]);
                    p.fill_rect(x + 20., y + 34., 34., 41.);
                    p.set_fill_style("#fff8e8");
                    p.fill_rect(x + 24., y + 39., 25., 5.);
                } else if k % 3. != 0. {
                    let lit = p.create_linear_gradient(x, y + 17., x, y + 107.);
                    lit.add_color_stop(0., "#fff1cdcf");
                    lit.add_color_stop(0.55, "#ffce847a");
                    lit.add_color_stop(1., "#4e464291");
                    p.set_fill_style(&lit);
                    p.fill_rect(x + 21., y + 16., 40., 85.);
                }
                p.set_fill_style("#282d30");
                p.fill_rect(x + 2., y + 82., 60., 7.);
                p.fill_rect(x + 16., y + 85., 6., 31.);
                p.fill_rect(x + 50., y + 85., 4., 31.);
            }
            p.set_fill_style(if k % 4. != 0. { (if cabin { "#10243188" } else { "#10243155" }) } else { "#0b1a27bc" });
            p.fill_rect(x, y, 64., 128.);
            if k % 3. == 2. {
                p.set_fill_style("#151e2abb");
                p.fill_rect(x + 26., y + 57., 16., 40.);
                p.begin_path();
                p.arc(x + 34., y + 50., 8., 0., 2. * js::PI);
                p.fill();
            }
            p.set_fill_style("#c3d9e02c");
            p.fill_rect(x + 4., y + 4., k % 3. + 1., 118.);
            p.set_fill_style("#c7dde62e");
            p.fill_rect(x, y + 103., 64., 3.);
            x += 64.;
        }
    }
    for id in [30., 31.] {
        p.save();
        p.translate(if id == 30. { 0. } else { 1024. }, id * 128.);
        p.scale(if id == 30. { 1. } else { -1. }, 1.);
        p.set_fill_style("#edf1f4");
        p.fill_rect(0., 0., 1024., 128.);
        let mut x = -240.;
        while x <= 1024. {
            p.set_stroke_style("#144586");
            p.set_line_width(21. - 17. * x / 1024.);
            p.begin_path();
            p.move_to(x, 128.);
            p.line_to(x + 240., 0.);
            p.stroke();
            x += 29.;
        }
        p.restore();
    }
}

// Hull, foredeck and cycle racks: https://mediahub.seoul.go.kr/archives/2013587
// Boarding rail and pier photographs: https://mediahub.seoul.go.kr/archives/2017458
const GATE_X: f64 = -12.58;
pub fn ship() -> Parts {
    let mut out = Parts::default();
    let Parts { shell: b, lights, signs } = &mut out;
    let navy: u32 = 0x102f61;
    // Twin narrow hulls, a broad flat bridge deck and a swept passenger roof.
    for s in [-1., 1.] {
        let skin = [
            (-17.5, 4.72, 1.78),
            (-11.3, 4.72, 1.78),
            (-7.8, 4.72, 1.78),
            (10., 4.72, 1.78),
            (14., 4.57, 1.92),
            (17.5, 4.1, 2.22),
        ];
        for i in 1..skin.len() {
            let (u, w, inside) = skin[i - 1];
            let (v, r, next) = skin[i];
            let col = if i == 1 {
                BLUE
            } else if i == 2 {
                0x5374ae
            } else {
                HULL
            };
            b.quad([u, -0.54, s * w], [v, -0.54, s * r], [v, 1.72, s * r], [u, 1.72, s * w], col);
            b.quad([v, -0.54, s * next], [u, -0.54, s * inside], [u, 1.72, s * inside], [v, 1.72, s * next], navy);
            b.quad([u, 1.72, 0.], [v, 1.72, 0.], [v, 1.72, s * r], [u, 1.72, s * w], BLUE);
            b.quad(
                [u, 1.51, s * (w + 0.022)],
                [v, 1.51, s * (r + 0.022)],
                [v, 1.69, s * (r + 0.022)],
                [u, 1.69, s * (w + 0.022)],
                SEAL,
            );
            b.quad(
                [u, 0.01, s * (w + 0.01)],
                [v, 0.01, s * (r + 0.01)],
                [v, 0.19, s * (r + 0.01)],
                [u, 0.19, s * (w + 0.01)],
                navy,
            );
            // Sweep the waterline stripe up the two tapered bows.
            if u >= 10. {
                let a = 0.19 + (u - 10.) * 0.12;
                let d = 0.19 + (v - 10.) * 0.12;
                b.quad(
                    [u, a, s * (w + 0.025)],
                    [v, d, s * (r + 0.025)],
                    [v, d + 0.26, s * (r + 0.025)],
                    [u, a + 0.26, s * (w + 0.025)],
                    BLUE,
                );
            }
        }
        for (x, w, inner) in [skin[0], skin[5]] {
            b.quad(
                [x, -0.54, s * inner],
                [x, -0.54, s * w],
                [x, 1.72, s * w],
                [x, 1.72, s * inner],
                if x < 0. { BLUE } else { HULL },
            );
        }
        b.box_(-2.2, 2.82, s * 4.45, 19.6, 1.66, 0.09, GLASS);
        b.quad([7.6, 1.99, s * 4.5], [10.1, 1.99, s * 4.5], [7.5, 3.65, s * 4.5], [6.8, 3.65, s * 4.5], GLASS);
        b.quad([-13.5, 1.73, s * 4.51], [-11.8, 1.73, s * 4.51], [-11.1, 3.72, s * 4.51], [-13.5, 3.72, s * 4.51], BLUE);
        for i in (0..12).map(f64::from) {
            let x = -10.94 + i * 1.56;
            signs.side(x, 2.82, s * 4.515, 1.47, 1.42, 28. + i / 16.);
            b.box_(x + 0.765, 2.78, s * 4.54, 0.05, 1.57, 0.045, SEAL);
        }
        signs.side(-9.55, 0.86, s * 4.744, 3.52, 1.3, if s > 0. { 30. } else { 31. });
        signs.side(1., 0.86, s * 4.743, 8.7, 1.15, 8.);
        signs.side(-14.52, 1.01, s * 4.745, 5.24, 0.65, 9.);
        signs.end(-17.516, 1.46, s * 3.11, 2.73, 0.48, if s > 0. { 9. } else { 10. });
        signs.side(10.61, 3.27, s * 4.46, 2.14, 0.44, 10.);
        b.box_(GATE_X, 2.69, 4.535 * s, 1.62, 1.92, 0.075, SEAL);
        for q in [-1., 1.] {
            signs.side(GATE_X + 0.39 * q, 2.93, s * 4.59, 0.69, 1.16, 29. + (q + 1.) / 16.);
            b.box_(GATE_X + 0.86 * q, 2.69, 4.57 * s, 0.086, 1.94, 0.095, SILVER);
            b.box_(GATE_X + 0.86 * q, 2.18, 4.71 * s, 0.067, 0.91, 0.07, WHITE);
        }
        b.box_(GATE_X, 3.68, 4.57 * s, 1.82, 0.12, 0.095, HULL);
        // Fore and aft safety rails and mooring points.
        for (x, l, z) in [(-15.45, 3.87, 4.53), (14.71, 5.21, 4.05)] {
            let trim = if x < 0. { BLUE } else { HULL };
            for i in (0..=4).map(f64::from) {
                b.box_(x + l * (i / 4. - 0.5), 2.19, s * z, 0.06, 0.94, 0.06, trim);
            }
            for y in [2.08, 2.62] {
                b.box_(x, y, s * z, l, 0.065, 0.065, trim);
            }
            b.box_(x, 1.92, s * (z - 0.28), 0.32, 0.42, 0.32, SEAL);
        }
        for x in [-17.38, 17.36] {
            b.box_(x, 2.24, 2. * s, 0.07, 1.04, 0.07, if x < 0. { BLUE } else { HULL });
            for y in [2.12, 2.72] {
                b.box_(x, y, 2. * s, 0.07, 0.064, 4., if x < 0. { BLUE } else { HULL });
            }
        }
        // The open stern has blue coamings, orange rings and cycle stands.
        b.box_(-17.41, 1.94, 2.19 * s, 0.16, 0.47, 4.36, BLUE);
        b.box_(-15.86, 1.94, s * 4.62, 3.12, 0.47, 0.14, BLUE);
        for i in (0..4).map(f64::from) {
            let z = (0.5 + i * 0.88) * s;
            for q in [-0.11, 0.11] {
                b.box_(-16.51, 1.93, z + q, 0.05, 0.39, 0.05, SILVER);
                b.box_(-17.11, 1.96, z + q, 0.05, 0.48, 0.05, SILVER);
                b.box_(-16.81, 2.15, z + q, 0.65, 0.046, 0.047, SILVER);
            }
        }
        b.box_(15.9, 1.91, s * 4.04, 2.99, 0.39, 0.19, HULL);
        b.box_(17.39, 1.9, s * 2.47, 0.15, 0.44, 3.26, HULL);
        lights.box_(12.15, 4.03, 3.83 * s, 0.23, 0.135, 0.17, if s < 0. { 0xff3425 } else { 0x56ff9f });
        for i in (0..18).map(f64::from) {
            let a = i * js::PI / 9.;
            b.box_(
                -14.04 + 0.36 * js::cos(a),
                2.48 + 0.36 * js::sin(a),
                s * 4.58,
                0.14,
                0.14,
                0.095,
                if i % 5. != 0. { 0xeb5c2b } else { WHITE },
            );
        }
    }
    for x in [-17.18, 17.46] {
        for i in (0..16).map(f64::from) {
            let a = i * js::PI / 8.;
            b.box_(
                x,
                2.18 + 0.34 * js::cos(a),
                0.34 * js::sin(a),
                0.08,
                0.14,
                0.14,
                if i % 4. != 0. { 0xf05f25 } else { HULL },
            );
        }
    }
    b.box_(17.41, 1.37, 0., 0.15, 0.6, 4.43, HULL);
    b.box_(-0.08, 1.45, 0., 34.84, 0.45, 4.48, navy);
    b.box_(-0.8, 2.76, 0., 25.3, 2.08, 8.86, HULL);
    b.box_(-0.28, 3.82, 0., 28.58, 0.26, 8.96, HULL);
    b.box_(-9.46, 3.85, 0., 12.06, 0.25, 8.63, 0x3c68ad);
    for j in (0..9).map(f64::from) {
        let x = -6.6 + j * 0.92;
        b.box_(
            x,
            3.954,
            0.,
            0.92,
            0.052,
            8.61,
            [0x4773b3, 0x5981b9, 0x698fbf, 0x7c9dc6, 0x8eaccf, 0xa5bad9, 0xbacbe2, 0xcbd8e9, 0xe3e9f1][j as usize],
        );
    }
    b.box_(11.89, 2.65, 0., 0.12, 1.47, 7.56, GLASS);
    // Reuse the cabin atlas for the forward windows, leaving dark mullions.
    for i in (-3..=3).map(f64::from) {
        signs.end(11.98, 2.65, i * 1.06, 0.98, 1.3, 29. + (i + 8.) / 16.);
    }
    b.box_(-13.5, 2.71, 0., 0.17, 1.66, 6.9, navy);
    for s in [-1., 1.] {
        b.quad([14., 3.96, s * 4.48], [15.37, 3.96, s * 2.62], [15.37, 3.96, 0.], [14., 3.96, 0.], HULL);
        b.quad([14., 3.96, s * 4.48], [15.37, 3.96, s * 2.62], [15.37, 3.69, s * 2.62], [14., 3.69, s * 4.48], HULL);
        for j in (0..18).map(f64::from) {
            b.box_(-13.1 + j * 1.05, 3.98, s * 2.96, 0.043, 0.048, 2.39, 0x8392a3);
        }
        b.box_(-7.55, 4.06, s * 1.76, 10.4, 0.15, 0.12, 0xb9c6d1);
        for x in [-10.66, -7.51, -4.85] {
            b.box_(x, 4.01, s * 1.03, 1.73, 0.12, 1.36, 0x273f6d);
            b.box_(x, 4.09, s * 1.03, 1.53, 0.061, 1.18, 0x264c80);
            // Flush cell seams on the roof panels, visible from the bridges.
            let z = s * 1.03;
            for dx in [-0.38, 0., 0.38] {
                b.quad(
                    [x + dx - 0.015, 4.13, z - 0.59],
                    [x + dx + 0.015, 4.13, z - 0.59],
                    [x + dx + 0.015, 4.13, z + 0.59],
                    [x + dx - 0.015, 4.13, z + 0.59],
                    SILVER,
                );
            }
            b.quad(
                [x - 0.765, 4.13, z - 0.015],
                [x + 0.765, 4.13, z - 0.015],
                [x + 0.765, 4.13, z + 0.015],
                [x - 0.765, 4.13, z + 0.015],
                SILVER,
            );
        }
        b.box_(10.48, 4.02, s * 1.63, 0.58, 0.14, 0.49, METAL);
        b.box_(10.48, 4.17, s * 1.63, 0.66, 0.16, 0.51, HULL);
        b.box_(4., 4.65, s * 2.39, 2.52, 1.05, 0.053, GLASS);
        b.quad([-4.51, 4., s * 2.42], [-3.06, 4., s * 2.42], [0.33, 5.32, s * 2.42], [-1.81, 5.32, s * 2.42], RED);
        for x in [2., 3.45] {
            b.box_(x, 4.79, s * 2.455, 0.94, 0.79, 0.069, SILVER);
        }
        b.quad([5.16, 4., s * 2.39], [7.56, 4., s * 1.63], [8.14, 5.29, s * 1.76], [5.16, 5.29, s * 2.39], GLASS);
    }
    b.box_(15.37, 3.825, 0., 0.05, 0.27, 5.23, HULL);
    b.box_(1.55, 4.65, 0., 7.11, 1.37, 4.72, HULL);
    b.quad([-4.5, 4., -2.42], [-4.5, 4., 2.42], [-1.81, 5.32, 2.42], [-1.81, 5.32, -2.42], HULL);
    for z in [-0.64, 0.64] {
        b.box_(-4.86, 4.54, z, 1.21, 0.95, 1.22, 0xe55d24);
        b.box_(-4.86, 5.03, z, 1.25, 0.08, 1.25, 0xff8b44);
        for x in [-5.25, -4.44] {
            b.box_(x, 4.54, z, 0.053, 1.09, 1.26, SILVER);
        }
    }
    b.box_(-1.77, 5.35, 0., 1.05, 0.18, 4.9, HULL);
    b.box_(3.04, 5.36, 0., 10.38, 0.19, 4.99, WHITE);
    b.quad([7.56, 4., -1.63], [7.56, 4., 1.63], [8.14, 5.29, 1.76], [8.14, 5.29, -1.76], GLASS);
    for z in [-0.65, 0.65] {
        b.quad([7.55, 4., z - 0.05], [7.55, 4., z + 0.05], [8.14, 5.29, z + 0.05], [8.14, 5.29, z - 0.05], SILVER);
    }
    b.box_(5.09, 5.65, 0., 0.44, 0.51, 0.36, METAL);
    for i in (0..3).map(f64::from) {
        b.box_(0.31 + i * 1.3, 5.52, 0.075, 0.46, 0.115, 0.74, 0xa3adb3);
    }
    b.box_(2.86, 5.64, 1.62, 0.27, 0.37, 0.26, METAL);
    b.box_(2.86, 5.86, 1.62, 0.34, 0.19, 0.36, WHITE);
    b.box_(5.09, 5.98, 0., 0.29, 0.15, 1.69, HULL);
    b.box_(1.93, 5.86, 0., 0.086, 0.94, 0.086, SILVER);
    lights.box_(1.93, 6.37, 0., 0.17, 0.11, 0.17, 0xffede7);
    out
}

// The level difference between the catamaran's aft gate and the
// floating platform is constant. Mirror this short bridge at the berth.
pub fn boarding_bridge() -> Panels {
    let mut b = Panels::default();
    b.box_(GATE_X, 1.41, 6.75, 1.64, 0.09, 0.43, SILVER);
    for (y, surface) in [(1.78, SILVER), (1.68, BOARD)] {
        b.quad(
            [GATE_X - 0.81, y, 4.53],
            [GATE_X - 0.81, y - 0.29, 6.86],
            [GATE_X + 0.81, y - 0.29, 6.86],
            [GATE_X + 0.81, y, 4.53],
            surface,
        );
    }
    for s in [-1., 1.] {
        let x = GATE_X + s * 0.79;
        for y in [1.75, 2.21, 2.68] {
            b.quad([x, y, 4.56], [x, y - 0.29, 6.86], [x, y - 0.22, 6.86], [x, y + 0.07, 4.56], SILVER);
        }
        for i in (0..3).map(f64::from) {
            b.box_(x, 2.23 - 0.145 * i, 4.58 + 1.13 * i, 0.07, 1., 0.07, WHITE);
        }
    }
    b
}

// Replace exactly the eight generic map footprints. Two come from
// seoul-streets.bin's horizon, the others from seoul-buildings.bin.
pub fn river_bus_footprint(x: f64, z: f64) -> bool {
    const SPOTS: [(f64, f64); 8] = [
        (-11850., -1002.),
        (-7366., 1268.),
        (-3846., 4116.),
        (3400., 4364.),
        (3533., 3019.),
        (5563., 3123.),
        (7821., 4126.),
        (9439., 5242.),
    ];
    SPOTS.contains(&(x, z))
}

// Trussed shore gangways follow the operator's pontoons and OSM path
// endpoints. Work in the pontoon frame to keep both landings connected.
fn gangway(b: &mut Panels, id: usize, landing: (f64, f64, f64)) {
    let p = &PIERS[id];
    let c = js::cos(p.angle);
    let s = js::sin(p.angle);
    let (x, h, z) = landing;
    let dx = x - p.x;
    let dz = z - p.z;
    let end = dx * c + dz * s;
    let back = -dx * s + dz * c;
    let start = js::min(p.width / 2. - 4., js::max(4. - p.width / 2., end));
    let span = back + p.depth / 2.;
    let length = js::hypot(&[end - start, span]);
    // At Oksu the cycle path continues under the expressway. Only
    // the riverside 24 m of the ramp descends towards the pontoon.
    let break_at = if id == 4 { 24. / length } else { 1. };
    let point = |t: f64, y: f64, r: f64| -> Point {
        [
            start + t * (end - start) - r * span / length,
            1.44 + js::min(1., t / break_at) * (h - LEVEL - 1.44) + y,
            -p.depth / 2. + t * span + r * (end - start) / length,
        ]
    };
    let panel = |b: &mut Panels, a: f64, d: f64, r: f64, from: f64, to: f64, size: f64| {
        b.quad(point(a, from, r), point(d, to, r), point(d, to + size, r), point(a, from + size, r), SILVER);
    };
    let spans: &[(f64, f64)] = if break_at < 1. { &[(0., break_at), (break_at, 1.)] } else { &[(0., 1.)] };
    for &(a, d) in spans {
        b.quad(point(a, 0., -1.47), point(a, 0., 1.47), point(d, 0., 1.47), point(d, 0., -1.47), 0x9aa3a8);
        b.quad(point(a, -0.32, -1.47), point(a, -0.32, 1.47), point(d, -0.32, 1.47), point(d, -0.32, -1.47), BOARD);
    }
    // Galvanised tread plates with a transverse seam at each joint.
    for i in (0..js::ceil(length) as i32).map(f64::from) {
        let t = i / length;
        let d = (i + 0.036) / length;
        b.quad(point(t, 0.014, -1.43), point(t, 0.014, 1.43), point(d, 0.014, 1.43), point(d, 0.014, -1.43), 0x4d5b68);
    }
    let n = js::max(6., js::round(length / 2.));
    for side in [-1., 1.] {
        let q = side * 1.46;
        for &(a, d) in spans {
            panel(b, a, d, q, -0.37, -0.37, 0.48);
            panel(b, a, d, q, 1.18, 1.18, 0.15);
            for y in [0.3, 0.58, 0.86] {
                panel(b, a, d, q, y, y, 0.028);
            }
            for v in [0.84, 1.33] {
                let r = side * v;
                let k = side * (v + 0.039);
                b.quad(point(a, 0.009, r), point(a, 0.009, k), point(d, 0.009, k), point(d, 0.009, r), 0x64757e);
            }
        }
        for i in (0..n as i32).map(f64::from) {
            let a = i / n;
            let d = (i + 1.) / n;
            panel(b, a, d, q, if i % 2. != 0. { 1.21 } else { 0. }, if i % 2. != 0. { 0. } else { 1.21 }, 0.16);
            if i % 3. == 0. {
                let [x, y, z] = point(a, 0., q);
                b.box_(x, y + 0.65, z, 0.12, 1.36, 0.12, SILVER);
            }
        }
        for i in (1..js::ceil(length / 19.) as i32).map(f64::from) {
            let [x, y, z] = point(i * 19. / length, 0., q * 0.76);
            b.box_(x, y / 2. - 0.3, z, 0.46, y + 0.6, 0.46, BOARD);
        }
        let [x, y, z] = point(1., 0., q * 0.8);
        b.box_(x, y - 1.5, z, 0.5, 3., 0.5, 0x9d9c96);
    }
}

// Operator photos show two low, illuminated pavilions, the smaller
// Seoul Forest float and five glazed three-tier terminals with roof LEDs.
// https://hgbus.co.kr/itc/information/wharf?menuId=24
pub fn terminal(id: usize) -> Parts {
    let mut out = Parts::default();
    let Parts { shell: b, lights, signs } = &mut out;
    let p = &PIERS[id];
    let low = p.levels == 1.;
    let forest = id == 5;
    let number = id as f64;
    let w = p.width;
    let l = p.depth;
    let h = p.levels * 3.72 + 1.46;
    b.box_(
        0.,
        0.4,
        0.,
        w,
        2.,
        l,
        if forest {
            0x1972b7
        } else if low {
            0xc9cdd0
        } else {
            METAL
        },
    );
    b.box_(0., 1.36, 0., w + 0.12, 0.19, l + 0.06, BOARD);
    b.box_(0., 0.04, 0., w + 0.08, 0.38, l + 0.08, if low { 0x435052 } else { 0x9b4232 });
    b.box_(0., 1.26, 0., w + 0.23, 0.097, l + 0.18, SILVER);
    for side in [-1., 1.] {
        let mut i = 0.;
        let mut n = js::ceil(w / 3.8);
        while i <= n {
            let x = (i / n - 0.5) * (w - 0.92);
            b.box_(x, 0.67, side * l / 2., 0.48, 1.61, 0.29, SEAL);
            b.box_(x, 0.91, side * (l / 2. + 0.15), 0.24, 0.095, 0.01, 0x90928b);
            b.box_(x + 0.55, 0.74, side * (l / 2. + 0.045), 0.045, 1.03, 0.025, 0x5c6465);
            if i % 3. == 0. && (side < 0. || js::abs(js::abs(x) + GATE_X) > 1.8) {
                b.box_(x, 1.67, side * (l / 2. - 0.49), 0.42, 0.46, 0.49, METAL);
            }
            i += 1.;
        }
        for i in (0..=6).map(f64::from) {
            b.box_(side * (w / 2. - 0.26), 2.03, (i / 6. - 0.5) * l, 0.09, 1.12, 0.09, SILVER);
        }
        for y in [1.84, 2.44] {
            b.box_(side * (w / 2. - 0.26), y, 0., 0.075, 0.073, l, SILVER);
        }
    }
    let body = w - (if low { 7. } else { 4. });
    let depth = l - 3.6;
    let accents: [&[u32]; 8] = [
        &[0xffdaa7],
        &[0x8eb4ff, 0xffdfa0, 0xd9aeff],
        &[0xffbf93, 0xbdc5ff, 0xfff3ab],
        &[0x80e3aa, 0x86e3a8, 0x87ffd3],
        &[0xffdfae],
        &[0xffdfa4],
        &[0xffbd8e, 0xffc79c, 0xffc89a],
        &[0x9baaff, 0x95e59c, 0xffae9f],
    ];
    for j in (0..js::ceil(p.levels) as i32).map(f64::from) {
        let y = 1.46 + j * 3.72;
        let col = accents[id][j as usize];
        b.box_(0., y + 1.69, 0., body, 3.46, depth, if forest { HULL } else { BOARD });
        b.box_(0., y + 3.54, 0., body + 1.84, 0.39, depth + 1.77, HULL);
        lights.box_(0., y + 3.48, 0., body + 1.91, 0.185, depth + 1.81, col);
        b.box_(0., y + 3.29, 0., body + 1.91, 0.097, depth + 1.85, SILVER);
        for s in [-1., 1.] {
            let count = js::floor(body / 1.97);
            for u in (0..5).map(f64::from) {
                b.box_(s * (body / 2. + 0.023), y + 0.35 + 0.67 * u, 0., 0.067, 0.032, depth, SEAL);
            }
            for k in (0..3).map(f64::from) {
                signs.end(s * (body / 2. + 0.08), y + 1.68, (k - 1.) * 1.23, 1.13, 2.8, 22. + (k + number) % 16. / 16.);
            }
            if j == 0. {
                for k in (0..5).map(f64::from) {
                    lights.box_(body * (k - 2.) * 0.18, y + 3.23, s * (depth / 2. + 0.5), 1.9, 0.14, 0.12, 0xffd4a1);
                }
            }
            for k in (0..count as i32).map(f64::from) {
                let x = ((k + 0.5) / count - 0.5) * body;
                if forest && js::abs(x) > 2. && k % 3. != 0. {
                    continue;
                }
                let z = s * (depth * 0.5 + 0.05);
                let shade = (k + j * 3. + number) % 7.;
                signs.side(x, y + 1.67, z, body / count - 0.13, 2.88, 20. + (j * 2. + number) % 8. + (k % 16.) / 16.);
                if shade % 3. == 0. {
                    b.box_(x, y + 0.6, z + s * 0.079, body / count - 0.12, 0.48, 0.07, BOARD);
                }
                if j == 0. && k % 9. == 3. {
                    lights.box_(x, y + 1.7, z + s * 0.09, 1.13, 2.07, 0.05, if k % 2. != 0. { 0xe4968b } else { 0x65abcc });
                }
            }
            b.box_(0., y + 2.55, s * (depth / 2. + 0.125), body, 0.103, 0.116, BOARD);
            // Separate arrival and departure gates face the water. Either
            // can receive the aft boarding bridge depending on vessel heading.
            if j == 0. && s > 0. {
                for gate in [GATE_X, -GATE_X] {
                    let edge = depth / 2. + 0.31;
                    b.box_(gate, y + 1.39, edge, 2.12, 2.77, 0.094, SEAL);
                    for m in (0..9).map(f64::from) {
                        b.box_(
                            gate + (m - 4.) * 0.23,
                            y + 2.77,
                            edge + 0.08,
                            0.23,
                            0.18,
                            0.068,
                            if m % 2. != 0. { SEAL } else { 0xeab937 },
                        );
                    }
                    for q in [-1., 1.] {
                        b.box_(gate + q * 1.08, y + 1.44, edge + 0.11, 0.12, 2.91, 0.13, SILVER);
                        b.box_(gate + q * 0.99, y + 0.61, l / 2. - 0.78, 0.08, 1.18, 0.08, SILVER);
                        for h in [y + 0.63, y + 1.18] {
                            b.box_(gate + q * 0.99, h, l / 2. - 0.84, 0.07, 0.07, 1.36, SILVER);
                        }
                    }
                }
            }
            if forest {
                signs.side(0., 3.8, s * (depth / 2. + 0.18), 6.46, 0.68, 19.);
            } else if j != 0. || s < 0. {
                b.box_((body * 0.5 - 3.) * s, y + 1.7, s * (depth / 2. + 0.14), 5.83, 3.27, 0.14, BOARD);
                signs.side(
                    (body * 0.5 - 3.) * s,
                    y + 1.92,
                    s * (depth / 2. + 0.228),
                    4.61,
                    0.74,
                    if j == 0. {
                        11.
                    } else if j == 1. {
                        13.
                    } else {
                        [0., 18., 14., 17., 0., 0., 16., 15.][id]
                    },
                );
            }
        }
    }
    for s in [-1., 1.] {
        let mut i = 0.;
        let mut n = js::ceil(body / 2.5);
        while i <= n {
            b.box_(body * (i / n - 0.5), h + 0.54, s * depth / 2., 0.075, 1.12, 0.075, SILVER);
            i += 1.;
        }
        lights.box_(0., h + 1.09, s * depth / 2., body, 0.069, 0.085, 0xffe1b5);
        b.box_(0., h + 0.53, s * depth / 2., body, 0.06, 0.055, SILVER);
        if low {
            b.box_(0., h + 1.81, s * depth * 0.3, body * 0.49, 0.12, 0.14, WHITE);
            for i in (-2..=2).map(f64::from) {
                b.box_(body * i * 0.12, h + 0.9, s * depth * 0.3, 0.13, 1.84, 0.13, WHITE);
            }
        }
        let x = if low { s * (body * 0.5 - 6.4) } else { 6.4 - body * 0.5 };
        b.box_(x, h + 0.56, s * (depth / 2. + 0.86), 11.41, 1.37, 0.18, BOARD);
        signs.side(x, h + 0.56, s * (depth / 2. + 0.96), 11.3, 1.31, number);
        if low && !forest {
            b.box_(-x, h + 0.56, s * (depth / 2. + 0.86), 5.16, 1.17, 0.18, BOARD);
            signs.side(-x, h + 0.56, s * (depth / 2. + 0.96), 5.08, 1.12, 11.);
        }
    }
    if !low {
        let x = 7.05 - body / 2.;
        // Roof deck, stair core and screened mechanical plant.
        b.box_(body * 0.24, h + 1.11, 0., 5.56, 2.28, depth * 0.35, BOARD);
        for side in [-1., 1.] {
            let left = body * 0.24 - 3.;
            let right = left + 6.;
            let edge = side * depth * 0.195;
            b.quad([left, h + 2.27, edge], [right, h + 2.27, edge], [right, h + 3.18, 0.], [left, h + 3.18, 0.], HULL);
            for x in [left + 0.22, right - 0.22] {
                b.quad([x, h + 2.25, edge], [x, h + 2.25, 0.], [x, h + 3.18, 0.], [x, h + 2.27, edge], GLASS);
            }
            for i in (0..4).map(f64::from) {
                b.box_(body * 0.24, h + 0.63 + i * 0.36, side * (depth * 0.175 + 0.06), 4.94, 0.12, 0.12, METAL);
            }
            b.box_(body * 0.07, h + 0.43, side * depth * 0.34, 3.8, 0.76, 0.74, 0xa79b88);
            b.box_(body * 0.07, h + 0.86, side * depth * 0.34, 3.6, 0.35, 0.66, 0x576648);
        }
        b.box_(x, h + 0.82, 0., 9.76, 1.61, depth * 0.66, SEAL);
        b.box_(x, h + 4.12, 0., 13.63, 5.13, depth * 0.91, SEAL);
        for s in [-1., 1.] {
            let z = s * (depth * 0.455 + 0.031);
            signs.side(x, h + 4.73, z, 13.42, 2.74, 12.);
            let end = x + s * 6.855;
            let mut far = |y: f64, w: f64, id: f64| {
                let half = s * depth * 0.449;
                signs.quad_strip(
                    [end, y - w / 2., half],
                    [end, y - w / 2., -half],
                    [end, y + w / 2., -half],
                    [end, y + w / 2., half],
                    id,
                );
            };
            far(h + 4.73, 2.74, 12.);
            far(h + 2.51, 1.52, 10.);
            signs.side(x, h + 2.51, z, 13.42, 1.52, 10.);
            for k in (0..8).map(f64::from) {
                lights.box_(x - 6.72 + 1.91 * k, h + 3.43, z + s * 0.022, 0.05, 3.28, 0.031, 0x8fcbe5);
            }
        }
    }
    for landing in p.lands {
        gangway(b, id, *landing);
    }
    out
}

/// The foam texture behind a moving boat, 256 pixels square.
pub fn wake(p: &Context) {
    let mut seed = 905.;
    let mut random = || {
        seed = seed * 16807. % 2147483647.;
        seed / 2147483647.
    };
    for _ in 0..5000 {
        let t = random();
        let s = if random() < 0.5 { -1. } else { 1. };
        let centre = 128. + s * (35. + t * 62.);
        let x = centre + (random() - 0.5) * (32. + 67. * t);
        p.set_fill_style(&format!("rgba(232,248,251,{})", js::string(0.31 * (1. - t))));
        p.fill_rect(x, t * 256., 1. + random() * 6., 1. + random() * 4.);
    }
}

/// The soft point of a channel lamp, 64 pixels square.
pub fn lamp(p: &Context) {
    let glow = p.create_radial_gradient(32., 32., 0., 32., 32., 32.);
    glow.add_color_stop(0., "#fff");
    glow.add_color_stop(0.25, "#ffffff9a");
    glow.add_color_stop(1., "#ffffff00");
    p.set_fill_style(&glow);
    p.fill_rect(0., 0., 64., 64.);
}

// Static floats share a mesh. One soft point per lamp keeps them
// legible in the distant night view without lighting the entire river.
/// The floats in world space, and where their lamps are.
pub fn channel_lights() -> (Panels, [[f32; 3]; 8]) {
    let mut b = Panels::default();
    let mut lamps = [[0.; 3]; 8];
    for (lamp, (x, z, col)) in lamps.iter_mut().zip(JAMSIL_BUOYS) {
        let point = |i: f64, y: f64, r: f64| [x + r * js::cos(i * js::PI / 5.), LEVEL + y, z + r * js::sin(i * js::PI / 5.)];
        for (a, d, r, u) in
            [(-0.38, 0.64, 1.02, 1.02), (0.64, 0.79, 1.02, 0.46), (0.79, 1.51, 0.46, 0.29), (2.46, 2.65, 0.36, 0.36)]
        {
            for i in (0..10).map(f64::from) {
                b.quad(point(i, a, r), point(i, d, u), point(i + 1., d, u), point(i + 1., a, r), col);
            }
        }
        for i in [0., 3., 5., 8.] {
            let [x, y, z] = point(i, 2., 0.234);
            b.box_(x, y, z, 0.082, 1.16, 0.082, col);
        }
        b.box_(x, LEVEL + 2.76, z, 0.24, 0.23, 0.24, WHITE);
        *lamp = [x as f32, (LEVEL + 2.85) as f32, z as f32];
    }
    (b, lamps)
}

/// A boat for this frame. The hull stands at (x, LEVEL, z), turned by `yaw`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boat {
    /// Number in the timetable, from 1.
    pub number: usize,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    /// Scale along X of the foam plane, which starts 17.45 m aft.
    pub foam: Option<f64>,
    /// Z offset and Z scale of the boarding bridge.
    pub bridge: Option<(f64, f64)>,
}

/// What to draw of the river bus in one frame. The models are constant:
/// `terminal(id)`, `ship()`, `boarding_bridge()` and `channel_lights()`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    /// Brightness of the lamps, the signs and the foam.
    pub lights: f64,
    pub signs: f64,
    pub foam: f64,
    /// Terminals in range, at (x, LEVEL, z) and turned by -angle of `PIERS`.
    pub terminals: [bool; 8],
    /// The floats are drawn, and the linear colours of their lamps when lit.
    pub channel: bool,
    pub lamps: Option<[[f32; 3]; 8]>,
    pub boats: Vec<Boat>,
}
impl Frame {
    /// Refills the frame. False when the river is out of sight.
    pub fn update(&mut self, [x, y, z]: Point, clock: f64, mode: LightMode, low: bool) -> bool {
        if !(y > 2. && x > -14800. && x < 12600. && z > -4100. && z < 9880.) {
            return false;
        }
        (self.lights, self.signs, self.foam) = match mode {
            LightMode::Night => (1.45, 1.42, 0.135),
            LightMode::Dusk => (1.2, 1., 0.64),
            LightMode::Day => (0.86, 1., 1.),
        };
        let squared = |u: f64, v: f64| (x - u) * (x - u) + (z - v) * (z - v);
        let range: f64 = if low { 2100. } else { 3200. };
        self.terminals = std::array::from_fn(|id| squared(PIERS[id].x, PIERS[id].z) < range * range);
        self.channel = self.terminals[7];
        let lit = self.channel && mode != LightMode::Day && squared(9330., 5120.) < 1750. * 1750.;
        self.lamps = lit.then(|| {
            std::array::from_fn(|i| {
                let n = i as f64;
                let pulse = js::pow(js::sin(clock * (1.9 + n * 0.09) + n), 4.);
                let c = color(JAMSIL_BUOYS[i].2);
                let k = 0.57 + 3. * pulse;
                [(c.r * k) as f32, (c.g * k) as f32, (c.b * k) as f32]
            })
        });
        self.boats.clear();
        for run in river_sailings(clock) {
            if squared(run.x, run.z) > range * range {
                continue;
            }
            let bridge = run.at.filter(|_| run.boarding > 0.01).map(|at| {
                let side = -js::sign(js::cos(run.heading - PIERS[at].angle));
                (4.53 * side * (1. - run.boarding), side * run.boarding)
            });
            self.boats.push(Boat {
                number: run.line * 8 + run.trip + 1,
                x: run.x,
                z: run.z,
                yaw: -run.heading,
                foam: (!low && run.speed > 0.35).then_some(7.3 * run.speed),
                bridge,
            });
        }
        true
    }
}
