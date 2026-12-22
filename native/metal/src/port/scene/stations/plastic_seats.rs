//! `src/scene/stations/plastic-seats.ts`.
use crate::geom::Geometry;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, PI};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

// Moulded plastic seats in rings around island columns of lines 3 and 4.
// Colours were read from the photographs listed in
// docs/seoul-line34-platforms.md. Sizes and the choice of columns are
// estimates.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row<'a> {
    #[serde(borrow)]
    route: &'a str,
    ids: Vec<&'a str>,
    ring: Option<Vec<&'a str>>,
    plinth: Option<&'a str>,
    top: Option<&'a str>,
    #[serde(default)]
    bands: Vec<(f64, f64, &'a str)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Seats {
    /// Colours in order. An empty ring is a bare plinth to sit on.
    pub ring: Option<Vec<u32>>,
    pub plinth: u32,
    pub top: u32,
    /// Painted or tiled hoops: height above the platform, depth, colour.
    pub bands: Vec<(f64, f64, u32)>,
}
type Known = HashMap<(&'static str, &'static str), Seats>;
static KNOWN: LazyLock<Known> = LazyLock::new(|| {
    let rows: Vec<Row<'static>> = serde_json::from_str(include_str!("../../../../../../src/seoul/plastic-seats.json")).unwrap();
    let hex = |s: &str| u32::from_str_radix(&s[1..], 16).unwrap();
    let mut known = HashMap::new();
    for r in rows {
        let seats = Seats {
            ring: r.ring.map(|ring| ring.into_iter().map(hex).collect()),
            plinth: r.plinth.map_or(0x8f9194, hex),
            top: r.top.map_or(0x8f9194, hex),
            bands: r.bands.iter().map(|&(y, h, c)| (y, h, hex(c))).collect(),
        };
        known.extend(r.ids.into_iter().map(|id| ((r.route, id), seats.clone())));
    }
    known
});
pub fn plastic_seats(route: &str, id: &str) -> Option<&'static Seats> {
    KNOWN.iter().find(|((r, i), _)| *r == route && *i == id).map(|(_, seats)| seats)
}

/// Bucket shell facing +z with its pan at y=0, about 0.43 m wide.
static SHELL: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let side = [[-0.235, 0.41], [-0.2, 0.25], [-0.145, 0.08], [-0.05, 0.005], [0.12, 0.02], [0.21, -0.02]];
    let mut at = vec![];
    let mut index = vec![];
    for (n, [z, y]) in side.into_iter().enumerate() {
        for u in [-1., -0.55, 0.55, 1.] {
            // The rim is rolled forward on the back and upward on the pan.
            let rim = if js::abs(u) == 1. { 1. } else { 0. };
            let back = if n < 3 { 1. } else { 0. };
            let half = [0.17, 0.215, 0.215, 0.215, 0.215, 0.19][n];
            at.extend([u * half, y + rim * (1. - back) * 0.045, z + rim * back * 0.05]);
        }
    }
    for n in 0..side.len() - 1 {
        for a in n * 4..n * 4 + 3 {
            index.extend([a, a + 4, a + 1, a + 1, a + 4, a + 5]);
        }
    }
    let uv = vec![0.; at.len() / 3 * 2];
    Arc::new(Geometry::from_lists(&index, &at, None, Some(&uv), None).compute_vertex_normals().bound())
});

pub fn ring_radius(column: f64) -> f64 {
    column + 0.56
}
/// Round plinth with a steel rim around a column of the given radius.
pub fn ring_seats(b: &Batch, seats: &Seats, ring: &[u32], d: f64, x: f64, f: f64, column: f64) {
    let r = ring_radius(column);
    let bare = ring.is_empty();
    b.pole(Mat::BASE, d, x, f + 0.13, r - 0.1, 0.26, seats.plinth);
    b.pole(Mat::STEEL, d, x, f + 0.285, r, 0.05, if bare { seats.top } else { 0xa9adae });
    b.pole(if bare { Mat::STEEL } else { Mat::BASE }, d, x, f + 0.314, r - 0.05, 0.012, seats.top);
    if bare {
        return;
    }
    let n = 8;
    let q = column + 0.3;
    for i in 0..n {
        let t = 2. * PI * (i as f64 + 0.5) / n as f64;
        let (d, x) = (d + q * js::cos(t), x + q * js::sin(t));
        b.place_r(&SHELL, Mat::PAINT, d, x, f + 0.4, 1., 1., 1., ring[i % ring.len()], -t, 0., 0.);
        b.box_(Mat::STEEL, d, x, f + 0.355, 0.09, 0.08, 0.09, 0x4c4f52);
    }
}
