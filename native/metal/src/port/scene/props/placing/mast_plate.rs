//! The plates of the built-up steel masts of the national railway. They are on the face
//! towards the track: Geumjeong 44216, Yeongdeungpo 38195, Hannam 19666 and the edge of one at
//! Cheonan 26866. The faces that a train comes towards are bare: Asan 26867, Onyangoncheon
//! 26868 with two masts, Cheongnyangni 26874, Sangbong 41764 and Anyang 26864.
//! Heights and sizes were scaled from the width of the masts, so they are estimates.
use super::*;
use crate::canvas::{Align, Baseline, Font, Stack, canvas_map, css};
use crate::course::Course;
use crate::geom::{Geometry, Has, Vertex};
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::rail_signals::places::korail;
use std::sync::{Arc, LazyLock};

/// Width and height of the pale plate, and of the warning.
const PALE: [f64; 2] = [0.28, 0.24];
const WARNING: [f64; 2] = [0.30, 0.62];
/// Their middles above the rail: the pale one on the open line, and both beside a platform,
/// where they are as far above it as at Eungbong 26740.
const OPEN: f64 = 2.24;
const BESIDE: f64 = 3.1;
const WARNED: f64 = 2.65;
/// From the axis of the mast to the front, clear of its angles and of its flanges.
const LACED: f64 = 0.231;
const FLANGED: f64 = 0.247;
const THICK: f64 = 0.012;
const FACE: Stack = &["Apple SD Gothic Neo", "Rail", "sans-serif"];

/// Whether the laced masts of this line have the pale plate alone.
fn pale_plated(c: &Course) -> bool {
    !WEB_LOOK && korail(c)
}
/// Whether the laced masts have the plate with the blue head, which looks at the trains. Those of
/// Line 9 at Gaehwa 3243 have none.
pub(crate) fn blue_headed(c: &Course) -> bool {
    WEB_LOOK || !korail(c) && !c.line.code.starts_with("K9")
}
/// Whether the masts have the warning: beside the platforms of the riverside section, at
/// Seobinggo 19663, Hannam 19666 and Eungbong 26740. Ichon and Oksu are taken to be alike.
pub(crate) fn warned(c: &Course, d: f64) -> bool {
    !WEB_LOOK && c.line.code.starts_with("Kc") && matches!(&*c.nearest(d).stop.code, "K111" | "K112" | "K113" | "K114" | "K115")
}

/// The way from the mast at `x` to the track that its plates look at. Between two tracks it is
/// the same one for the trains of both directions; which of them is an estimate.
pub(crate) fn plate_side(c: &Course, d: f64, x: f64, rails: &[f64]) -> f64 {
    match (rails.iter().any(|r| *r < x), rails.iter().any(|r| *r > x)) {
        (true, false) => -1.,
        (false, true) => 1.,
        _ => c.dir * c.layout_sign(d) * if c.track.lane.is_some() { -1. } else { 1. },
    }
}

/// The plates of the mast at `x`, whose track is on the side `track`.
pub(crate) fn mast_plates(b: &Batch, d: f64, x: f64, laced: bool, track: f64) {
    let c = &b.course;
    if laced && pale_plated(c) {
        plate(b, d, x + track * LACED, OPEN, track, false);
    } else if !laced && warned(c, d) {
        plate(b, d, x + track * FLANGED, BESIDE, track, false);
        plate(b, d, x + track * FLANGED, WARNED, track, true);
    }
}

fn plate(b: &Batch, d: f64, x: f64, y: f64, track: f64, warning: bool) {
    let [w, h] = if warning { WARNING } else { PALE };
    b.box_(Mat::BASE, d, x - track * (THICK / 2. + 0.002), y, THICK, h, w, 0xd9d6c6);
    let p = b.coord(d, x, y);
    let yaw = b.frame(d).yaw + track * js::PI / 2. * b.layout_sign(d);
    b.solid(&PRINTS[usize::from(warning)], print(b), p.x, p.y, p.z, w, h, 1., 0xffffff, yaw);
}

/// The two halves of the picture on a unit square whose front is +Z.
static PRINTS: LazyLock<[Arc<Geometry>; 2]> = LazyLock::new(|| {
    [0., 0.5].map(|from| {
        let mut g = Geometry { has: Has { normal: true, uv: true, color: false }, ..Geometry::default() };
        for [u, v] in [[0., 0.], [1., 0.], [1., 1.], [0., 1.]] {
            g.vertices.push(Vertex::at([u - 0.5, v - 0.5, 0.], [from + u / 2., v]).with_normal([0., 0., 1.]));
        }
        g.indices.extend([0, 1, 2, 0, 2, 3]);
        Arc::new(g.bound())
    })
});

/// One picture for all masts: the pale plate on the left, the warning on the right.
fn print(b: &Batch) -> Mat {
    const NAME: &str = "kr-mast-plates";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(256., 256., |p, w, h| {
            let fill = |ink: &str, x: f64, y: f64, w: f64, h: f64| {
                p.set_fill_style(css(ink));
                p.fill_rect(x, y, w, h);
            };
            let half = w / 2.;
            fill("#e6e1c8", 0., 0., half, h);
            // Two rows of figures at Hannam. They cannot be read, so they stay marks.
            for (row, count) in [(0.32, 2_i32), (0.7, 3_i32)] {
                for i in 0..count {
                    let x = half * (0.5 + 0.24 * (f64::from(i) - f64::from(count - 1) / 2.));
                    fill("#55544c", x - 8., h * (row - 0.12), 16., h * 0.24);
                }
            }
            // The hatching of the warning, a third of its width, and the red words.
            let strip = half * 0.34;
            fill("#e8791f", half, 0., strip, h);
            p.set_fill_style(css("#f0c23a"));
            for i in 0..8 {
                let y = f64::from(i) * h / 7.;
                p.begin_path();
                p.move_to(half, y);
                p.line_to(half + strip, y - strip);
                p.line_to(half + strip, y - strip + h / 14.);
                p.line_to(half, y + h / 14.);
                p.close_path();
                p.fill();
            }
            fill("#f1eee6", half + strip, 0., half - strip, h);
            p.set_fill_style(css("#d4402c"));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.set_font(Font::new(FACE, 700, h * 0.23));
            for (i, word) in ["전", "기", "위", "험"].into_iter().enumerate() {
                p.fill_text(word, half + strip + (half - strip) / 2., h * (0.13 + 0.247 * i as f64), (half - strip) * 0.92);
            }
        });
        b.kit.set(NAME, Material { map: Some(Arc::new(map)), roughness: 0.86, ..Material::standard() });
    }
    b.own_sign(key);
    key
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::catenary::{support, supports};
    use crate::scene::way::{gap_at, track_section};
    use crate::scene::wayside::cross_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// Along the riverside section every plate is beside its mast on the side of the rails, turned
    /// to them. The track of the app has them at the same places for the trains of both directions.
    #[test]
    fn plates_look_at_the_rails_from_both_directions() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut seen: Vec<Vec<[f64; 2]>> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let (plan, tracks) = departure(&data, "Kc", 0, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let kit = Surfaces::open();
            let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let (from, to) = (at("K112"), at("K113"));
            let mut faced = 0_usize;
            supports(js::min(from, to), js::max(from, to), |d, _| {
                let gap = gap_at(&c, d);
                let (low, high) = (js::min(0.0_f64, gap), js::max(0.0_f64, gap));
                let b = Batch::new(&c, &kit, "");
                support(&b, d, &[0.0_f64, gap], low - 2.41, high + 2.41);
                for draw in b.finish().draws.iter().filter(|w| w.material == mat("kr-mast-plates")) {
                    for i in &draw.instances {
                        let [x, _, z] = i.columns[3].map(f64::from);
                        let across = cross_section(&c, x, z, d).1;
                        assert!(across < low - 2.1 || across > high + 2.1, "{dir} {d} {across}");
                        // A step to the front is a step to the rails.
                        let front = i.columns[2].map(f64::from);
                        let next = cross_section(&c, x + front[0], z + front[2], d).1;
                        let middle = (low + high) / 2.;
                        assert!(js::abs(next - middle) < js::abs(across - middle) - 0.9, "{dir} {d} {across} {next}");
                        faced += 1_usize;
                    }
                }
            });
            assert_eq!(faced == 0_usize, WEB_LOOK, "{dir}");
            // The second looks further, for the sections begin elsewhere.
            let more = if dir < 0. { 60.0_f64 } else { 0.0_f64 };
            let first = ((js::min(from, to) - more) / 60.0_f64).floor() as usize;
            let last = ((js::max(from, to) + more) / 60.0_f64).ceil() as usize;
            let mut places = vec![];
            for i in first..last {
                let a = i as f64 * 60.0_f64;
                let model = track_section(&c, &kit, a, a + 60.0_f64).model;
                let plates = model.draws.iter().filter(|w| w.material == mat("kr-mast-plates"));
                places.extend(plates.flat_map(|w| &w.instances).map(|i| [i.columns[3][0], i.columns[3][2]].map(f64::from)));
            }
            assert_eq!(places.is_empty(), WEB_LOOK, "{dir}");
            seen.push(places);
        }
        for [x, z] in &seen[0] {
            let near = seen[1].iter().map(|[p, q]| js::hypot(&[p - x, q - z])).fold(f64::INFINITY, js::min);
            assert!(near < 0.5_f64, "{x:.1} {z:.1}: {near:.1}");
        }
    }
    /// The masts of the city lines keep what they had.
    #[test]
    fn only_the_national_railway_has_them() {
        let b = crate::scene::storefronts::testing::batch();
        for laced in [true, false] {
            mast_plates(&b, 302.0_f64, 2.41_f64, laced, -1.0_f64);
        }
        assert!(b.finish().draws.is_empty());
    }
}
