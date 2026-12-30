//! Walls beyond the side tracks that the map lays beside the running line, on lines fixed on
//! the map. A distance from the own road would put them on those tracks.
//!   The ribs between Cheongnyangni and Hoegi stand right behind a siding (xd6NO3G6Lh8 3153 to
//!   3174 s), by the gauge of its rails some 3 m from it.
//!   The green net south of Jeongok stands beyond the two tracks of the yard and their trough
//!   (28714, 28756), 6 to 8 m from the outer one.
//!   The pale sheets before Sungkyunkwan University (2535) stand outside the road to Seoul, 5.2 m
//!   from it. A course down the line off the shared map draws that road up to 15 m nearer.
//!   The grey sheets beside the depot of Yongdap draw back behind its leads (0bzcHL8UghU 117 s).
//!   No photograph shows the wall between Daegok and Neunggok. It is placed by the map only.
use super::oido_walls::between;
use super::wayside::{cross_section, road_axes};
use crate::course::Course;
use crate::js;
use crate::lines::mix;
use crate::material::WEB_LOOK;

struct Row {
    /// The leg of the line, in the order of the trains down it.
    leg: [&'static str; 2],
    style: &'static str,
    /// Metres from the first station to the first point.
    from: f64,
    /// Whether the points of a station are drawn by its plan there, which leads further out.
    plan: bool,
    points: &'static [[f64; 2]],
}
#[rustfmt::skip]
const ROWS: [Row; 5] = [
    Row {
        leg: ["청량리", "회기"],
        style: "cutRib",
        from: 395.,
        plan: false,
        points: &[
            [6426.0, -1954.3], [6433.7, -1967.3], [6441.4, -1980.3], [6449.0, -1993.0], [6457.0, -2005.7],
            [6464.9, -2018.5], [6472.9, -2031.0], [6481.1, -2043.5], [6488.8, -2056.6], [6496.4, -2069.6],
            [6504.2, -2082.3], [6512.3, -2095.3], [6519.6, -2107.4], [6527.9, -2120.7], [6535.9, -2133.1],
            [6543.9, -2145.8], [6551.9, -2158.5], [6560.0, -2171.1], [6568.2, -2183.4], [6576.4, -2195.9],
            [6584.7, -2208.4], [6593.1, -2220.2], [6602.1, -2232.2], [6610.8, -2243.6], [6620.0, -2255.4],
            [6629.3, -2267.2], [6638.7, -2278.1], [6648.6, -2289.3], [6658.5, -2300.3], [6668.6, -2311.4],
            [6678.7, -2322.5], [6692.1, -2336.1],
        ],
    },
    Row {
        leg: ["전곡", "청산"],
        style: "farFence",
        from: 60.,
        plan: false,
        points: &[
            [8296.1, -50823.7], [8299.4, -50816.4], [8302.6, -50809.0], [8305.8, -50801.7], [8309.1, -50794.4],
            [8311.8, -50788.5], [8314.8, -50782.3], [8318.2, -50775.0], [8322.3, -50768.0], [8326.5, -50760.6],
            [8330.6, -50753.6], [8334.7, -50746.6], [8337.3, -50743.1], [8342.8, -50736.2], [8348.0, -50729.2],
            [8353.6, -50720.2], [8357.9, -50713.2], [8361.6, -50706.0], [8365.5, -50698.4], [8369.5, -50691.4],
            [8373.7, -50684.4], [8377.6, -50677.3], [8381.0, -50670.0], [8384.0, -50662.6], [8387.0, -50654.7],
            [8389.9, -50647.3], [8392.9, -50639.8],
        ],
    },
    Row {
        leg: ["대곡", "능곡"],
        style: "greyFar",
        from: 950.,
        plan: false,
        points: &[
            [-14448.0, -6465.5], [-14437.9, -6448.3], [-14427.2, -6431.6], [-14416.1, -6415.7], [-14404.2, -6399.8],
            [-14392.0, -6383.9], [-14379.6, -6368.8], [-14366.6, -6353.6], [-14353.3, -6339.1], [-14339.6, -6324.5],
            [-14326.0, -6309.9], [-14312.2, -6295.4], [-14298.4, -6280.9], [-14284.4, -6266.7], [-14270.3, -6252.5],
            [-14256.2, -6238.3], [-14242.3, -6224.4], [-14228.2, -6210.2], [-14213.8, -6196.3], [-14199.2, -6182.6],
            [-14184.3, -6170.0], [-14169.1, -6157.0], [-14153.9, -6143.9],
        ],
    },
    Row {
        leg: ["용답", "신답"],
        style: "greyTall",
        from: 620.,
        plan: false,
        points: &[
            [6226.3, -194.0], [6222.6, -202.3], [6219.2, -210.1], [6215.9, -217.5], [6212.5, -224.9],
            [6208.9, -232.9], [6205.6, -240.3], [6202.4, -247.6], [6199.0, -255.0], [6195.8, -262.3],
            [6192.5, -269.7], [6189.2, -277.1], [6185.9, -284.4], [6182.6, -291.7], [6179.4, -299.0],
            [6176.0, -306.4], [6172.6, -313.9], [6169.3, -321.2], [6165.9, -328.5], [6162.6, -335.7],
            [6158.6, -343.1], [6154.4, -349.9], [6150.1, -356.7], [6146.0, -363.4], [6142.3, -370.5],
        ],
    },
    Row {
        leg: ["의왕", "성균관대"],
        style: "patchTall",
        from: 2956.,
        plan: true,
        points: &[
            [-983.8, 29455.5], [-972.0, 29457.2], [-960.0, 29459.0], [-948.1, 29460.7], [-936.3, 29462.5],
            [-924.4, 29464.2], [-912.5, 29465.9], [-900.7, 29467.7], [-888.8, 29469.4], [-876.9, 29471.1],
            [-865.0, 29472.9], [-853.2, 29474.6], [-841.3, 29476.3], [-829.4, 29478.1], [-817.5, 29479.8],
            [-805.7, 29481.5], [-793.8, 29483.2], [-781.9, 29485.0], [-770.1, 29486.7], [-758.2, 29488.4],
            [-746.3, 29490.2], [-734.6, 29491.9], [-722.7, 29493.7], [-710.8, 29495.5], [-698.9, 29497.2],
            [-687.1, 29499.0],
        ],
    },
];

/// 한 줄을 선형에서 본 것.
#[derive(Default)]
struct Line {
    /// Distance along the course and offset, in the order of the course.
    pins: Vec<[f64; 2]>,
    /// 같은 차례로, 지도 위의 그 점들. 역의 배치에서 띄우는 줄(`plan`)은 배치의 좌표만 쓰므로 비어 있다.
    points: Vec<[f64; 2]>,
}
impl Line {
    /// `d`의 단면이 지도의 점을 이은 선과 만나는 자리. 배치의 좌표로 이으면 안 된다. 배치를 땅으로 옮기는 거리(warp.rs)가 두 점
    /// 사이에서 고르게 바뀌지 않으면 벽이 그만큼 선로 쪽으로 휜다. 경춘선의 상행이 경의중앙선을 떠나는 자리에서 0.2 m였다.
    fn at(&self, c: &Course, d: f64) -> Option<f64> {
        if self.points.is_empty() {
            return between(&self.pins, d);
        }
        if d < self.pins.first()?[0] || d > self.pins.last()?[0] {
            return None;
        }
        let i = self.pins.partition_point(|p| p[0] < d).clamp(1, self.pins.len() - 1);
        let p = c.frame(d);
        // 단면에서 앞으로 간 거리와 오른쪽으로 간 거리.
        let seen = |[x, z]: [f64; 2]| [(x - p.x) * p.dx + (z - p.z) * p.dz, (z - p.z) * p.dx - (x - p.x) * p.dz];
        let ([a, x], [b, y]) = (seen(self.points[i - 1]), seen(self.points[i]));
        let t = if js::abs(b - a) > 1e-9 { (-a / (b - a)).clamp(0., 1.) } else { 0. };
        Some(p.flat(mix(x, y, t)) * c.layout_sign(d))
    }
}
struct Pins([Line; 5]);
fn pins(c: &Course) -> Pins {
    Pins(ROWS.map(|row| {
        let [Some(st), Some(_)] = row.leg.map(|name| c.stations.iter().find(|s| !WEB_LOOK && s.stop.name == name)) else { return Line::default() };
        let mut near = st.d + c.dir * row.from;
        let mut out: Vec<([f64; 2], [f64; 2])> = vec![];
        for point in row.points {
            let (d, x) = cross_section(c, point[0], point[1], near);
            near = d;
            out.push(([d, x], *point));
        }
        js::sort_by(&mut out, |a, b| a.0[0] - b.0[0]);
        let (pins, points): (Vec<_>, Vec<_>) = out.into_iter().unzip();
        if row.plan { Line { pins: off_roads(c, pins), points: vec![] } } else { Line { pins, points } }
    }))
}
/// The pins of a wall, further out where the roads that the course draws come too near.
pub(super) fn off_roads(c: &Course, pins: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    /// Behind the masts and the trough on the shoulder, as `BEHIND_TROUGH` of `verge.rs`.
    const ROOM: f64 = 3.46;
    const STEP: f64 = 4.;
    /// How far it looks along the line, in steps, and how fast the wall moves out, est.
    const AHEAD: usize = 10;
    const FLARE: f64 = 0.3;
    let (Some(&[a, _]), Some(&[z, _])) = (pins.first(), pins.last()) else { return pins };
    let side = js::sign(pins.iter().map(|p| p[1]).sum());
    let count = js::max(1., js::ceil((z - a) / STEP));
    let step = (z - a) / count;
    let need: Vec<f64> =
        (0..=count as usize + 2 * AHEAD)
            .map(|i| a + (i as f64 - AHEAD as f64) * step)
            .map(|d| {
                if (0. ..=c.length).contains(&d) {
                    ROOM + road_axes(c, d, true).into_iter().map(|x| x * side).fold(0., js::max)
                } else {
                    0.
                }
            })
            .collect();
    (0..=count as usize)
        .map(|i| {
            let d = if i == count as usize { z } else { a + i as f64 * step };
            let own = between(&pins, d).unwrap_or(0.) * side;
            let far = need[i..=i + 2 * AHEAD].iter().enumerate().map(|(k, x)| x - FLARE * step * js::abs(k as f64 - AHEAD as f64));
            [d, side * far.fold(own, js::max)]
        })
        .collect()
}
/// Where the foot of a barrier of this style stands at `d`, if a side track lies before it.
pub(super) fn foot(c: &Course, style: &str, d: f64) -> Option<f64> {
    let all = &c.memo.peek(|| pins(c)).0;
    ROWS.iter().zip(all).filter(|(row, _)| row.style == style).find_map(|(_, line)| line.at(c, d))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::verge::{barriers, stands_at};
    use crate::seoul::network::{Database, departure};
    use crate::seoul::{city, pack};

    /// Each stands right behind the last of the side tracks, for the trains of every line and
    /// of both directions.
    #[test]
    fn walls_stand_beyond_the_side_tracks_of_the_map() {
        // Only the app has them there.
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let yards = pack::yards();
        let mut wrong: Vec<String> = vec![];
        // Line, first station, style, how many, and the distance from the nearest track.
        let rows: [(&str, &str, &str, usize, [f64; 2]); 7] = [
            ("Kc", "청량리", "cutRib", 2, [2.9_f64, 4.0_f64]),
            ("Kf", "청량리", "cutRib", 2, [2.9_f64, 4.0_f64]),
            ("Kc", "대곡", "greyFar", 1, [2.9_f64, 4.0_f64]),
            ("Ki", "대곡", "greyFar", 1, [2.9_f64, 4.0_f64]),
            ("K1", "전곡", "farFence", 1, [5.9_f64, 7.7_f64]),
            ("K1S", "전곡", "farFence", 1, [5.9_f64, 7.7_f64]),
            ("K2S", "용답", "greyTall", 1, [2.9_f64, 4.0_f64]),
        ];
        for (line, from, style, many, [least, most]) in rows {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let name = format!("{line} {dir:+} {style}");
                let at: f64 = c.stations.iter().find(|s| s.stop.name == from).unwrap().d;
                let ahead = |d: f64| (0.0_f64..2000.0_f64).contains(&((d - at) * dir));
                let runs: Vec<_> =
                    barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| r.style == style && ahead(r.first) && ahead(r.last)).collect();
                if runs.len() != many {
                    wrong.push(format!("{name}: {} walls of {many}", runs.len()));
                }
                for run in runs {
                    for d in js::through(run.first, run.last, 4.0_f64) {
                        if foot(&c, style, d).is_none() {
                            wrong.push(format!("{name} {:+.0} m: beside the points", d - at));
                            continue;
                        }
                        let x: f64 = stands_at(&c, &run, run.side, d).0;
                        if x * run.side < 0.0_f64 {
                            wrong.push(format!("{name} {:+.0} m: on the other side, {x:.1}", d - at));
                        }
                        let p = c.place(d, x * c.layout_sign(d), 0.0_f64);
                        let off = |&[a, b, u, v]: &[f64; 4]| {
                            let (dx, dz) = (u - a, v - b);
                            let long: f64 = js::max(dx * dx + dz * dz, 1e-9_f64);
                            let t: f64 = (((p.x - a) * dx + (p.z - b) * dz) / long).clamp(0.0_f64, 1.0_f64);
                            js::hypot(&[p.x - a - dx * t, p.z - b - dz * t])
                        };
                        let near: f64 = yards.values().flatten().map(off).fold(f64::INFINITY, f64::min);
                        if !(least..most).contains(&near) {
                            wrong.push(format!("{name} {:+.0} m: {near:.2} m from a track", d - at));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// 벽은 점과 점 사이에서도 지도의 점을 이은 선 위에 선다. 배치의 좌표로 이으면 경춘선의 상행이 경의중앙선을 떠나는 자리에서
    /// 그 선을 0.18 m 벗어난다.
    #[test]
    fn walls_keep_to_the_line_between_their_points() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for (line, row) in [("Kc", 0_usize), ("Kf", 0), ("K1", 1), ("Kc", 2), ("Ki", 2), ("K2S", 3)] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let Row { style, points, leg, .. } = &ROWS[row];
                let all = pins(&c);
                let ends = &all.0[row].pins;
                assert_eq!(ends.len(), points.len(), "{line} {dir:+} {leg:?}");
                for d in js::through(ends[0][0] + 1.0_f64, ends[ends.len() - 1][0] - 1.0_f64, 2.0_f64) {
                    let x: f64 = foot(&c, style, d).unwrap();
                    let p = c.place(d, x * c.layout_sign(d), 0.0_f64);
                    let off = |w: &[[f64; 2]]| {
                        let ([a, b], [u, v]) = (w[0], w[1]);
                        let (dx, dz) = (u - a, v - b);
                        let t: f64 = (((p.x - a) * dx + (p.z - b) * dz) / (dx * dx + dz * dz)).clamp(0.0_f64, 1.0_f64);
                        js::hypot(&[p.x - a - dx * t, p.z - b - dz * t])
                    };
                    let far: f64 = points.windows(2).map(off).fold(f64::INFINITY, f64::min);
                    if far > 0.05_f64 {
                        wrong.push(format!("{line} {dir:+} {style} {d:.0}: {far:.2} m from its line"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The sheets before Sungkyunkwan University stand outside the road to Seoul for the trains
    /// both ways, and clear of the roads that each of them draws.
    #[test]
    fn sheets_stand_outside_the_road_to_seoul() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let yards = pack::yards();
        let mut wrong: Vec<String> = vec![];
        for (line, dir) in [("K1S", 1.0_f64), ("K1S", -1.0_f64), ("K1D", 1.0_f64), ("K1D", -1.0_f64)] {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&data, line, start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let runs: Vec<_> = barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| r.style == "patchTall").collect();
            if runs.len() != 2_usize {
                wrong.push(format!("{line} {dir:+}: {} walls", runs.len()));
            }
            for run in runs {
                for d in js::through(run.first, run.last, 4.0_f64) {
                    let x: f64 = stands_at(&c, &run, run.side, d).0;
                    let road: f64 = road_axes(&c, d, true).into_iter().map(|axis| (x - axis) * run.side).fold(f64::INFINITY, f64::min);
                    let p = c.place(d, x * c.layout_sign(d), 0.0_f64);
                    let off = |&[a, b, u, v]: &[f64; 4]| {
                        let (dx, dz) = (u - a, v - b);
                        let t: f64 = (((p.x - a) * dx + (p.z - b) * dz) / js::max(dx * dx + dz * dz, 1e-9_f64)).clamp(0.0_f64, 1.0_f64);
                        js::hypot(&[p.x - a - dx * t, p.z - b - dz * t])
                    };
                    let near: f64 = yards.values().flatten().map(off).fold(f64::INFINITY, f64::min);
                    if road < 3.1_f64 || near < 3.1_f64 {
                        wrong.push(format!("{line} {dir:+} at {d:.0}: {road:.2} m from a road, {near:.2} m from a track of the map"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
