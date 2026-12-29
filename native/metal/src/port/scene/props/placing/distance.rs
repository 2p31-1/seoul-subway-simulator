//! The distance posts of the national railway. The boards of `wayside_boards.rs`
//! follow a figure of a textbook for metros. Beside these lines the plate is
//! low, on a thin post outside of the masts, and there is one on either side:
//! Bubal, Yeoju, Mangu, Daegok and Hoegi, and the film y1SC3C0GhiI from Pangyo
//! to Yeoju (468, 834, 1122, 1134, 1254, 1467 and 2235 s).
use super::track::{BEHIND, LINE, SLOPE, cabinets, coil_in, free};
use super::*;
use crate::course::Course;
use crate::material::Mat;
use crate::scene::korean_signs::is_korail;
use crate::scene::off_tracks::on_siding;
use crate::scene::other_lines::line_beside;
use crate::scene::rail_ground::{ground_beside, rail_decks};
use crate::scene::rail_signals::places::{korail, rails};
use crate::scene::rail_signals::plan_head::other_operator;
use crate::scene::verge::{barriers, scrub};
use crate::scene::way::outer_axis;
use crate::scene::wayside::drawn_beside;
use crate::scene::wayside_plan::{MarkerKind, WaysidePlan, WaysideSite};
use crate::seoul::map::climbs;
use crate::seoul::trunk::Home;
use std::sync::Arc;

/// Middle of the plate above the rail, 0.6 to 0.75 m by the frames of the film.
pub(crate) const LOW_PLATE: f64 = 0.65;
/// From the outermost track to the post. The film gives 3.3 to 4.0 m. This is
/// the line of the boxes behind the trough, inside of the fence.
const OUT: f64 = LINE + BEHIND;
/// The post goes this far into the ground, which some banks have lower.
const DEEP: f64 = 0.5;

/// Whether the road at `d` is the national railway's own, in tunnels too. Lines 1
/// and 4 are Seoul Metro's between Seoul Station and Cheongnyangni and north of
/// Namtaeryeong, and Sosa to Wonsi has another operator. The border is
/// taken to be halfway between two stations, as for the current.
fn own_road(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    korail(c) && is_korail(&c.line, &st.stop.code, st.outside) && !other_operator(c, d)
}
/// Whether the distance posts at `d` have the low plate.
pub(crate) fn low_plates(c: &Course, d: f64) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    !crate::material::WEB_LOOK && own_road(c, d)
}

/// Places of the posts at `d` on the banks to the left and to the right. A side
/// without a free bank has none, and on the left the caller finds another place.
pub(crate) fn distance_places(b: &Batch, d: f64) -> Vec<f64> {
    if low_plates(&b.course, d) { places(b, d) } else { vec![] }
}
fn places(b: &Batch, d: f64) -> Vec<f64> {
    [-1., 1.].into_iter().filter(|side| banked(b, d, *side)).map(|side| outer_axis(&b.course, d, side) + side * OUT).collect()
}
fn banked(b: &Batch, d: f64, side: f64) -> bool {
    /// The pipe rail of `track.rs` before a bridge ends 15 m from it.
    const BRIDGE: f64 = 16.;
    /// From any track centre, as for the trough.
    const ROOM: f64 = 2.68;
    let c = &*b.course;
    let outer = |d: f64| outer_axis(c, d, side);
    level_bank(c, d, side)
        && free(b, d, side, &outer, OUT, SLOPE)
        && !rail_decks(c).iter().any(|s| d > s.a - BRIDGE && d < s.z + BRIDGE)
        && !walled(&b.course, d, side)
        && !line_beside(c, d, outer(d) + side * LINE)
        // Nor on the side tracks that the land draws from the map.
        && !on_siding(c, d, outer(d) + side * OUT)
        && !scrub(c, d, side)
        && !coil_in(c, d - 3., d + 3.)
        // The fork south of Guro lays roads of its own beside this one.
        && !rails(c, d).into_iter().chain(drawn_beside(c, d)).any(|axis| js::abs(axis - outer(d) - side * OUT) < ROOM)
}

/// Whether the bank on `side` lies at the level of these rails. The opposite road, always on
/// the right, can run at a level of its own, and one that climbs alone has a wall on either side.
fn level_bank(c: &Course, d: f64, side: f64) -> bool {
    const APART: f64 = 0.3;
    let up = c.beside(d);
    js::abs(up) < APART || side < 0. && !(up < 0. && climbs(c, d))
}
/// Whether a wall of the tables stands on this side. Over the rails of another line the
/// walls are those of that line, and its table can have some that this one has not.
fn walled(c: &Arc<Course>, d: f64, side: f64) -> bool {
    let wall = |c: &Course, d: f64, side: f64| barriers(c, d - 3., d + 3.).iter().any(|r| r.side == 0. || r.side == side);
    let home = Home::of(c, d, d, |_, _, _| true);
    let (line, at) = (&home.course, home.reference(d));
    let turn = if home.mirrored() { -1. } else { 1. };
    wall(c, d, side) || wall(line, at, side * turn * c.layout_sign(d) * line.layout_sign(at))
}

/// The distance posts, the cases and the boxes on one bank within `reach` of `d`: along the
/// course and across it.
fn standing(b: &Batch, d: f64, side: f64, reach: f64) -> Vec<[f64; 2]> {
    /// A post stands up to this far from its own distance.
    const SHIFT: f64 = 4.2;
    let c = &b.course;
    let outer = |d: f64| outer_axis(c, d, side);
    let plan = WaysidePlan::of(c);
    let post = |s: &WaysideSite| match s {
        WaysideSite::Marker(m) if matches!(m.kind, MarkerKind::Metres { .. }) => Some(m.post.unwrap_or(m.d)),
        _ => None,
    };
    let posts = plan.sites_in(d - reach - SHIFT, d + reach + SHIFT).iter().filter_map(post);
    let posts = posts.filter(|at| js::abs(at - d) < reach && own_road(c, *at) && banked(b, *at, side));
    posts.map(|at| [at, outer(at) + side * OUT]).chain(cabinets(b, d, side, &outer, reach)).collect()
}
/// Whether a bush of this `width` with its root at `x` leaves what stands on the bank free.
/// A plate among the twigs cannot be read, nor a case opened.
pub(crate) fn off_bush(b: &Batch, d: f64, x: f64, side: f64, width: f64) -> bool {
    /// The twigs reach 0.77 of the drawn width, which is up to 1.22 times `width`.
    const TWIGS: f64 = 0.94;
    /// Half the length of a case.
    const HALF: f64 = 0.55;
    #[cfg(test)]
    if super::super::BARE.get() {
        return true;
    }
    let reach = width * TWIGS + HALF;
    crate::material::WEB_LOOK || standing(b, d, side, reach).iter().all(|[at, off]| js::hypot(&[at - d, off - x]) >= reach)
}

/// A plate of `size` with the picture `sign` on its post at `x`.
pub(crate) fn distance_post(b: &Batch, sign: Mat, d: f64, x: f64, [w, h]: [f64; 2]) {
    const POST: f64 = 0.024;
    let foot = ground_beside(&b.course, d, x, POST).unwrap_or(SLOPE) - DEEP;
    let top = LOW_PLATE + h / 2.;
    b.pole(Mat::STEEL, d, x, (foot + top) / 2., POST, top - foot, 0xacafb2);
    b.box_(Mat::BASE, d - 0.030, x, LOW_PLATE, w + 0.01, h + 0.01, 0.010, 0x666d72);
    b.face(sign, d - 0.037 - b.print_gap(d), x, LOW_PLATE, w, h, 0., 0xffffff, 0.);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::wayside_boards::kilopost;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure, make_departure};

    /// On the banks the posts keep clear of every train, and their low
    /// plates are on posts that reach the ground. Other railways have none.
    /// The places are asked directly, for tests keep the look of the web.
    #[test]
    fn posts_stand_on_the_banks_outside_of_the_masts() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, there) in [("Kh", true), ("Kc", true), ("Kf", true), ("K1", true), ("K2", false)] {
            let (plan, tracks) = departure(&data, line, 0, 1., None, None);
            let c = Arc::new(Course::new(&plan.line, 1., &tracks));
            let kit = Surfaces::open();
            assert_eq!(korail(&c), there, "{line}");
            if !there {
                continue;
            }
            let (mut posts, mut both) = (0, 0);
            for site in &WaysidePlan::of(&c).sites {
                let WaysideSite::Marker(m) = site else { continue };
                if !matches!(m.kind, MarkerKind::Metres { .. }) {
                    continue;
                }
                let d = m.post.unwrap_or(m.d);
                let b = Batch::new(&c, &kit, "");
                let places = places(&b, d);
                posts += places.len();
                both += usize::from(places.len() == 2);
                for x in places {
                    let gap = rails(&c, d).into_iter().map(|axis| (axis - x).abs()).fold(f64::INFINITY, f64::min);
                    assert!(gap > 2.35 + 0.11, "{line} {d}: {gap}");
                    assert!(!c.tunnel(d), "{line} {d}");
                    let b = Batch::new(&c, &kit, "");
                    kilopost(&b, m, x);
                    let heights: Vec<[f64; 2]> = b
                        .finish()
                        .draws
                        .iter()
                        .flat_map(|r| &r.instances)
                        .map(|i| {
                            let (y, half) = (f64::from(i.columns[3][1]) - c.frame(d).y, f64::from(i.columns[1][1]).abs() / 2.);
                            [y - half, y + half]
                        })
                        .collect();
                    let low = heights.iter().map(|h| h[0]).fold(f64::INFINITY, f64::min);
                    let high = heights.iter().map(|h| h[1]).fold(f64::NEG_INFINITY, f64::max);
                    assert!(high < 1.35 && low < SLOPE, "{line} {d}: {low} {high}");
                }
            }
            println!("{line}: {posts} posts, {both} pairs");
            assert!(posts > 0 && both > 0, "{line}");
        }
    }

    /// The bushes that `verge` plants on the banks leave the posts, the cases and the boxes
    /// free, with all their twigs.
    #[test]
    fn no_bush_grows_over_a_post_or_a_case() {
        use crate::material::Material;
        use crate::scene::seoul_facades::FOLIAGE;
        use crate::scene::verge::verge;
        // Only the app has it.
        if crate::material::WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        let (mut wrong, mut things, mut bushes): (Vec<String>, usize, usize) = (vec![], 0, 0);
        for (line, dir) in [("K1", 1.0_f64), ("K1", -1.0_f64), ("Kf", 1.0_f64)] {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&data, line, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for site in &WaysidePlan::of(&c).sites {
                let d: f64 = site.d();
                if d < 20.0_f64 || d > c.length - 20.0_f64 {
                    continue;
                }
                for side in [-1.0_f64, 1.0_f64] {
                    let b = Batch::new(&c, &kit, "");
                    let all: Vec<_> = standing(&b, d, side, 4.0_f64).into_iter().map(|[at, x]| (at, b.coord(at, x, 0.0_f64))).collect();
                    if all.is_empty() {
                        continue;
                    }
                    things += all.len();
                    verge(&b, d - 10.0_f64, d + 10.0_f64, side, &|d| outer_axis(&c, d, side), false);
                    let draws = b.finish().draws;
                    for i in draws.iter().filter(|r| r.material == FOLIAGE).flat_map(|r| &r.instances) {
                        let [across, root] = [0_usize, 3].map(|k| [0_usize, 2].map(|n| f64::from(i.columns[k][n])));
                        let twigs: f64 = 0.77_f64 * js::hypot(&across);
                        bushes += 1;
                        for (at, p) in &all {
                            let far: f64 = js::hypot(&[root[0] - p.x, root[1] - p.z]);
                            if far < twigs {
                                wrong.push(format!("{line} {dir:+} {at:.1}: twigs of {twigs:.2} m at {far:.2} m"));
                            }
                        }
                    }
                }
            }
        }
        println!("{things} posts and cases, {bushes} bushes");
        assert!(things > 100 && bushes > 100 && wrong.is_empty(), "{things} {bushes} {wrong:#?}");
    }

    /// Nor does a post stand in the roads that the fork south of Guro lays itself: the
    /// shuttle has one 4.8 m to its left just past the platform.
    #[test]
    fn posts_keep_off_the_roads_of_the_fork() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        for line in ["K1", "K1S", "K1D", "K1G"] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| st.stop.code == "141").unwrap();
                let b = Batch::new(&c, &kit, "");
                let mut beside = 0;
                for d in js::through(90., 1090., 4.).map(|u| st.d + dir * u) {
                    let roads = drawn_beside(&c, d);
                    beside += roads.len();
                    for x in places(&b, d) {
                        let gap = roads.iter().map(|axis| js::abs(axis - x)).fold(f64::INFINITY, js::min);
                        assert!(gap > 2.35 + 0.11, "{line} {dir:+} {:+.0}: {gap}", d - st.d);
                    }
                }
                assert!(beside > 0, "{line} {dir:+}");
            }
        }
    }

    /// Plates of the national railway end where its road does, in both directions.
    #[test]
    fn other_operators_have_no_low_plates() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let cases: [(&str, &[&str], &[&str]); 5] = [
            ("K1", &["서울역", "종각", "동대문", "청량리"], &["남영", "회기", "부천"]),
            ("K4", &["노원", "동작", "사당", "남태령"], &["선바위", "금정", "안산"]),
            ("Ki", &["소새울", "시흥시청", "원시"], &["일산", "대곡"]),
            ("Kh", &[], &["판교", "부발"]),
            ("K3", &["지축", "대화"], &[]),
        ];
        for (line, others, own) in cases {
            for dir in [1., -1.] {
                let (plan, tracks) = departure(&data, line, 0, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                for (names, there) in [(others, false), (own, true)] {
                    for name in names {
                        let st = c.stations.iter().find(|st| st.stop.name == *name).unwrap_or_else(|| panic!("{line} {name}"));
                        // The terminals have stations on one side only.
                        let d = js::min(js::max(st.d, 1.), c.length - 1.);
                        assert_eq!(own_road(&c, d), there, "{line} {name} {dir}");
                        assert_eq!(low_plates(&c, d), there && !crate::material::WEB_LOOK, "{line} {name} {dir}");
                    }
                }
            }
        }
    }

    /// On the shared map the shuttle passes the walls of Line 1 between Yeongdeungpo and
    /// Sindorim, which its own table does not have. No post stands in them.
    #[test]
    fn posts_keep_off_the_walls_of_the_line_below() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("K1G").stops.len() - 1 };
            let (plan, tracks) = make_departure(&data, "K1G", start, dir, None, None, true);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let from: f64 = c.stations.iter().find(|s| s.stop.code == "139").unwrap().d;
            for metres in [600.0_f64, 700.0_f64, 800.0_f64] {
                let d: f64 = from + dir * metres;
                let sides: Vec<f64> = [-1.0_f64, 1.0_f64].into_iter().filter(|side| walled(&c, d, *side)).collect();
                // The wall lies on the left of a train to Yeongdeungpo.
                let far: f64 = dir * c.layout_sign(d);
                if !sides.contains(&far) {
                    wrong.push(format!("{dir} {metres}: walls on {sides:?}, not on {far}"));
                }
                let b = Batch::new(&c, &kit, "");
                if places(&b, d).iter().any(|x| (x - outer_axis(&c, d, far) - far * OUT).abs() < 0.01_f64) {
                    wrong.push(format!("{dir} {metres}: a post in the wall"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// South of Guro and of Gangmae the down road climbs alone. A post for its trains does not
    /// hang at their level over the bank of the other road, nor outside of the wall of the ramp.
    #[test]
    fn no_post_hangs_beside_a_road_of_another_level() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        for (line, dir) in [("K1S", 1.0_f64), ("K1S", -1.0_f64), ("Kc", 1.0_f64), ("Kc", -1.0_f64)] {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = make_departure(&data, line, start, dir, None, None, true);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let mut seen: usize = 0;
            for site in &WaysidePlan::of(&c).sites {
                let WaysideSite::Marker(m) = site else { continue };
                let d: f64 = m.post.unwrap_or(m.d);
                let up: f64 = c.beside(d);
                if !matches!(m.kind, MarkerKind::Metres { .. }) || up.abs() < 0.5_f64 || c.tunnel(d) {
                    continue;
                }
                seen += 1;
                let places = places(&Batch::new(&c, &kit, ""), d);
                assert!(places.iter().all(|x| *x < 0.0_f64), "{line} {dir} {d:.0}: {up:.1} {places:?}");
                assert!(up > 0.0_f64 || !climbs(&c, d) || places.is_empty(), "{line} {dir} {d:.0}: {up:.1} {places:?}");
            }
            assert!(seen > 0, "{line} {dir}");
        }
    }

    /// The express trains to Seoul Station run on the mains between the roads of the locals, and the Gwangmyeong
    /// shuttle on the link of Yeongdeungpo beside them. From there too no post stands in the road of another train.
    #[test]
    fn posts_keep_off_the_locals_beside_the_mains() {
        use crate::scene::way::{far_siding_at, siding_at};
        use crate::seoul::service::{Booking, read_runs, runs_file};
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let runs = read_runs(&city::read(&format!("data/{}", runs_file("K1S", 0.0_f64))).unwrap(), "K1S").unwrap();
        let mut wrong: Vec<String> = vec![];
        let yards: Vec<[f64; 4]> = crate::seoul::pack::yards().values().flat_map(|r| r.iter().copied()).collect();
        for (line, dir) in [("K1S", 1.0_f64), ("K1S", -1.0_f64), ("K1G", 1.0_f64), ("K1G", -1.0_f64)] {
            let booking = (line == "K1S").then(|| {
                let run = runs.iter().find(|r| r.key == "K1S" && r.type_ == "서울 급행" && r.dir == dir).unwrap();
                Booking { run: run.clone(), day: 0.0_f64, at: 0, runs: runs.clone() }
            });
            let first = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let start = booking.as_ref().map_or(first, |b| b.run.calls[0].station as usize);
            let (plan, tracks) = make_departure(&data, line, start, dir, booking.as_ref(), None, true);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for site in &WaysidePlan::of(&c).sites {
                let WaysideSite::Marker(m) = site else { continue };
                let d: f64 = m.post.unwrap_or(m.d);
                if c.tunnel(d) {
                    continue;
                }
                let st = c.nearest(d);
                let mut places = if matches!(m.kind, MarkerKind::Metres { .. }) { places(&Batch::new(&c, &kit, ""), d) } else { vec![] };
                if !places.iter().any(|x| *x < 0.0_f64) {
                    places.extend(crate::scene::wayside::post_position(&c, d, false, 0.345_f64, 2.12_f64, false));
                }
                let locals = crate::seoul::map::l1::trunk_pair(&c, d);
                let roads: Vec<f64> = locals.iter().filter(|r| js::abs(r[1]) < 4.0_f64).map(|r| r[0]).chain([0.0_f64, crate::scene::way::gap_at(&c, d)]).collect();
                let near = places.iter().flat_map(|x| roads.iter().map(move |r| js::abs(r - x))).fold(f64::INFINITY, f64::min);
                for x in &places {
                    // 지도의 측선도 이 표지에 닿는지.
                    let p = c.place(d, x * c.layout_sign(d), 0.0_f64);
                    let cross = yards.iter().filter_map(|[x0, z0, x1, z1]| {
                        let (dx, dz) = (x1 - x0, z1 - z0);
                        let t = (((p.x - x0) * dx + (p.z - z0) * dz) / (dx * dx + dz * dz)).clamp(0.0_f64, 1.0_f64);
                        let off = js::hypot(&[p.x - x0 - t * dx, p.z - z0 - t * dz]);
                        (off < 1.8_f64).then_some(off)
                    });
                    if let Some(off) = cross.reduce(f64::min) {
                        println!("측선 {line} {dir:+} {d:.0} {} {:+.0} {:?}: 표지 {x:.2}, 측선까지 {off:.2}, 바깥 {:.2?}, 간격 {:.2}, 줄기 {roads:.2?}, 붙은 선로 {:.2?}, 아는 선로 {:.2?}",
                            st.stop.name, d - st.d, m.kind, [-1.0_f64, 1.0_f64].map(|s| outer_axis(&c, d, s)), crate::scene::way::gap_at(&c, d), crate::scene::yard_joins::joins_beside(&c, d), rails(&c, d));
                    }
                }
                if near < 1.8_f64 {
                    wrong.push(format!(
                        "{line} {dir:+} {} {:+.0} {:?}: 표지 {places:.2?} 열차의 선로 {roads:.2?} 바깥 {:.2?} 옆 {:.2} {:.2} 아는 선로 {:.2?}",
                        st.stop.name,
                        d - st.d,
                        m.kind,
                        [-1.0_f64, 1.0_f64].map(|s| outer_axis(&c, d, s)),
                        siding_at(&c, d),
                        far_siding_at(&c, d),
                        rails(&c, d)
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}곳\n{}", wrong.len(), wrong.join("\n"));
    }
}
