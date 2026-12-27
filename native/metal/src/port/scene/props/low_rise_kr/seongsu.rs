//! 성수역 2번 출구 쪽 고가 아래 점포 한 칸과 맞은편의 돌화단.
//! 서울경관기록 2014–15(1493·1494), 2019–20(21707). 치수와 접이 방식은 추정이다.
//! 지면의 중심점과 월드 회전각을 받는다. +Z는 보도, +X는 점포를 볼 때 오른쪽이다.
use super::super::form::{Form, GLOSSY, LEAFY, MATTE, METAL, Made};
use super::super::trees_kr::{self, Species};
use super::super::{Batch, Frame, Lod, Mat, Vector3};
use crate::canvas::{canvas_map, css};
use crate::geom::v2;
use crate::material::Material;
use std::sync::{Arc, OnceLock};

const BLACK: u32 = 0x1b1c1e;
const PITCH: f64 = 9. / 20.;
const GLASS_LEFT: f64 = -3.95;
const GLASS_Z: f64 = -0.12;
const SOIL: f64 = 0.54;
const HEIGHT: f64 = 3.8;
const CROWN: f64 = 3.;

/// 기존 앞면만 교체한다. 9.00 × 6.37 m, Z -0.45..0.95 m.
/// 지면 기준 보 아랫변은 2.90 m. 기존 번호판은 Z 0.16 m에 따로 둔다.
/// awning이 true이면 붉은 끝단, false이면 검은 끝단이다. 두 형식 모두 차양이 있다.
pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod, awning: bool) {
    let frame = Frame::new(b, p, yaw);
    facade(lod).put(b, p, yaw);
    // 접이문을 모두 닫은 상태. 한 폭마다 유리는 한 겹이고 뒤의 진열대가 비친다.
    for i in 0..6 {
        frame.panel(Mat::GLASS, GLASS_LEFT + 0.5 + i as f64, 1.45, GLASS_Z, 0.95, 2.70, 0xb9c3bc);
    }
    let lip = frame.at(-0.95, 2.925, 0.94);
    b.block(Mat::PAINT, lip.x, lip.y, lip.z, 6.2, 0.07, 0.02, if awning { 0xb4242d } else { BLACK }, yaw);
    if lod == Lod::Near {
        frame.panel(perforated(b), 0., 5., -0.064, 9., 2.59, 0xffffff);
    }
}

// 세로살 한 간격의 점무늬만 만들어 쓴다. 유리 뒤 진열과 상부 띠의 재질을 분리한다.
struct Punches(Mat);

fn perforated(b: &Batch) -> Mat {
    b.kit
        .memo
        .peek(|| {
            let mut tile = canvas_map(96., 552., |pen, w, h| {
                pen.set_fill_style(css("#25282c"));
                pen.fill_rect(0., 0., w, h);
                for row in 0..46 {
                    for col in 0..8 {
                        let x = 6. + col as f64 * 12.;
                        let y = 6. + row as f64 * 12.;
                        pen.set_fill_style(css("#53555a"));
                        pen.begin_path();
                        pen.arc(x, y + 0.9, 2., 0., std::f64::consts::TAU);
                        pen.fill();
                        pen.set_fill_style(css("#0e1015"));
                        pen.begin_path();
                        pen.arc(x, y, 2., 0., std::f64::consts::TAU);
                        pen.fill();
                    }
                }
            })
            .repeating();
            tile.repeat = v2(20., 1.);
            Punches(b.kit.set_apart(
                "Seongsu perforated cladding",
                Material { map: Some(Arc::new(tile)), roughness: 0.62, ..Material::standard() },
            ))
        })
        .0
}

fn facade(lod: Lod) -> &'static Made {
    static CACHE: [OnceLock<Made>; 2] = [const { OnceLock::new() }; 2];
    CACHE[usize::from(lod == Lod::Mid)].get_or_init(|| {
        let mut f = Form::default();
        let near = lod == Lod::Near;
        doors(&mut f, near);
        cladding(&mut f, near);
        f.done()
    })
}

fn doors(f: &mut Form, near: bool) {
    // 양 끝 기둥은 칸 안에서 끝나므로 이웃 점포가 생략돼도 옆면이 닫힌다.
    for (x, width) in [(-4.225, 0.55), (4.15, 0.70)] {
        f.block(GLOSSY, BLACK, [x, 1.45, -0.20], [width, 2.90, 0.50], 0.);
        if near {
            for i in 0..3 {
                let h = 2.9 / 3.;
                f.block(GLOSSY, 0x222225, [x, h * (i as f64 + 0.5), 0.053], [width - 0.012, h - 0.008, 0.012], 0.);
            }
        }
    }
    // 유리 여섯 폭과 오른쪽 불투명 문 한 짝을 잡는 두 줄의 레일.
    for (y, h) in [(0.125, 0.09), (2.83, 0.14)] {
        f.block(METAL, BLACK, [-0.075, y, -0.106], [7.75, h, 0.126], 0.);
    }
    for i in 0..=6 {
        let x = GLASS_LEFT + i as f64;
        f.block(GLOSSY, BLACK, [x, 1.465, -0.10], [if i == 6 { 0.10 } else { 0.068 }, 2.61, 0.09], 0.);
        if near && i % 2 == 1 {
            for y in [0.33, 1.45, 2.59] {
                f.turned(METAL, 0x38383a, [x, y, -0.05], &[(0.015, -0.065), (0.015, 0.065)], 6);
            }
        }
    }
    f.block(MATTE, 0x54352a, [2.95, 1.465, -0.10], [1.7, 2.61, 0.08], 0.);
    if near {
        for i in 0..8 {
            let tone = [0x613d2e, 0x5c382a, 0x58382b][i % 3];
            f.block(MATTE, tone, [2.215 + i as f64 * 0.21, 1.465, -0.058], [0.209, 2.59, 0.01], 0.);
        }
        f.pipe(METAL, BLACK, &[[2.26, 0.98, -0.07], [2.26, 0.98, 0.026], [2.26, 1.60, 0.026], [2.26, 1.60, -0.07]], [0.019; 2], 8);
        f.block(METAL, 0x686765, [-0.95, 0.125, -0.04], [6., 0.019, 0.013], 0.);
    }
}

fn cladding(f: &mut Form, near: bool) {
    // 흰 숫자가 어느 쪽에 와도 보이게 띠 전체를 Z 0.15 m 안에 둔다.
    f.block(GLOSSY, BLACK, [0., 3.30, -0.006], [9., 0.80, 0.288], 0.);
    if near {
        for i in 0..6 {
            let tint = [BLACK, 0x212226, 0x1e1f22][i % 3];
            f.block(GLOSSY, tint, [-3.75 + i as f64 * 1.5, 3.30, 0.142], [1.492, 0.792, 0.016], 0.);
        }
    }
    f.block(GLOSSY, 0x26272a, [-0.95, 2.926, 0.50], [6.194, 0.06, 0.87], 0.);
    f.block(MATTE, 0x242629, [0., 5., -0.12], [9., 2.60, 0.10], 0.);
    for i in 0..20 {
        let x = -4.5 + (i as f64 + 0.5) * PITCH;
        f.block(GLOSSY, BLACK, [x, 5., 0.], [0.055, 2.60, 0.16], 0.);
        if near {
            f.block(METAL, 0xb59d72, [x + 0.033, 5., 0.003], [0.022, 2.60, 0.166], 0.);
        } else {
            let point = |u: f64, y: f64| [x + u, y, 0.082];
            f.quad(METAL, 0xb59d72, [point(0.010, 3.7), point(0.027, 3.7), point(0.027, 6.30), point(0.010, 6.30)]);
        }
    }
    f.block(GLOSSY, BLACK, [0., 6.33, -0.02], [9., 0.08, 0.34], 0.);
}

/// 보도 위 별개 화단. 지면 중심에서 X ±1.8 m, Z ±0.675 m, 석재 높이 0.60 m.
/// 수관은 중심 반경 1.50 m, 토면을 포함해 최고 4.34 m까지 비울 것.
pub fn pine_planter(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let evergreen = b.kit.has(LEAFY);
    if evergreen {
        planter(lod).put(b, p, yaw);
    } else {
        planter(lod).clad(b, p, yaw, MATTE);
    }
    let tree = trees_kr::model(Species::Pine, true, lod == Lod::Mid);
    b.solid(&tree.wood, MATTE, p.x, p.y + SOIL, p.z, CROWN, HEIGHT, CROWN, 0xffffff, yaw);
    if let Some(leaves) = &tree.leaves {
        let finish = if evergreen { LEAFY } else { MATTE };
        b.solid(leaves, finish, p.x, p.y + SOIL, p.z, CROWN, HEIGHT, CROWN, 0xffffff, yaw);
    }
}

fn planter(lod: Lod) -> &'static Made {
    static CACHE: [OnceLock<Made>; 2] = [const { OnceLock::new() }; 2];
    CACHE[usize::from(lod == Lod::Mid)].get_or_init(|| {
        let near = lod == Lod::Near;
        let mut f = Form::default();
        stone(&mut f, near);
        // 짙고 낮은 관목은 둘레에만 둬서 가운데에 줄기가 올라올 자리를 남긴다.
        for side in [-1., 1.] {
            for (i, x) in [-1.31, -0.855, -0.42, 0.42, 0.855, 1.31].into_iter().enumerate() {
                let color = [0x42512f, 0x495b32, 0x52623b][i % 3];
                let at = [x, SOIL - 0.02, side * 0.22];
                let h = [0.282, 0.31, 0.292, 0.306][i % 4];
                if near {
                    f.oval(LEAFY, color, at, &[(0.19, 0.), (0.29, 0.09), (0.277, h - 0.054), (0.18, h)], 8, 0.83);
                } else {
                    f.oval(LEAFY, color, at, &[(0.28, 0.), (0.235, h)], 5, 0.83);
                }
            }
        }
        f.done()
    })
}

fn stone(f: &mut Form, near: bool) {
    // 바닥의 어두운 굽, 판 사이의 회색 줄눈, 안쪽 흙을 덮개 아래서 분리한다.
    f.block(MATTE, 0x50483f, [0., 0.26, 0.], [3.47, 0.52, 1.25], 0.);
    f.block(MATTE, 0x413a31, [0., SOIL - 0.02, 0.], [3.32, 0.04, 1.08], 0.);
    let cap = if near { 0.009 } else { 0. };
    for s in [-1., 1.] {
        f.block(MATTE, 0xbdb6a9, [0., 0.56, s * 0.585], [3.6, 0.08, 0.18], cap);
        f.block(MATTE, 0xb4ae9f, [s * 1.71, 0.56, 0.], [0.18, 0.08, 0.99], cap);
        f.block(MATTE, 0xa09a8e, [s * 1.743, 0.286, 0.], [0.034, 0.48, 1.24], 0.);
        for i in 0..6 {
            let x = (i as f64 - 2.5) * 0.585;
            let tone = [0xa29d94, 0xa7a195, 0x979185][i % 3];
            f.block(MATTE, tone, [x, 0.286, s * 0.635], [0.577, 0.48, 0.04], 0.);
            if near {
                // 빗물로 어두워진 아랫부분. 눈은 계절에 따라 달라진다.
                let stain = |u: f64, y| [x + s * u, y, s * 0.657];
                let h = [0.106, 0.135, 0.17, 0.095][i % 4];
                f.quad(MATTE, 0x766d61, [stain(-0.288, 0.047), stain(0.288, 0.047), stain(0.288, h), stain(-0.288, 0.08)]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    const EPS: f64 = 0.00002;

    fn inspect(b: Batch, p: Vector3, yaw: f64, mut visit: impl FnMut(Mat, [f64; 3])) -> (usize, usize) {
        let (s, c) = yaw.sin_cos();
        let (mut triangles, mut panes) = (0, 0);
        for draw in b.finish().draws {
            let Shape::Standard(g) = &draw.shape else { panic!("expected standard geometry") };
            triangles += g.triangles() * draw.instances.len();
            if draw.material == Mat::GLASS {
                panes += draw.instances.len();
            }
            for inst in &draw.instances {
                let pose = inst.matrix();
                for v in &g.vertices {
                    let q = *v.p().apply_matrix4(pose);
                    let x = (q.x - p.x) * c - (q.z - p.z) * s;
                    let z = (q.x - p.x) * s + (q.z - p.z) * c;
                    visit(draw.material, [x, q.y - p.y, z]);
                }
            }
        }
        (triangles, panes)
    }

    #[test]
    fn one_bay_leaves_both_number_positions_clear() {
        let p = v3(-4., 1.3, 2.4);
        for (lod, cost) in [(Lod::Near, 1178), (Lod::Mid, 496)] {
            for (red, yaw) in [(true, 0.37), (false, -1.62)] {
                let b = batch();
                front(&b, p, yaw, lod, red);
                let mut top: f64 = 0.;
                let mut lip: f64 = 0.;
                let mut panes = [false; 6];
                let budget = inspect(b, p, yaw, |mat, [x, y, z]| {
                    assert!(x.abs() <= 4.5 + EPS && (-EPS..=6.37 + EPS).contains(&y) && (-0.45 - EPS..=0.95 + EPS).contains(&z));
                    top = top.max(y);
                    lip = lip.max(z);
                    if z > 0.15 + EPS {
                        assert!((2.89 - EPS..=2.96 + EPS).contains(&y));
                    }
                    if mat == Mat::GLASS {
                        let i = (x - GLASS_LEFT).floor() as usize;
                        assert!((z - GLASS_Z).abs() < EPS);
                        assert!(((x - GLASS_LEFT - i as f64 - 0.5).abs() - 0.475).abs() < EPS);
                        panes[i] = true;
                    }
                });
                assert_eq!(panes, [true; 6]);
                assert!((top - 6.37).abs() < EPS && (lip - 0.95).abs() < EPS);
                assert_eq!(budget, (cost, 6));
            }
        }
    }

    #[test]
    fn coping_and_tree_have_separate_clearances() {
        let p = v3(0.7, 1., -1.4);
        let yaw = -0.79;
        for (lod, cost) in [(Lod::Near, 1176), (Lod::Mid, 432)] {
            let pine = trees_kr::model(Species::Pine, true, lod == Lod::Mid);
            let tree_cost = pine.wood.triangles() + pine.leaves.as_ref().unwrap().triangles();
            let mut masonry = Form::default();
            stone(&mut masonry, lod == Lod::Near);
            let [lo, hi] = masonry.done().bounds();
            for (a, b) in lo.into_iter().chain(hi).zip([-1.8, 0., -0.675, 1.8, 0.60, 0.675]) {
                assert!((a - b).abs() < EPS);
            }
            let b = batch();
            pine_planter(&b, p, yaw, lod);
            let mut high: f64 = 0.;
            let budget = inspect(b, p, yaw, |_, [x, y, z]| {
                high = high.max(y);
                assert!((-EPS..=4.34 + EPS).contains(&y));
                if y <= 0.84 {
                    assert!(x.abs() <= 1.8 + EPS && z.abs() <= 0.675 + EPS);
                } else {
                    assert!(x.hypot(z) <= 1.5 + EPS);
                    if z.abs() > 0.675 + EPS {
                        assert!(y > 2.4);
                    }
                }
            });
            assert_eq!(budget, (cost + tree_cost, 0));
            assert!((high - 4.34).abs() < EPS);
        }
    }
}
