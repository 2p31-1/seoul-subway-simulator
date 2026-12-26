//! The hall of Line 4 at Dongjak under the platforms (30209, 32354, 32355, 39237,
//! 39239, 53811, 54015): white tiles with two dark blue or two yellow courses,
//! lockers, machines, a shop and a wall painted in the colours of a rainbow. The
//! room, its gates, the white tiled columns and the yellow courses beside the
//! stairs come from the shared parts. The kit is that of k1n_survey.rs. Which wall
//! a thing stands at, places and sizes are estimates. Words and pictures are our
//! own. Where exit 1 leaves the hall is not known, so it is not drawn.
use super::k1n_survey::{Face, Room as Walls, Spot};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;

fn ours(route: &str, id: &str) -> bool {
    !WEB_LOOK && route.starts_with("K4") && id == "431"
}
/// Whether the hall has tiled walls where others under the tracks have windows.
pub fn walled(route: &str, id: &str) -> bool {
    ours(route, id)
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(&b.course.line.code, id) || upper.hall.windows.is_some() {
        return;
    }
    // 32355, 39239 in blue; 39237, 54015 in yellow.
    courses(b, upper, 0, 0x27355f);
    courses(b, upper, 1, 0xd9b13c);
    let mut walls = Walls::new(b, upper);
    // 53811.
    if let Some(s) = walls.slot(Face::Right, 2.7, 3.2) {
        s.shop(3.2, "#e8efec", "편의점", 0xc3c8ca);
    }
    // 39237.
    if let Some(s) = walls.slot(Face::Left, 12.8, 1.8) {
        parcels(&s);
    }
    // 39239.
    walls.vending(Face::Left, 14.6, &[0x2444a8]);
    // 32354: two grey doors past the gates.
    for (face, text) in [(Face::Left, "직원 전용"), (Face::Right, "화장실")] {
        if let Some(s) = walls.slot(face, -7.6, 1.2) {
            s.doorway(0x8f9596, text);
        }
    }
    // 39239, 30209.
    if let Some(s) = walls.slot(Face::End, 0., 3.4) {
        rainbow(&s, 3.4, walls.top - walls.y);
    }
    // 54015: at the side of a column that looks to the gates.
    let hall = upper.hall;
    let near = upper.posts.iter().filter(|p| p[0] > hall.gate + 3. && p[0] < hall.z - 3.);
    if let Some(&[d, x, r, _]) = near.min_by(|p, q| (p[0], p[1]).partial_cmp(&(q[0], q[1])).unwrap()) {
        let s = Spot { b, y: hall.y, face: Face::End, at: x, line: d - r };
        s.cabinet(0x1f5fc4, "#1d3f8a", "현금 인출기");
    }
}
/// Two courses of coloured tiles along one of the walls.
fn courses(b: &Batch, upper: &Upper, side: usize, tone: u32) {
    const STEP: f64 = 0.5;
    let hall = upper.hall;
    let x = if side == 0 { hall.left + 0.01 } else { hall.right - 0.01 };
    let n = js::floor((hall.z - hall.a) / STEP);
    for i in js::range(0., n) {
        let (u, v) = (hall.a + i * STEP, hall.a + (i + 1.) * STEP);
        // The shops of the plan are let into the wall.
        if (upper.bare)((u + v) / 2., STEP / 2., side) {
            for low in [0.5, 1.12] {
                b.sweep(Mat::BASE, u, v, &[P(x, hall.y + low), P(x, hall.y + low + 0.24)], tone, 1., 3.2);
            }
        }
    }
}
/// Pale parcel lockers of three sizes round a screen (39237).
fn parcels(s: &Spot) {
    const PALE: u32 = 0xd3e0e8;
    s.block(Mat::PAINT, [0., 0.95, 0.], [1.78, 1.9, 0.52], 0x2a3a5c);
    for col in 0..4 {
        let u = (f64::from(col) - 1.5) * 0.43;
        for (low, high) in [(0.08, 0.62), (0.64, 1.06), (1.08, 1.46), (1.48, 1.86)] {
            if col == 1 && low == 1.08 {
                continue;
            }
            s.block(Mat::PAINT, [u, (low + high) / 2., 0.52], [0.41, high - low - 0.015, 0.02], PALE);
            s.block(Mat::RUBBER, [u + 0.15, (low + high) / 2., 0.54], [0.04, 0.08, 0.012], 0x3a4048);
        }
    }
    s.block(Mat::PAINT, [-0.215, 1.27, 0.52], [0.41, 0.37, 0.02], 0x23262e);
    s.block(Mat::LIGHT, [-0.215, 1.3, 0.54], [0.26, 0.18, 0.01], 0x7fb0dc);
}
/// White bricks over stripes in the order of a rainbow.
fn rainbow(s: &Spot, wide: f64, top: f64) {
    s.block(Mat::PAINT, [0., top / 2., 0.], [wide, top - 0.02, 0.04], 0xeeeeea);
    for i in 0..12 {
        s.block(Mat::PAINT, [0., 1.1 + f64::from(i) * 0.14, 0.04], [wide, 0.008, 0.002], 0xcfd0cc);
    }
    for (i, tone) in [0xc0443a, 0xd9803a, 0xdcb845, 0x4f9a6a, 0x3f6fb4, 0x2a3a6a].into_iter().enumerate() {
        s.block(Mat::PAINT, [0., 0.2 + i as f64 * 0.13, 0.04], [wide, 0.13, 0.004], tone);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dongjak_is_walled() {
        assert!(walled("K4", "431") && walled("K4S", "431") && !walled("K4", "409") && !walled("K9", "431"));
    }
}
