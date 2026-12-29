//! 닦인 바닥 하나에 비치는 장면. 눈을 바닥 아래로 뒤집어 작은 그림에 한 번 더 그리고,
//! [`super::gloss`]가 그 바닥에서만 읽는다. 화면 밖의 천장, 기둥, 열차도 비친다.
//!
//! 그림자 지도는 본 화면의 것을 그대로 읽고 후처리는 하지 않는다. 거친 바닥은 광택의 흐리기가 맡는다.
use super::scn::Camera;
use glam::{DMat4, DVec3, DVec4};
use seoul_port::scene::world::floor_plane::FloorPlane;

/// 패스의 이름.
pub const PASS: &str = "floor";
/// 이보다 작게 보이는 물체는 비추지 않는다. 그림의 화소로 센 반지름이다.
pub const LEAST: f64 = 1.;
/// 바닥에서 이 높이까지는 자른다. 점자 블록과 바닥의 표시가 뒤에서 보여 비친 것을 가리지 않게 한다.
const LIFT: f64 = 0.03;
/// 이보다 먼 것은 비추지 않는다(어림).
const REACH: f64 = 300.;
/// 그림의 긴 변.
const LONGEST: f64 = 960.;

pub struct Planar {
    pub camera: Camera,
    /// 뒤집기 전의 눈. 거리마다 다른 모형은 본 화면과 같은 것을 고른다.
    pub eye: DVec3,
    /// 바닥의 법선과 거기서 눈까지의 높이.
    pub plane: [f64; 4],
    /// 셰이더가 다 준비된 그림이 한 번이라도 나왔다. 그 전에는 화면에서 찾은 반사를 쓴다.
    pub ready: bool,
}

impl Planar {
    /// 눈이 바닥에 너무 붙었으면 없다.
    pub fn new(eye: &Camera, floor: &FloorPlane) -> Option<Self> {
        let [at, n] = [floor.at, floor.normal].map(|v| DVec3::new(v.x, v.y, v.z));
        let n = n.normalize();
        let position = eye.world.w_axis.truncate();
        let height = n.dot(position - at);
        if height < 0.3 {
            return None;
        }
        // 눈을 원점으로 옮겨 센다. 세계의 큰 좌표가 자르는 면에 섞이지 않는다.
        let turn = |v: DVec3| (v - 2. * n.dot(v) * n).extend(0.);
        let reflect = DMat4::from_cols(turn(DVec3::X), turn(DVec3::Y), turn(DVec3::Z), DVec4::W);
        let below = position - 2. * height * n;
        // 좌우를 뒤집어 면의 앞뒤를 그대로 둔다. 파이프라인을 따로 만들지 않아도 된다.
        let flip = DMat4::from_scale(DVec3::new(-1., 1., 1.));
        let mut rotation = eye.view;
        rotation.w_axis = DVec4::W;
        let rotation = flip * rotation * reflect;
        let far = eye.far.min(REACH);
        let mut projection = flip * eye.projection * flip;
        projection.z_axis.z = -(far + eye.near) / (far - eye.near);
        projection.w_axis.z = -2. * far * eye.near / (far - eye.near);
        // 가까운 면을 바닥에 맞춘다. 바닥과 그 아래의 선로, 지하는 그리지 않는다.
        let mut clip = rotation.transform_vector3(n).extend(-height - LIFT);
        let corner = projection.inverse() * DVec4::new(clip.x.signum(), clip.y.signum(), 1., 1.);
        let scale = clip.dot(corner);
        if scale <= 1e-6 {
            return None;
        }
        clip *= 2. / scale;
        let row = clip - projection.row(3);
        for (k, v) in row.to_array().into_iter().enumerate() {
            projection.col_mut(k).z = v;
        }
        let view = rotation * DMat4::from_translation(-below);
        Some(Self {
            camera: Camera { world: view.inverse(), view, projection, near: eye.near, far, layers: eye.layers },
            eye: position,
            plane: [n.x, n.y, n.z, height],
            ready: false,
        })
    }
}

/// 본 화면의 가로세로 반이고, 큰 화면에서는 더 작다.
pub fn size(drawn: [u32; 2]) -> [u32; 2] {
    let scale = (LONGEST / f64::from(drawn[0].max(drawn[1]).max(1))).min(0.5);
    drawn.map(|v| ((f64::from(v) * scale).round() as u32).max(1))
}

/// 그리는 차례를 정하는 행렬. 가까운 면을 기울인 투영은 깊이가 거리의 차례와 다르다.
pub fn order(mut m: DMat4) -> DMat4 {
    for k in 0..4 {
        let c = m.col_mut(k);
        c.z = c.w;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use seoul_port::geom::v3;

    fn eye(at: DVec3) -> Camera {
        let world = DMat4::from_translation(at) * DMat4::from_rotation_y(0.7) * DMat4::from_rotation_x(-0.2);
        let (near, far) = (0.035, 13000.);
        Camera { world, view: world.inverse(), projection: DMat4::perspective_rh_gl(1.1, 1.8, near, far), near, far, layers: 1 }
    }

    const AT: DVec3 = DVec3::new(-3058.3, 41.8, 21495.7);
    /// 2.5% 기운 바닥.
    fn floor() -> (FloorPlane, DVec3) {
        let n = DVec3::new(-0.025, 1., 0.).normalize();
        (FloorPlane { at: v3(AT.x, AT.y, AT.z), normal: v3(n.x, n.y, n.z) }, n)
    }

    #[test]
    fn a_point_of_the_floor_is_at_the_same_place_in_both_pictures() {
        let main = eye(AT + DVec3::new(0.4, 1.6, 0.2));
        let (plane, n) = floor();
        let made = Planar::new(&main, &plane).unwrap();
        let forward = -main.world.z_axis.truncate();
        for (ahead, aside) in [(3., 0.), (9., 2.), (30., -8.)] {
            let p = AT + DVec3::new(forward.x, 0., forward.z) * ahead + DVec3::X * aside;
            let p = p - n * n.dot(p - AT);
            let [a, b] = [&main, &made.camera].map(|c| (c.projection * c.view).project_point3(p));
            assert!((a.x + b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6, "{a} {b}");
        }
        // 면의 앞뒤가 그대로다.
        assert!((made.camera.view.determinant() - 1.).abs() < 1e-9);
        assert!((made.plane[3] - n.dot(main.world.w_axis.truncate() - AT)).abs() < 1e-9);
    }

    #[test]
    fn only_what_stands_on_the_floor_is_drawn() {
        let main = eye(AT + DVec3::new(0., 1.6, 0.));
        let (plane, n) = floor();
        let c = Planar::new(&main, &plane).unwrap().camera;
        let forward = -main.world.z_axis.truncate();
        for ahead in [2., 10., 100., 250.] {
            let foot = AT + DVec3::new(forward.x, 0., forward.z) * ahead;
            let foot = foot - n * n.dot(foot - AT);
            let clip = |up: f64| c.projection * c.view * (foot + n * up).extend(1.);
            assert!([-5., -0.1, 0.].map(clip).iter().all(|p| p.z < -p.w), "{ahead}");
            // 코앞의 높은 것은 화면의 위쪽 밖이다.
            assert!([0.04, 0.5, ahead.min(30.) / 10.].map(clip).iter().all(|p| p.z > -p.w && p.z < p.w), "{ahead}");
        }
        assert!(Planar::new(&eye(AT + DVec3::Y * 0.1), &plane).is_none());
        assert!(Planar::new(&eye(AT - DVec3::Y * 3.), &plane).is_none());
    }

    #[test]
    fn farther_things_come_later_whatever_their_height() {
        let main = eye(AT + DVec3::new(0., 1.6, 0.));
        let c = Planar::new(&main, &floor().0).unwrap().camera;
        let order = order(c.projection * c.view);
        let ahead = -main.world.z_axis.truncate().with_y(0.).normalize();
        let z = |d: f64, up: f64| (order * (AT + ahead * d + DVec3::Y * up).extend(1.)).z;
        assert!(z(5., 3.) < z(20., 0.5) && z(5., 0.5) < z(20., 3.));
    }

    #[test]
    fn the_picture_stays_small() {
        assert_eq!(size([1864, 860]), [932, 430]);
        assert_eq!(size([2732, 1537]), [960, 540]);
        assert_eq!(size([860, 1864]), [430, 932]);
        assert_eq!(size([0, 0]), [1, 1]);
    }
}
