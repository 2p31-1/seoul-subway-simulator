//! Escalators down from the raised platforms of the airport railway and of two stops of the
//! Gyeongchun Line. The openings in the
//! slab, the deck and the ground read their places here through platform_access.rs.
//! Gyeyang (#24696, #973, #41293, #33163), Geomam (#27863, #42419) and Unseo (#19213, #30748).
//! Toegyewon (#29662) has them in a glazed box between two rows of columns, Cheongpyeong
//! (#29620) under a clear barrel roof. Incheon Nonhyeon (#6024), Hogupo (#6025, #6070) and
//! Maseok (#39902) have waist-high walls round them, Soraepogu (#375, #27749) steel rails. That
//! Maseok has two is read from a dim photograph. Geomdan Oryu (#19363), Wanggil (#6147) and
//! Geombawi (#7275) have them by the windows. Their stairs, elsewhere on the platform (#7287),
//! are left out.
//! On Line 1 two go down side by side at Sosa (#45765), Juan (#29165), Seryu (#7575) and
//! Onyangoncheon (#29631) in the middle of the platform, at Cheongsan (#7491) and Tangjeong
//! (#45431) by the wall, and at Asan (#29637) between the doors and the columns. The separate
//! stairs of Sosa, Asan and Tangjeong are left out.
//! Widths and distances are estimates, read against the doors and people.
use super::moving_stairs::{Climb, Side};
use super::sinnae_ways;
use super::well_screen::well_screen;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::platform_access::UNDERPASS_DROP;
use crate::scene::signs::Signs;
use crate::scene::way::gap_at;

/// Half the length of the opening.
const RUN: f64 = 7.;
/// 에스컬레이터의 첫 단이 시작하는 곳. 우물의 가운데에서 잰다.
const HEAD: f64 = -RUN + 1.05;
const GREEN: u32 = 0x5fa79b;
const RAIL: u32 = 0xcdd3d4;

#[derive(Clone, Copy)]
pub struct Belts {
    /// Middle of either belt from the middle of the opening.
    lane: f64,
    /// Half the width of the opening.
    pub half: f64,
    hood: Hood,
}
/// What stands over the opening.
#[derive(Clone, Copy, PartialEq)]
enum Hood {
    None,
    /// Panes on both sides under a flat white roof.
    Box,
    /// Clear sheets bent over hoops.
    Barrel,
    /// Nothing overhead. Stone or panels to the waist instead of the green panes.
    Wall(u32),
    /// Nothing overhead. The screens of well_screen.rs.
    Screen,
    /// Nothing overhead. Steel rails on a dark kerb instead of the green panes.
    Rails,
}
pub fn belts(c: &Course, st: &Platform) -> Option<Belts> {
    if WEB_LOOK {
        return None;
    }
    if c.line.code.starts_with("Kf") {
        let hood = match &*st.stop.code {
            "P125" => Hood::Box,
            "P132" => Hood::Barrel,
            "P130" => Hood::Wall(0xc9c7c0),
            // Beside the stairs in one opening (sinnae_ways.rs).
            "P122" => return Some(Belts { lane: 0.6, half: sinnae_ways::HALF, hood: Hood::None }),
            _ => return None,
        };
        return Some(Belts { lane: 0.6, half: 1.2, hood });
    }
    if c.line.code == "Kd" {
        let hood = match &*st.stop.code {
            "K261" => Hood::Rails,
            "K262" => Hood::Wall(0xdcdcd8),
            "K263" => Hood::Wall(0xa9aaa8),
            // Green glass (#24745, #25053).
            "K259" => Hood::None,
            // Jeongwang: cream panels to the waist (#18775, two belts in #42829).
            "K257" => Hood::Wall(0xd9d1c0),
            _ => return None,
        };
        return Some(Belts { lane: 0.6, half: 1.2, hood });
    }
    if c.line.code == "Kb" {
        let hood = match &*st.stop.code {
            // Glass on a stone kerb (#19363, #19364).
            "I201" | "I202" => Hood::None,
            // Steel bars (#7275).
            "I208" => Hood::Rails,
            _ => return None,
        };
        return Some(Belts { lane: 0.6, half: 1.2, hood });
    }
    if c.line.code == "K4" {
        // Banwol: between glazed screens on cream walls (#24351, #24352).
        let hood = match &*st.stop.code {
            "447" => Hood::Screen,
            "455" => Hood::Wall(0xd9d1c0),
            _ => return None,
        };
        return Some(Belts { lane: 0.6, half: 1.2, hood });
    }
    if c.line.code.starts_with("K1") {
        let hood = match &*st.stop.code {
            // Glass (#7491, #45431, #29631).
            "100-1" | "P173" | "P176" => Hood::None,
            // Stone or tiles to the waist (#45765, #29165, #7575, #29637).
            "147" => Hood::Wall(0xb9b6af),
            "156" => Hood::Wall(0xada79f),
            "P156" => Hood::Wall(0xcfc4c5),
            "P172" => Hood::Wall(0xc3b3a1),
            _ => return None,
        };
        return Some(Belts { lane: 0.6, half: 1.2, hood });
    }
    if c.line.code != "Ke" {
        return None;
    }
    match &*st.stop.code {
        "A06" | "A08" => Some(Belts { lane: 0.6, half: 1.2, hood: Hood::None }),
        // One on either side of the row of columns.
        "A07" => Some(Belts { lane: 0.95, half: 1.55, hood: Hood::None }),
        _ => None,
    }
}
/// 우물의 가운데에서 `door` 떨어진 문까지, 내려가는 길이 시작하는 곳에서 잰 길이. 대합실의 계획이 이 자리로 승강장의
/// 계단을 알아본다. 신내는 에스컬레이터 옆에 계단이 있고, 계단은 다른 역처럼 우물의 끝에서 시작한다.
pub fn descent(c: &Course, st: &Platform, door: f64) -> f64 {
    let stairs = belts(c, st).is_none() || c.line.code.starts_with("Kf") && st.stop.code == "P122";
    door - if stairs { -RUN } else { HEAD }
}
/// From the middle of the platform to the columns that stand on both sides of the opening.
pub fn beside(c: &Course, st: &Platform) -> f64 {
    belts(c, st).map_or(1.41, |belts| belts.half + 0.36)
}
/// How far the opening lies from the middle of the platform towards the outer wall. `right`
/// is the platform on the right of the course.
pub fn outward(c: &Course, st: &Platform, right: bool) -> f64 {
    if let Some(off) = by_windows(c, st) {
        return js::max(4.1, js::min(js::or(st.width.unwrap_or(0.), 5.3), 7.7)) / 2. - off;
    }
    if belts(c, st).is_none() {
        return 0.;
    }
    match &*st.stop.code {
        // For Seoul they lie between the doors and the thick columns.
        "A06" if right == (c.dir > 0.) => 0.05,
        "A06" => 1.1,
        "A08" => 1.05,
        // Between the sign posts and the wall (#6025).
        "K263" => 0.7,
        "P122" => sinnae_ways::ASIDE,
        // Away from the Janghang Line, on the near side of the columns (#29637).
        "P172" => 1.6,
        _ => 0.,
    }
}

/// On the raised platforms of Incheon Line 2, at Darwol and at three stops of Line 1 the way down lies by the windows, with one broad
/// passage beside the doors. From the outer edge of the platform to the middle of the opening.
pub fn by_windows(c: &Course, st: &Platform) -> Option<f64> {
    if !WEB_LOOK && c.line.code.starts_with("K1") {
        return match &*st.stop.code {
            // #7491, #45431.
            "100-1" | "P173" => Some(1.95),
            // Stairs between the row of columns and the wall (#29673, #20624).
            "108" => Some(1.6),
            _ => None,
        };
    }
    if !WEB_LOOK && c.line.code == "Kd" && matches!(&*st.stop.code, "K259" | "K257") {
        // Between the row of columns and the wall (#24745, #25053, #18775).
        return Some(1.95);
    }
    if !WEB_LOOK && c.line.code == "K4" {
        return match &*st.stop.code {
            // Stairs between the row of columns and the windows (#28493, #30974), and at the
            // tiled wall itself (#24793). The last 0.5 m there is left for the door below.
            "409" | "412" => Some(1.6),
            // Nearer to the wall than to the doors (#18619, #20117).
            "411" => Some(2.2),
            // The belts of Jeongwang (#18775).
            "455" => Some(1.95),
            _ => None,
        };
    }
    if WEB_LOOK || c.line.code != "Kb" {
        return None;
    }
    match &*st.stop.code {
        // #19363, #6147, #7275.
        "I201" | "I202" | "I208" => Some(1.95),
        // Stairs (#19365).
        "I207" => Some(1.6),
        // Stairs in front of the panelled piers (#423, #6144).
        "I226" => Some(2.1),
        _ => None,
    }
}

/// With a `hall` the foot stays open.
/// The belts run down from `d - RUN` to the landing under `d + RUN`, or the other way where
/// `way` is -1.
#[allow(clippy::too_many_arguments)]
pub fn descend(b: &Batch, x: f64, f: f64, d: f64, roof: f64, labels: &Signs, Belts { lane, half, hood }: Belts, hall: bool, way: f64) {
    // Along the platform, from the head of the belts to their foot.
    let at = |u: f64| d + way * u;
    let low = f - UNDERPASS_DROP;
    let n = js::round(UNDERPASS_DROP / 0.2);
    let run = UNDERPASS_DROP / js::tan(PI / 6.);
    let head = HEAD;
    let foot = head + run;
    let climb = Climb { b, d: at(foot), way: -way, f: low, steps: n, run: run / n, rise: UNDERPASS_DROP / n, drift: 0., crest: true };
    for k in [-1., 1.] {
        let q = x + k * lane;
        for i in js::range(0., n) {
            // Wide enough to be read as a way out (register_exits).
            let h = f - UNDERPASS_DROP * (i + 1.) / n;
            b.box_(Mat::RUBBER, at(head + run * (i + 0.5) / n), q, h - 0.13, 1., 0.2, run / n + 0.006, 0x1f2325);
        }
        climb.treads(q, 0.84);
        climb.plate(q, 0.9);
        for o in [-0.5, 0.5] {
            climb.side(q + o, Side::Tint(0x2f7a62));
        }
        // White posts with a black head and a yellow notice stand before the belts, a rail
        // of steel hoops between them (#27863, #30748).
        let gate = -RUN - 1.15;
        let edge = x + k * (half + 0.02);
        b.box_(Mat::PAINT, at(gate), edge, f + 0.46, 0.15, 0.92, 0.12, 0xe9ebe9);
        b.box_(Mat::RUBBER, at(gate), edge, f + 0.99, 0.15, 0.14, 0.12, 0x202325);
        b.box_(Mat::PAINT, at(gate - 0.063), edge, f + 0.5, 0.1, 0.3, 0.008, 0xe0b428);
        for y in [0.45, 0.95] {
            b.rod(Mat::CHROME, b.coord(at(gate + 0.06), edge, f + y), b.coord(at(-RUN), edge, f + y), 0.022, RAIL, 0.);
        }
        b.box_(Mat::CEMENT, d, x + k * half, f - 3., 0.052, 6., 2. * RUN, 0xa9adab);
        // Green glass on a kerb under a steel rail.
        let guard = x + k * (half + 0.06);
        if let Hood::Wall(color) = hood {
            b.box_(Mat::BASE, d, guard, f + 0.55, 0.12, 1.1, 2. * RUN + 0.1, color);
            b.box_(Mat::GRANITE, d, guard, f + 1.12, 0.18, 0.04, 2. * RUN + 0.16, 0xb9b9b4);
            continue;
        }
        if hood == Hood::Screen {
            continue;
        }
        let kerb = if hood == Hood::Rails { 0x2f3133 } else { 0xa9a9a5 };
        b.box_(Mat::GRANITE, d, guard, f + 0.06, 0.12, 0.12, 2. * RUN + 0.1, kerb);
        if hood == Hood::Rails {
            for h in [0.32, 0.52, 0.72] {
                b.pipe(Mat::CHROME, d - RUN, d + RUN, guard, f + h, 0.016, RAIL);
            }
        } else {
            b.box_(Mat::GLASS, d, guard, f + 0.57, 0.02, 0.9, 2. * RUN, GREEN);
        }
        b.pipe(Mat::CHROME, d - RUN, d + RUN, guard, f + 1.08, 0.032, RAIL);
        for i in js::range_to(0., 7.) {
            b.box_(Mat::STEEL, d - RUN + 2. * i, guard + k * 0.03, f + 0.56, 0.04, 1., 0.06, 0xb7babb);
        }
    }
    if b.course.line.code == "Ke" && &*b.course.nearest(d).stop.code == "A07" {
        // A round sign on the floor before the belt away from the doors (#27863).
        const BLUE: u32 = 0x2b4fa0;
        let out = js::sign(x - gap_at(&b.course, d) / 2.);
        let (t, q) = (d - RUN - 2.1, x + out * lane);
        b.pole(Mat::PAINT, t, q, f + 0.004, 0.3, 0.008, BLUE);
        b.pole(Mat::PAINT, t, q, f + 0.006, 0.25, 0.008, 0xf4f4f0);
        b.box_(Mat::PAINT, t, q, f + 0.008, 0.07, 0.008, 0.3, BLUE);
        b.box_(Mat::PAINT, t + 0.12, q, f + 0.008, 0.2, 0.008, 0.06, BLUE);
    }
    if matches!(&b.course.line.code[..2], "K1" | "K4") {
        // Round signs on the floor, red before the belt that comes up, on the left of
        // somebody who goes down (#45765, #7491, #45431, #29165, #24351).
        for k in [-1., 1.] {
            let ring = if k * way * b.layout_sign(d) > 0. { 0x2b4fa0 } else { 0xb8313a };
            let (t, q) = (at(-RUN - 0.75), x + k * lane);
            b.pole(Mat::PAINT, t, q, f + 0.004, 0.27, 0.008, ring);
            b.pole(Mat::PAINT, t, q, f + 0.006, 0.21, 0.008, 0xf4f4f0);
            b.box_(Mat::PAINT, t, q, f + 0.008, 0.06, 0.008, 0.26, 0x26282b);
            b.box_(Mat::PAINT, t + way * 0.1, q, f + 0.008, 0.17, 0.008, 0.05, 0x26282b);
        }
    }
    let gate = -RUN - 1.15;
    b.box_(Mat::PAINT, at(gate), x, f + 0.46, 0.15, 0.92, 0.12, 0xe9ebe9);
    b.box_(Mat::RUBBER, at(gate), x, f + 0.99, 0.15, 0.14, 0.12, 0x202325);
    b.box_(Mat::PAINT, at(gate - 0.063), x, f + 0.5, 0.1, 0.3, 0.008, 0xe0b428);
    let wide = 2. * half;
    if lane > 0.7 {
        // The floor goes on between the belts, under the columns.
        b.box_(Mat::GRANITE, d, x, f - 0.09, 2. * (lane - 0.57), 0.18, 2. * RUN, 0xb2b3b1);
    }
    b.box_(Mat::RUBBER, at((foot + RUN) / 2.), x, low - 0.066, wide, 0.132, RUN - foot + 0.3, 0x313339);
    b.box_(Mat::RUBBER, d, x, low - 0.24, wide, 0.039, 2. * RUN, 0x202423);
    // The cut face of the slab over the foot, and the tiled passage that turns away there.
    let end = RUN;
    b.box_(Mat::CEMENT, at(end + 0.05), x, (f - 0.15 + low + 2.5) / 2., wide, f - 0.15 - low - 2.5, 0.1, 0xa9adab);
    if hall {
        // Somebody on foot goes on through a door into the hall (bridge_hall.rs).
        b.box_(Mat::GRANITE, at(end + 0.08), x, low - 0.066, wide, 0.132, 0.24, 0xb7b7b2);
    } else {
        b.box_(Mat::GRANITE, at(end + 1.3), x, low - 0.066, wide, 0.132, 2.6, 0xb7b7b2);
        b.box_(Mat::BASE, at(end + 1.3), x, low + 2.56, wide, 0.12, 2.6, 0xd8d8d2);
        b.box_(Mat::LAMP, at(end + 1.3), x, low + 2.48, 0.16, 0.04, 1.8, 0xf6f3e8);
        b.box_(Mat::BASE, at(end + 2.6), x, low + 1.25, wide, 2.5, 0.1, 0xd5d3ca);
        for k in [-1., 1.] {
            b.box_(Mat::BASE, at(end + 1.3), x + k * half, low + 1.25, 0.06, 2.5, 2.6, 0xd5d3ca);
        }
    }
    cover(b, x, f, d, half, hood, way);
    match hood {
        Hood::Wall(color) => {
            b.box_(Mat::BASE, at(end + 0.02), x, f + 0.55, wide + 0.24, 1.1, 0.12, color);
            b.box_(Mat::GRANITE, at(end + 0.02), x, f + 1.12, wide + 0.3, 0.04, 0.18, 0xb9b9b4);
        }
        Hood::Screen => well_screen(b, "447", d, x, f, half + 0.06),
        Hood::Rails => {
            for h in [0.32, 0.52, 0.72, 1.08] {
                b.box_(Mat::CHROME, at(end), x, f + h, wide + 0.18, 0.04, 0.04, RAIL);
            }
        }
        _ => {
            b.box_(Mat::GLASS, at(end), x, f + 0.57, wide + 0.12, 0.9, 0.02, GREEN);
            b.box_(Mat::CHROME, at(end), x, f + 1.08, wide + 0.18, 0.06, 0.06, RAIL);
        }
    }
    b.box_(Mat::BUMPS, at(-RUN - 0.4), x, f + 0.0105, wide, 0.025, 0.4, WHITE);
    // Incheon Line 2 has yellow boards of its own (incheon2.rs).
    if b.course.line.code == "Kb" {
        return;
    }
    for o in [-0.8, 0.8] {
        b.box_(Mat::STEEL, at(-7.15), x + o, (roof + f + 2.39) / 2., 0.047, roof - f - 2.39, 0.044, 0x777f89);
    }
    b.box_(Mat::RUBBER, at(-7.15), x, f + 2.39, 2.35, 0.57, 0.19, 0x141e26);
    b.face(labels.exit, at(-7.25), x, f + 2.39, 2.28, 0.535, if way > 0. { 0. } else { PI }, WHITE, 0.);
}

/// The heights are estimates, read against the screen doors.
fn cover(b: &Batch, x: f64, f: f64, d: f64, half: f64, hood: Hood, way: f64) {
    let (a, z) = if way > 0. { (d - RUN - 0.2, d + RUN + 0.1) } else { (d - RUN - 0.1, d + RUN + 0.2) };
    let side = half + 0.1;
    let n = 9.;
    let step = (z - a) / n;
    match hood {
        Hood::None | Hood::Wall(_) | Hood::Rails | Hood::Screen => {}
        Hood::Box => {
            let top = f + 2.75;
            b.box_(Mat::BASE, (a + z) / 2., x, top + 0.14, 2. * side + 0.3, 0.28, z - a + 0.3, 0xe2e4e2);
            for k in [-1., 1.] {
                b.box_(Mat::GLASS, (a + z) / 2., x + k * side, (f + 1.1 + top) / 2., 0.016, top - f - 1.1, z - a, 0xc4d8d6);
                for i in js::range_to(0., n) {
                    b.box_(Mat::STEEL, a + i * step, x + k * side, (f + top) / 2., 0.06, top - f, 0.06, 0xb4babb);
                }
            }
        }
        Hood::Barrel => {
            const PARTS: usize = 8;
            let spring = 1.9;
            let arc: [[f64; 2]; PARTS + 1] = std::array::from_fn(|i| {
                let t = PI * i as f64 / PARTS as f64;
                [x - side * js::cos(t), f + spring + 0.85 * js::sin(t)]
            });
            for i in js::range_to(0., n) {
                let u = a + i * step;
                for k in [-1., 1.] {
                    b.box_(Mat::STEEL, u, x + k * side, f + spring / 2., 0.06, spring, 0.06, 0xb9bfc1);
                }
                for w in arc.windows(2) {
                    b.rod(Mat::PAINT, b.coord(u, w[0][0], w[0][1]), b.coord(u, w[1][0], w[1][1]), 0.03, 0xb9bfc1, 0.06);
                }
            }
            b.sweep(Mat::GLASS, a, z, &arc.map(|[q, y]| P(q, y + 0.03)), 0xd3dee0, 1., 3.2);
            for k in [-1., 1.] {
                b.box_(Mat::GLASS, (a + z) / 2., x + k * side, f + (1.1 + spring) / 2., 0.016, spring - 1.1, z - a, 0xd3dee0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::pits::platforms;
    use crate::scene::platform_access::{stair_holes, stairs_way};
    use crate::scene::stations::bridge_hall::under_hall;
    use crate::scene::turnout::platform_access;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// The opening leaves room beside the doors and stays inside the platform, and is at one
    /// place for the trains of both directions.
    #[test]
    fn openings_leave_a_passage_beside_the_doors() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, code) in [("Ke", "A06"), ("Ke", "A07"), ("Ke", "A08"), ("Kf", "P122"), ("Kf", "P125"), ("Kf", "P130"), ("Kf", "P132"), ("Kd", "K261"), ("Kd", "K262"), ("Kd", "K263"), ("Kd", "K259"), ("Kd", "K257"), ("Kb", "I201"), ("Kb", "I202"), ("Kb", "I208"), ("K4", "447"), ("K4", "455"), ("K1", "100-1"), ("K1", "147"), ("K1", "156"), ("K1S", "P156"), ("K1S", "P172"), ("K1S", "P173"), ("K1S", "P176")] {
            let mut seen: Vec<[f64; 2]> = vec![];
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                // 대합실이 아는 계단의 시작은 에스컬레이터의 첫 단이다. 1 m 넘게 어긋나면 그 계단이 대합실로 이어지지 않는다.
                let access = platform_access(&c, st);
                if let Some(hall) = under_hall(&c, st, &platforms(&c, st), c.line.train.floor - 0.026, access, None) {
                    let start = access + stairs_way(&c, st) * if code == "P122" { -RUN } else { HEAD };
                    for d in hall.feet() {
                        assert!((hall.track_d(d) - start).abs() < 0.05_f64, "{code} {dir} {} {start}", hall.track_d(d));
                    }
                } else {
                    assert!(!matches!(code, "100-1" | "P172"), "{code} {dir}: 대합실이 없다");
                }
                // The other lines have platforms of other shapes.
                if line != "Ke" {
                    let Belts { half, .. } = belts(&c, st).unwrap_or_else(|| panic!("{code} {dir}"));
                    if line.starts_with("K1") || code == "K259" {
                        let wide = st.width.unwrap() / 2.0_f64;
                        for right in [false, true] {
                            let aside = outward(&c, st, right);
                            assert!(wide + aside - half > 1.6_f64, "{code} {dir} {aside}");
                            assert!(wide - aside - half > 0.4_f64, "{code} {dir} {aside}");
                        }
                    }
                    continue;
                }
                // The platform of the train is on the left in layout coordinates.
                assert_eq!(st.side, -1.0_f64, "{code} {dir}");
                // 구멍은 바깥 두 선로의 가운데에서 잰다. 검암은 섬이 정차 선로와 바깥 본선 사이에 있다.
                let gap = gap_at(&c, st.d);
                let inner = st.siding.as_deref() == Some("inner");
                let across = if inner { gap - 2.0_f64 * crate::scene::way::siding_at(&c, st.d) } else { gap };
                let holes = stair_holes(&c, st, across);
                let decks = platforms(&c, st);
                assert!(holes.len() == 2 && decks.len() == 2, "{code} {dir} {holes:?} {decks:?}");
                for (k, ([l, r], [left, right])) in holes.iter().zip(&decks).enumerate() {
                    let ends = [l + gap / 2.0_f64 - left, right - r - gap / 2.0_f64];
                    // 섬은 두 가장자리에 모두 선로가 있고, 그 밖의 승강장은 선로 쪽의 반대편이 벽이다.
                    let wall = if st.siding.is_some() { None } else { Some(k) };
                    for (side, room) in ends.into_iter().enumerate() {
                        let least = if wall == Some(side) { 0.3_f64 } else { 1.1_f64 };
                        assert!(room > least, "{code} {dir} {k} {side} {room}");
                    }
                }
                // Mirrored for the other direction.
                let own = if dir > 0.0_f64 { holes[1] } else { [-holes[0][1], -holes[0][0]] };
                seen.push(own);
            }
            if seen.is_empty() {
                continue;
            }
            assert!((seen[0][0] - seen[1][0]).abs() < 0.05_f64, "{code} {seen:?}");
        }
    }
}
