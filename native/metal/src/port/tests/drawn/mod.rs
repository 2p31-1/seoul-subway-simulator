//! 그려지는 모형에서 다른 열차의 문짝이 어디 있는지 잰다. 문이 열렸다는 값이 아니라 문짝의 꼭짓점을 본다.
use seoul_port::geom::{Euler, Matrix4, Order, Quaternion, v3};
use seoul_port::scene::traffic::Shown;
use seoul_port::train::fleet::TrainSpec;
use seoul_port::train::index::{Role, build_coach};

/// 앞차, 가운데 차, 뒤차마다 왼쪽과 오른쪽 문으로 움직이는 문짝의 옆 자리(m, 차의 가운데에서 오른쪽이 +).
pub struct Leaves([[f64; 2]; 3]);
impl Leaves {
    pub fn new(spec: &TrainSpec) -> Self {
        Self([(Role::Lead, 1.), (Role::Coach, 1.), (Role::Rear, -1.)].map(|(role, turned)| {
            let parts = build_coach(spec, role, false, true).parts();
            [0, 1].map(|k| {
                // 뒤차는 앞차를 돌려 이은 것이라 그릴 때 반 바퀴 돈다.
                let at = |v: &seoul_port::model::CoachVertex| f64::from(v.position[0]) * turned;
                let all: Vec<f64> = parts.iter().flat_map(|p| &p.vertices).filter(|v| v.slide[k] != 0).map(at).collect();
                assert!(!all.is_empty(), "{} {}: 움직이는 문짝이 없음", spec.code, turned);
                let (low, high) = all.iter().fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
                assert!(high - low < 0.5, "{}: 문짝이 양쪽에 걸침 {low:.2}~{high:.2}", spec.code);
                (low + high) / 2.
            })
        }))
    }
    /// 문을 연 열차에서, 열리는 문짝이 승강장에서 먼 쪽이면 승강장까지의 거리(m), 가까운 쪽이면 0. 열린 문짝이 없으면 끝없이 멀다.
    pub fn away(&self, t: &Shown, edge: [f64; 3], count: usize) -> f64 {
        let near = |p: &[f64; 3]| (p[0] - edge[0]).hypot(p[2] - edge[2]);
        let Some(car) = t.cars.iter().min_by(|a, b| near(&a.position).total_cmp(&near(&b.position))) else { return f64::INFINITY };
        let ([x, y, z], [a, b, c]) = (car.position, car.rotation);
        let turn = *Quaternion::default().set_from_euler(Euler::ordered(a, b, c, Order::YXZ));
        let mut world = *Matrix4::new().compose(v3(x, y, z), turn, v3(1., 1., 1.));
        let mut at = v3(edge[0], edge[1], edge[2]);
        at.apply_matrix4(*world.invert());
        // 멀어서 그리지 않은 차의 문은 볼 수 없다. 먼 차로 재면 굽은 곳에서 옆으로 벌어진다.
        if at.z.abs() > 15. {
            return 0.;
        }
        let role = if car.car == 0 { 0 } else if car.car + 1 == count { 2 } else { 1 };
        let open = [t.motion.left, t.motion.right];
        // 승강장이 열차의 양 옆면 가운데 어느 쪽에 가까운가. 굽은 승강장에서는 가까운 쪽도 조금 떨어진다.
        let off = |k: usize| (self.0[role][k] - at.x).abs();
        (0..2).filter(|k| open[*k] > 0.).map(|k| if off(k) < off(1 - k) { 0. } else { off(k) }).fold(if open == [0.; 2] { f64::INFINITY } else { 0. }, f64::max)
    }
}
