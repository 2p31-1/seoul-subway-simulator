//! src/scene/yongsan-north-yard.ts
use crate::scene::wire_height::wire_height;
use crate::course::Course;
use crate::geom::Color;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use crate::scene::ballast::{TrackBeds, ballast, line_one_sleeper};
use crate::scene::buffer_stop_model::stop;
use crate::scene::catenary::aerial;
use crate::scene::geometry::{Batch, Sweep, P};
use crate::scene::han::{BAY_END, bay_shift, han_layout, han_siding, sidings};
use crate::scene::other_lines::line_one;
use crate::scene::rail_ground::rail_foot;
use crate::scene::way::{gap_at, interval, north_yard_portals, running_rail};
use crate::seoul::map::l1::{along_table, main_line, reference, seen, trunk_of, trunk_pair, under};
use crate::seoul::trunk::beside_view;
use crate::scene::yongsan_tracks::{yongsan_tracks, YongsanTrack};
use std::sync::Arc;

// Sections normal to OSM 308993740, in metres before Yongsan station.
// From east to west: Gyeongbu I down (27694985), road 7 (380059565),
// three sorting tracks (380059562/550/551), Gyeongbu I up (770798673).
// Small offsets under the skew bridges leave clearance for the wall piers.
const SECTIONS: [[f64; 7]; 19] = [
    [-1210., 14., 17.9, 17.9, 17.9, 17.9, 22.5],
    [-1100., 10.6, 15.1, 15.1, 15.1, 15.1, 19.4],
    [-1000., 9.5, 13.8, 13.8, 13.8, 13.8, 19.2],
    [-950., 9.5, 13.5, 13.5, 15.1, 15.1, 19.5],
    [-900., 9.6, 13.6, 13.6, 17.6, 17.6, 21.7],
    [-850., 10.2, 14.8, 17.3, 20.6, 20.6, 25.4],
    [-800., 10.6, 15.1, 20.5, 23.5, 25.7, 29.7],
    [-750., 11., 15.2, 20.3, 24.8, 29.1, 33.1],
    [-700., 10.9, 15.1, 23.1, 27.7, 32.3, 36.6],
    [-650., 11., 15.4, 27.4, 31.9, 37.1, 41.5],
    [-625., 11., 15.9, 28.8, 33.4, 39.9, 44.3],
    [-600., 11.1, 16.5, 29.6, 34.5, 42.5, 46.8],
    [-575., 11.5, 16.6, 29.9, 34.8, 44.6, 48.8],
    [-550., 12.4, 16.5, 29.7, 34.6, 46.2, 50.6],
    [-500., 14.2, 18.4, 28.8, 34.1, 42.6, 53.],
    [-450., 15.6, 19.8, 27.6, 33.1, 41.4, 54.7],
    [-400., 17.3, 21.8, 28., 36.4, 43.6, 57.],
    [-350., 17.9, 22.5, 33.1, 42.4, 46.4, 59.8],
    [-260., 17.4, 22.4, 40.7, 45., 51., 58.6],
];
const START: f64 = -1100.;
const END: f64 = -260.;
// OSM 405672579 and 507937912 end south of the flyover. No train runs from
// there to Line 1 and the map has no crossover, but the alignment of the
// express goes on to the north: it leaves the yard for Line 1 here.
const BUFFERS: f64 = BAY_END;
const MERGE: f64 = -300.;
/// The express and main roads north of the hall, as the trunk lays them out:
/// where the trains to Incheon, and those to the surface station of Seoul, run.
pub fn yongsan_north_pairs(c: &Course, d: f64) -> Option<[[f64; 2]; 2]> {
    let h = c.track.han.as_ref()?;
    let s = (d - h.yongsan) * c.dir;
    if s >= END {
        return None;
    }
    let gap = gap_at(c, d);
    let express = if s <= BUFFERS {
        [0., gap]
    } else {
        let [down, up, ..] = han_layout(c, d)?.positions;
        let f = smoothstep(BUFFERS, MERGE, s);
        [down * f, mix(gap, up, f)]
    };
    let tracks = roads(c);
    // Beyond the survey they keep their distance.
    let at = js::max(s, SECTIONS[0][0]);
    // The road beside the down one (column 2) is road 7 of the station.
    let mains = [1, 6].map(|column| {
        let road = tracks.lines.iter().find(|r| matches!(r.route, Route::Survey { column: k, .. } if k == column && r.from == START));
        road.map_or(0., |r| tracks.x(c, r, at) * c.dir)
    });
    Some([express, mains])
}
// Replace the coarse OSM scenery only inside the surveyed fan, including
// the short east sidings. The western maintenance depot stays independent.
pub fn yongsan_north_mapped(c: &Course, x: f64, z: f64) -> bool {
    if x < -1100. || x > -557. || z < 3020. || z > 3960. || c.track.han.is_none() && line_one(c).is_none() {
        return false;
    }
    // The Line 1 station carries the fan on to the platforms.
    let end = if c.track.han.is_some() { -174. } else { END };
    let Some(road) = yongsan_tracks(c).map(|t| t.one_down) else { return false };
    let mut s = z - 4247.;
    for _ in 0..4 {
        let p = road.point(s);
        s = p.s + (x - p.x) * p.dx + (z - p.z) * p.dz;
    }
    if s < START + 12. || s > end {
        return false;
    }
    let p = road.point(s);
    let q = (z - p.z) * p.dx - (x - p.x) * p.dz;
    // 본선 상행에서 6 m보다 멀리 갈라진 뒤에도 모형이 그리는 선로(`FAN`)는 배경에 한 벌 더 놓지 않는다.
    let fan = || FAN.iter().any(|(table, _)| (table[0][0]..=table[table.len() - 1][0]).contains(&s) && js::abs(along_table(table, s) - q) < 0.5);
    q > (if s < -505. { -3. } else { -22. }) && q < sample(s, 6) + 6. || fan()
}
/// 구내의 서쪽 바깥에서 모형의 선로에 드나드는 배경 선로의 마디(지도의 x, z). 앞의 둘은 용산 북쪽 415 m에서 만나 12번으로 가는
/// 선로에 든다. 모형도 그리지 않는데 본선 상행 곁이라 가려져, 65~90 m 앞에서 끊긴 동강으로 남았다. 셋째는 13번으로 가는
/// 선로에서 갈라지는 첫 칸이다. 그 뒤는 13번의 여유에 걸려 그리지 않는다.
const WEST_LEADS: [&[[f64; 2]]; 3] = [
    &[[-885.6, 3677.2], [-893.4, 3684.9], [-901.2, 3692.5], [-912., 3702.3], [-918.9, 3708.5], [-925.8, 3714.8], [-938.4, 3725.8], [-950.9, 3736.8]],
    &[[-905., 3694.5], [-912., 3702.3]],
    &[[-998.8, 3775.3], [-1013.8, 3783.8]],
];
/// 그 갈래가 모형의 선로에 닿는 마디와, `FAN`의 번호, 용산에서 잰 거리. 모형은 마디 사이를 곡선으로 이어 지도의 마디에서
/// 0.3 m쯤 비켜 있다.
const WEST_ENDS: [([f64; 2], usize, f64); 2] = [([-950.9, 3736.8], 3, -361.), ([-998.8, 3775.3], 4, -299.)];
/// 지도의 한 칸이 `WEST_LEADS`의 것이면 그 자리. 모형에 닿는 끝은 모형의 선로 위로 옮긴다. 1호선의 장면에서만 쓴다.
pub fn yongsan_west_lead(c: &Course, row: [f64; 4]) -> Option<[f64; 4]> {
    let same = |p: [f64; 2], q: [f64; 2]| js::abs(p[0] - q[0]) < 0.05 && js::abs(p[1] - q[1]) < 0.05;
    let ends = [[row[0], row[1]], [row[2], row[3]]];
    let on = |w: &[[f64; 2]]| same(ends[0], w[0]) && same(ends[1], w[1]) || same(ends[0], w[1]) && same(ends[1], w[0]);
    if !WEST_LEADS.iter().any(|lead| lead.windows(2).any(on)) {
        return None;
    }
    let trunk = trunk_of(c)?;
    let yongsan = trunk.track.han.as_ref()?.yongsan;
    let tracks = roads(trunk);
    let settle = |p: [f64; 2]| {
        let Some(&(_, fan, from)) = WEST_ENDS.iter().find(|(node, ..)| same(p, *node)) else { return Some(p) };
        let road = tracks.lines.iter().filter(|r| matches!(r.route, Route::Path { .. })).nth(fan)?;
        let mut s = from;
        for _ in 0..4 {
            let f = trunk.frame(yongsan + trunk.dir * s);
            s += ((p[0] - f.x) * f.dx + (p[1] - f.z) * f.dz) * trunk.dir;
        }
        let d = yongsan + trunk.dir * s;
        let at = trunk.place(d, tracks.x(trunk, road, s) * trunk.dir * trunk.layout_sign(d), 0.);
        Some([at.x, at.z])
    };
    let [[x, z], [u, v]] = [settle(ends[0])?, settle(ends[1])?];
    Some([x, z, u, v])
}

fn sample(s: f64, column: usize) -> f64 {
    let mut i = 1;
    while i < SECTIONS.len() - 1 && SECTIONS[i][0] < s {
        i += 1;
    }
    let a = SECTIONS[i - 1];
    let b = SECTIONS[i];
    let v = SECTIONS[i.saturating_sub(2)];
    let w = SECTIONS[(i + 1).min(SECTIONS.len() - 1)];
    let span = b[0] - a[0];
    let t = js::max(0., js::min(1., (s - a[0]) / span));
    let u = (b[column] - v[column]) / (b[0] - v[0]);
    let r = (w[column] - a[column]) / (w[0] - a[0]);
    mix(a[column], b[column], t * t * (3. - 2. * t)) + span * t * (1. - t) * ((1. - t) * u - t * r)
}

/// How a road runs through the fan.
enum Route {
    /// Follows a surveyed column (0 for Line 1 itself), then `target`.
    Survey { column: usize, target: f64, split: f64 },
    /// The up road of Line 1, beside the express.
    Local { target: f64 },
    /// Terminates south of the flyover.
    Stub { index: f64, target: f64 },
    /// Joins another road instead of reaching the platforms.
    Siding { column: usize, parent: usize },
    /// Grows out of the player's road.
    Slot { target: f64 },
    /// 한 지도에서 OSM으로 적은 선로. 표의 첫 점에서 다른 선로와 갈라진다.
    Path { table: &'static [[f64; 2]], target: f64 },
    /// An express road of the shared map (0 for the down one) to its buffer stop.
    Bay { road: usize, target: f64 },
}
/// 용산 북쪽 구내에서 갈라지는 다섯 선로. 역에서 잰 거리와 완행 하행에서 서쪽으로 잰 거리다. 본선 상행에서
/// 갈라지는 둘(698048378, 380153980), 구내 선로에서 갈라지는 셋(428889982, 428889984, 428889979)이다. 마지막 것은 땅에 놓일 때
/// 본선 상행과 함께 0.3 m쯤 동쪽으로 밀리므로(warp.rs) 가운데를 그만큼 서쪽에 적는다.
#[rustfmt::skip]
const FAN: [(&[[f64; 2]], usize); 5] = [
    (&[[-326., 22.5], [-313., 24.2], [-293., 26.3], [-273., 29.], [-260., 30.8]], 4),
    (&[[-386., 22.3], [-373., 23.6], [-353., 25.5], [-333., 27.9], [-313., 30.7], [-293., 33.4], [-273., 36.], [-260., 37.6]], 5),
    (&[[-362., 32.2], [-353., 34.], [-333., 38.7], [-313., 42.5], [-293., 46.5], [-273., 50.1], [-260., 51.9]], 6),
    (&[[-428., 55.8], [-413., 58.1], [-393., 60.4], [-373., 62.4], [-353., 63.6], [-333., 63.9], [-313., 63.6], [-293., 63.4], [-273., 63.3], [-260., 63.2]], 8),
    (&[[-346., 63.8], [-333., 64.4], [-313., 66.3], [-293., 68.2], [-273., 70.8], [-260., 72.]], 9),
];
struct Road {
    from: f64,
    to: f64,
    route: Route,
}
struct Roads {
    main: bool,
    yongsan: f64,
    one_down: YongsanTrack,
    lines: Vec<Road>,
}
fn roads(c: &Course) -> Arc<Roads> {
    c.memo.get(|| lay_out(c))
}
impl Roads {
    fn origin(&self, c: &Course, s: f64) -> f64 {
        if !self.main && c.dir > 0. {
            return 0.;
        }
        let p = c.frame(self.yongsan + c.dir * s);
        let q = self.one_down.point(s);
        (q.z - p.z) * p.dx * c.dir - (q.x - p.x) * p.dz * c.dir
    }
    /// 급행이 직접 짓는 토막에서 완행 상행의 자리. 한 지도에서는 줄기의 표를 읽는다. 완행 두 선로의 간격은 여기서 3.95~4.8 m로
    /// 바뀌므로, 한 값으로 두면 줄기가 짓는 토막과 만나는 자리에서 레일이 15 cm 튄다.
    fn local(&self, c: &Course, s: f64) -> f64 {
        let d = self.yongsan + c.dir * s;
        if c.line.shared && under(c, d).is_some() {
            return trunk_pair(c, d)[1][0] * c.dir;
        }
        self.origin(c, s) + 4.54
    }
    fn x(&self, c: &Course, road: &Road, s: f64) -> f64 {
        let Road { from, to, ref route } = *road;
        match *route {
            Route::Survey { column, target, split } => {
                let mut q = self.origin(c, s) + if column > 0 { sample(s, column) } else { 0. };
                // The generic Namyeong scenery omits the innermost road beside
                // the Line 1 formation. Tie into its surviving neighbour at the seam.
                // On the shared map both mains run on to the north (map/l1.rs).
                if !self.main && column == 1 && s < -1030. && !c.line.shared {
                    q = mix(self.origin(c, s) + sample(s, 2), q, smoothstep(START, -1030., s));
                }
                if self.main && (column == 3 || column == 5) && from < -800. {
                    q = mix(3.86, q, smoothstep(from, from + 40., s));
                }
                mix(q, target, smoothstep(split, END, s))
            }
            Route::Local { target } => mix(self.local(c, s), target, smoothstep(-483., END, s)),
            Route::Stub { index, target } => {
                let east = if c.dir > 0. { 0. } else { -3.86 };
                let lateral = if index > 0. { -12.4 } else { -17.6 };
                mix(mix(east, lateral + east, smoothstep(from, -368. + index * 15., s)), target, smoothstep(-361., END, s))
            }
            Route::Siding { column, parent } => {
                let mut q = self.origin(c, s) + sample(s, column);
                if column == 4 {
                    q = mix(-3.86, q, smoothstep(from, from + 45., s));
                }
                mix(q, self.x(c, &self.lines[parent], s), smoothstep(-498., to, s))
            }
            Route::Path { table, target } => {
                let ([from, _], [to, end]) = (table[0], table[table.len() - 1]);
                self.origin(c, s) + along_table(table, s) + (target - end) * smoothstep(from, to, s)
            }
            Route::Slot { target } => target * smoothstep(from, END, s),
            Route::Bay { road, target } => target + bay_shift(road, s) - bay_shift(road, END),
        }
    }
}
fn lay_out(c: &Course) -> Roads {
    let hub = yongsan_tracks(c).unwrap();
    let d = hub.yongsan + END * c.dir;
    let h = han_layout(c, d).unwrap();
    let siding = han_siding(c, d);
    // Use the very same platform slots as parallelTracks. The two eastern
    // commuter faces are taken by the flyover. Skip the playable pair too.
    let mut slots: Vec<(f64, usize)> =
        h.positions.iter().chain(&siding[..siding.len() - 2]).enumerate().map(|(i, x)| (x * c.dir, i)).collect();
    slots.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let slots: Vec<f64> = slots.into_iter().skip(2).filter(|o| o.1 != h.pair && o.1 != h.pair + 1).map(|o| o.0).collect();
    let main = h.pair == 4;
    let reverse = main && c.dir < 0.;
    let road = |from, to, route| Road { from, to, route };
    let survey = |from, column, slot: usize, split| road(from, END, Route::Survey { column, target: slots[slot], split });
    let mut lines = vec![];
    if main {
        // The express follows a main-line road. Draw the displaced Line 1
        // pair to its east and ease it into the local pair at the throat.
        lines.push(survey(START, 0, 0, -483.));
        lines.push(road(START, END, Route::Local { target: slots[1] }));
    } else if reference(c) {
        for (i, target) in slots[..2].iter().enumerate() {
            lines.push(road(BUFFERS, END, Route::Bay { road: i, target: *target }));
        }
    } else {
        // OSM 405672579 and 507937912 terminate south of the flyover.
        for i in 0..2 {
            let index = i as f64;
            lines.push(road(-474. + index * 27., END, Route::Stub { index, target: slots[i] }));
        }
    }
    if !main && reference(c) {
        // 구내 선로 셋은 승강장으로 가는 선로에 닿는다. 가장 동쪽 것(380059562)은 OSM에서 27 m 더 남쪽에서 만난다.
        for (from, column, slot, split) in [(START, 1, 2, -465.), (START, 2, 3, -465.), (-900., 3, 5, -330.), (-850., 4, 6, -350.), (-1000., 5, 6, -300.), (START, 6, 7, -300.)] {
            lines.push(survey(from, column, slot, split));
        }
        lines.extend(FAN.iter().map(|&(table, slot)| road(table[0][0], END, Route::Path { table, target: slots[slot] })));
    } else if reverse {
        // The northbound express is on the far western side of the fan.
        // Bring the intervening sidings back into the local pair in stages.
        for (column, from, parent, to) in [(1, START, 0, -360.), (2, START, 1, -365.), (3, -900., 1, -325.), (4, -850., 1, -290.)]
        {
            lines.push(road(from, to, Route::Siding { column, parent }));
        }
        for i in 0..8 {
            lines.push(road(-415. - i as f64 * 18., END, Route::Slot { target: slots[2 + i] }));
        }
    } else {
        // Expand into platform roads only after clearing both sets of piers.
        if !main {
            lines.push(survey(START, 1, 2, -472.));
            lines.push(survey(START, 2, 3, -465.));
            lines.push(survey(-465., 2, 4, -465.));
        }
        lines.push(survey(-900., 3, if main { 2 } else { 5 }, -465.));
        lines.push(survey(-850., 4, if main { 4 } else { 6 }, -456.));
        lines.push(survey(-1000., 5, if main { 6 } else { 7 }, -450.));
        lines.push(survey(START, 6, 9, -436.));
        if main {
            lines.push(survey(-465., 3, 3, -465.));
            lines.push(survey(-456., 4, 5, -456.));
            lines.push(survey(-450., 5, 7, -450.));
        }
        lines.push(survey(-436., 6, 8, -436.));
    }
    Roads { main, yongsan: hub.yongsan, one_down: hub.one_down, lines }
}

/// Every road of the yard at d with the playable pair, blades included.
pub fn yongsan_north_roads(c: &Course, d: f64) -> Option<Vec<f64>> {
    // Every train of the shared map sees the yard of the trunk.
    if let Some(lane) = &c.track.lane {
        let (map, d) = (&lane.course, lane.reference(d));
        let gap = gap_at(map, d);
        return Some(yongsan_north_roads(map, d)?.into_iter().map(|x| gap - x).collect());
    }
    if let Some((trunk, at, own)) = beside_view(c, d) {
        return Some(yongsan_north_roads(trunk, at)?.into_iter().map(|x| x - own).collect());
    }
    let h = c.track.han.as_ref()?;
    let s = (d - h.yongsan) * c.dir;
    if s < START || s >= END {
        return None;
    }
    let tracks = roads(c);
    let lines = tracks.lines.iter().filter(|r| s >= r.from && s < r.to);
    Some([0., gap_at(c, d)].into_iter().chain(lines.map(|r| tracks.x(c, r, s) * c.dir)).collect())
}
/// Where the main line of `han_layout`'s position 4 or 5 runs through the
/// yard. The outer `None` is outside it, the inner one where that road does
/// not reach.
pub fn yongsan_north_main(c: &Course, d: f64, position: usize) -> Option<Option<f64>> {
    let h = c.track.han.as_ref()?;
    let s = (d - h.yongsan) * c.dir;
    if s < START || s >= END {
        return None;
    }
    let tracks = roads(c);
    let end = han_layout(c, h.yongsan + END * c.dir)?.positions[position] * c.dir;
    let bound = |r: &&Road| matches!(r.route, Route::Survey { target, .. } if js::abs(target - end) < 0.01);
    let Some(own) = tracks.lines.iter().find(bound) else { return Some(None) };
    let column = |r: &Road| if let Route::Survey { column, .. } = r.route { Some(column) } else { None };
    // Before its points it shares a road with others.
    let same = tracks.lines.iter().filter(|r| column(r) == column(own));
    let road = std::iter::once(own).chain(same).find(|r| s >= r.from && s < r.to);
    Some(road.map(|r| tracks.x(c, r, s) * c.dir))
}
/// 구내 모형의 북쪽에서 두 본선 사이의 선로(OSM 380059565, 428893917)가 하행 본선에서 떨어진 거리. 용산에서 하행으로 잰 자리다.
/// 배경 선로로 그려진 그 레일을 쟀다. 3.2~3.5 m인 곳(-1270 m 둘레와 -1210 m의 남쪽)은 옆 열차와 스치지 않게 3.5 m로 둔다.
#[rustfmt::skip]
const RELIEF: [[f64; 2]; 22] = [
    [-2000., 4.1], [-1960., 4.13], [-1920., 4.], [-1860., 4.07], [-1800., 4.03], [-1740., 4.1], [-1700., 4.39], [-1670., 4.57], [-1640., 4.29],
    [-1610., 3.84], [-1540., 3.85], [-1480., 3.86], [-1420., 3.9], [-1360., 4.23], [-1320., 3.99], [-1300., 3.73], [-1280., 3.5], [-1250., 3.5],
    [-1225., 3.8], [-1205., 3.5], [-1130., 3.5], [START, 4.5],
];
/// 서울역에서 오는 열차가 하행 본선에서 그 선로로 옮기는 자리. 추정이다. 지도에서 남쪽으로 가며 드는 길은 남영 북쪽의 X자
/// 건넘선뿐인데, 그리로 가면 상행 본선을 달리게 된다. 그래서 거꾸로 놓인 건넘선이 있는 이 자리에서 옮긴다. 여기에는 레일이 없다.
const LINK: [f64; 2] = [-2000., -1908.];
/// 승강장의 선로가 두 본선에 닿은 자리(scene/han.rs의 남쪽 표).
const JOINED: f64 = 530.;
/// 용산의 저상 승강장 선로 `number`에 드나드는 열차가 `d`에서 달리는 자리. 레일을 그리는 표를 그대로 읽고, 북쪽 구내에서는 갈라지기
/// 전의 본선 상행도 준다. 그 밖에서 본선을 달릴 때는 None이다. 줄기를 타는 다른 열차에서는 줄기의 것을 본다.
pub fn yongsan_berth(c: &Course, d: f64, number: u8) -> Option<f64> {
    if let Some([x]) = seen(c, d, &|map, at| yongsan_berth(map, at, number).map(|x| [x])) {
        return Some(x);
    }
    let h = c.track.han.as_ref().filter(|h| c.line.code == "K1" && h.road == "local" && reference(c))?;
    let s = d - h.yongsan;
    let down = number < 10;
    if s >= JOINED || s < if down { LINK[0] } else { START } {
        return None;
    }
    if s >= END {
        let slot = match number {
            7 => 5,
            8 => 2,
            9 => 3,
            12 => 6,
            13 => 7,
            _ => return None,
        };
        return Some(sidings(c, d, &han_layout(c, d)?)[slot]);
    }
    if s < START {
        return Some(main_line(c, d)[0] + along_table(&RELIEF, s) * smoothstep(LINK[0], LINK[1], s));
    }
    let tracks = roads(c);
    // 갈라지기 전에는 갈라져 나온 선로에 있다: 8·9번은 7번, 13번은 12번, 12번은 본선 상행.
    let fan = |i: usize| tracks.lines.iter().filter(|r| matches!(r.route, Route::Path { .. })).nth(i).filter(|r| s >= r.from);
    let survey = |column: usize| tracks.lines.iter().find(|r| matches!(r.route, Route::Survey { column: k, .. } if k == column));
    let road = match number {
        7 => survey(2),
        8 => fan(0).or_else(|| survey(2)),
        9 => fan(1).or_else(|| survey(2)),
        12 => fan(3).or_else(|| survey(6)),
        13 => fan(4).or_else(|| fan(3)).or_else(|| survey(6)),
        _ => None,
    };
    road.map(|r| tracks.x(c, r, s))
}
// Feed the same axes to both of way.ts's overhead-support passes. Using
// only the playable pair here puts poles in the diverging switch tracks.
pub fn yongsan_north_axes(c: &Course, d: f64) -> Option<Vec<f64>> {
    let mut axes: Vec<f64> = vec![];
    for (i, x) in yongsan_north_roads(c, d)?.into_iter().enumerate() {
        if i < 2 || axes.iter().all(|other| js::abs(other - x) > 0.5) {
            axes.push(x);
        }
    }
    js::sort_by(&mut axes, |a, b| a - b);
    Some(axes)
}

/// The same yard seen from the Gyeongui–Jungang Line: the model of Line 1, laid out on
/// the reference course of Line 1. The flyover draws the pair of Line 1 itself.
pub fn yongsan_yard_beside(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    if c.line.code != "Kc" {
        return;
    }
    let Some(hub) = yongsan_tracks(c) else { return };
    let lo = ((if c.dir > 0. { a } else { z }) - hub.yongsan) * c.dir;
    let hi = lo + z - a;
    if lo >= END || hi <= START {
        return;
    }
    let Some(line) = line_one(c) else { return };
    let Some(h) = &line.track.han else { return };
    let part = Batch::new(line, &b.kit, "Yongsan north yard");
    let ends = [js::max(lo, START), js::min(hi, END)].map(|s| h.yongsan + s * line.dir);
    let (from, to) = (js::min(ends[0], ends[1]), js::max(ends[0], ends[1]));
    yongsan_north_yard(&part, from, to);
    north_yard_portals(&part, from, to);
    b.append(part.finish());
}

pub fn yongsan_north_yard(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    let Some(h) = &c.track.han else { return };
    let lo = ((if c.dir > 0. { a } else { z }) - h.yongsan) * c.dir;
    let hi = lo + z - a;
    if lo >= END || hi <= START {
        return;
    }
    let at = |s: f64| h.yongsan + s * c.dir;
    let tracks = roads(c);
    // Upstream of the station fan the normal formation is just two tracks
    // wide. Keep a single bed underneath the whole yard across this seam.
    let u = at(js::max(START, lo));
    let v = at(js::min(END, hi));
    // Centre and width.
    let bounds = |d: f64| {
        let mut left = 0.;
        let mut right = gap_at(c, d);
        let s = (d - h.yongsan) * c.dir;
        for road in &tracks.lines {
            if s < road.from || s > road.to {
                continue;
            }
            let x = tracks.x(c, road, s) * c.dir;
            // 막힌 급행 두 선로 쪽으로는 자갈밭이 그 끝에서 40 m에 걸쳐 넓어진다.
            let x = if matches!(road.route, Route::Bay { .. }) { x * smoothstep(road.from, road.from + 40., s) } else { x };
            left = js::min(left, x);
            right = js::max(right, x);
        }
        ((left + right) / 2., right - left + 5.4)
    };
    // Preserve metre-scale ballast UVs as the formation changes width.
    let width = bounds((u + v) / 2.).1;
    let w = width / 2.;
    // 한 지도에서는 두 노선의 장면이 이 바닥을 함께 쓴다. 역 쪽의 자갈밭(way.rs)과 재질과 빛깔이 같다.
    let shared = reference(c);
    let grass = smoothstep(185., 486., js::abs((lo + hi) / 2.));
    let fill = if shared { *Color::of(0xd2ccc6).lerp(Color::of(0xb4ae94), grass) } else { Color::of(0x867c72) };
    b.sweep_with(
        if shared { ballast(&b.kit) } else { Mat::STONE },
        js::min(u, v),
        js::max(u, v),
        &[P(-w, -2.35), P(-w, -0.585), P(w, -0.585), P(w, -2.35)],
        fill,
        if shared { 1.48 } else { 2. },
        if shared { 1.48 } else { 3. },
        Sweep {
            shift: Some(&|d| bounds(d).0),
            stretch: Some(&|d| bounds(d).1 / width),
            height: Some(&|d, x, y| {
                if y > -2. {
                    return y;
                }
                let (mid, wide) = bounds(d);
                js::min(y, rail_foot(c, d, mid + x * wide / width, y, 0., 0.))
            }),
            ..Default::default()
        },
    );
    for r in &tracks.lines {
        let u = js::max(lo, r.from);
        let v = js::min(hi, r.to);
        if v - u < 0.001 {
            continue;
        }
        let left = at(if c.dir > 0. { u } else { v });
        let right = at(if c.dir > 0. { v } else { u });
        let axis = |d: f64| tracks.x(c, r, (d - h.yongsan) * c.dir) * c.dir;
        // Near a set of points the sleepers belong to the other road.
        let joins = |s: f64| r.from != START && s < r.from + 15. && !matches!(r.route, Route::Bay { .. }) || r.to != END && s > r.to - 18.;
        if matches!(r.route, Route::Bay { .. }) && r.from >= lo && r.from < hi {
            stop(b, at(r.from), axis(at(r.from)), -c.dir);
        }
        // On the shared map the roads look like those beside the platforms (way.rs).
        if shared {
            TrackBeds::new(b, left, right, 1., &axis).lay(&axis, |x| *x);
            for q in [-0.751, 0.751] {
                running_rail(b, left, right, q, &axis, true, true);
            }
            let mut sleeper = |d: f64, _: f64| {
                if !joins((d - h.yongsan) * c.dir) {
                    line_one_sleeper(b, d, axis(d), 0., 0.751);
                }
            };
            interval(left, right, 0.625, &mut sleeper, 0.);
            aerial(b, left, right, &axis);
            continue;
        }
        b.sweep_with(
            ballast(&b.kit),
            left,
            right,
            &[P(-2.1, -1.98), P(-1.99, -0.53), P(-1.36, -0.274), P(1.36, -0.274), P(1.99, -0.53), P(2.1, -1.98)],
            0xb6ada1,
            1.7,
            2.,
            Sweep { shift: Some(&axis), ..Default::default() },
        );
        for q in [-0.751, 0.751] {
            b.sweep_with(
                Mat::RAIL_WEB,
                left,
                right,
                &[P(q - 0.07, -0.15), P(q - 0.035, -0.03), P(q + 0.035, -0.03), P(q + 0.07, -0.15)],
                0x724c36,
                1.,
                2.5,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
            b.sweep_with(
                Mat::CHROME,
                left,
                right,
                &[P(q - 0.034, -0.03), P(q - 0.034, 0.), P(q + 0.034, 0.), P(q + 0.034, -0.03)],
                0xd7c9b5,
                1.,
                2.5,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
        }
        let h = wire_height(c, (left + right) / 2.);
        for y in [h, h + 0.93] {
            b.sweep_with(
                Mat::STEEL,
                left,
                right,
                &[P(-0.017, y - 0.018), P(-0.017, y + 0.018), P(0.017, y + 0.018), P(0.017, y - 0.018)],
                0x554b3e,
                1.,
                4.,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
        }
        for i in js::upto(js::ceil(u / 0.69), f64::INFINITY, 1.).take_while(|&i| i * 0.69 < v) {
            let s = i * 0.69;
            let d = at(s);
            let x = axis(d);
            if i % 7. == 0. {
                b.box_(Mat::BASE, d, x, h + 0.46, 0.027, 0.93, 0.027, 0x51463e);
            }
            if joins(s) {
                continue;
            }
            b.box_(Mat::SLEEPER, d, x, -0.24, 2.47, 0.18, 0.26, 0x8c857a);
        }
    }
}
