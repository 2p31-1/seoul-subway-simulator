//! 걷기와 날기. 네모난 상자로 만든 벽, 계단, 천장 사이를 걷는다.
use seoul_port::geom::{BoxGeometry, CylinderGeometry, Matrix4, Quaternion, Vector3, v3};
use seoul_port::js::PI;
use seoul_port::material::mat;
use seoul_port::model::{Draw, Instance, Model};
use seoul_port::scene::flight::FlightKey::{self, *};
use seoul_port::scene::person::{Controls, EYES, Person, Terrain};
use seoul_port::scene::solids::{Shell, shells};
use std::sync::Arc;

type At = fn(f64, f64) -> f64;
type Hole = fn(f64, f64) -> bool;
pub struct Yard {
    pub ground: At,
    pub open: Hole,
    pub ready: bool,
    shells: Vec<Shell>,
}
impl Terrain for Yard {
    fn ground(&self, x: f64, z: f64) -> f64 {
        (self.ground)(x, z)
    }
    fn open(&self, x: f64, z: f64) -> bool {
        (self.open)(x, z)
    }
    fn ready(&self, _: f64, _: f64, _: f64) -> bool {
        self.ready
    }
    fn stamp(&self) -> u64 {
        0
    }
    fn shells(&self, _: f64, _: f64, _: f64, each: &mut dyn FnMut(&Shell)) {
        self.shells.iter().for_each(each);
    }
}
/// Boxes given by their limits: x, y and z from and to.
pub type Limits = [f64; 6];
pub fn yard(ground: At, boxes: &[Limits]) -> Yard {
    let mut model = Model::default();
    if !boxes.is_empty() {
        let place = |b: &Limits| {
            let centre = v3((b[0] + b[1]) / 2., (b[2] + b[3]) / 2., (b[4] + b[5]) / 2.);
            let size = v3(b[1] - b[0], b[3] - b[2], b[5] - b[4]);
            Instance::new(Matrix4::new().compose(centre, Quaternion::default(), size), [1.; 3])
        };
        model.push(Draw::instanced(&Arc::new(BoxGeometry(&[])), mat("wall"), boxes.iter().map(place).collect()));
    }
    Yard { ground, open: |_, _| false, ready: true, shells: shells(&model) }
}
pub fn held(keys: &[FlightKey]) -> Controls {
    let mut out = Controls::default();
    keys.iter().for_each(|key| out.press(*key));
    out
}

struct Walk {
    person: Person,
    land: Yard,
}
impl Walk {
    fn new(feet: Vector3, land: Yard, yaw: f64, flying: bool) -> Self {
        let mut person = Person::default();
        person.eye = v3(feet.x, feet.y + EYES, feet.z);
        person.place(yaw, 0., flying);
        Self { person, land }
    }
    fn on(feet: [f64; 3], boxes: &[Limits]) -> Self {
        Self::new(v3(feet[0], feet[1], feet[2]), yard(|_, _| 0., boxes), 0., false)
    }
    fn above(feet: [f64; 3], boxes: &[Limits]) -> Self {
        Self::new(v3(feet[0], feet[1], feet[2]), yard(|_, _| 0., boxes), 0., true)
    }
    fn run(&mut self, seconds: f64, keys: &[FlightKey]) {
        for _ in 0..(seconds * 60. - 1e-6).ceil() as usize {
            self.person.advance(&self.land, 1. / 60., held(keys));
        }
    }
    fn twice(&mut self) {
        self.run(0.08, &[Up]);
        self.run(0.08, &[]);
        self.run(0.08, &[Up]);
        self.run(0.05, &[]);
    }
    fn at(&self) -> Vector3 {
        self.person.eye
    }
}
#[track_caller]
fn near(a: f64, b: f64, by: f64) {
    assert!((a - b).abs() <= by, "{a} vs {b}");
}

#[test]
fn walking_running_and_creeping_keep_their_paces() {
    for (keys, pace) in [(&[Forward][..], 4.3), (&[Forward, Fast], 5.6), (&[Forward, Down], 1.3), (&[Forward, Right], 4.3)] {
        let mut w = Walk::on([0.; 3], &[]);
        w.run(1., keys);
        let from = w.at();
        w.run(1., keys);
        near((w.at().x - from.x).hypot(w.at().z - from.z), pace, 0.05);
        assert!(w.person.grounded);
    }
}

#[test]
fn a_second_press_of_forward_starts_a_run_until_it_is_let_go() {
    let mut w = Walk::on([0.; 3], &[]);
    w.run(0.1, &[Forward]);
    w.run(0.1, &[]);
    w.run(1., &[Forward]);
    near(w.person.speed(), 5.6, 0.05);
    w.run(0.5, &[]);
    w.run(1., &[Forward]);
    near(w.person.speed(), 4.3, 0.05);
}

#[test]
fn a_jump_clears_a_metre_and_a_quarter_and_lands_again() {
    let mut w = Walk::on([0.; 3], &[]);
    w.run(0.2, &[]);
    w.run(1. / 60., &[Up]);
    let mut top = 0f64;
    for _ in 0..60 {
        w.run(1. / 60., &[]);
        top = top.max(w.person.feet);
    }
    near(top, 1.25, 0.06);
    near(w.person.feet, 0., 0.02);
    assert!(w.person.grounded);
}

#[test]
fn two_quick_presses_take_off_and_two_more_or_the_ground_end_the_flight() {
    let mut w = Walk::on([0.; 3], &[]);
    w.run(0.2, &[]);
    for _ in 0..2 {
        w.run(0.1, &[Up]);
        w.run(1., &[]);
    }
    assert!(!w.person.flying);
    w.twice();
    assert!(w.person.flying);
    w.run(2., &[Up]);
    let high = w.person.feet;
    assert!(high > 13.);
    w.run(2., &[]);
    near(w.person.feet, high, 1.);
    w.twice();
    assert!(!w.person.flying);
    w.run(3., &[]);
    near(w.person.feet, 0., 0.02);
    w.run(0.5, &[]);
    w.twice();
    w.run(1., &[Up]);
    w.run(4., &[Down]);
    assert!(!w.person.flying && w.person.grounded);
    near(w.person.feet, 0., 0.02);
}

#[test]
fn flying_is_faster_and_twice_as_fast_when_running() {
    let mut w = Walk::above([0., 20., 0.], &[]);
    w.run(1.5, &[Forward]);
    near(w.person.speed(), 10.9, 0.05);
    w.run(1.5, &[Forward, Fast]);
    near(w.person.speed(), 21.6, 0.05);
}

#[test]
fn the_switch_of_the_touch_pad_holds_a_creep_or_a_descent() {
    let mut w = Walk::above([0., 20., 0.], &[]);
    w.run(0.1, &[Crouch]);
    w.run(1., &[]);
    assert!(w.person.feet < 15.);
    w.run(5., &[]);
    assert!(!w.person.flying && !w.person.crouched);
    for pace in [1.3, 4.3] {
        w.run(0.1, &[Crouch]);
        w.run(1., &[Forward]);
        near(w.person.speed(), pace, 0.05);
    }
}

#[test]
fn stairs_are_climbed_and_descended_without_leaving_the_ground() {
    let mut boxes: Vec<Limits> =
        (0..30).map(f64::from).map(|i| [-1., 1., -1., 0.17 * (i + 1.), -2. - 0.3 * (i + 1.), -2. - 0.3 * i]).collect();
    boxes.push([-1., 1., -1., 5.1, -30., -11.]);
    let mut w = Walk::on([0.; 3], &boxes);
    w.run(3.2, &[Forward]);
    near(w.person.feet, 5.1, 0.02);
    assert!(w.at().z < -12.);
    w.person.yaw = PI;
    for _ in 0..200 {
        w.run(1. / 60., &[Forward]);
        assert!(w.person.grounded);
    }
    near(w.person.feet, 0., 0.02);
}

#[test]
fn a_wall_stops_a_slant_slides_along_it_and_a_doorway_lets_through() {
    let wall = [[-9., -0.6, 0., 3., -3.2, -3.], [0.6, 9., 0., 3., -3.2, -3.], [-0.6, 0.6, 2.1, 3., -3.2, -3.]];
    let mut straight = Walk::on([2., 0., 0.], &wall);
    straight.run(3., &[Forward]);
    near(straight.at().z, -2.78, 0.01);
    near(straight.at().x, 2., 0.01);
    let mut slant = Walk::new(v3(2., 0., 0.), yard(|_, _| 0., &wall), -0.6, false);
    slant.run(2., &[Forward]);
    near(slant.at().z, -2.78, 0.01);
    assert!(slant.at().x > 5.);
    let mut door = Walk::on([0.; 3], &wall);
    door.run(2., &[Forward]);
    assert!(door.at().z < -5.);
    // Nor at the pace of a flight, or over a railing by stepping.
    let mut dash = Walk::above([2., 0., 30.], &wall);
    dash.run(4., &[Forward, Fast]);
    near(dash.at().z, -2.78, 0.02);
    let mut rail = Walk::on([0.; 3], &[[-9., 9., 0., 1.1, -3.1, -3.]]);
    rail.run(2., &[Forward]);
    near(rail.at().z, -2.78, 0.01);
}

#[test]
fn creeping_stops_at_an_edge_that_walking_falls_from() {
    let deck = [[-3., 3., 3., 4., -5., 5.]];
    let mut slow = Walk::on([0., 4., 0.], &deck);
    slow.run(8., &[Forward, Down]);
    near(slow.person.feet, 4., 0.02);
    assert!(slow.at().z < -4.5 && slow.at().z > -5.3);
    let mut fast = Walk::on([0., 4., 0.], &deck);
    fast.run(3., &[Forward]);
    near(fast.person.feet, 0., 0.02);
}

#[test]
fn a_ceiling_ends_a_jump_and_a_climb() {
    let hall = [[-9., 9., 2.3, 2.6, -9., 9.]];
    let mut jump = Walk::on([0.; 3], &hall);
    jump.run(0.2, &[]);
    let mut top = 0f64;
    for _ in 0..40 {
        jump.run(1. / 60., &[Up]);
        top = top.max(jump.person.feet);
    }
    assert!(top > 0.3 && top < 0.5, "{top}");
    let mut climb = Walk::above([0.; 3], &hall);
    climb.run(3., &[Up]);
    assert!(climb.person.feet < 0.5);
}

#[test]
fn land_is_entered_through_a_covered_way_or_a_tunnel_mouth_never_through_its_face() {
    // A bank five metres high beyond z = -5.
    let bank = |boxes: &[Limits], open: Hole| {
        let land = yard(|_, z| if z < -5. { 5. } else { 0. }, boxes);
        Walk::new(v3(0., 0., 0.), Yard { open, ..land }, 0., false)
    };
    let mut face = bank(&[], |_, _| false);
    face.run(4., &[Forward]);
    assert!(face.at().z > -5.1);
    let mut hall = bank(&[[-2., 2., 2.6, 3., -30., -4.], [-2., 2., -0.5, 0., -30., -4.]], |_, _| false);
    hall.run(4., &[Forward]);
    assert!(hall.at().z < -12.);
    near(hall.person.feet, 0., 0.02);
    let mut mouth = bank(&[[-2., 2., -0.5, 0., -30., 5.]], |_, z| z < 0. && z > -12.);
    mouth.run(2., &[Forward]);
    assert!(mouth.at().z < -6.);
    near(mouth.person.feet, 0., 0.02);
}

/// 위로 가늘어지는 신호 기둥(반지름 117 mm에서 78 mm, 높이 7.06 m)은 어느 쪽에서 어떻게 스쳐도 타고 오르지 못한다. 예전에는
/// 살금살금 걸어 다가가면 옆면을 디디고 몇 미터를 올랐다.
#[test]
fn nobody_climbs_the_side_of_a_tapered_post() {
    let mut model = Model::default();
    let node = model.node(0, *Matrix4::new().make_translation(0., 3.53, 0.));
    model.push(Draw { node, ..Draw::new(CylinderGeometry(&[0.078, 0.117, 7.06, 20.]), mat("wall")) });
    let post = shells(&model);
    let mut close = 0;
    for turn in 0..48 {
        for aside in [-0.2, -0.1, 0., 0.1, 0.2] {
            for keys in [&[Forward, Down][..], &[Forward], &[Forward, Fast]] {
                let yaw = f64::from(turn) * PI / 24.;
                let (s, c) = yaw.sin_cos();
                let land = Yard { shells: post.clone(), ..yard(|_, _| 0., &[]) };
                let mut w = Walk::new(v3(s + aside * c, 0., c - aside * s), land, yaw, false);
                for _ in 0..180 {
                    w.run(1. / 60., keys);
                    close += i32::from(w.at().x.hypot(w.at().z) < 0.4);
                    assert!(w.person.feet < 0.01, "{turn} {aside} {:.2} m", w.person.feet);
                }
            }
        }
    }
    assert!(close > 1000, "기둥에 닿지 않음 {close}");
}

/// 가파른 비탈까지는 그대로 디딘다.
#[test]
fn a_steep_bank_still_bears() {
    use seoul_port::scene::solids::Solids;
    for (rise, bears) in [(1., true), (4., true), (9., true), (11., false), (180., false)] {
        // 가로 1에 세로 `rise`로 기운 판.
        let mut model = Model::default();
        let lean = *Matrix4::new().make_basis(v3(1., 0., 0.), v3(0., rise, 1.), v3(0., 0., 1.));
        let node = model.node(0, lean);
        model.push(Draw { node, ..Draw::new(BoxGeometry(&[2., 1., 1e-6]), mat("wall")) });
        let mut solids = Solids::default();
        solids.clear(0., 0., 0., 0);
        shells(&model).iter().for_each(|shell| solids.add(shell));
        assert_eq!(solids.floor(0.1, 0.02, 9.).is_finite(), bears, "{rise}");
    }
}

#[test]
fn nothing_moves_until_the_surroundings_are_there() {
    let mut w = Walk::on([0., 9., 0.], &[]);
    w.land.ready = false;
    w.run(1. / 60., &[Forward, Up, Fast]);
    assert_eq!(w.at().y, 9. + EYES);
}

/// 나는 속도를 바꿔도 걷는 속도는 그대로이고, 가장 빠를 때에도 벽을 뚫지 않는다.
#[test]
fn a_flight_is_as_fast_as_it_is_set_and_stops_at_a_wall() {
    use seoul_port::scene::person::{FASTEST, SLOWEST};
    for (times, pace) in [(SLOWEST, 4.3), (1., 10.9), (FASTEST, 130.8), (99., 130.8), (f64::NAN, 10.9)] {
        let mut w = Walk::above([0., 9., 0.], &[]);
        w.person.set_flight(times);
        w.run(2., &[Forward]);
        near(w.person.speed(), pace, pace * 0.01);
    }
    let mut w = Walk::on([0.; 3], &[]);
    w.person.set_flight(FASTEST);
    w.run(1., &[Forward]);
    near(w.person.speed(), 4.3, 0.05);
    // A wall as thin as a pane, 60 m ahead.
    let mut w = Walk::above([0., 2., 0.], &[[-80., 80., 0., 30., -60.1, -60.]]);
    w.person.set_flight(FASTEST);
    w.run(3., &[Forward, Fast]);
    assert!(w.at().z > -60. && w.at().z < -59., "{}", w.at().z);
}
