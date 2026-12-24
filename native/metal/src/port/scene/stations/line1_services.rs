//! src/scene/stations/line1-services.ts
//!
//! Line 1 platforms without a finished ceiling: pipes and conduits run along
//! the dark slab between the lights and the beams. Which kinds each station has
//! is read from photographs, their spacing and diameters are estimates.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, ProfilePoint};
use crate::scene::open_station::Apron;

/// Distance from the back of the platform, or from the middle of an island; radius; colour.
type Run = (f64, f64, u32);
struct Plan {
    runs: &'static [Run],
    /// Ventilation grilles between the conduits.
    grille: Option<f64>,
}
const GREY: u32 = 0x8d8f8c;
const PALE: u32 = 0xa9a89f;
const RED: u32 = 0x9c3b38;
fn plan_of(line: &str, code: &str) -> Option<Plan> {
    if !line.starts_with("K1") {
        return None;
    }
    let (runs, grille): (&[Run], _) = match code {
        "124" => (
            &[
                (0.62, 0.05, GREY),
                (0.86, 0.028, GREY),
                (1.02, 0.028, GREY),
                (1.5, 0.052, RED),
                (1.86, 0.028, PALE),
                (2.02, 0.028, PALE),
                (2.45, 0.075, GREY),
            ],
            None,
        ),
        "125" => (
            &[(0.5, 0.03, GREY), (0.66, 0.03, GREY), (1.75, 0.155, 0x7e8182), (2.15, 0.03, GREY), (2.3, 0.03, GREY), (2.75, 0.045, PALE)],
            None,
        ),
        "130" => (&[(0.36, 0.055, RED), (1.55, 0.03, GREY), (1.7, 0.03, GREY), (1.98, 0.06, PALE), (2.5, 0.045, GREY)], Some(2.28)),
        "131" => (
            &[
                (0.55, 0.05, GREY),
                (0.72, 0.028, PALE),
                (0.86, 0.028, PALE),
                (1.42, 0.045, GREY),
                (1.6, 0.028, PALE),
                (1.74, 0.028, PALE),
                (1.9, 0.06, GREY),
                (2.72, 0.028, PALE),
                (2.86, 0.028, PALE),
            ],
            Some(2.3),
        ),
        "133" => (&[(1.3, 0.03, GREY), (1.46, 0.03, GREY), (2., 0.07, PALE), (2.7, 0.07, PALE), (3.1, 0.03, GREY)], None),
        _ => return None,
    };
    Some(Plan { runs, grille })
}
/// The slab of these stations is bare, so it has no panel joints.
pub fn bare_slab(line: &str, code: &str) -> bool {
    plan_of(line, code).is_some()
}
/// Pipes under the slab at y, broken where `lengths` leaves room for stairs.
pub fn slab_services(b: &Batch, code: &str, aprons: &[Apron], y: f64, lengths: &dyn Fn(f64, f64) -> Vec<[f64; 2]>) {
    let Some(plan) = plan_of(&b.course.line.code, code) else { return };
    for &Apron { left, right, fence } in aprons {
        let mid = (left + right) / 2.;
        let sides: &[f64] = if fence != 0. { &[-fence] } else { &[-1., 1.] };
        let back = if fence != 0. { if fence < 0. { left } else { right } } else { mid };
        // Stay clear of the header over the doors.
        let limit = (if fence != 0. { right - left } else { (right - left) / 2. }) - 0.62;
        for &s in sides {
            for &(at, r, color) in plan.runs {
                if at + r > limit {
                    continue;
                }
                let x = back + s * at;
                let h = y + 0.035 - r;
                let whole =
                    [P(x - r, h + r * 0.5), P(x - r * 0.72, h - r * 0.7), P(x, h - r), P(x + r * 0.72, h - r * 0.7), P(x + r, h + r * 0.5)];
                let slim = [whole[0], whole[2], whole[4]];
                let under: &[ProfilePoint] = if r < 0.035 { &slim } else { &whole };
                for [u, v] in lengths(x - r, x + r) {
                    b.sweep(Mat::PAINT, u, v, under, color, 1., 8.);
                }
            }
            if let Some(grille) = plan.grille.filter(|&g| g < limit) {
                for [u, v] in lengths(back + s * grille - 0.3, back + s * grille + 0.3) {
                    for d in js::upto(u + 4.2, v - 1., 11.2) {
                        b.box_(Mat::BASE, d, back + s * grille, y + 0.01, 0.9, 0.07, 0.42, 0x9b978b);
                        b.box_(Mat::RUBBER, d, back + s * grille, y - 0.027, 0.8, 0.008, 0.33, 0x4a4844);
                    }
                }
            }
        }
    }
}
