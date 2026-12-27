//! 보도와 길가의 부품. m, +Z가 정면. 원점은 지면 중심이며 버튼만 검은 테의
//! 앞면 중심이다. 이름은 모양을 고르는 용도다. 함의 용도와 내부 장비는 미확인이다.
//! 도로에서 자리와 방향을 정하고 Lod::at으로 한 단계만 고른다.
use super::super::form::{Form, GLOSSY, MATTE, METAL, Made, P};
use super::super::square_kr::FOOT;
use super::super::street_kr::{self, Street, mesh_of};
use super::super::street_more_kr::{self, More};
use super::super::{Batch, Lod, Matrix4, Vector3, js};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pavement {
    BollardRinged,
    BollardDark,
    BollardYellow,
    RoundCover,
    YellowRimCover,
    RectCover,
    Controller,
    AudibleButton,
}

impl Pavement {
    pub const ALL: [Self; 8] = [
        Self::BollardRinged,
        Self::BollardDark,
        Self::BollardYellow,
        Self::RoundCover,
        Self::YellowRimCover,
        Self::RectCover,
        Self::Controller,
        Self::AudibleButton,
    ];

    fn is_cover(self) -> bool {
        matches!(
            self,
            Self::RoundCover | Self::YellowRimCover | Self::RectCover
        )
    }
}

/// 중곡과 금정의 높이/폭은 약 134/17, 117/18. 높이를 0.90으로 보면
/// 몸통은 지름 0.11~0.14다. 가양(06D00206Dc80000)은 어두운 바탕에 황색 한 줄.
/// 밑동은 사진에서 잘려 기존 기둥과 같은 묻힘 깊이를 쓴다.
fn yellow_post(f: &mut Form, near: bool) {
    let sides = if near { 20 } else { 8 };
    let profile: &[(f64, f64)] = if near {
        &[
            (0.065, -FOOT),
            (0.065, 0.828),
            (0.062, 0.832),
            (0.065, 0.838),
            (0.065, 0.881),
            (0.059, 0.893),
            (0.037, 0.899),
            (0., 0.90),
        ]
    } else {
        &[(0.065, -FOOT), (0.065, 0.88), (0.055, 0.90)]
    };
    f.turned(MATTE, 0x24282c, [0.; 3], profile, sides);
    let band = [
        (0.064, 0.715),
        (0.066, 0.717),
        (0.066, 0.775),
        (0.064, 0.777),
    ];
    f.turned(GLOSSY, 0xe9ad32, [0.; 3], &band, sides);
}

/// 구로디지털단지(06G01603Dd50000)의 노란 바깥 원은 쇠뚜껑 폭의 약 1.4배.
/// 기존 뚜껑 바깥 경사면은 y=2 mm에서 반지름 379 mm다. 같은 분할 수와
/// 같은 시작각으로 이 선 바깥에만 평평한 칠을 잇는다.
fn yellow_rim(f: &mut Form, near: bool) {
    let n = if near { 40 } else { 16 };
    let at = |i: usize, r: f64| {
        let (s, c) = js::sin_cos(i as f64 / n as f64 * js::PI * 2.);
        [s * r, 0.002, c * r]
    };
    for i in 0..n {
        let j = (i + 1) % n;
        let tint = if near && i % 7 < 2 {
            0xb79b62
        } else {
            0xd4af59
        };
        f.quad(
            MATTE,
            tint,
            [at(i, 0.52), at(j, 0.52), at(j, 0.379), at(i, 0.379)],
        );
    }
}

/// 구로디지털단지(06G01605Dd70000)의 짙은 앞판과 밝은 옆판. 크기는 기존
/// forecourt_street::street_cabinet의 범위 0.85 × 1.68 × 0.64를 가정했다.
/// 문틈, 돌쩌귀, 빗물받이와 통풍 덮개는 추정이다. 표기나 계기는 넣지 않는다.
fn controller(f: &mut Form, near: bool) {
    let bevel = if near { 0.012 } else { 0. };
    f.block(MATTE, 0x888783, [0., 0.055, 0.], [0.85, 0.11, 0.64], bevel);
    f.block(
        MATTE,
        0x363c40,
        [0., 0.143, -0.01],
        [0.768, 0.084, 0.55],
        0.,
    );
    f.block(
        METAL,
        0xa7adae,
        [0., 0.886, -0.018],
        [0.786, 1.43, 0.56],
        bevel,
    );
    f.block(
        METAL,
        0xb9bdbb,
        [0., 1.625, -0.005],
        [0.832, 0.11, 0.612],
        bevel,
    );
    f.block(
        MATTE,
        0x1c2228,
        [0., 0.88, 0.266],
        [0.742, 1.354, 0.019],
        0.,
    );
    f.block(
        GLOSSY,
        0x384149,
        [0., 0.88, 0.28],
        [0.718, 1.33, 0.022],
        bevel * 0.4,
    );
    if !near {
        return;
    }
    f.block(
        MATTE,
        0x252b30,
        [0.282, 1.03, 0.293],
        [0.056, 0.17, 0.014],
        0.,
    );
    f.block(
        METAL,
        0xbec3c2,
        [0.282, 1.046, 0.306],
        [0.024, 0.114, 0.02],
        0.004,
    );
    for y in [0.351, 0.871, 1.39] {
        f.rod(
            METAL,
            0x858988,
            [-0.364, y - 0.047, 0.28],
            [-0.364, y + 0.047, 0.28],
            0.011,
            8,
        );
    }
    for side in [-1., 1.] {
        f.block(
            MATTE,
            0x42494c,
            [side * 0.393, 0.438, -0.032],
            [0.006, 0.22, 0.30],
            0.,
        );
        for i in 0..6 {
            let y = 0.358 + 0.034 * f64::from(i);
            f.tapered(
                METAL,
                0x93999a,
                [side * 0.398, y, -0.032],
                [0.018, 0.024, 0.316],
                [0.006, 0.294],
                0.,
            );
        }
    }
}

/// 남동인더스파크의 사진만으로 음향 기기나 누름부를 식별할 수 없다.
/// street_signals의 0.17 × 0.33 × 0.16 함과 street_sites::crosswalk의
/// 검은 테 앞면(기둥 중심에서 0.241, 높이 1.08)을 기준으로 삼은 무음 외형.
/// 신도림에는 이미 버튼이 있다. 기존 함과 부속을 함께 교체할 경우에만 쓴다.
fn audible_button(f: &mut Form, near: bool) {
    let bevel = if near { 0.014 } else { 0. };
    f.block(
        GLOSSY,
        0xe4bc38,
        [0., -0.02, -0.106],
        [0.17, 0.33, 0.16],
        bevel,
    );
    f.block(
        MATTE,
        0x24292c,
        [0., 0., -0.016],
        [0.111, 0.108, 0.032],
        bevel * 0.5,
    );
    let sides = if near { 20 } else { 8 };
    if near {
        f.rod(
            METAL,
            0x676c70,
            [0., 0., -0.001],
            [0., 0., 0.011],
            0.045,
            sides,
        );
        for i in 0..4 {
            let y = 0.073 + f64::from(i) * 0.014;
            f.block(MATTE, 0x242728, [0., y, -0.026], [0.098, 0.006, 0.006], 0.);
        }
        for x in [-0.058, 0.058] {
            for y in [-0.157, 0.12] {
                f.rod(METAL, 0x696c6e, [x, y, -0.027], [x, y, -0.023], 0.0045, 6);
            }
        }
    }
    f.rod(
        METAL,
        0xbfc1b8,
        [0., 0., if near { 0.009 } else { -0.001 }],
        [0., 0., 0.021],
        0.0335,
        sides,
    );
}

struct Model {
    parts: Vec<Arc<Made>>,
    bounds: [P; 2],
}

fn model(kind: Pavement, lod: Lod) -> &'static Model {
    use Pavement::*;
    // 재사용하는 부품까지 한 번만 찾고, 배치 때마다 꼭짓점을 훑지 않는다.
    static CACHE: [OnceLock<Model>; Pavement::ALL.len() * 2] =
        [const { OnceLock::new() }; Pavement::ALL.len() * 2];
    CACHE[kind as usize * 2 + usize::from(lod == Lod::Mid)].get_or_init(|| {
        let body = match kind {
            BollardRinged => street_more_kr::mesh(More::Ringed, lod),
            BollardDark => street_more_kr::mesh(More::Dark, lod),
            BollardYellow => mesh_of("pavement yellow band", lod, yellow_post),
            RoundCover | YellowRimCover => street_kr::mesh(Street::LidSewer, lod),
            RectCover => street_kr::mesh(Street::LidTelecom, lod),
            Controller => mesh_of("pavement controller", lod, controller),
            AudibleButton => mesh_of("pavement button", lod, audible_button),
        };
        let [mut lo, mut hi] = body.bounds();
        let mut parts = vec![body];
        if kind == YellowRimCover {
            let rim = mesh_of("pavement yellow rim", lod, yellow_rim);
            let [a, b] = rim.bounds();
            for i in 0..3 {
                lo[i] = lo[i].min(a[i]);
                hi[i] = hi[i].max(b[i]);
            }
            parts.push(rim);
        }
        Model {
            parts,
            bounds: [lo, hi],
        }
    })
}

pub fn bounds(kind: Pavement, lod: Lod) -> [P; 2] {
    model(kind, lod).bounds
}

pub fn triangles(kind: Pavement, lod: Lod) -> usize {
    model(kind, lod).parts.iter().map(|m| m.triangles()).sum()
}

/// 수평면의 한 개. 돌려 놓기 전 로컬 범위를 돌려준다. 볼라드는 묻힌 길이도 포함한다.
pub fn draw(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Pavement) -> [P; 2] {
    let m = model(kind, lod);
    for part in &m.parts {
        part.put(b, p, yaw);
    }
    m.bounds
}

/// 경사진 포장면. 도로 쪽에서 로컬 +Y를 노면 법선으로 돌린 강체 변환을 준다.
/// 뚜껑과 외곽 칠에 같은 변환을 쓴다. 다른 물체는 그리지 않는다.
pub fn draw_cover(b: &Batch, pose: &Matrix4, lod: Lod, kind: Pavement) -> Option<[P; 2]> {
    if !kind.is_cover() {
        return None;
    }
    let m = model(kind, lod);
    for part in &m.parts {
        part.set(b, pose);
    }
    Some(m.bounds)
}

#[cfg(test)]
mod tests {
    use super::{Pavement::*, *};
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn pavement_keeps_its_footprint_and_sheds_detail() {
        let near = Lod::at(24.99).unwrap();
        let mid = Lod::at(25.).unwrap();
        assert_eq!(Lod::at(80.), Some(mid));
        assert!(Lod::at(80.01).is_none());
        // 기둥의 얇은 띠와 홈은 몸통 반경에서 2 mm까지 벗어난다.
        for (which, w, d, max_near, max_mid) in [
            (BollardRinged, 0.12, 0.12, 650, 250),
            (BollardDark, 0.12, 0.12, 480, 70),
            (BollardYellow, 0.13, 0.13, 450, 110),
            (RoundCover, 0.76, 0.76, 1900, 210),
            (YellowRimCover, 1.04, 1.04, 2000, 250),
            (RectCover, 1.30, 0.72, 2300, 50),
            (Controller, 0.85, 0.64, 660, 90),
            (AudibleButton, 0.17, 0.207, 420, 60),
        ] {
            let fine = triangles(which, near);
            let coarse = triangles(which, mid);
            assert!(
                fine <= max_near && coarse <= max_mid && coarse > 0 && coarse < fine,
                "{which:?} {fine}/{coarse}"
            );
            for lod in [near, mid] {
                let [lo, hi] = bounds(which, lod);
                assert!((hi[0] - lo[0] - w).abs() < 0.0041, "{which:?}");
                assert!((hi[2] - lo[2] - d).abs() < 0.0041, "{which:?}");
                if matches!(which, BollardRinged | BollardDark | BollardYellow) {
                    assert!((lo[1] + FOOT).abs() < 1e-6 && (hi[1] - 0.9).abs() < 1e-6);
                }
            }
        }
    }

    #[test]
    fn button_meets_the_existing_bezel_and_clears_the_countdown() {
        for lod in [Lod::Near, Lod::Mid] {
            let [lo, hi] = bounds(AudibleButton, lod);
            assert!((1.08 + lo[1] - (1.06 - 0.165)).abs() < 1e-6);
            assert!((0.241 + lo[2] - (0.135 - 0.08)).abs() < 1e-6);
            assert!((hi[2] - 0.021).abs() < 1e-6);
            assert!(1.08 + hi[1] < 1.78 - 0.393 / 2.);
            let [base, cap] = bounds(Controller, lod);
            assert!(base[1].abs() < 1e-6 && (cap[1] - 1.68).abs() < 1e-6);
        }
    }

    #[test]
    fn the_rim_follows_the_lid_on_a_grade() {
        let slope = 0.07;
        let (s, c) = js::sin_cos(slope);
        let pose = *Matrix4::new()
            .make_rotation_x(slope)
            .set_position(2., 0.4, 3.);
        for lod in [Lod::Near, Lod::Mid] {
            let b = batch();
            assert!(draw_cover(&b, &pose, lod, Controller).is_none());
            let kind = YellowRimCover;
            assert_eq!(draw_cover(&b, &pose, lod, kind), Some(bounds(kind, lod)));
            let mut count = 0;
            for draw in b.finish().draws {
                let Shape::Standard(g) = &draw.shape else {
                    panic!("cover")
                };
                for instance in &draw.instances {
                    count += g.triangles();
                    for vertex in &g.vertices {
                        let p = *vertex.p().apply_matrix4(instance.matrix());
                        let rise = (p.y - 0.4) * c + (p.z - 3.) * s;
                        assert!((-1e-5..0.011).contains(&rise), "{rise}");
                    }
                }
            }
            assert_eq!(count, triangles(kind, lod));
        }
    }
}
