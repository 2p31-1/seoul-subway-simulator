//! Where the retaining walls of `way.rs`, 2.83 m from the outer tracks, do not stand although
//! the land lies higher than the rails there. Between two stations that land is a straight
//! line, so it can run far above the real one. The walls, the terrain and the things beside
//! the track all ask `own_sides`: a row here is enough for all of them.
use super::ground_walls::LAND;
use super::road_rail::{level_openings, opened};
use super::verge::low_land;
use crate::course::Course;
use crate::js;
use crate::seoul::map::l1::{BAY_BACK, seoul_bay};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sides {
    /// The bank or level ground goes on beside the track. The terrain is lowered under it.
    Open,
    /// Walls of another kind hold the land up. It begins this far from the outer tracks,
    /// inside of them.
    Walls(f64),
}
struct Row {
    lines: &'static [&'static str],
    /// Two stops, and how many metres from the first towards the second it begins and ends.
    /// It ends at the second stop at the latest. The same for trains of both directions.
    from: &'static str,
    to: &'static str,
    metres: [f64; 2],
    sides: Sides,
}
const ROWS: &[Row] = &[
    // The walls of `gyeongui.rs`, whose foot is 5.65 m from the track and whose coping reaches
    // from 5.97 to 6.6 m. They end 600 m before the crossing at Baengma.
    Row { lines: &["Kc", "KcS", "Ki"], from: "풍산", to: "백마", metres: [0., 797.], sides: Sides::Walls(6.55) },
    // From there to the platforms the photographs show wire fences and no wall (24271, 27186,
    // 41253-41255, 42716, 46462).
    Row { lines: &["Kc", "KcS", "Ki"], from: "풍산", to: "백마", metres: [797., f64::INFINITY], sides: Sides::Open },
    // DRWXtPhUCZU 99-261 s, the window on the right: grass and bushes level with the rails, then
    // noise walls. The other side was not seen. In the height data it lies below the rails too.
    Row { lines: &["KfG"], from: "광운대", to: "상봉", metres: [800., 2600.], sides: Sides::Open },
    // Xh5pBU8MKYw 65-75 s, the window on the right: level grass with trees.
    Row { lines: &["Kc"], from: "용산", to: "이촌", metres: [680., 752.], sides: Sides::Open },
    // xd6NO3G6Lh8 3177-3195 s: tracks and ballast on both sides, a low wall only behind a siding.
    Row { lines: &["Kc", "Kf"], from: "청량리", to: "회기", metres: [80., 215.], sides: Sides::Open },
    // The same at 2331 s: a siding on each side before the platforms, then trees.
    Row { lines: &["Kf", "KfG"], from: "사릉", to: "금곡", metres: [100., 150.], sides: Sides::Open },
    // p3wff0ANmMo towards Seoul: side tracks, grass and bushes up to 120 s, high walls on both
    // sides only from 123 s, the tunnel at 132 s. By those seconds the walls end some 230 m from
    // it.
    Row { lines: &["K1", "K1S", "K1D"], from: "서울역", to: "남영", metres: [560., 1200.], sides: Sides::Open },
    // 낮은 녹색 난간은 운전실 기록(gpNHWPGDwVA 7:05~7:35), 530 m는 추정: a low green fence on the north side. To the south the other tracks
    // of the Gyeongbu Line run beside these. No wall stands from 525 m on (`ground_walls.rs`).
    Row { lines: &["K1", "K1S", "K1D"], from: "신길", to: "영등포", metres: [0., 530.], sides: Sides::Open },
    // yHWBW80aEOk 600-615 s: open grass on the right as far as low walls near the hill, and on the
    // left the low wall of `noise_walls.rs`. The high walls stand at the tunnel alone. By those
    // seconds they begin some 100 m from it.
    Row { lines: &["K3"], from: "원당", to: "원흥", metres: [500., 640.], sides: Sides::Open },
    // D0nF5q4J4-s 954-1008 s: a viaduct with parapets and railings. Walls stand on both sides only
    // at 1014 s, before the tunnel. Their length is an estimate.
    Row { lines: &["Kb"], from: "검바위", to: "아시아드경기장", metres: [0., 670.], sides: Sides::Open },
    // 9Ea7jFvnkZQ 93-99 s: grass slopes on both sides of the platforms, as far as the tunnels.
    Row { lines: &["Kd"], from: "야목", to: "사리", metres: [4465., f64::INFINITY], sides: Sides::Open },
    Row { lines: &["Kd"], from: "사리", to: "한대앞", metres: [0., 216.], sides: Sides::Open },
    // 굴 어귀(1,189 m)까지 다리다. 지도의 다리가 어귀에서 시작하고 고속철대로가 1,245~1,263 m에서 그 밑을 지난다. 사진
    // 26867에서도 난간이 어귀 쪽으로 이어지고 높은 옹벽이 없다(아산에서 이쪽을 본 것이라는 점은 추정). 땅의 표는 어귀 앞의 산비탈을 레일 위 15 m까지 적어
    // 땅이 없는 곳에 벽이 섰다. 끝은 그 표가 레일 아래로 1 m 내려가는 곳이다.
    Row { lines: &["K1S"], from: "쌍용", to: "아산", metres: [1185., 1345.], sides: Sides::Open },
    // 지도에서는 굴 어귀(3,039 m)까지 다리이고 금강로와 폭 10 m의 두 길이 그 밑을 지난다. 사진은 찾지 못해 벽이 없다는 것은
    // 추정이다. 표고에는 이곳에 산비탈이 그대로 있다.
    Row { lines: &["K4"], from: "오남", to: "별내별가람", metres: [2840., 3045.], sides: Sides::Open },
];
/// Half a piece of the walls in `way.rs`, which asks in the middle of it, and a little more.
const PIECE: f64 = 2.5;

/// Where the walls end, above the rails (`ground_walls.rs`).
const END: f64 = -0.8;
/// The land and the walls before and behind an open row come down to `END` by this much a metre:
/// walls of 7 m within 130 m. The terrain has a vertex every 64 m, and one that is still held up
/// near the end of the walls would lift it onto the tracks behind them.
const FALL: f64 = 0.06;

/// How high the land may lie beside a wall of the tables with its foot at the track
/// (`verge::low_land`). The terrain is lowered there.
const LOW: f64 = LAND - 0.02;

/// What stands where, and where the land comes down to which height.
struct Spans(Vec<(f64, f64, Sides)>, Vec<(f64, f64, f64)>);
fn spans(c: &Course) -> &Spans {
    c.memo.peek(|| {
        let crossings = level_openings(c).into_iter().map(|[d, half]| (d - half - PIECE, d + half + PIECE, Sides::Open));
        let rows: Vec<_> = ROWS.iter().filter(|r| r.lines.contains(&&*c.line.code)).filter_map(|r| span(c, r)).collect();
        let open = rows.iter().filter(|r| r.2 == Sides::Open).map(|r| (r.0, r.1, END));
        let low = open.chain(low_land(c).into_iter().map(|(a, z)| (a, z, LOW))).collect();
        Spans(crossings.chain(rows).collect(), low)
    })
}
/// 1호선의 서울역에서 남영까지. 한 지도의 선형에서 잰 값이다.
const UNDERGROUND: f64 = 1726.8;
fn span(c: &Course, r: &Row) -> Option<(f64, f64, Sides)> {
    let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).map(|s| s.d);
    let (from, to) = (at(r.from)?, at(r.to)?);
    // 표의 거리는 1호선의 지하 서울역에서 쟀다. 서울 급행은 그보다 남쪽의 지상 승강장에서 떠나고, 1호선이 아직 굴에 있는
    // 곳도 지상의 구내를 지난다. 선로의 북쪽 끝까지 트였다.
    let metres = match seoul_bay(c).filter(|s| s.stop.name == r.from) {
        Some(_) => [-BAY_BACK, r.metres[1] - (UNDERGROUND - js::abs(to - from))],
        None => r.metres,
    };
    let [a, z] = metres.map(|m| from + js::sign(to - from) * js::min(m, js::abs(to - from)));
    Some((js::min(a, z), js::max(a, z), r.sides))
}
/// What stands beside the track at `d` in place of those walls. None where they may stand,
/// and everywhere where the port is compared with the web.
pub fn own_sides(c: &Course, d: f64) -> Option<Sides> {
    if !opened() {
        return None;
    }
    spans(c).0.iter().find(|s| d >= s.0 && d < s.1).map(|s| s.2)
}
/// The land above the rails that the walls hold up, for the walls, the terrain and the things
/// beside the track. It lies no higher than the slope down to the next open row or to a wall of
/// the tables that stands on the level, but keeps its height over a tunnel and behind walls of
/// another kind.
pub fn land_rise(c: &Course, d: f64) -> f64 {
    let rise = c.surface_level(d) - c.frame(d).y;
    if rise <= END || !opened() || c.tunnel(d) || matches!(own_sides(c, d), Some(Sides::Walls(_))) {
        return rise;
    }
    let slopes = spans(c).1.iter().map(|&(a, z, level)| level + FALL * js::max(0., js::max(a - d, d - z)));
    slopes.fold(rise, js::min)
}

/// Triangles of the long concrete boxes, which are drawn as instances: walls and copings, but
/// no posts and no feet of masts.
#[cfg(test)]
pub(super) fn long_boxes(models: &[crate::model::Model]) -> Vec<[[f64; 3]; 3]> {
    use crate::material::Mat;
    use crate::model::Shape;
    const LONG: f64 = 2.;
    let mut out = vec![];
    for draw in models.iter().flat_map(|m| &m.draws).filter(|d| [Mat::CEMENT, Mat::COLUMN].contains(&d.material)) {
        let Shape::Standard(shape) = &draw.shape else { continue };
        for i in &draw.instances {
            let turn = |v: &crate::geom::Vertex| {
                let p = *v.p().apply_matrix4(i.matrix());
                [p.x, p.y, p.z]
            };
            let points: Vec<[f64; 3]> = shape.vertices.iter().map(turn).collect();
            let wide = |k: usize| {
                let all = || points.iter().map(|p| p[k]);
                all().fold(f64::NEG_INFINITY, js::max) - all().fold(f64::INFINITY, js::min)
            };
            if js::hypot(&[wide(0), wide(2)]) >= LONG {
                out.extend(shape.indices.chunks_exact(3).map(|f| [0, 1, 2].map(|k| points[f[k] as usize])));
            }
        }
    }
    out
}
/// All triangles of concrete: those boxes, and what is swept along the track.
#[cfg(test)]
pub(super) fn concrete(models: &[crate::model::Model]) -> Vec<[[f64; 3]; 3]> {
    use crate::material::Mat;
    use crate::model::Shape;
    let mut out = long_boxes(models);
    let swept = models.iter().flat_map(|m| &m.draws).filter(|d| d.instances.is_empty() && [Mat::CEMENT, Mat::COLUMN].contains(&d.material));
    for draw in swept {
        let Shape::Standard(shape) = &draw.shape else { continue };
        out.extend(shape.indices.chunks_exact(3).map(|f| [0, 1, 2].map(|k| shape.vertices[f[k] as usize].position.map(f64::from))));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Mat, WEB_LOOK};
    use crate::scene::clearance::Clearance;
    use crate::scene::geometry::P;
    use crate::scene::gyeongui::{CUT_FACE, cutting_end, gyeongui_margin};
    use crate::scene::land::Surface;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    fn courses(data: &Arc<Database>, line: &str) -> [Arc<Course>; 2] {
        [1.0_f64, -1.0_f64].map(|dir| {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(data, line, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        })
    }

    /// A long box counts as a wall and a post does not. What is swept is concrete, but no box.
    #[test]
    fn long_boxes_are_seen() {
        let b = crate::scene::storefronts::testing::batch();
        b.box_(Mat::CEMENT, 500.0_f64, 3.0_f64, 1.0_f64, 0.4_f64, 1.0_f64, 4.0_f64, 0xffffff_u32);
        b.box_(Mat::CEMENT, 510.0_f64, 3.0_f64, 1.0_f64, 0.2_f64, 1.0_f64, 0.2_f64, 0xffffff_u32);
        b.sweep(Mat::CEMENT, 520.0_f64, 524.0_f64, &[P(3.0_f64, 0.0_f64), P(3.0_f64, 1.0_f64)], 0xffffff_u32, 2.0_f64, 4.0_f64);
        let models = [b.finish()];
        assert_eq!(long_boxes(&models).len(), 12_usize);
        assert_eq!(concrete(&models).len(), 14_usize);
    }

    /// Every row finds its stops on all of its lines, and the first two meet where the walls
    /// of the cutting end.
    #[test]
    fn rows_lie_on_their_lines() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for row in ROWS {
            for line in row.lines {
                for c in courses(&data, line) {
                    let (a, z, _) = span(&c, row).unwrap_or_else(|| panic!("{line} {:?} {:?}", row.from, row.to));
                    assert!(z - a > 1.0_f64 && a >= 0.0_f64 && z <= c.length, "{line} {a} {z}");
                }
            }
        }
        if WEB_LOOK {
            return;
        }
        // Half of the steps in which the terrain is cut.
        const NEAR: f64 = 12.0_f64;
        for line in ["Kc", "KcS"] {
            for c in courses(&data, line) {
                let end: f64 = cutting_end(&c).unwrap();
                let mut cut: usize = 0;
                for d in js::through(0.0_f64, c.length, 4.0_f64) {
                    let walls = [-1.0_f64, 1.0_f64].iter().any(|side| gyeongui_margin(&c, d, *side).is_some_and(|m| m.kind == "cut"));
                    if walls && (d - end).abs() > NEAR {
                        cut += 1;
                        assert!(matches!(own_sides(&c, d), Some(Sides::Walls(_))), "{line} {:+} {d}", c.dir);
                    }
                }
                assert!(cut > 100, "{line} {cut}");
                for past in [NEAR, 300.0_f64, 600.0_f64, 900.0_f64] {
                    assert_eq!(own_sides(&c, end + c.dir * past), Some(Sides::Open), "{line} {:+} {past}", c.dir);
                }
            }
        }
    }

    /// 서울 급행의 정차점은 1호선의 서울역과 다르다. 서울역에서 잰 줄도 두 열차의 장면에서 같은 자리에서 끝나야 한다.
    #[test]
    fn rows_from_seoul_end_at_one_place_for_the_expresses() {
        use crate::seoul::service::{Booking, read_runs, runs_file};
        // 절토 옹벽 두 토막. 1호선의 굴과 지상의 구내는 길이가 조금 다르다.
        const NEAR: f64 = 10.0_f64;
        if WEB_LOOK || !crate::seoul::map::on("K1S") {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let runs = read_runs(&city::read(&format!("data/{}", runs_file("K1S", 0.0_f64))).unwrap(), "K1S").unwrap();
        let locals = courses(&data, "K1");
        let mut wrong = vec![];
        for (dir, local) in [1.0_f64, -1.0_f64].into_iter().zip(&locals) {
            let run = runs.iter().find(|r| r.key == "K1S" && r.type_ == "서울 급행" && r.dir == dir).unwrap();
            let booking = Booking { run: run.clone(), day: 0.0_f64, at: 0, runs: runs.clone() };
            let (plan, tracks) = departure(&data, "K1S", run.calls[0].station as usize, dir, Some(&booking), None);
            let express = Arc::new(Course::new(&plan.line, dir, &tracks));
            for row in ROWS.iter().filter(|r| r.lines.contains(&"K1") && r.lines.contains(&"K1S")) {
                // 두 선로가 갈라져 있으므로, 뒤의 역까지 남은 거리를 견준다.
                let [one, two] = [local, &express].map(|c| {
                    let to = c.stations.iter().find(|s| s.stop.name == row.to).unwrap().d;
                    let (a, z, _) = span(c, row).unwrap();
                    (a - to).abs().min((z - to).abs())
                });
                println!("{dir} {}-{}: {one:.1} {two:.1}", row.from, row.to);
                if (one - two).abs() > NEAR {
                    wrong.push(format!("{dir} {}-{}: {one:.1} {two:.1}", row.from, row.to));
                }
            }
        }
        assert!(wrong.is_empty(), "다른 자리에서 끝나는 줄 {wrong:#?}");
    }

    /// The land comes down to every open row without a step, and there are rows where it lay higher.
    #[test]
    fn the_land_comes_down_to_the_open_rows() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (mut high, mut highest) = (f64::NEG_INFINITY, String::new());
        // 줄마다의 가장 큰 값. 어느 줄이 바뀌었는지 가린다.
        let mut rows = std::collections::BTreeMap::new();
        for row in ROWS.iter().filter(|r| r.sides == Sides::Open) {
            for line in row.lines {
                for c in courses(&data, line) {
                    let (a, z, _) = span(&c, row).unwrap();
                    let plain = |d: f64| c.surface_level(d) - c.frame(d).y;
                    for d in js::through(a, z - 0.1_f64, 4.0_f64).filter(|d| !c.tunnel(*d)) {
                        assert!(land_rise(&c, d) <= END, "{line} {:+} {d}", c.dir);
                    }
                    for (end, way) in [(a, -1.0_f64), (z, 1.0_f64)] {
                        for off in js::through(0.0_f64, 200.0_f64, 2.0_f64) {
                            let d: f64 = end + way * off;
                            if d <= 0.0_f64 || d >= c.length || c.tunnel(d) || matches!(own_sides(&c, d), Some(Sides::Walls(_))) {
                                break;
                            }
                            let above = plain(d) - land_rise(&c, d);
                            let most = rows.entry(format!("{line} {:+} {}~{}", c.dir, row.from, row.to)).or_insert(f64::NEG_INFINITY);
                            *most = js::max(*most, above);
                            if above > high {
                                (high, highest) = (above, format!("{line} {:+} {}~{} 끝에서 {off} m, 땅 {:.1} m", c.dir, row.from, row.to, plain(d)));
                            }
                            assert!(land_rise(&c, d) <= END + FALL * off + 1e-6_f64, "{line} {:+} {d}", c.dir);
                        }
                    }
                }
            }
        }
        println!("{high:.2} m: {highest}\n{rows:#.2?}");
        // 땅이 더 높은 줄이 하나라도 있어야 위의 검사가 무언가를 본 것이다. 남영 북쪽의 레일을 건넘선이 이어지는 1,040 m까지
        // 본선과 같은 높이로 둔 뒤로 가장 높은 줄의 차가 6 m 위에서 4.73 m로 줄었다. 허용값이 아니다.
        assert!(high > 3.0_f64, "{high}: {highest}");
    }

    /// Without those walls no land comes up onto the tracks, nor onto a road that crosses them,
    /// nor before the walls that stand there instead.
    #[test]
    fn no_land_rises_beside_the_track() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let maps = LandData::load().unwrap();
        let mut wrong: Vec<String> = vec![];
        let mut lines: Vec<&str> = ROWS.iter().flat_map(|r| r.lines.iter().copied()).collect();
        lines.sort_unstable();
        lines.dedup();
        for line in lines {
            for c in courses(&data, line) {
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                let mut most = f64::NEG_INFINITY;
                for (a, z, sides) in ROWS.iter().filter(|r| r.lines.contains(&line)).filter_map(|r| span(&c, r)) {
                    // The shoulder is drawn as far as this, or the foot of the other walls stands there.
                    let far: f64 = if matches!(sides, Sides::Walls(_)) { CUT_FACE - 0.2_f64 } else { 3.0_f64 };
                    for d in js::through(a, z, 6.0_f64).filter(|d| !c.tunnel(*d)) {
                        let rail: f64 = c.frame(d).y;
                        for x in js::through(outer_axis(&c, d, -1.0_f64) - far, outer_axis(&c, d, 1.0_f64) + far, 0.8_f64) {
                            let p = c.place(d, x * c.layout_sign(d), 0.0_f64);
                            if land.surface.open(p.x, p.z) {
                                continue;
                            }
                            let up: f64 = land.ground(p.x, p.z) - rail;
                            most = js::max(most, up);
                            if up > -0.5_f64 {
                                wrong.push(format!("{line} {:+} {d:.0}, {x:.1}: {up:.2}", c.dir));
                            }
                        }
                    }
                }
                println!("{line} {:+}: the land comes up to {most:.2} m from the rails", c.dir);
            }
        }
        assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(40)]);
    }
}
