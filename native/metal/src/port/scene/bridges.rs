//! src/scene/bridges.ts
use crate::course::Course;
use crate::js;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub a: f64,
    pub b: f64,
    pub mid: f64,
    pub truss: bool,
}
pub struct Spans(Vec<Span>);
impl std::ops::Deref for Spans {
    type Target = [Span];
    fn deref(&self) -> &[Span] {
        &self.0
    }
}
/// The water crossings, worked out once per course.
pub fn spans(c: &Course) -> Arc<Spans> {
    c.memo.get(|| Spans(find(c)))
}
fn find(c: &Course) -> Vec<Span> {
    let mut merged: Vec<(f64, f64)> = vec![];
    for &[a, b] in c.track.water.iter().flatten() {
        match merged.last_mut() {
            Some(prev) if a - prev.1 < 112. => prev.1 = b,
            _ => merged.push((a, b)),
        }
    }
    let code = &*c.line.code;
    let span = |(a, b): (f64, f64)| {
        let (length, mid) = (b - a, (a + b) / 2.);
        if c.track.han.is_some() {
            return Span { a, b, mid, truss: false };
        }
        if code == "K7" {
            // The railway continues beyond the river to the tunnel mouth.
            if let Some(station) = c.stations.iter().find(|s| s.stop.name == "자양") {
                let edge = station.d + c.dir * (station.half + 3.);
                let buried = if c.dir == 1. { 1. } else { 0. };
                let portal = c.track.zones.iter().find(|z| c.dir * (z[0] - edge) > 0. && z[1] == buried);
                if let Some(portal) = portal
                    && (portal[0] - edge).abs() < 1800.
                {
                    let (lo, hi) = (js::min(edge, portal[0]), js::max(edge, portal[0]));
                    return Span { a: lo, b: hi, mid: (lo + hi) / 2., truss: false };
                }
            }
        }
        let truss = code == "T" && length > 490.;
        let size = if truss { 1236. } else { length + 0.24 * js::min(170., length) };
        Span { a: mid - size / 2., b: mid + size / 2., mid, truss }
    };
    merged.into_iter().map(span).collect()
}
/// The road turns away before the south portal (OSM 1042090896).
/// The final open curve is estimated from 2:53–3:00 of GjxTana-niU.
pub fn cheongdam_roof_end(c: &Course, a: f64, b: f64) -> f64 {
    (if c.dir == 1. { b } else { a }) - 104. * c.dir
}
pub fn covered_cheongdam(c: &Course, d: f64) -> bool {
    c.line.code == "K7"
        && spans(c).iter().any(|s| s.a <= d && d <= s.b && c.dir * (d - cheongdam_roof_end(c, s.a, s.b)) <= 0.)
}
pub fn on_truss(c: &Course, d: f64) -> bool {
    spans(c).iter().any(|s| s.truss && s.a < d && s.b > d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course};

    #[test]
    fn same_as_web() {
        check("scene/bridges", |_, input| {
            let c = &course(input);
            let mut inside = vec![];
            let mut d = 0.;
            while d < c.length {
                inside.extend([covered_cheongdam(c, d), on_truss(c, d)]);
                d += c.length / 900.;
            }
            Value::object([
                ("spans", spans(c).iter().map(|s| [s.a, s.b, s.mid]).collect::<Vec<_>>().into()),
                ("truss", spans(c).iter().map(|s| s.truss).collect::<Vec<_>>().into()),
                ("inside", inside.into()),
            ])
        });
    }
}
