//! Drawings made of basic shapes, styled like the rest of the page.
use super::{
    dom::{Dom, Element, Id},
    page::Box4,
    style::{Style, SvgPaint},
};
use crate::canvas::{
    color::Color,
    ffi::{Matrix, Rect},
    surface::{Ellipse, Path},
};
use std::rc::Rc;

#[derive(Clone)]
pub struct Shape {
    pub path: Rc<Path>,
    pub fill: Option<Color>,
    /// Colour, width, cap, join and dash pattern with its offset.
    pub stroke: Option<(Color, f64, i32, i32, Vec<f64>, f64)>,
}

fn numbers(s: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if !(b[i].is_ascii_digit() || matches!(b[i], b'-' | b'+' | b'.')) {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        let mut dot = b[start] == b'.';
        while i < b.len() {
            match b[i] {
                b'0'..=b'9' => (),
                b'.' if !dot => dot = true,
                b'e' | b'E' => {
                    if matches!(b.get(i + 1), Some(b'-' | b'+')) {
                        i += 1;
                    }
                }
                _ => break,
            }
            i += 1;
        }
        if let Ok(v) = s[start..i].parse() {
            out.push(v);
        }
    }
    out
}

/// The `d` attribute. Arc flags may be written without separators.
pub fn path(d: &str) -> Path {
    let mut p = Path::default();
    let one = Matrix::ONE;
    let (mut x, mut y) = (0f64, 0f64);
    let (mut sx, mut sy) = (0f64, 0f64);
    let mut control: Option<(f64, f64, bool)> = None;
    let mut rest = d;
    while let Some(at) = rest.find(|c: char| c.is_ascii_alphabetic()) {
        let op = rest.as_bytes()[at] as char;
        rest = &rest[at + 1..];
        let end = rest
            .find(|c: char| c.is_ascii_alphabetic() && c != 'e' && c != 'E')
            .unwrap_or(rest.len());
        let text = &rest[..end];
        rest = &rest[end..];
        let rel = op.is_ascii_lowercase();
        let args = if op.eq_ignore_ascii_case(&'a') { arcs(text) } else { numbers(text) };
        let n = match op.to_ascii_uppercase() {
            'M' | 'L' | 'T' => 2,
            'H' | 'V' => 1,
            'C' => 6,
            'S' | 'Q' => 4,
            'A' => 7,
            'Z' => {
                p.close();
                (x, y) = (sx, sy);
                control = None;
                continue;
            }
            _ => continue,
        };
        for (k, a) in args.chunks_exact(n).enumerate() {
            let (ox, oy) = if rel { (x, y) } else { (0., 0.) };
            let before = control.take();
            match op.to_ascii_uppercase() {
                'M' if k == 0 => {
                    (x, y) = (ox + a[0], oy + a[1]);
                    (sx, sy) = (x, y);
                    p.move_to(one, x, y);
                }
                'M' | 'L' => {
                    (x, y) = (ox + a[0], oy + a[1]);
                    p.line_to(one, x, y);
                }
                'H' => {
                    x = ox + a[0];
                    p.line_to(one, x, y);
                }
                'V' => {
                    y = oy + a[0];
                    p.line_to(one, x, y);
                }
                'C' => {
                    p.curve_to(one, [ox + a[0], oy + a[1], ox + a[2], oy + a[3], ox + a[4], oy + a[5]]);
                    control = Some((ox + a[2], oy + a[3], true));
                    (x, y) = (ox + a[4], oy + a[5]);
                }
                'S' => {
                    let (cx, cy) = match before {
                        Some((cx, cy, true)) => (2. * x - cx, 2. * y - cy),
                        _ => (x, y),
                    };
                    p.curve_to(one, [cx, cy, ox + a[0], oy + a[1], ox + a[2], oy + a[3]]);
                    control = Some((ox + a[0], oy + a[1], true));
                    (x, y) = (ox + a[2], oy + a[3]);
                }
                'Q' => {
                    p.quad_to(one, [ox + a[0], oy + a[1], ox + a[2], oy + a[3]]);
                    control = Some((ox + a[0], oy + a[1], false));
                    (x, y) = (ox + a[2], oy + a[3]);
                }
                'T' => {
                    let (cx, cy) = match before {
                        Some((cx, cy, false)) => (2. * x - cx, 2. * y - cy),
                        _ => (x, y),
                    };
                    (x, y) = (ox + a[0], oy + a[1]);
                    p.quad_to(one, [cx, cy, x, y]);
                    control = Some((cx, cy, false));
                }
                'A' => {
                    let to = (ox + a[5], oy + a[6]);
                    arc(&mut p, (x, y), to, a);
                    (x, y) = to;
                }
                _ => unreachable!(),
            }
        }
    }
    p
}
fn arcs(s: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut rest = s.trim_start_matches([' ', ',']);
    while !rest.is_empty() {
        if matches!(out.len() % 7, 3 | 4) {
            out.push(if rest.starts_with('1') { 1. } else { 0. });
            rest = &rest[1..];
        } else {
            let skip = usize::from(rest.starts_with(['-', '+']));
            let mut dot = false;
            let end = rest[skip..]
                .find(|c: char| {
                    if c == '.' {
                        std::mem::replace(&mut dot, true)
                    } else {
                        !c.is_ascii_digit()
                    }
                })
                .map_or(rest.len(), |i| i + skip);
            let Ok(v) = rest[..end].parse() else { break };
            out.push(v);
            rest = &rest[end..];
        }
        rest = rest.trim_start_matches([' ', ',', '\n']);
    }
    out
}
/// Endpoint to centre parametrisation of the SVG specification.
fn arc(p: &mut Path, (x1, y1): (f64, f64), (x2, y2): (f64, f64), a: &[f64]) {
    let (mut rx, mut ry) = (a[0].abs(), a[1].abs());
    if rx == 0. || ry == 0. || (x1, y1) == (x2, y2) {
        return p.line_to(Matrix::ONE, x2, y2);
    }
    let turn = a[2].to_radians();
    let (s, c) = turn.sin_cos();
    let (dx, dy) = ((x1 - x2) / 2., (y1 - y2) / 2.);
    let (u, v) = (c * dx + s * dy, -s * dx + c * dy);
    let k = (u / rx).powi(2) + (v / ry).powi(2);
    if k > 1. {
        rx *= k.sqrt();
        ry *= k.sqrt();
    }
    let top = (rx * ry).powi(2) - (rx * v).powi(2) - (ry * u).powi(2);
    let q = (top.max(0.) / ((rx * v).powi(2) + (ry * u).powi(2))).sqrt();
    let q = if (a[3] != 0.) == (a[4] != 0.) { -q } else { q };
    let (cu, cv) = (q * rx * v / ry, -q * ry * u / rx);
    let cx = c * cu - s * cv + (x1 + x2) / 2.;
    let cy = s * cu + c * cv + (y1 + y2) / 2.;
    let from = ((v - cv) / ry).atan2((u - cu) / rx);
    let to = ((-v - cv) / ry).atan2((-u - cu) / rx);
    p.ellipse(
        Matrix::ONE,
        Ellipse { x: cx, y: cy, rx, ry, turn, from, to, ccw: a[4] == 0. },
    );
}

fn outline(e: &Element) -> Option<Path> {
    let n = |k: &str| e.attr(k).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.);
    let mut p = Path::default();
    let one = Matrix::ONE;
    match &*e.tag {
        "path" => return Some(path(e.attr("d")?)),
        "line" => {
            p.move_to(one, n("x1"), n("y1"));
            p.line_to(one, n("x2"), n("y2"));
        }
        "circle" | "ellipse" => {
            let (rx, ry) = if &*e.tag == "circle" { (n("r"), n("r")) } else { (n("rx"), n("ry")) };
            let e = Ellipse { x: n("cx"), y: n("cy"), rx, ry, turn: 0., from: 0., to: std::f64::consts::TAU, ccw: false };
            p.ellipse(one, e);
            p.close();
        }
        "rect" => {
            let rx = e.attr("rx").or(e.attr("ry")).and_then(|v| v.parse().ok()).unwrap_or(0.);
            let ry = e.attr("ry").and_then(|v| v.parse().ok()).unwrap_or(rx);
            let r = Rect { x: n("x"), y: n("y"), w: n("width"), h: n("height") };
            p.round_rect(one, r, [[rx, ry]; 4]);
        }
        "polyline" | "polygon" => {
            for (i, v) in numbers(e.attr("points")?).chunks_exact(2).enumerate() {
                if i == 0 {
                    p.move_to(one, v[0], v[1]);
                } else {
                    p.line_to(one, v[0], v[1]);
                }
            }
            if &*e.tag == "polygon" {
                p.close();
            }
        }
        _ => return None,
    }
    Some(p)
}

/// Length of an outline whose author declared a `pathLength`.
fn length(d: &str) -> f64 {
    // Only arcs use this: sample the path through its own flattening.
    let args: Vec<f64> = d.find(['A', 'a']).map(|i| arcs(&d[i + 1..])).unwrap_or_default();
    let start = numbers(&d[..d.find(['A', 'a']).unwrap_or(0)]);
    let (Some(a), [x1, y1]) = (args.get(..7), &start[..]) else {
        return 1.;
    };
    let (r, dx, dy) = (a[0], a[5] - x1, a[6] - y1);
    let chord = dx.hypot(dy).min(2. * r);
    let angle = 2. * (chord / 2. / r).asin();
    r * if a[3] != 0. { std::f64::consts::TAU - angle } else { angle }
}

/// Shapes of a drawing with the transform from its units to the box.
pub fn shapes(dom: &Dom, id: Id, style: &dyn Fn(Id) -> Option<Rc<Style>>, content: Box4) -> (Matrix, Vec<Shape>) {
    let view: Vec<f64> = dom.attr(id, "viewBox").map(numbers).unwrap_or_default();
    let [x, y, w, h] = content.map(f64::from);
    let m = match view[..] {
        [vx, vy, vw, vh] if vw > 0. && vh > 0. => {
            let k = (w / vw).min(h / vh);
            Matrix::new(k, 0., 0., k, x + (w - vw * k) / 2. - vx * k, y + (h - vh * k) / 2. - vy * k)
        }
        _ => Matrix::translate(x, y),
    };
    let mut out = Vec::new();
    collect(dom, id, style, 1., &mut out);
    (m, out)
}
fn collect(dom: &Dom, id: Id, style: &dyn Fn(Id) -> Option<Rc<Style>>, opacity: f32, out: &mut Vec<Shape>) {
    for c in dom.elements(id) {
        let (Some(s), Some(e)) = (style(c), dom.as_element(c)) else {
            continue;
        };
        if s.display == super::style::Display::None {
            continue;
        }
        let opacity = opacity * s.opacity;
        if let Some(path) = outline(e) {
            let t = &s.text;
            let paint = |p: &SvgPaint| match p {
                SvgPaint::None => None,
                SvgPaint::Current => Some(t.color.alpha(opacity)),
                SvgPaint::Color(c) => Some(c.alpha(opacity)),
            };
            let unit = match e.attr("pathLength").and_then(|v| v.parse::<f64>().ok()) {
                Some(n) => length(e.attr("d").unwrap_or("")) / n,
                None => 1.,
            };
            let mut dash: Vec<f64> = s.dash.iter().map(|&v| f64::from(v) * unit).collect();
            if dash.len() % 2 == 1 {
                dash.extend(dash.clone());
            }
            out.push(Shape {
                path: Rc::new(path),
                fill: paint(&t.fill),
                stroke: paint(&t.stroke).map(|c| {
                    (c, f64::from(t.stroke_width), t.stroke_cap, t.stroke_join, dash, f64::from(s.dash_offset) * unit)
                }),
            });
        }
        collect(dom, c, style, opacity, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_syntax_of_the_icons() {
        let b = path("M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8").bounds();
        assert!((b.x - 3.).abs() < 0.01 && (b.w - 18.).abs() < 0.02 && (b.h - 18.).abs() < 0.05, "{b:?}");
        let b = path("M2 2h4v.5l-1-.5zm10 0q2 4 4 0t4 0").bounds();
        assert!((b.x, b.w) == (2., 18.), "{b:?}");
        assert_eq!(arcs("10 10 0 0110 10"), [10., 10., 0., 0., 1., 10., 10.]);
        // The speed dial: 220.34 degrees on a 69 unit circle.
        let d = length("M 17,102 A 69,69 0 1 1 147,102");
        assert!((d - 69. * 219.2f64.to_radians()).abs() < 1., "{d}");
    }
}
