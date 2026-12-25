//! src/scene/stations/sinchon.ts
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::way::gap_at;

const WALL_PANEL: Mat = mat("wall-panel");

/// Sinchon on the Seoul Station branch lies in a cutting roofed over by the
/// station building: white tiled walls outside the tracks, a dark void above
/// them and a panelled ceiling hung over the island. Photographs are listed in
/// docs/seoul-station-survey.md. Heights are read off the screen doors.
pub fn sinchon_hall(route: &str, id: &str) -> bool {
    route == "KcS" && id == "P314"
}
/// Underside of the hung ceiling.
pub const SINCHON_CEILING: f64 = 5.95;
const ROOF: f64 = 8.7;
const WALL: f64 = 3.5;
pub fn sinchon_station(b: &Batch, st: &Platform, aprons: &[Apron], a: f64, z: f64, f: f64, access: f64) {
    let c = &b.course;
    let centre = |d: f64| gap_at(c, d) / 2.;
    let half = gap_at(c, st.d) / 2. + WALL;
    for s in [-1., 1.] {
        let q = s * half;
        b.sweep_with(
            WALL_PANEL,
            a,
            z,
            &[P3(q, -0.6, 0.8), P3(q, 1.4, 1.15), P3(q, 5.1, 0.95)],
            0xe4e5e2,
            1.2,
            3.2,
            Sweep { shift: Some(&centre), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::BASE,
            a,
            z,
            &[P3(q, 5.1, 0.5), P3(q, ROOF, 0.35)],
            0x4a4d4f,
            2.,
            3.2,
            Sweep { shift: Some(&centre), ..Sweep::default() },
        );
        // Bright soffit seen where the hall meets the open cutting.
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P(q - s * 0.02, ROOF + 0.35), P(q + s * 0.35, ROOF + 0.35), P(q + s * 0.35, -0.6)],
            0xb2b2ad,
            2.,
            3.2,
            Sweep { shift: Some(&centre), ..Sweep::default() },
        );
    }
    // The hall of the app stands through this roof (gyeongui_rooms.rs).
    let roofs = super::gyeongui_rooms::low_roof(c, st, a, z);
    for &[a, z] in &roofs {
        b.sweep_with(Mat::BASE, a, z, &[P3(-half, ROOF, 0.35), P3(half, ROOF, 0.35)], 0x3d4042, 2., 3.2, Sweep { shift: Some(&centre), ..Sweep::default() });
    }
    for &[a, z] in &roofs {
        b.sweep_with(Mat::CEMENT, a, z, &[P(-half - 0.35, ROOF + 0.35), P(half + 0.35, ROOF + 0.35)], 0xa9a9a4, 2., 3.2, Sweep { shift: Some(&centre), ..Sweep::default() });
    }
    let n = js::ceil((z - a) / 8.);
    let step = (z - a) / n;
    for i in js::range_to(0., n) {
        let d = js::min(z - 0.2, js::max(a + 0.2, a + i * step));
        if !super::gyeongui_rooms::under_hall(c, st, d) {
            b.box_(Mat::BASE, d, centre(d), ROOF - 0.35, 2. * half, 0.7, 0.4, 0x35383a);
        }
    }
    for end in [a, z] {
        b.box_(Mat::CEMENT, end, centre(end), ROOF - 0.1, 2. * half + 0.7, 0.95, 0.3, 0xb2b2ad);
    }
    for &Apron { left, right, .. } in aprons {
        let mid = (left + right) / 2.;
        let w = (right - left) / 2. - 0.35;
        let y = SINCHON_CEILING;
        let shape = [P3(mid - w - 0.35, y + 0.3, 0.8), P3(mid - w, y, 1.25), P3(mid + w, y, 1.25), P3(mid + w + 0.35, y + 0.3, 0.8)];
        // The bay over the stairs stays open to the concourse.
        let spans = [[a, access - 6.], [access + 6., z]];
        for &[u, v] in &spans {
            b.sweep(Mat::BASE, u, v, &shape, 0xdedbd2, 2., 3.2);
        }
        // Panel joints, 0.6 m apart in both directions.
        let rows = js::round(2. * w / 0.6);
        for i in js::range(1., rows) {
            let x = mid - w + 2. * w * i / rows;
            for &[u, v] in &spans {
                b.sweep(Mat::BASE, u, v, &[P(x - 0.012, y - 0.006), P(x + 0.012, y - 0.006)], 0x8d8b84, 1., 3.2);
            }
        }
        for d in js::upto(a + 0.6, z, 0.6) {
            if js::abs(d - access) > 6. {
                b.sweep(Mat::BASE, d - 0.012, d + 0.012, &[P(mid - w, y - 0.005), P(mid + w, y - 0.005)], 0x8d8b84, 1., 3.2);
            }
        }
        // Light rails on hangers over both edges.
        for s in [-1., 1.] {
            let x = mid + s * (w - 0.35);
            let h = f + 3.05;
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(x - 0.06, h + 0.03), P(x - 0.06, h + 0.12), P(x + 0.06, h + 0.12), P(x + 0.06, h + 0.03)],
                0x777b7d,
                1.,
                3.2,
            );
            for i in js::range_to(0., n) {
                let d = js::min(z - 0.3, a + 0.3 + i * step);
                b.box_(Mat::STEEL, d, x, (h + 0.12 + y) / 2., 0.045, y - h - 0.12, 0.045, 0x8a8d8e);
                if i < n {
                    for k in [0.17, 0.5, 0.83] {
                        b.box_(Mat::LAMP, a + (i + k) * step, x, h, 0.13, 0.06, 1.5, 0xe9eff4);
                    }
                }
            }
        }
    }
}
