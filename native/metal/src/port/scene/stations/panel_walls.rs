use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::platform_finish::Wall;

/// Hoeryong on the U Line has no windows beside its platforms. Pale panels,
/// 1.2 by 0.6 m, run from the floor to the eaves (20227, 33260), and the
/// outside is clad in amber (41808, 41813).
pub fn panelled(id: &str) -> bool {
    id == "U111"
}
pub fn panel_wall(b: &Batch, st: &Platform, x: f64, s: f64, [a, z]: [f64; 2], f: f64, roof: f64) {
    let (out, face) = (x + s * 0.045, x - s * 0.064);
    b.sweep(Mat::BASE, a, z, &[P(out, -1.42), P(out, roof), P(face, roof)], 0xd9992b, 2., 6.);
    let pitch = Wall::Panel.pitch();
    let laid = Sweep { uv_origin: js::round(st.d / pitch) * pitch, ..Sweep::default() };
    b.sweep_with(Wall::Panel.material(), a, z, &[P(face, roof), P(face, f)], 0xcdced5, pitch, 3.2, laid);
}

/// Namchuncheon: pale battens lie across the panels above the window band and
/// below it (2015, 26759, 31618, 33468). Their spacing is an estimate.
pub fn battens(b: &Batch, x: f64, s: f64, [a, z]: [f64; 2], [f, sill, head, roof]: [f64; 4]) {
    let face = x - s * 0.064;
    for [from, to] in [[f + 0.12, sill], [head, roof]] {
        for y in js::upto(from + 0.1, to - 0.06, 0.4) {
            let proud = face - s * 0.045;
            let bar = [P(proud, y - 0.03), P(proud, y + 0.03), P(face, y + 0.03)];
            b.sweep(Mat::PAINT, a, z, &bar, 0xc3c6c6, 1., 3.2);
        }
    }
}
