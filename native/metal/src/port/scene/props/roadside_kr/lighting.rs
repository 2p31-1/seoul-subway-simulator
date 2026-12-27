//! Replacements for a single lamp, shelter or sign. All dimensions in metres.
//! Keep the distant street model outside the prop bands. In either band use
//! one shell, one set of text faces and the road's own sloping light pool.
//! Do not also call bus_shelter::shelter, shelter_kr::dress or StreetSigns::post.
//! Ground is the pavement at p. +Z is toward traffic for shelters and lamps,
//! toward the approaching driver for signs. The road chooses side and yaw.
use super::super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made, P};
use super::super::street_kr::{self, Street};
use super::super::{Batch, Lod, Vector3, shelter_kr};
use crate::material::Mat;
use crate::scene::sign_sizes::{OVERHEAD, SPEED};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lighting {
    /// Existing curved arm, p at the foot of the pole.
    Lamp,
    /// Road and low pavement arms, as at Gangbyeon (photo 1449).
    LampTwin,
    /// Long, stayed road arm with a single head (Gayang, 21473).
    LampTruss,
    /// p on the kerb, centre of the bay. The timetable is on the +X end.
    Shelter,
    ShelterSmall,
    /// p at the right-hand post. The panel extends left over the road.
    Overhead,
    /// Green version with a second, short intersection name above the arm.
    OverheadNamed,
    /// Separate post. p at its foot.
    Speed,
}
use Lighting::*;

impl Lighting {
    pub const ALL: [Self; 8] = [Lamp, LampTwin, LampTruss, Shelter, ShelterSmall, Overhead, OverheadNamed, Speed];
}

/// Local centre of the decal and its full extent. Apply the same yaw and
/// translation as the object, then use StreetSigns::face with the site's key.
/// For stops the first face holds the name, the second the timetable.
/// For junctions the first is the route, the second the intersection name.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub offset: P,
    pub width: f64,
    pub height: f64,
}

const GUIDE: Face =
    Face { offset: [-3., OVERHEAD.foot + OVERHEAD.height * 0.5, 0.19], width: OVERHEAD.width, height: OVERHEAD.height };
const NAME: Face = Face { offset: [-4.42, 7.02, 0.19], width: 1.57, height: 0.45 };
const LIMIT: Face = Face { offset: [0., SPEED.foot + SPEED.height * 0.5, 0.16], width: SPEED.width, height: SPEED.height };
const STOP: Face = Face { offset: [0., 2.13, -2.187], width: 2.52, height: 0.424 };
const TABLE: Face = Face { offset: [1.95, 1.24, -2.139], width: 1.09, height: 1.95 };

pub fn faces(kind: Lighting) -> &'static [Face] {
    match kind {
        Shelter => &[STOP, TABLE],
        ShelterSmall => &[Face { width: 1.24, ..STOP }],
        Overhead => &[GUIDE],
        OverheadNamed => &[GUIDE, NAME],
        Speed => &[LIMIT],
        Lamp | LampTwin | LampTruss => &[],
    }
}

struct Model {
    body: Arc<Made>,
    trim: Option<&'static Made>,
    glass: Option<Made>,
    limits: [P; 2],
}

fn model(kind: Lighting, lod: Lod) -> &'static Model {
    // The shared lamp meshes have their own cache. Never acquire its lock
    // from within a builder of that cache.
    static CACHE: [[OnceLock<Model>; 2]; Lighting::ALL.len()] = [const { [const { OnceLock::new() }; 2] }; Lighting::ALL.len()];
    let near = lod == Lod::Near;
    CACHE[kind as usize][near as usize].get_or_init(|| {
        let mut trim = None;
        let mut glass = None;
        let mut f = Form::default();
        let body = match kind {
            Lamp => street_kr::mesh(Street::Lamp, lod),
            LampTwin => street_kr::mesh(Street::LampTwin, lod),
            Shelter | ShelterSmall => {
                trim = Some(shelter_kr::made(kind == Shelter, near));
                glass = Some(shelter(&mut f, kind, near));
                Arc::new(f.done())
            }
            LampTruss => {
                stayed_arm(&mut f, near);
                Arc::new(f.done())
            }
            Overhead | OverheadNamed => {
                overhead(&mut f, kind, near);
                Arc::new(f.done())
            }
            Speed => {
                speed(&mut f, near);
                Arc::new(f.done())
            }
        };
        let [mut low, mut high] = body.bounds();
        for layer in [trim, glass.as_ref()].into_iter().flatten() {
            let [a, b] = layer.bounds();
            for i in 0..3 {
                low[i] = low[i].min(a[i]);
                high[i] = high[i].max(b[i]);
            }
        }
        Model { body, trim, glass, limits: [low, high] }
    })
}

pub fn bounds(kind: Lighting, lod: Lod) -> [P; 2] {
    model(kind, lod).limits
}

pub fn triangles(kind: Lighting, lod: Lod) -> usize {
    let m = model(kind, lod);
    m.body.triangles() + m.trim.map_or(0, Made::triangles) + m.glass.as_ref().map_or(0, Made::triangles)
}

pub fn draw(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Lighting) -> [P; 2] {
    let m = model(kind, lod);
    match kind {
        Lamp | LampTwin | LampTruss => m.body.lit(b, p, yaw, 0xfff4db),
        Shelter | ShelterSmall => m.body.lit(b, p, yaw, 0xfff6cd),
        _ => m.body.put(b, p, yaw),
    }
    if let Some(trim) = m.trim {
        // Includes a dark arrivals screen and a camera lens. Neither should
        // pick up the LED material used by the long white lamp.
        trim.put(b, p, yaw);
    }
    if let Some(panes) = &m.glass {
        panes.clad_as(b, p, yaw, Mat::GLASS, 1., 0xa7d9e7);
    }
    m.limits
}

const ZINC: u32 = 0xa9aeb0;
const DARK: u32 = 0x424744;

/// Taper, base, replaceable dark lower sleeve and access door, as on the
/// street_kr lamp. The four anchor rods are only needed up close.
fn post(f: &mut Form, near: bool, height: f64, radius: f64) {
    let n = if near { 16 } else { 8 };
    let size = radius * 4.;
    f.block(METAL, 0x868f92, [0., 0.018, 0.], [size, 0.036, size], if near { 0.006 } else { 0. });
    f.turned(METAL, ZINC, [0.; 3], &[(radius, 0.034), (radius * 0.95, 1.6), (radius * 0.63, height)], n);
    f.turned(MATTE, 0x676d6c, [0.; 3], &[(radius + 0.006, 0.45), (radius + 0.006, 1.7)], n);
    if near {
        for x in [-size * 0.375, size * 0.375] {
            for z in [-size * 0.375, size * 0.375] {
                f.rod(METAL, ZINC, [x, 0.035, z], [x, 0.068, z], 0.018, 6);
            }
        }
        f.block(METAL, 0x888e90, [0., 0.26, radius - 0.004], [0.102, 0.278, 0.025], 0.006);
    }
}

/// Photo 21473: projected reach 132 px, height about 370 px. At the existing
/// 8.64 m height the head centre is about 3.1 m out and 7.36 m up (est.).
/// The upper stay is thin, the lower tube carries the head.
fn stayed_arm(f: &mut Form, near: bool) {
    post(f, near, 8.64, 0.10);
    let n = if near { 12 } else { 6 };
    f.rod(METAL, 0x767e82, [0., 7.74, 0.], [0., 7.36, 2.95], 0.047, n);
    f.rod(METAL, ZINC, [0., 8.22, 0.], [0., 7.404, 2.61], 0.021, n);
    for y in [7.74, 8.22] {
        f.turned(METAL, 0x858c90, [0., y, 0.], &[(0.083, -0.066), (0.083, 0.066)], n);
    }
    let head = [0., 7.36, 3.10];
    let sides = if near { 20 } else { 8 };
    f.oval(GLOSSY, 0x626b70, head, &[(0.155, -0.044), (0.18, 0.012), (0.12, 0.081)], sides, 2.);
    f.oval(LENS, 0xfff4db, head, &[(0.114, -0.068), (0.132, -0.04)], sides, 2.);
    if near {
        for i in -2..=2 {
            f.block(METAL, 0x555c62, [0., 7.445, 3.10 + 0.052 * f64::from(i)], [0.17, 0.022, 0.012], 0.);
        }
    }
}

const LIP_BOTTOM: f64 = 2.445;
const LIP_TOP: f64 = 2.595;

// Flat graphite canopy and clear rear panes (Ganseok 19119). The span,
// 2.10 m depth, 2.63 m roof centre, columns and screen follow bus_shelter.
// Dangsan 24171: a flat seat about 40 px deep beside a 30 px tactile strip.
// Taking the latter as 0.30 m gives a 0.40 m seat (est.). Keep the walking
// strip in front clear. No stops, routes or arrival times are invented here.
fn shelter(f: &mut Form, kind: Lighting, near: bool) -> Made {
    let full = kind == Shelter;
    let back = -2.25;
    let width = if full { 6.64 } else { 1.58 };
    let label = faces(kind)[0];
    let seat = label.width;
    let edge = if near { 0.006 } else { 0. };
    f.block(METAL, 0x777c7b, [0., 2.63, -1.60], [width, 0.10, 2.10], edge);
    f.block(MATTE, DARK, [0., 2.566, -0.563], [width - 0.04, 0.16, 0.078], 0.);
    f.block(MATTE, DARK, [0., 2.50, back], [width - 0.04, 0.17, 0.15], 0.);
    let ribs = if full { 6 } else { 2 };
    for i in 0..ribs {
        let x = (f64::from(i) - f64::from(ribs - 1) * 0.5) * 1.30;
        f.block(MATTE, DARK, [x, 2.51, -1.60], [0.065, 0.14, 2.08], 0.);
    }
    if near {
        for i in 0..4 {
            f.block(METAL, 0xb9bab3, [0., 2.69, -0.92 - 0.45 * f64::from(i)], [width - 0.04, 0.045, 0.045], 0.);
        }
    }
    // The camera and speaker supplied by shelter_kr hang below this lip.
    let lip_y = (LIP_TOP + LIP_BOTTOM) * 0.5;
    f.block(MATTE, DARK, [0., lip_y, -0.98], [width - 0.014, LIP_TOP - LIP_BOTTOM, 0.16], 0.);
    if !full {
        f.block(MATTE, DARK, [0.76, 2.498, -1.0], [0.21, 0.042, 0.15], 0.);
    }
    f.block(LENS, 0xfff6cd, [0., 2.467, -0.621], [seat, 0.052, 0.09], 0.);
    let posts: &[f64] = if full { &[-2.6, -1.3, 1.3, 2.6] } else { &[-0.65, 0.65] };
    for &x in posts {
        f.block(MATTE, DARK, [x, 1.25, back], [0.106, 2.50, 0.106], edge);
        f.block(METAL, 0x777c7b, [x, 0.075, back], [0.176, 0.15, 0.176], 0.);
    }
    // Break the plane at the intermediate post so that no two transparent
    // surfaces overlap. shelter_kr puts its warning dots at z = -2.2305.
    let mut glass = Form::default();
    for pair in posts.windows(2).take(if full { 2 } else { 1 }) {
        let x = (pair[0] + pair[1]) * 0.5;
        let span = pair[1] - pair[0] - 0.10;
        glass.block(MATTE, 0xffffff, [x, 1.05, back], [span, 1.665, 0.033], 0.);
        for y in [0.18, 1.02, 1.87] {
            f.block(METAL, 0x858a8b, [x, y, back], [span, 0.08, 0.065], 0.);
        }
    }
    for x in [-seat * 0.40, seat * 0.40] {
        f.block(MATTE, DARK, [x, 0.216, -2.02], [0.092, 0.432, 0.32], 0.);
    }
    f.block(MATTE, DARK, [0., 0.392, -2.02], [seat, 0.06, 0.36], 0.);
    f.block(GLOSSY, 0xbac0bf, [0., 0.447, -2.02], [seat, 0.052, 0.40], edge);
    // Seat rails, screen, louvres, dots and fasteners come from shelter_kr.
    f.block(MATTE, DARK, [0., label.offset[1], back], [seat + 0.04, 0.454, 0.11], edge);
    f.block(GLOSSY, 0xe7eae7, [0., label.offset[1], -2.193], [seat, label.height, 0.006], 0.);
    // Clamp the marker to the back beam and the timetable to both posts.
    for x in [-seat * 0.36, seat * 0.36] {
        f.block(METAL, ZINC, [x, 2.39, back], [0.053, 0.11, 0.045], 0.);
    }
    if full {
        let [x, y, z] = TABLE.offset;
        for dy in [-0.82, 0.82] {
            f.block(METAL, ZINC, [x, y + dy, back], [1.23, 0.052, 0.072], 0.);
        }
        f.block(MATTE, DARK, [x, y, back], [TABLE.width + 0.10, TABLE.height + 0.20, 0.18], edge);
        f.block(LENS, 0xfff6cd, [x, y, z - 0.013], [TABLE.width, TABLE.height, 0.018], 0.);
    }
    glass.done()
}

// Hogupo 59773: the lower panel is blue, the header green (132 by 42 px).
// Use the shared 4.50 by 1.40 plate, ratio 3.21. Police Hospital 28066 and
// Samyang Sageori 53295 also show a small intersection name above the arm.
// The reach, clips and rear stiffeners are visual estimates. Only the road
// has enough context to supply destinations, arrows and a speed value.
fn overhead(f: &mut Form, kind: Lighting, near: bool) {
    post(f, near, 6.83, 0.12);
    let sides = if near { 12 } else { 6 };
    f.rod(METAL, 0x92999a, [0., 6.59, 0.], [-5.24, 6.59, 0.], 0.079, sides);
    f.rod(METAL, ZINC, [0., 6.13, 0.], [-0.90, 6.59, 0.], 0.048, sides);
    for y in [6.13, 6.59] {
        f.turned(METAL, 0x83898a, [0., y, 0.], &[(0.10, -0.08), (0.10, 0.08)], sides);
    }
    for face in faces(kind) {
        let [x, y, z] = face.offset;
        let (w, h) = (face.width, face.height);
        f.block(METAL, 0x8b9092, [x, y, z - 0.060], [w, h, 0.09], if near { 0.015 } else { 0. });
        // Recessed border. The atlas decal at z sits 6 mm in front.
        let mut band = |a: f64, b: f64, tint| {
            f.block(GLOSSY, tint, [x, y + (a + b) * 0.5, z - 0.012], [w - 0.05, b - a, 0.012], 0.);
        };
        let half = h * 0.5 - 0.025;
        if kind == Overhead {
            band(-half, 0.30, 0x185596);
            band(0.315, half, 0x126647);
        } else {
            band(-half, half, 0x126647);
        }
        let link = if y < 6.59 { y + 0.25 * h } else { y };
        for dx in [-0.36 * w, 0.36 * w] {
            let mid = (link + 6.59) * 0.5;
            let length = (link - 6.59).abs() + 0.05;
            f.block(METAL, ZINC, [x + dx, mid, 0.060], [0.064, length, 0.064], 0.);
            if near {
                f.rod(METAL, 0x686e71, [x + dx - 0.05, 6.59, 0.], [x + dx + 0.05, 6.59, 0.], 0.091, sides);
            }
        }
        if near {
            for dy in [-0.26 * h, 0.26 * h] {
                f.block(METAL, ZINC, [x, y + dy, 0.070], [w - 0.10, 0.052, 0.042], 0.);
            }
        }
    }
}

fn speed(f: &mut Form, near: bool) {
    let [_, y, z] = LIMIT.offset;
    let n = if near { 32 } else { 16 };
    let r = LIMIT.width / 2.;
    f.rod(METAL, ZINC, [0.; 3], [0., y + 0.20, 0.], 0.043, n / 2);
    // One plane for both colours, so that the red rim stays sharp at 80 m.
    let point = |i: usize, radius: f64| {
        let (s, c) = (std::f64::consts::TAU * i as f64 / n as f64).sin_cos();
        [radius * c, y + radius * s, z - 0.006]
    };
    let front = (0..n).map(|i| point(i, r)).collect::<Vec<_>>();
    let back = front.iter().map(|&[x, h, _]| [x, h, z - 0.086]).collect();
    f.loft(METAL, 0x81888a, &[back, front], [true, false]);
    for i in 0..n {
        let a = point(i, r * 0.82);
        let b = point((i + 1) % n, r * 0.82);
        f.triangle(GLOSSY, 0xedefeb, [[0., y, z - 0.006], a, b]);
        f.quad(GLOSSY, 0xb82e30, [a, point(i, r), point((i + 1) % n, r), b]);
    }
    for dy in [-0.14, 0.14] {
        f.block(METAL, ZINC, [0., y + dy, 0.055], [0.36, 0.048, 0.046], 0.);
        if near {
            f.turned(METAL, 0x777f80, [0., y + dy, 0.], &[(0.050, -0.021), (0.050, 0.021)], 12);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use crate::scene::props::form::volume;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::{LED, street_materials};

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 0.0001, "{a} != {b}");
    }

    #[test]
    fn switching_at_the_prop_boundary_keeps_clearance_and_reduces_cost() {
        assert_eq!(Lod::at(24.99), Some(Lod::Near));
        assert_eq!(Lod::at(25.), Some(Lod::Mid));
        assert_eq!(Lod::at(80.), Some(Lod::Mid));
        assert_eq!(Lod::at(80.01), None);
        for kind in Lighting::ALL {
            let near = bounds(kind, Lod::Near);
            let mid = bounds(kind, Lod::Mid);
            for (a, b) in near.into_iter().flatten().zip(mid.into_iter().flatten()) {
                assert!((a - b).abs() < 0.04, "{kind:?}: {near:?} {mid:?}");
            }
            for lod in [Lod::Near, Lod::Mid] {
                let m = model(kind, lod);
                close(m.limits[0][1], 0.);
                assert!(volume(&m.body) > 0.);
                assert!(std::ptr::eq(m, model(kind, lod)));
            }
            let (a, b) = (triangles(kind, Lod::Near), triangles(kind, Lod::Mid));
            assert!(a <= 3800 && b <= 800 && b * 2 < a, "{kind:?} {a} {b}");
        }
    }

    #[test]
    fn fronts_follow_the_kerb_or_the_approach() {
        for lod in [Lod::Near, Lod::Mid] {
            let [lo, hi] = bounds(LampTruss, lod);
            close(lo[2], -0.20);
            close(hi[1], 8.64);
            close(hi[2], 3.46);
            assert!(bounds(LampTwin, lod)[0][2] < -1.4);
            for kind in [Overhead, OverheadNamed, Speed] {
                let [lo, hi] = bounds(kind, lod);
                for face in faces(kind) {
                    let [x, y, z] = face.offset;
                    assert!(lo[0] <= x - face.width * 0.5 + 0.0001);
                    assert!(hi[0] >= x + face.width * 0.5 - 0.0001);
                    assert!(hi[1] >= y + face.height * 0.5 - 0.0001);
                    // The ground foot can project farther than the decal.
                    assert!(z > 0.);
                }
            }
        }
        close(GUIDE.offset[1] - GUIDE.height * 0.5, OVERHEAD.foot);
        close(LIMIT.offset[1] - LIMIT.height * 0.5, SPEED.foot);
        assert_eq!(faces(Overhead).len(), 1);
        assert_eq!(faces(OverheadNamed).len(), 2);
        assert!(NAME.offset[1] - NAME.height * 0.5 > 6.59 + 0.091);
    }

    #[test]
    fn shelter_mounts_hold_the_camera_and_keep_the_screens_behind_the_kerb() {
        for (kind, width, x) in [(Shelter, 6.64_f64, -1.82_f64), (ShelterSmall, 1.58, -0.72)] {
            // shelter_kr camera cap at (-1.82 or -0.72, 2.46, -1.0).
            assert!(x.abs() + 0.055 < (width - 0.014) * 0.5);
            assert!(0.02 + 0.055 < 0.16 * 0.5);
            assert!(LIP_BOTTOM < 2.46 && LIP_TOP > 2.58);
            for lod in [Lod::Near, Lod::Mid] {
                let m = model(kind, lod);
                let [lo, hi] = m.limits;
                close(lo[0], -width * 0.5);
                close(lo[2], -2.65);
                assert!(hi[2] < -0.5);
                let pane = m.glass.as_ref().unwrap().bounds();
                assert!(pane[1][2] < -2.2305 && pane[0][1] < 1.35 && pane[1][1] > 1.45);
                for face in faces(kind) {
                    assert!(face.offset[2] > pane[1][2]);
                }
            }
        }
    }

    #[test]
    fn one_led_mesh_per_lit_fixture_and_no_extra_ground_pools() {
        let b = batch();
        street_materials(&b.kit);
        for kind in Lighting::ALL {
            draw(&b, v3(0., 0., 0.), 1., Lod::Near, kind);
        }
        let draws = b.finish().draws;
        let count = |key: Mat| draws.iter().filter(|d| d.material == key).map(|d| d.instances.len()).sum::<usize>();
        assert_eq!(count(LED), 5);
        assert_eq!(count(Mat::GLASS), 2);
        assert_eq!(count(crate::material::mat("Street lighting")), 0);
    }
}
