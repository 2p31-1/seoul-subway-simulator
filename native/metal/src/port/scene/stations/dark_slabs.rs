//! src/scene/stations/dark-slabs.ts
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::open_station::Apron;
use crate::scene::turnout::platform_access;

/// Dark 0.6 m slabs strewn over a grey platform, in staggered rows that keep
/// clear of the door pads and the stairs. Pitch and rows follow photographs
/// 18820 (Wangsimni), 27797 and 375 (Soraepogu).
#[allow(clippy::too_many_arguments)]
pub fn dark_slabs(b: &Batch, st: &Platform, aprons: &[Apron], a: f64, z: f64, f: f64, color: u32, pitch: f64) {
    let access = platform_access(&b.course, st);
    for &Apron { left, right, fence } in aprons {
        let edge = if fence > 0. { left } else { right };
        let s = if fence > 0. { 1. } else { -1. };
        let w = right - left;
        // An island has a pair of rows by each edge.
        let rows: Vec<f64> = if fence != 0. {
            [2.1, 3.9].into_iter().filter(|&u| u < w - 0.7).map(|u| edge + s * u).collect()
        } else {
            vec![left + 2.1, left + 3.9, right - 3.9, right - 2.1]
        };
        for (i, &x) in rows.iter().enumerate() {
            for d in js::upto(a + 2. + (i % 2) as f64 * pitch / 2., z - 1., pitch) {
                if js::abs(d - access) > 12. {
                    b.box_(Mat::BASE, d, x, f + 0.003, 0.6, 0.006, 0.6, color);
                }
            }
        }
    }
}
