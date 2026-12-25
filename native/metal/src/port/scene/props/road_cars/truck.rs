//! 국내 1톤급 후륜구동 평상형 트럭. 전장은 5.155 m, 축거 2.640 m,
//! 바닥 높이는 0.780 m이다. 등과 장식, 패널 분할은 일반화한 형상이다.
use super::*;
use common::{arched_body, bevel, cabin, quad};
use wheels::WheelKind;

const FRONT: f64 = 1.388;
const REAR: f64 = FRONT - 2.64;
const HALF: f64 = 5.155 / 2.;
const TYRE_F: f64 = 0.323;
const TYRE_R: f64 = 0.278;
const BED: f64 = 0.780;
const RAIL: f64 = BED + 0.355;
const FRAME: i32 = 0x363c42;
const ZINC: i32 = 0x868e95;

pub(super) fn build(kit: &RoadKit, distant: bool) {
    cab(kit, distant);
    load_bed(kit, distant);
    chassis(kit, distant);
    wheels::axle(kit, distant, FRONT, TYRE_F, 0.860, 0.195, WheelKind::Steel);
    wheels::axle(kit, distant, REAR, TYRE_R, 0.860, 0.145, WheelKind::Dual);

    // 제동 시 겹쳐지는 발광판의 안쪽 끝은 z=-2.575. 미등과 1 mm 겹친다.
    for s in [-1., 1.] {
        parts::head(kit, distant, [s * 0.625, 0.761, 2.504], 0.195, 0.167);
        parts::tail(kit, distant, [s * 0.630, 0.603, -2.576], 0.260, 0.105);
        parts::mirror(kit, distant, [s * 0.925, 1.387, 1.995], [0.157, 0.250, 0.132]);
    }
    parts::plate(kit, distant, [0., 0.514, HALF], 11.);
    parts::plate(kit, distant, [0., 0.575, -HALF], 11.);
}

fn cab(kit: &RoadKit, distant: bool) {
    kit_macros!(kit);
    let sections = [
        [0.281, 0.811, 0.465, 2.506, 0.130, 0.065],
        [0.338, 0.860, 0.425, 2.564, 0.146, 0.077],
        [0.570, 0.866, 0.416, 2.564, 0.146, 0.077],
        [0.628, 0.870, 0.411, 2.488, 0.120, 0.080],
        [0.925, 0.870, 0.411, 2.488, 0.120, 0.080],
        [1.085, 0.852, 0.418, 2.416, 0.126, 0.075],
        [1.121, 0.829, 0.460, 2.390, 0.100, 0.075],
    ];
    let low = [sections[0], sections[2], sections[3], sections[4], sections[6]];
    arched_body(
        kit,
        distant,
        PAINT,
        if distant { &low } else { &sections },
        &[[FRONT, TYRE_F, 0.641]],
    );
    // 작은 뒤 쪽창, 높은 지붕과 넓은 앞유리. 좌석 머리받침은 기존 유리 타일의 일부다.
    cabin(
        kit,
        distant,
        PAINT,
        &[
            [1.121, 0.829, 0.460, 2.390, 0.638, 2.217],
            [1.855, 0.747, 0.503, 1.874, 0.668, 1.733],
            [1.970, 0.642, 0.546, 1.720, 0., 0.],
        ],
        &[0.917],
    );

    if distant {
        return;
    }
    // 짧은 앞면의 범퍼와 냉각 공기 흡입구. 부품의 앞면을 번호판보다 안쪽에 둔다.
    end!(2.566, 0., 0.343, 1.031, 0.109, TRIM, 0., 18.);
    end!(2.569, 0., 0.367, 1.020, 0.012, FRAME);
    end!(2.569, 0., 0.408, 1.020, 0.012, FRAME);
    end!(2.490, 0., 0.911, 0.998, 0.010, FRAME);
    end!(2.493, 0., 0.900, 0.998, 0.011, CHROME);
    end!(2.491, 0., 0.632, 1.451, 0.008, FRAME);

    for s in [-1., 1.] {
        end!(2.567, s * 0.622, 0.361, 0.183, 0.094, TRIM);
        end!(2.570, s * 0.622, 0.381, 0.130, 0.047, 0xd5e7ed, 0.57);
        let lamp = |x: f64, y, z| [s * x, y, z];
        quad(
            kit,
            TRIM,
            [
                lamp(0.496, 0.653, 2.491),
                lamp(0.741, 0.653, 2.491),
                lamp(0.737, 0.917, 2.491),
                lamp(0.537, 0.902, 2.491),
            ],
            [0., 0., 1.],
        );
        end!(2.494, s * 0.629, 0.853, 0.174, 0.044, 0xf6a13f, 0.46);
        // 앞창 위에서 두 날과 링크가 같은 기울기로 놓인다.
        let glass = |x: f64, y: f64, lift: f64| [s * 0.312 + x, y, 2.390 - (y - 1.121) * 0.516 / 0.734 + lift];
        panel!(
            glass(-0.266, 1.173, 0.007),
            glass(0.266, 1.196, 0.007),
            glass(0.266, 1.211, 0.007),
            glass(-0.266, 1.188, 0.007),
            RUBBER
        );
        panel!(
            glass(0.202, 1.126, 0.012),
            glass(0.239, 1.126, 0.012),
            glass(0.011, 1.196, 0.012),
            glass(-0.026, 1.196, 0.012),
            TRIM
        );
        side!(s * 0.872, 2.268, 0.841, 0.102, 0.044, 0xea9f44, 0.32);
        // 문 양쪽 선을 차체의 경사에 맞추고 바퀴 위의 오목한 부분은 비워 둔다.
        for band in sections[1..].windows(2) {
            let edge = |row: [f64; 6], z| [s * (row[1] + 0.0025), row[0], z];
            for z in [0.917, 2.177] {
                let (a, b) = (band[0], band[1]);
                quad(
                    kit,
                    FRAME,
                    [edge(a, z), edge(a, z + 0.009), edge(b, z + 0.009), edge(b, z)],
                    [s, 0., 0.],
                );
            }
        }
        side!(s * 0.873, 0.659, 0.709, 0.183, 0.122, FRAME);
        for j in 0..3 {
            side!(s * 0.875, 0.659, 0.729 + 0.036 * j as f64, 0.155, 0.012, 0x676e74);
        }
        bevel(kit, false, TRIM, [s * 0.862, 1.012, 1.059], [0.028, 0.076, 0.164], 0.012);
        side!(s * 0.878, 1.059, 1.005, 0.128, 0.026, ZINC);
        // 앞문 발판. 휠 아치의 가장 앞쪽보다 앞에 위치한다.
        bevel(kit, false, TRIM, [s * 0.850, 0.326, 1.997], [0.083, 0.060, 0.341], 0.017);
        side!(s * 0.893, 1.997, 0.331, 0.309, 0.010, ZINC);
    }
}

// The gate is a shallow folded sheet, with its rolled edge facing out.
// Keep the inner skin too: the deck is visible from overhead at both distances.
fn gate(kit: &RoadKit, distant: bool, center: [f64; 2], out: [f64; 2], width: f64) {
    let [x, z] = center;
    let [nx, nz] = out;
    let at = |side: f64, y: f64, d: f64| [x + nz * side * width * 0.5 + nx * d, y, z - nx * side * width * 0.5 + nz * d];
    let span = |[y, d]: [f64; 2], [h, e]: [f64; 2], normal: Point, color| {
        quad(kit, color, [at(-1., y, d), at(1., y, d), at(1., h, e), at(-1., h, e)], normal)
    };
    span([BED, 0.], [BED, 0.041], [0., -1., 0.], PAINT);
    span([RAIL, 0.], [RAIL, 0.041], [0., 1., 0.], PAINT);
    let flat = [[BED, 0.041], [RAIL, 0.041]];
    let fold = [
        [BED, 0.041],
        [0.832, 0.041],
        [0.848, 0.030],
        [0.929, 0.030],
        [0.943, 0.041],
        [0.976, 0.041],
        [0.990, 0.030],
        [1.065, 0.030],
        [1.084, 0.041],
        [RAIL, 0.041],
    ];
    let profile: &[[f64; 2]] = if distant { &flat } else { &fold };
    for pair in profile.windows(2) {
        span([pair[0][0], 0.], [pair[1][0], 0.], [-nx, 0., -nz], ZINC);
        span(pair[0], pair[1], [nx, 0., nz], PAINT);
        for s in [-1., 1.] {
            let point = |j: usize, d| at(s, pair[j][0], d);
            quad(
                kit,
                PAINT,
                [point(0, 0.), point(0, pair[0][1]), point(1, pair[1][1]), point(1, 0.)],
                [s * nz, 0., -s * nx],
            );
        }
    }
}

fn load_bed(kit: &RoadKit, distant: bool) {
    kit_macros!(kit);
    // Rail length 2.86 m. The loading floor spans the 1.63 m between the gates.
    let back = -2.543;
    let front = 0.317;
    let middle = (back + front) * 0.5;
    bevel(kit, distant, 0x989ea3, [0., BED - 0.052, middle], [1.712, 0.104, front - back], 0.);
    for s in [-1., 1.] {
        gate(kit, distant, [s * 0.815, middle], [s, 0.], 2.768);
        gate(kit, distant, [0., middle + s * 1.389], [0., s], 1.712);
    }
    // Cab guard is mounted to the fixed front wall, leaving a slot behind the glass.
    for s in [-1., 1.] {
        bevel(kit, distant, PAINT, [s * 0.717, 1.458, 0.328], [0.067, 0.646, 0.074], 0.008);
    }
    bevel(kit, distant, PAINT, [0., 1.813, 0.328], [1.501, 0.064, 0.074], 0.008);
    bevel(kit, distant, ZINC, [0., 1.263, 0.3115], [1.367, 0.256, 0.039], 0.);
    if distant {
        return;
    }

    // Three narrow bars divide the rear window into four openings.
    for x in [-0.343, 0., 0.343] {
        bevel(kit, false, PAINT, [x, 1.586, 0.3115], [0.028, 0.390, 0.039], 0.);
    }
    // Low pressings across the open deck catch light from above.
    for j in -7..=7 {
        let x = 0.106 * j as f64;
        let p = |d: f64, h, z| [x + d, BED + h, z];
        for (a, b, c, d) in [
            (-0.029, 0., -0.018, 0.009),
            (-0.018, 0.009, 0.018, 0.009),
            (0.018, 0.009, 0.029, 0.),
        ] {
            quad(
                kit,
                ZINC,
                [p(a, b, -2.502), p(c, d, -2.502), p(c, d, 0.276), p(a, b, 0.276)],
                [0., 1., 0.],
            );
        }
    }
    for s in [-1., 1.] {
        // Rolled rail, hinges, tie-downs, side markers and tailgate latches.
        side!(s * 0.858, middle, 1.108, 2.764, 0.026, FRAME);
        side!(s * 0.858, middle, 0.947, 2.751, 0.012, CHROME);
        for j in -2..=2 {
            let z = middle + j as f64 * 0.635;
            side!(s * 0.859, z, 0.720, 0.084, 0.113, ZINC);
            side!(s * 0.861, z, 0.765, 0.118, 0.026, FRAME);
            side!(s * 0.863, z, 0.775, 0.118, 0.009, CHROME);
            side!(s * 0.858, z, 0.689, 0.046, 0.042, FRAME);
        }
        for z in [-2.159, -0.067] {
            side!(s * 0.858, z, 0.699, 0.159, 0.058, TRIM);
            side!(s * 0.860, z, 0.706, 0.141, 0.044, 0xf6aa40, 0.26);
        }
        end!(-2.546, s * 0.697, 0.905, 0.118, 0.111, FRAME);
        end!(-2.549, s * 0.697, 0.964, 0.092, 0.024, CHROME);
        end!(-2.546, s * 0.536, 0.730, 0.107, 0.092, ZINC);
        end!(-2.550, s * 0.536, 0.768, 0.156, 0.024, FRAME);
    }
    end!(-2.545, 0., 1.108, 1.693, 0.026, FRAME);
    end!(-2.545, 0., 0.944, 1.134, 0.018, CHROME);
}

fn chassis(kit: &RoadKit, distant: bool) {
    kit_macros!(kit);
    // Rear lamp carrier and the stamped plate recess stay between the rear tyres
    // and tailgate, independent of the separately switched brake overlay.
    bevel(kit, distant, TRIM, [0., 0.567, -2.494], [1.655, 0.218, 0.128], 0.012);
    if distant {
        bevel(kit, true, FRAME, [0., 0.509, -0.995], [1.028, 0.334, 2.861], 0.);
        return;
    }
    for (y, z, depth) in [(0.514, 2.565, 0.008), (0.575, -2.560, 0.018)] {
        bevel(kit, false, TRIM, [0., y, z], [0.558, 0.127, depth], 0.003);
    }

    for s in [-1., 1.] {
        bevel(kit, false, FRAME, [s * 0.410, 0.524, -1.001], [0.093, 0.202, 2.886], 0.010);
        // Separate rear splash guards, not a skirt covering the twin tyres.
        bevel(kit, false, RUBBER, [s * 0.696, 0.393, REAR - 0.338], [0.339, 0.568, 0.027], 0.006);
        end!(REAR - 0.354, s * 0.696, 0.588, 0.323, 0.042, ZINC);
        end!(REAR - 0.355, s * 0.696, 0.127, 0.277, 0.010, FRAME);
        end!(-2.561, s * 0.790, 0.554, 0.044, 0.094, 0xf19a2f, 0.54);
    }
    // Cross members sit above the tyre crown, with an open gap to the deck.
    for z in [-2.333, -1.671, -0.799, 0.186] {
        bevel(kit, false, ZINC, [0., 0.650, z], [1.561, 0.052, 0.069], 0.);
    }
    bevel(kit, false, FRAME, [0., TYRE_R, REAR], [1.052, 0.096, 0.109], 0.027);
    bevel(kit, false, TRIM, [0., TYRE_R, REAR], [0.245, 0.197, 0.241], 0.080);
    for s in [-1., 1.] {
        for (y, len) in [(0.344, 1.144), (0.369, 0.902), (0.394, 0.703)] {
            bevel(kit, false, FRAME, [s * 0.410, y, REAR], [0.067, 0.023, len], 0.);
        }
        bevel(kit, false, TRIM, [s * 0.410, 0.356, REAR], [0.081, 0.109, 0.095], 0.);
        for z in [REAR + 0.534, REAR - 0.534] {
            bevel(kit, false, TRIM, [s * 0.410, 0.396, z], [0.076, 0.127, 0.068], 0.);
        }
    }
    // A shallow locker and a strapped tank on opposite sides of the frame.
    bevel(kit, false, FRAME, [0.625, 0.469, -0.293], [0.357, 0.265, 0.635], 0.023);
    side!(0.805, -0.293, 0.355, 0.562, 0.215, ZINC);
    side!(0.807, -0.293, 0.527, 0.091, 0.021, TRIM);
    bevel(kit, false, TRIM, [-0.618, 0.447, -0.271], [0.342, 0.299, 0.819], 0.077);
    for z in [-0.518, -0.027] {
        bevel(kit, false, ZINC, [-0.618, 0.448, z], [0.348, 0.313, 0.036], 0.007);
    }
}
