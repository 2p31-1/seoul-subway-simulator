//! Drawings made of basic shapes, styled like the rest of the page.
use super::{
    dom::{Dom, Element, Id},
    page::Box4,
    style::{Style, SvgPaint},
};
pub use crate::canvas::svg::path;
use crate::canvas::{
    color::Color,
    ffi::{Matrix, Rect},
    surface::{Ellipse, Path},
    svg::{arcs, numbers},
};
use std::rc::Rc;

#[derive(Clone)]
pub struct Shape {
    pub path: Rc<Path>,
    pub fill: Option<Color>,
    /// Colour, width, cap, join and dash pattern with its offset.
    pub stroke: Option<(Color, f64, i32, i32, Vec<f64>, f64)>,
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
