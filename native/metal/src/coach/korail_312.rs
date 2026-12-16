//! 312x25 Cube. Proportions estimated from the Cheonan and Seokgye passes
//! (docs/photo-audit/korail-side-k1.md, C/D), not fabrication dimensions.
use super::livery::{INOX, VINYL};
use super::{GLOSS, Mesh, Plane, SIDES, TRIM, WHITE, door_centres, side_glass, surround};

const BLUE: u32 = 0x204286;

// Cut both skins to the same aperture. The short end light has the same
// sill as the wide saloon windows; the door pocket takes up the extra width.
pub(super) fn end_window(
    m: &mut Mesh,
    p: Plane,
    inner: Plane,
    x: f32,
    span: f32,
    skin: u32,
    lining: u32,
) {
    let bounds = [x - span * 0.5, x + span * 0.5, 1.93, 2.94];
    let centre = x + x.signum() * 0.08;
    let (w, h, y) = (0.54, 0.916, 2.427);
    for (plane, color) in [(p, skin), (inner, lining)] {
        surround(m, plane, centre, y, w, h, 0., bounds, color);
    }
    side_glass(m, p, centre, y, w, h);
    wordmark(m, p, centre);
}

fn wordmark(m: &mut Mesh, p: Plane, x: f32) {
    // Shear the lettering in the side plane, not the surface normal.
    let badge = Plane {
        o: p.at(x, 1.47, 0.012),
        u: p.u + p.r * 0.19,
        ..p
    };
    badge.text(m, 0., 0., 0., 0.182, "KORAIL", BLUE);
}

pub(super) fn markings(m: &mut Mesh, p: Plane, s: f32, cab: bool) {
    // The destination housing and vertical three-lamp unit sit over the
    // middle window. Do not invent a destination on this shared mesh.
    p.rect(m, 0., 3.143, 0.009, 0.71, 0.195, TRIM);
    p.rect(m, 0., 3.143, 0.012, 0.671, 0.161, GLOSS | 0x212632);
    p.block(m, 0.57, 3.143, 0.015, 0.075, 0.25, 0.03, WHITE);
    for (y, color) in [(3.21, 0x705350), (3.143, 0x952f30), (3.076, 0xb08d35)] {
        p.disc(m, 0.57, y, 0.032, 0.022, GLOSS | color, 8);
    }
    if !cab {
        return;
    }

    let doors = door_centres("K1");
    wordmark(m, p, -s * (doors[0] + doors[1]) * 0.5);
    p.rect(m, s * 8.537, 1.602, 0.018, 0.802, 0.95, INOX | 0xb6b6b2);

    // Wrap the mask around the nose, rising diagonally below the set ID.
    // Keep the vertex order outward on both flanks.
    let rear = s * 9.067;
    let front = s * 9.64;
    let (left, right) = if s > 0. {
        ((rear, 1.756), (front, 1.35))
    } else {
        ((front, 1.35), (rear, 1.756))
    };
    m.quad(
        p.at(left.0, left.1, 0.005),
        p.at(right.0, right.1, 0.005),
        p.at(right.0, 3.345, 0.005),
        p.at(left.0, 3.345, 0.005),
        0x074ca8,
    );
    p.text(m, s * 9.35, 1.985, 0.014, 0.213, "25", WHITE);
}

// These are separate from the reusable cab/motor/trailer shells. The caller
// supplies the car identity and decides whether a position is known at all.
pub(super) fn numbers(m: &mut Mesh, p: Plane, s: f32, _cab: bool, number: &str) {
    p.text(m, 0., 1.387, 0.012, 0.108, number, 0x282b30);
    let doors = door_centres("K1");
    for end in SIDES {
        let x = s * end * (-doors[0] - 0.869);
        p.rect(m, x, 3.078, 0.009, 0.389, 0.146, BLUE);
        p.rect(m, x, 3.078, 0.012, 0.376, 0.132, WHITE);
        p.text(m, x, 3.078, 0.015, 0.078, number, BLUE);
    }
}

pub(super) fn position(m: &mut Mesh, p: Plane, s: f32, cab: bool, position: usize) {
    let label = (position + 1).to_string();
    for end in SIDES {
        let offset = if cab && end > 0. { 0.79 } else { 0.81 };
        let x = s * end * (-door_centres("K1")[0] + offset);
        p.rect(m, x, 3.078, 0.009, 0.175, 0.196, BLUE);
        p.rect(m, x, 3.078, 0.012, 0.16, 0.182, WHITE);
        p.text(m, x, 3.078, 0.015, 0.111, &label, BLUE);
    }
}

pub(super) fn leaf(m: &mut Mesh, door: Plane, t: f32) {
    // Brushed lower sheet and the narrow red film move with each leaf.
    // Stop at the meeting gasket, leaving the blue glass surround intact.
    door.rect(m, t * 0.01, 1.4625, 0.004, 0.62, 0.599, INOX | 0xadaead);
    door.rect(m, t * 0.01, 1.802, 0.004, 0.62, 0.08, VINYL | 0xd94744);
    door.disc(m, -t * 0.174, 3.055, 0.008, 0.045, WHITE, 12);
    door.ring(
        m,
        -t * 0.174,
        3.055,
        (0.041, 0.01),
        (0.031, 0.01),
        0xc63636,
        12,
    );
}
