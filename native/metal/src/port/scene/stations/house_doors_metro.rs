//! Ways in at stations of Lines 2 and 6 to 9, Incheon Line 1 and the light
//! rail lines whose model has a door or street stairs of its own.
//!
//! The map has no exits at these stations, so one was made up for each, and a
//! green glass canopy stood on the pavement beside the building. The photographs
//! named below show no such canopy. No web counterpart.
use crate::material::WEB_LOOK;
use crate::scene::subway_entrances::Entrance;

/// Station, start of the codes of the lines that draw its door, and the place:
/// x, z and the way in. The front edge lies 2.3 m before a door in a wall or
/// 1.7 m before the lowest step, worked out from the plans of the models. On
/// other lines the canopy stays, because nothing else shows the way in there.
const DOORS: [(&str, &[&str], [f64; 3]); 23] = [
    // Steps of the glass house (23383, 23385, 28291).
    ("신답", &["K2S"], [6138.32, -424.91, -1.0097]),
    // Door in the shops under the platforms (28309, 28310, 28314). The bay is an estimate.
    ("잠실나루", &["K2"], [11113.2, 4986.1, -1.1565]),
    // Arch of exit 1 (23805, 23827).
    ("자양", &["K7"], [7879.29, 3783.2, -0.3563]),
    // Stairs of exit 5, beside its pillar (43450, 43452).
    ("남위례", &["K8"], [14289.03, 11434.65, -2.1296]),
    // Glass lobby of exit 1 (20095, 25820, 32433).
    ("개화", &["K9"], [-15882.3, -1397.6, -1.2224]),
    // Door of exit 1 at the west front (45518, 27065). On Line 6 the mapped block
    // of the house stands there, and a canopy would be inside its wall.
    ("신내", &["K6", "Kf"], [11049.81, -5175.22, 1.4993]),
    // Between the columns of the front (25925, 26008, 41304).
    ("계양", &["Ka", "Ke"], [-21361.66, -598.28, -3.1349]),
    // Covered stairs of exit 2 (31116). The run of the flight is an estimate.
    ("의정부시청", &["Kj"], [5037., -19199.46, -3.0826]),
    // The one flight of exit 1 at these four, drawn by uline_street.rs.
    // 46003, 46004, 46006.
    ("동오", &["Kj"], [6963.52, -19881.02, 2.3504]),
    // 44740, 44743, 44746.
    ("새말", &["Kj"], [7605.8, -20297.31, -1.2924]),
    // 23834, 24780, 31137.
    ("경기도청북부청사", &["Kj"], [8255.05, -20490.75, 1.8531]),
    // 43846, 43847, 43853.
    ("탑석", &["Kj"], [9805.08, -18615.06, 0.2931]),
    // The one flight of exit 1 (31141).
    ("효자", &["Kj"], [8756.3, -20848.08, 1.9657]),
    // Covered stairs of the EverLine (everline_access.rs), one of each station.
    // 19053.
    ("지석", &["Kk"], [14045.95, 32908.42, -0.9401]),
    // 19054, 25458, 46449.
    ("어정", &["Kk"], [14647.28, 32282.13, -1.1318]),
    // 25479, 46481.
    ("동백", &["Kk"], [15457.02, 32951.29, -2.6237]),
    // 19055.
    ("초당", &["Kk"], [16035.1, 33888.61, -2.4773]),
    // 19056.
    ("삼가", &["Kk"], [16799.75, 35976.01, -2.3178]),
    // 19057.
    ("시청·용인대", &["Kk"], [17734.35, 36267.2, 1.6589]),
    // 8655, 19079, 55204.
    ("용인중앙시장", &["Kk"], [20439.01, 36400.21, -1.5557]),
    // 19060, 47011.
    ("보평", &["Kk"], [21277.64, 34096.41, -2.9055]),
    // 25074, 47026.
    ("둔전", &["Kk"], [20848.75, 33148.94, -0.0819]),
    // 19061, 46620.
    ("전대·에버랜드", &["Kk"], [21409.35, 31084.73, -2.2606]),
];

/// Geomam has two ways in. The made-up one stands for the canopy of Incheon Line
/// 2 beside its viaduct (46869). This is the door of the airport railway hall
/// (24479, 42456, 42747). Both lines draw that hall, each in its own scene
/// (`crossing_line::station_beside`), and a canopy would stand inside its glass front.
const HALL: &str = "+검암 A07";
const HALL_DOOR: [f64; 3] = [-26901.08, -325.07, -3.0994];
/// 건대입구 2번. 자료는 동쪽으로 들어간다고 적었으나 실제 계단은 역 동쪽 네거리를 보고 입을 벌리고, 고가를
/// 왼쪽에 두고 역 쪽인 서쪽으로 오른다(1378, 20076, 21306, 23999). `line2_exits`의 계단도 그렇게 오른다.
/// 자료대로면 들어가는 자리가 계단의 옆벽 안이라 거리에서 닿지 못한다.
/// 5번도 자료가 거꾸로다. 고가 건너편에서 2번과 나란히, 네거리 쪽 발치에서 서쪽으로 오른다(7603, 20076, 21305,
/// 21307, 21308). 둘 다 돌려 놓으면 왼쪽과 오른쪽이 바뀌므로 앞바닥의 두 옆 폭도 바꾼다.
const KONKUK: [(&str, [f64; 3]); 2] = [("3401331716", [8167.75, 2869.14, -1.9706]), ("3401331717", [8160.44, 2897.79, -1.9706])];
pub fn hall_door(line: &str, e: &Entrance) -> bool {
    e.node == HALL && (line.starts_with("Ke") || line.starts_with("Kb"))
}

/// Whether the station of this line shows the way in itself. The made-up exits
/// have no number.
pub fn built(line: &str, station: &str, exit: &str) -> bool {
    !WEB_LOOK && exit.is_empty() && DOORS.iter().any(|(name, lines, _)| *name == station && lines.iter().any(|code| line.starts_with(code)))
}
pub fn settle(all: &mut Vec<Entrance<'static>>) {
    if WEB_LOOK {
        return;
    }
    for e in all.iter_mut().filter(|e| e.node.starts_with('+')) {
        if let Some((_, _, [x, z, yaw])) = DOORS.iter().find(|(name, ..)| *name == e.station) {
            (e.x, e.z, e.yaw) = (*x, *z, *yaw);
        }
    }
    for (node, [x, z, yaw]) in KONKUK {
        for e in all.iter_mut().filter(|e| e.node == node) {
            (e.x, e.z, e.yaw) = (x, z, yaw);
            e.apron.swap(0, 1);
        }
    }
    let [x, z, yaw] = HALL_DOOR;
    all.push(Entrance {
        x,
        z,
        yaw,
        width: 3.16,
        length: 7.5,
        roof: "glass",
        wall: "glass",
        exit: "",
        node: HALL,
        station: "검암",
        en: "Geomam",
        tint: 9746865,
        above: true,
        curb: false,
        apron: [1.2, 1.2, 3., 1.2],
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn every_door_is_one_entrance() {
        for (station, lines, [x, z, _]) in DOORS.iter().filter(|_| !WEB_LOOK) {
            let mine: Vec<_> = entrances().filter(|e| e.station == *station && e.exit.is_empty()).collect();
            assert!(mine.len() == 1 && (mine[0].x, mine[0].z) == (*x, *z) && mine[0].above, "{station}");
            assert!(lines.iter().all(|line| built(line, station, "")), "{station}");
        }
        let geomam: Vec<_> = entrances().filter(|e| e.station == "검암").collect();
        for line in ["Ke", "Kb"] {
            assert!(WEB_LOOK || geomam.len() == 2 && geomam.iter().filter(|e| hall_door(line, e)).count() == 1, "{line}");
        }
        assert!(!geomam.iter().any(|e| hall_door("Ka", e)));
        assert!(!built("K6", "석계", "") && !built("K2", "한양대", "1"));
    }

    /// 건대입구 2번과 5번의 바깥 끝이 `line2_exits` 계단의 발치에 있고, 들어가는 쪽이 오르는 쪽이다.
    #[test]
    fn the_ways_in_at_konkuk_follow_the_stairs() {
        let stairs: [(&str, [f64; 2], [f64; 2]); 2] = [("2", [8171.2, 2870.6], [8124., 2850.]), ("5", [8163.3, 2899.], [8138.7, 2889.5])];
        for (exit, foot, landing) in stairs {
            if WEB_LOOK {
                continue;
            }
            let e = entrances().find(|e| e.station == "건대입구" && e.exit == exit).unwrap();
            let (s, c) = (e.yaw.sin(), e.yaw.cos());
            let front: [f64; 2] = [e.x - s * e.length / 2., e.z - c * e.length / 2.];
            assert!((front[0] - foot[0]).hypot(front[1] - foot[1]) < 0.1, "{exit}: {front:?}");
            let (dx, dz): (f64, f64) = (landing[0] - foot[0], landing[1] - foot[1]);
            assert!((dx * s + dz * c) / dx.hypot(dz) > 0.99, "{exit}");
        }
    }
}
