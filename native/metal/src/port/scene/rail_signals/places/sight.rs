//! How far from a signal its lamps come into view.
use crate::course::Course;
use crate::js;
use crate::lines::mix;
use crate::scene::way::{far_siding_at, gap_at, is_tube, siding_at};
use crate::scene::wayside::cross_section;

const STEP: f64 = 25.;

/// Whether something stands at `q` across the course that hides a lamp behind it, at
/// the height of the eyes of a driver. Trees and buildings are left out. The room
/// beside the outer rails is an estimate.
fn hidden(c: &Course, d: f64, q: f64) -> bool {
    let gap = gap_at(c, d);
    let [left, right] = [js::min(0., siding_at(c, d)), js::max(gap, far_siding_at(c, d))];
    if c.tunnel(d) {
        // The bore of either road, or one box around all of them.
        return if is_tube(c, d) { js::min(q.abs(), (q - gap).abs()) > 2.6 } else { q < left - 2.7 || q > right + 2.7 };
    }
    let st = c.nearest(d);
    if (d - st.d).abs() <= st.half {
        // Stairs, columns and people begin a little behind the edge.
        let edge = st.edge + 1.2;
        let on = if st.side < 0. {
            q < -edge && q > -edge - 5. || q > gap + edge && q < gap + edge + 5.
        } else {
            q > edge && q < gap - edge
        };
        if on {
            return true;
        }
    }
    // The slope of a cutting.
    c.surface_level(d) - c.frame(d).y > 2.6 && (q < left - 6. || q > right + 6.)
}
fn clear(c: &Course, eye: [f64; 3], lamp: [f64; 3]) -> bool {
    let n = js::ceil((eye[2] - lamp[2]).abs() / 8.);
    js::upto(1., n, 1.).all(|i| {
        let f = i / n;
        let (d, q) = cross_section(c, mix(eye[0], lamp[0], f), mix(eye[1], lamp[1], f), mix(eye[2], lamp[2], f));
        !hidden(c, d, q)
    })
}
/// Metres before the head at `d` and `x` from which a driver sees it all the way, at most `reach`.
pub fn seen(c: &Course, d: f64, x: f64, dir: f64, reach: f64) -> f64 {
    let at = |d: f64, x: f64| {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        [p.x, p.z, d]
    };
    let lamp = at(d, x);
    let road = |d: f64| if dir > 0. { 0. } else { gap_at(c, d) };
    let mut far = 0.;
    while far < reach {
        let from = d - dir * (far + STEP);
        if from < 0. || from > c.length {
            // No train comes from beyond the end of the line.
            return reach;
        }
        if !clear(c, at(from, road(from)), lamp) {
            break;
        }
        far += STEP;
    }
    far
}
