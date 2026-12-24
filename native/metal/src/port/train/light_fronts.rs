//! 운전실 벽이 없는 우이신설선, 인천2호선, 김포골드라인, 공항 자기부상의 맨 앞. 앞창 둘레의 흰 벽과 그 밑의
//! 낮은 장, 비상문, 덮개를 닫은 운전대를 만든다. 바깥 앞코의 창 자리에 구멍을 맞추고, 나머지
//! 치수는 사진의 비례에서 어림했다.
//! 우이신설 https://2427junction.com/61a-8ui13.jpg, 인천2 61a-40206.jpg, 김포 61a-8gp20.jpg, 자기부상 61a-8i116.jpg
use crate::js;
use crate::train::dx_front::{DARK, Header, SEAM, STEEL, WHITE, cabinet, hatch};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::partition::extinguisher;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::rgb;

/// 벽에 난 창. 아랫변과 윗변의 두 끝, 그리고 두 높이.
pub struct Pane {
    pub low: UV,
    pub high: UV,
    pub y: UV,
}
pub const fn pane(a: f64, b: f64, low: f64, high: f64) -> Pane {
    Pane { low: [a, b], high: [a, b], y: [low, high] }
}
struct Front {
    /// 기관사 자리. 덮개는 여기부터 가까운 벽까지다.
    desk: f64,
    /// 덮개의 두 끝.
    cover: UV,
    panes: &'static [Pane],
    /// 비상문 구멍의 반 너비.
    exit: Option<f64>,
    header: Header,
}

const FACE: f64 = 0.92;
const WALL: f64 = 0.68;
/// 장의 앞면과 윗면.
const SILL: UV = [0.97, 0.9];

const UI: Front = Front {
    desk: 0.6,
    cover: [0.32, f64::INFINITY],
    panes: &[pane(-0.97, -0.51, 0.98, 1.7), pane(-0.38, 0.38, 0.98, 1.72), pane(0.51, 0.97, 0.98, 1.7)],
    exit: Some(0.32),
    header: Header { from: 0.7, face: FACE, under: 1.78, doors: &[[0., 0.62]], screen: Some([0.39, 0.22]), number: None },
};
const INCHEON: Front = Front {
    desk: -0.6,
    cover: [f64::NEG_INFINITY, -0.32],
    panes: &[pane(-0.97, -0.55, 0.96, 1.57), pane(-0.4, 0.4, 0.96, 1.62), pane(0.55, 0.97, 0.96, 1.57)],
    exit: Some(0.32),
    header: Header { from: 0.7, face: FACE, under: 1.7, doors: &[[0., 0.8]], screen: None, number: None },
};
const GIMPO: Front = Front {
    desk: 0.,
    cover: [-0.6, 0.6],
    panes: &[Pane { low: [-0.52, 0.52], high: [-0.66, 0.66], y: [0.98, 1.64] }],
    exit: None,
    header: Header { from: 0.7, face: FACE, under: 1.68, doors: &[[0., 1.5]], screen: Some([0.42, 0.24]), number: Some([0.56, 0.23, 0.1]) },
};

const MAGLEV: Front = Front {
    desk: 0.,
    cover: [-0.8, 0.8],
    panes: &[Pane { low: [-0.7, 0.7], high: [-0.82, 0.82], y: [0.98, 1.68] }],
    exit: None,
    header: Header { from: 0.7, face: FACE, under: 1.74, doors: &[[0., 1.7]], screen: Some([0.42, 0.24]), number: Some([0.56, 0.23, 0.1]) },
};

fn front(code: &str) -> Option<&'static Front> {
    match code {
        "Kl" => Some(&UI),
        "Kb" => Some(&INCHEON),
        "Km" => Some(&GIMPO),
        "Kp" => Some(&MAGLEV),
        _ => None,
    }
}
pub fn has_front(code: &str) -> bool {
    front(code).is_some()
}
/// 기관사 자리의 가로 위치.
pub fn desk(code: &str) -> Option<f64> {
    front(code).map(|v| v.desk)
}
/// 앞 끝에서 등이 시작하는 자리까지.
pub const LAMPS: f64 = FACE;

fn inner(f: &TrainSpec) -> f64 {
    f.width / 2. - 0.118
}

/// 창 둘레의 벽과 창마다의 깊은 테. `z`에 서고 `rise`는 바닥에서 잰 두 높이다.
pub fn wall(m: &CoachMesh, b: f64, z: f64, w: f64, rise: UV, panes: &[Pane]) {
    let [bottom, top] = rise.map(|y| b + y);
    let quad = |[x0, x1]: UV, y0: f64, [x2, x3]: UV, y1: f64| {
        m.quad(LINING, WHITE, [x0, y0, z], [x1, y0, z], [x3, y1, z], [x2, y1, z], None, None, None);
    };
    let mut from = [-w; 2];
    for p in panes {
        let [y0, y1] = p.y.map(|y| b + y);
        // 창 왼쪽 기둥은 아래위로 갈라 그려야 비스듬한 변과 맞물린다.
        quad([from[0], p.low[0]], bottom, [from[0], p.low[0]], y0);
        quad([from[0], p.low[0]], y0, [from[1], p.high[0]], y1);
        quad([from[1], p.high[0]], y1, [from[1], p.high[0]], top);
        quad(p.low, bottom, p.low, y0);
        quad(p.high, y1, p.high, top);
        from = [p.low[1], p.high[1]];
        let loop_at = |d: f64| {
            [[p.low[0], y0, z - d], [p.low[1], y0, z - d], [p.high[1], y1, z - d], [p.high[0], y1, z - d]]
        };
        m.loft(LINING, rgb(0xd5d7d6), &loop_at(0.), &loop_at(0.2), true);
        m.tube(RUBBER, DARK, &loop_at(0.), 0.014, 6., true);
    }
    // 앞 창의 높이가 달라도 마지막 기둥은 곧은 벽 끝까지다.
    let last = panes.last().unwrap();
    let [y0, y1] = last.y.map(|y| b + y);
    quad([from[0], w], bottom, [from[0], w], y0);
    quad([from[0], w], y0, [from[1], w], y1);
    quad([from[1], w], y1, [from[1], w], top);
}

/// 비상문 아래의 어두운 구멍. 접어 둔 사다리의 틀이 보인다.
fn exit(m: &CoachMesh, b: f64, nose: f64, half: f64) {
    let [z, top] = [nose + SILL[0] - 0.2, b + SILL[1]];
    m.sheet(RUBBER, rgb(0x1b1e20), &flat_at(z), -half, b, half, top, None);
    for s in SIDES {
        m.sheet(LINING, WHITE, &side_at(s * half), nose + WALL, b, nose + SILL[0], top, None);
    }
    m.box_(LINING, WHITE, [0., top + 0.01, nose + (WALL + SILL[0]) / 2.], [2. * half, 0.04, SILL[0] - WALL]);
    if !m.detailed {
        return;
    }
    let z = nose + SILL[0] - 0.05;
    for s in SIDES {
        m.rod(RAIL, STEEL, [s * (half - 0.03), b + 0.03, z], [s * (half - 0.03), b + 0.84, z], 0.012, 8., 0.012, true);
    }
    for y in [0.08, 0.32, 0.58, 0.83] {
        m.rod(RAIL, STEEL, [0.03 - half, b + y, z], [half - 0.03, b + y, z], 0.01, 8., 0.01, false);
    }
}

pub fn light_front(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    front(&f.code).unwrap().header.draw(m, f, inner(f), g.ceiling);
}

/// 창 둘레의 벽과 낮은 장. 운전대를 덮은 때에만 있다.
fn low_wall(m: &CoachMesh, f: &TrainSpec) {
    let v = front(&f.code).unwrap();
    let b = f.floor;
    let nose = -f.length / 2.;
    let w = inner(f);
    wall(m, b, nose + WALL, w, [SILL[1] - 0.02, v.header.under + 0.02], v.panes);
    if let Some(half) = v.exit {
        exit(m, b, nose, half);
    }
    let z = [nose + 0.6, nose + SILL[0]];
    let edge = v.exit.unwrap_or(v.cover[1]);
    for s in SIDES {
        // 덮개가 놓일 쪽은 비워 둔다.
        if v.exit.is_some() && s * v.desk > 0. {
            continue;
        }
        cabinet(m, b, if s < 0. { [-w, -edge] } else { [edge, w] }, z);
        if m.detailed {
            hatch(m, &flat_at(z[1] + 0.002), s * (edge + w) / 2., b + 0.5, [w - edge - 0.08, 0.68], [-s * 0.12, 0.05]);
        }
    }
    if m.detailed && f.code == "Km" {
        extinguisher(m, 0.17 - w, b + 0.42, z[1] + 0.004);
        for s in SIDES {
            let y = b + 0.62;
            m.rod(RAIL, STEEL, [s * w, y, z[1] + 0.07], [s * (w - 0.42), y, z[1] + 0.07], 0.015, 8., 0.015, true);
        }
    }
}

/// 아무도 몰지 않는 칸의 앞창 둘레와 운전대를 덮은 장. 손으로 몰 때는 화면과 계기를 가리지
/// 않게 모두 치운다. 연 모습은 사진이 없어 추정이다.
pub fn light_cover(m: &CoachMesh, f: &TrainSpec) {
    low_wall(m, f);
    let v = front(&f.code).unwrap();
    let b = f.floor;
    let nose = -f.length / 2.;
    let w = inner(f);
    let x = v.cover.map(|x| js::max(-w, js::min(w, x)));
    let z = [nose + 0.6, nose + SILL[0] + 0.01];
    cabinet(m, b, x, z);
    if !m.detailed {
        return;
    }
    let [mid, width] = [(x[0] + x[1]) / 2., x[1] - x[0]];
    let face = flat_at(z[1] + 0.002);
    match &*f.code {
        "Kb" => {
            // 무릎이 들어가는 어두운 자리.
            m.round(RUBBER, rgb(0x2a2e31), &face, mid, b + 0.35, width - 0.24, 0.46, 0.02, 3.);
            m.ring(RAIL, SEAM, &face, mid, b + 0.73, width - 0.08, 0.2, 0.012, 0.005);
        }
        "Km" | "Kp" => {
            m.ring(RAIL, SEAM, &face, mid, b + 0.75, width - 0.1, 0.24, 0.02, 0.005);
            for s in SIDES {
                m.ring(RAIL, SEAM, &face, mid + s * width / 4., b + 0.35, width / 2. - 0.02, 0.44, 0.008, 0.004);
            }
        }
        _ => hatch(m, &face, mid, b + 0.5, [width - 0.08, 0.68], [0.12, 0.05]),
    }
    // 비상 운전대라고 적은 띠와 붉은 주의 글.
    let band = if f.code == "Kp" { rgb(0x2f6fb4) } else { rgb(0xd9bf2a) };
    m.box_(STICKER, band, [mid, b + 0.932, z[1] - 0.08], [js::min(0.5, width - 0.1), 0.003, 0.045]);
    m.sticker(STICKER, PLACARD.staff, &face, mid, b + 0.8, 0.2, 0.08);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;

    #[test]
    fn windows_stay_inside_the_wall_and_do_not_touch() {
        for code in ["Kl", "Kb", "Km", "Kp"] {
            let f = get_train_spec(code, None);
            let v = front(code).unwrap();
            let w = inner(&f);
            let mut edge = -w;
            for p in v.panes {
                let [a, b] = [js::min(p.low[0], p.high[0]), js::max(p.low[1], p.high[1])];
                assert!(a > edge + 0.05 && b < w - 0.05, "{code}: {a} {b} in {w}");
                assert!(p.y[0] > SILL[1] && p.y[1] < v.header.under, "{code}");
                edge = b;
            }
            assert!(js::abs(v.desk) + 0.4 < w && v.desk > v.cover[0] && v.desk < v.cover[1], "{code}");
        }
    }
}
