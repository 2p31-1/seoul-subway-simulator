//! What sets the stations of Incheon Line 1 from Geomdan Lake Park to Gyesan
//! apart: benches and machines on the platforms, pieces in the ticket halls and
//! canopies over the exits. The walls of k1n_survey.rs say where there is room.
//! Colours and kinds of things are read off the photographs named at each
//! piece. Where a piece stands and how large it is are estimates. The words and
//! pictures are our own.
use super::canopies::vendors;
use super::exit_form::{Site, stone_posts};
use super::ceiling_cameras::{Eye, hang};
use super::fit_out::{MOUTH, Side};
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::k9_survey::{cash, phones, photo_booth, stand};
use super::line2_halls::Upper;
use super::smoke_glass::smoke_glass;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, arrow, rect, write};
use crate::scene::exit_shape::{panes, prism};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{GLOSS_PAVING, finish_materials};
use crate::scene::subway_entrances::Entrance;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Ka"
}
/// The three stations of the extension to Geomdan.
fn extension(id: &str) -> bool {
    matches!(id, "I107" | "I108" | "I109")
}

// Platforms

/// Benches 1.9 m long. Returns false where the common one stands.
pub fn bench(b: &Batch, id: &str, d: f64, x: f64, f: f64) -> bool {
    if !ours(b) {
        return false;
    }
    match id {
        // A brown top between dark plates (34646, 34648, 34650).
        "I107" | "I108" | "I109" => {
            b.box_(Mat::PAINT, d, x, f + 0.42, 0.42, 0.06, 1.8, 0x86452c);
            for k in [-1., 1.] {
                b.box_(Mat::STEEL, d + k * 0.93, x, f + 0.225, 0.44, 0.45, 0.06, 0x55534f);
            }
        }
        // Slats between black iron ends (31475).
        "I111" => {
            for i in 0..4 {
                b.box_(Mat::PAINT, d, x + (f64::from(i) - 1.5) * 0.11, f + 0.43, 0.085, 0.04, 1.7, 0x8a5a34);
            }
            // The back stands on the side of the wall, away from the tracks.
            let wall = x.signum();
            for i in 0..4 {
                let up = f64::from(i);
                b.box_(Mat::PAINT, d, x + wall * (0.21 + up * 0.02), f + 0.53 + up * 0.105, 0.035, 0.085, 1.7, 0x8a5a34);
            }
            for k in [-1., 1.] {
                b.box_(Mat::PAINT, d + k * 0.72, x + wall * 0.265, f + 0.64, 0.04, 0.52, 0.05, 0x24272a);
                b.box_(Mat::PAINT, d + k * 0.82, x + wall * 0.02, f + 0.64, 0.42, 0.04, 0.05, 0x24272a);
                b.box_(Mat::PAINT, d + k * 0.82, x - wall * 0.17, f + 0.53, 0.04, 0.22, 0.05, 0x24272a);
            }
            for k in [-1., 1.] {
                b.box_(Mat::PAINT, d + k * 0.72, x, f + 0.385, 0.44, 0.05, 0.05, 0x24272a);
                for q in [-0.17, 0.17] {
                    b.box_(Mat::PAINT, d + k * 0.72, x + q, f + 0.18, 0.05, 0.36, 0.05, 0x24272a);
                }
            }
        }
        // A plank on two blocks of granite (30933, 34635; 34850, 18805, 44179;
        // 35050, 23122).
        "I110" | "I113" | "I114" => {
            let plank = if id == "I114" { 0x7a4a34 } else { 0xb1743f };
            b.box_(Mat::PAINT, d, x, f + 0.43, 0.42, 0.06, 1.9, plank);
            for k in [-1., 1.] {
                b.box_(Mat::BASE, d + k * 0.74, x, f + 0.2, 0.4, 0.4, 0.34, 0xa5a49f);
            }
        }
        _ => return false,
    }
    true
}

/// The drink machine and what stands beside it, `d` for the one and for the
/// other. Returns false where the common machine stands.
pub fn machine(b: &Batch, id: &str, [d, beside]: [f64; 2], x: f64, s: f64, f: f64) -> bool {
    if !ours(b) {
        return false;
    }
    let pair = |colors: &[u32; 2]| vendors(b, (d + beside) / 2., x, f, s, colors, true);
    match id {
        // White, with a black bin of wire (35987, 6595, 6599).
        "I107" | "I108" | "I109" => {
            // One alone stands half a step before the place it is given.
            vendors(b, d + 0.62, x, f, s, &[0xe9ecee], false);
            for (o, q) in [(-0.2, -0.2), (-0.2, 0.2), (0.2, -0.2), (0.2, 0.2)] {
                b.box_(Mat::PAINT, beside + o, x + q, f + 0.43, 0.025, 0.86, 0.025, 0x1f2123);
            }
            for h in [0.06, 0.3, 0.55, 0.84] {
                for k in [-0.2, 0.2] {
                    b.box_(Mat::PAINT, beside, x + k, f + h, 0.02, 0.02, 0.42, 0x1f2123);
                    b.box_(Mat::PAINT, beside + k, x, f + h, 0.42, 0.02, 0.02, 0x1f2123);
                }
            }
        }
        // Green and white beside a white cabinet (5577, 37092).
        // 다른 역의 자리(가운데에서 5.13 m)에서는 의자와 이름판 사이라 5577의 초록 자판기 옆
        // 보관함(`under_c.rs`)이 설 데가 없다. 승강장 가운데로 옮긴다. 거리는 추정.
        "I113" => vendors(b, (d + beside) / 2. - 5.13 * b.course.dir, x, f, s, &[0xe4e6e4, 0x3f8f5c], true),
        // White beside a blue cabinet (38402).
        "I114" => pair(&[0x24489a, 0xe9ecee]),
        _ => return false,
    }
    true
}

/// Wired glass that holds smoke back hangs round the opening over the stairs,
/// and a camera under a pole looks along the platform from its corner (975).
/// How deep the glass hangs and where the cameras stand are estimates.
fn smoke_curtain(side: &Side) {
    const DEEP: f64 = 0.58;
    /// From the edge of the opening, and the camera from the glass.
    const OUT: f64 = 0.3;
    const AWAY: f64 = 0.9;
    /// From the ends of the opening. Any closer, and somebody on the way down meets
    /// the foot of the glass with the head.
    const END: f64 = 1.1;
    let &Side { b, line, x, width, roof, bank, inner, .. } = side;
    let u = inner - OUT;
    for k in [-1., 1.] {
        let end = MOUTH + if WEB_LOOK { OUT } else { END };
        let (from, to) = (k * bank - end, k * bank + end);
        let (d, long) = (line.at((from + to) / 2.), to - from);
        b.box_(Mat::GLASS, d, x(u), roof - DEEP / 2., 0.012, DEEP - 0.04, long, 0xc6d2d1);
        for h in [0.025, DEEP] {
            b.box_(Mat::STEEL, d, x(u), roof - h, 0.05, 0.05, long, 0xb3b7b9);
        }
        let parts = js::round(long / 1.5);
        for i in js::range(1., parts) {
            b.box_(Mat::STEEL, line.at(from + long * i / parts), x(u), roof - DEEP / 2., 0.04, DEEP - 0.05, 0.04, 0xb3b7b9);
        }
        for (t, way) in [(from, -1.), (to, 1.)] {
            smoke_glass(b, line.at(t), x, u, width, roof);
            let d = line.at(t + way * AWAY);
            hang(b, Eye::Case, [d, x(1.5)], roof, js::sign(d - line.at(t)));
        }
    }
}

/// Coloured panels let into the white wall. Called once for either platform.
pub fn platform(side: &Side, id: &str) {
    if ours(side.b) && id == "I107" {
        smoke_curtain(side);
    }
    if !ours(side.b) || !matches!(id, "I108" | "I109") {
        return;
    }
    const WIDE: f64 = 0.6;
    let &Side { b, line, x, s, width, f, bays, .. } = side;
    let face = x(width) + s * 0.018;
    // The joints of the panels lie 1.1 m above each other.
    let rows = [[0.63, 1.09], [1.11, 2.19], [2.21, 3.29]];
    let cell = |t: f64, row: usize, color: u32| {
        let (lo, hi) = line.run(t + 0.01, t + WIDE - 0.01);
        let [low, high] = rows[row];
        b.sweep(Mat::PAINT, lo, hi, &[P(face, f + low), P(face, f + high)], tint(color, 2.5), 1.8, 2.4);
    };
    for (from, to) in bays {
        // Every fourth panel. The pitch is an estimate.
        for i in js::range_to(js::ceil((from + 0.5) / 9.6), js::floor((to - 1.8) / 9.6)) {
            let t = i * 9.6;
            if id == "I108" {
                // Greys, stepped from one column to the next (6593, 6594, 6597, 6599, 34648).
                cell(t, 0, 0x8f97a3);
                cell(t, 2, 0x8f97a3);
                cell(t + WIDE, 1, 0x7d858f);
            } else {
                // Olive, blue grey, olive (979, 33168, 34650).
                cell(t, 0, 0x9c9679);
                cell(t, 1, 0x9fb0bd);
                cell(t, 2, 0x9c9679);
            }
        }
    }
}

/// Words of the board where trains end (6265, 6266, 43261), but at the northern
/// end only.
pub fn last_stop(id: &str) -> (&'static str, &'static str) {
    if !WEB_LOOK && id == "I107" { ("당역종착", "Terminal Station") } else { ("내리는 곳", "Arrivals") }
}

// Halls

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "I107" | "I108" | "I109" => geomdan,
        "I111" => gyulhyeon,
        "I112" => bakchon,
        "I113" => imhak,
        "I114" => gyesan,
        _ => return,
    };
    finish_materials(&b.kit);
    if matches!(id, "I108" | "I109") {
        rings(b, upper, id == "I108");
    }
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    build(&mut room);
}
fn geomdan(room: &mut Room) {
    // 43262, 43276, 44254, 44255, 44264, 30955.
    for face in [Left, Right] {
        stand(room, face, -1.4, 0.66, way);
    }
    // Blue sides, before a column in the photographs (35986, 35993, 35999).
    room.adjuster(Left, 1.6);
    // 35981, 35989, 35995, 43267, 44257.
    stand(room, End, -0.7, 1.1, sand);
    // 35983, 35991, 35997.
    room.vending(Right, 13.5, &[0xe9ecee]);
}
fn gyulhyeon(room: &mut Room) {
    // 37104, 37105, 37106.
    room.adjuster(Left, 1.6);
    stand(room, Left, 13., 1., phones);
    // 37103, 41918.
    stand(room, End, -0.7, 1.1, sand);
    // 34851, 37111.
    pew(room, Right, 13.5);
}
fn bakchon(room: &mut Room) {
    // 37094, 37095, 37098, 37099, 37100, 37101.
    room.adjuster(Left, -1.6);
    stand(room, Left, 12.6, 0.84, cash);
    stand(room, Left, 13.6, 1., phones);
    if let Some(s) = room.slot(Left, 14.8, 0.84) {
        s.cabinet(0xd9dcdb, "#2f5f9f", "무인민원발급기");
    }
    stand(room, End, -0.7, 1.1, sand);
    pew(room, Right, 13.5);
}
fn imhak(room: &mut Room) {
    // 44175, 31467, 37087, 37089.
    stand(room, Left, 14.2, 4.3, moon);
    // 37090.
    room.adjuster(Left, -1.6);
    // 37085.
    stand(room, End, -0.7, 1.1, sand);
    stand(room, Right, 13.5, 1.5, photo_booth);
    // Cream doors (37087).
    if let Some(s) = room.slot(Right, 15.3, 1.8) {
        s.lockers(0xe6e2d3);
    }
}
fn gyesan(room: &mut Room) {
    // 38400.
    room.adjuster(Left, -1.6);
    // 38399, 38395.
    stand(room, Left, 12.6, 0.84, cash);
    stand(room, Left, 13.6, 1., phones);
    // 38396.
    if let Some(s) = room.slot(Left, 15.4, 1.8) {
        s.lockers(0xe6e2d3);
    }
    // 38394.
    stand(room, End, -0.7, 1.1, sand);
    pew(room, Right, 13.5);
}
fn pew(room: &mut Room, face: Face, near: f64) {
    if let Some(s) = room.slot(face, near, 1.9) {
        s.bench(1.8);
    }
}

/// Tall dark strip with a pale blue head beside the gates. The arrow leads to
/// the stairs. The stations below it are left out.
pub(super) fn way(s: &Spot) {
    let right = s.face == Right;
    let key = print(s.b, &format!("Geomdan way {right}"), 256., 960., 1., |p| {
        rect(p, "#2f2f37", 0., 0., 256., 960.);
        rect(p, "#86a9dc", if right { 128. } else { 20. }, 0., 108., 240.);
        let x = if right { 182. } else { 74. };
        write(p, "1", x, 150., 76., 90., "#1f2a3f", 700);
        write(p, "인천", x, 210., 34., 90., "#1f2a3f", 700);
        arrow(p, if right { 170. } else { 86. }, 330., 46., if right { 0.75 } else { -0.75 } * PI, "#fff");
        write(p, "타는 곳", 128., 450., 56., 220., "#fff", 700);
        write(p, "Tracks", 128., 505., 28., 220., "#d5d7dc", 500);
    });
    s.block(Mat::PAINT, [0., 1.33, 0.], [0.62, 2.36, 0.03], 0x2f2f37);
    s.face(key, [0., 1.33, 0.036], [0.62, 2.325]);
}

/// The yellow box of sand under a round lid.
pub(super) fn sand(s: &Spot) {
    const N: usize = 6;
    let yellow = 0xf0b51c;
    let name = print(s.b, "Incheon sand box", 256., 96., 0.95, |p| {
        rect(p, "#f4f4f0", 0., 0., 256., 96.);
        write(p, "모래함", 128., 50., 62., 230., "#22262a", 700);
    });
    for (h, wide, deep) in [(0.13, 0.8, 0.44), (0.33, 0.88, 0.5), (0.53, 0.96, 0.56)] {
        s.block(Mat::PAINT, [0., h, 0.32 - deep / 2.], [wide, 0.2, deep], yellow);
    }
    s.block(Mat::PAINT, [0., 0.65, 0.01], [1.04, 0.05, 0.62], yellow);
    let p = |u: f64, i: usize| {
        let a = PI * i as f64 / N as f64;
        s.point(u, 0.67 + js::sin(a) * 0.25, 0.32 - js::cos(a) * 0.3)
    };
    for i in 0..N {
        both(s.b, Mat::PAINT, [p(-0.5, i), p(0.5, i), p(0.5, i + 1), p(-0.5, i + 1)], yellow);
        for u in [-0.5, 0.5] {
            let foot = s.point(u, 0.67, 0.32);
            both(s.b, Mat::PAINT, [foot, p(u, i), p(u, i + 1), p(u, i + 1)], yellow);
        }
    }
    s.face(name, [0., 0.52, 0.606], [0.36, 0.135]);
}

/// A round slab of marble between two pink arcs on a field of blue bricks.
fn moon(s: &Spot) {
    const HIGH: f64 = 1.62;
    const ROW: f64 = 0.1;
    let rng = random(44175.);
    for i in 0..17 {
        for k in [-1., 1.] {
            // The ends are ragged. Their order is an estimate.
            let long = 1.35 + js::floor(rng.next() * 5.) * 0.16;
            s.block(Mat::PAINT, [k * long / 2., HIGH + (f64::from(i) - 8.) * ROW, 0.], [long, ROW - 0.012, 0.012], 0x6f9cc4);
        }
    }
    let arc = |[r0, r1]: [f64; 2], [from, to]: [f64; 2], out: f64, key: Mat, color: u32| {
        const N: usize = 16;
        let p = |i: usize, r: f64| {
            let a = from + (to - from) * i as f64 / N as f64;
            s.point(js::cos(a) * r, HIGH + js::sin(a) * r, out)
        };
        for i in 0..N {
            both(s.b, key, [p(i, r0), p(i, r1), p(i + 1, r1), p(i + 1, r0)], color);
        }
    };
    arc([0., 0.98], [0., PI * 2.], 0.016, Mat::PAINT, 0xe4e7e6);
    for turn in [0., PI] {
        arc([0.8, 1.22], [turn - 0.95, turn + 0.95], 0.02, Mat::PAINT, 0xc3aabf);
    }
    arc([0.7, 0.77], [0., PI * 2.], 0.024, Mat::PAINT, 0xbcbf56);
    arc([0., 0.7], [0., PI * 2.], 0.026, Mat::BASE, 0xcdc8bd);
}

/// Blue rings with small lamps hang round the head of one column, and dark
/// rings lie in the floor below them (44257, 44258, 35989, 35992). At Ara the
/// column has its bench (23380). Which column it is and the width are estimates.
fn rings(b: &Batch, upper: &Upper, plinth: bool) {
    const N: usize = 36;
    let &Hall { y, z, gate, left, right, .. } = upper.hall;
    let off = |p: &[f64; 4]| js::abs(p[0] - gate - 9.1);
    let Some(&[d, x, r, _]) = upper.posts.iter().filter(|p| p[0] > gate + 3.).min_by(|p, q| off(p).total_cmp(&off(q))) else {
        return;
    };
    let reach = js::min_of([3.4, x - left - 0.35, right - x - 0.35, z - d - 0.5, d - gate - 1.5]);
    if reach < r + 1.2 {
        return;
    }
    let ring = |key: Mat, [r0, r1]: [f64; 2], h: f64, color: u32| {
        let p = |i: usize, r: f64| {
            let a = PI * 2. * i as f64 / N as f64;
            b.coord(d + js::cos(a) * r, x + js::sin(a) * r, h)
        };
        for i in 0..N {
            both(b, key, [p(i, r0), p(i, r1), p(i + 1, r1), p(i + 1, r0)], color);
        }
    };
    // A flat drum below the square lamps, which this part of the ceiling lacks.
    let low = upper.top - 0.11;
    let rim = |i: usize, h: f64| {
        let a = PI * 2. * i as f64 / N as f64;
        b.coord(d + js::cos(a) * reach, x + js::sin(a) * reach, h)
    };
    for i in 0..N {
        both(b, Mat::PAINT, [rim(i, low), rim(i + 1, low), rim(i + 1, upper.top), rim(i, upper.top)], 0x2f3454);
    }
    ring(Mat::PAINT, [r, reach], low, 0xd3d6d8);
    for (k, wide, color) in [(1., 0.4, 0x2f3454), (0.72, 0.34, 0x5876a4), (0.46, 0.3, 0x5876a4)] {
        let out = js::max(r + wide, reach * k);
        ring(Mat::PAINT, [out - wide, out], low - 0.006, color);
        let count = js::round(out * 5.);
        for i in js::range(0., count) {
            let a = PI * 2. * i / count;
            let at = out - wide / 2.;
            b.pole(Mat::LAMP, d + js::cos(a) * at, x + js::sin(a) * at, low - 0.014, 0.05, 0.012, 0xf4f6ff);
        }
    }
    // The rings lie under the tactile path.
    for k in [0.94, 0.6] {
        let out = reach * k;
        ring(GLOSS_PAVING, [js::max(r, out - 0.24), out], y + 0.005, 0x55575c);
    }
    if plinth {
        b.pole(Mat::BASE, d, x, y + 0.17, r + 0.36, 0.34, 0xb4b3ae);
    }
}

/// Coloured cells between the white panels of the halls. `runs` holds the free
/// lengths of the left and of the right wall.
pub fn walls(b: &Batch, id: &str, hall: &Hall, top: f64, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) || !extension(id) {
        return;
    }
    // The first row begins on the grey band.
    const FOOT: f64 = 0.74;
    let &Hall { y, left, right, .. } = hall;
    for (list, (x, s)) in runs.iter().zip([(left, 1.), (right, -1.)]) {
        let u = x + s * 0.014;
        // A single grey strip at Geomdan Lake Park (43262), olive and blue grey
        // by turns at the other two (44254, 44255, 44264, 34647, 35990, 35991).
        let (wide, colors) = if id == "I107" { (0.3, [0x8f97a3; 3]) } else { (0.62, [0x9c9679, 0x99a5b1, 0x9c9679]) };
        let high = (top - y - FOOT) / 3.;
        for &[a, z] in list {
            for d in js::upto(a + 1.1, z - wide - 0.3, 5.4) {
                for (i, color) in colors.into_iter().enumerate() {
                    let low = y + FOOT + high * i as f64;
                    b.sweep(Mat::BASE, d, d + wide, &[P(u, low + 0.006), P(u, low + high - 0.006)], tint(color, 1.2), 1., 3.2);
                }
            }
        }
    }
}

// Exits

#[derive(Clone, Copy)]
enum Canopy {
    /// White sheet that bends down with the stairs (29220, 43279, 43305, 43306;
    /// 44274, 44285; 2031, 29226, 23379).
    Sheet,
    /// Flat panes on painted fins, behind two stones.
    Fins(u32),
    /// Flat panes on a cream frame.
    Cream,
}
fn canopy(e: &Entrance) -> Option<Canopy> {
    Some(match (e.station, e.exit) {
        ("검단호수공원" | "신검단중앙" | "아라", _) => Canopy::Sheet,
        // 42600, 42603, 44141, 44143.
        ("박촌", "1") => Canopy::Fins(0x2560ae),
        // 42596, 42597, 42598, 44134, 44137.
        ("박촌", "2") => Canopy::Fins(0xb3252f),
        // 44139.
        ("박촌", "3") => Canopy::Fins(0x8a2f4a),
        // 44164, 44167, 44168.
        ("임학", "2") => Canopy::Fins(0xb3252f),
        // 4493; 47098.
        ("박촌", "4") | ("계산", "3") => Canopy::Cream,
        _ => return None,
    })
}
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && canopy(e).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match canopy(e) {
        Some(Canopy::Sheet) => sheet(b, e, s),
        Some(Canopy::Fins(color)) => frame(b, e, s, color, true),
        Some(Canopy::Cream) => frame(b, e, s, 0xd8d2bc, false),
        None => {}
    }
}
/// How far a roof runs out over the free pavement.
fn nose(e: &Entrance, most: f64) -> f64 {
    js::max(0., js::min(most, e.apron[2] - 0.2))
}
/// Glass over the coping at the far end.
fn end_pane(b: &Batch, e: &Entrance, s: &Site, high: f64) {
    let (u, v) = (e.width / 2. - 0.13, e.length / 2. - 0.1);
    let (glass, tone) = s.pane(None, 0xa9c4c4);
    both(b, glass, [(s.point)(-u, 0.98, v), (s.point)(u, 0.98, v), (s.point)(u, high, v), (s.point)(-u, high, v)], tone);
}

fn sheet(b: &Batch, e: &Entrance, s: &Site) {
    const WHITE_SHEET: u32 = 0xe3e5e6;
    let (w, l) = (e.width, e.length);
    let (front, back, edge) = (-l / 2., l / 2., w / 2. - 0.13);
    let (tip, crest) = (front - nose(e, 0.8), front + 0.9);
    let half = w / 2. + js::min_of([0.12, e.apron[0], e.apron[1]]);
    // Highest a step behind the mouth.
    let along = |v: f64| {
        if v < crest { 2.92 + 0.2 * (v - tip) / (crest - tip) } else { 3.12 - 0.86 * js::pow((v - crest) / (back + 0.1 - crest), 1.35) }
    };
    let low = |u: f64, v: f64| along(v) + 0.1 * (1. - js::pow(u / half, 2.));
    let deep = |v: f64| 0.36 - 0.16 * (v - tip) / (back + 0.1 - tip);
    let mut cuts = vec![tip, crest];
    cuts.extend((1..=5).map(|i| crest + (back + 0.1 - crest) * f64::from(i) / 5.));
    for v in cuts.windows(2) {
        for i in 0..4 {
            let [u0, u1] = [i, i + 1].map(|i| half * (f64::from(i) / 2. - 1.));
            let rim = |up: bool| {
                [(u0, v[0]), (u1, v[0]), (u1, v[1]), (u0, v[1])].map(|(u, v)| [u, low(u, v) + if up { deep(v) } else { 0. }, v])
            };
            prism(b, s, Mat::PAINT, rim(false), rim(true), WHITE_SHEET);
        }
    }
    for side in [-1., 1.] {
        // White posts on broad piers of granite.
        (s.block)(Mat::BASE, side * (w / 2. - 0.2), 0.54, front + 0.4, 0.42, 1.08, 0.8, 0xb7b6b2);
        (s.block)(Mat::PAINT, side * edge, (1.08 + along(front + 0.5)) / 2., front + 0.5, 0.2, along(front + 0.5) - 1.08, 0.3, WHITE_SHEET);
        panes(b, s, side * edge, front + 0.75, back, &|v| along(v), 0xc9cfd0);
        for v in [front + 0.3, 0., back - 1.6] {
            (s.block)(Mat::LAMP, side * w * 0.22, low(side * w * 0.22, v) - 0.012, v, 0.12, 0.016, 0.12, 0xf3f4e6);
        }
    }
    end_pane(b, e, s, along(back));
}

/// Panes over the mouth and, one step lower, over the stairs. Fins widen
/// towards the roof; the cream frame stands upright.
pub(super) fn frame(b: &Batch, e: &Entrance, s: &Site, color: u32, fins: bool) {
    let (w, l) = (e.width, e.length);
    let (front, back, edge) = (-l / 2., l / 2., w / 2. - 0.13);
    let (tip, step) = (front - nose(e, 0.45), front + 2.4);
    let bar = if fins { 0x383d40 } else { color };
    // Underside of the roof.
    let high = |v: f64| if v < step { 2.84 } else { 2.6 - 0.2 * (v - step) / (back - step) };
    let (glass, tone) = s.pane(None, 0xa9c4c4);
    for [v0, v1] in [[tip, step], [step + 0.001, back + 0.05]] {
        let roof = |u: f64, v: f64, up: f64| (s.point)(u, high(v) + up, v);
        both(b, glass, [roof(-edge, v0, 0.09), roof(edge, v0, 0.09), roof(edge, v1, 0.09), roof(-edge, v1, 0.09)], tone);
        for side in [-1., 1.] {
            let [u0, u1] = [side * edge - 0.07, side * edge + 0.07];
            let rim = |up: f64| [(u0, v0), (u1, v0), (u1, v1), (u0, v1)].map(|(u, v)| [u, high(v) + up, v]);
            prism(b, s, Mat::PAINT, rim(0.), rim(0.12), bar);
        }
        let n = js::max(1., js::round((v1 - v0) / 1.1));
        for i in js::range_to(0., n) {
            let v = v0 + 0.04 + (v1 - v0 - 0.08) * i / n;
            (s.block)(Mat::PAINT, 0., high(v) + 0.045, v, 2. * edge, 0.08, 0.07, bar);
        }
    }
    let spread = if fins { js::min_of([0.16, e.apron[0], e.apron[1]]) } else { 0. };
    for side in [-1., 1.] {
        for (v, deep) in [(front + 0.62, 0.2), (step - 0.12, 0.16), (step + 1.2, 0.12), (back - 0.2, 0.12)] {
            // Only the first pair leans out, towards the street too.
            let lean = if v < front + 1. { spread } else { 0. };
            let top = high(v - lean);
            let ring = |u: f64, h: f64, v: f64, wide: f64| [[u - wide, h, v - deep], [u + wide, h, v - deep], [u + wide, h, v + deep], [u - wide, h, v + deep]];
            prism(b, s, Mat::PAINT, ring(side * edge, 1.05, v, 0.07), ring(side * (edge + lean / 2.), top, v - lean, 0.07 + lean / 4.), color);
        }
        panes(b, s, side * edge, front + 0.6, step, &high, 0xe6e8e6);
        panes(b, s, side * edge, step + 0.001, back, &high, 0xe6e8e6);
    }
    end_pane(b, e, s, high(back));
    if e.station != "계산" {
        stone_posts(b, e, s);
    }
}
