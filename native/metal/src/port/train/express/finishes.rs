//! 객실 근경의 불투명 내장재. 분류 번호에 연결된 원래 직물·깔개 무늬와 등 스위치를 그대로 쓴다.
use crate::train::geometry::{CoachMesh, Finish, V, along};

/// true는 특실·우등실. 청춘은 하층(-1), 단층(0), 상층(1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stock {
    Ktx(bool),
    Sancheon(bool),
    Srt(bool),
    Eum(bool),
    Dragon(bool),
    Cheongchun(i8),
    Saemaeul,
    Mugunghwa,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Surface {
    Ceiling,
    Wall,
    Shelf,
    Trim,
    Cloth,
    Floor,
}

struct Cabin {
    rough: [f64; 6],
    spill: f64,
    wear: f64,
}

impl Stock {
    /// 보관 사진에서 보이는 상대적 광택과 간접등의 폭에 맞춘 값. 순서는 Surface와 같다.
    fn cabin(self) -> Cabin {
        use Stock::*;
        let (rough, spill, wear) = match self {
            // 원형은 회색 펠트 선반, 일반실은 요철 고무 바닥.
            Ktx(false) => ([0.46, 0.54, 0.85, 0.31, 0.89, 0.51], 1.20, 1.00),
            Ktx(true) => ([0.48, 0.56, 0.84, 0.31, 0.87, 0.76], 1.07, 0.74),
            Sancheon(false) => ([0.52, 0.47, 0.62, 0.34, 0.90, 0.59], 0.94, 0.87),
            Sancheon(true) => ([0.54, 0.50, 0.66, 0.34, 0.89, 0.83], 0.92, 0.65),
            // SRT 특실은 닫힌 수납함. 촘촘한 깔개 무늬는 기존 재질에 있다.
            Srt(false) => ([0.50, 0.46, 0.57, 0.30, 0.81, 0.84], 1.05, 0.73),
            Srt(true) => ([0.52, 0.48, 0.45, 0.32, 0.88, 0.89], 0.98, 0.61),
            Eum(false) => ([0.47, 0.49, 0.54, 0.32, 0.84, 0.65], 0.96, 0.76),
            Eum(true) => ([0.48, 0.51, 0.55, 0.31, 0.87, 0.77], 0.96, 0.65),
            Dragon(false) => ([0.49, 0.52, 0.57, 0.29, 0.89, 0.55], 0.90, 0.64),
            Dragon(true) => ([0.50, 0.52, 0.57, 0.30, 0.87, 0.75], 0.90, 0.60),
            // 하층의 반점 바닥, 상층의 어두운 바닥, 단층의 고리 무늬.
            Cheongchun(-1) => ([0.55, 0.58, 0.65, 0.36, 0.84, 0.58], 0.91, 0.92),
            Cheongchun(1) => ([0.51, 0.55, 0.63, 0.36, 0.84, 0.74], 0.97, 0.81),
            Cheongchun(_) => ([0.54, 0.56, 0.63, 0.36, 0.84, 0.66], 1.02, 0.91),
            Saemaeul => ([0.48, 0.53, 0.68, 0.33, 0.88, 0.55], 1.04, 0.85),
            Mugunghwa => ([0.50, 0.57, 0.71, 0.35, 0.85, 0.46], 1.10, 1.00),
        };
        Cabin { rough, spill, wear }
    }

    /// 원래 마감 간의 차이 일부를 남긴다. 금속 테는 도금과 도장을 구별한다.
    pub(super) fn material(self, skin: Surface, mut old: Finish) -> Finish {
        old.v[0] = 0.25 * old.v[0] + 0.75 * self.cabin().rough[skin as usize];
        old.v[1] = match skin {
            Surface::Trim => 0.80 * old.v[1] + 0.10,
            Surface::Cloth | Surface::Floor => old.v[1] * 0.2,
            _ => old.v[1] * 0.7,
        };
        old
    }

    /// 한 평면의 양쪽 변을 함께 나눈다. a–b가 등 또는 통로 중앙, d–c가 그늘 쪽이다.
    /// 창과 문 절삭은 로컬 위치에서 계산되므로 원래 끝점과 면 방향을 유지한다.
    pub(super) fn panel(self, m: &CoachMesh, skin: Surface, old: Finish, color: f64, [a, b, c, d]: [V; 4]) {
        let cabin = self.cabin();
        let base = self.material(skin, old);
        // 그늘 쪽 끝 6 mm 안팎의 판 이음. 아주 얇은 판에서도 면이 뒤집히지 않게 한다.
        let span = (a[0] - d[0]).abs().max((a[1] - d[1]).abs()).max((a[2] - d[2]).abs());
        let lip = (0.006 / span.max(0.08)).max(0.001);
        let (cuts, light, scuff, strength) = match skin {
            // 자주 밟는 쪽은 반사가 좁고, 신발이 덜 닿는 벽 밑은 거칠고 어둡다.
            Surface::Floor => (
                [0.18, 0.48, 0.84],
                [0.045, 0.065, 0.004, -0.085, -0.153],
                [-0.07, -0.10, 0.01, 0.04],
                cabin.wear,
            ),
            Surface::Cloth => (
                [0.22, 0.50, 0.80],
                [0.023, 0.067, 0.048, -0.01, -0.060],
                [-0.02, -0.06, -0.02, 0.03],
                cabin.wear,
            ),
            Surface::Ceiling => (
                [0.11, 0.39, 1. - lip],
                [0.130, 0.068, -0.009, -0.055, -0.119],
                [-0.025, 0., 0.018, 0.095],
                cabin.spill,
            ),
            Surface::Wall => (
                [0.14, 0.51, 1. - lip],
                [0.119, 0.054, -0.026, -0.089, -0.138],
                [-0.017, 0., 0.022, 0.071],
                cabin.spill,
            ),
            Surface::Shelf | Surface::Trim => (
                [0.10, 0.58, 1. - lip],
                [0.075, 0.020, -0.055, -0.104, -0.159],
                [-0.037, 0., 0.034, 0.070],
                cabin.spill,
            ),
        };
        // 꺼지는 등은 그대로 두고 밝은 변에서 멀어질수록 선형색의 가중치를 줄인다.
        // 길이 방향은 같은 위치에서 항상 같은 얼룩으로 이어지도록 한다.
        let weight = |p: V, i: usize| {
            let z = p[2];
            let grain = (1.73 * z).sin() * (4.31 * z).cos();
            1. + light[i] * strength + 0.013 * cabin.wear * grain
        };
        let mut left = a;
        let mut right = b;
        for i in 0..4 {
            let (l, r) = if i == 3 { (d, c) } else { (along(a, d, cuts[i]), along(b, c, cuts[i])) };
            let mut finish = base;
            finish.v[0] = (base.v[0] + scuff[i] * strength).clamp(0.08, 0.98);
            let weights = [weight(left, i), weight(right, i), weight(r, i + 1), weight(l, i + 1)];
            m.quad(finish, color, left, right, r, l, None, None, Some(&weights));
            (left, right) = (l, r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STOCKS: [Stock; 15] = [
        Stock::Ktx(false),
        Stock::Ktx(true),
        Stock::Sancheon(false),
        Stock::Sancheon(true),
        Stock::Srt(false),
        Stock::Srt(true),
        Stock::Eum(false),
        Stock::Eum(true),
        Stock::Dragon(false),
        Stock::Dragon(true),
        Stock::Cheongchun(-1),
        Stock::Cheongchun(0),
        Stock::Cheongchun(1),
        Stock::Saemaeul,
        Stock::Mugunghwa,
    ];
    const SKINS: [Surface; 6] = [
        Surface::Ceiling,
        Surface::Wall,
        Surface::Shelf,
        Surface::Trim,
        Surface::Cloth,
        Surface::Floor,
    ];

    #[test]
    fn finishes_retain_classification_and_lamp_power() {
        // id가 같은 Finish는 직접 비교할 때 수치 차이가 생략된다.
        let old = Finish {
            v: [0.6, 0.02, 0.78, 25.],
            id: 11,
        };
        for (i, stock) in STOCKS.into_iter().enumerate() {
            let signature = |model: Stock| SKINS.map(|s| (model.material(s, old).v[0] * 255.).round() as u8);
            for &other in &STOCKS[..i] {
                assert_ne!(signature(stock), signature(other));
            }
            for skin in SKINS {
                let f = stock.material(skin, old);
                assert_eq!(f.v, stock.material(skin, old).v);
                assert_eq!(f.id, old.id);
                assert_eq!(&f.v[2..], &old.v[2..]);
                assert!(f.v[..2].iter().all(|x| (0.0..=1.0).contains(x)));
            }
            assert!(stock.material(Surface::Cloth, old).v[0] > stock.material(Surface::Trim, old).v[0]);
        }
    }

    #[test]
    fn panel_replaces_one_face_without_cracks_or_reversed_triangles() {
        let old = Finish::new([0.6, 0.02, 0.75, 21.]);
        let m = CoachMesh::new(false, false, false);
        for skin in SKINS {
            for side in [-1., 1.] {
                // 양옆의 서로 반대인 법선. 옆면 폭은 위아래가 다르다.
                let points = [[side, 3., -2. * side], [side, 3., 2. * side], [side, 1., side], [side, 1., -side]];
                Stock::Ktx(false).panel(&m, skin, old, 0x9ca5ad as f64, points);
                let pack = m.take();
                let v = &pack.body.vertices;
                assert_eq!((v.len(), pack.body.indices.len()), (16, 24));
                for (corner, source) in [0_usize, 1, 14, 15].into_iter().zip(points) {
                    assert_eq!(v[corner].position, source.map(|x| x as f32));
                }
                for i in [4_usize, 8, 12] {
                    for (a, b) in [(i - 1, i), (i - 2, i + 1)] {
                        assert_eq!(v[a].position, v[b].position);
                        assert_eq!(v[a].color, v[b].color);
                    }
                }
                let mut area = 0.;
                for tri in pack.body.indices.chunks_exact(3) {
                    let [[_, ay, az], [_, by, bz], [_, cy, cz]] = [0_usize, 1, 2].map(|i| v[tri[i] as usize].position.map(f64::from));
                    let cross = (by - ay) * (cz - az) - (bz - az) * (cy - ay);
                    assert!(side * cross > 0.);
                    area += cross.abs() * 0.5;
                }
                assert!((area - 6.).abs() < 0.00001);
                assert!(v.iter().all(|p| f64::from(p.normal[0]) * side > 32760. && p.finish[2..] == [24, 21]));
                assert!(v[0].color[1] > v[15].color[1]);
                assert_ne!(v[0].finish[0], v[15].finish[0]);
            }
        }
    }

    #[test]
    fn lamps_off_and_aisle_centre_across_all_cars() {
        let m = CoachMesh::new(false, false, true);
        m.surface.set(Some(|mut f| {
            f.v[2] = 0.;
            f
        }));
        for stock in STOCKS {
            let floor = Finish::new([0.6, 0.02, 0.74, 26.]);
            for s in [-1., 1.] {
                stock.panel(
                    &m,
                    Surface::Floor,
                    floor,
                    0x75757b as f64,
                    [[0., 1., -s], [0., 1., s], [s, 1., s], [s, 1., -s]],
                );
            }
            let v = m.take().body.vertices;
            assert!(v.iter().all(|p| p.finish[2..] == [0, 26]));
            assert_eq!(v[0].color, v[17].color);
            assert_eq!(v[1].color, v[16].color);
            assert!(v[4].finish[0] < v[12].finish[0]);
            assert!(v[4].color[0] > v[15].color[0]);
        }
    }
}
