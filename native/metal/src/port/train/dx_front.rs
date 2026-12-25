//! 신분당선 맨 앞. 벽이 없고 승객이 비상문의 큰 창으로 앞을 본다. D14편성 1호차 사진
//! (https://transphoto.org/photo/1870809/)을 따랐다. 치수는 비상문 너비를 0.74 m로 잡고
//! 사진에서 어림했으며, 덮개를 연 운전대의 모습은 사진이 없어 추정이다.
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::light_fronts::{Pane, pane, wall};
use crate::train::partition::extinguisher;
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::shell::CarSpace;
use crate::train::util::rgb;

pub const WHITE: f64 = rgb(0xe9eae8);
pub const STEEL: f64 = rgb(0xb9bec0);
pub const SEAM: f64 = rgb(0x9a9d9d);
const SKIRT: f64 = rgb(0x5a5d5e);
pub const DARK: f64 = rgb(0x23272a);

/// 앞 끝에서 잰 머리장 앞면의 자리.
pub const HEADER: f64 = 1.12;
/// 머리장 아랫면의 높이. 이 밑으로 앞이 보인다.
const UNDER: f64 = 1.7;
/// 운전대 덮개와 오른쪽 장의 윗면.
const TOP: f64 = 0.93;
/// 기관사 자리. 덮개가 왼쪽 벽에 붙어 있으므로 그 가운데쯤이다.
pub const DESK_X: f64 = -0.82;

/// 짙은 아랫단 위에 선 흰 장. `x`, `z`는 두 끝이다.
pub fn cabinet(m: &CoachMesh, b: f64, x: UV, z: UV) {
    let middle = [(x[0] + x[1]) / 2., (z[0] + z[1]) / 2.];
    let size = [x[1] - x[0], z[1] - z[0]];
    m.box_(LINING, SKIRT, [middle[0], b + 0.045, middle[1]], [size[0] - 0.01, 0.09, size[1] - 0.01]);
    m.housing(LINING, WHITE, [middle[0], b + (TOP + 0.09) / 2., middle[1]], [size[0], TOP - 0.09, size[1]], 0.02, 'y', 4.);
}

/// 점검문의 테와 가운데 손잡이 홈. `s`는 문이 난 면이다.
pub fn hatch(m: &CoachMesh, s: Surface, x: f64, y: f64, size: UV, slot: UV) {
    m.ring(RAIL, SEAM, s, x, y, size[0], size[1], 0.012, 0.005);
    m.round(RUBBER, DARK, s, x + slot[0], y + slot[1], 0.05, 0.1, 0.01, 3.);
}

/// 앞창 위에서 차 폭을 가로지르는 장.
pub struct Header {
    /// 앞 끝에서 잰 앞뒤 면.
    pub from: f64,
    pub face: f64,
    /// 아랫면의 높이.
    pub under: f64,
    /// 점검문마다 가운데와 너비. 앞의 것이 가운데 문이다.
    pub doors: &'static [UV],
    /// 가운데 화면의 크기.
    pub screen: Option<UV>,
    /// 차호의 자리와 크기.
    pub number: Option<[f64; 3]>,
}
impl Header {
    pub fn draw(&self, m: &CoachMesh, f: &TrainSpec, w: f64, ceiling: f64) {
        let nose = -f.length / 2.;
        let [from, face, low] = [nose + self.from, nose + self.face, f.floor + self.under];
        let height = ceiling - low;
        m.box_(LINING, WHITE, [0., low + height / 2., (from + face) / 2.], [2. * w, height, face - from]);
        if !m.detailed {
            return;
        }
        let front = flat_at(face + 0.002);
        for &[x, width] in self.doors {
            m.ring(RAIL, SEAM, &front, x, low + height / 2., width, height - 0.05, 0.012, 0.006);
            for s in SIDES {
                let bolt = [x + s * (width / 2. - 0.07), low + 0.06];
                m.rod(RAIL, STEEL, [bolt[0], bolt[1], face], [bolt[0], bolt[1], face + 0.006], 0.012, 10., 0.012, true);
            }
            if height > 0.5 {
                m.round(RAIL, STEEL, &front, x, low + 0.06, 0.13, 0.055, 0.01, 3.);
                m.round(RUBBER, DARK, &flat_at(face + 0.004), x, low + 0.06, 0.1, 0.028, 0.006, 3.);
            }
        }
        let y = low + height * 0.56;
        if let Some([width, height]) = self.screen {
            m.box_(RUBBER, DARK, [0., y, face + 0.006], [width + 0.04, height + 0.04, 0.012]);
            m.sticker(MONITOR, SCREEN.door_lcd, &flat_at(face + 0.014), 0., y, width, height);
        }
        if let Some([x, width, height]) = self.number {
            m.box_(RUBBER, DARK, [x, y, face + 0.004], [width + 0.05, height + 0.03, 0.008]);
            m.ring(RAIL, STEEL, &flat_at(face + 0.009), x, y, width + 0.05, height + 0.03, 0.004, 0.006);
            m.sticker(MONITOR, SCREEN.car_label, &flat_at(face + 0.01), x, y, width, height);
        }
    }
}
const DX: Header = Header {
    from: 0.7,
    face: HEADER,
    under: UNDER,
    doors: &[[0., 0.92], [-0.8, 0.62], [0.8, 0.62]],
    screen: Some([0.46, 0.26]),
    number: Some([0.82, 0.32, 0.095]),
};

/// 창 둘레 벽의 자리와 비상문 구멍의 반 너비.
const WALL: f64 = 0.66;
const EXIT: f64 = 0.37;
/// 양옆 창은 바깥쪽 변이 위로 갈수록 벌어진다. 가운데는 바닥까지 트인 비상문 자리다.
const PANES: [Pane; 3] = [
    Pane { low: [-1.14, -0.62], high: [-1.24, -0.58], y: [0.96, 1.68] },
    pane(-EXIT, EXIT, 0., 1.68),
    Pane { low: [0.62, 1.14], high: [0.58, 1.24], y: [0.96, 1.68] },
];

/// 가운데 비상문. 큰 창 아래로 연한 줄무늬 판과 발판이 있다.
fn escape_door(m: &CoachMesh, b: f64, nose: f64) {
    let z = nose + 0.56;
    let half = EXIT;
    let sill = 0.79;
    let leaf = flat_at(z);
    m.sheet(LINING, WHITE, &leaf, -half, b, half, b + sill, None);
    m.box_(LINING, WHITE, [0., b + 0.13, z + 0.02], [2. * half, 0.2, 0.04]);
    m.box_(RUBBER, SKIRT, [0., b + 0.235, z + 0.02], [2. * half, 0.008, 0.041]);
    let height = UNDER - sill;
    m.ring(RUBBER, DARK, &flat_at(z + 0.002), 0., b + sill + height / 2., 2. * half, height, 0.02, 0.035);
    if !m.detailed {
        return;
    }
    for i in js::range(0., 4.) {
        m.sheet(LINING, rgb(0xd8d6c8), &flat_at(z + 0.002), -half + 0.01, b + 0.3 + i * 0.12, half - 0.01, b + 0.345 + i * 0.12, None);
    }
    let z = nose + WALL - 0.052;
    // 오른쪽 기둥의 빨간 비상 단추와 설명.
    let post = flat_at(z + 0.052);
    m.box_(GEL, rgb(0xb3202a), [half + 0.055, b + 0.99, z + 0.054], [0.1, 0.12, 0.01]);
    m.rod(LINING, rgb(0xd9dadb), [half + 0.055, b + 0.99, z + 0.059], [half + 0.055, b + 0.99, z + 0.066], 0.022, 12., 0.022, true);
    m.sticker(STICKER, PLACARD.call, &post, half + 0.055, b + 1.18, 0.09, 0.17);
}

/// 비상문 오른쪽에서 벽을 따라 뒤로 꺾이는 장과 그 위의 손잡이.
fn corner_cabinet(m: &CoachMesh, b: f64, nose: f64, w: f64, rear: f64) {
    let bend = nose + 0.98;
    let aisle = w - 0.52;
    cabinet(m, b, [0.48, w], [nose + 0.64, bend]);
    cabinet(m, b, [aisle, w], [bend - 0.02, rear]);
    if !m.detailed {
        return;
    }
    let mid = b + 0.51;
    hatch(m, &flat_at(bend + 0.002), (0.48 + aisle) / 2., mid, [aisle - 0.48 - 0.05, 0.74], [-0.1, 0.02]);
    let side = side_at(aisle - 0.002);
    let [from, to] = [bend + 0.04, rear - 0.05];
    let half = (to - from) / 2.;
    for (i, z) in [from + half / 2., to - half / 2.].into_iter().enumerate() {
        let slot = if i == 0 { half / 2. - 0.05 } else { 0.05 - half / 2. };
        hatch(m, &side, z, mid, [half - 0.01, 0.74], [slot, 0.06]);
        for row in js::range(0., 8.) {
            m.box_(RUBBER, rgb(0x6f7373), [aisle - 0.001, b + 0.2 + row * 0.026, z], [0.004, 0.009, half - 0.12]);
        }
    }
    let [x, y, z] = [aisle + 0.05, b + TOP, rear - 0.2];
    let rail = [
        [0.54, y, bend - 0.07],
        [0.54, y + 0.13, bend - 0.07],
        [x, y + 0.13, bend - 0.07],
        [x, y + 0.13, z],
        [x, y, z + 0.06],
    ];
    m.tube(RAIL, STEEL, &rail, 0.017, 9., false);
    extinguisher(m, w - 0.26, b + 0.5, rear + 0.002);
}

pub fn dx_front(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, w: f64) {
    let b = f.floor;
    let nose = -f.length / 2.;
    DX.draw(m, f, w, g.ceiling);
    corner_cabinet(m, b, nose, w, g.cab_back - 0.1);
    if m.detailed {
        // 왼쪽 첫 문 앞의 선 손잡이와 거기서 앞으로 뻗은 가지.
        let [wall, x, z] = [-w, 0.07 - w, g.cab_back - 0.12];
        let post = [[wall, b + 1.62, z], [x, b + 1.6, z], [x, b + 0.34, z], [wall, b + 0.32, z]];
        m.tube(RAIL, STEEL, &post, 0.017, 9., false);
        m.tube(RAIL, STEEL, &[[x, b + 1.02, z], [x, b + 1.02, z - 0.3], [wall, b + 1.02, z - 0.34]], 0.014, 8., false);
    }
}

/// 덮개를 닫은 운전대와 앞창 둘레의 벽, 비상문. 손으로 몰 때는 모두 치운다. 덮개 앞면에는
/// 얕게 파인 네모가 있다.
pub fn dx_cover(m: &CoachMesh, f: &TrainSpec) {
    let b = f.floor;
    let nose = -f.length / 2.;
    wall(m, b, nose + WALL, f.width / 2. - 0.118, [0., UNDER + 0.02], &PANES);
    escape_door(m, b, nose);
    let [left, right] = [0.12 - f.width / 2., -0.32];
    let x = (left + right) / 2.;
    let [from, to] = [nose + 0.66, nose + 1.26];
    cabinet(m, b, [left, right], [from, to]);
    if !m.detailed {
        return;
    }
    let y = b + 0.5;
    let [outer, inner]: [Vec<V>; 2] = [(0.29, 0.29, 0.002), (0.23, 0.23, -0.004)].map(|(w, h, d)| {
        [[-w, h], [w, h], [w, -h], [-w, -h]].map(|[u, v]| [x + u, y + v, to + 0.004 + d]).to_vec()
    });
    m.loft(LINING, rgb(0xd3d5d4), &outer, &inner, true);
    m.fill(LINING, rgb(0xe2e4e3), &|u, v| [x + u, y + v, to + 0.001], &[[-0.23, -0.23], [0.23, -0.23], [0.23, 0.23], [-0.23, 0.23]]);
    m.sticker(STICKER, PLACARD.staff, &top_at(b + TOP + 0.002), x, to - 0.12, 0.24, -0.05);
    for v in [0.2, 0.84] {
        m.rod(RUBBER, DARK, [right - 0.05, b + v, to], [right - 0.05, b + v, to + 0.005], 0.016, 10., 0.016, true);
    }
}
