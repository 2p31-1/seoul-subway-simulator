//! 전철의 선로에서 떨어져 있어, 달리는 노선과 상관없이 지도의 자리에 서는 간선 승강장.
//!
//! 서울역 지상의 섬 일곱(1번~14번). 섬의 두 끝과 번호는 OSM 승강장에서, 옆 가장자리는
//! 앱이 그리는 옆 선로(seoul-yards)에서 1.7 m로 잡았다. 역사가 덮는 범위는 `covered`가
//! 붙은 선로가 끝나는 곳이다(z 1091~1515, 동쪽은 4번 선로 옆까지). 기둥과 엇갈린 버팀대는 사진 19680, 26709,
//! 남쪽의 초록 밑면 지붕은 19185, 18612에서 보고 만들었다. 승강장의 높이는 낮은
//! 승강장의 0.55 m이고, 기둥 사이, 계단의 자리와 수, 역사의 높이는 추정이다.
mod ktx;
use super::nine_desk::sign;
use super::seoul_hall;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::geom::*;
use crate::js::{self, PI};
use crate::lines::mix;
use crate::material::Mat;
use crate::scene::geometry::{Batch, UNITS, WHITE};
use crate::scene::korean_signs::station_font;
use crate::scene::platform_finish::{BLOCK_PAVING, CANOPY_LAMP, OPEN_PAVING, ROOF_DECK, finish_materials};

/// 지도의 섬 하나. 줄은 `from`에서 `way`로 간 거리와 왼쪽, 오른쪽 가장자리의 자리이다.
/// 남쪽으로 갈 때 동쪽이 +이다. 서울역은 from이 0이고 남쪽으로 가므로 그대로 지도의 z와 x이다.
struct Island {
    /// 왼쪽과 오른쪽 선로의 번호. 모르거나 열차가 서지 않는 면은 0이다. 번호는 하나 아는데 어느 면인지
    /// 모르면 둘 다에 적는다.
    roads: [u32; 2],
    from: [f64; 2],
    way: [f64; 2],
    rows: &'static [[f64; 3]],
}
#[rustfmt::skip]
static SEOUL: [Island; 7] = [
    // OSM 458500951
    Island { roads: [4, 3], from: [0., 0.], way: [0., 1.], rows: &[
        [1294.9, -594.05, -583.50], [1319.1, -593.92, -583.32], [1343.3, -593.80, -582.10], [1367.5, -593.68, -582.00], [1391.7, -593.50, -581.93],
        [1415.8, -593.33, -581.80], [1440.0, -593.12, -581.75], [1464.2, -592.97, -581.60], [1488.4, -592.75, -581.50], [1512.6, -592.61, -581.41],
        [1536.8, -592.40, -581.24],
    ] },
    // OSM 458500952
    Island { roads: [6, 5], from: [0., 0.], way: [0., 1.], rows: &[
        [1049.9, -622.60, -609.10], [1074.8, -622.69, -608.70], [1099.8, -622.60, -608.44], [1124.7, -622.23, -608.30], [1149.7, -621.91, -608.13],
        [1174.6, -621.56, -607.92], [1199.6, -621.18, -607.77], [1224.5, -620.84, -607.54], [1249.4, -620.51, -607.40], [1274.4, -620.20, -607.23],
        [1299.3, -619.85, -607.02], [1324.3, -619.47, -606.87], [1349.2, -619.13, -606.64], [1374.2, -619.00, -606.40], [1399.1, -618.90, -606.12],
        [1424.1, -618.81, -605.92], [1449.0, -618.70, -605.65], [1473.9, -618.63, -605.36], [1498.9, -618.50, -605.08], [1523.8, -618.38, -604.83],
        [1548.8, -618.20, -604.53], [1573.7, -617.77, -604.43], [1598.7, -616.95, -604.76], [1623.6, -615.45, -605.07],
    ] },
    // OSM 458500953
    Island { roads: [8, 7], from: [0., 0.], way: [0., 1.], rows: &[
        [1078.9, -642.07, -634.42], [1103.7, -645.62, -634.06], [1128.5, -645.48, -633.78], [1153.2, -645.28, -633.50], [1178.0, -645.10, -633.22],
        [1202.8, -644.96, -632.94], [1227.6, -644.83, -632.66], [1252.4, -644.69, -632.48], [1277.2, -644.55, -632.20], [1301.9, -644.32, -631.92],
        [1326.7, -644.17, -631.64], [1351.5, -644.03, -631.36], [1376.3, -643.77, -631.19], [1401.1, -643.40, -631.05], [1425.8, -643.02, -630.90],
        [1450.6, -642.70, -630.66], [1475.4, -642.35, -630.52], [1500.2, -641.97, -630.38], [1525.0, -641.61, -630.09], [1549.8, -641.25, -629.65],
        [1574.5, -640.86, -629.21], [1599.3, -640.54, -628.77], [1624.1, -640.96, -628.33],
    ] },
    // OSM 458500954
    Island { roads: [10, 9], from: [0., 0.], way: [0., 1.], rows: &[
        [1080.0, -660.88, -654.10], [1104.8, -661.80, -653.92], [1129.7, -661.68, -653.64], [1154.5, -661.54, -653.30], [1179.3, -661.50, -652.99],
        [1204.1, -661.36, -652.71], [1229.0, -661.22, -652.43], [1253.8, -661.18, -652.16], [1278.6, -661.04, -651.88], [1303.4, -660.90, -651.60],
        [1328.3, -660.80, -651.22], [1353.1, -660.72, -650.94], [1377.9, -660.48, -650.66], [1402.8, -660.28, -650.38], [1427.6, -660.09, -650.10],
        [1452.4, -659.85, -649.81], [1477.2, -659.62, -649.53], [1502.1, -659.37, -649.25], [1526.9, -659.22, -648.94], [1551.7, -659.06, -648.62],
        [1576.5, -658.89, -648.19], [1601.4, -658.73, -648.00], [1626.2, -658.72, -648.48],
    ] },
    // OSM 458500950
    Island { roads: [12, 11], from: [0., 0.], way: [0., 1.], rows: &[
        [1103.3, -675.55, -671.10], [1128.1, -678.15, -670.81], [1152.9, -678.88, -670.61], [1177.7, -678.70, -670.32], [1202.5, -678.46, -670.03],
        [1227.3, -678.33, -669.77], [1252.2, -678.09, -669.54], [1277.0, -677.90, -669.25], [1301.8, -677.71, -668.95], [1326.6, -677.54, -668.68],
        [1351.4, -677.33, -668.47], [1376.2, -677.18, -668.19], [1401.0, -676.95, -668.00], [1425.8, -676.81, -667.81], [1450.6, -676.67, -667.63],
        [1475.4, -676.53, -667.42], [1500.3, -676.29, -667.18], [1525.1, -676.15, -666.97], [1549.9, -675.98, -666.66], [1574.7, -675.73, -666.42],
        [1599.5, -675.65, -666.13], [1624.3, -675.95, -665.82],
    ] },
    // OSM 458500955
    Island { roads: [14, 13], from: [0., 0.], way: [0., 1.], rows: &[
        [1102.5, -699.10, -688.20], [1127.4, -698.64, -688.05], [1152.3, -698.05, -687.81], [1177.2, -697.56, -687.66], [1202.0, -696.97, -687.51],
        [1226.9, -696.41, -687.27], [1251.8, -695.89, -687.12], [1276.7, -695.30, -686.87], [1301.6, -694.78, -686.73], [1326.5, -694.22, -686.48],
        [1351.4, -693.63, -686.33], [1376.2, -693.49, -685.87], [1401.1, -693.40, -685.30], [1426.0, -693.40, -684.74], [1450.9, -693.30, -684.28],
        [1475.8, -693.23, -683.72], [1500.7, -693.19, -683.16], [1525.6, -693.10, -682.68], [1550.4, -693.00, -682.46], [1575.3, -692.98, -682.22],
        [1600.2, -692.48, -682.05], [1625.1, -691.65, -681.89],
    ] },
    // OSM 458512502, 1106310338: 1호선 급행의 높은 승강장
    Island { roads: [2, 1], from: [0., 0.], way: [0., 1.], rows: &[
        [1346.0, -571.23, -564.15], [1369.9, -570.93, -563.93], [1393.8, -570.56, -563.68], [1417.8, -570.27, -563.48], [1441.7, -569.93, -563.28],
        [1465.6, -569.60, -563.03], [1489.6, -569.21, -562.83], [1513.5, -568.92, -562.56], [1537.4, -568.52, -562.30],
    ] },
];
#[rustfmt::skip]
static HAENGSIN: [Island; 1] = [
    // OSM 407869051
    Island { roads: [0,0], from: [-12687.3, -5051.4], way: [0.99997, -0.00744], rows: &[
        [0.6, -4.30, 2.07], [25.8, -5.00, 2.42], [37.0, -3.72, 2.53], [51.1, -3.34, 2.67], [76.3, -2.66, 3.02], [101.5, -2.51, 3.27],
        [126.8, -2.37, 3.69], [152.0, -2.33, 4.13], [177.3, -2.19, 4.54], [202.5, -2.08, 4.78], [227.7, -1.90, 5.06],
        [253.0, -1.75, 5.37], [278.2, -1.63, 5.61], [303.4, -1.41, 5.85], [328.7, -1.22, 6.09], [353.9, -1.05, 6.39],
        [379.1, -0.86, 6.67], [404.4, -0.65, 6.92], [429.6, -0.45, 7.16],
    ] },
];
#[rustfmt::skip]
static SANGBONG: [Island; 1] = [
    // OSM 634884001
    Island { roads: [0,0], from: [9951.0, -3634.1], way: [-0.90139, 0.43302], rows: &[
        [0.6, -7.56, 1.05], [25.8, -7.59, 1.20], [50.9, -7.65, 1.30], [76.1, -8.07, 0.95], [101.3, -8.34, 0.65],
        [126.4, -8.24, 0.68], [151.6, -8.16, 0.69], [176.8, -8.11, 0.50], [202.0, -8.36, 0.32], [227.1, -8.54, 0.15],
        [252.3, -8.37, 0.18], [277.5, -8.54, 0.13], [302.6, -8.60, 0.12], [327.8, -8.36, -0.03], [353.0, -8.56, -0.10],
    ] },
];
#[rustfmt::skip]
static ANYANG: [Island; 2] = [
    // OSM 624436706. 1호선 선로의 둑과 옆 본선 사이의 낮은 땅에 선다. 둑의 울타리는 way.rs가 비운다.
    // 2번은 동쪽 면, 가운데의 상행 급행선(OSM 481148294)이다.
    Island { roads: [2,0], from: [-4923.4, 18170.4], way: [-0.54357, -0.83936], rows: &[
        [0.6, -0.42, 4.98], [26.2, -0.47, 4.83], [51.9, -0.50, 4.65], [77.5, -0.61, 4.56], [103.1, -0.69, 4.39],
        [128.7, -0.69, 4.23], [154.4, -0.78, 4.14], [180.0, -0.88, 3.98], [205.6, -0.98, 3.81],
    ] },
    // OSM 624436707. 3번은 서쪽 면, 가운데의 하행 급행선(OSM 476901958)이다.
    Island { roads: [0,3], from: [-4909.7, 18165.7], way: [-0.56429, -0.82558], rows: &[
        [0.6, 0.15, 6.68], [24.7, -0.38, 5.99], [48.8, -0.97, 5.29], [72.9, -1.51, 4.64], [97.0, -2.05, 3.96],
        [121.1, -2.65, 3.25], [145.2, -3.17, 2.59], [169.3, -3.76, 1.92], [193.4, -4.31, 1.21], [217.6, -4.85, 0.54],
    ] },
];
#[rustfmt::skip]
static JIJE: [Island; 2] = [
    // OSM 817199333. 선로는 서쪽 면에만 있다(OSM 817199344).
    Island { roads: [1,0], from: [8123.4, 60675.6], way: [0.10078, 0.99491], rows: &[
        [0.6, -0.05, 8.51], [26.3, -0.54, 7.98], [51.9, -1.07, 7.45], [77.6, -1.55, 6.92], [103.2, -2.01, 6.39],
        [128.9, -2.50, 5.85], [154.6, -3.03, 5.32], [180.2, -3.53, 4.79], [205.9, -4.03, 4.26], [231.6, -4.49, 3.73],
        [257.2, -5.05, 3.20], [282.9, -5.51, 2.67], [308.5, -5.99, 2.14], [334.2, -6.50, 1.61], [359.9, -6.98, 1.07],
        [385.5, -7.52, 0.54], [411.2, -7.93, 0.01],
    ] },
    // OSM 817199334. 두 면에 다 옆 선로가 있어 2번이 어느 쪽인지 모른다.
    Island { roads: [2,2], from: [8102.4, 60676.7], way: [0.05864, 0.99828], rows: &[
        [0.6, -9.62, 0.16], [26.2, -9.04, 0.71], [51.8, -8.37, 1.40], [77.4, -7.79, 2.00], [103.1, -7.12, 2.65],
        [128.7, -6.53, 3.28], [154.3, -5.86, 3.88], [179.9, -5.27, 4.57], [205.5, -4.61, 5.17], [231.1, -4.01, 5.79],
        [256.7, -3.35, 6.44], [282.3, -2.74, 7.05], [308.0, -2.10, 7.74], [333.6, -1.48, 8.33], [359.2, -0.85, 8.93],
        [384.8, -0.22, 9.58], [410.4, 0.41, 10.22],
    ] },
];
// 양평과 용문의 가운데 두 섬. 전철은 바깥의 두 섬에 선다(split_side.rs). 길이는 OSM의 것이고, 가장자리는
// 앱이 그리는 본선과 승강장 선로(gyeongui-through.txt), 5·6번과 4번의 바깥은 지도의 옆 선로에서 1.7 m이다.
#[rustfmt::skip]
static YANGPYEONG: [Island; 2] = [
    // OSM 623678610, 623678611
    Island { roads: [4, 3], from: [45337.8, 7952.4], way: [0.53320, 0.84599], rows: &[
        [0.1, -8.18, -1.71], [27.1, -8.28, -1.37], [54.0, -8.39, -1.18], [81.0, -8.47, -1.30], [108.0, -8.58, -1.51], [135.0, -8.71, -1.61],
        [162.0, -8.77, -1.70],
    ] },
    // OSM 623678612, 623678613
    Island { roads: [6, 5], from: [45337.8, 7952.4], way: [0.53320, 0.84599], rows: &[
        [0.2, -22.70, -15.64], [27.2, -22.37, -15.72], [54.0, -21.99, -15.82], [80.8, -21.62, -15.92], [108.0, -21.57, -16.01], [134.9, -21.65, -16.11],
        [162.0, -21.79, -16.20],
    ] },
];
#[rustfmt::skip]
static YONGMUN: [Island; 2] = [
    // 선로 여섯이 남쪽으로 가며 1번부터 6번이다. 전철이 서는 1·2번과 5·6번을 빼면 3번과 4번은 가운데의
    // 두 본선(OSM 404234839, 398955582)이다.
    // OSM 623678710
    Island { roads: [3, 0], from: [54319.1, 9394.6], way: [0.86886, -0.49505], rows: &[
        [0.0, -6.84, -1.70], [24.9, -6.94, -1.61], [49.9, -7.04, -1.48], [74.8, -7.16, -1.40], [99.7, -7.24, -1.33], [124.6, -7.42, -1.23],
        [149.5, -7.54, -1.15], [174.4, -7.66, -1.08], [199.3, -7.75, -1.20], [224.2, -7.88, -1.32], [249.2, -8.04, -1.45], [274.1, -8.15, -1.57],
        [299.0, -8.29, -1.70],
    ] },
    // OSM 623678707
    Island { roads: [0, 4], from: [54319.1, 9394.6], way: [0.86886, -0.49505], rows: &[
        [0.1, -22.53, -15.56], [25.0, -22.59, -15.47], [50.0, -22.70, -15.41], [75.1, -22.87, -15.42], [99.9, -23.01, -15.37], [124.5, -23.21, -15.42],
        [149.4, -23.35, -15.40], [174.4, -23.48, -15.45], [199.3, -23.72, -15.57], [224.2, -23.88, -15.70], [249.1, -24.11, -15.82], [274.0, -24.42, -15.95],
        [298.9, -24.62, -16.08],
    ] },
];
/// 역마다 이름과 섬. 역사 밑에 드는 것은 서울역뿐이다.
static SITES: [(&str, &str, &[Island]); 7] = [
    ("서울", "Seoul", &SEOUL),
    ("행신", "Haengsin", &HAENGSIN),
    ("상봉", "Sangbong", &SANGBONG),
    ("안양", "Anyang", &ANYANG),
    ("평택지제", "Pyeongtaek Jije", &JIJE),
    ("양평", "Yangpyeong", &YANGPYEONG),
    ("용문", "Yongmun", &YONGMUN),
];
/// 열차가 서지 않아 막아 둔 면. 안양의 낮은 섬은 완행 쪽 가장자리에 노란 띠가 없고 울타리 기둥이 서 있다
/// (31694, 31695). 사진에는 한 섬만 보이고, 다른 섬도 같다고 본 것은 추정이다. 다른 역의 0은 모르는 면이라 그대로 둔다.
fn closed(english: &str, i: &Island) -> [bool; 2] {
    i.roads.map(|n| english == "Anyang" && n == 0)
}
/// 레일 위의 높이.
const FLOOR: f64 = 0.55;
/// 1호선 급행이 서는 서울역 1번과 2번의 높이.
const HIGH: f64 = 1.1;
/// 가장자리에서 선로 가운데까지.
const RIM: f64 = 1.7;
/// 역사가 덮는 범위: 북쪽 끝, 남쪽 끝.
const HALL: [f64; 2] = [1091., 1515.];
/// 역사의 옆면: 북쪽 끝, 남쪽 끝, 서쪽, 동쪽. 동쪽은 구역사와 광장을 비키고, 덮인 선로가 끝나는
/// 곳에서 다시 좁아진다. 1번과 2번은 역사 밖이다.
const SIDES: [[f64; 4]; 3] = [
    [1091., 1250., -707., -589.],
    [1250., 1345., -706., -553.],
    [1345., 1515., -706., -578.],
];
fn side(z: f64) -> [f64; 4] {
    SIDES.into_iter().find(|s| z < s[1]).unwrap_or(SIDES[2])
}
/// 역사 밑면과 바닥의 높이(레일 위).
const SOFFIT: f64 = 7.2;
const DECK: f64 = 8.3;
/// 계단의 아래 끝과 올라가는 쪽(남쪽이 +). 모든 섬이 같다.
const STAIRS: [[f64; 2]; 2] = [[1240., 1.], [1446., -1.]];
const RUN: f64 = 14.4;
const STAIR_WIDTH: f64 = 3.2;
/// 기둥 사이.
const PITCH: f64 = 12.;
/// 양평과 용문의 기둥 사이, 그리고 두 끝에서 지붕이 없는 길이. 28750과 53659에서 어림했다.
const NEAR_PITCH: f64 = 9.;
const BARE: f64 = 20.;
/// 그 두 역의 색: 휜 보와 둥근 기둥, 골판 밑면.
const CREAM: u32 = 0xcfc9b8;
const DECK_GREY: u32 = 0x9a9590;

impl Island {
    fn height(&self) -> f64 {
        if self.roads == [2, 1] { HIGH } else { FLOOR }
    }
    /// 역사 밑인가.
    fn covered(&self, z: f64) -> bool {
        z > HALL[0] && z < HALL[1] && self.middle(z) < side(z)[3]
    }
    fn ends(&self) -> [f64; 2] {
        [self.rows[0][0], self.rows[self.rows.len() - 1][0]]
    }
    /// 두 가장자리의 x.
    fn edges(&self, z: f64) -> [f64; 2] {
        let j = self
            .rows
            .iter()
            .position(|r| r[0] >= z)
            .unwrap_or(self.rows.len() - 1)
            .max(1);
        let ([u, a, b], [v, p, q]) = (self.rows[j - 1], self.rows[j]);
        let t = ((z - u) / (v - u)).clamp(0., 1.);
        [mix(a, p, t), mix(b, q, t)]
    }
    fn middle(&self, z: f64) -> f64 {
        let [l, r] = self.edges(z);
        (l + r) / 2.
    }
    /// 지도의 자리.
    fn map(&self, x: f64, s: f64) -> [f64; 2] {
        let ([a, b], [u, v]) = (self.from, self.way);
        [a + u * s + v * x, b + v * s - u * x]
    }
    /// 이 섬을 가르는 자리: 줄과 역사의 끝.
    fn cuts(&self, hall: bool) -> Vec<f64> {
        let [a, z] = self.ends();
        let mut out: Vec<f64> = self
            .rows
            .iter()
            .map(|r| r[0])
            .chain(HALL.into_iter().filter(|_| hall))
            .filter(|v| (a..=z).contains(v))
            .collect();
        out.sort_by(f64::total_cmp);
        out.dedup_by(|a, b| *a - *b < 0.5);
        out
    }
}
/// 승강장이 이 자리를 `room`까지 차지하는가. 전차선 기둥과 나무가 서지 않는다.
pub fn on_mainline_island(x: f64, z: f64, room: f64) -> bool {
    SITES.iter().flat_map(|s| s.2).any(|i| {
        let ([a, b], [u, v]) = (i.from, i.way);
        let (dx, dz) = (x - a, z - b);
        let (s, x) = (dx * u + dz * v, dx * v - dz * u);
        let [a, q] = i.ends();
        if s < a - room || s > q + room {
            return false;
        }
        let [l, r] = i.edges(s);
        x > l - room && x < r + room
    })
}
/// 서울역의 1번과 2번, 1호선 급행의 섬 위인가.
pub fn on_express_island(x: f64, z: f64) -> bool {
    SEOUL.iter().filter(|i| i.roads == [2, 1]).any(|i| {
        let ([a, q], [l, r]) = (i.ends(), i.edges(z));
        z >= a && z <= q && x > l && x < r
    })
}
/// 이 섬들의 면에 붙은 선로의 자리인가. 본선과 4.1 m까지 가까운 것도 있다(상봉, OSM 634883989).
pub fn at_mainline_face(x: f64, z: f64) -> bool {
    on_mainline_island(x, z, 2.6) && !on_mainline_island(x, z, 0.9)
}
/// 양평과 용문의 낮은 섬이 놓인 두 선로 사이인가. 섬은 승강장보다 짧아, 두 끝 너머도 `beyond`까지는 같은 틈이다.
/// 이 섬들에는 밑으로 내려가는 계단이 없다.
pub fn beside_low_island(x: f64, z: f64, beyond: f64) -> bool {
    YANGPYEONG.iter().chain(&YONGMUN).any(|i| {
        let ([a, b], [u, v]) = (i.from, i.way);
        let (dx, dz) = (x - a, z - b);
        let (s, x) = (dx * u + dz * v, dx * v - dz * u);
        let [a, q] = i.ends();
        let [l, r] = i.edges(s);
        s > a - beyond && s < q + beyond && x > l && x < r
    })
}
/// 계단이 올라가는 구멍: 두 끝의 z. 머리 위가 2.3 m보다 낮아지는 곳부터 위의 바닥까지.
fn well([foot, way]: [f64; 2]) -> [f64; 2] {
    let rise = DECK - FLOOR;
    let from = foot + way * RUN * (SOFFIT - 2.3 - FLOOR) / rise;
    let to = foot + way * (RUN + 1.6);
    [js::min(from, to), js::max(from, to)]
}

struct Draw<'a> {
    b: &'a Batch,
    tile: (i32, i32),
    /// 섬의 거리와 옆 자리를 지도로 옮긴다.
    from: [f64; 2],
    way: [f64; 2],
    /// 가까운 선로의 레일 높이.
    rail: &'a dyn Fn(f64, f64) -> f64,
}
impl Draw<'_> {
    /// 옆 자리, 높이, 거리.
    fn at(&self, x: f64, y: f64, s: f64) -> Vector3 {
        let ([a, b], [u, v]) = (self.from, self.way);
        v3(a + u * s + v * x, y, b + v * s - u * x)
    }
    fn yaw(&self) -> f64 {
        js::atan2(self.way[0], self.way[1])
    }
    fn mine(&self, x: f64, s: f64) -> bool {
        let Vector3 { x, z, .. } = self.at(x, 0., s);
        (js::floor(x / 250.) as i32, js::floor(z / 250.) as i32) == self.tile
    }
    /// 위를 보는 면. `u`에서 `v`로 가며 왼쪽 끝이 앞에 온다.
    fn up(&self, key: Mat, [a, b]: [Vector3; 2], [c, d]: [Vector3; 2], color: u32, tile: f64) {
        self.b.quad(key, a, c, d, b, color, tile);
    }
    fn down(&self, key: Mat, [a, b]: [Vector3; 2], [c, d]: [Vector3; 2], color: u32, tile: f64) {
        self.b.quad(key, a, b, d, c, color, tile);
    }
    /// 두 점을 잇는 각진 막대. 점은 막대의 가운데이다.
    fn bar(&self, key: Mat, a: Vector3, z: Vector3, w: f64, h: f64, color: u32) {
        let mut dir = *z.clone().sub(a);
        let long = dir.length();
        if long < 0.001 {
            return;
        }
        dir.normalize();
        let flat = js::hypot(&[dir.x, dir.z]);
        let side = if flat < 0.001 {
            v3(1., 0., 0.)
        } else {
            v3(dir.z / flat, 0., -dir.x / flat)
        };
        let up = *v3(0., 0., 0.).cross_vectors(dir, side);
        let turn = *Quaternion::default()
            .set_from_rotation_matrix(*Matrix4::new().make_basis(side, up, dir));
        let middle = *a.clone().add(z).multiply_scalar(0.5);
        self.b.add(
            &UNITS.unit_box,
            key,
            Matrix4::new().compose(middle, turn, v3(w, h, long)),
            color,
        );
    }
    fn block(&self, key: Mat, [x, y, z]: [f64; 3], [w, h, l]: [f64; 3], color: u32) {
        let p = self.at(x, y, z);
        self.b.block(key, p.x, p.y, p.z, w, h, l, color, self.yaw());
    }
    /// 세로로 선 판. `yaw`가 0이면 남쪽을 본다.
    fn plate(&self, key: Mat, [x, y, z]: [f64; 3], w: f64, h: f64, yaw: f64) {
        let turn = *Quaternion::default().set_from_euler(Euler::ordered(
            0.,
            yaw + self.yaw(),
            0.,
            Order::YXZ,
        ));
        self.b.add(
            &UNITS.plane,
            key,
            Matrix4::new().compose(self.at(x, y, z), turn, v3(w, h, 1.)),
            WHITE,
        );
    }
    /// 섬의 바닥 높이. 두 옆 선로 가운데 높은 쪽을 따른다.
    fn floor(&self, i: &Island, z: f64) -> f64 {
        let [l, r] = i.edges(z);
        let rail = |x: f64| {
            let p = self.at(x, 0., z);
            (self.rail)(p.x, p.z)
        };
        js::max(rail(l - RIM), rail(r + RIM)) + i.height()
    }
}

/// 막아 둔 면의 울타리: 가는 기둥과 두 줄. 기둥 사이와 높이, 줄의 수는 사진에서 어림했다.
fn edge_fence(d: &Draw, i: &Island, [p, q]: [f64; 2], side: usize) {
    const TALL: f64 = 1.25;
    let ([a, b], [f, g]) = ([p, q].map(|z| i.edges(z)[side]), [p, q].map(|z| d.floor(i, z)));
    let inside = if side == 0 { 0.2 } else { -0.2 };
    let at = |t: f64, h: f64| d.at(mix(a, b, t) + inside, mix(f, g, t) + h, mix(p, q, t));
    let n = js::ceil((q - p) / 2.6);
    for k in js::range(0., n) {
        let t = (k + 0.5) / n;
        d.bar(Mat::STEEL, at(t, 0.), at(t, TALL), 0.05, 0.05, 0xb4b9bb);
    }
    for h in [0.65, TALL - 0.05] {
        d.bar(Mat::STEEL, at(0., h), at(1., h), 0.016, 0.016, 0xb4b9bb);
    }
}
/// `shut`는 막아 둔 면이다. 거기에는 노란 띠를 놓지 않는다.
fn slab(d: &Draw, i: &Island, [p, q]: [f64; 2], blocks: bool, tone: u32, shut: [bool; 2]) {
    let ([l, r], [m, n]) = (i.edges(p), i.edges(q));
    let (f, g) = (d.floor(i, p), d.floor(i, q));
    // 가장자리에서 안쪽으로 `t`만큼, 바닥에서 `h`만큼.
    let west = |t: f64, h: f64| [d.at(l + t, f + h, p), d.at(m + t, g + h, q)];
    let east = |t: f64, h: f64| [d.at(r - t, f + h, p), d.at(n - t, g + h, q)];
    let lay = |key: Mat, a: [Vector3; 2], b: [Vector3; 2], color: u32, tile: f64| {
        d.up(key, [a[0], b[0]], [a[1], b[1]], color, tile)
    };
    if blocks {
        lay(BLOCK_PAVING, west(0.5, 0.), east(0.5, 0.), 0xd8d6d0, 1.6);
    } else {
        lay(OPEN_PAVING, west(0.5, 0.), east(0.5, 0.), tone, 2.1);
    }
    lay(Mat::CEMENT, west(0., 0.), west(0.5, 0.), 0xb3b0a8, 2.);
    lay(Mat::CEMENT, east(0.5, 0.), east(0., 0.), 0xb3b0a8, 2.);
    // 양평에서는 점자 띠가 갓돌에 바로 붙는다(53659).
    let (near, paint) = if blocks { (0.5, 0xd9a05c) } else { (0.8, 0xf0c060) };
    if !shut[0] {
        lay(Mat::BUMPS, west(near, 0.012), west(near + 0.3, 0.012), paint, 0.3);
    }
    if !shut[1] {
        lay(Mat::BUMPS, east(near + 0.3, 0.012), east(near, 0.012), paint, 0.3);
    }
    // 옆면: 갓돌과 그 밑의 어두운 벽.
    for (a, s) in [(l, m), (r, n)].into_iter().zip([1., -1.]) {
        let at = |o: f64, h: f64| [d.at(a.0 + s * o, f + h, p), d.at(a.1 + s * o, g + h, q)];
        let ([a, b], [c, e]) = (at(0.09, -0.1), at(0.16, -0.95));
        d.bar(Mat::CEMENT, a, b, 0.18, 0.195, 0xaaa79f);
        d.bar(Mat::CEMENT, c, e, 0.2, 1.5, if blocks { 0x9b978d } else { 0x5c5b57 });
    }
}
fn end_wall(d: &Draw, i: &Island, z: f64) {
    let ([l, r], f) = (i.edges(z), d.floor(i, z));
    d.block(
        Mat::CEMENT,
        // 옆의 땅이 레일보다 1.6 m 낮은 곳(안양)에서도 밑이 뜨지 않는다.
        [(l + r) / 2., f - 1.21, z],
        [r - l - 0.1, 2.4, 0.16],
        0x8f8d87,
    );
    let wide = r - l - 1.;
    for y in [0.6, 1.1] {
        d.block(
            Mat::STEEL,
            [(l + r) / 2., f + y, z],
            [wide, 0.05, 0.05],
            0xb4b9bb,
        );
    }
    let n = js::ceil(wide / 1.5);
    for k in js::range_to(0., n) {
        d.block(
            Mat::STEEL,
            [l + 0.5 + wide * k / n, f + 0.55, z],
            [0.05, 1.1, 0.05],
            0xb4b9bb,
        );
    }
}
/// 역사 밖의 지붕: 가운데 기둥에서 두 팔이 올라가고, 밑면이 초록이다(19185).
fn canopy(d: &Draw, i: &Island, [p, q]: [f64; 2]) {
    const MID: f64 = 3.9;
    const EDGE: f64 = 4.4;
    let line = |z: f64| {
        let ([l, r], f) = (i.edges(z), d.floor(i, z));
        let m = (l + r) / 2.;
        [
            d.at(l + 0.35, f + EDGE, z),
            d.at(m, f + MID, z),
            d.at(r - 0.35, f + EDGE, z),
        ]
    };
    let lift = |v: Vector3, h: f64| v3(v.x, v.y + h, v.z);
    let (u, v) = (line(p), line(q));
    for k in [0, 1] {
        d.down(ROOF_DECK, [u[k], u[k + 1]], [v[k], v[k + 1]], 0x4d8a6e, 0.8);
        d.up(
            Mat::BASE,
            [lift(u[k], 0.12), lift(u[k + 1], 0.12)],
            [lift(v[k], 0.12), lift(v[k + 1], 0.12)],
            0x9a9d9c,
            1.,
        );
    }
    for k in [0, 2] {
        d.bar(
            Mat::PAINT,
            lift(u[k], 0.02),
            lift(v[k], 0.02),
            0.1,
            0.36,
            0x8e9190,
        );
        let tube = |v: [Vector3; 3]| {
            let mut p = v[k];
            lift(*p.lerp(v[1], 0.36), -0.12)
        };
        d.bar(Mat::LAMP, tube(u), tube(v), 0.09, 0.05, 0xdce8f9);
    }
}
fn canopy_post(d: &Draw, i: &Island, z: f64) {
    let ([l, r], f) = (i.edges(z), d.floor(i, z));
    let m = (l + r) / 2.;
    d.block(Mat::PAINT, [m, f + 1.95, z], [0.38, 3.9, 0.38], 0x8b8e8d);
    for x in [l + 0.6, r - 0.6] {
        d.bar(
            Mat::PAINT,
            d.at(m, f + 3.35, z),
            d.at(x, f + 4.24, z),
            0.2,
            0.24,
            0x8b8e8d,
        );
    }
}
/// 양평과 용문의 지붕: 가운데의 낮은 보에서 양쪽 처마로 볼록하게 올라가는 회색 골판(53660, 위에서 본 25296).
/// 높이는 추정이다. `t`는 가운데 0에서 처마 1까지이다.
fn vault(t: f64) -> f64 {
    3.95 + 0.7 * (1. - (1. - t) * (1. - t))
}
const VAULT_PARTS: f64 = 5.;
fn vaults(d: &Draw, i: &Island, [p, q]: [f64; 2]) {
    let at = |s: f64, t: f64, h: f64, z: f64| {
        let ([l, r], f) = (i.edges(z), d.floor(i, z));
        let m = (l + r) / 2.;
        d.at(mix(m, if s < 0. { l + 0.3 } else { r - 0.3 }, t), f + vault(t) + h, z)
    };
    for s in [-1., 1.] {
        for k in js::range(0., VAULT_PARTS) {
            let (t, u) = (k / VAULT_PARTS, (k + 1.) / VAULT_PARTS);
            // 왼쪽 끝이 먼저 온다.
            let [t, u] = if s < 0. { [u, t] } else { [t, u] };
            let row = |h: f64, z: f64| [at(s, t, h, z), at(s, u, h, z)];
            d.down(ROOF_DECK, row(0., p), row(0., q), DECK_GREY, 0.8);
            d.up(Mat::BASE, row(0.1, p), row(0.1, q), 0xb4b8ba, 1.);
        }
        let run = |key: Mat, t: f64, h: f64, wide: f64, tall: f64, color: u32| {
            d.bar(key, at(s, t, h, p), at(s, t, h, q), wide, tall, color)
        };
        run(Mat::PAINT, 1., 0.02, 0.1, 0.34, 0xc3c6c6);
        run(Mat::PAINT, 0.36, -0.05, 0.06, 0.1, CREAM);
        run(Mat::PAINT, 0.72, -0.05, 0.06, 0.1, CREAM);
        run(CANOPY_LAMP, 0.55, -0.16, 0.09, 0.05, 0xffffff);
    }
    d.bar(Mat::PAINT, at(1., 0., -0.16, p), at(1., 0., -0.16, q), 0.3, 0.3, CREAM);
}
/// 휜 보 한 쌍. `post`이면 그 밑에 둥근 기둥이 선다.
fn vault_rib(d: &Draw, i: &Island, z: f64, post: bool) {
    let ([l, r], f) = (i.edges(z), d.floor(i, z));
    let m = (l + r) / 2.;
    for end in [l + 0.45, r - 0.45] {
        for k in js::range(0., VAULT_PARTS) {
            let at = |t: f64| d.at(mix(m, end, t), f + vault(t) - 0.17, z);
            d.bar(Mat::PAINT, at(k / VAULT_PARTS), at((k + 1.) / VAULT_PARTS), 0.14, 0.22, CREAM);
        }
    }
    if post {
        let at = |y: f64, r: f64, h: f64, key: Mat, color: u32| {
            let p = d.at(m, y, z);
            d.b.solid(&UNITS.pillar, key, p.x, p.y, p.z, 2. * r, h, 2. * r, color, 0.);
        };
        at(f + 1.9, 0.19, 3.8, Mat::PAINT, 0xe2ddd0);
        at(f + 0.09, 0.2, 0.18, Mat::BASE, 0x2a2b2c);
    }
}
/// 콘크리트 두 받침에 얹은 나무 의자(53825, 28750).
fn timber_bench(d: &Draw, i: &Island, z: f64) {
    let (x, f) = (i.middle(z), d.floor(i, z));
    d.block(Mat::PAINT, [x, f + 0.42, z], [0.44, 0.08, 1.8], 0xb07a45);
    for o in [-0.62, 0.62] {
        d.block(Mat::CEMENT, [x, f + 0.19, z + o], [0.36, 0.38, 0.22], 0x9a9993);
    }
}
/// 역사 밑의 굵은 은색 기둥(19680).
fn hall_post(d: &Draw, i: &Island, z: f64, top: f64) {
    let (x, f) = (i.middle(z), d.floor(i, z));
    let post = |y: f64, r: f64, h: f64, color: u32| {
        let p = d.at(x, y, z);
        d.b.solid(
            &UNITS.pillar,
            Mat::BASE,
            p.x,
            p.y,
            p.z,
            2. * r,
            h,
            2. * r,
            color,
            0.,
        )
    };
    post((f + top) / 2., 0.5, top - f, 0xa9adb0);
    post(f + 0.06, 0.56, 0.12, 0x55585a);
}
fn brace(d: &Draw, i: &Island, [p, q]: [f64; 2], top: f64) {
    let at = |z: f64, y: f64| d.at(i.middle(z), y, z);
    let low = js::max(d.floor(i, p), d.floor(i, q)) + 2.6;
    d.bar(
        Mat::BASE,
        at(p + 0.4, low),
        at(q - 0.4, top - 0.3),
        0.34,
        0.34,
        0xb4b8ba,
    );
    d.bar(
        Mat::BASE,
        at(p + 0.4, top - 0.3),
        at(q - 0.4, low),
        0.33,
        0.33,
        0xb4b8ba,
    );
}
/// 앞의 번호와 이름. 글은 우리가 쓴 것이다.
fn board(p: &Pen, name: &str, english: &str, [left, right]: [u32; 2]) {
    p.set_fill_style(css("#1d4f9c"));
    p.fill_rect(0., 0., 768., 192.);
    p.set_fill_style(css("#ffffff"));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    let text = |s: &str, x: f64, y: f64, size: f64, wide: f64| {
        p.set_font(Font::new(station_font(true, s), 700, size));
        p.fill_text(s, x, y, Some(wide));
    };
    for (n, x) in [(left, 96.), (right, 672.)] {
        if n > 0 {
            text(&n.to_string(), x, 98., 130., 150.);
        }
    }
    text(name, 384., 76., 84., 380.);
    text(english, 384., 148., 40., 380.);
}
/// 판에 적는 차례. `s`가 +이면 거리가 줄어드는 쪽을 보는 사람이 읽고, 왼쪽 선로가 왼쪽에 온다. 돌아서면 뒤집힌다.
/// 면을 모르는 번호는 어느 쪽에서나 앞에 적는다.
fn as_read([l, r]: [u32; 2], s: f64) -> [u32; 2] {
    if l == r {
        [l, 0]
    } else if s > 0. {
        [l, r]
    } else {
        [r, l]
    }
}
fn hanging_board(d: &Draw, (name, english): (&str, &str), i: &Island, z: f64, top: f64) {
    let (x, f) = (i.middle(z), d.floor(i, z));
    let y = f + 2.95;
    d.block(Mat::PAINT, [x, y, z], [2.88, 0.74, 0.1], 0x16386e);
    for s in [-1., 1.] {
        d.block(
            Mat::STEEL,
            [x + s * 1.2, (y + 0.37 + top) / 2., z],
            [0.04, top - y - 0.37, 0.04],
            0xb4b9bb,
        );
        let roads = as_read(i.roads, s);
        let sheet = format!("{english} mainline board {} {}", roads[0], roads[1]);
        let key = sign(d.b, &sheet, 768., 192., 0.8, |p| {
            board(p, name, english, roads)
        });
        d.plate(
            key,
            [x, y, z + s * 0.07],
            2.8,
            0.7,
            if s > 0. { 0. } else { PI },
        );
    }
}
fn stair(d: &Draw, i: &Island, [foot, way]: [f64; 2], base: f64) {
    let head = foot + way * RUN;
    let x = i.middle((foot + head) / 2.);
    let f = d.floor(i, foot);
    let rise = base + DECK - f;
    let steps = seoul_hall::step_count(rise) as f64;
    let (tread, riser) = (RUN / steps, rise / steps);
    let half = STAIR_WIDTH / 2.;
    for k in js::range(0., steps) {
        let (z, y) = (foot + way * (k + 0.5) * tread, f + (k + 1.) * riser);
        d.block(
            OPEN_PAVING,
            [x, y - riser / 2., z],
            [STAIR_WIDTH, riser, tread + 0.02],
            0xc9c8c4,
        );
        d.block(
            Mat::PAINT,
            [x, y + 0.003, z - way * (tread / 2. - 0.03)],
            [STAIR_WIDTH, 0.006, 0.05],
            0xd8b23c,
        );
    }
    let at = |s: f64, z: f64, y: f64| d.at(x + s * (half + 0.08), y, z);
    let (low, high) = (f, f + rise);
    // 계단의 밑판과 양쪽 난간.
    d.bar(
        Mat::CEMENT,
        d.at(x, low - 0.3, foot + way * 0.4),
        d.at(x, high - 0.3, head + way * 0.4),
        STAIR_WIDTH,
        0.24,
        0xa09e97,
    );
    for s in [-1., 1.] {
        d.bar(
            Mat::BASE,
            at(s, foot, low + 0.35),
            at(s, head, high + 0.35),
            0.14,
            0.9,
            0xc9ccca,
        );
        d.bar(
            Mat::STEEL,
            at(s, foot, low + 1.),
            at(s, head, high + 1.),
            0.07,
            0.07,
            0xc3c8ca,
        );
        d.block(
            Mat::STEEL,
            [x + s * (half + 0.08), low + 0.5, foot],
            [0.07, 1., 0.07],
            0xc3c8ca,
        );
    }
    // 위의 바닥. 구멍 둘레의 유리 난간은 seoul_hall이 그린다.
    d.block(
        OPEN_PAVING,
        [x, high - 0.05, head + way * 0.8],
        [STAIR_WIDTH, 0.1, 1.6],
        0xc9c8c4,
    );
}
/// 역사: 바닥과 밑면, 벽, 지붕, 천장의 등, 계단 구멍의 난간.
fn hall(d: &Draw, base: &dyn Fn(f64) -> f64) {
    seoul_hall::Plan {
        sides: SIDES,
        islands: std::array::from_fn(|i| SEOUL[i].rows),
        stairs: STAIRS,
        well,
        escalator: true,
    }
    .draw(d.b, d.tile, base, &|i, z| d.floor(&SEOUL[i], z));
}
/// 계단이 섬 안에 다 들어가고 두 옆으로 1.3 m 넘게 남는가.
fn has_stair(i: &Island, [foot, way]: [f64; 2]) -> bool {
    let [a, z] = i.ends();
    let (p, q) = (foot - way * 3., foot + way * (RUN + 3.));
    let wide = |z: f64| i.edges(z)[1] - i.edges(z)[0];
    i.covered(p)
        && i.covered(q)
        && js::min(p, q) > a
        && js::max(p, q) < z
        && js::min(wide(p), wide(q)) > STAIR_WIDTH + 2.6
}

/// 250 m 칸 하나에 드는 것. `rail`은 그 자리의 레일 높이이고, `clear`는 달리는 노선의 선로가
/// 지나지 않는 자리인지 말한다.
pub fn mainline_islands(
    b: &Batch,
    tile: (i32, i32),
    rail: &dyn Fn(f64, f64) -> f64,
    clear: &dyn Fn(f64, f64) -> bool,
) {
    let middle = [tile.0, tile.1].map(|v| (f64::from(v) + 0.5) * 250.);
    for (name, english, islands) in &SITES {
        // 섬은 길어도 575 m라 한가운데에서 칸 한 줄 반을 더한 것보다 멀리 있지 않다.
        let near = |i: &Island| {
            let [a, z] = i.ends();
            let [x, y] = i.map(i.middle((a + z) / 2.), (a + z) / 2.);
            js::hypot(&[x - middle[0], y - middle[1]]) < (z - a) / 2. + 260.
        };
        let covered = std::ptr::eq(*islands, &SEOUL[..]);
        if !islands.iter().any(near) {
            continue;
        }
        if !b.kit.has(OPEN_PAVING) {
            finish_materials(&b.kit);
        }
        // 밑면은 가운데 섬 옆의 레일에서 잰다. 두 끝 사이는 고르게 기운다.
        let ends = if covered {
            seoul_hall::levels(HALL.map(|z| rail(SEOUL[2].edges(z)[1] + RIM, z)))
        } else {
            [0.; 2]
        };
        let base = |z: f64| mix(ends[0], ends[1], (z - HALL[0]) / (HALL[1] - HALL[0]));
        for i in *islands {
            let d = Draw {
                b,
                tile,
                from: i.from,
                way: i.way,
                rail,
            };
            island(
                &d,
                (name, english),
                i,
                covered.then_some(&base as &dyn Fn(f64) -> f64),
                clear,
            );
        }
        if covered {
            hall(
                &Draw {
                    b,
                    tile,
                    from: [0.; 2],
                    way: [0., 1.],
                    rail,
                },
                &base,
            );
        }
    }
}
/// 섬에서 그리는 토막과, 그것이 이어진 구간. `fine`이면 선로에 막힌 토막도 5 m씩 나눠 비어 있는 만큼
/// 살리고, 10 m가 안 되는 외톨이는 버린다.
fn standing(cuts: &[f64], fine: bool, open: &dyn Fn(f64, f64) -> bool) -> (Vec<[f64; 2]>, Vec<[f64; 2]>) {
    let mut pieces: Vec<[f64; 2]> = vec![];
    for w in cuts.windows(2) {
        let (p, q) = (w[0], w[1]);
        if open(p, q) {
            pieces.push([p, q]);
        } else if fine {
            let n = js::ceil((q - p) / 5.);
            let at = |k: f64| if k == n { q } else { p + (q - p) * k / n };
            pieces.extend(js::range(0., n).map(|k| [at(k), at(k + 1.)]).filter(|w| open(w[0], w[1])));
        }
    }
    let mut runs: Vec<[f64; 2]> = vec![];
    for &[p, q] in &pieces {
        match runs.last_mut() {
            Some(run) if run[1] == p => run[1] = q,
            _ => runs.push([p, q]),
        }
    }
    if fine {
        runs.retain(|r| r[1] - r[0] >= 10.);
        pieces.retain(|w| runs.iter().any(|r| w[0] >= r[0] && w[1] <= r[1]));
    }
    (pieces, runs)
}
fn island(
    d: &Draw,
    name: (&str, &str),
    i: &Island,
    base: Option<&dyn Fn(f64) -> f64>,
    clear: &dyn Fn(f64, f64) -> bool,
) {
    let under = |z: f64| base.is_some() && i.covered(z);
    let vaulted = matches!(name.1, "Yangpyeong" | "Yongmun");
    let high_speed = name.1 == "Sangbong";
    let roofed = |z: f64| !vaulted || z > i.ends()[0] + BARE && z < i.ends()[1] - BARE;
    let soffit = |z: f64| base.map_or(0., |base| base(z) + SOFFIT);
    // 달리는 선로와 겹치는 토막은 그리지 않는다.
    let open = |p: f64, q: f64| {
        [p + 0.5, (p + q) / 2., q - 0.5].into_iter().all(|z| {
            let [l, r] = i.edges(z);
            js::range_to(0., 6.).all(|k| {
                let [x, z] = i.map(mix(l + 0.3, r - 0.3, k / 6.), z);
                clear(x, z)
            })
        })
    };
    let (pieces, runs) = standing(&i.cuts(base.is_some()), base.is_none(), &open);
    let stands = |z: f64| pieces.iter().any(|w| z >= w[0] && z <= w[1]);
    for &[p, q] in &pieces {
        let m = (p + q) / 2.;
        if !d.mine(i.middle(m), m) {
            continue;
        }
        let shut = closed(name.1, i);
        slab(d, i, [p, q], vaulted, if high_speed { 0xb4b5b3 } else { 0x8b8d8c }, shut);
        for side in [0, 1].into_iter().filter(|s| shut[*s]) {
            edge_fence(d, i, [p, q], side);
        }
        if vaulted {
            let [a, z] = i.ends();
            let (p, q) = (js::max(p, a + BARE), js::min(q, z - BARE));
            if q > p {
                vaults(d, i, [p, q]);
            }
        } else if high_speed {
            ktx::canopy(d, i, [p, q]);
        } else if !under(m) {
            canopy(d, i, [p, q]);
        }
    }
    let [a, z] = i.ends();
    // 선로에 막혀 끊긴 자리도 끝이다. 서울역에서는 자료의 두 끝에만 벽이 선다.
    for (e, s) in runs.iter().flat_map(|r| [(r[0], 1.), (r[1], -1.)]) {
        if (base.is_none() || e == a || e == z) && d.mine(i.middle(e), e) {
            end_wall(d, i, e + s * 0.1);
        }
    }
    let stairs: Vec<[f64; 2]> = STAIRS
        .into_iter()
        .filter(|s| base.is_some() && has_stair(i, *s))
        .collect();
    // 계단과 그 앞의 2 m에는 기둥을 두지 않는다.
    let free = |v: f64| {
        !stairs
            .iter()
            .any(|&[foot, way]| (v - foot) * way > -2.5 && (v - foot) * way < RUN + 2.5)
    };
    if vaulted {
        // 첫 기둥은 지붕의 끝에서 2 m 안이고, 기둥 사이의 가운데에도 휜 보가 있다.
        for k in js::range(0., js::floor((z - a - 2. * BARE - 4.) / (NEAR_PITCH / 2.)) + 1.) {
            let v = a + BARE + 2. + k * NEAR_PITCH / 2.;
            if !stands(v) || !d.mine(i.middle(v), v) {
                continue;
            }
            let post = k % 2. == 0.;
            vault_rib(d, i, v, post);
            if k % 8. == 3. {
                timber_bench(d, i, v);
            }
            if k % 8. == 5. && roofed(v + 1.) {
                hanging_board(d, name, i, v, d.floor(i, v) + 3.65);
            }
        }
        return;
    }
    if high_speed {
        ktx::railings(d, i, &stands);
        ktx::cars(d, i);
        let v = ktx::room_at(i);
        if stands(v) && d.mine(i.middle(v), v) {
            ktx::room(d, i, v);
        }
        // 기둥 사이에는 가는 보가 둘씩 있다.
        for k in js::range(0., js::floor((z - a - 4.) / 4.) + 1.) {
            let v = a + 2. + 4. * k;
            if stands(v) && d.mine(i.middle(v), v) {
                ktx::rib(d, i, v, k % 3. == 0.);
            }
        }
    }
    for k in js::range(0., js::floor((z - a - 4.) / PITCH) + 1.) {
        let v = a + 2. + k * PITCH;
        // 역사의 벽 바로 밑에서는 비켜 선다.
        let wall = base.is_some() && HALL.iter().any(|h| js::abs(v - h) < 0.8);
        if !free(v) || wall || !stands(v) || !d.mine(i.middle(v), v) {
            continue;
        }
        let top = if under(v) {
            soffit(v)
        } else {
            d.floor(i, v) + 3.9
        };
        if under(v) {
            hall_post(d, i, v, top)
        } else if !high_speed {
            canopy_post(d, i, v)
        }
        let next = v + PITCH;
        if k as i32 % 4 == 1
            && under(v)
            && under(next + 1.)
            && next < z - 2.
            && free(next)
            && free(v + PITCH / 2.)
        {
            brace(d, i, [v, next], top);
        }
        // 지붕이 끝나는 곳에 걸리지 않게 두 끝에서 떨어뜨린다.
        if k as i32 % 4 == 2
            && free(v + 3.)
            && v + 4. < z
            && stands(v + 3.)
            && under(v + 3.) == under(v)
        {
            hanging_board(d, name, i, v + 3., top);
        }
    }
    if let Some(base) = base {
        for s in stairs {
            if d.mine(i.middle(s[0]), s[0]) {
                stair(d, i, s, base(seoul_hall::landing(s)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::pack::yards;

    /// 섬의 거리 `s`에서 가로지르는 옆 선로의 자리.
    fn rails(i: &Island, rows: &[[f64; 4]], s: f64) -> Vec<f64> {
        let on = |x: f64, z: f64| {
            let (dx, dz) = (x - i.from[0], z - i.from[1]);
            let [u, v] = i.way;
            [dx * u + dz * v, dx * v - dz * u]
        };
        let rows = rows.iter().map(|&[x, z, u, v]| [on(x, z), on(u, v)]);
        let across = rows.filter(|[p, q]| js::min(p[0], q[0]) <= s && js::max(p[0], q[0]) > s);
        across
            .map(|[p, q]| mix(p[1], q[1], (s - p[0]) / (q[0] - p[0])))
            .collect()
    }
    /// 어느 섬도 지도의 옆 선로에 1.5 m보다 가까이 가지 않고, 적어도 한쪽에 나란한 선로가 있다.
    #[test]
    fn the_mainline_islands_stand_beside_the_mapped_roads() {
        let yards = yards();
        for (name, _, islands) in &SITES {
            for i in *islands {
                let [a, z] = i.ends();
                let [x, y] = i.map(i.middle((a + z) / 2.), (a + z) / 2.);
                let cell = |v: f64| js::floor(v / 250.) as i32;
                let around = (cell(x) - 2..=cell(x) + 2)
                    .flat_map(|p| (cell(y) - 2..=cell(y) + 2).map(move |q| (p, q)));
                let rows: Vec<[f64; 4]> = around
                    .filter_map(|k| yards.get(&k))
                    .flat_map(|r| r.iter().copied())
                    .collect();
                let (mut beside, mut steps) = ([0; 2], 0);
                for v in js::upto(a + 1., z - 1., 7.) {
                    steps += 1;
                    let [l, r] = i.edges(v);
                    assert!(r - l > 4., "{name} {:?} {v}: 너비 {:.2}", i.roads, r - l);
                    let across = rails(i, &rows, v);
                    for x in &across {
                        assert!(
                            *x < l - 1.5 || *x > r + 1.5,
                            "{name} {:?} {v:.0}: 선로 {x:.1}, 섬 {l:.1}~{r:.1}",
                            i.roads
                        );
                    }
                    beside[0] += usize::from(across.iter().any(|x| *x < l && *x > l - 2.2));
                    beside[1] += usize::from(across.iter().any(|x| *x > r && *x < r + 2.2));
                }
                println!(
                    "{name} {:?}: {:.0} m, 옆 선로가 보인 곳 {beside:?}/{steps}",
                    i.roads,
                    z - a
                );
                assert!(
                    steps > 20 && beside.iter().any(|n| n * 10 > steps * 9),
                    "{name} {:?}: {beside:?}/{steps}",
                    i.roads
                );
            }
        }
    }
    /// 안양과 용문의 번호는 어느 쪽에서 읽어도 간선열차가 달리는 선로 쪽에 있고, 반대쪽 면에는 완행 전동차의 선로가 있다.
    /// 어느 노선, 어느 방향의 장면에서 보아도 간선열차는 같은 자리를 달린다.
    #[test]
    fn a_lone_number_is_on_the_side_of_the_mainline_trains() {
        use crate::course::Course;
        use crate::scene::intercity::{IntercityTraffic, Roads};
        use crate::seoul::intercity_schedule::IntercityKind;
        use crate::seoul::map::l1::trunk_pair;
        use crate::seoul::network::{Database, departure, seoul_express};
        use std::sync::Arc;
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        // 안양은 1호선의 완행 둘과, 스스로 가운데 선로를 달리는 서울 급행에서 본다.
        let views: [(&[Island], &str, &[(&str, bool)]); 2] =
            [(&ANYANG, "안양", &[("K1S", false), ("K1D", false), ("K1S", true)]), (&YONGMUN, "용문", &[("Kc", false)])];
        for (islands, name, lines) in views {
            for (&(line, express), dir) in lines.iter().flat_map(|l| [(l, 1.0_f64), (l, -1.0)]) {
                let c = if express {
                    seoul_express(&data, dir)
                } else {
                    let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                    let (plan, tracks) = departure(&data, line, start, dir, None, None);
                    Arc::new(Course::new(&plan.line, dir, &tracks))
                };
                let (traffic, roads) = (IntercityTraffic::new(&c).unwrap(), Roads::new(&c));
                let label = format!("{name} {line}{} {dir:+}", if express { " 서울 급행" } else { "" });
                // 앞으로 가는 열차와 마주 오는 열차의 좌우 거리. 서울 급행과 같은 선로를 가는 열차는 옆자리가 없다.
                let mains = |d: f64| {
                    [1., -1.].map(|way| {
                        let path = traffic.paths().iter().find(|p| p.forward == way && !p.via_gm && p.kind != IntercityKind::Cheongchun);
                        let x = path.and_then(|p| roads.axis(&c, p, d));
                        x.or((express && way > 0.).then_some(0.))
                    })
                };
                let station = c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
                for off in [-100., -50., 0., 50., 100.] {
                    let own = c.frame(station + off);
                    println!("자리 {label} {off} 제 선로 {:.1} {:.1}", own.x, own.z);
                    for (way, x) in ["앞으로", "마주"].into_iter().zip(mains(station + off)) {
                        let at = x.map(|x| c.place(station + off, x, 0.));
                        println!("자리 {label} {off} {way} {}", at.map_or("없음".into(), |p| format!("{:.1} {:.1}", p.x, p.z)));
                    }
                }
                // 급행이 본선을 달리는 가산디지털단지~수원에서, 간선열차는 완행 전동차의 선로에 들어가지 않는다.
                if express {
                    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
                    let (a, z) = (js::min(at("P142"), at("P155")), js::max(at("P142"), at("P155")));
                    let (mut seen, mut steps, mut wrong) = (0, 0, vec![]);
                    for d in js::upto(a, z, 10.) {
                        steps += 1;
                        for x in traffic.paths().iter().filter(|p| !p.via_gm).take(1).flat_map(|_| mains(d)).flatten().filter(|x| *x != 0.) {
                            seen += 1;
                            if trunk_pair(&c, d).iter().any(|local| js::abs(local[0] - x) < 2.) {
                                wrong.push(format!("{d:.0} m {} {x:.1}", c.nearest(d).stop.name));
                            }
                        }
                    }
                    println!("{label}: {steps}곳에서 간선열차 {seen}번, 완행 선로에 {}번", wrong.len());
                    assert!(seen * 2 > steps, "{label}: {seen}/{steps}");
                    assert!(wrong.is_empty(), "{label}: 완행 선로에 들어간 곳 {} {:?}", wrong.len(), &wrong[..wrong.len().min(12)]);
                }
                for i in islands {
                    let [a, z] = i.ends();
                    let middle = (a + z) / 2.;
                    let [l, r] = i.edges(middle);
                    let on = |x: f64, z: f64| {
                        let ([u, v], dx, dz) = (i.way, x - i.from[0], z - i.from[1]);
                        [dx * u + dz * v - middle, dx * v - dz * u]
                    };
                    let far = |d: f64| {
                        let p = c.frame(d);
                        js::hypot(&on(p.x, p.z))
                    };
                    let d = js::upto(station - 400., station + 400., 0.5).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap();
                    let across = mains(d).map(|x| {
                        let p = c.place(d, x.unwrap_or_else(|| panic!("{label}: 간선열차의 선로가 없다")), 0.);
                        on(p.x, p.z)[1]
                    });
                    println!("{label} {:?}: 섬 {l:.1}~{r:.1}, 간선열차 {across:.1?}", i.roads);
                    for s in [1.0_f64, -1.0] {
                        let read = as_read(i.roads, s);
                        assert!((read[0] == 0) != (read[1] == 0), "{read:?}");
                        // 읽는 사람의 왼쪽은 `s`가 +일 때 왼쪽 가장자리이다.
                        let left = (read[0] > 0) == (s > 0.);
                        let (own, other) = if left { (l - RIM, r + RIM) } else { (r + RIM, l - RIM) };
                        let near = |x: f64| across.iter().filter(|m| js::abs(*m - x) < 1.).count();
                        assert!(near(own) == 1 && near(other) == 0, "{label} {:?} {s}: 섬 {l:.1}~{r:.1}, 간선열차 {across:.1?}", i.roads);
                    }
                }
            }
        }
        assert_eq!([as_read([4, 3], 1.), as_read([4, 3], -1.)], [[4, 3], [3, 4]]);
        assert_eq!([as_read([2, 2], 1.), as_read([2, 2], -1.)], [[2, 0]; 2]);
    }
    /// 간선열차는 어느 방향의 장면에서나 제 승강장 옆에 통째로 멈추고 그쪽으로 문을 연다. 승강장의 두 끝은 지도의 것이고, 앱이
    /// 그린 낮은 섬이 있으면 그 두 끝도 본다. `left`에 까닭이 적힌 역은 고치지 않은 곳이라 값만 찍는다.
    /// 여기 없는 역: 서울역은 1호선의 정차점이 굴 안이라 간선열차가 보이지 않고, 판교는 지도에 승강장이 없다.
    #[test]
    fn trains_stand_beside_their_platforms() {
        use crate::course::Course;
        use crate::scene::intercity::{Roads, to_janghang};
        use crate::scene::wide_yards::low_island;
        use crate::seoul::intercity_schedule::{IntercityKind, ROWS, intercity_paths};
        use crate::seoul::network::{Database, departure};
        use std::collections::BTreeSet;
        /// 하행과 상행이 서는 승강장 가운데 줄의 두 끝. `janghang`은 장항선의 열차만 서는 곳이다.
        struct Stand {
            line: &'static str,
            name: &'static str,
            janghang: bool,
            down: [[f64; 2]; 2],
            up: [[f64; 2]; 2],
            left: Option<&'static str>,
        }
        /// 용산의 저상 선로와 그 섬: 7·8번 OSM 458500959, 9번 458500958, 12·13번 428895606. 마지막 섬은 폭이 12.8 m라 가운데
        /// 줄이 두 선로에서 8.1 m로 아래의 허용값을 넘는다. 그래서 면마다 선로에서 4.7 m 안쪽의 줄을 적는다. 그 두 줄은 지도에서
        /// 읽은 것이 아니라 9·10번 섬의 두 끝과 선로의 표(scene/han.rs)로 셈한 자리다.
        #[rustfmt::skip]
        const BERTHS: [(&[u8], [[f64; 2]; 2]); 4] = [
            (&[7, 8], [[-1373.5, 4166.7], [-1063.0, 3883.3]]),
            (&[9], [[-1356.9, 4129.8], [-1046.1, 3844.1]]),
            (&[12], [[-1376.1, 4118.8], [-1059.0, 3829.8]]),
            (&[13], [[-1380.8, 4113.8], [-1063.5, 3824.7]]),
        ];
        #[rustfmt::skip]
        let stands = [
            // 용산은 선로마다 섬이 달라 아래의 `BERTHS`를 본다.
            Stand { line: "K1S", name: "용산", janghang: false, down: BERTHS[0].1, up: BERTHS[2].1, left: None },
            // OSM 315166255, 315166253
            Stand { line: "K1S", name: "영등포", janghang: false, down: [[-6155.4, 5594.5], [-6551.4, 5801.5]], up: [[-6163.8, 5579.0], [-6571.4, 5794.3]], left: Some("맡지 않은 역: 섬이 신도림 쪽으로 치우쳐 KTX는 약 118 m, 무궁화호는 약 4 m 나간다") },
            // OSM 624436707, 624436706
            Stand { line: "K1S", name: "안양", janghang: false, down: [[-4912.5, 18167.2], [-5031.0, 17984.4]], up: [[-4925.7, 18171.8], [-5036.5, 17998.2]], left: None },
            // OSM 624413020, 624413022
            Stand { line: "K1S", name: "수원", janghang: false, down: [[1870.5, 33156.9], [2050.5, 33539.4]], up: [[1854.8, 33164.2], [2025.9, 33522.2]], left: None },
            // OSM 624401448, 624401444
            Stand { line: "K1S", name: "오산", janghang: false, down: [[7830.3, 46881.1], [7854.8, 46629.2]], up: [[7818.0, 46880.1], [7844.2, 46627.6]], left: None },
            // OSM 528933603, 624401469
            Stand { line: "K1S", name: "서정리", janghang: false, down: [[6640.1, 56388.1], [6613.5, 56684.7]], up: [[6602.2, 56683.3], [6628.3, 56387.6]], left: None },
            // OSM 624370796, 624370794
            Stand { line: "K1S", name: "평택", janghang: false, down: [[9436.0, 63761.8], [9656.5, 64049.0]], up: [[9425.2, 63770.3], [9643.5, 64057.3]], left: None },
            // OSM 624352365, 624352355
            Stand { line: "K1S", name: "성환", janghang: false, down: [[13174.1, 72249.5], [13160.1, 72009.7]], up: [[13160.1, 72250.5], [13146.1, 72010.7]], left: None },
            // OSM 624352454, 624352457의 두 끝에서, 섬을 끼고 달리는 두 선로(985750771과 985750774, 985750772와 985750773)의 가운데. 지도의
            // 섬은 선로보다 1.0~1.4 m 서쪽으로 치우쳐, 상행의 섬은 가장자리가 본선의 가운데에서 0.4 m인 곳도 있다. 앱은 섬을 두 선로 사이에 놓는다.
            Stand { line: "K1S", name: "천안", janghang: false, down: [[14912.1, 84190.9], [14976.1, 83796.1]], up: [[14897.8, 84189.2], [14960.7, 83793.7]], left: None },
            // OSM 624352468, 624352471
            Stand { line: "K1S", name: "천안", janghang: true, down: [[14922.5, 83708.2], [14883.7, 83967.2]], up: [[14869.1, 83963.4], [14910.3, 83701.6]], left: None },
            // OSM 113360957, 112552722
            Stand { line: "K1S", name: "아산", janghang: true, down: [[11059.4, 85927.1], [11300.3, 85877.7]], up: [[11057.9, 85912.7], [11298.1, 85864.9]], left: None },
            // OSM 624231898, 624231901
            Stand { line: "K1S", name: "온양온천", janghang: true, down: [[2123.4, 87173.4], [2317.6, 87212.9]], up: [[2324.4, 87181.4], [2130.4, 87140.4]], left: None },
            // OSM 623814221
            Stand { line: "Kc", name: "청량리", janghang: false, down: [[6149.9, -1480.0], [6286.9, -1706.8]], up: [[6149.9, -1480.0], [6286.9, -1706.8]], left: Some("경의중앙선: 다른 이의 몫") },
            // OSM 634884001
            Stand { line: "Kc", name: "상봉", janghang: false, down: [[9948.9, -3637.8], [9630.6, -3485.0]], up: [[9948.9, -3637.8], [9630.6, -3485.0]], left: Some("경의중앙선: KTX 섬이 정차점의 동쪽 171 m에서 시작하는데 전철 승강장에 선다") },
            // OSM 623814254, 623814251
            Stand { line: "Kc", name: "덕소", janghang: false, down: [[20307.4, -2398.2], [20542.0, -2236.8]], up: [[20280.9, -2394.3], [20528.8, -2224.3]], left: Some("경의중앙선: 다른 이의 몫") },
            // OSM 623678612, 623678610
            Stand { line: "Kc", name: "양평", janghang: false, down: [[45387.9, 8036.8], [45472.8, 8174.3]], up: [[45376.3, 8044.5], [45461.2, 8181.9]], left: Some("경의중앙선: 동쪽으로 16~21 m 나간다. 그린 섬은 지도에서 서쪽으로 98 m 어긋나 있다") },
            // OSM 623678710, 623678707
            Stand { line: "Kc", name: "용문", janghang: false, down: [[54320.4, 9398.7], [54580.2, 9251.1]], up: [[54328.2, 9411.7], [54587.9, 9264.1]], left: Some("경의중앙선: 다른 이의 몫") },
            // OSM 623678732, 623678725
            Stand { line: "Kc", name: "지평", janghang: false, down: [[57638.4, 9955.1], [57419.9, 9786.7]], up: [[57630.8, 9964.9], [57413.0, 9795.4]], left: Some("경의중앙선: 다른 이의 몫") },
            // OSM 623814233
            Stand { line: "KfG", name: "상봉", janghang: false, down: [[9461.4, -3437.2], [9616.1, -3502.4]], up: [[9461.4, -3437.2], [9616.1, -3502.4]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 623035257, 611533453
            Stand { line: "KfG", name: "퇴계원", janghang: false, down: [[14556.6, -9106.4], [14705.2, -9163.6]], up: [[14560.2, -9096.2], [14708.9, -9153.4]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 456603938, 623035261
            Stand { line: "KfG", name: "사릉", janghang: false, down: [[17655.0, -9399.0], [17516.9, -9500.6]], up: [[17646.8, -9390.5], [17510.4, -9490.9]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 622737856, 622737853
            Stand { line: "KfG", name: "평내호평", janghang: false, down: [[23455.3, -9679.0], [23659.5, -9692.3]], up: [[23456.2, -9667.5], [23660.3, -9680.7]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 622737869, 622737866
            Stand { line: "KfG", name: "마석", janghang: false, down: [[29401.7, -9643.7], [29592.4, -9629.6]], up: [[29401.0, -9632.7], [29591.7, -9618.6]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 622737883, 622737881
            Stand { line: "KfG", name: "청평", janghang: false, down: [[39566.8, -18765.5], [39746.0, -18873.3]], up: [[39573.3, -18754.9], [39752.5, -18862.7]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 622722795, 622722788
            Stand { line: "KfG", name: "가평", janghang: false, down: [[47008.1, -27522.5], [47172.4, -27652.6]], up: [[47182.9, -27644.1], [47015.2, -27513.1]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 622722808, 622722807
            Stand { line: "KfG", name: "강촌", janghang: false, down: [[57914.8, -26608.9], [58091.5, -26616.9]], up: [[58092.7, -26605.0], [57916.1, -26597.7]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 622722815, 622722816
            Stand { line: "KfG", name: "남춘천", janghang: false, down: [[65857.3, -33125.0], [66017.4, -33015.8]], up: [[65866.0, -33137.2], [66026.0, -33028.0]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 622722817, 293637114
            Stand { line: "KfG", name: "춘천", janghang: false, down: [[65254.1, -35279.2], [65325.9, -35431.5]], up: [[65270.7, -35271.7], [65342.5, -35424.0]], left: Some("경춘선: 전철과 같은 승강장이라 고치지 않았다") },
            // OSM 1017529394, 1017529395
            Stand { line: "Kh", name: "부발", janghang: false, down: [[45192.0, 33962.9], [45361.0, 33902.1]], up: [[45185.6, 33946.3], [45354.6, 33883.9]], left: Some("경강선: 동쪽 끝이 약 3 m 나가지만 문은 승강장 안이라 고치지 않았다") },
        ];
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong = vec![];
        for line in ["K1S", "Kc", "KfG", "Kh"] {
            for dir in [1.0_f64, -1.0] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let (roads, paths) = (Roads::new(&c), intercity_paths(&c, &ROWS, None));
                for stand in stands.iter().filter(|s| s.line == line) {
                    let st = c.stations.iter().find(|s| s.stop.name == stand.name).unwrap();
                    // 선로를 따라 잰 거리.
                    let place = |[x, z]: [f64; 2]| {
                        let mut d = st.d;
                        for _ in 0..30 {
                            let p = c.frame(d);
                            d += (x - p.x) * p.dx + (z - p.z) * p.dz;
                        }
                        d
                    };
                    let mut said = BTreeSet::new();
                    let mut seen = [0; 2];
                    for path in &paths {
                        let Some(call) = path.calls.iter().find(|q| !q.pass && js::abs(q.at - st.d) < 1000.) else { continue };
                        if line == "K1S" && stand.name == "천안" && to_janghang(&c, path) != stand.janghang {
                            continue;
                        }
                        let down = path.forward * dir > 0.;
                        seen[usize::from(down)] += 1;
                        let half = path.kind.lengths().iter().sum::<f64>() / 2.;
                        let berth = path.berth.filter(|_| stand.name == "용산");
                        let island = berth.map(|n| BERTHS.iter().find(|b| b.0.contains(&n)).unwrap().1);
                        let row = island.unwrap_or(if down { stand.down } else { stand.up });
                        let [p, q] = row.map(place);
                        let (a, z) = (js::min(p, q), js::max(p, q));
                        // 승강장 밖으로 나간 길이. 안이면 음수다.
                        let out = |a: f64, z: f64| js::max(a - (call.at - half), call.at + half - z);
                        let mut faults = vec![];
                        if out(a, z) > 0. {
                            faults.push(format!("지도의 승강장 밖으로 {:.1} m", out(a, z)));
                        }
                        let drawn = if stand.janghang { None } else { low_island(&c, st, down) };
                        if let Some([from, to]) = drawn.filter(|[a, z]| out(*a, *z) > 0.) {
                            faults.push(format!("그린 섬 {:.0}~{:.0} 밖으로 {:.1} m", from - st.d, to - st.d, out(from, to)));
                        }
                        // 문은 승강장이 있는 쪽으로 연다. 선로의 가운데에서 승강장의 가운데까지는 넓은 섬에서도 8 m 안이다.
                        // 승강장과 선로를 땅의 자리로 옮겨, 열차의 가운데에서 이 열차의 선로에 수직인 한 줄 위에서 잰다. 두 끝의 옆 거리를
                        // 그 사이에서 고르게 나누면, 이 열차의 선로가 승강장 옆에서 굽는 만큼(상행 장면의 천안 7.9 m, 하행 장면의 아산 4.6 m) 틀린다.
                        let f = c.frame(call.at);
                        let across = |[x, z]: [f64; 2]| [(x - f.x) * f.dx + (z - f.z) * f.dz, (z - f.z) * f.dx - (x - f.x) * f.dz];
                        let [[s, u], [t, v]] = row.map(across);
                        let middle = u + (v - u) * s / (s - t);
                        let reach = |x: f64, side: f64| {
                            let road = c.place(call.at, x * c.layout_sign(call.at), 0.);
                            (middle - across([road.x, road.z])[1]) * side * path.forward
                        };
                        let near = |m: f64| m > 1. && m < 8.;
                        let door = roads.axis(&c, path, call.at).zip(roads.platform_side(&c, path, call.at));
                        let beside = door.map(|(x, side)| reach(x, side));
                        if !beside.is_some_and(near) {
                            faults.push(format!("문 쪽의 승강장까지 {beside:.1?}"));
                        }
                        // 용산에서 제 번호가 아니라 옆의 본선에 섰다면 여기서 걸려야 한다.
                        if let Some((_, side)) = door.filter(|_| berth.is_some()) {
                            let mut passing = path.clone();
                            passing.berth = None;
                            let there = roads.axis(&c, &passing, call.at).map(|x| reach(x, side));
                            if there.is_none_or(near) {
                                faults.push(format!("본선에 서도 가려내지 못함: {there:.1?}"));
                            }
                        }
                        let what = format!(
                            "{line} {dir:+} {} {}{} {:?}: 열차 {:+.0}±{half:.0}, 승강장 {:+.0}~{:+.0} {faults:?} {}",
                            stand.name,
                            if down { "하행" } else { "상행" },
                            berth.map_or(String::new(), |n| format!(" {n}번")),
                            path.kind,
                            call.at - st.d,
                            a - st.d,
                            z - st.d,
                            stand.left.unwrap_or("")
                        );
                        if !faults.is_empty() && stand.left.is_none() {
                            wrong.push(format!("{} {what}", path.number));
                        }
                        said.insert(what);
                    }
                    said.iter().for_each(|s| println!("{s}"));
                    if stand.left.is_none() && seen.contains(&0) {
                        wrong.push(format!("{line} {dir:+} {}: 서는 열차 {seen:?}", stand.name));
                    }
                }
                // 수원의 KTX는 다른 열차와 다른 자리에 선다.
                if line == "K1S" {
                    let suwon = c.stations.iter().find(|s| s.stop.name == "수원").unwrap().d;
                    let long = |p: &&crate::seoul::intercity_schedule::Path| p.kind == IntercityKind::Ktx && !p.via_gm;
                    let count = paths.iter().filter(long).filter(|p| p.calls.iter().any(|q| js::abs((q.at - suwon) * dir - 62.) < 0.01)).count();
                    assert_eq!(count, 16, "{dir:+}");
                }
            }
        }
        assert!(wrong.is_empty(), "{}: {wrong:#?}", wrong.len());
    }
    /// 막아 둔 면은 안양의 완행 쪽뿐이다.
    #[test]
    fn only_the_local_faces_at_anyang_are_closed() {
        assert_eq!(ANYANG.each_ref().map(|i| closed("Anyang", i)), [[false, true], [true, false]]);
        for (_, english, islands) in SITES.iter().filter(|s| s.1 != "Anyang") {
            assert!(islands.iter().all(|i| closed(english, i) == [false; 2]), "{english}");
        }
    }
    /// 상봉 간선 섬의 두 면 앞에는 어느 노선, 어느 방향에서 보아도 선로가 본선의 높이로 끊김 없이 놓인다.
    #[test]
    fn both_faces_of_the_island_at_sangbong_have_a_track() {
        use crate::course::Course;
        use crate::scene::clearance::Clearance;
        use crate::scene::other_lines::{axis, other_roads, rise};
        use crate::scene::seoul_land::{LandData, SeoulLand};
        use crate::seoul::network::{Database, departure};
        use std::sync::Arc;
        if crate::material::WEB_LOOK {
            return;
        }
        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let maps = LandData::load().unwrap();
        let i = &SANGBONG[0];
        let [mx, mz] = i.map(0., 170.);
        let mut bare = vec![];
        for line in ["Kc", "Kf"] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                // 3번 승강장의 대피선은 지도의 조각 대신 옆 선로의 표로 그린다.
                let mut drawn: Vec<[[f64; 3]; 2]> = vec![];
                for (k, [a, z]) in other_roads(&c) {
                    // 3 m로 나누어떨어지지 않는 마지막 토막도 그려진다. 끝을 빠뜨리면 선로가 3 m까지 짧아 보인다.
                    let points: Vec<[f64; 3]> = js::through(a, z, 3.)
                        .chain([z])
                        .map(|d| {
                            let p = c.place(d, axis(&c, k, d) * c.layout_sign(d), rise(&c, k, d));
                            [p.x, p.y, p.z]
                        })
                        .collect();
                    let near = |w: &&[[f64; 3]]| js::hypot(&[w[0][0] - mx, w[0][2] - mz]) < 400.;
                    drawn.extend(points.windows(2).filter(near).map(|w| [w[0], w[1]]));
                }
                let beside = |x: f64, z: f64, rail: f64| {
                    drawn.iter().any(|[[a, y, b], [u, h, v]]| {
                        let (dx, dz) = (u - a, v - b);
                        let t = (((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)).clamp(0., 1.);
                        js::hypot(&[a + t * dx - x, b + t * dz - z]) < 0.8 && js::abs(y + (h - y) * t - rail) < 0.7
                    })
                };
                for s in js::upto(5., 335., 5.) {
                    let [l, r] = i.edges(s);
                    for (face, x) in [("북쪽", l - RIM), ("남쪽", r + RIM)] {
                        let [x, z] = i.map(x, s);
                        let rail = land.envelope.adjacent(x, z).height;
                        if !land.siding_drawn([x, z], [rail - 0.7, rail + 0.7], 0.8) && !beside(x, z, rail) {
                            bare.push(format!("{line} {dir:+} {face} {s:.0} m"));
                        }
                    }
                }
            }
        }
        assert!(bare.is_empty(), "선로가 없는 곳 {}: {bare:?}", bare.len());
    }
    /// A track across part of a piece takes away that part only, and the rest has two ends.
    #[test]
    fn a_track_takes_away_only_what_it_crosses() {
        let cuts = [0.0_f64, 25.0, 50.0, 75.0];
        let open = |p: f64, q: f64| q <= 41.0 || p >= 69.0;
        let (pieces, runs) = standing(&cuts, true, &open);
        assert_eq!(runs, [[0.0_f64, 40.0]]);
        assert_eq!(pieces.iter().map(|w| w[1] - w[0]).sum::<f64>(), 40.0);
        let (pieces, runs) = standing(&cuts, false, &open);
        assert_eq!((pieces, runs), (vec![[0.0_f64, 25.0]], vec![[0.0_f64, 25.0]]));
    }
    #[test]
    fn the_islands_do_not_overlap_and_have_stairs() {
        for i in &SEOUL {
            for j in SEOUL.iter().filter(|j| !std::ptr::eq(*j, i)) {
                for v in js::upto(1050., 1625., 10.).filter(|v| {
                    [i, j]
                        .iter()
                        .all(|k| (k.ends()[0]..k.ends()[1]).contains(v))
                }) {
                    let ([a, b], [p, q]) = (i.edges(v), j.edges(v));
                    assert!(
                        b < p || q < a,
                        "{:?}와 {:?}가 z {v}에서 겹친다",
                        i.roads,
                        j.roads
                    );
                }
            }
            let stairs = STAIRS.into_iter().filter(|s| has_stair(i, *s)).count();
            // 1번과 2번은 역사 밖이라 계단의 자리를 아직 모른다.
            assert!(
                stairs > 0 || i.roads == [2, 1],
                "{:?}에 계단이 없다",
                i.roads
            );
        }
    }
}
