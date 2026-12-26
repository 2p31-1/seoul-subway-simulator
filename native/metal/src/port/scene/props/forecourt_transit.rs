//! Additions to the existing exit poles and bus stops. The two bus designs
//! already live in bus_shelter::shelter (6.64 m and 1.58 m). Do not add a
//! second stop here. All distances in metres, Y up and +Z towards the road.
//! The caller owns site selection, direction and range switching.
use super::square_kr::FOOT;
use super::*;
use crate::canvas::{Align, Baseline, Font, Stack, canvas_map, hex};
use crate::material::Material;
use crate::scene::stations::exit_form::Totem;

const INK: u32 = 0x292f33;
const YELLOW: u32 = 0xffc239;
const RIM: u32 = 0x747f80;

/// Supplement an existing exit_form::exit_pole at its ground centre,
/// aligned to e.yaw. No lettering or pole is duplicated. Pass a verified
/// line RGB (not e.tint, which colours glass). Use once per pole.
/// Bangi 1 has a line badge low on the teal panel. A plain colour band
/// replaces it here. Heights avoid the existing bilingual text. The
/// slate pillar already includes its own strip. Skip unsupported forms.
pub fn exit_band(b: &Batch, p: Vector3, yaw: f64, _seed: u32, lod: Lod, pole: Totem, line_rgb: u32) -> Vector3 {
    let (height, side) = match pole {
        Totem::Teal | Totem::Blue => (2.10, 0.42),
        Totem::Black | Totem::Grey => (1.03, 0.455),
        _ => return v3(0., 0., 0.),
    };
    let width = side + 0.013;
    let f = Frame::new(b, p, yaw);
    f.block(0., height, 0., width, 0.094, width, line_rgb);
    if lod == Lod::Near {
        for sign in [-1., 1.] {
            f.block(0., height + sign * 0.051, 0., width + 0.003, 0.009, width + 0.003, 0xb0b9b8);
        }
    }
    v3(width + 0.004, 0.112, width + 0.004)
}

/// A stand has either its own canopy with an integral sign, or one
/// free-standing sign. Use Post where a separate roof is already present.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaxiRank {
    Shelter,
    Post,
}

struct Plates {
    wide: Mat,
    tall: Mat,
}

// Two shared generated boards per material set, independent of station,
// camera and seed. A simple geometric cab silhouette and generic type only.
fn plate(b: &Batch, form: TaxiRank) -> Mat {
    let plates = b.kit.memo.peek(|| {
        let make = |name: &str, w: f64, h: f64, cx: f64, cy: f64, tx: f64, ty: f64, size: f64| {
            let texture = Arc::new(canvas_map(w, h, |c, w, h| {
                c.set_fill_style(hex(INK));
                c.fill_rect(0., 0., w, h);
                c.set_fill_style(hex(YELLOW));
                c.fill_rect(cx - 12., cy - 35., 24., 7.);
                c.begin_path();
                for (i, [x, y]) in [
                    [-43., 20.],
                    [-43., -4.],
                    [-35., -7.],
                    [-26., -27.],
                    [26., -27.],
                    [35., -7.],
                    [43., -4.],
                    [43., 20.],
                ]
                .into_iter()
                .enumerate()
                {
                    if i == 0 {
                        c.move_to(cx + x, cy + y);
                    } else {
                        c.line_to(cx + x, cy + y);
                    }
                }
                c.fill();
                for side in [-1., 1.] {
                    c.fill_rect(cx + 30. * side - 6., cy + 19., 12., 9.);
                }
                const TYPE: Stack = &["Arial", "Helvetica", "sans-serif"];
                c.set_font(Font::new(TYPE, 700, size));
                c.set_text_align(Align::Center);
                c.set_text_baseline(Baseline::Middle);
                c.fill_text("TAXI", tx, ty, if h > w { w - 20. } else { 0.59 * w });
                c.set_fill_style(hex(INK));
                c.begin_path();
                c.move_to(cx - 28., cy - 6.);
                c.line_to(cx - 22., cy - 22.);
                c.line_to(cx + 22., cy - 22.);
                c.line_to(cx + 28., cy - 6.);
                c.fill();
                for side in [-1., 1.] {
                    c.begin_path();
                    c.arc(cx + 30. * side, cy + 6., 5., 0., 2. * js::PI);
                    c.fill();
                }
                c.fill_rect(cx - 12., cy + 7., 24., 6.);
            }));
            b.kit.set(
                name,
                Material {
                    map: Some(texture),
                    roughness: 0.68,
                    ..Material::standard()
                },
            )
        };
        Plates {
            wide: make("Forecourt taxi canopy panel", 384., 128., 69., 65., 248., 65., 86.),
            tall: make("Forecourt taxi post panel", 128., 240., 64., 88., 64., 160., 47.),
        }
    });
    match form {
        TaxiRank::Shelter => plates.wide,
        TaxiRank::Post => plates.tall,
    }
}

fn board(f: &Frame, form: TaxiRank, lod: Lod) {
    let (w, h) = match form {
        TaxiRank::Shelter => (1.2, 0.42),
        TaxiRank::Post => (0.4, 0.75),
    };
    let label = plate(f.batch, form);
    f.block(0., 0., 0., w, h, 0.1, YELLOW);
    for turn in [0., js::PI] {
        let face = Frame::new(f.batch, f.p, f.yaw + turn);
        face.panel(label, 0., 0., 0.0515, w - 0.016, h - 0.018, 0xffffff);
        if lod == Lod::Near {
            for sign in [-1., 1.] {
                face.block(0., sign * (h / 2. - 0.007), 0.052, w, 0.014, 0.015, INK);
                for side in [-1., 1.] {
                    face.face(side * (w / 2. - 0.027), sign * (h / 2. - 0.03), 0.054, 0.009, 0.009, RIM);
                }
            }
        }
    }
}

// Seat the diagonal between two points in the YZ section of one rib.
fn bracket(f: &Frame, x: f64, [a, u]: [f64; 2], [c, v]: [f64; 2], colour: u32) {
    let (rise, run) = (c - a, v - u);
    let rot = *Quaternion::default().set_from_euler(Euler::ordered(run.atan2(rise), f.yaw, 0., Order::YXZ));
    let m = *Matrix4::new().compose(f.at(x, (c + a) * 0.5, (v + u) * 0.5), rot, v3(0.063, rise.hypot(run), 0.058));
    f.batch.add(&UNITS.unit_box, Mat::BASE, &m, colour);
}

/// Incheon public design manual B1-1, B1-3. Overall dimensions follow
/// the schedule, not a measurement at Suwon or Songnae. The frame,
/// glazing, hinges, rail and fastenings are estimates. Place on grade
/// under the centre of the roof or pole. Face +Z toward the kerb.
/// taxi_rank(b, pavement, yaw, seed, lod, TaxiRank::Shelter)
pub fn taxi_rank(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, form: TaxiRank) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let steel = if seed & 1 == 0 { 0x505759 } else { 0x444c50 };
    if form == TaxiRank::Post {
        f.block(0., 0.044, 0., 0.258, 0.088, 0.237, RIM);
        f.block(0., 0.861, 0., 0.113, 1.612, 0.098, steel);
        board(&Frame::new(b, f.at(0., 2.025, 0.), yaw), form, lod);
        if lod == Lod::Near {
            f.block(0., 0.157, 0., 0.153, 0.17, 0.146, steel);
            f.block(0., 1.622, 0., 0.176, 0.059, 0.117, INK);
            for s in [-1., 1.] {
                f.block(0., 0.347 + 0.076 * s, 0., 0.117, 0.022, 0.104, YELLOW);
                for t in [-1., 1.] {
                    f.block(s * 0.099, 0.097, t * 0.088, 0.026, 0.023, 0.026, INK);
                }
            }
        }
        return v3(0.4, 2.4, 0.24);
    }

    // 3 × 1.2 m translucent roof bays and folded front/rear lips.
    let roof = f.at(0., 2.653, 0.);
    b.block(Mat::GLASS, roof.x, roof.y, roof.z, 3.56, 0.041, 2.045, 0xb8d1cf, yaw);
    for s in [-1., 1.] {
        f.block(0., 2.632, s * 1.013, 3.6, 0.116, 0.054, steel);
        f.block(s * 1.771, 2.632, 0., 0.058, 0.116, 1.972, steel);
        if lod == Lod::Near {
            f.block(0., 2.594, s * 1.041, 3.574, 0.018, 0.006, RIM);
            f.block(s * 0.6, 2.661, 0., 0.051, 0.056, 1.972, RIM);
        }
    }
    const BACK: f64 = -0.56;
    for x in [-1.67, 0., 1.67] {
        // Down into the ground, which may fall below one of them.
        f.block(x, 1.255 - FOOT / 2., BACK, 0.116, 2.51 + FOOT, 0.128, steel);
        f.block(x, 2.571, 0., 0.101, 0.13, 2.047, steel);
        bracket(&f, x, [2.227, BACK], [2.551, 0.763], steel);
        bracket(&f, x, [2.227, BACK], [2.555, -0.983], steel);
        if lod == Lod::Near {
            f.block(x, 0.079 - FOOT / 2., BACK, 0.203, 0.158 + FOOT, 0.213, RIM);
            f.block(x, 0.181, BACK, 0.154, 0.055, 0.166, INK);
            f.block(x, 2.239, BACK, 0.159, 0.136, 0.164, RIM);
            for s in [-1., 1.] {
                let pin = f.at(x + s * 0.084, 2.24, BACK);
                let q = *Quaternion::default().set_from_euler(Euler::ordered(0., yaw, js::PI / 2., Order::YXZ));
                let m = *Matrix4::new().compose(pin, q, v3(0.068, 0.018, 0.068));
                b.add(&UNITS.tube, Mat::BASE, &m, 0xb1babb);
            }
        }
    }
    f.block(0., 2.473, BACK, 3.34, 0.11, 0.113, steel);
    for s in [-1., 1.] {
        f.block(-0.835 + s * 0.4, 2.405, BACK, 0.036, 0.115, 0.049, RIM);
    }
    board(&Frame::new(b, f.at(-0.835, 2.19, BACK), yaw), form, lod);
    if lod == Lod::Near {
        for x in [-0.835, 0.835] {
            for y in [0.286, 0.899] {
                f.block(x, y, BACK, 1.6, 0.044, 0.044, RIM);
            }
            for s in [-1., 1.] {
                f.block(x + s * 0.556, 0.593, BACK, 0.034, 0.611, 0.034, steel);
            }
            f.block(x, 2.445, BACK + 0.061, 1.465, 0.028, 0.015, RIM);
        }
    }
    v3(3.6, 2.69 + FOOT, 2.088)
}

#[cfg(test)]
pub(super) fn samples(test: &mut impl FnMut(&str, usize, &dyn Fn(&Batch, Vector3, f64, u32, Lod) -> Vector3)) {
    test("Transit-ExitBand", 150, &|b, p, y, s, l| {
        exit_band(b, p, y, s, l, Totem::Teal, 0x8954a5)
    });
    test("Transit-ExitBandTall", 150, &|b, p, y, s, l| {
        exit_band(b, p, y, s, l, Totem::Black, 0x2b648b)
    });
    test("Transit-TaxiShelter", 1500, &|b, p, y, s, l| {
        taxi_rank(b, p, y, s, l, TaxiRank::Shelter)
    });
    test("Transit-TaxiPost", 600, &|b, p, y, s, l| taxi_rank(b, p, y, s, l, TaxiRank::Post));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn bands_clear_the_station_name_without_replacing_existing_marks() {
        for (kind, lo, hi) in [
            (Totem::Teal, 1.94, 2.17),
            (Totem::Blue, 1.94, 2.17),
            (Totem::Black, 0.10, 1.26),
            (Totem::Grey, 0.10, 1.26),
        ] {
            let b = batch();
            exit_band(&b, v3(0., 0., 0.), 0., 42, Lod::Near, kind, 0x674088);
            let m = b.finish();
            assert!(!m.draws.is_empty());
            for draw in &m.draws {
                let Shape::Standard(g) = &draw.shape else {
                    panic!("expected standard fixture")
                };
                for item in &draw.instances {
                    for v in &g.vertices {
                        let y = v.p().apply_matrix4(item.matrix()).y;
                        assert!((lo..hi).contains(&y));
                    }
                }
            }
        }
        let b = batch();
        for kind in [Totem::Slate, Totem::Amber, Totem::Aqua, Totem::Sky, Totem::Plum] {
            exit_band(&b, v3(0., 0., 0.), 0., 42, Lod::Near, kind, 0x674088);
        }
        assert!(b.finish().draws.is_empty());
    }

    #[test]
    fn taxi_signs_reuse_their_boards_and_keep_the_kerb_clear() {
        for form in [TaxiRank::Shelter, TaxiRank::Post] {
            let fixture = batch();
            let key = plate(&fixture, form);
            for lod in [Lod::Near, Lod::Mid] {
                let b = Batch::new(&fixture.course, &fixture.kit, "rank");
                taxi_rank(&b, v3(0., 0., 0.), 0., 42, lod, form);
                let m = b.finish();
                assert_eq!(
                    m.draws
                        .iter()
                        .filter(|d| d.material == key)
                        .map(|d| d.instances.len())
                        .sum::<usize>(),
                    2
                );
                let mut ground = f64::INFINITY;
                for draw in &m.draws {
                    let Shape::Standard(g) = &draw.shape else {
                        panic!("expected standard fixture")
                    };
                    for item in &draw.instances {
                        for v in &g.vertices {
                            let p = *v.p().apply_matrix4(item.matrix());
                            ground = ground.min(p.y);
                            if form == TaxiRank::Shelter && p.z > 0. {
                                assert!(p.y > 2.1);
                            }
                        }
                    }
                }
                let below = if form == TaxiRank::Shelter { FOOT } else { 0_f64 };
                assert!((ground + below).abs() < 0.00001);
            }
        }
    }
}
