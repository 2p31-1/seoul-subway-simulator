//! The barriers and the lit lamps of the level crossing north of Baengma. They
//! belong to a street tile: `barrier` puts them beside the warning posts of
//! `crossing`, with the booms up and the lamps dark. `CrossingBarriers` finds
//! them in the finished tile and follows the poses of `crossing_poses`, as
//! `CrossingMotion` does on the Gyeongwon line. The red and white boom, the
//! plate and the dark machine follow photographs. The sizes are estimates by
//! eye, and the pivot and the length of the boom are those of the four crossings there.
use super::super::form::{Form, GLOSSY, MATTE, METAL, Made};
use super::crossing::{LAMPS, NODE, Stand};
use super::*;
use crate::canvas::{Align, Baseline, Font, Stack, canvas_map, css};
use crate::course::Course;
use crate::geom::{CylinderGeometry, Geometry, Matrix4, PlaneGeometry};
use crate::material::{Mat, Material, mat};
use crate::model::{Instance, Model, Shape};
use crate::scene::gyeongwon_river::Pose;
use crate::scene::road_network::Road;
use crate::scene::road_rail::rail_crossing;
use std::sync::{Arc, LazyLock};

/// Width of the road on the map. The boom is made for it.
const ROAD: f64 = 7.;
/// From the edge of the road to the pivot, and the pivot above the road.
const BESIDE: f64 = 0.32;
const PIVOT: f64 = 0.9;
/// From the pivot to the tip, just past the other edge.
const REACH: f64 = ROAD + 0.44;
const BANDS: usize = 20;
/// From the warning post to the barrier, toward the track.
const STEP: f64 = 1.;
/// `Pose::angle` of a boom that is up.
const UP: f64 = 1.44;
/// Middle of the plate from the pivot, its size, and its face before the axis.
const PLATE: f64 = 4.6;
const SIZE: [f64; 2] = [1.30, 0.22];
const FACE: f64 = 0.080;
/// The lamps on either side of their post. A dark one hides this far back in its disc.
const ASIDE: f64 = 0.33;
const SUNK: f64 = 0.06;
/// Red as in the lamps of the other crossings.
const LIT: [f32; 3] = [4.2, 0.024, 0.008];

/// The boom lies along -X from its pivot, and +Z looks at the drivers.
static BOOM: LazyLock<Made> = LazyLock::new(|| {
    let mut f = Form::default();
    let step = REACH / BANDS as f64;
    for i in 0..BANDS {
        let tint = if i % 2 == 0 { 0xe9e7e1 } else { 0xc2302a };
        f.block(GLOSSY, tint, [-(i as f64 + 0.5) * step, 0., 0.], [step + 0.001, 0.098, 0.075], 0.);
    }
    f.block(GLOSSY, 0xb82a28, [-PLATE, 0., 0.064], [SIZE[0], SIZE[1], 0.022], 0.);
    f.done()
});
static PRINT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(PlaneGeometry(&SIZE).translate(-PLATE, 0., FACE).bound()));
static LENS: LazyLock<Arc<Geometry>> =
    LazyLock::new(|| Arc::new(CylinderGeometry(&[0.118, 0.118, 0.04, 16.]).rotate_x(js::PI / 2.).translate(0., 0., 0.095).bound()));
/// Dark box on a short post. The boom turns inside it.
static MACHINE: LazyLock<Made> = LazyLock::new(|| {
    let mut f = Form::default();
    f.turned(MATTE, 0x8d8a82, [0., -0.25, 0.], &[(0.24, 0.), (0.24, 0.43), (0.10, 0.48)], 10);
    f.rod(METAL, 0x484b4e, [0., 0.18, 0.], [0., 0.74, 0.], 0.085, 8);
    f.block(GLOSSY, 0x565a5e, [0.02, 0.92, 0.], [0.40, 0.44, 0.34], 0.01);
    f.block(GLOSSY, 0x44474a, [0.02, 1.155, 0.], [0.44, 0.03, 0.38], 0.);
    f.done()
});

fn print(b: &Batch) -> Mat {
    const NAME: &str = "kr-crossing-boom";
    const SANS: Stack = &["Arial", "Rail", "Apple SD Gothic Neo", "sans-serif"];
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(520., 88., |p, w, h| {
            p.set_fill_style(css("#b82a28"));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(css("#f1f1ec"));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.set_font(Font::new(SANS, 700, h * 0.72));
            p.fill_text("정지·STOP", w / 2., h * 0.53, w * 0.9);
        });
        b.kit.set(NAME, Material { map: Some(Arc::new(map)), roughness: 0.6, ..Material::standard() });
    }
    b.own_sign(key);
    key
}

fn after(a: Matrix4, b: Matrix4) -> Matrix4 {
    *Matrix4::new().multiply_matrices(a, b)
}
fn shift(x: f64, y: f64, z: f64) -> Matrix4 {
    *Matrix4::new().make_translation(x, y, z)
}
/// The boom at an angle of `Pose`, from where it lies across the road.
fn raise(angle: f64) -> Matrix4 {
    *Matrix4::new().make_rotation_z(-angle)
}
/// Where the barrier of a post stands: the track is ahead of the drivers, and
/// the post is on their right.
fn beside([t, q, yaw]: Stand) -> Stand {
    let way = q.signum();
    [t + way * STEP, way * (ROAD / 2. + BESIDE), yaw]
}

/// The barrier and the lamps of one approach, or nothing. `post` is where its
/// warning post stands; `at` and `free` are as in `level_crossing`.
pub(super) fn barrier(b: &Batch, width: f64, post: Stand, at: &dyn Fn(f64, f64, f64) -> Vector3, free: &dyn Fn(Vector3, f64) -> bool) {
    let place = beside(post);
    let [from, foot] = [post, place].map(|[t, q, _]| at(t, q, 0.));
    // `level_crossing` leaves the post out by the same test.
    if (width - ROAD).abs() > 0.1 || !free(from, 0.35) || !free(foot, 0.2) {
        return;
    }
    let yaw = post[2];
    let frame = |p: Vector3, y: f64| {
        let mut m = *Matrix4::new().make_rotation_y(yaw);
        m.set_position(p.x, p.y + y, p.z);
        m
    };
    MACHINE.put(b, foot, yaw);
    let up = after(frame(foot, PIVOT), raise(UP));
    BOOM.set(b, &up);
    b.add(&PRINT, print(b), &up, 0xffffff);
    // Left and right as the drivers see them, for the two values of `blink`.
    for x in [-ASIDE, ASIDE] {
        b.add(&LENS, Mat::LIGHT, &after(frame(from, LAMPS), shift(x, 0., -SUNK)), 0x501410);
    }
}

/// Place of the crossing among the poses of `crossing_poses`, if the line passes it.
fn site(c: &Course) -> Option<usize> {
    // The segment of the map that ends at the node.
    let road = Road { x: -16341., z: -10533., u: NODE[0], v: NODE[1], width: ROAD, ..Road::default() };
    rail_crossing(c, &road).map(|r| r.site)
}

/// All instances of one draw, which holds nothing else.
struct Part {
    draw: usize,
    /// Booms across the road, lamps in front.
    base: Vec<Matrix4>,
    now: Vec<Instance>,
}
impl Part {
    /// `rest` leads from the built pose to the base.
    fn find(model: &Model, own: impl Fn(&Arc<Geometry>) -> bool, rest: Matrix4) -> Option<Self> {
        let draw = model.draws.iter().position(|d| matches!(&d.shape, Shape::Standard(g) if own(g)))?;
        let now = model.draws[draw].instances.clone();
        Some(Self { draw, base: now.iter().map(|i| after(i.matrix(), rest)).collect(), now })
    }
    fn turn(&mut self, change: impl Fn(usize) -> Matrix4) {
        for (i, (now, base)) in self.now.iter_mut().zip(&self.base).enumerate() {
            now.columns = Instance::new(&after(*base, change(i)), [0.; 3]).columns;
        }
    }
}

/// The barriers and lamps of a street tile. Every instance carries its own
/// pivot, so nothing depends on the tile being built in the same order again.
pub(crate) struct CrossingBarriers {
    /// Place among the poses of `crossing_poses`.
    pub site: usize,
    booms: Part,
    prints: Part,
    lamps: Part,
    pose: Pose,
}
impl CrossingBarriers {
    /// Call it on the fixtures of a new tile before they go to the renderer.
    /// None when the tile has no barrier.
    pub fn attach(c: &Course, model: &mut Model) -> Option<Self> {
        // Most tiles have none, and the look for the site is the longer one.
        let mut found = Self::find(model)?;
        found.site = site(c)?;
        Some(found)
    }
    fn find(model: &mut Model) -> Option<Self> {
        let down = raise(-UP);
        let booms = Part::find(model, |g| BOOM.has(g), down)?;
        let prints = Part::find(model, |g| Arc::ptr_eq(g, &PRINT), down)?;
        let mut lamps = Part::find(model, |g| Arc::ptr_eq(g, &LENS), shift(0., 0., SUNK))?;
        lamps.now.iter_mut().for_each(|i| i.color = LIT);
        // The bounds are those of the raised booms. No point moves further than the tip.
        for part in [&booms, &prints] {
            if let Some(sphere) = &mut model.draws[part.draw].sphere {
                sphere.radius += 2. * REACH * js::sin(UP / 2.);
            }
        }
        Some(Self { site: 0, booms, prints, lamps, pose: Pose { angle: f64::NAN, blink: f64::NAN } })
    }
    /// What has changed, for `SceneSink::write_instances`: draw, first
    /// instance and instances. The first call returns everything.
    pub fn update(&mut self, pose: Pose) -> impl Iterator<Item = (usize, usize, &[Instance])> {
        let (moved, blinked) = (pose.angle != self.pose.angle, pose.blink != self.pose.blink);
        self.pose = pose;
        if moved {
            self.booms.turn(|_| raise(pose.angle));
            self.prints.turn(|_| raise(pose.angle));
        }
        if blinked {
            self.lamps.turn(|i| shift(0., 0., if (i % 2) as f64 == pose.blink { 0. } else { -SUNK }));
        }
        let parts = [(moved, &self.booms), (moved, &self.prints), (blinked, &self.lamps)];
        parts.into_iter().filter(|(changed, _)| *changed).map(|(_, p)| (p.draw, 0, &p.now[..]))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::form;
    use super::super::crossing::stands;
    use super::super::crossing::tests::{WALK, place, segments, to_track};
    use super::*;
    use crate::scene::gyeongwon_river::crossing_pose;
    use crate::scene::road_flow::{RoadFlow, Visit};
    use crate::scene::road_rail::{RailCrossing, crossing_poses, stop_for_trains};
    use crate::scene::road_traffic::{RoadSpan, lane_position, lanes};
    use crate::scene::storefronts::testing::batch;
    use crate::seoul::network::{Database, departure};

    /// Half the width of the space the cars need.
    const GAUGE: f64 = 2.35;
    /// The conductors stay this near the middle of their track: the longest arm
    /// of a feeder at such a line in catenary.rs, and the stagger.
    const WIRES: f64 = 1.36 + 0.155;

    /// A tile with these approaches, in this order.
    fn tile(order: &[usize]) -> Model {
        let (b, list) = (batch(), segments());
        for &i in order {
            let (r, rail) = &list[i];
            let (post, _) = stands(r, rail, WALK).unwrap();
            let at = |t: f64, q: f64, y: f64| {
                let [x, z] = place(r, t, q);
                v3(x, y, z)
            };
            barrier(&b, r.width, post, &at, &|_, _| true);
        }
        b.finish()
    }
    fn origin(i: &Instance) -> Vector3 {
        let [x, y, z] = i.columns[3].map(f64::from);
        v3(x, y, z)
    }
    /// Points on the axis of a boom, from the pivot to the tip.
    fn along(boom: &Instance) -> Vec<Vector3> {
        (0..=40).map(|k| *v3(-REACH * k as f64 / 40., 0., 0.).apply_matrix4(boom.matrix())).collect()
    }
    fn posed(order: &[usize], angle: f64, blink: f64) -> CrossingBarriers {
        let mut found = CrossingBarriers::find(&mut tile(order)).unwrap();
        assert_eq!(found.update(Pose { angle, blink }).count(), 3);
        found
    }

    #[test]
    fn two_booms_and_four_lamps_in_draws_of_their_own() {
        let mut model = tile(&[0, 1]);
        let draws = |own: &dyn Fn(&Arc<Geometry>) -> bool| model.draws.iter().filter(|d| matches!(&d.shape, Shape::Standard(g) if own(g))).count();
        assert_eq!([draws(&|g| BOOM.has(g)), draws(&|g| Arc::ptr_eq(g, &PRINT)), draws(&|g| Arc::ptr_eq(g, &LENS))], [1; 3]);
        // The bands and the plate.
        assert_eq!(BOOM.triangles(), (BANDS + 1) * 12);
        assert!(MACHINE.triangles() <= 200, "{}", MACHINE.triangles());
        assert!(form::volume(&BOOM) > 0. && form::volume(&MACHINE) > 0.);
        let found = CrossingBarriers::find(&mut model).unwrap();
        assert_eq!([&found.booms, &found.prints, &found.lamps].map(|p| p.now.len()), [2, 2, 4]);
        // Without a barrier there is nothing to move.
        assert!(CrossingBarriers::find(&mut tile(&[])).is_none());
    }
    /// Whatever the order and the number of the approaches, the booms keep
    /// their pivots, and `blink` 0 lights the left lamp of each post.
    #[test]
    fn a_tile_built_again_moves_in_the_same_way() {
        let whole = posed(&[0, 1], 0.4, 0.);
        assert!(whole.booms.now == posed(&[0, 1], 0.4, 0.).booms.now);
        for order in [&[1, 0][..], &[0], &[1]] {
            let part = posed(order, 0.4, 0.);
            assert_eq!([part.booms.now.len(), part.lamps.now.len()], [order.len(), order.len() * 2]);
            for (k, &i) in order.iter().enumerate() {
                assert!(part.booms.now[k] == whole.booms.now[i] && part.prints.now[k] == whole.prints.now[i]);
                assert!(part.lamps.now[k * 2..k * 2 + 2] == whole.lamps.now[i * 2..i * 2 + 2]);
            }
        }
        for pair in whole.lamps.base.chunks(2) {
            let [left, right] = [0, 1].map(|k| *v3(0., 0., 0.).apply_matrix4(pair[k]));
            let x = v3(pair[0].elements[0], pair[0].elements[1], pair[0].elements[2]);
            assert!((right.clone().sub(left).dot(x) - 2. * ASIDE).abs() < 0.01);
        }
    }
    #[test]
    fn a_lowered_boom_covers_the_road_and_stays_out_of_the_track() {
        for (i, (r, _)) in segments().into_iter().enumerate() {
            let found = posed(&[i], 0., -1.);
            let l = r.length();
            let across = |p: &Vector3| ((p.z - r.z) * (r.u - r.x) - (p.x - r.x) * (r.v - r.z)) / l;
            let line = along(&found.booms.now[0]);
            for p in &line {
                assert!((p.y - PIVOT).abs() < 0.01);
                assert!(to_track([p.x, p.z]) > GAUGE + 1., "{}", to_track([p.x, p.z]));
            }
            let low = line.iter().map(across).fold(f64::INFINITY, f64::min);
            let high = line.iter().map(across).fold(f64::NEG_INFINITY, f64::max);
            assert!(low < -ROAD / 2. && high > ROAD / 2., "{low} {high}");
        }
    }
    #[test]
    fn a_boom_keeps_away_from_the_wires_all_the_way_up() {
        let mut found = CrossingBarriers::find(&mut tile(&[0, 1])).unwrap();
        for step in 0..=24 {
            let _ = found.update(Pose { angle: UP * step as f64 / 24., blink: -1. });
            for boom in &found.booms.now {
                // The plate and half the boom are thinner than 0.1 m.
                for p in along(boom) {
                    assert!(to_track([p.x, p.z]) - 0.1 > WIRES + 2.);
                    assert!(p.y > PIVOT - 0.01);
                }
            }
        }
        assert!(found.booms.now.iter().all(|b| along(b)[40].y > 8.));
    }
    #[test]
    fn the_machine_stands_beside_the_road_and_out_of_the_track() {
        let [low, high] = MACHINE.bounds();
        assert!(BESIDE + low[0] > 0.05, "{low:?}");
        for (r, rail) in segments() {
            let [t, q, _] = beside(stands(&r, &rail, WALK).unwrap().0);
            for (a, b) in [(low[0], low[2]), (low[0], high[2]), (high[0], low[2]), (high[0], high[2])] {
                let way = q.signum();
                assert!(to_track(place(&r, t - way * b, q + way * a)) > GAUGE + 1.);
            }
        }
    }
    /// A train of 200 m comes, passes and goes.
    #[test]
    fn it_closes_for_a_train_and_opens_behind_it() {
        let mut found = CrossingBarriers::find(&mut tile(&[0, 1])).unwrap();
        let mut look = |distance: f64, time: f64| {
            let changed = found.update(crossing_pose(distance, 100., time)).count();
            let lit = found.lamps.now.iter().zip(&found.lamps.base).map(|(now, base)| {
                let hidden = origin(now).distance_to(*v3(0., 0., 0.).apply_matrix4(*base));
                assert!(hidden < 0.005 || (hidden - SUNK).abs() < 0.005, "{hidden}");
                hidden < 0.005
            });
            (changed, lit.collect::<Vec<_>>(), along(&found.booms.now[0])[40].y)
        };
        let (changed, lit, tip) = look(500., 0.);
        assert!(changed == 3 && lit == [false; 4] && tip > 8.);
        assert_eq!(look(490., 0.1).0, 0);
        // The lamps start before the boom.
        let (changed, lit, tip) = look(400., 0.1);
        assert!(changed == 1 && lit == [true, false, true, false] && tip > 8.);
        let (_, lit, tip) = look(200., 0.5);
        assert!(lit == [false, true, false, true] && (tip - PIVOT).abs() < 0.01);
        assert!((look(0., 0.5).2 - PIVOT).abs() < 0.01);
        let (_, lit, tip) = look(-300., 0.5);
        assert!(lit == [false; 4] && tip > 8.);
    }
    /// The cars take the closed crossings from the same pose as `World`. None is
    /// between the booms while they are down, one waits, and they go on behind the train.
    #[test]
    fn cars_wait_while_the_booms_are_down() {
        let (length, at, half, speed) = (400., 200., 100., 60. / 3.6);
        let span = RoadSpan {
            x: 0.,
            z: 0.,
            dx: 1.,
            dz: 0.,
            length,
            a: 0.,
            b: 0.,
            width: ROAD,
            forward: 1.,
            back: 1.,
            freeway: false,
            salt: 5.,
            offset: 0.,
            entry: 0.,
            exit: 0.,
        };
        let rail = RailCrossing { site: 0, at, stop: 9.3, level: [0.; 2] };
        let mut list = lanes(&span);
        stop_for_trains(&mut list, &rail);
        assert!(list.len() == 2 && list.iter().all(|l| l.rail.is_some_and(|r| r.0 == rail.site)));
        let list: Vec<_> = list.into_iter().map(Arc::new).collect();
        let mut barriers = CrossingBarriers::find(&mut tile(&[0, 1])).unwrap();
        let mut flow = RoadFlow::default();
        let (mut down, mut waited, mut passed) = (0, 0, [0; 2]);
        for step in 0..900 {
            let time = 100. + step as f64 * 0.1;
            let distance = 700. - speed * step as f64 * 0.1;
            let pose = crossing_pose(distance, half, time);
            let _ = barriers.update(pose).count();
            // As `Ground::shut` gets it.
            let shut = pose.blink >= 0.;
            // Not a moment with a boom on its way and the road open.
            assert!(shut || pose.angle == UP, "{distance}");
            flow.update(&list, time, step == 0, &[shut]);
            // Clear of the track by the length of half a car and of the booms.
            let near = |v: &Visit, room: f64| (lane_position(v.lane, v.t).x - at).abs() < room;
            let inside = flow.vehicles().filter(|v| near(v, 6.)).count();
            if pose.angle == 0. {
                down += 1;
                assert_eq!(inside, 0, "{distance}");
                waited += flow.vehicles().filter(|v| near(v, 20.)).count();
                assert!((along(&barriers.booms.now[0])[40].y - PIVOT).abs() < 0.01);
            } else if !shut {
                passed[usize::from(distance < 0.)] += inside;
                assert!(along(&barriers.booms.now[0])[40].y > 8.);
            }
        }
        assert!(down > 100 && waited > 0 && passed.iter().all(|n| *n > 0), "{down} {waited} {passed:?}");
    }
    #[test]
    fn the_line_knows_the_place_of_its_pose() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        // The poses come from the course of the train, the tile has that of the land.
        let found = [1., -1.].map(|dir| {
            let (plan, tracks) = departure(&db, "Kc", 0, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let found = site(&c).unwrap();
            assert!(found < crossing_poses(&c, 0., 0., || vec![]).len());
            // The cars on the other segment wait for the same pose.
            assert_eq!(rail_crossing(&c, &segments()[1].0).map(|r| r.site), Some(found));
            found
        });
        assert_eq!(found[0], found[1]);
        assert!(site(&batch().course).is_none());
    }
}
