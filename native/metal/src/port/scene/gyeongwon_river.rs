//! src/scene/gyeongwon-river.ts
use crate::canvas::{Align, Font, Pen, Stack, canvas_map, css};
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::lines::smoothstep;
use crate::material::{Mat, mat};
use crate::model::{Instance, Model, ModelId, SceneSink, Shape};
use crate::scene::geometry::*;
use crate::scene::gyeongwon_road::{dongjak_deck, seobinggo_underpass};
use crate::scene::gyeongwon_verge::gyeongwon_verge;
use crate::scene::gyeongwon_yard::{gyeongwon_extra, gyeongwon_yard, gyeongwon_yard_shoulder};
use crate::scene::rail_ground::bank_foot;
use crate::scene::turnout::Axis;
use crate::scene::way::gap_at;
use std::sync::{Arc, LazyLock};

/// Street x and z, deck level above the rail, and width.
type Joint = [f64; 4];
#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub name: &'static str,
    pub d: f64,
    pub skew: f64,
    pub width: f64,
    pub reach: f64,
    pub joints: [Joint; 2],
    pub service: bool,
}
pub struct Crossings(pub Vec<Crossing>);

// Project the pairs of OSM level_crossing nodes onto each service separately.
// Their mean gives the road centre and the difference gives its skew. The
// pavement widths and barriers are estimates from the road and window views.
const SITES: &[(&str, &str, f64, f64, f64, f64, [Joint; 2])] = &[
    ("백빈", "K110", 649.1, 652.6, 0.665, 6.5, [[-1499., 4520., -0.54, 5.], [-1547., 4557., -0.61, 5.]]),
    ("돈지방", "K111", -142.5, -141.9, -0.514, 7.4, [[-527., 4774., -0.58, 5.], [-551., 4803., -0.64, 5.]]),
    ("서빙고북부", "K112", 486.6, 487.2, -0.105, 8.3, [[1392., 5107., -0.49, 7.], [1392., 5137., -0.50, 7.]]),
];

pub fn gyeongwon_crossings(c: &Course) -> Arc<Crossings> {
    c.memo.get(|| Crossings(find_crossings(c)))
}
fn find_crossings(c: &Course) -> Vec<Crossing> {
    let mut rows = vec![];
    if c.line.code != "Kc" {
        return rows;
    }
    for (name, code, forward, back, skew, width, joints) in SITES.iter().copied() {
        let Some(s) = c.stations.iter().find(|p| p.stop.code == code) else { continue };
        let d = s.d + (if c.dir == 1. { forward } else { -back });
        let reach = skew.abs() * 6.7 + width * 0.5 * js::hypot(&[1., skew]) + 0.72;
        rows.push(Crossing { name, d, skew, width, reach, joints, service: false });
    }
    // A separate private access to the storage yard passes below the
    // Dongjak ramps. It crosses the freight spur too. Xvh-pNZYm0U 53–54 s
    // and Yongsan-gu Council minutes uid=27236, not a fourth public street.
    if let Some(yard) = c.stations.iter().find(|s| s.stop.code == "K112") {
        rows.push(Crossing {
            name: "동작대교 하부",
            d: yard.d - (if c.dir == 1. { 436.3 } else { -437.1 }),
            skew: 0.07,
            width: 6.6,
            reach: 5.32,
            service: true,
            joints: [[462., 5129., -0.62, 5.], [470., 5202., -0.61, 6.]],
        });
    }
    rows
}

pub fn gyeongwon_cuts(c: &Course) -> Vec<f64> {
    gyeongwon_crossings(c).0.iter().flat_map(|p| [p.d - p.reach, p.d + p.reach]).collect()
}

// Keep the drainage trough and line fence clear of all three streets.
// The gravel shoulders extend down into the local DEM, including the two
// acute corners of an oblique road.
pub fn gyeongwon_shoulder(b: &Batch, a: f64, z: f64, side: f64, axis: Axis) -> bool {
    let mid = (a + z) * 0.5;
    if gyeongwon_yard_shoulder(b, a, z, side, axis) {
        return true;
    }
    if !gyeongwon_crossings(&b.course).0.iter().any(|p| (p.d - mid).abs() < p.reach) {
        return false;
    }
    let mut profile = [P3(1.72, -0.31, 0.55), P(2.53, -0.44), P(3.06, -0.48), P3(4.8, -1.64, 0.56), P3(5.9, -3.32, 0.52)];
    if side != 1. {
        profile = profile.map(|[x, y, k]| [-x, y, k]);
        profile.reverse();
    }
    b.sweep_with(
        Mat::STONE,
        a,
        z,
        &profile,
        0x988b75,
        2.15,
        1.2,
        Sweep { shift: Some(axis), height: Some(&bank_foot(b, axis, None, 3.32)), ..Sweep::default() },
    );
    true
}

static STRIPE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
static WARNING: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.096, 0.096, 0.03, 14.]).bound()));
const SANS: Stack = &["sans-serif"];
const YELLOW: u32 = 0xf0b313;
const BLACK: u32 = 0x292b2e;
const CONCRETE: u32 = 0x98948b;
const GALVANISED: u32 = 0x959c99;

static LIT: LazyLock<[f32; 3]> = LazyLock::new(|| [4.2, 0.024, 0.008].map(|v: f64| v as f32));
static DARK: LazyLock<Color> = LazyLock::new(|| color(0x501410));
/// One barrier: its pivot and the parts of the boom that turn about it.
#[derive(Clone, Copy, Debug)]
struct Arm {
    root: Vector3,
    axis: Vector3,
    side: f64,
    first: usize,
    n: usize,
}
/// The barriers and lamps of a chunk. `new` finds them in the finished model
/// and `update` writes the instances that changed.
pub struct CrossingMotion {
    /// Place among the crossings of the line.
    pub site: usize,
    arms: [Arm; 2],
    /// Draws of the model with the booms and the lamps.
    booms: usize,
    lamps: usize,
    /// The booms as built, lying across the road.
    base: Vec<Instance>,
    raised: Vec<Instance>,
    flash: Vec<Instance>,
    pose: Pose,
}

/// Angle of the booms, and which lamp of a pair is lit (-1 for none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub angle: f64,
    pub blink: f64,
}
// The animation follows the player's train and simulation clock, including
// when the user inspects a crossing from a fixed camera. It is scenic only.
pub fn crossing_pose(distance: f64, half_train: f64, time: f64) -> Pose {
    let close = smoothstep(280., 170., distance - half_train);
    let open = smoothstep(8., 65., -distance - half_train);
    let raised = js::max(1. - close, open);
    Pose {
        angle: raised * 1.44,
        blink: if distance < half_train + 315. && distance > -half_train - 65. { (time * 2.3).floor() % 2. } else { -1. },
    }
}

impl CrossingMotion {
    /// None when no crossing lies between `a` and `z`.
    pub fn new(c: &Course, a: f64, z: f64, model: &mut Model) -> Option<Self> {
        let list = gyeongwon_crossings(c);
        let index = list.0.iter().rposition(|p| p.d >= a && p.d < z)?;
        let site = list.0[index];
        let find = |shape: &Arc<Geometry>| model.draws.iter().position(|d| matches!(&d.shape, Shape::Standard(g) if Arc::ptr_eq(g, shape)));
        let (booms, lamps) = (find(&STRIPE)?, find(&WARNING)?);
        if let Some(sphere) = &mut model.draws[booms].sphere {
            sphere.radius += 9.;
        }
        Some(Self {
            site: index,
            arms: crossing_arms(c, &site),
            booms,
            lamps,
            base: model.draws[booms].instances.clone(),
            raised: model.draws[booms].instances.clone(),
            flash: model.draws[lamps].instances.clone(),
            pose: Pose { angle: f64::NAN, blink: f64::NAN },
        })
    }
    pub fn update(&mut self, pose: Pose, id: ModelId, sink: &mut dyn SceneSink) {
        if pose.angle != self.pose.angle {
            for Arm { root, axis, side, first, n } in self.arms {
                let shift = *Matrix4::new().make_translation(-root.x, -root.y, -root.z);
                let rot = *Matrix4::new().make_rotation_axis(axis, side * pose.angle);
                let turn = *Matrix4::new().make_translation(root.x, root.y, root.z).multiply(rot).multiply(shift);
                for (boom, base) in self.raised[first..first + n].iter_mut().zip(&self.base[first..]) {
                    let m = *Matrix4::new().multiply_matrices(turn, base.matrix());
                    boom.columns = Instance::new(&m, [0.; 3]).columns;
                }
            }
            sink.write_instances(id, self.booms, 0, &self.raised);
        }
        if pose.blink != self.pose.blink {
            let dark = DARK.to_array().map(|v| v as f32);
            for (i, lamp) in self.flash.iter_mut().enumerate() {
                lamp.color = if (i % 2) as f64 == pose.blink { *LIT } else { dark };
            }
            sink.write_instances(id, self.lamps, 0, &self.flash);
        }
        self.pose = pose;
    }
}
/// Pivots of the booms that `grade_crossing` places, in the same order.
fn crossing_arms(c: &Course, site: &Crossing) -> [Arm; 2] {
    let Crossing { d, skew, width, .. } = *site;
    let rails = crossing_rails(c, site);
    let span = (rails[rails.len() - 1] - rails[0]) / 2.;
    let centre = rails[0] + span;
    let yaw = js::atan(skew);
    let (co, si) = (js::cos(yaw), js::sin(yaw));
    let on = |u: f64, v: f64, y: f64| {
        let d = d + u * si + v * co;
        coord(&c.frame(d), (centre + u * co - v * si) * c.layout_sign(d), y)
    };
    let half = width / 2.;
    let edge = (span + 2.34) / co;
    let n = 2 * js::round(width / 0.68) as usize;
    [-1., 1.].map(|s| {
        let end = edge + half * skew.abs() + 0.18;
        let (u, v) = (s * (end + 1.28), -s * (half + 0.32));
        let root = on(u, v, 0.9);
        let axis = *on(u + 0.1, v, 0.9).sub(root).normalize();
        Arm { root, axis, side: s, first: if s < 0. { 0 } else { n }, n }
    })
}
/// Centres of the crossed tracks from left to right.
fn crossing_rails(c: &Course, site: &Crossing) -> Vec<f64> {
    let mut rails = vec![0., gap_at(c, site.d)];
    if site.service {
        rails.extend(gyeongwon_extra(c, site.d));
    }
    rails.sort_by(f64::total_cmp);
    rails
}

fn draw_crossing(g: &Pen, w: f64, h: f64, name: &str) {
    g.set_fill_style(css("#1f4581"));
    g.fill_rect(0., 0., w, h);
    g.set_stroke_style(css("#eee"));
    g.set_line_width(4.);
    g.stroke_rect(4., 4., w - 8., h - 8.);
    g.set_fill_style(css("#fff"));
    g.set_text_align(Align::Center);
    g.set_font(Font::new(SANS, 700, 58.));
    g.fill_text(&format!("{}건널목", name), w / 2., 66., Some(w - 24.));
}

fn grade_crossing(b: &Batch, site: &Crossing) {
    let d = site.d;
    let skew = site.skew;
    let width = site.width;
    let name = site.name;
    let rails = crossing_rails(&b.course, site);
    let span = (rails[rails.len() - 1] - rails[0]) / 2.;
    let centre = rails[0] + span;
    let yaw = js::atan(skew);
    let co = js::cos(yaw);
    let si = js::sin(yaw);
    // u runs along the road and v across the road, relative to the midpoint
    // between the running lines. Reversing the course reverses both axes.
    let at = |u: f64, v: f64| (d + u * si + v * co, centre + u * co - v * si);
    let on = |(s, x): (f64, f64), y: f64| b.coord(s, x, y);
    let part = |key: Mat, u: f64, v: f64, y: f64, w: f64, h: f64, l: f64, color: u32, roll: f64| {
        let (s, x) = at(u, v);
        b.box_r(key, s, x, y, w, h, l, color, yaw, roll, 0.);
    };
    let half = width / 2.;
    let edge = (span + 2.34) / co;
    // Separate flangeways and recessed dark rubber panels. Rails and wheel
    // contact surface stay untouched. The narrow strips follow the road skew.
    let mut cuts = vec![-span - 2.42];
    for x in rails.iter().copied() {
        for rail in [x - centre - 0.751, x - centre + 0.751] {
            cuts.extend([rail - 0.113, rail + 0.113]);
        }
    }
    cuts.push(span + 2.42);
    for (k, cut) in cuts.chunks_exact(2).enumerate() {
        let k = k as f64 * 2.;
        let (lo, hi) = (cut[0], cut[1]);
        let count = ((hi - lo) / 0.22).ceil();
        let w = (hi - lo) / count;
        for i in js::range(0., count) {
            let x = lo + (i + 0.5) * w;
            let dd = d + skew * x;
            b.box_(Mat::RUBBER, dd, centre + x, -0.126, w + 0.002, 0.211, width / co, if (i + k) % 3. != 0. { 0x575353 } else { 0x504f4b });
            for sign in [-1., 1.] {
                b.box_(Mat::PAINT, dd + sign * (half - 0.17) / co, centre + x, -0.017, w + 0.003, 0.01, 0.11 / co, YELLOW);
            }
        }
    }
    // Crossbucks, inspection box, contrasting booms and amber clearance
    // gauges match the Baekbin photos in Seoul Media Hub 1503332.
    for s in [-1., 1.] {
        let end = edge + half * skew.abs() + 0.18;
        let u = s * (end + 1.28);
        let v = -s * (half + 0.32);
        // Fill the triangular shoulders without putting a flat plate over a rail.
        for i in js::range(0., 12.) {
            let q = width * ((i + 0.5) / 12. - 0.5);
            let left = edge + s * q * skew;
            part(Mat::BASE, s * (left + end) / 2., q, -0.22, end - left + 0.08, 0.35, width / 12. + 0.02, 0x625f5c, 0.);
        }
        // Replace both short street segments removed by the rail envelope.
        // The roads are skewed and taper into the retained street nodes, with
        // just 4 m to the first junction on the south side at Seobinggo.
        let [x1, z1, dy, w1] = site.joints[if s * b.course.dir < 0. { 0 } else { 1 }];
        let near = on(at(s * end, 0.), -0.046);
        let mut far = Vector3::new(x1, b.frame(d).y + dy + 0.018, z1);
        let dir = *far.clone().sub(near).set_y(0.).normalize();
        far.add_scaled_vector(dir, 0.51);
        let length = far.distance_to(near);
        let across = Vector3::new(dir.z, 0., -dir.x);
        let point = |t: f64, q: f64, y: f64| {
            let mut a = on(at(s * end, s * q), -0.046);
            let p = *far.clone().add_scaled_vector(across, q * w1 / width);
            let mut result = *a.lerp(p, t / length);
            result.y += y;
            result
        };
        let strip = |key: Mat, color: u32, lo: f64, hi: f64, y: f64, a: f64, z: f64| {
            b.quad(key, point(a, lo, y), point(z, lo, y), point(z, hi, y), point(a, hi, y), color, 3.)
        };
        strip(Mat::BASE, 0x605f5a, -half, half, 0., 0., length);
        strip(Mat::PAINT, 0xe0ded5, -half + 0.25, half - 0.25, 0.014, 2.04, 2.37);
        for side in [-1., 1.] {
            let q = side * (half - 0.16);
            let rail = side * (half + 0.54);
            let lip = side * (half + 0.96);
            strip(Mat::PAINT, YELLOW, q - 0.056, q + 0.056, 0.014, 0., length);
            strip(Mat::CEMENT, 0xa69e90, rail - 0.49, rail + 0.49, 0.076, 0., length);
            let p = point(0., lip, 0.076);
            let r = point(length, lip, 0.076);
            b.quad(Mat::CEMENT, p, r, point(length, lip, -2.3), point(0., lip, -2.3), CONCRETE, 2.);
            if side == -1. {
                continue;
            }
            let stop = js::min(7., length - 0.44);
            for t in [1.87, stop] {
                b.rod(Mat::PAINT, point(t, rail, 0.), point(t, rail, 1.05), 0.035, YELLOW, 0.);
            }
            for y in [0.34, 0.67, 1.] {
                b.rod(Mat::PAINT, point(1.87, rail, y), point(stop, rail, y), 0.03, YELLOW, 0.);
            }
        }
        let (post, x) = at(u, v);
        if name == "서빙고북부" {
            let out = yaw + s * PI / 2.;
            crate::scene::props::placing::crossing_head(b, post, x, out);
            let (sd, sx) = at(s * (end + 2.35), -s * (half + 0.62));
            crate::scene::props::placing::crossing_signs(b, sd, sx, out);
        }
        b.box_r(Mat::CEMENT, post, x, -0.46, 0.79, 1.16, 0.82, CONCRETE, yaw, 0., 0.);
        b.box_r(Mat::PAINT, post, x, 0.53, 0.55, 0.88, 0.53, 0xe99c24, yaw, 0., 0.);
        // Recessed-looking service door on the approach face, below the boom pivot.
        part(Mat::RUBBER, u + s * 0.278, v, 0.49, 0.014, 0.61, 0.43, BLACK, 0.);
        part(Mat::PAINT, u + s * 0.287, v, 0.49, 0.014, 0.58, 0.4, 0xe99c24, 0.);
        for y in [0.31, 0.36, 0.41] {
            part(Mat::RUBBER, u + s * 0.296, v, y, 0.012, 0.018, 0.26, BLACK, 0.);
        }
        part(Mat::STEEL, u + s * 0.305, v + s * 0.14, 0.62, 0.036, 0.105, 0.035, GALVANISED, 0.);
        b.pole(Mat::STEEL, post, x, 2.05, 0.074, 3.86, GALVANISED);
        for i in js::range(0., 7.) {
            b.pole(Mat::PAINT, post, x, 1.04 + 0.123 * i, 0.082, 0.122, if i % 2. != 0. { YELLOW } else { BLACK });
        }
        for sign in [-1., 1.] {
            b.box_r(Mat::RUBBER, post, x, 3.16, 0.108, 0.179, 1.46, BLACK, yaw, sign * 0.74, 0.);
            b.box_r(Mat::PAINT, post, x, 3.16, 0.12, 0.124, 1.36, YELLOW, yaw, sign * 0.74, 0.);
            let (ds, dx) = at(u, v + sign * 0.169);
            b.place_r(&WARNING, Mat::LIGHT, ds, dx, 2.39, 1., 1., 1., *DARK, yaw, 0., PI / 2.);
            part(Mat::RUBBER, u - s * 0.125, v + sign * 0.169, 2.39, 0.21, 0.289, 0.32, BLACK, 0.);
            part(Mat::BASE, u + s * 0.072, v + sign * 0.169, 2.53, 0.31, 0.035, 0.281, BLACK, 0.);
        }
        let n = 2. * js::round(width / 0.68);
        let step = (width + 0.44) / n;
        for i in js::range(0., n) {
            let (pos, q) = at(u, v + s * (i + 0.5) * step);
            b.place_r(&STRIPE, Mat::PAINT, pos, q, 0.9, 0.075, 0.098, step + 0.001, if i % 2. != 0. { YELLOW } else { BLACK }, yaw, 0., 0.);
        }
        // Black/yellow suspended height bar across each approach.
        if name == "백빈" || site.service {
            let bar = s * (end + 3.45);
            for sign in [-1., 1.] {
                let (q, t) = at(bar, sign * (half + 0.86));
                b.pole(Mat::STEEL, q, t, 2.03, 0.114, 5.9, GALVANISED);
            }
            part(Mat::STEEL, bar, 0., 4.91, 0.158, 0.17, width + 1.99, GALVANISED, 0.);
            for sign in [-1., 1.] {
                part(Mat::STEEL, bar, sign * half * 0.7, 4.52, 0.034, 0.8, 0.034, GALVANISED, 0.);
            }
            for i in js::range(0., 16.) {
                part(
                    Mat::BASE,
                    bar,
                    width * ((i + 0.5) / 16. - 0.5),
                    4.12,
                    0.1,
                    0.21,
                    width / 16.,
                    if i % 2. != 0. { BLACK } else { YELLOW },
                    0.,
                );
            }
        }
        if !site.service {
            let key = format!("Gyeongwon-crossing-{}", name);
            let board = mat(&key);
            if !b.kit.has(board) {
                super::painted::painted(&b.kit, &key, canvas_map(384., 92., |g, w, h| draw_crossing(g, w, h, name)), 0.92);
            }
            b.own_sign(board);
            part(Mat::BASE, u, v, 4.05, 0.085, 0.33, 1.34, 0x434241, 0.);
            let (d, x) = at(u + 0.048 * s, v);
            b.face(board, d, x, 4.05, 1.32, 0.313, yaw + s * PI / 2., 0xffffff, 0.);
        }
    }
    if site.service {
        dongjak_deck(b, d);
    }
    if name != "백빈" {
        return;
    }
    // Small keeper's cabin and blue pitched shed on opposite corners of
    // Baekbin. Local coordinates keep them on the same side in reverse.
    let side = b.course.dir;
    // Clear of a train on the nearer track, across the skew.
    let u = side * 12.1;
    let v = side * 5.86;
    part(Mat::CEMENT, u, v, -0.7, 3.07, 1.46, 3.43, CONCRETE, 0.);
    // Red brick under a flat beige roof (photograph 59628), colours est.
    part(Mat::BASE, u, v, 1.21, 2.84, 2.54, 3.13, 0x74413a, 0.);
    part(Mat::BASE, u, v, 2.6, 3.34, 0.32, 3.62, 0xa6907c, 0.);
    for sign in [-1., 1.] {
        part(Mat::RUBBER, u + 1.43 * sign, v, 1.61, 0.052, 1.18, 2.72, 0x233643, 0.);
        part(Mat::RUBBER, u, v + 1.574 * sign, 1.61, 2.53, 1.18, 0.052, 0x25434e, 0.);
        for q in [-0.51, 0.51] {
            part(Mat::BASE, u + 1.48 * sign, v + q, 1.61, 0.061, 1.24, 0.069, 0xe0d7c4, 0.);
            part(Mat::BASE, u + q, v + 1.612 * sign, 1.61, 0.063, 1.24, 0.066, 0xe0d7c4, 0.);
        }
    }
    // The eaves clear the train on the nearer track.
    let back = -side * if b.course.line.shared { 18.2 } else { 17.1 };
    let corner = -side * 7.95;
    part(Mat::BASE, back, corner, 0.45, 8.59, 3.57, 6.86, 0xb09065, 0.);
    for i in js::range(0., 14.) {
        part(Mat::BASE, back, corner, 2.27 + i * 0.084, 8.6, 0.089, 6.85 - i * 0.487, 0xcba373, 0.);
    }
    for sign in [-1., 1.] {
        part(Mat::PAINT, back, corner + sign * 1.91, 2.86, 9.2, 0.16, 4.1, 0x38566b, -sign * 0.33);
        part(Mat::RUBBER, back + sign * 2.13, corner + side * 3.44, 1.29, 2.18, 1.34, 0.04, 0x313638, 0.);
        for x in [-1., 0., 1.] {
            part(Mat::STEEL, back + sign * 2.13 + x, corner + side * 3.48, 1.3, 0.052, 1.36, 0.06, GALVANISED, 0.);
        }
    }
}

pub fn gyeongwon_river(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    if c.line.code != "Kc" {
        return;
    }
    gyeongwon_yard(b, a, z);
    gyeongwon_verge(b, a, z);
    seobinggo_underpass(b, a, z);
    for p in &gyeongwon_crossings(c).0 {
        if p.d >= a && p.d < z {
            grade_crossing(b, p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::guro_yard::fixture::{KIT, station};
    use crate::scene::gyeongwon_yard::fixture::{chunks, course, pictures};

    /// Keeps what the crossing writes into its model.
    struct Writer<'a>(&'a mut Model);
    impl SceneSink for Writer<'_> {
        fn insert(&mut self, _: Model) -> ModelId {
            unreachable!()
        }
        fn remove(&mut self, _: ModelId) {}
        fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
        fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn write_instances(&mut self, _: ModelId, draw: usize, first: usize, instances: &[Instance]) {
            self.0.draws[draw].instances[first..first + instances.len()].copy_from_slice(instances);
        }
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
    }
    fn motion(c: &Arc<Course>, site: &Crossing) -> Value {
        let b = Batch::new(c, &KIT, "");
        gyeongwon_river(&b, site.d - 30., site.d + 30.);
        let mut model = b.finish();
        let mut moving = CrossingMotion::new(c, site.d - 30., site.d + 30., &mut model).unwrap();
        let draws = [moving.booms, moving.lamps];
        let steps = [-400., -250., -210., -190., 0., 140., 400.].into_iter().enumerate().map(|(i, t)| {
            moving.update(crossing_pose(-t, c.half_train, i as f64 * 0.37), ModelId(0), &mut Writer(&mut model));
            let mut draws = draws.to_vec();
            draws.sort();
            let part = |d: &usize| -> Value {
                let list = &model.draws[*d].instances;
                let matrix: Vec<f64> = list.iter().flat_map(|i| i.matrix().elements).collect();
                let color: Vec<f64> = list.iter().flat_map(|i| i.color.map(f64::from)).collect();
                vec![matrix, color].into()
            };
            Value::from(draws.iter().map(part).collect::<Vec<_>>())
        });
        steps.collect::<Vec<_>>().into()
    }

    #[test]
    fn same_as_web() {
        check("scene/gyeongwon-river", |case, input| {
            let c = course(input);
            match case {
                "other" => return gyeongwon_cuts(&c).into(),
                "bare" => {
                    let d = station(&c, "K112").d;
                    return chunks(&c, d - 640., d + 480., 160., gyeongwon_river);
                }
                _ => {}
            }
            let ends = [station(&c, "K110").d, station(&c, "K116").d];
            let sites = gyeongwon_crossings(&c);
            // The web file passes a-60 and z+60 whichever way the line runs.
            let river = chunks(&c, ends[0] - 60., ends[1] + 60., 240., gyeongwon_river);
            let shoulder = |p: &Crossing| {
                let side = |s: f64| {
                    chunks(&c, p.d - 30., p.d + 30., 60., |b, a, z| {
                        gyeongwon_shoulder(b, a, z, s, &|d| s * 2. + d * 1e-5);
                    })
                };
                Value::from(vec![side(-1.), side(1.)])
            };
            let mut pose: Vec<Value> = vec![];
            for d in [-400., -120., -70., 0., 60., 150., 240., 300., 400.] {
                for t in [0., 0.3, 1.1] {
                    let p = crossing_pose(d, 100., t);
                    pose.push(vec![p.angle, p.blink].into());
                }
            }
            Value::object([
                ("cuts", gyeongwon_cuts(&c).into()),
                ("river", river),
                ("shoulder", sites.0.iter().map(shoulder).collect::<Vec<_>>().into()),
                ("pose", pose.into()),
                ("motion", sites.0.iter().map(|p| motion(&c, p)).collect::<Vec<_>>().into()),
            ])
        });
    }

    #[test]
    fn signs_equal_the_web() {
        pictures("crossing", |key, p, w, h| draw_crossing(p, w, h, key.strip_prefix("Gyeongwon-crossing-").unwrap()));
    }

    /// Time to build 60 m sections of the modules of this group, on one thread.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_a_section() {
        use crate::oracle::web;
        use crate::scene::arex_west::arex_west;
        use crate::scene::jungang::jungang_viaduct;
        use crate::scene::yeongjong::{yeongjong_bridge, yeongjong_span};
        let time = |name: &str, c: &Arc<Course>, from: f64, to: f64, draw: &dyn Fn(&Batch, f64, f64)| {
            let build = |a: f64| {
                let start = std::time::Instant::now();
                let b = Batch::new(c, &KIT, "");
                draw(&b, a, js::min(a + 60., to));
                std::hint::black_box(b.finish());
                start.elapsed().as_secs_f64() * 1e3
            };
            // The best of several, as other programs interrupt the thread.
            let mut all: Vec<[f64; 2]> =
                js::upto(from, to, 60.).map(|a| [(0..6).map(|_| build(a)).fold(f64::INFINITY, f64::min), a]).collect();
            all.sort_by(|a, b| b[0].total_cmp(&a[0]));
            let mean = all.iter().map(|v| v[0]).sum::<f64>() / all.len() as f64;
            println!("{name}: {} sections, mean {mean:.3} ms, slowest {:.3?}", all.len(), &all[..4]);
        };
        let kc = course(&web("scene/gyeongwon-river")["down"]["input"]);
        time("gyeongwon_river", &kc, 0., kc.length, &gyeongwon_river);
        time("jungang_viaduct", &kc, 0., kc.length, &|b, a, z| {
            jungang_viaduct(b, a, z);
        });
        let ke = course(&web("scene/arex-west")["down"]["input"]);
        time("arex_west", &ke, 0., ke.length, &|b, a, z| {
            arex_west(b, a, z);
        });
        let sea = yeongjong_span(&ke).unwrap();
        time("yeongjong_bridge", &ke, sea.a, sea.b, &|b, a, z| yeongjong_bridge(b, a, z, &sea));
    }
}
