//! 백양리(P136)의 승강장 난간 밖. 빈 선로 자리 하나를 두고 그 너머에 지붕의 바깥 받침이 서고, 받침 뒤에 콘크리트
//! 턱과 초록빛 투명벽이 있다(20482, 20483, 20484, 20485, 반대쪽 승강장은 33474). 치수는 난간(1.3 m)에 견준 추정이다.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::*;

/// 승강장의 바깥 끝에서 받침의 가운데까지.
const HOLD: f64 = 3.2;
/// 지붕은 받침보다 이만큼 더 나간다.
pub const OVER: f64 = HOLD + 0.35;
/// 레일에서 잰 빈 선로 자리의 바닥.
const BED: f64 = -0.45;
/// 받침이 둘로 갈라지는 높이. 승강장 바닥에서 잰다.
const JOINT: f64 = 2.6;
/// 갈라진 관이 지붕에 닿을 때까지 선로를 따라 벌어지는 길이.
const SPREAD: f64 = 2.35;
/// 받침 사이의 트러스가 가운데에서 처지는 깊이.
const SAG: f64 = 1.1;

/// 승강장 하나의 바깥쪽. `s`는 두 선로의 가운데에서 본 쪽, `far`는 승강장의 바깥 끝, `f`는 승강장의 높이다.
#[derive(Clone, Copy)]
pub struct Side<'a> {
    pub s: f64,
    pub far: f64,
    pub f: f64,
    pub centre: &'a dyn Fn(f64) -> f64,
}
impl Side<'_> {
    fn at(&self, b: &Batch, d: f64, q: f64, y: f64) -> crate::geom::Vector3 {
        b.coord(d, (self.centre)(d) + self.s * q, y)
    }
    /// 빈 선로 자리의 바닥과 바깥의 투명벽.
    pub fn ground(&self, b: &Batch, a: f64, z: f64) {
        let &Self { s, far, f, centre } = self;
        let wall = far + HOLD + 0.5;
        let along = || Sweep { shift: Some(centre), ..Sweep::default() };
        let slab = [P(s * (far - 0.1), BED), P(s * (wall + 0.2), BED), P(s * (wall + 0.2), BED - 0.5), P(s * (far - 0.1), BED - 0.5)];
        b.sweep_with(Mat::CEMENT, a, z, &slab, 0x8f8f86, 2., 3.2, along());
        let top = f + 0.3;
        let kerb = [P(s * (wall - 0.1), BED), P(s * (wall - 0.1), top), P(s * (wall + 0.1), top), P(s * (wall + 0.1), BED)];
        b.sweep_with(Mat::CEMENT, a, z, &kerb, 0xa09f97, 2., 3.2, along());
        for d in [a, z] {
            b.box_(Mat::CEMENT, d, centre(d) + s * (far + wall) / 2., BED - 0.25, wall - far, 0.5, 0.06, 0x8f8f86);
        }
        b.sweep_with(Mat::GLASS, a, z, &[P(s * wall, top), P(s * wall, f + 1.2)], 0x8fc9b4, 1., 3.2, along());
        for y in [top + 0.04, f + 1.2] {
            let rail = [P(s * (wall - 0.05), y - 0.035), P(s * (wall - 0.05), y + 0.035), P(s * (wall + 0.05), y + 0.035), P(s * (wall + 0.05), y - 0.035)];
            b.sweep_with(Mat::PAINT, a, z, &rail, 0x7f7d74, 1., 3.2, along());
        }
        let n = js::ceil((z - a) / 2.);
        for i in js::range_to(0., n) {
            let d = a + (z - a) * i / n;
            b.box_(Mat::PAINT, d, centre(d) + s * wall, (top + f + 1.2) / 2., 0.1, f + 1.2 - top, 0.09, 0x7f7d74);
        }
    }
    /// 거리 `d`의 받침. `edge`는 그 위 지붕 끝의 높이, `next`는 다음 받침까지의 거리다.
    pub fn post(&self, b: &Batch, d: f64, edge: f64, next: Option<f64>, paint: u32) {
        let q = self.far + HOLD;
        let joint = self.f + JOINT;
        let head = edge - 0.3;
        b.box_(Mat::CEMENT, d, (self.centre)(d) + self.s * q, BED + 0.2, 0.5, 0.4, 0.6, 0xaaa79d);
        b.rod(Mat::PAINT, self.at(b, d, q, BED + 0.4), self.at(b, d, q, joint), 0.12, paint, 0.);
        for k in [-1., 1.] {
            b.rod(Mat::PAINT, self.at(b, d, q, joint), self.at(b, d + k * SPREAD, q, head), 0.085, paint, 0.);
        }
        let Some(run) = next else { return };
        // 받침 위에서 위의 관과 만나고 사이에서 처지는 관, 그 둘을 잇는 살.
        const N: f64 = 8.;
        let low = |i: f64| self.at(b, d + run * i / N, q, head - SAG * js::sin(PI * i / N));
        let high = |i: f64| self.at(b, d + run * i / N, q, head);
        b.rod(Mat::PAINT, high(0.), high(N), 0.075, paint, 0.);
        for i in js::range(0., N) {
            b.rod(Mat::PAINT, low(i), low(i + 1.), 0.07, paint, 0.);
            if i > 0. {
                b.rod(Mat::PAINT, low(i), high(i), 0.035, paint, 0.);
                b.rod(Mat::PAINT, if i % 2. == 0. { low(i) } else { high(i) }, if i % 2. == 0. { high(i + 1.) } else { low(i + 1.) }, 0.035, paint, 0.);
            }
        }
    }
}
