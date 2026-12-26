//! Wall cases and standees in the interchange. The portrait and bulletin
//! sizes fit the existing prints. Photos 24835, 29523 and 43636 show their
//! frames on the Goldline / Seohae approach, not their positions on B2.
//! Artwork is illustrative. The installer supplies any readable information.
use super::*;

#[derive(Clone, Copy, Debug)]
pub enum Display {
    Directory,
    Poster,
    Direction,
    FareMap,
    Banner,
    Tactile,
}

pub(super) fn size(kind: Display) -> Point {
    match kind {
        Display::Directory => [2.10, 1.30, 0.09],
        Display::Poster => [1.10, 1.58, 0.12],
        Display::Direction => [0.86, 1.50, 0.044],
        Display::FareMap => [4.72, 1.18, 0.10],
        Display::Banner => [0.66, 1.94, 0.48],
        Display::Tactile => [0.84, 1.12, 0.54],
    }
}

fn rectangle([x, y, z]: Point, w: f64, h: f64) -> [Point; 4] {
    let (l, r) = (x - w / 2., x + w / 2.);
    let (b, t) = (y - h / 2., y + h / 2.);
    [[l, b, z], [r, b, z], [r, t, z], [l, t, z]]
}

fn ink(s: &Site<'_>, center: Point, w: f64, h: f64, color: u32) {
    s.quad(Mat::LIGHT, rectangle(center, w, h), color);
}

// Bent sheet-metal moulding. Both rings meet at the outer lip, so the four
// corners mitre without superimposing coplanar boxes. The insert sits 24 mm
// behind the lip. The last layer of ink is flush with the printable plane.
fn case(s: &Site<'_>, [w, h, d]: Point, [u, v]: [f64; 2], body: u32, paper: u32) {
    let y = h / 2.;
    let back = d - 0.03;
    s.block(Mat::STEEL, [0., y, back / 2.], [w, h, back], body);
    let outside = rectangle([0., y, back], w, h);
    let lip = rectangle([0., y, d], w - 0.024, h - 0.024);
    let inside = rectangle([0., y, d - 0.024], u, v);
    for i in 0..4 {
        let j = (i + 1) % 4;
        s.quad(Mat::STEEL, [outside[i], outside[j], lip[j], lip[i]], 0xb8bdbe);
        s.quad(Mat::STEEL, [lip[i], lip[j], inside[j], inside[i]], body);
    }
    s.quad(Mat::LIGHT, inside, paper);
}

// One large illustrated sheet and four smaller clipped notices. No station
// geometry, destinations or timetable values are implied by the colour key.
fn directory(s: &Site<'_>, d: f64) {
    ink(s, [-0.485, 0.65, d - 0.018], 0.91, 1.09, 0xf1eee5);
    ink(s, [-0.485, 1.131, d - 0.012], 0.91, 0.128, 0x325471);
    ink(s, [-0.485, 0.68, d - 0.012], 0.81, 0.67, 0xcad7d5);
    for (i, tone) in [0x954e43, 0x384759, 0x39776c, 0x425160].into_iter().enumerate() {
        let x = 0.262 + (i % 2) as f64 * 0.46;
        let y = 0.932 - (i / 2) as f64 * 0.564;
        ink(s, [x, y, d - 0.018], 0.422, 0.526, 0xefece4);
        ink(s, [x, y + 0.227, d - 0.012], 0.422, 0.072, tone);
    }
    s.detail(|s| {
        for &(x, y, w, h) in
            &[(-0.68, 0.77, 0.34, 0.39), (-0.30, 0.89, 0.30, 0.15), (-0.30, 0.68, 0.30, 0.16), (-0.50, 0.47, 0.70, 0.13)]
        {
            ink(s, [x, y, d - 0.006], w, h, 0x91aaac);
        }
        for i in 0..4 {
            let x = 0.262 + (i % 2) as f64 * 0.46;
            let y = 0.932 - (i / 2) as f64 * 0.564;
            for j in 0..5 {
                let w = if j == 4 { 0.176 } else { 0.33 };
                ink(s, [x - 0.165 + w / 2., y + 0.107 - j as f64 * 0.068, d - 0.012], w, 0.015, 0xb8b4b0);
            }
        }
    });
}

// An original dusk landscape for the light box when no poster is supplied.
fn poster(s: &Site<'_>, d: f64) {
    let point = |x, y, layer| [x, y, d - layer];
    let band = |(x, y), (u, v), layer, color| {
        s.quad(Mat::LIGHT, [point(x, 0.07, layer), point(u, 0.07, layer), point(u, v, layer), point(x, y, layer)], color);
    };
    let sun = |x: f64| (0.034 - x * x).sqrt();
    for pair in [-0.183, -0.16, -0.092, 0., 0.092, 0.16, 0.183].windows(2) {
        let limb = |x: f64, sign: f64| point(x + 0.158, 1.128 + sign * sun(x), 0.018);
        let (x, u) = (pair[0], pair[1]);
        s.quad(Mat::LIGHT, [limb(x, -1.), limb(u, -1.), limb(u, 1.), limb(x, 1.)], 0xffdda1);
    }
    for pair in [(-0.48, 0.86), (-0.264, 1.061), (0.021, 0.802), (0.328, 0.98), (0.48, 0.87)].windows(2) {
        band(pair[0], pair[1], 0.012, 0x617f92);
    }
    for pair in [(-0.48, 0.784), (-0.348, 0.86), (0.103, 0.602), (0.48, 0.807)].windows(2) {
        band(pair[0], pair[1], 0.006, 0x294b5e);
    }
    ink(s, [0., 0.312, d], 0.96, 0.484, 0x1b384e);
    s.detail(|s| {
        for (x, y, w) in [(-0.24, 1.24, 0.29), (-0.15, 1.19, 0.21), (0.36, 1.335, 0.12)] {
            ink(s, [x, y, d - 0.018], w, 0.023, 0xffedcf);
        }
    });
}

// 27561 shows the *type* of two-sheet panel above the ticket machines.
// Its location at this station is uncertain. Fit the five existing machines.
fn fare_map(s: &Site<'_>, d: f64) {
    ink(s, [0., 0.59, d - 0.018], 0.034, 1.088, 0x33373a);
    for x in [-1.16, 1.16] {
        ink(s, [x, 1.036, d - 0.018], 2.28, 0.19, 0x2f333a);
        s.label([x, 1.036, d], 2.18, 0.158);
        for (j, color) in [0x6f9fad, 0x879ba0, 0xa09785].into_iter().enumerate() {
            let y = 0.346 + j as f64 * 0.173;
            let a = x - 0.35 + 0.275 * j as f64;
            ink(s, [(x - 0.98 + a) / 2., y, d - 0.018], a - x + 0.98, 0.03, color);
            s.quad(
                Mat::LIGHT,
                [
                    [a, y - 0.015, d - 0.018],
                    [a + 0.18, y + 0.119, d - 0.018],
                    [a + 0.18, y + 0.149, d - 0.018],
                    [a, y + 0.015, d - 0.018],
                ],
                color,
            );
            ink(s, [(a + 0.18 + x + 0.98) / 2., y + 0.134, d - 0.018], x + 0.80 - a, 0.03, color);
        }
    }
    s.detail(|s| {
        for x in [-1.16, 1.16] {
            for i in 0..5 {
                ink(s, [x - 0.805 + i as f64 * 0.4, 0.146, d - 0.018], 0.265, 0.043, 0x9fa8ac);
            }
        }
    });
}

// Vertical extents of the three parts above the floor.
const FOOT: [f64; 2] = [0., 0.05];
const POST: [f64; 2] = [0.04, 0.12];
const PANEL: [f64; 2] = [0.10, 1.92];

// 31365. Bridge the gap under the framed print with steel posts recessed
// into both the foot and the frame. Register the faces in viewing order.
fn banner(s: &Site<'_>, [w, h, d]: Point) {
    let z = d / 2.;
    let section = |mat, x, [a, b]: [f64; 2], width, depth, color| {
        s.block(mat, [x, (a + b) / 2., z], [width, b - a, depth], color);
    };
    section(Mat::RUBBER, 0., FOOT, w, d, 0x2b2e31);
    for x in [-0.225, 0.225] {
        section(Mat::STEEL, x, POST, 0.05, 0.064, 0x81898c);
    }
    section(Mat::STEEL, 0., PANEL, 0.62, 0.04, 0xb7bbbc);
    section(Mat::RUBBER, 0., [h - 0.034, h], 0.645, 0.058, 0x40474b);
    for sign in [-1., 1.] {
        let corners = rectangle([0., 1.01, z + sign * 0.026], 0.58, 1.74);
        s.quad(Mat::LIGHT, if sign > 0. { corners } else { [corners[1], corners[0], corners[3], corners[2]] }, 0xf2efdf);
    }
    s.label([0., 1.01, z + 0.026], 0.58, 1.74);
    s.label_back([0., 1.01, z - 0.026], 0.58, 1.74);
    s.detail(|s| {
        for x in [-0.306, 0.306] {
            s.block(Mat::STEEL, [x, 1., z], [0.018, 1.81, 0.053], 0x8f9698);
        }
    });
}

// 36890. A tilted blue relief panel on a pale pedestal. Neither the layout
// of the diagram nor the location of this stand is known from the image.
fn tactile(s: &Site<'_>, [w, h, d]: Point) {
    let z = d / 2.;
    for x in [-0.258, 0.258] {
        s.block(Mat::RUBBER, [x, 0.02, z], [0.052, 0.04, 0.44], 0x383a3b);
    }
    s.block(Mat::STEEL, [0., 0.061, z], [0.69, 0.062, d], 0xb7bec1);
    s.block(Mat::PAINT, [0., 0.48, z], [0.213, 0.8, 0.19], 0xb2babc);
    // Sloped collar between the plumb post and the tilted case.
    s.solid(Mat::STEEL, [0., 0.873, z], [[0.238, 0., 0.], [0., 0.15, 0.], [0., -0.126, 0.216]], 0x959ca0);
    let y = h - 0.15;
    s.solid(Mat::STEEL, [0., y, z], [[w, 0., 0.], [0., 0.048, 0.028], [0., -0.252, 0.432]], 0xc5cbcd);
    let surface = |s: &Site<'_>, x: f64, t: f64, width: f64, height: f64, lift: f64, color| {
        let p = |u: f64, v: f64| [x + u * width, y + 0.024 + (t + v * height) * 0.252 + lift, z + 0.014 - (t + v * height) * 0.432];
        s.quad(Mat::PAINT, [p(-0.5, -0.5), p(0.5, -0.5), p(0.5, 0.5), p(-0.5, 0.5)], color);
    };
    surface(s, 0., 0., 0.76, 0.87, 0.006, 0x26446c);
    s.detail(|s| {
        for (x, w) in [(-0.258, 0.144), (-0.054, 0.188), (0.12, 0.09), (0.263, 0.115)] {
            surface(s, x, 0.012, w, 0.204, 0.013, 0x7791a6);
        }
        for t in [-0.245, 0.314] {
            surface(s, 0., t, 0.66, 0.037, 0.013, 0xc9d3d6);
        }
    });
}

pub(super) fn draw(s: &Site<'_>, kind: Display) {
    let dims @ [_, h, d] = size(kind);
    let (opening, body, paper) = match kind {
        Display::Banner => return banner(s, dims),
        Display::Tactile => return tactile(s, dims),
        Display::Directory => ([2., 1.21], 0x808789, 0x646b6e),
        Display::Poster => ([0.96, 1.44], 0x343c43, 0xe99577),
        Display::Direction => ([0.81, 1.45], 0x454d52, 0x30363f),
        Display::FareMap => ([4.62, 1.09], 0x45494d, 0xe8e8e2),
    };
    case(s, dims, opening, body, paper);
    if !matches!(kind, Display::FareMap) {
        s.label([0., h / 2., d], opening[0], opening[1]);
    }
    match kind {
        Display::Directory => directory(s, d),
        Display::Poster => poster(s, d),
        Display::Direction => {
            // The independent wall plate in 53920 has four coloured rows.
            // It is distinct from the black and yellow board on the pier.
            for (i, color) in [0xa58b69, 0x287cb9, 0x9a7147, 0x739947].into_iter().enumerate() {
                ink(s, [0., 0.865 - i as f64 * 0.24, d - 0.016], 0.81, 0.24, color);
            }
        }
        Display::FareMap => fare_map(s, d),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramp_cases_clear_the_upper_rail_and_ceiling_at_both_ends() {
        let [w, h, _] = size(Display::Poster);
        let rise = (10.7 - 7.665) / 4.;
        for run in [8.8, 8.5] {
            let change = rise * w / (2. * run);
            // A horizontal case mounted 1.02 m over the centre of the ramp.
            assert!(1.02 - change - (0.88 + 0.02) > 0.07);
            assert!(3.10 - change - (1.02 + h) > 0.45);
        }
    }

    #[test]
    fn both_gate_stands_are_connected_and_clear_of_the_pier() {
        let [w, h, d] = size(Display::Banner);
        let parts = [FOOT, POST, PANEL, [h - 0.034, h]];
        for pair in parts.windows(2) {
            assert!(pair[0][0] < pair[1][0] && pair[1][0] < pair[0][1] && pair[0][1] < pair[1][1]);
        }
        assert!(PANEL[0] < 1.01 - 0.87 && PANEL[1] > 1.01 + 0.87);
        assert!(0.026 + LABEL_GAP < d / 2.);
        let west_tip = -120. - 0.825 - 0.74;
        assert!(west_tip - (-122.44 + d) > 0.39);
        assert!(12.02 - 11.28 - w > 0.079);
    }

    #[test]
    fn panel_is_over_the_bank_of_five_and_the_turn_remains_clear() {
        let [w, h, _] = size(Display::FareMap);
        assert!(w <= 5. * 0.95 && w / 2. > 1.16 + 2.18 / 2.);
        let bottom = 2.14;
        assert!(bottom - 2.05 > 0.08 && bottom + h < 4.2);
        let [_, h, d] = size(Display::Direction);
        assert!(0.62 + h < 2.8 && -168.4 - (-170.2 + d + LABEL_GAP) > 1.74);
    }
}
