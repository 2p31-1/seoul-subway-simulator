use super::{GRAIN, Mesh, WINDOW};
use glam::Vec3;

// The three front-row slabs south of K112 in seoul-buildings.bin. Match
// their surveyed centres, not every residential building near the station.
pub(super) fn apartments(m: &mut Mesh, row: &[f32; 8], base: Vec3, right: Vec3, fwd: Vec3) -> bool {
    let [x, z, width, depth, _, height, kind, floors] = *row;
    if kind != 1.
        || floors != 13.
        || !matches!((x, z), (912., 5208.) | (828., 5215.) | (730., 5235.))
    {
        return false;
    }

    let up = Vec3::Y;
    let wall = GRAIN | 0xe7e3db;
    m.cuboid(
        base + up * (height * 0.5 - 1.),
        right,
        up,
        fwd,
        Vec3::new(width, height + 2., depth),
        wall,
    );

    // https://sta.nuttari.net/photo/17/05/307c519eb4.jpg
    // Looking west towards Ichon: enclosed grey-blue balconies between
    // pairs of punched windows, with pale stair heads above the roofline.
    // All three atlas footprints have their positive depth axis facing north.
    let face = base + fwd * (depth * 0.5 + 0.08);
    let bays = (width / 16.8).round() as i32;
    let pitch = width / bays as f32;
    let storey = height / floors;
    for bay in 0..bays {
        let offset = right * ((bay as f32 + 0.5) * pitch - width * 0.5);
        m.cuboid(
            base + offset + up * (height + 1.1),
            right,
            up,
            fwd,
            Vec3::new(4.4, 2.2, 4.8),
            wall,
        );
        let mut panel = |x: f32, y: f32, w: f32, h: f32, relief: f32, colour| {
            let p = face + offset + right * x + up * y + fwd * relief;
            let edge = right * (w * 0.5);
            let rise = up * h;
            m.quad(p - edge, p + edge, p + edge + rise, p - edge + rise, colour);
        };
        let glazing = pitch * 0.42;
        panel(0., 0., glazing, height, 0., 0x716e70);
        for level in 0..floors as i32 {
            let y = level as f32 * storey;
            for sign in [-1., 1.] {
                for x in [0.29, 0.43] {
                    panel(sign * pitch * x, y + 0.9, 1.32, 1.32, 0., WINDOW | 0x506172);
                }
            }
            for pane in 0..4 {
                let x = (pane as f32 - 1.5) * glazing * 0.25;
                let tint = if (level + pane + bay) % 3 == 0 {
                    0x82939e
                } else {
                    0x657887
                };
                panel(
                    x,
                    y + 0.64,
                    glazing * 0.25 - 0.11,
                    2.12,
                    0.06,
                    WINDOW | tint,
                );
            }
            panel(0., y + 0.12, glazing, 0.37, 0.06, 0xb6b1ad);
            panel(0., y + 1.46, glazing, 0.09, 0.12, 0x413e42);
        }
    }
    true
}
