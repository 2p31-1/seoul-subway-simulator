//! 옆에 서거나 지나가는 다른 열차 안의 사람들. 자기 열차의 먼 칸처럼 가끔만 자세를 새로 잡고, 문으로
//! 오르내리지는 않는다. 얼마나 앉고 서는지는 자기 열차와 같은 시간대의 어림값이다.
use super::look::Dice;
use super::*;

/// 이보다 가까운 차에만 사람을 태운다(m). 창 너머로 한 사람씩 보이는 거리다.
const NEAR: f64 = 60.;
/// 한 열차에서 사람을 태우는 차의 수. 눈에서 가까운 차부터 센다.
const CARS: usize = 3;
/// 문에 선 사람의 번호는 `Boarding`처럼 여기서 시작한다.
const DOORS: u32 = 100_000;

/// 한 열차에 탄 사람들.
pub struct Strangers {
    cast: Cast,
    crowd: Crowd,
    density: f64,
    /// 차마다 앉은 사람과 문 옆에 선 사람. 처음 가까이 왔을 때 정하고 바꾸지 않는다.
    cars: HashMap<usize, (Vec<SeatedRider>, Vec<Upright>)>,
    /// 마지막으로 자세를 잡은 때와 그때의 차들. 첫째 차의 자리를 기준으로 삼는다.
    looked: Option<(f64, Vec<usize>)>,
}
struct Upright {
    rider: Rider,
    post: Post,
}
/// 사람을 볼 눈과 때.
#[derive(Clone, Copy)]
pub struct Sight {
    pub eye: Vector3,
    pub fov: f64,
    pub now: f64,
    pub enabled: bool,
}
impl Strangers {
    /// `trip`은 다른 열차와 사람이 겹치지 않게 가르는 값이다.
    pub fn new(line: &str, trip: [i64; 3], density: f64) -> Self {
        Self { cast: Cast::new(false), crowd: Crowd::new(line, trip), density: round(density * 1000.) / 1000., cars: HashMap::new(), looked: None }
    }
    /// `cars`는 보이는 차의 번호와 자리, `speed`는 m/s다.
    pub fn update(&mut self, spec: &TrainSpec, cars: &[(usize, Carriage)], speed: f64, s: &Sight, sink: &mut dyn SceneSink) {
        let gap = |c: &Carriage| s.eye.distance_to(*Vector3::default().set_from_matrix_position(c.world)) - spec.length / 2.;
        let mut near: Vec<&(usize, Carriage)> = cars.iter().filter(|c| s.enabled && gap(&c.1) < NEAR).collect();
        near.sort_by(|a, b| gap(&a.1).total_cmp(&gap(&b.1)));
        near.truncate(CARS);
        if near.is_empty() {
            if self.looked.take().is_some() {
                self.cast.begin(Matrix4::new());
                self.cast.sync(sink);
            }
            return;
        }
        let zoomed = self.cast.look_through(s.fov);
        let mut list: Vec<usize> = near.iter().map(|c| c.0).collect();
        list.sort_unstable();
        // 기준으로 삼은 차가 아직 보이면 자세를 그대로 두고 차와 함께 옮기기만 한다.
        let old = self.looked.as_ref().filter(|(at, seen)| !zoomed && (0. ..NOW_AND_THEN).contains(&(s.now - at)) && *seen == list);
        if old.is_none() {
            self.pose(spec, &near, &list, speed, s);
            self.cast.sync(sink);
            self.looked = Some((s.now, list));
        } else {
            let base = near.iter().find(|c| c.0 == list[0]).unwrap();
            self.cast.carry(base.1.world);
        }
        self.cast.place(sink);
    }
    fn pose(&mut self, spec: &TrainSpec, near: &[&(usize, Carriage)], list: &[usize], speed: f64, s: &Sight) {
        let base = &near.iter().find(|c| c.0 == list[0]).unwrap().1;
        let doors = spec.doors.len();
        self.cast.bounds(Sphere::new(v3(0., spec.floor + 1., 0.), spec.length * (CARS as f64 + 1.)));
        self.cast.begin(base.world);
        let home = *base.world.clone().invert();
        let ride = (speed.abs() / 14.).min(1.);
        for (car, at) in near.iter().map(|c| (c.0, &c.1)) {
            let rear = is_turned(car, spec.count as usize);
            let (crowd, density) = (&mut self.crowd, self.density);
            let (seated, upright) = self.cars.entry(car).or_insert_with(|| {
                let seated = seat_riders(spec, car, rear, density);
                let upright = stand(spec, car, rear, density, crowd);
                (seated, upright)
            });
            let mut across = home;
            across.multiply(at.world);
            let turn = at.yaw - base.yaw;
            let cast = &mut self.cast;
            let mut add = |p: V3, yaw: f64, l: &Look, stance: &Stance, lap: bool| {
                let w = at.to_world(p[0], p[1] + 1., p[2]);
                let far = s.eye.distance_to(v3(w[0], w[1], w[2]));
                let v = *v3(p[0], p[1], p[2]).apply_matrix4(across);
                #[allow(clippy::needless_update)]
                let lamps = Lamps { inside: 1., x: p[0], yaw, power: 1., ..Lamps::default() };
                cast.add(l, stance, [v.x, v.y, v.z], yaw + turn, far, lap, lamps);
            };
            for r in seated.iter() {
                let l = self.crowd.person(r.rider.who, senior(&r.rider), doors);
                let (x, yaw) = seat_place(r, spec.width);
                let lap = l.bag.is_some();
                add([x, spec.floor, r.z], yaw, &l, &act::seated(&l, s.now, lap), lap);
            }
            for u in upright.iter() {
                let l = self.crowd.person(u.rider.who, senior(&u.rider), doors);
                add([u.post.x, spec.floor, u.post.z], u.post.yaw, &l, &u.post.stance(&l, s.now, ride), false);
            }
        }
    }
    /// 저마다 선 자리. 첫째 차의 자리를 기준으로 한다.
    pub fn places(&self) -> impl Iterator<Item = V3> {
        self.cast.places()
    }
    pub fn models(&self) -> impl Iterator<Item = ModelId> {
        self.cast.models()
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        self.cast.dispose(sink);
    }
}
/// 문 옆에 선 사람들. 문마다 많아야 한 사람이고, 빈자리가 많을수록 적다.
fn stand(spec: &TrainSpec, car: usize, rear: bool, density: f64, crowd: &mut Crowd) -> Vec<Upright> {
    let (count, doors) = (spec.count as usize, spec.doors.len());
    let straps = straps_of(spec, car, rear);
    let next = Dice::new(u64::from(crowd.seed()) ^ (car as u64) << 40);
    let mut out = vec![];
    for k in 0..doors {
        let (taken, style, tall) = (next.next(), next.pick(8), next.next());
        if taken >= density {
            continue;
        }
        let door = (car * doors + k) as u32;
        let rider = Rider { id: style, height: 0.94 + tall * 0.12, who: DOORS + door * 3 % 300 };
        let l = crowd.person(rider.who, false, doors);
        let dz = door_of(&spec.doors, rear, k);
        // 운전실 벽에 붙은 첫 문과 마지막 문에서는 객실 쪽에 선다(`Passengers`와 같다).
        let last = count * doors - 1;
        let away = if (dz < 0.) == (door == 0 || door as usize == last) { 1. } else { -1. };
        out.push(Upright { rider, post: Post::new(&rider, &l, &straps, spec.floor, dz, away) });
    }
    out
}
