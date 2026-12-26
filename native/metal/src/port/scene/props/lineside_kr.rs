//! Lineside cases and the signs of a level crossing, drawn after window views
//! of Seobinggo–Hannam and Gwangun University–Sangbong and photographs of the
//! crossings at Seobinggo, Seosomun and Baengma. Metres. Every size is an
//! estimate by eye. +Z is the front of an object and p is the centre of its
//! foot, except where a kind says otherwise.
use super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made};
use super::*;
use crate::canvas::{Align, Baseline, Font, Pen, Stack, canvas_map, css};
use crate::material::{Material, mat};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lineside {
    /// Dark case under a paler lid, as high as the relay case of
    /// `trackside_kr`. 0.80 × 0.55 × 1.55 m, est.
    TallCase,
    /// Lower, lighter case on a concrete plinth. 0.66 × 0.48 × 1.20 m, est.
    ShortCase,
    /// Post of the warning triangle and the stop octagon.
    CrossingSigns,
    /// What a warning post carries besides its cross and lamps: beacon,
    /// lettered lamp and notice. p is on the axis of the post at the rail head.
    CrossingHead,
}
use Lineside::*;

impl Lineside {
    pub const ALL: [Self; 4] = [TallCase, ShortCase, CrossingSigns, CrossingHead];
}

pub fn mesh(kind: Lineside, lod: Lod) -> Arc<Made> {
    static CACHE: LazyLock<Mutex<HashMap<(Lineside, bool), Arc<Made>>>> = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, near))
        .or_insert_with(|| {
            let mut f = Form::default();
            match kind {
                TallCase => tall_case(&mut f, near),
                ShortCase => short_case(&mut f, near),
                CrossingSigns => crossing_signs(&mut f, near),
                CrossingHead => crossing_head(&mut f, near),
            }
            Arc::new(f.done())
        })
        .clone()
}

const ZINC: u32 = 0xa4a9aa;
const CONCRETE: u32 = 0xa39f96;
const BLACK: u32 = 0x232425;

fn tall_case(f: &mut Form, near: bool) {
    let edge = if near { 0.008 } else { 0. };
    f.block(MATTE, CONCRETE, [0., 0.04, 0.], [0.76, 0.08, 0.52], edge);
    f.block(GLOSSY, 0x56616a, [0., 0.775, 0.], [0.72, 1.39, 0.48], edge);
    f.block(GLOSSY, 0xa3adae, [0., 1.51, 0.], [0.80, 0.08, 0.55], edge);
    // Door, its latch and a small plate above it.
    f.block(GLOSSY, 0x5d6871, [0., 0.775, 0.242], [0.64, 1.28, 0.008], 0.);
    f.block(METAL, 0x9aa1a1, [0.26, 0.84, 0.251], [0.03, 0.12, 0.014], 0.);
    f.block(MATTE, 0xc9cdc9, [0.24, 1.08, 0.2475], [0.09, 0.06, 0.003], 0.);
}
fn short_case(f: &mut Form, near: bool) {
    let edge = if near { 0.008 } else { 0. };
    f.block(MATTE, CONCRETE, [0., 0.12, 0.], [0.54, 0.24, 0.40], edge);
    f.block(GLOSSY, 0x909a9a, [0., 0.68, 0.], [0.58, 0.88, 0.42], edge);
    f.block(GLOSSY, 0xc0c8c7, [0., 1.16, 0.], [0.66, 0.08, 0.48], edge);
    f.block(GLOSSY, 0x98a2a2, [0., 0.68, 0.212], [0.50, 0.78, 0.008], 0.);
    f.block(METAL, 0x6d7273, [0.20, 0.70, 0.221], [0.03, 0.10, 0.014], 0.);
}

/// Middles of the two plates above the foot of the post.
const STOP: f64 = 1.75;
const TRAIN: f64 = 2.58;
/// Front of the plates before the axis of the post.
const PLATE: f64 = 0.042;
fn crossing_signs(f: &mut Form, near: bool) {
    f.rod(METAL, ZINC, [0., -0.6, 0.], [0., 2.86, 0.], 0.030, if near { 12 } else { 6 });
    for (print, y) in [(Print::Stop, STOP), (Print::Train, TRAIN)] {
        let edge: Vec<_> = print.outline().iter().map(|[u, v]| [*u, y + v]).collect();
        f.slab(MATTE, 0x9a9e9e, &edge, PLATE, 0.006);
    }
}

/// Middle of the lettered lamp above the rail head, below the pair of lamps.
const LETTERS: f64 = 1.98;
fn crossing_head(f: &mut Form, near: bool) {
    let n = if near { 14 } else { 6 };
    // The notice hangs in front of the striped foot of the post.
    f.block(MATTE, 0x1f4f9c, [0., 1.44, 0.095], [0.36, 0.50, 0.012], 0.);
    f.block(MATTE, 0xe8b72a, [0., 1.63, 0.1015], [0.34, 0.10, 0.003], 0.);
    f.block(MATTE, 0xe8b72a, [0., 1.22, 0.1015], [0.34, 0.05, 0.003], 0.);
    if near {
        for i in 0..5 {
            f.block(MATTE, 0xe9ebe6, [0., 1.53 - 0.055 * i as f64, 0.1015], [if i % 2 == 0 { 0.29 } else { 0.22 }, 0.014, 0.003], 0.);
        }
    }
    f.block(MATTE, BLACK, [0., LETTERS, 0.12], [0.46, 0.20, 0.09], if near { 0.012 } else { 0. });
    // Red beacon on a stub behind the name board.
    f.rod(METAL, ZINC, [0., 3.97, -0.02], [0., 4.28, -0.02], 0.022, n);
    f.turned(MATTE, BLACK, [0., 4.28, -0.02], &[(0.065, 0.), (0.065, 0.05)], n);
    f.turned(LENS, 0xa02420, [0., 4.33, -0.02], &[(0.055, 0.), (0.055, 0.11), (0.035, 0.14), (0., 0.15)], n);
}

/// Printed faces. The caller hangs them just before the plates above.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Print {
    /// Red octagon with a white rim, 0.60 m across.
    Stop,
    /// Engine in a white triangle with a red border, side 0.80 m.
    Train,
    /// Dark face of the lettered lamp while no train comes.
    Letters,
}
const FACE: Stack = &["Arial", "Rail", "Apple SD Gothic Neo", "sans-serif"];

impl Print {
    pub const ALL: [Self; 3] = [Print::Stop, Print::Train, Print::Letters];

    /// Width and height in metres.
    pub fn size(self) -> [f64; 2] {
        match self {
            Print::Stop => [0.60, 0.60],
            Print::Train => [0.80, 0.70],
            Print::Letters => [0.42, 0.16],
        }
    }
    /// Height and front of the face in the frame of its object.
    pub fn seat(self) -> [f64; 2] {
        match self {
            Print::Stop => [STOP, PLATE + 0.004],
            Print::Train => [TRAIN, PLATE + 0.004],
            Print::Letters => [LETTERS, 0.169],
        }
    }
    /// About the middle of `size`, counter-clockwise seen from the front.
    fn outline(self) -> Vec<[f64; 2]> {
        let [w, h] = self.size().map(|v| v / 2.);
        match self {
            Print::Stop => {
                let k = w * js::sin(js::PI / 8.) / js::cos(js::PI / 8.);
                vec![[w, -k], [w, k], [k, h], [-k, h], [-w, k], [-w, -k], [-k, -h], [k, -h]]
            }
            Print::Train => vec![[-w, -h], [w, -h], [0., h]],
            Print::Letters => vec![[-w, -h], [w, -h], [w, h], [-w, h]],
        }
    }
    fn name(self) -> &'static str {
        match self {
            Print::Stop => "kr-crossing-stop",
            Print::Train => "kr-crossing-train",
            Print::Letters => "kr-crossing-letters",
        }
    }
    /// The material, painted when nothing else shows the same face. None of them
    /// is lit from within, so they take the light around them like the plates.
    pub fn key(self, b: &Batch) -> Mat {
        let key = mat(self.name());
        if !b.kit.has(key) {
            let [w, h] = self.size();
            let scale = 256. / js::max(w, h);
            let map = canvas_map(js::round(w * scale), js::round(h * scale), |p, w, h| self.paint(p, w, h));
            b.kit.set(self.name(), Material { map: Some(Arc::new(map)), alpha_test: 0.48, roughness: 0.64, ..Material::standard() });
        }
        b.own_sign(key);
        key
    }
    fn paint(self, p: &Pen, w: f64, h: f64) {
        let scale = h / self.size()[1];
        // The outline drawn `k` times as large about a point `drop` below the middle.
        let shape = |k: f64, drop: f64, ink: &str| {
            p.set_fill_style(css(ink));
            p.begin_path();
            for (i, [x, y]) in self.outline().into_iter().enumerate() {
                let (x, y) = (w / 2. + x * k * scale, h / 2. + drop - (y * scale + drop) * k);
                if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
            }
            p.close_path();
            p.fill();
        };
        let text = |t: &str, y: f64, size: f64, ink: &str| {
            p.set_fill_style(css(ink));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.set_font(Font::new(FACE, 700, size));
            p.fill_text(t, w / 2., y, w * 0.8);
        };
        match self {
            Print::Stop => {
                shape(1., 0., "#f1f1ec");
                shape(0.93, 0., "#c3262b");
                text("정지", h * 0.36, h * 0.30, "#f1f1ec");
                text("STOP", h * 0.67, h * 0.25, "#f1f1ec");
            }
            Print::Train => {
                // The centroid lies a sixth of the height below the middle.
                shape(1., h / 6., "#cf2f30");
                shape(0.68, h / 6., "#ecebe4");
                p.set_fill_style(css("#1c1c1e"));
                let u = w / 100.;
                p.fill_rect(39. * u, 53. * u, 22. * u, 9. * u);
                p.fill_rect(54. * u, 45. * u, 8. * u, 10. * u);
                p.fill_rect(41. * u, 47. * u, 4. * u, 7. * u);
                p.fill_rect(35. * u, 62. * u, 29. * u, 3. * u);
                for x in [39., 48., 58.] {
                    p.begin_path();
                    p.arc(x * u, 66. * u, 3.6 * u, 0., 2. * js::PI);
                    p.fill();
                }
                for (x, y, r) in [(45., 43., 3.), (49., 40., 3.6)] {
                    p.begin_path();
                    p.arc(x * u, y * u, r * u, 0., 2. * js::PI);
                    p.fill();
                }
            }
            Print::Letters => {
                shape(1., 0., "#1a1213");
                text("정지", h * 0.52, h * 0.74, "#4a1c1c");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;

    /// Most triangles near and far.
    const COSTS: [(Lineside, usize, usize); 4] = [
        (TallCase, 500, 80),
        (ShortCase, 500, 70),
        (CrossingSigns, 110, 90),
        (CrossingHead, 520, 200),
    ];

    #[test]
    fn costs_and_volumes() {
        for (kind, near, far) in COSTS {
            for (lod, most) in [(Lod::Near, near), (Lod::Mid, far)] {
                let made = mesh(kind, lod);
                println!("{kind:?} {lod:?} {:.3?} {}", made.bounds(), made.triangles());
                assert!(made.triangles() <= most, "{kind:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{kind:?}");
            }
        }
        assert_eq!(COSTS.map(|c| c.0), Lineside::ALL);
    }
    #[test]
    fn cases_stand_on_the_ground() {
        for (kind, size) in [(TallCase, [0.80, 1.55, 0.55]), (ShortCase, [0.66, 1.20, 0.48])] {
            for lod in [Lod::Near, Lod::Mid] {
                let [low, high] = mesh(kind, lod).bounds();
                for k in 0..3 {
                    assert!((high[k] - low[k] - size[k]).abs() < 1e-3, "{kind:?} {low:?} {high:?}");
                }
                assert!(low[1].abs() < 1e-3, "{kind:?} {low:?}");
            }
        }
    }
    /// Outlines are convex, turn one way and fill their canvas.
    #[test]
    fn faces_fit_their_plates() {
        for print in Print::ALL {
            let (edge, [w, h]) = (print.outline(), print.size());
            let n = edge.len();
            for i in 0..n {
                let [a, b, c] = [0, 1, 2].map(|k| edge[(i + k) % n]);
                assert!((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) > 0., "{print:?} {i}");
            }
            for (k, size) in [w, h].into_iter().enumerate() {
                let most = edge.iter().map(|p| p[k]).fold(f64::MIN, f64::max);
                assert!((most - size / 2.).abs() < 1e-9, "{print:?}");
            }
        }
    }
    #[test]
    fn faces_are_painted_once() {
        let b = batch();
        for print in Print::ALL {
            let key = print.key(&b);
            assert!(b.kit.has(key) && print.key(&b) == key, "{print:?}");
        }
    }
}
