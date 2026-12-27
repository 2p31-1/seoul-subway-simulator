//! `src/scene/stations/idle-edge.ts`.
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::open_concrete;
use crate::scene::way::{gap_at, siding_at};

// Sanbon, Sangnoksu and Singil Oncheon have two islands and four roads.
// Trains stop at the inner pair, behind screen doors. The outer edges keep
// the steel railings that stood there before, with openings at the doors.
// Photographs in docs/seoul-line34-platforms.md. Sizes are estimates.
pub fn middle_pair(route: &str, st: &Platform) -> bool {
    st.siding.as_deref() == Some("inner") && route == "K4"
}
/// Suin-Bundang trains call at the outer faces of Hanyang University at
/// Ansan, and both faces are screened at Ansan.
pub fn idle_outer(route: &str, st: &Platform) -> bool {
    middle_pair(route, st) && !matches!(&*st.stop.code, "449" | "453")
}

/// The railed outer edge of the island between two edges, -1 for the left and 1
/// for the right, or 0. No board points there (#6693, #6698, #4581).
pub fn shut_way(c: &Course, st: &Platform, left: f64, right: f64) -> f64 {
    if WEB_LOOK || !idle_outer(&c.line.code, st) { 0. } else { js::sign((left + right - gap_at(c, st.d)) / 2.) }
}

#[allow(clippy::too_many_arguments)]
pub fn idle_edge(b: &Batch, doors: &[f64], edge: f64, s: f64, f: f64, width: f64, a: f64, z: f64) {
    b.sweep(open_concrete::tactile(b, Mat::BUMPS, true), a, z, &[P(edge + s * 0.4, f + 0.0105), P(edge + s * 0.7, f + 0.0105)], 0xffffff, 0.304, 2.);
    b.sweep(Mat::PAINT, a, z, &[P(edge + s * 0.27, f + 0.012), P(edge + s * 0.31, f + 0.012)], 0xb9babc, 1., 3.2);
    door_rails(b, doors, edge + s * 0.92, f, width, a, z);
}
/// Bent tube frames along an edge without screen doors, open at every door.
pub fn door_rails(b: &Batch, doors: &[f64], x: f64, f: f64, width: f64, a: f64, z: f64) {
    let pipe = 0xa9afb2;
    let mut from = a + 0.4;
    for &d in doors.iter().chain([&(z + width)]) {
        let to = js::min(z - 0.4, d - width / 2. - 0.12);
        if to - from > 1. {
            // A bent tube frame with thin uprights.
            let l = to - from;
            let mid = (from + to) / 2.;
            let n = js::max(2., js::round(l / 0.3));
            for (h, short) in [(1.12, 0.16), (0.22, 0.04)] {
                b.box_(Mat::STEEL, mid, x, f + h, 0.05, 0.05, l - short, pipe);
            }
            for o in [-1., 1.] {
                b.box_(Mat::STEEL, mid + o * (l / 2. - 0.025), x, f + 0.52, 0.05, 1.04, 0.05, pipe);
                let (low, high) = (b.coord(mid + o * (l / 2. - 0.025), x, f + 1.03), b.coord(mid + o * (l / 2. - 0.11), x, f + 1.12));
                b.rod(Mat::STEEL, low, high, 0.05, pipe, 0.);
            }
            for i in js::range(1., n) {
                b.box_(Mat::STEEL, from + l * i / n, x, f + 0.67, 0.018, 0.88, 0.018, pipe);
            }
        }
        from = d + width / 2. + 0.12;
    }
}

/// Ballast that fills the ground between the pairs of roads, out to the
/// points where the outer roads leave the running lines. The gravel texture
/// is brown, so a blue tint brings it to the grey of the track bed.
pub fn idle_fill(b: &Batch, st: &Platform) {
    let c = &*b.course;
    let far = st.half + 168.;
    let (inner, outer) = (2.3, 2.1);
    let width = |d: f64| js::max(0., -siding_at(c, d) - inner - outer) / 10.;
    let line = [0., 1., 2., 3., 4., 5.].map(|i| P(2. * i, -0.43));
    for (u, v) in [(st.d - far, st.d - st.half + 0.2), (st.d + st.half - 0.2, st.d + far)] {
        let left = |d: f64| siding_at(c, d) + outer;
        let right = |d: f64| gap_at(c, d) + inner;
        for shift in [&left as &dyn Fn(f64) -> f64, &right] {
            b.sweep_with(Mat::STONE, u, v, &line, 0xa2b5d8, 1.7, 6., Sweep { shift: Some(shift), stretch: Some(&width), ..Default::default() });
        }
    }
}
