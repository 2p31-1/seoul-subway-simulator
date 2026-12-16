//! Gwanak–Anyang (P146–P147). Esri World Imagery, Vantor WV02,
//! Seoul 2026 Q1, 126.912–126.918 E / 37.407–37.412 N. The four tracks
//! cross on an open deck, not through the Han railway bridge's trusses.
use super::{Frame, GROUND, Land, Mesh, Vec3, axis};

pub(super) fn contains(code: &str, a: Frame, b: Frame) -> bool {
    let p = (axis(a) + axis(b)) * 0.5;
    code == "K1S" && (-5500.0..-5420.0).contains(&p.x) && (17290.0..17370.0).contains(&p.z)
}

// North and south edges in the simulator's Seoul projection. The 16 m
// cover raster loses the channel under both the road and rail decks.
const BANKS: [(f32, f32, f32); 7] = [
    (-5632., 17344., 17382.),
    (-5580., 17325., 17362.),
    (-5536., 17310., 17349.),
    (-5500., 17306., 17342.),
    (-5460., 17308., 17339.),
    (-5420., 17302., 17336.),
    (-5344., 17282., 17323.),
];

// Signed distance in the north-south direction, negative in the channel.
fn bank(x: f32, z: f32) -> Option<f32> {
    if !(-5632.0..=-5344.0).contains(&x) || !(17264.0..17400.0).contains(&z) {
        return None;
    }
    let pair = BANKS.windows(2).find(|w| x <= w[1].0)?;
    let (a, n, s) = pair[0];
    let (b, u, v) = pair[1];
    let t = (x - a) / (b - a);
    Some((n + (u - n) * t - z).max(z - s - (v - s) * t))
}

pub(super) fn water(x: f32, z: f32) -> bool {
    bank(x, z).is_some_and(|d| d <= 0.)
}

// Use the local DEM low point, not the Han's 5.7 m water plane. Keep
// pier feet and roads on the same profile as the terrain mesh.
const LEVEL: f32 = 22.;

pub(super) fn ground(land: &Land, x: f32, z: f32) -> Option<f32> {
    let d = bank(x, z)?;
    if d <= 0. {
        return Some(LEVEL);
    }
    if d >= 16. {
        return None;
    }
    Some(LEVEL + (land.coarse_ground(x, z) - LEVEL) * (d / 16.))
}

pub(super) fn terrain(m: &mut Mesh, land: &Land, corners: [Vec3; 4]) -> bool {
    let [a, b, c, d] = corners;
    let center = (a + c) * 0.5;
    if !(-5632.0..-5344.0).contains(&center.x) || !(17248.0..17408.0).contains(&center.z) {
        return false;
    }
    let point = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 8., j as f32 / 8.);
        let p = a.lerp(d, u).lerp(b.lerp(c, u), v);
        // Match the adjoining unsplit 32 m edge at each end of the survey.
        let blend = ((p.x + 5632.).min(-5344. - p.x) / 16.).clamp(0., 1.);
        let y = ground(land, p.x, p.z).unwrap_or(p.y);
        p.with_y(p.y + (y - p.y) * blend)
    };
    let row = |j| std::array::from_fn::<_, 9, _>(|i| point(i, j));
    let mut north = row(0);
    for j in 1..=8 {
        let south = row(j);
        for i in 0..8 {
            let p = (north[i] + south[i + 1]) * 0.5;
            let color = if water(p.x, p.z) {
                0x084a7889
            } else {
                GROUND | 0x8a8867
            };
            m.quad(north[i], south[i], south[i + 1], north[i + 1], color);
        }
        north = south;
    }
    true
}
