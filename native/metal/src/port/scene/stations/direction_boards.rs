//! `src/scene/stations/direction-boards.ts`.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, WHITE};
use crate::scene::signs::GuideBoards;
use crate::scene::way::gap_at;

/// Lit boards across the platform, one towards each edge, with their arrows
/// to the track. `side` points away from the running road at x = 0. `exit`
/// joins the yellow way-out board to the end away from the track, as at
/// Mangwolsa (#4460). Towards Incheon, Juan has one long board (#795).
#[allow(clippy::too_many_arguments)]
pub fn hang_guide(
    b: &Batch, guide: &GuideBoards, d: f64, x: f64, w: f64, side: f64, y: f64, soffit: f64, flat: f64, exit: Option<Mat>,
) {
    let c = &b.course;
    let far = if x + w / 2. > gap_at(c, d) - 2.6 && x - w / 2. > 0. { guide.opposite } else { guide.far };
    // Two boards need 5.8 m between the door headers.
    let wide = js::min(2., w / 2. - 1.62);
    let far = far.filter(|_| wide > 1.3);
    let off = if far.is_some() && guide.joined { 1.225 } else { wide };
    let hang = |prints: [Mat; 2], q: f64, to: f64| {
        b.box_(Mat::STEEL, d, q, y, 2.46, 0.52, 0.15, 0x9a9ea1);
        if let Some(exit) = exit {
            let u = q - to * 2.28;
            b.box_(Mat::STEEL, d, u, y, 2.1, 0.52, 0.15, 0x9a9ea1);
            for o in [-1., 1.] {
                b.face(exit, d + o * (0.079 + flat), u, y, 2.07, 0.49, if o > 0. { PI } else { 0. }, WHITE, 0.);
            }
        }
        for o in [-1., 1.] {
            // Seen along the course, positive x lies to the right.
            let points = to * c.layout_sign(d) * -o;
            let print = prints[usize::from(points > 0.)];
            b.face(print, d + o * (0.079 + flat), q, y, 2.42, 0.49, if o > 0. { PI } else { 0. }, WHITE, 0.);
            if soffit > y {
                b.box_(Mat::STEEL, d, q + o * 0.83, (soffit + y) / 2., 0.032, soffit - y, 0.032, 0x74787b);
            }
        }
    };
    hang(guide.near, x - side * if far.is_some() { off } else { js::max(0., js::min(1.6, off)) }, -side);
    if let Some(far) = far {
        hang(far, x + side * off, side);
    }
}
