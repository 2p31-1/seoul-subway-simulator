//! The three ways in of Banghak (115), photographs 1108, 2529, 3111, 18464,
//! 27050 and 31353. Ways in 1 and 2 are low sheds at the northern end, on
//! either side of the embankment, whose doors look north along its wall. Way
//! in 3 is a low house on the street at the southern end: a glazed corner over
//! a white parapet, open bays with the gates, and a white stair tower.
//!
//! The doors stand at the OSM nodes 3404991204 to 3404991206. The front of the
//! house keeps the direction of OSM 381670857 and lies 2 m behind its edge,
//! which would reach into the carriageway of the app. All sizes are read from
//! the photographs against the doors.
use super::street_face::{StreetFace, board, chord, entrance_board, panels, spaced};
use crate::canvas::css;
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const CREAM: u32 = 0xe2dfd3;
const WALL: u32 = 0xa9a69d;
const PALE: u32 = 0xc9d3c4;
const EAVE: u32 = 0x3f8fc6;
const FRAME: u32 = 0xb9b8b2;
const BRONZE: u32 = 0x6f655a;
const TRIM: u32 = 0xc3baab;
const PANE: u32 = 0x46555b;
const DARK: u32 = 0x23282a;
/// Half the width of a shed, its eave, and how far it runs back to the platform.
const HALF_SHED: f64 = 2.15;
const LID: f64 = 3.25;
const DEEP: f64 = 14.;

/// Both sheds seen from the north: the left hand is in the east.
fn first(t: f64) -> Frame {
    chord([5845.44, -11382.14], [5841.15, -11381.86], t)
}
fn second(t: f64) -> Frame {
    chord([5866.24, -11384.64], [5861.95, -11384.36], t)
}
/// The street front of the house, from the southern corner northwards.
fn street(t: f64) -> Frame {
    chord([5882.9, -11118.], [5881.23, -11141.94], t)
}
/// Its other side, from below the tracks to the same corner.
fn corner(t: f64) -> Frame {
    chord([5874.81, -11112.11], [5882.9, -11118.], t)
}
/// `name` holds the loose letters of the roof.
pub fn banghak_doors(b: &Batch, name: Option<Mat>) {
    b.on_axis(first, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        shed(&f, -1., "1");
        train_picture(&f);
        if let Some(name) = name {
            // Letters on rails, over the edge of the roof.
            let y = LID + 0.55 + 1.05;
            for h in [-0.72, 0.1, 0.62] {
                f.slab(Mat::STEEL, [-2.4, 2.4], [0.28, 0.34], [y + h - 0.03, y + h + 0.03], 0x6d7476);
            }
            for a in [-2.1, 0., 2.1] {
                f.slab(Mat::STEEL, [a - 0.035, a + 0.035], [0.28, 0.35], [LID + 0.2, y + 0.75], 0x6d7476);
            }
            f.sign(name, 0., 0.42, y, 5.4, 2.025);
        }
    });
    b.on_axis(second, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        shed(&f, 1., "2");
    });
    b.on_axis(street, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        house(&f);
    });
    b.on_axis(corner, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        side(&f);
    });
}
/// One shed, with the wall of the embankment on its `s` side.
fn shed(f: &StreetFace, s: f64, exit: &str) {
    let foot = js::min_of([[-HALF_SHED, 0.], [HALF_SHED, 0.], [-HALF_SHED, -DEEP], [HALF_SHED, -DEEP]].map(|[a, v]| f.ground(a, v))) - 0.5;
    let (jamb, head) = (1.6, 2.72);
    for k in [-1., 1.] {
        let (p, q) = (js::min(k * jamb, k * HALF_SHED), js::max(k * jamb, k * HALF_SHED));
        f.slab(PANEL, [p, q], [-0.35, 0.], [foot, LID], CREAM);
        f.slab(PANEL, [js::min(k * (HALF_SHED - 0.2), k * HALF_SHED), js::max(k * (HALF_SHED - 0.2), k * HALF_SHED)], [-DEEP, -0.35], [foot, LID], CREAM);
    }
    f.slab(PANEL, [-jamb, jamb], [-0.35, 0.], [head, LID], CREAM);
    // Joints of the tiles on the side of the street.
    let out = -s * HALF_SHED;
    for y in js::upto(0.6, LID, 0.6) {
        f.slab(Mat::BASE, [out - 0.008, out + 0.008], [-DEEP, 0.], [y - 0.01, y + 0.01], 0xbab7ab);
    }
    for v in js::upto(1.2, DEEP, 1.2) {
        f.slab(Mat::BASE, [out - 0.008, out + 0.008], [-v - 0.01, -v + 0.01], [foot, LID], 0xbab7ab);
    }
    // Stairs down behind the doors: tiled back wall and its warning.
    f.slab(Mat::BASE, [-HALF_SHED + 0.2, HALF_SHED - 0.2], [-DEEP, 0.], [0., 0.04], 0x77756f);
    f.slab(PANEL, [-HALF_SHED + 0.2, HALF_SHED - 0.2], [-4.2, -4.], [0., LID], 0x8d8270);
    f.slab(Mat::LAMP, [-0.9, 0.9], [-1.9, -1.75], [LID - 0.2, LID - 0.12], 0xf4f1e4);
    let warning = board(f.b, "banghak-steps", [768., 160.], 0.5, |p, w, h| {
        p.set_fill_style(css("#1d4f9e"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#f2c52b"));
        p.begin_path();
        p.move_to(40., h - 24.);
        p.line_to(170., h - 24.);
        p.line_to(105., 24.);
        p.fill();
        p.set_fill_style(css("#fff"));
        spaced(p, "계단주의", [w * 0.6, h * 0.42], h * 0.46, 0.12, w * 0.68);
        spaced(p, "Warning: Steps ahead", [w * 0.6, h * 0.8], h * 0.17, 0., w * 0.68);
    });
    f.sign(warning, 0., -1.3, 1.85, 1.7, 0.354);
    // Steel frame: two panes at the sides, a light above and the open middle.
    f.slab(f.glass(), [-jamb, jamb], [-0.24, -0.2], [2.12, head], PANE);
    for k in [-1., 1.] {
        f.slab(f.glass(), [js::min(k * 0.72, k * jamb), js::max(k * 0.72, k * jamb)], [-0.24, -0.2], [0.06, 2.12], PANE);
        for a in [k * 0.72, k * (jamb - 0.04)] {
            f.slab(Mat::STEEL, [a - 0.04, a + 0.04], [-0.28, -0.14], [0., head], FRAME);
        }
    }
    for y in [2.12, head - 0.04] {
        f.slab(Mat::STEEL, [-jamb, jamb], [-0.28, -0.14], [y - 0.05, y + 0.05], FRAME);
    }
    // Roof with a blue edge, further forward than the wall, on two thin posts.
    let brow = 1.35;
    let (p, q) = (-HALF_SHED - 0.12, HALF_SHED + 0.12);
    f.slab(PANEL, [p, q], [-DEEP, brow - 0.05], [LID, LID + 0.1], 0xd2cfc2);
    f.slab(Mat::PAINT, [p, q], [-DEEP, brow], [LID + 0.1, LID + 0.42], EAVE);
    for a in js::through(p + 0.4, q - 0.3, 0.75) {
        f.slab(Mat::BASE, [a - 0.02, a + 0.02], [0., brow - 0.06], [LID - 0.03, LID], 0xb5b2a6);
    }
    f.slab(Mat::LAMP, [-0.55, 0.55], [0.55, 0.72], [LID - 0.05, LID - 0.01], 0xf4f1e4);
    for a in [p + 0.1, q - 0.1] {
        f.pole(Mat::STEEL, a, brow - 0.12, [f.ground(a, brow) - 0.2, LID], 0.045, 0x9b8f86);
    }
    let sign = entrance_board(f.b, &format!("banghak-way-in-{exit}"), &[("115", "#2a62b8")], ["방학 (도봉구청)", "Banghak", "放鶴"], exit);
    f.box_(Mat::PAINT, 0., 0.05, 2.99, 3.3, 0.4, 0.08, 0x1d4f9e);
    f.sign(sign, 0., 0.095, 2.99, 3.26, 3.26 * 176. / 1536.);
    // Granite sill and the ramp in one half of it.
    f.slab(Mat::BASE, [-jamb, jamb], [-0.3, 1.1], [foot, 0.03], 0xa3a19b);
    if let Some(marks) = banghak_marks(exit) {
        for (i, corners) in marks.into_iter().enumerate() {
            f.quad(Mat::BASE, corners, if i < 2 { 0x285596 } else { 0x37373a }, 1.);
        }
    }
    // Wall of the embankment beside the way: pale below, bare concrete above.
    let a = s * (HALF_SHED + 0.02);
    let wall = |[u, v]: [f64; 2], [low, high]: [f64; 2], thick: f64, color: u32| {
        f.slab(PANEL, [js::min(a, a + s * thick), js::max(a, a + s * thick)], [u, v], [low, high], color);
    };
    let base = js::min(foot, f.ground(a, 12.) - 0.5);
    wall([0., 12.], [base, 2.15], 0.5, PALE);
    wall([-DEEP, 12.], [2.15, 4.9], 0.42, WALL);
    for y in [3.05, 3.95] {
        wall([-DEEP, 12.], [y - 0.02, y + 0.02], 0.4, 0x85827a);
    }
    for v in js::upto(3., 12., 3.) {
        wall([v - 0.02, v + 0.02], [2.15, 4.9], 0.41, 0x85827a);
    }
    f.slab(Mat::PAINT, [js::min(a, a - s * 0.06), js::max(a, a - s * 0.06)], [0.6, 1.1], [1.25, 1.95], 0x27518f);
}
// Exit 2 only (1108, November 2018). Blue glass strips flank the open
// doorway. Five dark strips across the central path are estimated from the
// photograph. Keep the original flat sill, not a second walkable surface.
fn banghak_marks(exit: &str) -> Option<[[[f64; 3]; 4]; 7]> {
    if exit != "2" || crate::material::WEB_LOOK {
        return None;
    }
    Some(std::array::from_fn(|i| {
        if i < 2 {
            // The glass face is at -0.20. Leave 10 mm inside the steel frame.
            let [l, r] = if i == 0 { [-1.51, -0.77] } else { [0.77, 1.51] };
            [[l, -0.196, 1.06], [r, -0.196, 1.06], [r, -0.196, 1.10], [l, -0.196, 1.10]]
        } else {
            let v = 0.12 + (i - 2) as f64 * 0.20;
            [[-0.66, v, 0.034], [-0.66, v + 0.03, 0.034], [0.66, v + 0.03, 0.034], [0.66, v, 0.034]]
        }
    }))
}

#[cfg(test)]
#[test]
fn banghak_two_strips_clear_the_jambs_and_stay_on_the_sill() {
    assert!(banghak_marks("1").is_none() && banghak_marks("3").is_none());
    if crate::material::WEB_LOOK {
        assert!(banghak_marks("2").is_none());
        return;
    }
    let marks = banghak_marks("2").unwrap();
    for (i, corners) in marks.into_iter().enumerate() {
        for [x, v, y] in corners {
            if i < 2 {
                let a = if i == 0 { -x } else { x };
                assert!(a > 0.72 + 0.04 && a < 1.6 - 0.08);
                assert!(v > -0.20 && v < -0.19 && y > 0.06 && y < 2.07);
            } else {
                assert!(x.abs() < 0.72 - 0.04 && v > 0. && v < 1.1);
                assert!(y > 0.03 && y < 0.04);
            }
        }
    }
    for pair in marks[2..].windows(2) {
        assert!(pair[0][1][1] < pair[1][0][1]);
    }
}

/// Way in 1: a train painted on the tiles towards the street.
fn train_picture(f: &StreetFace) {
    let key = board(f.b, "banghak-train", [768., 512.], 0.4, |p, w, h| {
        p.set_fill_style(css("#e9e6da"));
        p.fill_rect(0., 0., w, h);
        // Rails running away, then the car: roof, windows, stripe and skirt.
        let shape = |color: &str, points: &[[f64; 2]]| {
            p.set_fill_style(css(color));
            p.begin_path();
            for (i, [x, y]) in points.iter().enumerate() {
                if i == 0 { p.move_to(x * w, y * h) } else { p.line_to(x * w, y * h) }
            }
            p.fill();
        };
        shape("#9aa79a", &[[0., 0.62], [1., 0.86], [1., 1.], [0., 1.]]);
        shape("#2b4f9a", &[[0.1, 0.3], [0.62, 0.1], [0.62, 0.36], [0.1, 0.44]]);
        shape("#dfe4e6", &[[0.1, 0.44], [0.62, 0.36], [0.62, 0.62], [0.1, 0.6]]);
        shape("#b9343a", &[[0.1, 0.6], [0.62, 0.62], [0.62, 0.86], [0.1, 0.72]]);
        for i in 0..4 {
            let x = 0.14 + i as f64 * 0.12;
            shape("#2a363c", &[[x, 0.45], [x + 0.08, 0.435], [x + 0.08, 0.57], [x, 0.57]]);
        }
        shape("#2b4f9a", &[[0.62, 0.1], [0.86, 0.16], [0.88, 0.36], [0.62, 0.36]]);
        shape("#20292e", &[[0.65, 0.34], [0.85, 0.35], [0.86, 0.58], [0.65, 0.6]]);
        shape("#b9343a", &[[0.62, 0.62], [0.88, 0.6], [0.88, 0.82], [0.62, 0.86]]);
    });
    f.side_sign(key, HALF_SHED + 0.015, -3.2, 1.75, 3., 2., 1.);
}
/// Front of way in 3 on the street, `a` from the corner in the south.
fn house(f: &StreetFace) {
    let (left, right) = (-12., 5.1);
    let floor = 0.34;
    let (head, top) = (3.35, 3.95);
    let foot = js::min_of([left, 0., 12.].map(|a| f.ground(a, 0.))) - 0.6;
    // Roof, its edge, the floor and the wall at the back.
    f.slab(PANEL, [left, right], [-5.4, 0.], [head, top - 0.08], 0xcfcabc);
    f.slab(PANEL, [left, right], [0., 0.22], [head, top], TRIM);
    f.slab(Mat::BASE, [left, right], [0.22, 0.24], [top - 0.1, top], BRONZE);
    f.slab(Mat::BASE, [left, right], [-5.4, 0.], [foot, floor], 0x8d8a83);
    f.slab(PANEL, [left, right], [-5.4, -5.2], [floor, head], CREAM);
    for a in [-5.4, -1.2, 3.] {
        f.slab(Mat::LAMP, [a - 0.7, a + 0.7], [-2.6, -2.44], [head - 0.07, head - 0.02], 0xf4f1e4);
    }
    // Glazed corner over a white parapet.
    let sill = 1.45;
    f.slab(PANEL, [left, -7.9], [-0.25, 0.], [foot, sill], CREAM);
    f.glazing([left, -7.9], -0.02, [sill, head], [0.98, 2.], PANE, BRONZE);
    // Piers with the bays between them.
    let piers = [-7.65, -3.55, 0.75, 4.85];
    for a in piers {
        f.slab(PANEL, [a - 0.25, a + 0.25], [-0.4, 0.06], [foot, head], CREAM);
    }
    for (i, pair) in piers.windows(2).enumerate() {
        let (p, q) = (pair[0] + 0.25, pair[1] - 0.25);
        // Box of the shutter, and guides at both sides.
        f.slab(PANEL, [p, q], [-0.32, -0.02], [head - 0.62, head], 0xb9b3a7);
        for y in js::upto(head - 0.54, head - 0.05, 0.09) {
            f.slab(Mat::BASE, [p, q], [-0.02, -0.012], [y - 0.006, y + 0.006], 0x8f8a80);
        }
        for a in [p + 0.05, q - 0.05] {
            f.slab(Mat::STEEL, [a - 0.05, a + 0.05], [-0.3, -0.02], [floor, head - 0.6], 0xb49b8c);
        }
        if i == 0 {
            // Fare gates just inside.
            for k in js::range_to(0., 4.) {
                let a = p + 0.35 + k * (q - p - 0.7) / 4.;
                f.slab(Mat::STEEL, [a - 0.11, a + 0.11], [-2.6, -1.1], [floor, floor + 1.02], 0x4b5154);
                f.slab(Mat::DIM, [a - 0.05, a + 0.05], [-1.1, -1.09], [floor + 0.78, floor + 0.88], 0x57c06a);
            }
        } else if i == 1 {
            // Rails in the middle, a train board overhead.
            for v in [-1.6, -3.] {
                f.rod([p + 0.5, v, floor + 1.], [q - 0.9, v, floor + 1.], 0.03, 0xc3c7c7);
                for k in js::range_to(0., 3.) {
                    let a = p + 0.5 + k * (q - p - 1.4) / 3.;
                    f.rod([a, v, floor], [a, v, floor + 1.], 0.025, 0xc3c7c7);
                }
            }
            f.slab(Mat::PAINT, [p + 0.7, q - 0.7], [-1.5, -1.38], [head - 1.02, head - 0.68], 0x15181a);
        } else {
            f.slab(PANEL, [p, q], [-0.24, -0.2], [floor, head - 0.6], 0xaaa69d);
            for y in js::upto(floor + 0.1, head - 0.6, 0.1) {
                f.slab(Mat::BASE, [p, q], [-0.2, -0.193], [y - 0.007, y + 0.007], 0x85817a);
            }
        }
        // Two steps up from the street.
        for (deep, y) in [(0.62, floor - 0.17), (0.3, floor)] {
            f.slab(Mat::BASE, [p - 0.5, q + 0.5], [0., deep], [foot, y], 0x9a9790);
        }
    }
    let sign = entrance_board(f.b, "banghak-way-in-3", &[("115", "#2a62b8")], ["방학 (도봉구청)", "Banghak", "放鶴"], "3");
    let (a, y) = (-1.4, head - 0.3);
    f.box_(Mat::PAINT, a, 0.05, y, 3.74, 0.48, 0.12, 0x1d4f9e);
    f.sign(sign, a, 0.115, y, 3.7, 3.7 * 176. / 1536.);
    // White tower of the stairs, and the bare wall on to the platform.
    let high = 5.5;
    let tower = [right, 11.4];
    f.slab(PANEL, tower, [-4.2, 0.35], [foot, high], 0xe9e7df);
    f.slab(PANEL, [right - 0.06, 11.46], [-4.26, 0.41], [high, high + 0.12], TRIM);
    f.slab(PANEL, [9.2, 11.2], [-2.4, -0.2], [high, high + 0.7], 0xe3e1d8);
    for (a, y) in [(6.2, 4.5), (9.9, 4.5), (9.9, 2.6)] {
        f.slab(Mat::BASE, [a - 0.36, a + 0.36], [0.35, 0.37], [y - 0.3, y + 0.3], FRAME);
        f.slab(f.glass(), [a - 0.29, a + 0.29], [0.36, 0.38], [y - 0.23, y + 0.23], DARK);
    }
    panels(f, [11.4, 29.], -0.4, [foot, 3.2], [3., 1.6], 0xcfcdc3, 0xa5a298);
    ramp(f, top);
}
/// Glazed stair above the house, which climbs to the platform behind the tower.
fn ramp(f: &StreetFace, roof: f64) {
    let (near, far) = (-1.2, -4.);
    let line = [[-4.2, 0.], [1.2, 0.], [5.1, 1.5]];
    let (pane, lid) = (1.55, 0.5);
    for pair in line.windows(2) {
        let ([p, g], [q, h]) = (pair[0], pair[1]);
        let (g, h) = (roof + g, roof + h);
        for v in [near, far] {
            f.quad(PANEL, [[p, v, roof - 0.1], [q, v, roof - 0.1], [q, v, h + 0.3], [p, v, g + 0.3]], CREAM, 2.4);
            f.quad(f.glass(), [[p, v, g + 0.3], [q, v, h + 0.3], [q, v, h + pane], [p, v, g + pane]], PANE, 2.4);
            f.quad(PANEL, [[p, v, g + pane], [q, v, h + pane], [q, v, h + pane + lid], [p, v, g + pane + lid]], TRIM, 2.4);
            let n = js::max(2., js::round((q - p) / 1.1));
            for i in js::range_to(0., n) {
                let (a, y) = (p + (q - p) * i / n, g + (h - g) * i / n);
                f.rod([a, v, y + 0.3], [a, v, y + pane], 0.045, BRONZE);
            }
        }
        f.quad(PANEL, [[p, near, g + pane + lid], [q, near, h + pane + lid], [q, far, h + pane + lid], [p, far, g + pane + lid]], 0x4d7f9e, 2.4);
    }
    let (a, g) = (line[0][0], roof);
    f.slab(PANEL, [a - 0.05, a], [far, near], [g - 0.1, g + 0.3], CREAM);
    f.slab(f.glass(), [a - 0.05, a], [far, near], [g + 0.3, g + pane], PANE);
    f.slab(PANEL, [a - 0.05, a], [far, near], [g + pane, g + pane + lid], TRIM);
}
/// Southern side: the parapet, the panes and the roof step down to the left
/// with the stairs below the tracks.
fn side(f: &StreetFace) {
    let line = [[-5., -1.], [-2.6, -1.], [0.4, 0.], [5., 0.]];
    let foot = js::min_of([-5., 0., 5.].map(|a| f.ground(a, 0.))) - 0.6;
    let (sill, head, top) = (1.45, 3.35, 3.95);
    for pair in line.windows(2) {
        let ([p, g], [q, h]) = (pair[0], pair[1]);
        f.quad(PANEL, [[p, 0., foot], [q, 0., foot], [q, 0., sill + h], [p, 0., sill + g]], CREAM, 2.4);
        f.quad(f.glass(), [[p, -0.05, sill + g], [q, -0.05, sill + h], [q, -0.05, head + h], [p, -0.05, head + g]], PANE, 2.4);
        f.quad(PANEL, [[p, 0.2, head + g], [q, 0.2, head + h], [q, 0.2, top + h], [p, 0.2, top + g]], TRIM, 2.4);
        f.rod([p, 0.21, top + g - 0.05], [q, 0.21, top + h - 0.05], 0.04, BRONZE);
        // Roof, a little below the one of the front where they meet.
        for y in [head, top - 0.12] {
            f.quad(PANEL, [[p, 0.2, y + g], [q, 0.2, y + h], [q, -3.4, y + h], [p, -3.4, y + g]], 0xcfcabc, 2.4);
        }
        f.quad(PANEL, [[p, -3.4, foot], [q, -3.4, foot], [q, -3.4, top + h - 0.12], [p, -3.4, top + g - 0.12]], CREAM, 2.4);
        let n = js::max(2., js::round((q - p) / 1.15));
        for i in js::range_to(0., n) {
            let (a, y) = (p + (q - p) * i / n, g + (h - g) * i / n);
            f.rod([a, 0.01, sill + y], [a, 0.01, head + y], 0.05, BRONZE);
        }
        f.rod([p, 0.01, sill + g], [q, 0.01, sill + h], 0.04, BRONZE);
    }
    f.slab(PANEL, [-5.05, -5.], [-3.4, 0.2], [foot, top - 1.], CREAM);
    // Boxes of red logs with shrubs.
    for a in [-3.6, -0.9, 1.8] {
        let y = f.ground(a, 0.85);
        for k in js::range(0., 4.) {
            f.slab(Mat::BASE, [a - 1.05, a + 1.05], [0.5, 1.2], [y + k * 0.13, y + k * 0.13 + 0.115], if k % 2. == 0. { 0x7b302c } else { 0x6c2926 });
        }
        for (o, h) in [(-0.65, 0.3), (0., 0.38), (0.6, 0.27)] {
            f.slab(Mat::BASE, [a + o - 0.32, a + o + 0.32], [0.6, 1.1], [y + 0.5, y + 0.5 + h], 0x55683f);
        }
    }
}
