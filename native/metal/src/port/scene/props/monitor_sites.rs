//! Only the direction shown in each cab recording is represented.
use super::*;
use crate::course::Platform;
use crate::material::{Surfaces, WEB_LOOK};
use crate::scene::stop_guide::{INDICATOR_FOOT, indicator_distance};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Style {
    /// Floor cabinet with the door table over two camera screens.
    Cabinet,
    /// The same with a blue screen without a picture at the bottom.
    Blue,
    Status,
    /// Two screens on a post, with this one above the camera screen.
    Pair(Split),
    /// Sindorim: three screens on a post, the door table at the bottom.
    Stack,
    /// Line 5: four camera screens under the ceiling, over the indicator, and
    /// the door table on a cabinet below it. A mirror stands beside.
    Grid,
    /// Banghwa: two camera screens side by side instead of four.
    Row,
    /// Line 8: three camera screens in a black frame.
    Hung,
    /// Gyeonggang Line below ground: a flat board with a large camera screen
    /// over a small door table.
    Board,
    /// The same in the open, on a wide white foot and under a black hood.
    Hood,
    /// Seohae Line: one wide camera screen right under the indicator.
    Wide,
}
impl Style {
    /// From the top down, except on `status`.
    fn screens(self) -> &'static [Split] {
        match self {
            Self::Cabinet => &[Split::Cars, Split::Quad, Split::Quad],
            Self::Blue => &[Split::Cars, Split::Quad, Split::Spare],
            Self::Status => &[Split::Quad, Split::Single, Split::Cars],
            Self::Pair(Split::Cars) => &[Split::Cars, Split::Quad],
            Self::Pair(_) => &[Split::Quad, Split::Quad],
            Self::Stack => &[Split::Spare, Split::Quad, Split::Cars],
            Self::Grid => &[Split::Single, Split::Single, Split::Single, Split::Single, Split::Cars],
            Self::Row => &[Split::Single, Split::Single, Split::Cars],
            Self::Hung => &[Split::Single, Split::Single, Split::Single],
            Self::Board | Self::Hood => &[Split::Quad, Split::Cars],
            Self::Wide => &[Split::Single],
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bank {
    base: u32,
    style: Style,
    /// The screens stand nearer than the indicator instead of under it.
    apart: bool,
}
/// How far nearer, est.
const APART: f64 = 1.1;
/// Top of what stands right under the indicator. At Hanyang Univ. (267 s) a
/// cabinet of 2.05 m ends just below it, but here the lintel of the screen
/// doors keeps the indicator lower, so these are cut short instead.
const UNDER: f64 = INDICATOR_FOOT - 0.011;

impl Bank {
    fn select(line: &str, dir: f64, stop: &str) -> Option<Self> {
        // https://www.youtube.com/watch?v=gPu-4oOsXZc&t=1485s
        // Outer loop, seconds in the order of the codes. The number of
        // screens was counted in these frames. No opposite-side inference.
        // 210 to 215 are against the light and stay without.
        let (style, apart) = match (line, stop) {
            // The table is over two camera screens, all under the indicator.
            ("K2",
             "201"|"204"|"205"|"206"|"207"|"208"|"209" // 846,660,588,510,435,349,267 s
            |"216"|"217"|"218"|"224"|"225"|"227" // 3486,3399,3315,2793,2661,2421 s
            |"228"|"229"|"231"|"232" // 2341,2260,2051,1967 s
            |"235"|"237"|"243") if dir<0. => (Style::Cabinet, false), // 1654,1484,936 s
            ("K2","230"|"233"|"239"|"240"|"242") if dir<0. => (Style::Cabinet, true), // 2172,1876,1276,1161,1010 s
            ("K2","221") if dir<0. => (Style::Blue, false), // 3018 s
            ("K2","219") if dir<0. => (Style::Status, false), // 3240–3246 s
            ("K2","202"|"203") if dir<0. => (Style::Pair(Split::Quad), false), // 781,717 s
            ("K2","220"|"226"|"236") if dir<0. => (Style::Pair(Split::Cars), false), // 3146,2550,1579 s
            ("K2","222"|"223"|"238"|"241") if dir<0. => (Style::Pair(Split::Cars), true), // 2947,2860,1355,1083 s
            ("K2","234") if dir<0. => (Style::Stack, true), // 1750 s
            // https://www.youtube.com/watch?v=kpXvZb3JV1s&t=489s
            // Mia to Hansung University, 93, 222, 354, 489 and 600 s. Three
            // screens at the last three, the lowest one blue.
            ("K4","415"|"416"|"417"|"418"|"419") if dir>0. => (Style::Blue, false),
            // Jichuk from Samsong, 120 s: the table over two dark camera screens
            // on a cabinet past the end of the screen doors.
            // https://www.youtube.com/watch?v=-9OR7YaHIpM&t=120s
            ("K3","319") if dir>0. => (Style::Cabinet, false),
            // Banwol, 195 and 198 s: two screens on a post past the end of the
            // screen doors, turned to the cab. Their pictures were dark.
            // https://www.youtube.com/watch?v=w82nya1_t0c&t=198s
            ("K4","447") if dir<0. => (Style::Pair(Split::Quad), true),
            // The following were read at one frame each, three seconds apart.
            // https://www.youtube.com/watch?v=p3wff0ANmMo&t=180s
            ("K1"|"K1S"|"K1D","133") if dir<0. => (Style::Cabinet, false),
            // https://www.youtube.com/watch?v=eQgkIcObkxY&t=150s
            ("K5"|"K5M","511"|"512") if dir<0. => (Style::Grid, false), // 279,150 s
            ("K5"|"K5M","510") if dir<0. => (Style::Row, false), // 420 s
            // https://www.youtube.com/watch?v=NNj2ehp9ba8&t=114s
            // Trial run before the opening. 808 was seen from the side only.
            ("K8","805"|"806"|"807"|"809") if dir>0. => (Style::Hung, true), // 63,114,141,273 s
            // https://www.youtube.com/watch?v=y1SC3C0GhiI&t=1062s
            // The other cabinets of this line hide their screens.
            ("Kh","K414") if dir>0. => (Style::Board, true), // 1062 s
            ("Kh","K413") if dir>0. => (Style::Hood, true), // 774 s
            // https://www.youtube.com/watch?v=Ym81vVETkzY&t=12s
            // Sosa to Wonsi before the opening in 2018, 12, 45, 60, 78, 87,
            // 96, 108, 117, 126 and 135 s. Sosaeul and Siheung Daeya were
            // not seen. The screen of Sinhyeon may be split in two.
            ("Ki","S16"|"S19"|"S20"|"S22"|"S23"|"S24"|"S25"|"S26"|"S27"|"S28") if dir>0. => (Style::Wide, false),
            _ => return None,
        };
        // Up to five screens each.
        let number = stop.trim_start_matches(|c: char| !c.is_ascii_digit()).parse::<u32>().ok()?;
        Some(Self { base: number * 8, style, apart })
    }
    /// Whether the trains of a line have any at a station.
    #[cfg(test)]
    pub(crate) fn at(line: &str, dir: f64, stop: &str) -> bool {
        Self::select(line, dir, stop).is_some()
    }
    /// How much nearer than the indicator, and how far from the edge.
    fn place(self) -> [f64; 2] {
        match self.style {
            Style::Grid | Style::Row => [0., 0.66],
            Style::Hood => [APART, 0.66],
            _ if self.apart => [APART, 0.42],
            _ => [0., 0.23],
        }
    }

    /// Whether the screens stand right under the indicator.
    fn under(self) -> bool {
        !self.apart && !matches!(self.style, Style::Status | Style::Grid | Style::Row)
    }

    /// Keep the stop indicator itself live. Mount the camera pair against
    /// its post, slightly further onto the platform than the front rim.
    pub(crate) fn fit(b: &Batch, st: &Platform, indicator: Option<Mat>) -> Option<Self> {
        let c = &b.course;
        let bank = Self::select(&c.line.code, c.dir, &st.stop.code)?;
        if st.absent || !b.uses(indicator?) {
            return None;
        }
        let [near, aside] = bank.place();
        let d = indicator_distance(c, st) - near;
        // Those that stand nearer leave the view of the indicator free.
        let p = b.coord(d, st.side * (st.edge + aside), c.line.train.floor - 0.026);
        let yaw = b.frame(d).yaw - st.side * b.layout_sign(d) * 0.71;
        super::placing::platform::overhead::held(b, "monitors", d, st.side * (st.edge + aside), v3(p.x, p.y + 1.2, p.z));
        add_detail(b, v3(p.x, p.y + 1.2, p.z), "Platform monitors", |b, lod| {
            bank.draw(b, p, yaw, lod);
        });
        Some(bank)
    }

    pub(crate) fn update(self, kit: &Surfaces, old: f64, open: f64) {
        for (i, split) in self.style.screens().iter().enumerate() {
            update_cctv(kit, self.base + i as u32, *split, old, open);
        }
    }

    fn draw(self, b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
        let f = Frame::new(b, p, yaw);
        let low = self.under();
        match self.style {
            Style::Cabinet | Style::Blue => cabinet(b, &f, self.base, lod, matches!(self.style, Style::Blue), low),
            Style::Status => status(b, &f, self.base, lod),
            Style::Pair(_) | Style::Stack => post(b, &f, self.base, lod, self.style.screens(), low),
            Style::Grid => ceiling(b, &f, self.base, lod, 2),
            Style::Row => ceiling(b, &f, self.base, lod, 1),
            Style::Hung => hung(b, &f, self.base, lod),
            Style::Board => board(b, &f, self.base, lod, false),
            Style::Hood => board(b, &f, self.base, lod, true),
            Style::Wide => wide(b, &f, self.base, lod),
        };
    }
}

// Euljiro 1-ga, 781 s, and Sindorim, 1750 s: screens in thin cases, one over
// the other on a post at the end of the platform. Sizes are estimates.
pub(super) fn post(b: &Batch, f: &Frame<'_>, seed: u32, lod: Lod, screens: &[Split], low: bool) -> Vector3 {
    let high = if low { UNDER } else { 2.04 };
    let top = high - 0.18;
    let last = top - 0.36 * (screens.len() - 1) as f64;
    f.block(0., high / 2., -0.13, 0.07, high, 0.07, 0x62696a);
    f.block(0., 0.012, -0.13, 0.24, 0.024, 0.24, 0x545451);
    for (i, split) in screens.iter().enumerate() {
        let y = top - 0.36 * i as f64;
        let screen = super::monitor::feed(b, seed + i as u32, *split, 0.);
        f.block(0., y, -0.03, 0.486, 0.35, 0.12, 0x7b8081);
        f.block(0., y, 0.033, 0.468, 0.33, 0.012, 0x21262a);
        f.panel(screen, 0., y, 0.040, 0.432, 0.29, 0xffffff);
        if lod == Lod::Near {
            f.block(0., y + 0.178, 0.02, 0.50, 0.008, 0.17, 0x5a6061);
            for side in [-1., 1.] {
                f.face(side * 0.226, y - 0.155, 0.040, 0.007, 0.007, 0xaaaaaa);
            }
        }
    }
    if lod == Lod::Near {
        // Terminal box and the cable down the post.
        f.block(0., last - 0.42, -0.09, 0.16, 0.22, 0.08, 0x9a9b92);
        f.block(0.045, (last - 0.5) / 2., -0.13, 0.018, last - 0.5, 0.018, 0x272929);
    }
    v3(0.50, high + 0.01, 0.36)
}

/// One screen of w × h with its rim, the glass at z.
fn screen(b: &Batch, f: &Frame<'_>, seed: u32, split: Split, at: [f64; 3], size: [f64; 2]) {
    let ([x, y, z], [w, h]) = (at, size);
    f.block(x, y, z - 0.008, w + 0.03, h + 0.03, 0.012, 0x21262a);
    f.panel(super::monitor::feed(b, seed, split, 0.), x, y, z, w, h, 0xffffff);
}

// Gimpo Airport, 150 s, Gaehwasan, 279 s, and Banghwa, 420 s. Sizes are
// estimates from the screens beside the 582 mm wide indicator.
pub(super) fn ceiling(b: &Batch, f: &Frame<'_>, seed: u32, lod: Lod, rows: u32) -> Vector3 {
    let near = lod == Lod::Near;
    if !near {
        // One case for all the screens.
        let high = rows as f64 * 0.34;
        f.block(0., 2.09 + high / 2., -0.06, 0.87, high - 0.01, 0.09, 0x2b3032);
    }
    for i in 0..rows * 2 {
        let (x, y) = ((i % 2) as f64 * 0.44 - 0.22, 2.26 + (rows - 1 - i / 2) as f64 * 0.34);
        if near {
            f.block(x, y, -0.06, 0.43, 0.33, 0.09, 0x2b3032);
        }
        screen(b, f, seed + i, Split::Single, [x, y, 0.], [0.39, 0.29]);
    }
    let top = 2.26 + (rows as f64 - 0.5) * 0.34;
    f.block(0., 1.04, -0.17, 0.08, 2.08, 0.06, 0x62696a);
    // The table on a pale blue cabinet.
    f.block(0., 0.68, -0.08, 0.56, 1.36, 0.26, 0xa9c4c6);
    screen(b, f, seed + rows * 2, Split::Cars, [0., 1.16, 0.066], [0.44, 0.27]);
    if near {
        for x in [-0.22, 0.22] {
            f.block(x, (2.05 + top) / 2., -0.13, 0.04, top - 2.05, 0.04, 0x62696a);
        }
        f.block(0., 2.08, -0.13, 0.62, 0.05, 0.05, 0x62696a);
        f.block(0., 0.02, -0.08, 0.58, 0.04, 0.28, 0x545451);
        f.block(0., 1.366, -0.08, 0.58, 0.014, 0.28, 0x7f9698);
        f.face(0., 0.52, 0.051, 0.48, 0.80, 0x9ab6b8);
        f.block(0.19, 0.55, 0.055, 0.03, 0.09, 0.012, 0x55554e);
    }
    // The mirror for the driver on its orange post, away from the edge.
    f.block(0.44, 0.52, -0.17, 0.05, 1.04, 0.05, 0xd0622a);
    if near {
        f.block(0.44, 1.16, -0.16, 0.24, 0.30, 0.03, 0x3a3d3e);
        f.panel(Mat::STEEL, 0.44, 1.16, -0.143, 0.21, 0.27, 0xc9d2d4);
    }
    v3(1.12, top + 0.02, 0.33)
}

// Donggureung, 114 s. The frame begins above the railing behind the last
// screen door. What carries it is not seen; a post is assumed.
pub(super) fn hung(b: &Batch, f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    f.block(0., 1.72, -0.04, 0.50, 1.10, 0.08, 0x17191b);
    f.block(0., 1.13, -0.11, 0.07, 2.26, 0.06, 0x3c4042);
    f.block(0., 0.012, -0.11, 0.24, 0.024, 0.24, 0x3c4042);
    for i in 0..3 {
        screen(b, f, seed + i, Split::Single, [0., 2.07 - 0.35 * i as f64, 0.018], [0.42, 0.29]);
    }
    if lod == Lod::Near {
        for y in [1.19, 2.25] {
            f.block(0., y, 0.004, 0.50, 0.02, 0.02, 0x4a4f51);
        }
        f.block(0.045, 0.6, -0.11, 0.018, 1.1, 0.018, 0x1d1f20);
    }
    v3(0.50, 2.28, 0.27)
}

// Seonbu, 108 s, and Choji, 117 s, seen in small frames. The screen is as
// wide as the indicator right above it. Its height is assumed. The post of the
// indicator stands right behind it and carries it.
pub(super) fn wide(b: &Batch, f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    let y = UNDER - 0.2;
    f.block(0., y, -0.04, 0.60, 0.40, 0.09, 0x33383a);
    if WEB_LOOK {
        f.block(0., UNDER / 2., -0.12, 0.07, UNDER, 0.07, 0x7b8183);
    }
    f.block(0., 0.012, -0.12, 0.24, 0.024, 0.24, 0x545451);
    screen(b, f, seed, Split::Single, [0., y, 0.02], [0.56, 0.35]);
    if lod == Lod::Near {
        f.block(0., UNDER + 0.005, -0.03, 0.62, 0.01, 0.12, 0x4a4f51);
        if WEB_LOOK {
            f.block(0.045, 0.6, -0.12, 0.018, 1.1, 0.018, 0x1d1f20);
        }
    }
    v3(0.62, UNDER + 0.01, 0.30)
}

// Chowol, 1062 s, and Gyeonggi Gwangju, 774 s. The upper screen is about
// twice as high as the lower one. Sizes are estimates.
pub(super) fn board(b: &Batch, f: &Frame<'_>, seed: u32, lod: Lod, hood: bool) -> Vector3 {
    f.block(0., 1.05, -0.09, 0.62, 2.10, 0.14, 0xc9ccca);
    let high = if hood { 0.30 } else { 0.48 };
    screen(b, f, seed, Split::Quad, [0., 1.68, 0.], [0.46, high]);
    screen(b, f, seed + 1, Split::Cars, [0., 1.24, 0.], [0.34, 0.22]);
    if hood {
        // Open in front and below, with cheeks that taper downwards.
        f.block(0., 2.00, 0.13, 0.66, 0.03, 0.32, 0x1a1c1e);
        for side in [-1., 1.] {
            f.block(side * 0.318, 1.75, 0.13, 0.024, 0.50, 0.32, 0x1a1c1e);
            if lod == Lod::Near {
                f.block(side * 0.318, 1.36, 0.05, 0.024, 0.30, 0.16, 0x1a1c1e);
            }
        }
        // The foot widens in steps.
        for (y, w, d) in [(0.11, 0.86, 0.46), (0.33, 0.78, 0.36), (0.55, 0.70, 0.26)] {
            f.block(0., y, -0.09, w, 0.22, d, 0xd9dbd8);
        }
    }
    if lod == Lod::Near && !hood {
        for y in [0.08, 0.98] {
            f.face(0., y, -0.018, 0.60, 0.008, 0x8d918f);
        }
    }
    v3(if hood { 0.86 } else { 0.62 }, 2.10, if hood { 0.62 } else { 0.21 })
}

// Hanyang Univ., 267 s, and Sungshin Women's University, 489 s. Three screens
// fill the upper half. Their centres are at 0.91, 0.71 and 0.52 of the height
// in the frame at 267 s. The width comes from the 582 mm wide guide. Not a
// surveyed equipment size.
// Local origin is on the platform under the guide centre, +Z faces the cab.
const ROWS: [f64; 3] = [1.86, 1.46, 1.06];
/// Right under the indicator, one close to the other to stay above the desk.
const LOW_ROWS: [f64; 3] = [UNDER - 0.165, UNDER - 0.473, UNDER - 0.781];
pub(super) fn cabinet(b: &Batch, f: &Frame<'_>, seed: u32, lod: Lod, blue: bool, low: bool) -> Vector3 {
    let enamel = if blue { 0xd7d3bd } else { 0xb3b6b4 };
    let (rows, high) = if low { (LOW_ROWS, UNDER) } else { (ROWS, 2.075) };
    // The door fills what the screens leave.
    let (door, tall) = if low { (0.355, 0.49) } else { (0.465, 0.710) };
    f.block(0., (high + 0.023) / 2., -0.119, 0.590, high - 0.023, 0.320, enamel);
    f.block(0., 0.017, -0.12, 0.57, 0.034, 0.299, 0x545451);
    let screens = if blue { Style::Blue } else { Style::Cabinet }.screens();
    for (y, (i, split)) in rows.into_iter().zip(screens.iter().enumerate()) {
        let screen = super::monitor::feed(b, seed + i as u32, *split, 0.);
        f.block(0., y, 0.043, 0.485, 0.304, 0.012, 0x393b37);
        f.panel(screen, 0., y, 0.050, 0.456, 0.265, 0xffffff);
    }
    f.face(0., door, 0.043, 0.552, tall, 0x565750);
    f.face(0., door, 0.044, 0.545, tall - 0.008, enamel);
    if lod == Lod::Near {
        // Quarter-turn latch, hinge leaves, louvred skirt and rain lip.
        f.block(-0.164, 0.326, 0.049, 0.039, 0.097, 0.011, 0x55554e);
        f.block(-0.164, 0.344, 0.056, 0.015, 0.050, 0.006, 0x999b95);
        for y in [0.207, door + tall / 2. - 0.107] {
            f.block(0.273, y, 0.044, 0.017, 0.057, 0.013, 0xa5a99f);
        }
        for j in -7..=7 {
            f.face(j as f64 * 0.025, 0.071, 0.043, 0.009, 0.042, 0x69685d);
        }
        f.block(0., high + 0.003, -0.114, 0.60, 0.012, 0.337, 0xb7b5a8);
        for y in rows {
            for side in [-1., 1.] {
                f.face(side * 0.235, y, 0.051, 0.007, 0.007, 0xa1a09b);
            }
        }
    }
    v3(0.60, high + 0.01, 0.344)
}

// Samseong, 3240 s. Three stacked bezels and an outboard green lamp.
// Width, pitch and terminal box dimensions are estimates from the image.
pub(super) fn status(b: &Batch, f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    f.block(0., 0.94, -0.055, 0.504, 1.229, 0.164, 0x62696a);
    f.block(-0.258, 1.062, -0.031, 0.048, 0.171, 0.09, 0x33393b);
    f.panel(Mat::LIGHT, -0.258, 1.062, 0.015, 0.031, 0.122, 0x68edb1);
    for (i, split) in [Split::Quad, Split::Single, Split::Cars].into_iter().enumerate() {
        let y = [0.94, 0.543, 1.337][i];
        let screen = super::monitor::feed(b, seed + i as u32, split, 0.);
        f.block(0., y, 0.033, 0.486, 0.382, 0.021, 0x21262a);
        f.panel(screen, 0., y, 0.045, 0.432, 0.32, 0xffffff);
        if lod == Lod::Near {
            f.face(0., y - 0.177, 0.045, 0.05, 0.004, 0x858e90);
            for side in [-1., 1.] {
                f.face(side * 0.231, y + 0.177, 0.045, 0.008, 0.008, 0xaaaaaa);
                f.face(side * 0.231, y - 0.177, 0.045, 0.008, 0.008, 0xaaaaaa);
            }
        }
    }
    if lod == Lod::Near {
        f.block(0., 0.957, -0.152, 0.074, 1.125, 0.048, 0x525755);
        f.block(0.094, 0.219, -0.093, 0.113, 0.184, 0.095, 0x9a9b92);
        for side in [-1., 1.] {
            b.rod(
                Mat::BASE,
                f.at(0.06 * side, 0.33, -0.072),
                f.at(0.021 * side, 0.042, -0.14),
                0.006,
                0x272929,
                0.,
            );
        }
    }
    v3(0.54, 1.56, 0.226)
}

#[test]
fn monitored_platforms_are_direction_specific() {
    use crate::course::Course;
    use crate::seoul::network::{Database, departure};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    let mut left = None;
    let four = [("K4", 1., 5), ("K4", -1., 1)];
    let others = [("K1", -1., 1), ("K3", 1., 1), ("K5", -1., 3), ("K8", 1., 4), ("Kh", 1., 2), ("Ki", 1., 10)];
    for (line, dir, want) in [("K2", -1., 37)].into_iter().chain(four).chain(others) {
        let start = if dir > 0. || line == "K2" { 0 } else { db.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(&db, line, start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let mut seen = std::collections::BTreeSet::new();
        let mut sides = std::collections::BTreeMap::new();
        for st in &c.stations {
            let Some(bank) = Bank::select(line, dir, &st.stop.code) else {
                continue;
            };
            seen.insert(st.stop.code.as_str());
            assert!(Bank::select(line, -dir, &st.stop.code).is_none());
            let b = Batch::new(&c, &kit, "platform");
            assert!(Bank::fit(&b, st, None).is_none());
            crate::scene::stop_guide::fit_stop_guide(&b, st, Mat::PAINT, Some((Mat::LIGHT, crate::scene::geometry::WHITE)));
            let mounted = Bank::fit(&b, st, Some(Mat::LIGHT)).unwrap();
            let model = b.finish();
            assert_eq!(mounted.base, bank.base);
            // Each model must stay outside the swept vehicle, even on the
            // rail-facing lower corner of a canted box. Probe all vertices.
            let d = indicator_distance(&c, st) - bank.place()[0];
            let axis = c.frame(d);
            let side = st.side * c.layout_sign(d);
            let extent = c.length_of_car * 0.5;
            let mut body = c.line.train.width * 0.5;
            for step in -20..=20 {
                let z = step as f64 * extent / 20.;
                body = body.max(c.body_edge(c.shift(d, z), z, st.side, None));
            }
            let mut nearest = f64::INFINITY;
            for draw in model.draws.iter().filter(|d| d.range.is_some()) {
                let crate::model::Shape::Standard(g) = &draw.shape else {
                    unreachable!()
                };
                for instance in &draw.instances {
                    let m = instance.matrix();
                    for v in &g.vertices {
                        let q = *v.p().apply_matrix4(m);
                        let lateral = axis.flat(-(q.x - axis.x) * axis.dz + (q.z - axis.z) * axis.dx) * side;
                        nearest = nearest.min(lateral);
                    }
                }
            }
            println!(
                "monitor {} direction {} side {} train clearance {:.3} m",
                st.stop.code,
                dir,
                side,
                nearest - body
            );
            assert!(nearest > body, "{} train clearance", st.stop.code);
            assert_eq!(model.signs.len(), 2 * mounted.style.screens().len());
            // The driver has every screen in front, at less than 60° to the
            // side and square enough to read, above the desk.
            let train = &c.line.train;
            let eye = crate::train::crew_window::korean_eye(train);
            let at = c.frame(c.shift(st.d, c.half_train - train.length / 2. - eye.z));
            let (sin, cos) = (at.dx, at.dz);
            let from = v3(at.x - at.dz * at.onto(eye.x), at.y + eye.y, at.z + at.dx * at.onto(eye.x));
            for draw in &model.draws {
                if !model.signs.contains(&draw.material) {
                    continue;
                }
                for instance in &draw.instances {
                    let m = instance.matrix();
                    let centre = *v3(0., 0., 0.).apply_matrix4(m);
                    let out = *v3(0., 0., 1.).apply_matrix4(m).sub(centre);
                    let ray = *centre.clone().sub(from);
                    let ahead = ray.x * sin + ray.z * cos;
                    let aside = js::abs(ray.z * sin - ray.x * cos);
                    assert!(ahead > 1.5 && aside < ahead * 1.73, "{} is {ahead:.2} m ahead, {aside:.2} m aside", st.stop.code);
                    let facing = -out.dot(ray) / (out.length() * ray.length());
                    assert!(facing > 0.5, "{} faces away: {facing:.2}", st.stop.code);
                    assert!(centre.y > from.y - 1.2 && centre.y < from.y + 1.2, "{}: {:.2}", st.stop.code, centre.y - from.y);
                }
            }
            sides.insert(st.stop.code.clone(), side);
            assert!(
                model
                    .draws
                    .iter()
                    .any(|d| d.range.is_some_and(|r| r.near == 25. && r.far == 80.))
            );
            assert!(
                model
                    .draws
                    .iter()
                    .any(|d| d.range.is_some_and(|r| r.near == 0. && r.far == 25.))
            );
            mounted.update(&kit, 0., 1.);
            for k in model.signs {
                kit.drop_sign(k);
            }
        }
        assert_eq!(seen.len(), want);
        // On which side of the driver they stand in the same frames. Samseong
        // is on the left.
        let left = *left.get_or_insert_with(|| sides["219"]);
        for (code, side) in sides {
            let expected = match &*code {
                "415" | "416" => continue, // not recorded
                "201" | "219" | "228" | "229" | "230" | "234" | "239" | "241" | "243" => true,
                // 354 s and 600 s of the recording of line 4.
                "319" | "417" | "419" | "447" | "510" | "K413" | "K414" => true,
                code if code.starts_with('S') => true,
                _ => false,
            };
            assert_eq!(side == left, expected, "{code}");
        }
    }
}

/// The indicator and the screens of every station look at the cab, both while
/// the train comes in and where it stops, in both directions of every line.
/// Neither the indicator nor what stands under it may reach up into the lintel
/// of the screen doors.
#[test]
fn indicators_and_screens_face_the_cab_everywhere() {
    use crate::course::Course;
    use crate::scene::geometry::WHITE;
    use crate::scene::stop_guide::fit_stop_guide;
    use crate::seoul::network::{Database, departure, seoul_network};
    // The indicator hung this high before any screens stood under it.
    const LINTEL: f64 = 2.06;
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    let (mut count, mut screens, mut worst, mut wrong) = (0, 0, f64::INFINITY, vec![]);
    for line in seoul_network(&db).iter() {
        let key = &*line.code;
        for dir in [1., -1.] {
            let start = if dir > 0. || key == "K2" { 0 } else { line.stops.len() - 1 };
            let (plan, tracks) = departure(&db, key, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let train = &c.line.train;
            let eye = crate::train::crew_window::korean_eye(train);
            for st in c.stations.iter().filter(|st| !st.absent) {
                let b = Batch::new(&c, &kit, "platform");
                fit_stop_guide(&b, st, Mat::PAINT, Some((Mat::LIGHT, WHITE)));
                let bank = Bank::fit(&b, st, Some(Mat::LIGHT));
                // Others stand clear of it: on their own posts, or behind the last screen door.
                let apart = bank.is_some_and(|bank| !bank.under());
                let model = b.finish();
                let name = format!("{key} {dir:+} {} {}", st.stop.code, st.stop.name);
                let floor = c.frame(indicator_distance(&c, st)).y + train.floor - 0.026;
                // Stopped, and while the first numbers show.
                let eyes = [0., 10., 20.].map(|back| {
                    let at = c.frame(st.berth - back + c.half_train - train.length / 2. - eye.z);
                    let side = c.layout_sign(st.berth) * eye.x;
                    v3(at.x - at.dz * at.onto(side), at.y + eye.y, at.z + at.dx * at.onto(side))
                });
                for draw in &model.draws {
                    let screen = model.signs.contains(&draw.material);
                    // The lit panel is the one plane of its material.
                    let crate::model::Shape::Standard(shape) = &draw.shape else { continue };
                    let panel = draw.material == Mat::LIGHT && draw.range.is_none();
                    for instance in &draw.instances {
                        let m = instance.matrix();
                        if !screen && !panel {
                            continue;
                        }
                        let top = shape.vertices.iter().map(|v| v.p().apply_matrix4(m).y).fold(f64::NEG_INFINITY, f64::max) - floor;
                        if (panel || !apart) && top > LINTEL {
                            wrong.push(format!("{name}: {top:.2} m high"));
                        }
                        count += usize::from(panel);
                        screens += usize::from(screen);
                        let centre = *v3(0., 0., 0.).apply_matrix4(m);
                        let out = *v3(0., 0., 1.).apply_matrix4(m).sub(centre);
                        for (eye, back) in eyes.iter().zip([0, 10, 20]) {
                            let ray = *eye.clone().sub(centre);
                            let facing = out.dot(ray) / (out.length() * ray.length());
                            worst = worst.min(facing);
                            // 60 degrees off its normal.
                            if facing < 0.5 {
                                wrong.push(format!("{name}: {} at {back} m, {:.0} degrees", if panel { "indicator" } else { "screen" }, facing.acos().to_degrees()));
                            }
                        }
                    }
                }
                for k in model.signs {
                    kit.drop_sign(k);
                }
            }
        }
    }
    println!("{count} indicators, {screens} screens, at worst {:.0} degrees", worst.acos().to_degrees());
    assert!(count > 1000 && screens > 100, "{count} {screens}");
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}
