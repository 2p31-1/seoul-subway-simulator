//! Line 3, 327 — Gyeongbokgung island platform.
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-platform-20181126-084528.jpg

use super::{Frame, LIT, Mesh, block, level};

// Each boarding face owns one row of pillars and half the shallow vault.
// Proportions are estimates fitted to the simulator's island, not survey data.
pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    post: bool,
) {
    let column = edge + s * deck * 0.72;
    let soffit = roof - 0.94;

    // Dark grid above the boarding side. Run continuous ribs rather than
    // building each cell, with transverse ribs inset from the bay seams.
    level(m, a, b, edge, column, soffit + 0.03, 0x25272a);
    let cells = ((column - edge).abs() / 0.5).round() as i32;
    for i in 1..cells {
        let x = edge + (column - edge) * i as f32 / cells as f32;
        level(m, a, b, x - 0.018, x + 0.018, soffit, 0x56585a);
    }
    let left = a.at(edge, soffit + 0.01, 0.);
    let right = a.at(column, soffit + 0.01, 0.);
    for i in 0..10 {
        let t = (i as f32 + 0.5) / 10.;
        let l = left.lerp(b.at(edge, soffit + 0.01, 0.), t);
        let r = right.lerp(b.at(column, soffit + 0.01, 0.), t);
        let rib = a.f * 0.036;
        m.quad(l, r, r + rib, l + rib, 0x56585a);
    }

    // Parabolic underside, horizontal at the shared crown. Keep it below
    // the generic transverse roof beams even at the highest point.
    let section = |i: usize| {
        let t = i as f32 / 6.;
        let x = column + (edge + s * deck - column) * t;
        let y = soffit + 0.39 * t * (2. - t);
        // LIT bypasses normal shading; fade the light towards the spring.
        let tint = LIT | (0xbebdb4 + i as u32 * 0x090909);
        (a.at(x, y, 0.), b.at(x, y, 0.), tint)
    };
    for i in 0..6 {
        let (p, q, low) = section(i);
        let (r, t, high) = section(i + 1);
        m.tinted_quad([p, q, t, r], [low, low, high, high]);
    }

    if post {
        let top = soffit - 0.24;
        let height = top - floor;
        // Recessed dark joints between square cladding courses.
        block(
            m,
            a,
            [column, floor + height * 0.5, 0.],
            [0.87, height, 0.87],
            0x222426,
        );
        let pitch = height / 8.;
        for i in 0..8 {
            block(
                m,
                a,
                [column, floor + (i as f32 + 0.5) * pitch, 0.],
                [0.9, pitch - 0.018, 0.9],
                0x505255,
            );
        }
        block(m, a, [column, top + 0.12, 0.], [1.18, 0.24, 1.18], 0xdeddd4);
    }
}
