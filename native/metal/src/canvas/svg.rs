//! Path data of SVG, which Path2D accepts too.
use super::{
    ffi::Matrix,
    surface::{Ellipse, Path},
};

pub fn numbers(s: &str) -> Vec<f64> {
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
pub fn arcs(s: &str) -> Vec<f64> {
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
