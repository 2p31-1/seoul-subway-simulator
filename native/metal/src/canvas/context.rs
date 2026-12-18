//! Replay of the command stream recorded by js/canvas/context.js. The
//! operation numbers are shared with that file.
use super::{
    color::Color,
    ffi::{Matrix, Rect},
    font::{self, Spec},
    surface::{Ellipse, Gradient, Image, Paint, Path, Stroke, Surface, outline},
};
use std::{collections::HashMap, rc::Rc};

#[derive(Clone)]
struct State {
    fill: Paint,
    line: Paint,
    stroke: Stroke,
    font: Spec,
    /// Letter spacing inherited from the page, in pixels.
    spacing: f64,
    align: u8,
    baseline: u8,
    alpha: f64,
    smooth: bool,
}

pub struct Context {
    pub surface: Surface,
    state: State,
    stack: Vec<State>,
    /// Device coordinates: points keep the transform of their own time.
    path: Path,
}

/// A CSS `font` shorthand as accepted by canvas.
pub fn parse_font(text: &str) -> Option<Spec> {
    let (mut weight, mut italic) = (400., false);
    let mut rest = text.trim();
    loop {
        let (word, tail) = rest.split_once(char::is_whitespace)?;
        rest = tail.trim_start();
        match word {
            "normal" => (),
            "italic" | "oblique" => italic = true,
            "bold" => weight = 700.,
            "bolder" => weight = 700.,
            "lighter" => weight = 100.,
            _ => {
                if let Ok(w) = word.parse::<f32>() {
                    weight = w;
                    continue;
                }
                let size = word.split('/').next()?;
                let digits = size.trim_end_matches(char::is_alphabetic);
                let unit = match &size[digits.len()..] {
                    "px" => 1.,
                    "pt" => 4. / 3.,
                    "em" | "rem" => 16.,
                    _ => return None,
                };
                let size = digits.parse::<f32>().ok()? * unit;
                return Some(Spec::new(families(rest), weight, italic, size, false));
            }
        }
    }
}
pub fn families(list: &str) -> Rc<[String]> {
    list.split(',')
        .map(|f| f.trim().trim_matches(['"', '\'']).to_owned())
        .filter(|f| !f.is_empty())
        .collect()
}

fn clean(text: &str) -> String {
    text.replace(['\t', '\n', '\r', '\u{b}', '\u{c}'], " ")
}

/// width, actual left, right, ascent, descent, font ascent, descent
pub fn measure(font: &str, text: &str, align: u8, baseline: u8, spacing: f64) -> Option<[f64; 7]> {
    let spec = parse_font(font)?;
    let shape = font::words(&spec, &clean(text));
    let gaps = (shape.pen.len() - 1) as f64 * spacing;
    let width = f64::from(shape.width()) + gaps;
    let dx = width * [0., 0.5, 1.][usize::from(align.min(2))];
    let dy = shift(&spec, baseline);
    let ink = shape
        .runs
        .iter()
        .filter_map(font::Run::ink)
        .reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })
        .unwrap_or_default();
    let face = font::primary(&spec);
    Some([
        width,
        dx - ink[0],
        ink[2] - dx + (gaps - spacing).min(gaps.max(0.)),
        -ink[1] - dy,
        ink[3] + dy,
        f64::from(face.ascent) - dy,
        f64::from(face.descent) + dy,
    ])
}

/// Distance from the requested baseline down to the alphabetic one.
fn shift(spec: &Spec, baseline: u8) -> f64 {
    let face = font::primary(spec);
    match baseline {
        1 => {
            let (a, d) = face.em_box();
            (a - d) / 2.
        }
        // The em box, not the line box.
        2 => face.em_box().0,
        3 => -face.em_box().1,
        5 => -f64::from(face.descent),
        4 => f64::from(face.ascent) * 0.8,
        _ => 0.,
    }
}

pub struct Resources<'a> {
    pub strings: &'a [&'a str],
    pub images: &'a dyn Fn(u32) -> Option<Image>,
    pub paths: &'a HashMap<u32, Path>,
}

impl Context {
    pub fn new(width: usize, height: usize) -> Self {
        Self::on(Surface::new(width, height))
    }
    pub fn on(surface: Surface) -> Self {
        Self {
            surface,
            state: State {
                fill: Paint::Solid(Color::BLACK),
                line: Paint::Solid(Color::BLACK),
                stroke: Stroke::default(),
                font: parse_font("10px sans-serif").unwrap(),
                spacing: 0.,
                align: 0,
                baseline: 0,
                alpha: 1.,
                smooth: true,
            },
            stack: Vec::new(),
            path: Path::default(),
        }
    }

    fn placed(&self, paint: &Paint, m: Matrix) -> Paint {
        match paint {
            Paint::Gradient(g) => Paint::Gradient(Rc::new(Gradient {
                matrix: m,
                ..(**g).clone()
            })),
            Paint::Pattern(image, _) => Paint::Pattern(image.clone(), m),
            solid => solid.clone(),
        }
    }
    fn fill_path(&mut self, saved: Option<&Path>, even_odd: bool) {
        let m = self.surface.matrix;
        if let Some(p) = saved {
            let paint = self.state.fill.clone();
            return self.surface.fill(p, &paint, even_odd);
        }
        let paint = self.placed(&self.state.fill, m);
        self.surface.set_matrix(Matrix::ONE);
        self.surface.fill(&self.path, &paint, even_odd);
        self.surface.set_matrix(m);
    }
    fn stroke_path(&mut self, saved: Option<&Path>) {
        let paint = self.state.line.clone();
        let stroke = self.state.stroke.clone();
        if let Some(p) = saved {
            return self.surface.stroke(p, &paint, &stroke);
        }
        if let Some(back) = self.surface.matrix.inverse() {
            let path = self.path.transformed(back);
            self.surface.stroke(&path, &paint, &stroke);
        }
    }
    fn text(&mut self, text: &str, x: f64, y: f64, limit: f64, outlined: bool) {
        if !(x.is_finite() && y.is_finite()) || limit <= 0. {
            return;
        }
        let shape = font::words(&self.state.font, &clean(text));
        let spacing = self.state.spacing;
        let width = f64::from(shape.width()) + spacing * (shape.pen.len() - 1) as f64;
        let k = if limit.is_finite() && width > limit {
            limit / width
        } else {
            1.
        };
        let x = x - width * k * [0., 0.5, 1.][usize::from(self.state.align.min(2))];
        let y = y + shift(&self.state.font, self.state.baseline);
        let m = self.surface.matrix;
        let (mut tx, mut ty) = (x, y);
        if k != 1. {
            self.surface.concat(Matrix::new(k, 0., 0., 1., x, y));
            (tx, ty) = (0., 0.);
        }
        if outlined {
            let path = outline(&shape, tx, ty, spacing);
            let paint = self.state.line.clone();
            let stroke = self.state.stroke.clone();
            self.surface.stroke(&path, &paint, &stroke);
        } else {
            let paint = self.state.fill.clone();
            self.surface.text(&shape, tx, ty, spacing, &paint);
        }
        self.surface.set_matrix(m);
    }

    pub fn run(&mut self, ops: &[f64], r: &Resources) {
        let mut at = 0;
        while at < ops.len() {
            let op = ops[at] as u32;
            let args = &ops[at + 1..];
            at += 1 + self.step(op, args, r);
        }
    }

    /// Execute one command and return the number of arguments consumed.
    fn step(&mut self, op: u32, a: &[f64], r: &Resources) -> usize {
        let m = self.surface.matrix;
        let text = |i: usize| r.strings.get(a[i] as usize).copied().unwrap_or("");
        let saved = |v: f64| (v >= 0.).then(|| r.paths.get(&(v as u32))).flatten();
        let matrix = || Matrix::new(a[0], a[1], a[2], a[3], a[4], a[5]);
        let rect = |i: usize| Rect {
            x: a[i],
            y: a[i + 1],
            w: a[i + 2],
            h: a[i + 3],
        };
        match op {
            1 => {
                self.stack.push(self.state.clone());
                self.surface.save();
                0
            }
            2 => {
                if let Some(s) = self.stack.pop() {
                    self.state = s;
                    self.surface.restore();
                }
                0
            }
            3 => {
                self.surface.set_matrix(matrix());
                6
            }
            4 => {
                self.surface.concat(matrix());
                6
            }
            5 => {
                self.path = Path::default();
                0
            }
            6..=14 => draw_to(&mut self.path, m, op, a),
            15 => {
                self.fill_path(saved(a[1]), a[0] != 0.);
                2
            }
            16 => {
                self.stroke_path(saved(a[0]));
                1
            }
            17 => {
                if let Some(p) = saved(a[1]) {
                    self.surface.clip(p, a[0] != 0.);
                } else {
                    self.surface.set_matrix(Matrix::ONE);
                    self.surface.clip(&self.path, a[0] != 0.);
                    self.surface.set_matrix(m);
                }
                2
            }
            18 => {
                let paint = self.state.fill.clone();
                self.surface.fill_rect(rect(0), &paint);
                4
            }
            19 => {
                let mut p = Path::default();
                p.rect(Matrix::ONE, rect(0));
                let paint = self.state.line.clone();
                self.surface.stroke(&p, &paint, &self.state.stroke);
                4
            }
            20 => {
                self.surface.clear(rect(0));
                4
            }
            21 | 22 => {
                self.text(text(0), a[1], a[2], a[3], op == 22);
                4
            }
            23 => {
                if let Some(image) = (r.images)(a[0] as u32) {
                    let (part, to) = (rect(1), rect(5));
                    let quality = if self.state.smooth { 3 } else { 0 };
                    if to.w != 0. && to.h != 0. && part.w > 0. && part.h > 0. {
                        let whole = part.x == 0.
                            && part.y == 0.
                            && part.w as usize == image.width()
                            && part.h as usize == image.height();
                        if whole {
                            self.surface.image_in(&image, to, quality);
                        } else {
                            self.surface.image_part(&image, part, to, quality);
                        }
                    }
                }
                9
            }
            24 | 25 => {
                if let Some(c) = Color::parse(text(0)) {
                    let paint = Paint::Solid(c);
                    if op == 24 {
                        self.state.fill = paint
                    } else {
                        self.state.line = paint
                    }
                }
                1
            }
            26 => {
                let n = a[7] as usize;
                let stops = (0..n)
                    .filter_map(|i| Some((a[8 + 2 * i], Color::parse(text(9 + 2 * i))?)))
                    .collect();
                let paint = Paint::Gradient(Rc::new(Gradient {
                    from: [a[1], a[2], a[3]],
                    to: [a[4], a[5], a[6]],
                    stops,
                    premultiplied: false,
                    matrix: Matrix::ONE,
                }));
                if a[0] == 0. {
                    self.state.fill = paint
                } else {
                    self.state.line = paint
                }
                8 + 2 * n
            }
            27 => {
                if let Some(image) = (r.images)(a[1] as u32) {
                    let paint = Paint::Pattern(image, Matrix::ONE);
                    if a[0] == 0. {
                        self.state.fill = paint
                    } else {
                        self.state.line = paint
                    }
                }
                2
            }
            28 => {
                self.state.stroke.width = a[0];
                1
            }
            29 => {
                self.state.stroke.cap = a[0] as i32;
                1
            }
            30 => {
                self.state.stroke.join = a[0] as i32;
                1
            }
            31 => {
                self.state.stroke.miter = a[0];
                1
            }
            32 => {
                let n = a[0] as usize;
                self.state.stroke.dash = a[1..=n].to_vec();
                n + 1
            }
            33 => {
                self.state.stroke.phase = a[0];
                1
            }
            34 => {
                if let Some(f) = parse_font(text(0)) {
                    self.state.font = f;
                    self.state.spacing = a[1];
                }
                2
            }
            35 => {
                self.state.align = a[0] as u8;
                1
            }
            36 => {
                self.state.baseline = a[0] as u8;
                1
            }
            37 => {
                self.state.alpha = a[0];
                self.surface.alpha(a[0]);
                1
            }
            38 => {
                self.surface.blend(text(0));
                1
            }
            39 => {
                let c = Color::parse(text(3)).unwrap_or(Color::CLEAR);
                self.surface.shadow(a[0], a[1], a[2], c);
                4
            }
            40 => {
                self.state.smooth = a[0] != 0.;
                1
            }
            41 => {
                let heavy = self.surface.heavy;
                *self = Self::new(a[0] as usize, a[1] as usize);
                self.surface.smooth_text(heavy);
                2
            }
            _ => {
                // Script and program disagree. Nothing after this is safe to
                // read, and a panic cannot cross the script engine.
                eprintln!("캔버스 명령 {op}을 알 수 없어 나머지 그리기를 건너뜁니다.");
                a.len()
            }
        }
    }

    /// Straight alpha RGBA of a rectangle, clear outside the bitmap.
    pub fn read(&self, x: i32, y: i32, w: usize, h: usize) -> Vec<u8> {
        let mut out = vec![0; w * h * 4];
        let (width, height) = (self.surface.width as i32, self.surface.height as i32);
        for j in 0..h as i32 {
            for i in 0..w as i32 {
                let (u, v) = (x + i, y + j);
                if !(0..width).contains(&u) || !(0..height).contains(&v) {
                    continue;
                }
                let s = ((v * width + u) * 4) as usize;
                let p = &self.surface.pixels()[s..s + 4];
                let d = (j as usize * w + i as usize) * 4;
                let a = u32::from(p[3]);
                if a > 0 {
                    for k in 0..3 {
                        out[d + k] = ((u32::from(p[k]) * 255 + a / 2) / a).min(255) as u8;
                    }
                }
                out[d + 3] = p[3];
            }
        }
        out
    }
    pub fn write(&mut self, data: &[u8], x: i32, y: i32, w: usize) {
        let (width, height) = (self.surface.width as i32, self.surface.height as i32);
        for (n, p) in data.chunks_exact(4).enumerate() {
            let (u, v) = (x + (n % w) as i32, y + (n / w) as i32);
            if !(0..width).contains(&u) || !(0..height).contains(&v) {
                continue;
            }
            let s = ((v * width + u) * 4) as usize;
            let a = u32::from(p[3]);
            let q = &mut self.surface.pixels_mut()[s..s + 4];
            for k in 0..3 {
                q[k] = ((u32::from(p[k]) * a + 127) / 255) as u8;
            }
            q[3] = p[3];
        }
    }
}

/// Path construction shared by contexts and Path2D objects.
pub fn draw_to(path: &mut Path, m: Matrix, op: u32, a: &[f64]) -> usize {
    match op {
        6 => {
            path.close();
            0
        }
        7 => {
            path.move_to(m, a[0], a[1]);
            2
        }
        8 => {
            path.line_to(m, a[0], a[1]);
            2
        }
        9 => {
            path.curve_to(m, a[..6].try_into().unwrap());
            6
        }
        10 => {
            path.quad_to(m, a[..4].try_into().unwrap());
            4
        }
        11 => {
            let e = Ellipse {
                x: a[0],
                y: a[1],
                rx: a[2],
                ry: a[3],
                turn: a[4],
                from: a[5],
                to: a[6],
                ccw: a[7] != 0.,
            };
            path.ellipse(m, e);
            8
        }
        12 => {
            path.arc_to(m, a[..5].try_into().unwrap());
            5
        }
        13 => {
            path.rect(
                m,
                Rect {
                    x: a[0],
                    y: a[1],
                    w: a[2],
                    h: a[3],
                },
            );
            4
        }
        14 => {
            let radii = [0, 1, 2, 3].map(|i| [a[4 + 2 * i], a[5 + 2 * i]]);
            path.round_rect(
                m,
                Rect {
                    x: a[0],
                    y: a[1],
                    w: a[2],
                    h: a[3],
                },
                radii,
            );
            12
        }
        _ => panic!("command {op} is not part of a path"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Chromium at 1000px: how far each baseline lies below the top of the text.
    #[test]
    fn baselines_follow_the_em_box() {
        for (family, middle, top) in [("Arial", 275.8, 775.8), ("monospace", 286.1, 786.1), ("AppleMyungjo", 232.1, 732.1)] {
            let spec = parse_font(&format!("1000px {family}")).unwrap();
            assert!((shift(&spec, 1) - middle).abs() < 0.6, "{family} {}", shift(&spec, 1));
            assert!((shift(&spec, 2) - top).abs() < 0.6, "{family} {}", shift(&spec, 2));
        }
    }

    // A shop sign whose baseline lies on the edge between two pixels.
    #[test]
    fn baselines_are_kept_in_sixty_fourths() {
        let a = 0.858 * 23.03125;
        assert!(((a * 64_f64).round() - ((23.03125 - a) * 64.).round()) / 128. == 8.25);
        let spec = parse_font("900 23.03px Seoul").unwrap();
        let file = font::primary(&spec).em_box();
        // The face is optional. Without it the list falls back to another.
        if (file.0 - a).abs() < 0.01 {
            assert_eq!(shift(&spec, 1), 8.25);
        }
    }

    #[test]
    fn spaces_are_not_kerned() {
        let w = |s| measure("100px Arial", s, 0, 0, 0.).unwrap()[0];
        assert!((w("L =") - w("L") - w(" ") - w("=")).abs() < 0.01);
        assert!(w("AV") < w("A") + w("V") - 5.);
    }
}
