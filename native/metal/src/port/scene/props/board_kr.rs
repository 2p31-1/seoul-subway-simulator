//! Boards beside the track of the national railway that `wayside_boards` and
//! `stop_sign_kr` do not have, drawn after photographs of Incheon, Bubal and
//! Yeoju and a cab view of the Gyeonggang line. None of them has lettering.
//! Metres. Sizes were scaled from the masts and rails next to them, est.
use super::form::{Form, MATTE, METAL, Made};
use super::stop_sign_kr::{StopSign, stop_sign};
use super::*;
use crate::js::PI;
use crate::model::Range;
use crate::scene::buffer_stop_model::finish;
use crate::scene::incheon_terminal::OFFSET;
use std::collections::HashMap;
use std::sync::Mutex;

/// +Z looks at the train, so +X is on the right of its driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Board {
    /// White with a red zigzag, beside the end of the overhead wire. Its
    /// meaning is taken from its place. p is in the middle of the plate. This
    /// one has arms to a wall on the left.
    WireEndWall,
    /// The same, hung from the edge of a roof.
    WireEndRoof,
    /// White, red and white bands on the arms of a mast. What it says is not
    /// known. p is on the axis of the mast at the rail head.
    Bands,
    /// Back and post of the board with four black wedges. p is at the foot of
    /// the post, level with the rails.
    End,
}
use Board::*;

/// Width and height of the zigzag plate.
const ZIGZAG: [f64; 2] = [0.36, 0.60];
/// From the middle of the plate to the wall and to the underside of the roof.
const WALL: f64 = 0.48;
const ROOF: f64 = 0.64;
/// The banded plate, from the mast to its middle, and that above the rail.
const PLATE: [f64; 2] = [0.40, 0.64];
const ASIDE: f64 = 0.46;
const RISE: f64 = 3.9;
/// Middle of the board at the end of a track: 0.5 to 1.0 m over the bar in
/// three photographs, est.
pub(crate) const END: f64 = 1.85;

const WHITE: u32 = 0xe9e9e4;
const RED: u32 = 0xc4232a;
const ZINC: u32 = 0x8f9596;
const DARK: u32 = 0x3a3e3d;

pub fn mesh(kind: Board, lod: Lod) -> Arc<Made> {
    static CACHE: LazyLock<Mutex<HashMap<(Board, bool), Arc<Made>>>> = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, near))
        .or_insert_with(|| {
            let mut f = Form::default();
            match kind {
                WireEndWall | WireEndRoof => zigzag(&mut f, kind, near),
                Bands => bands(&mut f, near),
                End => end(&mut f, near),
            }
            Arc::new(f.done())
        })
        .clone()
}

fn zigzag(f: &mut Form, kind: Board, near: bool) {
    let [w, h] = ZIGZAG;
    f.block(MATTE, WHITE, [0., 0., 0.], [w, h, 0.006], 0.);
    // Down from the upper right, a step back to the right and on to the lower left.
    let upper = [[-0.06, -0.02], [0.03, -0.02], [0.15, 0.27], [0.06, 0.27]];
    let lower = [[-0.14, -0.27], [-0.07, -0.27], [0.09, 0.04], [0., 0.04]];
    for part in [upper, lower] {
        f.slab(MATTE, RED, &part, 0.006, 0.004);
    }
    let sides = if near { 8 } else { 3 };
    if kind == WireEndWall {
        for y in [-0.2, 0.2] {
            f.rod(METAL, ZINC, [-WALL, y, -0.016], [w / 2. - 0.04, y, -0.016], 0.012, sides);
        }
    } else {
        for x in [-0.12, 0.12] {
            f.rod(METAL, ZINC, [x, -h / 2. + 0.05, -0.016], [x, ROOF, -0.016], 0.012, sides);
        }
    }
}

fn bands(f: &mut Form, near: bool) {
    let [w, h] = PLATE;
    // The corners away from the mast are cut.
    const CUT: f64 = 0.05;
    let (l, r, y) = (ASIDE - w / 2., ASIDE + w / 2., h / 2.);
    let outline = [[l, RISE - y], [r - CUT, RISE - y], [r, RISE - y + CUT], [r, RISE + y - CUT], [r - CUT, RISE + y], [l, RISE + y]];
    f.slab(MATTE, WHITE, &outline, 0.003, 0.006);
    f.block(MATTE, RED, [ASIDE, RISE, 0.004], [w, h / 3., 0.004], 0.);
    for y in [RISE - y + 0.03, RISE + y - 0.03] {
        f.rod(METAL, ZINC, [0.12, y, -0.018], [r - 0.06, y, -0.018], 0.014, if near { 8 } else { 3 });
        if near {
            // The band round the mast, which is 0.27 m thick up there.
            f.turned(METAL, ZINC, [0., y - 0.02, 0.], &[(0.15, 0.), (0.15, 0.04)], 16);
        }
    }
}

fn end(f: &mut Form, near: bool) {
    f.rod(METAL, DARK, [0., 0.05, 0.], [0., END, 0.], 0.025, if near { 8 } else { 4 });
    f.block(MATTE, DARK, [0., END, 0.045], [0.42, 0.42, 0.03], 0.);
}

/// `build` nearby and its plain form from there to `reach`, seen from `center`.
fn ranged(b: &Batch, center: Vector3, reach: f64, build: impl Fn(&Batch, Lod)) {
    for (lod, near, far) in [(Lod::Near, 0., 30.), (Lod::Mid, 30., reach)] {
        let part = Batch::new(&b.course, &b.kit, "Track boards");
        build(&part, lod);
        let mut model = part.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center, near, far, hysteresis: 0. });
        }
        b.append(model);
    }
}

/// The board over the bar of a heap of ballast. `foot` is on the rails and
/// `center` the place of the heap, so that both come and go together.
pub(crate) fn end_board(b: &Batch, foot: Vector3, yaw: f64, center: Vector3) {
    #[cfg(test)]
    if BARE.get() {
        return;
    }
    ranged(b, center, 300., |b, lod| {
        mesh(End, lod).put(b, foot, yaw);
        let (s, c) = js::sin_cos(yaw);
        let ahead = 0.065;
        b.solid(&UNITS.plane, finish(b, false), foot.x + s * ahead, foot.y + END, foot.z + c * ahead, 0.4, 0.4, 1., 0xffffff, yaw);
    });
}

/// From Bubal back to the mast with the banded plate, on the side of Icheon.
/// The cab view y1SC3C0GhiI passes it at 2280 s, some 3 s after the end of the
/// bridge and 4 s before the first points, which OSM has at 540 and 366 m.
/// Est., to 30 m.
const BUBAL: f64 = 440.;

/// Whether the mast at `d` and `post` beside the road on `axis` is that one.
fn banded_mast(c: &crate::course::Course, d: f64, axis: f64, post: f64) -> bool {
    if c.line.code != "Kh" || (post - axis) * c.dir > 0. {
        return false;
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "K418") else { return false };
    let off = d - (st.d - c.dir * BUBAL);
    // Half a span to either side: one mast of the row.
    js::abs(off) <= crate::scene::catenary::span(c) / 2.
}
/// The banded plate on the one mast where it was seen from the train. It looks
/// at the trains towards Yeoju, and hangs on the side of their road.
pub(crate) fn banded_plate(b: &Batch, d: f64, axis: f64, post: f64) {
    #[cfg(test)]
    if BARE.get() {
        return;
    }
    if !banded_mast(&b.course, d, axis, post) {
        return;
    }
    let turn = if b.course.dir < 0. { PI } else { 0. };
    let (p, yaw) = (b.coord(d, post, 0.), b.frame(d).yaw + turn);
    ranged(b, p, 300., |b, lod| mesh(Bands, lod).put(b, p, yaw));
}

/// Where things stand at Incheon: metres towards the hall and to the right,
/// as in `incheon_terminal`.
struct Incheon {
    /// Beside the end of road 1, on the wall of the hall. The pictures have it
    /// on a column of the open hall, which is not modelled.
    wall: [f64; 2],
    /// Beside the end of road 2, under the edge of the roof.
    roof: [f64; 2],
    /// Between roads 2 and 3, and between the rails of road 3.
    post: [f64; 2],
    plate: [f64; 2],
}
/// Heights of the middle of the zigzag plates over the platform and the rail.
const WALLED: f64 = 2.5;
const ROOFED: f64 = 4.42;

fn places(half_train: f64, edge: f64, gap: f64, mast: impl Fn(f64) -> bool) -> Incheon {
    // Between two pilasters of the wall and off the row of masts.
    let u = [114.5, 111.5].into_iter().find(|u| !mast(*u)).unwrap_or(114.5);
    // The distances from the nose are those of `stop_sign_kr`.
    let nose = OFFSET + half_train;
    Incheon { wall: [u, -3.02], roof: [180.5, gap - edge - 0.25], post: [nose + 1.5, gap + 2.16], plate: [nose + 0.8, gap + 4.32] }
}

/// The boards at the ends of the roads at Incheon on line 1. Indoor 3d36252f
/// and 84522f15 have the zigzag beside the heaps of two roads, geophoto
/// ko28247 the stop sign between roads 2 and 3 and the plate on road 3. How
/// far they are from the ends is an estimate.
pub(crate) fn incheon(b: &Batch, at: &dyn Fn(f64) -> f64, x: &dyn Fn(f64) -> f64, floor: f64, edge: f64, gap: f64) {
    #[cfg(test)]
    if BARE.get() {
        return;
    }
    let c = &*b.course;
    let site = places(c.half_train, edge, gap, |u| crate::scene::rail_signals::places::mast(c, at(u)));
    let turn = if c.dir < 0. { PI } else { 0. };
    let pose = |[u, q]: [f64; 2], y: f64| (b.coord(at(u), x(q), y), b.frame(at(u)).yaw + turn);
    for (kind, place, y) in [(WireEndWall, site.wall, floor + WALLED), (WireEndRoof, site.roof, ROOFED)] {
        let (p, yaw) = pose(place, y);
        ranged(b, p, 200., |b, lod| mesh(kind, lod).put(b, p, yaw));
    }
    let cars = c.line.train.count as u32;
    for (kind, place, reach) in [(StopSign::Post, site.post, 250.), (StopSign::Track, site.plate, 120.)] {
        let (p, yaw) = pose(place, 0.);
        ranged(b, p, reach, |b, lod| stop_sign(b, p, yaw, lod, kind, cars));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::catenary::{ORIGIN, span};
    use crate::scene::props::mast_kr;
    use crate::scene::rail_signals::places::{mast, rails, sites};
    use crate::scene::way::gap_at;
    use crate::scene::wayside_plan::{WaysidePlan, WaysideSite};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    const ALL: [Board; 4] = [WireEndWall, WireEndRoof, Bands, End];
    /// No board comes nearer to a track centre, as in `rail_signals`.
    const ROOM: f64 = 1.7;
    static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&city::read("data/seoul.json").unwrap()).unwrap());

    fn course(line: &str, dir: f64) -> Arc<Course> {
        let (plan, tracks) = departure(&DATA, line, 0, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    }
    /// Whether a signal stands within `long` metres along the track.
    fn taken(c: &Arc<Course>, d: f64, x: f64, long: f64) -> bool {
        let plan = WaysidePlan::of(c);
        let signal = |s: &WaysideSite| matches!(s, WaysideSite::Signal(h) if (h.d - d).abs() < long);
        plan.sites_in(d - 8., d + 8.).iter().any(signal)
            || sites(c, d - long, d + long).iter().any(|s| (s.x - x).abs() < 0.9)
    }

    #[test]
    fn costs_and_volumes() {
        for kind in ALL {
            for (lod, most) in [(Lod::Near, 260), (Lod::Mid, 80)] {
                let made = mesh(kind, lod);
                println!("{kind:?} {lod:?} {:.3?} {}", made.bounds(), made.triangles());
                assert!(made.triangles() <= most, "{kind:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{kind:?}");
            }
        }
    }
    /// The plate hangs over the number of the mast, above the drain, the
    /// trough and the cases on the shoulder, the highest of which is 2 m.
    #[test]
    fn the_banded_plate_leaves_the_mast_its_number() {
        let [low, _] = mesh(Bands, Lod::Near).bounds();
        assert!(low[1] > mast_kr::PLATE + mast_kr::SIZE[1] / 2. + 0.1, "{low:?}");
        assert!(low[1] > 2.5);
    }
    /// One mast of the row on either course, on the outer side of the road
    /// towards Yeoju, clear of the trains and the signals.
    #[test]
    fn one_mast_before_bubal_has_the_plate() {
        for dir in [1., -1.] {
            let c = course("Kh", dir);
            let st = c.stations.iter().find(|s| s.stop.code == "K418").unwrap();
            let mut found = vec![];
            let mut d = ORIGIN;
            while d < c.length {
                for axis in [0., gap_at(&c, d)] {
                    for post in [axis - 2.41, axis + 2.41] {
                        // Only the outer side of a road has a mast.
                        let outer = rails(&c, d).iter().all(|r| (r - post).abs() > 2.4);
                        if outer && banded_mast(&c, d, axis, post) {
                            found.push((d, axis, post));
                        }
                    }
                }
                d += span(&c);
            }
            let [(d, axis, post)] = found[..] else { panic!("{dir} {found:?}") };
            println!("{dir} {:.1} m from Bubal, mast {post:.2}, road {axis:.2}", (d - st.d) * dir);
            assert!(((st.d - d) * dir - BUBAL).abs() <= span(&c) / 2.);
            let b = Batch::new(&c, &Surfaces::open(), "");
            banded_plate(&b, d, axis, post);
            assert!(!b.finish().draws.is_empty());
            let b = Batch::new(&c, &Surfaces::open(), "");
            // Its place in the world, from the pose that is drawn.
            let yaw = b.frame(d).yaw + if dir < 0. { PI } else { 0. };
            let (p, road) = (b.coord(d, post, 0.), b.coord(d, axis, 0.));
            let inner = ASIDE + PLATE[0] / 2.;
            let (x, z) = (p.x + js::cos(yaw) * inner, p.z - js::sin(yaw) * inner);
            let left = js::hypot(&[x - road.x, z - road.z]);
            println!("{left:.3} m from the track");
            assert!(left < 2.41 && left >= ROOM, "{left}");
            let lean = js::abs(js::sin(c.frame(d).roll)) * (RISE + PLATE[1] / 2.);
            let overhang = js::abs(c.curvature(d)) * js::pow(c.line.train.length, 2.) * 0.066;
            assert!(left > c.line.train.width / 2. + lean + overhang + 0.045);
            assert!(!taken(&c, d, post, 1.2));
        }
    }
    /// Clear of the trains on all three roads, of the masts and the signals,
    /// from whichever end the course is counted.
    #[test]
    fn boards_at_incheon_keep_their_room() {
        for dir in [1., -1.] {
            let c = course("K1", dir);
            let st = if dir > 0. { c.stations.last() } else { c.stations.first() }.unwrap();
            assert_eq!(st.stop.code, "161");
            let gap = 2. * st.edge + st.width.unwrap();
            let zero = st.d + if dir < 0. { OFFSET } else { 0. };
            let at = |u: f64| zero + dir * u;
            let x = |q: f64| if dir > 0. { q } else { gap - q };
            let site = places(c.half_train, st.edge, gap, |u| mast(&c, at(u)));
            let roads = [0., gap, gap + 4.32];
            let near = |q: f64, half: f64| roads.iter().map(|r| (r - q).abs() - half).fold(f64::INFINITY, js::min);
            for ([u, q], half) in [(site.wall, ZIGZAG[0] / 2.), (site.roof, ZIGZAG[0] / 2.), (site.post, 0.18)] {
                assert!(near(q, half) >= ROOM, "{dir} {u} {q}");
                assert!(!taken(&c, at(u), x(q), 1.4), "{dir} {u} {q}");
            }
            assert!(!mast(&c, at(site.wall[0])));
            // The masts are left of road 1 and beyond the platform of road 3,
            // and the cables, cases and drains outside all three roads.
            assert!(site.post[1] > roads[1] && site.post[1] < roads[2]);
            // Under the roof, whose edge is 0.25 m past that of the platform.
            assert!(ROOFED + ROOF < 5.16 && ROOFED - ZIGZAG[1] / 2. > 3.8);
            // The train stops short of its signs, and they stand short of the heap.
            let nose = OFFSET + c.half_train;
            for [u, _] in [site.post, site.plate] {
                assert!(u > nose + 0.5 && u < OFFSET + 118.2 - 5., "{u}");
            }
            assert!(site.wall[0] < 118.2 && site.roof[0] < OFFSET + 118.2);
            let b = Batch::new(&c, &Surfaces::open(), "");
            incheon(&b, &at, &x, 1.1, st.edge, gap);
            let mut seen: Vec<Vector3> = vec![];
            for draw in b.finish().draws {
                let p = draw.range.as_ref().unwrap().center;
                if !seen.iter().any(|q| js::hypot(&[p.x - q.x, p.z - q.z]) < 0.01) {
                    seen.push(p);
                }
            }
            assert_eq!(seen.len(), 4, "{dir}");
        }
    }
}
