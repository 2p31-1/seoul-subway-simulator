//! src/scene/yeongdeungpo.ts
use crate::scene::open_concrete;
use super::platform_details::platform_details;
use super::station_survey::station_survey;
use crate::canvas::{canvas_map, css, Align, Font, Pen, Stack};
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::seoul::map::l1::{reference, seen, six};
use crate::material::{mat, Mat, WEB_LOOK};
use crate::scene::askew;
use crate::scene::ballast::{TrackBeds, ballast, concrete_tie, line_one_sleeper};
use crate::scene::catenary::{double_cantilever, drop_pairs, strung, supports_on, suspension};
use crate::scene::geometry::{tint, Batch, Sweep, HALF, P, PI, WHITE};
use crate::scene::open_station::Apron;
use crate::scene::props::placing::platform::{Column, Columns, machine_row_along};
use crate::scene::platform_finish::{OPEN_PAVING, ROOF_DECK};
use crate::scene::signs::Signs;
use crate::scene::track_boards::hang_boards_of;
use crate::scene::concourse::{Flight, Hall, keep_hall};
use crate::scene::stations::landing::{Block, carve};
use crate::scene::turnout::{Axis, rail_centre};
use crate::scene::buffer_stop_model::stop as buffer;
use crate::scene::guro_links::exposed;
use crate::scene::yeongdeungpo_front;
use crate::scene::yeongdeungpo_tracks::{Siding, road, sidings, station_metre};
use crate::scene::verge;
use crate::scene::way::{interval, leaning_rail, running_rail};
use std::sync::Arc;

const SANS: Stack = &["sans-serif"];
/// Distances from the platforms. +1 is the Sindorim side.
/// 벽이 있는 것은 신도림 줄(`noise_w4`)의 근거로 확인, 꼴과 끝은 추정.
const OUTER_EDGE: [(f64, f64, f64, &str); 4] =
    [(153., 357., 1., "ivyBank"), (367., 475., 1., "copedWall"), (153., 210., -1., "lowFence"), (337., 475., -1., "fenceRail")];

// OSM 624851875–82, 315166253/5 and 1418621446–59. The transverse
// origin is midway between the local lines. Positive faces the plaza.
// Resolve the section relative to the selected road for each timetable.
// The mapped yard takes over 465 and 475 m out.
const ROADS: usize = 9;
/// `Number(st.platform) - 1`.
fn active_road(st: &Platform) -> f64 {
    st.platform.as_ref().and_then(|p| p.parse::<f64>().ok()).unwrap_or(f64::NAN) - 1.
}
fn station_place(c: &Course, st: &Platform, d: f64) -> (usize, f64) {
    let active = active_road(st) as usize;
    (active, station_metre(active, (d - st.d) * c.dir))
}
pub fn yeongdeungpo_layout(c: &Course, st: &Platform, d: f64) -> [f64; ROADS] {
    // Every train of the shared map sees the roads of the trunk.
    if let Some(roads) = seen(c, d, &|trunk, at| Some(yeongdeungpo_layout(trunk, trunk.nearest(at), at))) {
        return roads;
    }
    let (active, s) = station_place(c, st, d);
    let origin = road(active, s);
    let own: [f64; ROADS] = std::array::from_fn(|i| (road(i, s) - origin) * c.dir);
    // The trunk meets the roads of OSM where the yard ends. The sidings keep
    // their places between them.
    let near = 1. - smoothstep(300., 475., js::abs(d - st.d));
    let Some([down, up, main, back, _]) = six(c, d).filter(|_| near < 1. && reference(c)) else { return own };
    // 9번은 신도림 쪽에서 475 m부터 지도의 측선이 된다. 그 측선은 본선 하행에서 7.5 m 떨어져 있다.
    // 웹의 모습과 신길 쪽에서는 7번과 8번의 간격을 늘린 자리다.
    let last = if !WEB_LOOK && d > st.d { main - 7.5 } else { back + (main - back) * (own[8] - own[6]) / (own[7] - own[6]) };
    // Roads 5 and 6 lie where OSM has them. 신길 쪽에서는 둘 다 7번에 합쳐진 뒤라 7번과 함께 옮긴다. 세 선로의 자리가 같으면 앞의 것이
    // 쓰여, 7번이 구내의 끝(475 m)에서 지도의 본선에 0.18 m 못 미치고 상행 본선의 레일이 거기서 한 번에 튀었다.
    let [fifth, sixth] = if d < st.d { [back; 2] } else { [own[4], own[5]] };
    let knots = [(own[1], own[1]), (own[2], up), (own[3], down), (own[4], fifth), (own[5], sixth), (own[6], back), (own[7], main), (own[8], last)];
    own.map(|x| {
        let i = knots[1..knots.len() - 1].iter().filter(|k| x < k.0).count();
        let ((a, p), (b, q)) = (knots[i], knots[i + 1]);
        if x >= a { x } else { mix(p + (q - p) * (x - a) / (b - a), x, near) }
    })
}
/// The edges of the platforms. The one of road 5 goes straight on where the
/// track turns away to its points, but keeps to a train that stops there.
fn platform_roads(c: &Course, st: &Platform, d: f64) -> [f64; ROADS] {
    if let Some(roads) = seen(c, d, &|trunk, at| Some(platform_roads(trunk, trunk.nearest(at), at))) {
        return roads;
    }
    let (active, s) = station_place(c, st, d);
    let origin = road(active, s);
    let last = if active == 4 { -140. } else { -90. };
    std::array::from_fn(|i| (road(i, if i == 4 { js::max(s, last) } else { s }) - origin) * c.dir)
}
/// The edges of platforms 1 to 4 and the sides they lie on. Their roads are straight
/// along the trains. That of platform 5 bends away at one end.
pub fn yeongdeungpo_faces(c: &Course, st: &Platform) -> [[f64; 2]; 4] {
    let roads = platform_roads(c, st, st.d);
    std::array::from_fn(|i| {
        let side = if i % 2 != 0 { c.dir } else { -c.dir };
        [roads[i] - side * st.edge, -side]
    })
}
/// The sidings beside a point, on the scale of `yeongdeungpo_layout`.
pub fn yeongdeungpo_sidings(c: &Course, st: &Platform, d: f64) -> Vec<f64> {
    // A place that does not depend on the train, like the roads above.
    let side = |t: &Siding| {
        let on = |c: &Course, d: f64| {
            let (active, s) = station_place(c, c.nearest(d), d);
            t.reaches(s).then(|| [(t.side(s) - road(active, s)) * c.dir])
        };
        match seen::<1>(c, d, &|_, _| Some([0.])) {
            Some(_) => seen(c, d, &on),
            None => on(c, d),
        }
    };
    debug_assert_eq!(c.nearest(d).stop.code, st.stop.code);
    sidings().iter().filter_map(side).map(|[x]| x).collect()
}

/// The main road for one direction: those of platforms 8 and 7, also for a Seoul express, which is on one of them itself.
pub fn yeongdeungpo_axis(c: &Course, st: &Platform, d: f64, down: bool) -> f64 {
    yeongdeungpo_layout(c, st, d)[if down { 7 } else { 6 }]
}

// Replacement for the separately elevated OSM scenery tracks at the station.
pub fn yeongdeungpo_mapped(x: f64, z: f64) -> bool {
    let u = x + 6249.294;
    let v = z - 5577.896;
    let t = -0.89299 * u + 0.45008 * v;
    let q = -0.45008 * u - 0.89299 * v - 2.15;
    // As far as the last siding, which starts beside the platforms.
    let last = if t > 75. && t < 400. { 94. } else { 83. };
    t > -465. && t < 475. && q < 17. && q > js::min(0., (t + 225.) * 0.32) - last
}

/// The walls of `OUTER_EDGE` as runs along the course.
pub(super) fn outer_runs(c: &Course, st: &Platform) -> [verge::Barrier; 4] {
    OUTER_EDGE.map(|(near, far, way, style)| {
        let s = way * c.dir;
        let first = st.d + js::min(s * near, s * far);
        let last = st.d + js::max(s * near, s * far);
        verge::Barrier { first, last, side: c.dir, style, a: first, z: last }
    })
}
/// Their line, and that of the boards between the platforms, to the right of the course.
pub(super) fn outer_line(c: &Course, st: &Platform, d: f64) -> f64 {
    let away = 4.3 + 7.2 * (1. - smoothstep(145., 230., js::abs(d - st.d)));
    yeongdeungpo_layout(c, st, d)[0] + c.dir * away
}
/// Where sidings start at a buffer stop, in metres from the platforms.
const DEAD_ENDS: [f64; 3] = [-218., 93., 181.];
/// The parts of a stretch where something holds, to a metre.
fn runs(a: f64, z: f64, holds: impl Fn(f64) -> bool) -> Vec<[f64; 2]> {
    let n = js::max(1., js::ceil(z - a));
    let step = (z - a) / n;
    let mut out: Vec<[f64; 2]> = vec![];
    for i in js::range(0., n) {
        let u = a + i * step;
        if !holds(u + step / 2.) {
            continue;
        }
        match out.last_mut() {
            Some(last) if js::abs(last[1] - u) < 1e-6 => last[1] = u + step,
            _ => out.push([u, u + step]),
        }
    }
    out
}
pub fn yeongdeungpo_yard(b: &Batch, st: &Platform, a: f64, z: f64) {
    let c = &b.course;
    let active = active_road(st);
    let paired = active < 4.;
    let section = |d: f64| yeongdeungpo_layout(c, st, d);
    let center = |d: f64| section(d)[0];
    let left = |d: f64| center(d) + c.dir * 11.8;
    let place = |d: f64| station_place(c, st, d);
    // The ballast widens to every siding before it starts.
    let right = |d: f64| {
        let (active, s) = place(d);
        let edge = road(8, s) - 5.;
        let reach = |t: &Siding| {
            let near = smoothstep(t.from - 25., t.from, s) * (1. - smoothstep(t.to, t.to + 25., s));
            edge + near * (t.side(s) - 3. - edge)
        };
        (sidings().iter().map(reach).fold(edge, js::min) - road(active, s)) * c.dir
    };
    // The gantries end outside the last siding with a wire, where the footing
    // has room beside a train, and otherwise outside all of them.
    let post = |d: f64| {
        let (active, s) = place(d);
        let mut tracks: Vec<f64> = sidings().iter().filter(|t| t.reaches(s)).map(|t| t.side(s)).collect();
        tracks.push(road(8, s));
        tracks.sort_by(|a, b| b.total_cmp(a));
        let wired = sidings().iter().filter(|t| t.wired && t.reaches(s)).map(|t| t.side(s)).fold(road(8, s), js::min);
        let gap = tracks.windows(2).find(|p| p[0] <= wired + 0.01 && p[0] - p[1] > 4.3);
        (gap.map_or(tracks[tracks.len() - 1] - 3., |p| (p[0] + p[1]) / 2.) - road(active, s)) * c.dir
    };
    let shift = |d: f64| (left(d) + right(d)) * 0.5;
    let width = |d: f64| js::abs(left(d) - right(d)) / 76.;
    let shade = |d: f64| 0.43 + 0.57 * smoothstep(85., 147., js::abs(d - st.d + 32. * c.dir));
    let stone = ballast(&b.kit);
    b.sweep_with(
        stone,
        a,
        z,
        &[P(-38., -0.71), P(-37., -0.47), P(37., -0.47), P(38., -0.71)],
        0xafa797,
        1.6,
        3.,
        Sweep { shift: Some(&shift), lum: Some(&|d, _, _| shade(d)), stretch: Some(&width), ..Default::default() },
    );
    // Boards beside the platforms only. Beyond them the outer edge is a hedge
    // and a coped wall towards Sindorim, and a net and a low fence towards Singil
    // (docs/noise-walls/cab-survey.md).
    let barrier = |d: f64| outer_line(c, st, d);
    for run in outer_runs(c, st) {
        let (from, to, side) = (js::max(a, run.first), js::min(z, run.last), run.side);
        if from < to {
            let run = verge::Barrier { a: from, z: to, ..run };
            verge::barrier(b, &run, side, &barrier, Some(verge::Place { x: &barrier, lift: &|_| 0., deep: 0.7, free: [false; 2] }));
        }
    }
    let lo = js::max(a, st.d - 145.);
    let hi = js::min(z, st.d + 145.);
    if lo < hi {
        b.sweep_with(
            Mat::CEMENT,
            lo,
            hi,
            &[P(-0.11, -0.68), P(-0.11, 0.71), P(0.11, 0.71), P(0.11, -0.68)],
            0x999589,
            1.3,
            2.,
            Sweep { shift: Some(&barrier), ..Default::default() },
        );
        for i in (0..4).map(f64::from) {
            let y = 0.71 + i * 0.5;
            b.sweep_with(
                Mat::BASE,
                lo,
                hi,
                &[P(-0.068, y), P(-0.068, y + 0.484), P(0.068, y + 0.484), P(0.068, y)],
                0x77817d,
                1.,
                2.,
                Sweep { shift: Some(&barrier), ..Default::default() },
            );
        }
        for d in js::upto(js::ceil(lo / 3.) * 3., hi, 3.) {
            b.box_(Mat::STEEL, d, barrier(d), 1.72, 0.2, 2.08, 0.112, 0x777a73);
        }
    }
    let g = rail_centre(1.435);
    let track = |axis: &dyn Fn(f64) -> f64, beside: &dyn Fn(f64) -> Vec<f64>, wired: bool, u: f64, v: f64| {
        // 지붕 밖에서는 줄기가 그리는 선로(way.rs)와 같은 자갈과 체결구를 쓴다. 지붕 밑의 그늘과, 옆으로 30 m보다
        // 멀어 체결구가 보이지 않는 선로는 자갈의 띠만 놓는다.
        let open = [u, (u + v) / 2., v].iter().all(|d| shade(*d) > 0.999 && js::abs(axis(*d)) < 30.);
        // 5번과 6번처럼 옮기는 목록(l1.rs의 `yard_places`)에 없는 선로는 이웃 선로들을 옮긴 몫의 사이에서 줄거나 늘어, 5번의 궤간이
        // 0.09 m까지 좁아졌다. 가운데는 그대로 두고 두 레일을 땅에서 잰 궤간에 놓는다.
        let loose = askew::squeezed(b, axis, u, v, true);
        if open {
            let beds = TrackBeds::new(b, u, v, 1., axis);
            if loose { beds.lay_true(axis, |x| *x) } else { beds.lay(axis, |x| *x) }
        } else {
            b.sweep_with(
                stone,
                u,
                v,
                &[P(-1.91, -0.48), P(-1.32, -0.262), P(1.32, -0.262), P(1.91, -0.48)],
                0xb6ada1,
                1.7,
                2.,
                Sweep { shift: Some(axis), lum: Some(&|d, _, _| shade(d)), ..Default::default() },
            );
        }
        let mut sleeper = |d: f64, _: f64| {
            let parts = exposed([-1.235, 1.235], &beside(d));
            if open && parts[..] == [[-1.235, 1.235]] {
                if loose { askew::true_sleeper(b, u, v, d, axis, g) } else { line_one_sleeper(b, d, axis(d), 0., g) }
                return;
            }
            // 분기기에서는 옆 선로의 침목이 덮지 않는 몫만 남는다. 윗면은 온전한 침목과 같은 높이다.
            for [p, q] in parts {
                b.place(concrete_tie(), Mat::SLEEPER, d, axis(d) + (p + q) / 2., -0.251, q - p, 0.18, 0.26, tint(0x978f83, 0.9 * shade(d)));
            }
        };
        interval(u, v, 0.625, &mut sleeper, 0.);
        for q in [-g, g] {
            if loose { leaning_rail(b, u, v, q, axis, true) } else { running_rail(b, u, v, q, axis, true, true) }
        }
        let taut = |d: f64| strung(c, d, axis);
        for h in if wired { &[5.2, 5.96][..] } else { &[] } {
            b.sweep_with(
                Mat::STEEL,
                u,
                v,
                &[P(-0.014, *h - 0.014), P(-0.014, *h + 0.014), P(0.014, *h + 0.014), P(0.014, *h - 0.014)],
                0x47433d,
                1.,
                3.,
                Sweep { shift: Some(&taut), ..Default::default() },
            );
        }
    };
    let own = |i: usize| i as f64 == active || paired && i as f64 == (js::to_int32(active) ^ 1) as f64;
    for i in (0..ROADS).filter(|i| !own(*i)) {
        let axis = |d: f64| section(d)[i];
        // Roads that are drawn already, and may share their rails with this.
        let beside = |d: f64| {
            let xs = section(d);
            (0..ROADS).filter(|j| own(*j) || *j < i).map(|j| xs[j] - xs[i]).filter(|x| js::abs(*x) < 2.5).collect::<Vec<_>>()
        };
        for [u, v] in runs(a, z, |d| beside(d).iter().all(|x| js::abs(*x) > 0.05)) {
            track(&axis, &beside, true, u, v);
        }
    }
    for (n, t) in sidings().iter().enumerate() {
        let axis = |d: f64| {
            let (active, s) = place(d);
            (t.side(s) - road(active, s)) * c.dir
        };
        let beside = |d: f64| {
            let (x, (active, s)) = (axis(d), place(d));
            let earlier = sidings()[..n].iter().filter(|t| t.reaches(s)).map(|t| (t.side(s) - road(active, s)) * c.dir);
            let near = |q: f64| Some(q - x).filter(|x| js::abs(*x) < 2.5);
            section(d).into_iter().chain(earlier).filter_map(near).collect::<Vec<_>>()
        };
        for [u, v] in runs(a, z, |d| t.reaches(place(d).1)) {
            track(&axis, &beside, t.wired, u, v);
            // The other ends run into a road or on into the map.
            let first = if c.dir > 0. { u } else { v };
            // A stretch may also start just behind the buffer stop.
            let ends = !t.reaches(place(first - 0.5 * c.dir).1);
            if ends && DEAD_ENDS.iter().any(|x| js::abs(x - t.from) < 2.) {
                buffer(b, first, axis(first), -c.dir);
            }
        }
    }
    supports_on(&b.course, a, z, |d, _| {
        let t = (d - st.d) * c.dir;
        let axes = section(d);
        let covered = t >= -141. && t < 75.;
        if !covered {
            let lo = js::min(left(d), post(d));
            let hi = js::max(left(d), post(d));
            let span = hi - lo;
            for q in [lo, hi] {
                b.box_(Mat::CEMENT, d, q, 3.25, 0.4, 7.8, 0.42, 0x999790);
                b.box_(Mat::CEMENT, d, q, 0.37, 0.86, 1.89, 0.91, 0x848178);
            }
            for y in [6.63, 7.26] {
                b.box_(Mat::STEEL, d, (lo + hi) / 2., y, span, 0.095, 0.097, 0x706e65);
            }
            let count = js::ceil(span / 1.45);
            for j in js::range(0., count) {
                let h = if j % 2. != 0. { 0.315 } else { -0.315 };
                b.rod(
                    Mat::STEEL,
                    b.coord(d, lo + span * j / count, 6.945 + h),
                    b.coord(d, lo + span * (j + 1.) / count, 6.945 - h),
                    0.042,
                    0x686861,
                    0.076,
                );
            }
        }
        let (me, s) = place(d);
        let wires = sidings().iter().filter(|t| t.wired && t.reaches(s));
        let wires: Vec<f64> = wires.map(|t| (t.side(s) - road(me, s)) * c.dir).collect();
        // 이웃한 두 선로는 빔에서 내린 기둥 하나에 함께 매달린다(24545).
        let mut live: Vec<f64> = axes.iter().chain(&wires).copied().collect();
        js::sort_by(&mut live, |p, q| p - q);
        live.dedup_by(|p, q| js::abs(*p - *q) < 0.05);
        let pairs = drop_pairs(&live);
        for [near, far] in &pairs {
            double_cantilever(b, d, *near, *far, 6.63);
        }
        for (i, &x) in axes.iter().chain(&wires).enumerate() {
            if pairs.iter().flatten().any(|q| js::abs(q - x) < 0.05) {
                continue;
            }
            if axes.iter().take(i.min(ROADS)).any(|q| js::abs(q - x) < 0.05) && !own(i) {
                continue;
            }
            let i = i as f64;
            if i == active || paired && i == ((js::to_int32(active) ^ 1) as f64) {
                suspension(b, d, x, if i % 2. != 0. { 1. } else { -1. }, 6.63, None);
            } else {
                b.box_(Mat::STEEL, d, x, 6.29, 0.056, 0.66, 0.058, 0x747674);
                b.box_(Mat::STEEL, d, x + 0.73, 5.92, 0.04, 1.4, 0.04, 0x747674);
                // 당김쇠는 비켜 잡은 전선까지 닿는다.
                let toe = if i < ROADS as f64 { strung(c, d, &|d| section(d)[i as usize]) } else { x };
                b.box_(Mat::STEEL, d, (toe + x + 0.75) / 2., 5.2, js::abs(x + 0.75 - toe) + 0.03, 0.043, 0.043, 0x747674);
            }
        }
    });
}

// The intercity islands do not carry the Line 1 station number or
// directions to Singil and Sindorim. The shuttle also has its own board.
const NAMEBOARD: &str = "yeongdeungpo-name-";
fn nameboard(b: &Batch, number: usize) -> Mat {
    let name = format!("{NAMEBOARD}{number}");
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(672., 144., |g, w, h| paint_nameboard(g, w, h, number))), 0.92);
    }
    b.own_sign(key);
    key
}
fn paint_nameboard(g: &Pen, w: f64, h: f64, number: usize) {
    let destination = [
        "",
        "서울역 · 연천",
        "인천 · 신창",
        "용산 급행",
        "동인천 급행",
        "광명 셔틀 · 서울역",
        "용산 · 서울",
        "용산 · 서울",
        "부산 · 목포",
        "부산 · 목포",
    ];
    g.set_fill_style(css("#164376"));
    g.fill_rect(0., 0., w, h);
    g.set_fill_style(css("#fff"));
    g.set_text_align(Align::Center);
    if number == 0 {
        g.set_font(Font::new(SANS, 700, 89.));
        g.fill_text("영등포역", 173., 103., None);
        g.set_font(Font::new(SANS, 400, 45.));
        g.fill_text("Yeongdeungpo", 499., 90., 304.);
        return;
    }
    g.set_font(Font::new(SANS, 700, 84.));
    g.fill_text("영등포", 180., 83., None);
    g.set_font(Font::new(SANS, 400, 38.));
    g.fill_text("Yeongdeungpo", 180., 127., None);
    g.set_fill_style(css("#ffdb52"));
    g.set_font(Font::new(SANS, 700, 72.));
    g.fill_text(&number.to_string(), 490., 73., None);
    g.set_fill_style(css("#fff"));
    g.set_font(Font::new(SANS, 700, 38.));
    g.fill_text(destination[number], 490., 122., 305.);
}

/// Hung across an intercity platform: the number, its trains and where they go (29868, 29869).
/// The trains are named in plain letters. Platforms 6 and 7 were not photographed; their
/// wording follows the nameboard.
fn way_sign(b: &Batch, number: usize, right: bool) -> Mat {
    let name = format!("yeongdeungpo-way-{number}-{}", if right { "r" } else { "l" });
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(768., 192., |g, w, h| paint_way_sign(g, w, h, number, right))), 0.92);
    }
    b.own_sign(key);
    key
}
fn paint_way_sign(g: &Pen, w: f64, h: f64, number: usize, right: bool) {
    g.set_fill_style(css("#17489b"));
    g.fill_rect(0., 0., w, h);
    // From the outer edge: arrow, number, then the kinds of train.
    let at = |x: f64| if right { w - x } else { x };
    g.set_fill_style(css("#fff"));
    g.set_text_align(Align::Center);
    g.set_font(Font::new(SANS, 700, 92.));
    g.fill_text(if right { "→" } else { "←" }, at(66.), 98., None);
    g.set_font(Font::new(SANS, 700, 108.));
    g.fill_text(&number.to_string(), at(172.), 104., None);
    for (k, (kind, paint)) in [("KTX", "#2f5fb0"), ("ITX-새마을", "#5fa83c"), ("무궁화", "#5fa83c")].into_iter().enumerate() {
        let x = at(302. + 156. * k as f64);
        g.set_fill_style(css(paint));
        g.fill_rect(x - 72., 34., 144., 62.);
        g.set_fill_style(css("#fff"));
        g.set_font(Font::new(SANS, 700, 32.));
        g.fill_text(kind, x, 77., 136.);
    }
    let [korean, english] = if number > 7 {
        ["부산 광주송정 목포 여수EXPO 장항 방면", "To Busan Gwangjusongjeong Mokpo Yeosu-EXPO Janghang"]
    } else {
        ["용산 서울 방면", "To Yongsan Seoul"]
    };
    g.set_font(Font::new(SANS, 700, 40.));
    g.fill_text(korean, w / 2., 144., w - 40.);
    g.set_font(Font::new(SANS, 400, 22.));
    g.fill_text(english, w / 2., 176., w - 40.);
}
fn way_signs(b: &Batch, d: f64, x: f64, floor: f64, roads: [usize; 2], section: [f64; ROADS]) {
    let (wide, tall, y) = (2.4, 0.6, floor + 2.85);
    for road in roads {
        let side = if section[road] > x { 1. } else { -1. };
        let q = x + side * 1.75;
        b.box_(Mat::BASE, d, q, y, wide + 0.04, tall + 0.04, 0.14, 0xb9bdbd);
        for o in [-1., 1.] {
            b.rod(Mat::STEEL, b.coord(d, q + o * 0.9, y + tall / 2.), b.coord(d, q + o * 0.9, CHORD), 0.018, 0x4c4f52, 0.);
        }
        // Someone looking up the line has the larger offset on the right.
        for (ahead, yaw) in [(-1., 0.), (1., PI)] {
            b.face(way_sign(b, road + 1, side * ahead * b.layout_sign(d) < 0.), d + ahead * 0.075, q, y, wide, tall, yaw, WHITE, 0.);
        }
    }
}
/// A steel railing along the edge with the board against passing trains (29867).
fn caution_rail(b: &Batch, d: f64, x: f64, floor: f64, inward: f64) {
    let name = "yeongdeungpo-caution";
    let key = mat(name);
    if !b.kit.has(key) {
        b.kit.sign(name, &Arc::new(canvas_map(384., 224., |g, w, h| {
            g.set_fill_style(css("#1d3f8f"));
            g.fill_rect(0., 0., w, h);
            g.set_text_align(Align::Center);
            g.set_fill_style(css("#f08a3c"));
            g.set_font(Font::new(SANS, 700, 58.));
            g.fill_text("통과열차주의", w / 2., 96., w - 36.);
            g.set_fill_style(css("#fff"));
            g.set_font(Font::new(SANS, 400, 25.));
            g.fill_text("안전선 안쪽으로 물러나 주세요", w / 2., 156., w - 36.);
        })), 0.92);
    }
    b.own_sign(key);
    let (long, tall) = (2.6, 1.15);
    for y in [0.14, tall] {
        b.box_(Mat::STEEL, d, x, floor + y, 0.05, 0.05, long, 0xb4b7b6);
    }
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, d + o * long / 2., x, floor + tall / 2., 0.06, tall, 0.06, 0xb4b7b6);
    }
    for k in js::range(1., 13.) {
        b.box_(Mat::STEEL, d + (k / 13. - 0.5) * long, x, floor + 0.64, 0.024, 1., 0.024, 0xb4b7b6);
    }
    b.box_(Mat::BASE, d - 0.3, x + inward * 0.035, floor + 0.8, 0.02, 0.56, 0.94, 0x1d3f8f);
    b.face(key, d - 0.3, x + inward * 0.05, floor + 0.8, 0.9, 0.52, inward * HALF, WHITE, 0.);
}

// 1 is a side platform. 2/3 and 4/5 are shared high islands, 6/7 and 8/9
// are lower and displaced towards Sindorim. Their railheads share y = 0.
// Rear camera 11Lu96qJOYE 9:37–9:52.
// Tubular space frame under brown corrugated sheets, with a roof light along
// the ridge (#480, #24534, #25956, #29864). Sizes are read from the photographs.
const EAVES: f64 = 73.;
const CHORD: f64 = 4.86;
const MINT: u32 = 0x5fae9c;
fn truss_roof(b: &Batch, at: &dyn Fn(f64) -> f64, [u, v]: [f64; 2], mid: Axis, half: Axis, deck: u32, round: bool) {
    let (a, z) = (js::min(at(u), at(v)), js::max(at(u), at(v)));
    let top = |q: f64| 6. - 0.55 * js::abs(q);
    let along = || Sweep { shift: Some(mid), stretch: Some(half), ..Default::default() };
    for o in [-1., 1.] {
        b.sweep_with(ROOF_DECK, a, z, &[P(o * 0.14, top(0.14)), P(o, top(1.))], deck, 0.8, 3., along());
        let skin = [P(o * 0.14, top(0.14) + 0.08), P(o, top(1.) + 0.08), P(o, top(1.) - 0.13)];
        b.sweep_with(open_concrete::roof(b), a, z, &skin, 0x7f8587, 1., 3., along());
    }
    let light = [P(-0.15, top(0.14) + 0.12), P(0., top(0.) + 0.2), P(0.15, top(0.14) + 0.12)];
    b.sweep_with(Mat::GLASS, a, z, &light, 0xf1ead6, 1., 3., along());
    let bays = 4.;
    let n = js::round((v - u) / 2.7);
    let pitch = (v - u) / n;
    let node = |i: f64, j: f64| {
        let d = at(u + i * pitch);
        b.coord(d, mid(d) + half(d) * 0.88 * (2. * j / bays - 1.), CHORD)
    };
    let apex = |i: f64, j: f64| {
        let d = at(u + (i + 0.5) * pitch);
        let q = 0.88 * (2. * (j + 0.5) / bays - 1.);
        b.coord(d, mid(d) + half(d) * q, top(q) - 0.07)
    };
    for i in js::range_to(0., n) {
        for j in js::range_to(0., bays) {
            if j < bays {
                b.rod(Mat::PAINT, node(i, j), node(i, j + 1.), 0.032, MINT, 0.064);
            }
            if i == n {
                continue;
            }
            b.rod(Mat::PAINT, node(i, j), node(i + 1., j), 0.036, MINT, 0.072);
            if j == bays {
                continue;
            }
            if i < n - 1. {
                b.rod(Mat::PAINT, apex(i, j), apex(i + 1., j), 0.03, MINT, 0.06);
            }
            for [k, l] in [[i, j], [i + 1., j], [i, j + 1.], [i + 1., j + 1.]] {
                b.rod(Mat::PAINT, node(k, l), apex(i, j), 0.026, MINT, 0.052);
            }
        }
    }
    if round {
        // Round lamps in place of the tubes over the intercity platforms (29867, 29869).
        for d in js::upto(a + 2.2, z, 7.2) {
            for o in [-1., 1.] {
                let x = mid(d) + o * (half(d) - 1.3);
                b.pole(Mat::STEEL, d, x, CHORD - 0.12, 0.05, 0.16, 0x5f6164);
                b.pole(Mat::LAMP, d, x, CHORD - 0.24, 0.21, 0.08, 0xe8ece6);
            }
        }
        return;
    }
    for o in [-1., 1.] {
        let line = |d: f64| mid(d) + o * (half(d) - 0.9);
        let tube = [P(-0.06, CHORD - 0.16), P(0.06, CHORD - 0.16)];
        b.sweep_with(Mat::STRIP, a, z, &tube, 0xe0e7df, 1., 3., Sweep { shift: Some(&line), ..Default::default() });
    }
}

pub fn yeongdeungpo_station(
    b: &Batch,
    st: &Platform,
    _aprons: &[Apron],
    labels: &Signs,
    f: f64,
    _gap: f64,
    bench: &dyn Fn(f64, f64, f64),
) {
    let detail = platform_details(&b.course.line.code, &st.stop.code, 0.);
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let c = &b.course;
    let dir = c.dir;
    let at = |t: f64| st.d + dir * t;
    let local = platform_details(if c.line.code == "K1G" { "K1" } else { &c.line.code }, &st.stop.code, 1.);
    let active = active_road(st);
    let section = |d: f64| platform_roads(c, st, d);
    let center = section(st.d);
    let edge = st.edge;
    let mut stairs = vec![];
    for first in [0., 1., 3., 5., 7.] {
        let last = if first == 0. { 0. } else { first + 1. };
        let high = first < 5.;
        let h = if high { f } else { 0.5 };
        let a = at(if high { -136. } else { -76. });
        let z = at(if high {
            138.
        } else {
            if first == 5. {
                385.
            } else {
                370.
            }
        });
        let lo = js::min(a, z);
        let hi = js::max(a, z);
        let mid = |d: f64| {
            let xs = section(d);
            if first == 0. {
                xs[0] + dir * (edge + 4.15)
            } else {
                (xs[first as usize] + xs[last as usize]) / 2.
            }
        };
        let half = |d: f64| {
            let xs = section(d);
            if first == 0. {
                4.15
            } else {
                js::abs(xs[first as usize] - xs[last as usize]) / 2. - (if high { edge } else { 1.73 })
            }
        };
        let span = half(st.d) * 2.;
        let x = mid(st.d);
        b.sweep_with(
            Mat::CEMENT,
            lo,
            hi,
            &[P(-1., -0.48), P(-1., h - 0.13), P(1., h - 0.13), P(1., -0.48)],
            0x918d84,
            0.48,
            3.,
            Sweep { shift: Some(&mid), stretch: Some(&half), ..Default::default() },
        );
        // The tubes under the building light the floor (#28378, #19201).
        let lit = |d: f64, _: f64, _: f64| if dir * (d - st.d) < EAVES { 2.2 } else { 1. };
        b.sweep_with(
            OPEN_PAVING,
            lo,
            hi,
            &[P(-4.2, h - 0.14), P(-4.2, h), P(4.2, h), P(4.2, h - 0.14)],
            if high { survey.floor.unwrap_or(0xbbb9ae) } else { 0x918e82 },
            2.1,
            3.,
            Sweep { shift: Some(&mid), stretch: Some(&|d| half(d) / 4.2), lum: high.then_some(&lit as &dyn Fn(f64, f64, f64) -> f64), ..Default::default() },
        );
        for end in [a, z] {
            b.box_(Mat::CEMENT, end, mid(end), (h - 0.47) / 2., half(end) * 2., h + 0.47, 0.14, 0x88847e);
        }
        for end in [a, z] {
            let w = half(end) * 2. - 0.6;
            for y in [0.41, 0.72, 1.05] {
                b.box_(Mat::STEEL, end, mid(end), h + y, w, 0.044, 0.046, 0x777772);
            }
            for j in (0..=6).map(f64::from) {
                b.box_(Mat::STEEL, end, mid(end) + w * (j / 6. - 0.5), h + 0.53, 0.055, 1.06, 0.058, 0x777772);
            }
        }
        let edges = [first, last];
        for &i in if first == 0. { &edges[..1] } else { &edges[..] } {
            let sign = if i % 2. != 0. { 1. } else { -1. };
            let side = sign * dir;
            let face = |d: f64| section(d)[i as usize] - side * (if high { edge } else { 1.73 });
            let stripe = |d: f64| face(d) - side * (if high { 0.68 } else { 0.57 });
            b.sweep_with(
                open_concrete::tactile(b, Mat::BUMPS, true),
                lo,
                hi,
                &[P(-0.15, h + 0.0105), P(0.15, h + 0.0105)],
                0xf5ca53,
                0.3,
                2.,
                Sweep { shift: Some(&stripe), ..Default::default() },
            );
            b.sweep_with(
                Mat::BASE,
                lo,
                hi,
                &[P(-0.06, h + 0.01), P(0.06, h + 0.01)],
                0xe4dfc9,
                1.,
                2.,
                Sweep { shift: Some(&|d| face(d) - side * 0.085), ..Default::default() },
            );
            if !high {
                // Red and yellow by turns up to the tactile paving, photographed
                // in March 2024.
                let across = |d: f64, q: f64| b.coord(d, face(d) - side * q, h + 0.011);
                let piece = 0.72;
                for (n, u) in js::upto(lo, hi, piece).enumerate() {
                    let v = js::min(hi, u + piece);
                    let mut corners = [across(u, 0.15), across(v, 0.15), across(v, 0.41), across(u, 0.41)];
                    if side < 0. {
                        corners.reverse();
                    }
                    let [p, q, r, s] = corners;
                    b.quad(Mat::PAINT, p, q, r, s, if n % 2 == 0 { 0xb23a45 } else { 0xe6b93c }, 1.);
                }
            }
            // On the shared map every face has the doors of station.rs.
            if !high || i == active || labels.both() && (i < 4. || c.line.shared) {
                continue;
            }
            // The screens follow the curve at the ends of the platform.
            let glass = |d: f64| face(d) - side * 0.17;
            let (from, to) = (st.d - 105., st.d + 105.);
            // Pale under the tubes as well (#28378).
            let lit = |d: f64| if dir * (d - st.d) < EAVES { 2.4 } else { 1.1 };
            let lum = |d: f64, _: f64, _: f64| lit(d);
            b.sweep_with(
                Mat::GLASS,
                from,
                to,
                &[P(-0.018, h), P(-0.018, h + 2.2), P(0.018, h + 2.2), P(0.018, h)],
                0x77948e,
                1.,
                3.,
                Sweep { shift: Some(&glass), ..Default::default() },
            );
            b.sweep_with(
                Mat::STEEL,
                from,
                to,
                &[P(-0.12, h + 2.2), P(-0.12, h + 2.94), P(0.12, h + 2.94), P(0.12, h + 2.2), P(-0.12, h + 2.2)],
                0xc3c7c8,
                1.,
                3.,
                Sweep { shift: Some(&glass), lum: Some(&lum), ..Default::default() },
            );
            b.sweep_with(
                Mat::BASE,
                from,
                to,
                &[P(-0.05, h + 0.02), P(-0.05, h + 0.42), P(0.05, h + 0.42), P(0.05, h + 0.02)],
                0xbfc3c4,
                1.,
                3.,
                Sweep { shift: Some(&glass), lum: Some(&lum), ..Default::default() },
            );
            b.sweep_with(
                Mat::PAINT,
                from,
                to,
                &[P(side * 0.139, h + 2.2865), P(side * 0.139, h + 2.3335)],
                0x29507a,
                1.,
                3.,
                Sweep { shift: Some(&glass), ..Default::default() },
            );
            for d in [from, to] {
                b.box_(Mat::STEEL, d, glass(d), h + 2.57, 0.23, 0.73, 0.04, 0xb2b3ac);
            }
            for t in js::through(-104., 104., 2.) {
                let d = at(t);
                b.box_(Mat::STEEL, d, glass(d), h + 1.12, 0.1, 2.24, 0.079, tint(0xb9bcbd, lit(d)));
                if t % 20. == 0. {
                    b.face(nameboard(b, i as usize + 1), d, glass(d) + side * 0.127, h + 2.64, 3.12, 0.57, side * HALF, WHITE, 0.);
                }
            }
        }
        // The intercity canopies continue into daylight west of the hall.
        let start = if high { -135. } else { -70. };
        let end = if high { 134. } else { 354. };
        let (roof, lining) = (if high { 4.95 } else { 5.05 }, 5.7);
        let soffit = 0xc2c7b7;
        // The station building covers the platforms up to here. Beyond it they
        // have roofs of their own on tubular trusses.
        let l = js::min(at(start), at(EAVES));
        let r = js::max(at(start), at(EAVES));
        truss_roof(b, &at, [EAVES, end], &mid, &half, detail.ceiling.unwrap_or(0xa38d78), !high);
        let opening = [at(-30.), at(-2.)];
        let along = || Sweep { shift: Some(&mid), stretch: Some(&half), ..Default::default() };
        for [a, z] in [[l, js::min_of(opening)], [js::max_of(opening), r]] {
            if high {
                // A corrugated lining hangs over the middle, with the dark slab on both
                // sides of it (#28378, #19201).
                b.sweep_with(ROOF_DECK, a, z, &[P(0.62, lining), P(-0.62, lining)], 0x8e8a86, 0.8, 3., along());
                for s in [-1., 1.] {
                    let q = s * 0.62;
                    let rim = [P(q - 0.01, lining + 0.3), P(q - 0.01, lining - 0.04), P(q + 0.01, lining - 0.04), P(q + 0.01, lining + 0.3)];
                    b.sweep_with(Mat::PAINT, a, z, &rim, 0x5c5a57, 1., 3., along());
                }
            } else {
                let slab = [P(-1., roof), P(-1., roof + 0.25), P(1., roof + 0.25), P(1., roof)];
                b.sweep_with(Mat::PAINT, a, z, &slab, soffit, 0.62, 3., along());
                b.sweep_with(Mat::PAINT, a, z, &[P(1., roof), P(-1., roof)], soffit, 0.62, 3., along());
            }
        }
        if !high {
            for side in [-1., 1.] {
                let band = span / 2. - 1.38;
                b.box_(Mat::PAINT, at(-16.), x + side * (1.38 + band / 2.), roof + 0.125, band, 0.25, 28., 0x6e706a);
            }
        }
        for side in [-1., 1.] {
            let rim = |d: f64| mid(d) + side * (half(d) - 0.84);
            b.sweep_with(
                Mat::STRIP,
                l,
                r,
                &[P(-0.06, roof - 0.059), P(0.06, roof - 0.059)],
                0xe0e7df,
                1.,
                3.,
                Sweep { shift: Some(&rim), ..Default::default() },
            );
            if high {
                for d in js::upto(l + 2., r, 8.) {
                    b.box_(Mat::STEEL, d, rim(d), (roof + 6.57) / 2., 0.035, 6.57 - roof, 0.035, 0x5f6164);
                }
            } else {
                let fascia = [P(-0.1, roof - 0.17), P(-0.1, roof + 0.16), P(0.1, roof + 0.16), P(0.1, roof - 0.17)];
                let edge = |d: f64| mid(d) + side * (half(d) - 0.14);
                b.sweep_with(Mat::BASE, l, r, &fascia, 0x5f676a, 1., 3., Sweep { shift: Some(&edge), ..Default::default() });
            }
        }
        let mut sold = false;
        let mut clear = Columns::new(b, &st.stop.code, st.d);
        for t in js::upto(start + 4., end, 9.) {
            let d = at(t);
            let q = mid(d);
            let under = t < EAVES;
            let top = if under { 6.92 } else { CHORD };
            let stairs = t > -31. && t < 2.;
            if stairs {
                continue;
            }
            if under {
                // Under the building: cream above a red band, green below.
                b.box_(Mat::CEMENT, d, q, (top + h) / 2., 0.73, top - h, 0.78, 0xc9c4b9);
                b.box_(Mat::PAINT, d, q, h + 0.82, 0.75, 1.64, 0.8, if high { 0x4c9a7c } else { 0x388b79 });
                b.box_(Mat::PAINT, d, q, h + 0.09, 0.77, 0.18, 0.82, 0x26252a);
                b.box_(Mat::PAINT, d, q, h + 1.78, 0.75, 0.28, 0.8, if high { 0xa8503c } else { 0x9d4a4b });
            } else {
                let plinth = local.base_height.unwrap_or(0.16);
                b.pole(Mat::PAINT, d, q, (top + h) / 2., 0.25, top - h, local.post_color.filter(|_| first == 1.).unwrap_or(if high { MINT } else { 0x4aa888 }));
                b.pole(Mat::BASE, d, q, h + plinth / 2., 0.262, plinth, local.base.unwrap_or(0x26252a));
                clear.add(Column { d, x: q, r: 0.262, floor: h });
                if high {
                    b.pole(Mat::PAINT, d, q, h + 1.72, 0.256, 0.34, local.band.unwrap_or(0xb14f34));
                }
                if !high {
                    // A drain runs down beside each post (29868, 31878).
                    b.rod(Mat::PAINT, b.coord(d + 0.45, q, h), b.coord(d + 0.45, q, top), 0.055, 0x4aa888, 0.);
                }
                for s in [-1., 1.] {
                    b.rod(Mat::PAINT, b.coord(d, q, top - 0.7), b.coord(d, q + s * 1.5, CHORD), 0.05, MINT, 0.1);
                }
            }
            if under {
                let girder = local.beam.filter(|_| first == 1.).or(survey.beam).filter(|_| high).unwrap_or(0x767974);
                b.box_(Mat::STEEL, d, q, if high { lining + 0.18 } else { roof - 0.16 }, half(d) * 1.93, 0.25, 0.21, girder);
            }
            if !sold && !under && t > 2. && t < end - 14. && js::abs(t - start - 4.) % 36. == 18. {
                sold = machine_row_along(b, if high { &*st.stop.code } else { "139 far" }, at(t + 4.5), mid(at(t + 4.5)), dir, h, dir);
            }
            if !high && !under && t < end - 14. {
                let turn = js::abs(t - start - 4.) % 36.;
                if turn == 27. {
                    way_signs(b, at(t + 4.5), mid(at(t + 4.5)), h, [first as usize, last as usize], section(at(t + 4.5)));
                }
                // Railings stand at the inner faces, 7 and 8 (29867). Their spacing is an estimate.
                if turn == 0. || turn == 18. {
                    let i = (if first == 5. { last } else { first }) as usize;
                    let u = at(t + 2.);
                    let side = if section(u)[i] > mid(u) { 1. } else { -1. };
                    caution_rail(b, u, section(u)[i] - side * (1.73 + 1.), h, -side);
                }
            }
            // Across the platform, one for each track (2965, 29861). The bay past the
            // stairs has some in place of those that would hang over them.
            let bay = js::round((t - start - 4.) / 9.);
            if high && (bay % 4. == 2. || bay == 15.) && js::abs(t + 4.5) < 112. {
                let (u, m) = (at(t + 4.5), t + 4.5);
                let xs = section(u);
                let near = |way: f64| {
                    let road = if first == 0. || (xs[first as usize] - mid(u)) * way > 0. { first } else { last };
                    road % 2. == active % 2.
                };
                let ceiling = if m < EAVES { lining - 0.04 } else { CHORD - 0.16 };
                let span = [mid(u) - half(u), mid(u) + half(u), if first == 0. { dir } else { 0. }];
                hang_boards_of(b, st, labels, u, span, h, &|_| ceiling, 0., &near);
            }
            let board = t < end - 10. && js::abs(t - start - 4.) % 36. == 0.;
            if board && high && labels.plaque.is_some() {
                // In the bays between those of the arrival boards (33587, 33588).
                let (u, m) = (at(t + 4.5), t + 4.5);
                if m < -34. || m > 5. {
                    let near = |road: f64| road % 2. == active % 2.;
                    let ceiling = if m < EAVES { lining - 0.04 } else { CHORD - 0.16 };
                    hang_names(b, st, labels, [u, mid(u)], [h + 2.72, ceiling], |s| if first == 0. { near(first) } else { near(if s == dir { last } else { first }) });
                }
            } else if board {
                for s in [-1., 1.] {
                    b.box_(Mat::BASE, d, q + s * 0.42, h + 2.07, 0.1, 0.78, 3.44, 0x172733);
                    b.face(
                        nameboard(b, 1 + (if s == dir { first } else { last }) as usize),
                        d,
                        q + s * 0.478,
                        h + 2.07,
                        3.3,
                        0.69,
                        s * HALF,
                        WHITE,
                        0.,
                    );
                }
                if let (true, Some(wood)) = (first == 1., local.bench) {
                    let seat = at(t + 4.);
                    let u = mid(seat);
                    for k in [-1., 0., 1.] {
                        b.box_(Mat::PAINT, seat, u + k * 0.154, h + 0.444, 0.146, 0.064, 2.42, wood);
                    }
                    for k in [-0.89, 0.89] {
                        b.box_(Mat::STEEL, seat + k, u, h + 0.21, 0.34, 0.42, 0.105, 0x646660);
                    }
                } else if high {
                    bench(at(t + 4.), q, dir);
                }
            }
        }
        // Stairs to the concourse above the platform.
        let w = js::min(span - 2.8, 2.48);
        stairs.push([x, w]);
        #[cfg(test)]
        crate::scene::props::placing::platform::clear::flight([at(-30.), at(STAIR_HEAD)], x, 0.);
        for j in (0..STEPS).map(f64::from) {
            let y = h + (HALL_FLOOR - h) * (j + 1.) / f64::from(STEPS);
            b.box_(Mat::BASE, at(-30. + j * 0.31), x, (h + y) / 2., w, y - h, 0.315, 0x969991);
            b.box_(Mat::STEEL, at(-30.147 + j * 0.31), x, y, w, 0.022, 0.043, 0xd9d8c8);
        }
        for s in [-1., 1.] {
            let rail = x + w * s / 2.;
            b.rod(Mat::STEEL, b.coord(at(-30.), rail, h + 1.05), b.coord(at(STAIR_HEAD), rail, HALL_FLOOR + 1.), 0.045, 0xcfcebd, 0.);
            b.box_(Mat::TILE, at(-10.), rail, (7.05 + h) / 2., 0.16, 7.05 - h, 16.5, 0xbdbbb0);
        }
        b.box_(Mat::BASE, at(-31.), x, h + 2.58, 2.64, 0.59, 0.12, 0x282f33);
        b.face(labels.exit, at(-31.08), x, h + 2.58, 2.54, 0.53, if dir > 0. { 0. } else { PI }, WHITE, 0.);
    }
    // The two overpass piers land in the gaps between the running
    // lines. Place them on the intercity island and beyond platform 2/3.
    let offset = station_offset(c, st);
    for [t, i] in [[105., 5.], [178., 1.]] {
        let d = at(t - offset);
        let xs = section(d);
        let q = (xs[i as usize] + xs[(i + 1.) as usize]) / 2.;
        b.box_(Mat::CEMENT, d, q, 3.62, 1.57, 8.6, 2.22, 0x93928c);
        b.box_(Mat::CEMENT, d, q, 7.99, 4.8, 0.78, 3.1, 0x868581);
    }
    let hall = plan_concourse(c, st, &stairs);
    station_building(b, st, &center, &hall, &stairs);
}

/// The name between two tracks. A face names the way of the trains behind it, and
/// `near` tells whether they go that of the player.
fn hang_names(b: &Batch, st: &Platform, labels: &Signs, [d, q]: [f64; 2], [y, ceiling]: [f64; 2], near: impl Fn(f64) -> bool) {
    b.box_(Mat::STEEL, d, q, y, 0.136, 0.876, 2.51, super::stations::korail_boards::RIM);
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, d + s * 0.9, q, (y + ceiling) / 2., 0.05, ceiling - y, 0.05, 0x888d92);
        let far = !near(s);
        // The arrow turns over where the face looks the other way.
        let inner = far != (s == st.side);
        if inner && st.layout.as_deref() == Some("island") {
            continue;
        }
        b.face(labels.name_inside(far, inner), d, q + s * 0.072, y, 2.4, 0.8, s * HALF, WHITE, 0.);
    }
}
fn station_offset(c: &Course, st: &Platform) -> f64 {
    if c.line.code == "K1G" {
        16.4
    } else {
        if st.platform.as_deref() == Some("8") || st.platform.as_deref() == Some("5") {
            2.4
        } else {
            0.
        }
    }
}

/// Rail-relative floor of the concourse, just over the slab of the building.
const HALL_FLOOR: f64 = 8.12;
/// Treads of the stairs from every platform, from 30 m on the Singil side.
const STEPS: u32 = 43;
const STAIR_HEAD: f64 = -30. + 0.31 * STEPS as f64;
/// The floor is open from where heads would meet the beams below it.
const WELL: [f64; 2] = [-23.5, STAIR_HEAD - 0.13];
/// The ticket hall in the lower storey of the department store, over the stairs
/// of all platforms. The plan is that of the other halls; its place follows
/// the stairs and its size is an estimate.
fn plan_concourse(c: &Course, st: &Platform, stairs: &[[f64; 2]]) -> Arc<Hall> {
    let left = js::min_of(stairs.iter().map(|s| s[0])) - 4.4;
    let right = js::max_of(stairs.iter().map(|s| s[0])) + 4.4;
    // It is laid out along the course and turned where trains run the other way.
    let x = |x: f64| if c.dir < 0. { left + right - x } else { x };
    let middle = (left + right) / 2.;
    let gate = WELL[1] + 6.5;
    let hall = Hall {
        y: HALL_FLOOR,
        a: st.d + WELL[0] - 5.,
        gate: st.d + gate,
        z: st.d + gate + 13.,
        left,
        right,
        flights: stairs.iter().map(|&[at, w]| Flight { d: st.d - 30.15, x: x(at), width: w + 0.1, low: 0., count: 0. }).collect(),
        well: WELL.map(|t| st.d + t),
        mouths: [middle - 4.1, middle + 4.1],
        turn: (c.dir < 0.).then_some(st.d),
        ..Hall::default()
    };
    keep_hall(c, st, hall.above())
}

/// The slab before the plaza front: from and to along the line and across it,
/// on the plan of the station, and its top above the rail.
const PLAZA: [f64; 4] = [-83., 49., 52., 68.];
const PLAZA_TOP: f64 = -0.64 + 0.19 / 2.;
/// The same on the scale of the course, with the height of its top.
pub fn yeongdeungpo_plaza(c: &Course, st: &Platform) -> ([f64; 4], f64) {
    let [from, to, near, far] = PLAZA;
    let at = |t: f64| st.d + c.dir * (t - station_offset(c, st));
    let first = platform_roads(c, st, st.d)[0];
    let x = |q: f64| first + c.dir * (q - road(0, 0.));
    ([at(from), at(to), x(near), x(far)], c.frame(st.d).y + PLAZA_TOP)
}

// OSM 624851882 records the stepped station footprint. The concourse,
// shop storeys and rooftop plant are visual estimates from the aerial view.
fn station_building(b: &Batch, st: &Platform, tracks: &[f64], hall: &Hall, stairs: &[[f64; 2]]) {
    let dir = b.course.dir;
    let offset = station_offset(&b.course, st);
    let at = |t: f64| st.d + dir * (t - offset);
    let x = |q: f64| tracks[0] + dir * (q - road(0, 0.));
    let box_ = |key: Mat, t: f64, q: f64, y: f64, w: f64, h: f64, l: f64, color: u32| b.box_(key, at(t), x(q), y, w, h, l, color);
    // The hall and the shafts of the stairs, in the coordinates of the plan.
    let across = |q: f64| dir * (q - x(0.));
    let span = |p: f64, q: f64| [js::min(p, q), js::max(p, q)];
    let mut voids: Vec<Block> = stairs
        .iter()
        .map(|&[x, w]| [WELL.map(|t| t + offset), span(across(x - w / 2. - 0.16), across(x + w / 2. + 0.16)), [5.5, HALL_FLOOR]])
        .collect();
    let room = [hall.a - 0.3, hall.z + 2.3].map(|d| d - st.d + offset);
    voids.push([room, span(across(hall.left - 0.3), across(hall.right + 0.3)), [HALL_FLOOR - 0.03, HALL_FLOOR + 3.4]]);
    let cut_box = |key: Mat, t: f64, q: f64, y: f64, w: f64, h: f64, l: f64, color: u32| {
        for [[a, z], [p, q], [low, high]] in carve([[t - l / 2., t + l / 2.], [q - w / 2., q + w / 2.], [y - h / 2., y + h / 2.]], &voids) {
            box_(key, (a + z) / 2., (p + q) / 2., (low + high) / 2., q - p, high - low, z - a, color);
        }
    };
    cut_box(Mat::CEMENT, -35., -16.5, 7.5, 70., 1.18, 210., 0x595750);
    // The road deck cuts diagonally across the corner of the plan. Step
    // the rear wing back along it, rather than enclosing the overpass.
    let rear = [52., 40., 31., 26., 18., 9.];
    for (i, &end) in rear.iter().enumerate() {
        let i = i as f64;
        let q = -55. - i * 8.;
        let t = (end - 90.) / 2.;
        cut_box(Mat::CEMENT, t, q, 7.5, 8., 1.18, end + 90., 0x595750);
        cut_box(Mat::TILE, t, q, 13.6, 8., 11., end + 90., 0xaaa9a1);
    }
    cut_box(Mat::CEMENT, -2., 26., 7.5, 20., 1.18, 156., 0x77786e);
    for t in js::through(-136., 70., 6.) {
        let back = if t >= -88. { -49. - 8. * rear.iter().filter(|end| t < **end).count() as f64 } else { -49. };
        cut_box(Mat::BASE, t, (back + 16.) / 2., 6.75, 16. - back, 0.39, 0.45, 0x474641);
        if t >= -88. && t < 24. {
            box_(Mat::CEMENT, t, -84., 3.25, 1.28, 7., 1.2, 0x959890);
        }
    }
    for q in [13.1, -8.4, -25.2, -41., -58.] {
        let start = if q < -50. { -89. } else { -140. };
        let end = if q < -50. { 48. } else { 70. };
        cut_box(Mat::BASE, (start + end) / 2., q, 6.57, 0.94, 0.74, end - start, 0x4d4944);
    }
    box_(Mat::TILE, -35., 13.25, 3.29, 0.55, 7.48, 210., 0xa9aca6);
    box_(Mat::CEMENT, -40.5, -95.5, 3.25, 3.3, 7.5, 99., 0xa09f93);
    cut_box(Mat::TILE, -35., -16., 13.6, 68., 11., 210., 0xd3cfc6);
    box_(Mat::TILE, -1., 25., 13.6, 22., 11., 156., 0xc7c5bb);
    box_(Mat::CEMENT, -17., 33., 3.72, 37., 8.46, 122., 0x999990);
    yeongdeungpo_front::front(b, &at, &x, dir);
    box_(Mat::BASE, -17., 51.62, 3.03, 0.24, 5.6, 115., 0x365663);
    for j in (-8..=8).map(f64::from) {
        box_(Mat::BASE, -17. + j * 6.9, 51.97, 3.6, 1., 8., 0.91, 0xd2cec4);
    }
    box_(Mat::PAINT, -17., 54.3, 6.42, 6., 0.44, 84., 0xe0dfd6);
    box_(Mat::BASE, -17., 52.43, 8.21, 0.36, 2.35, 20., 0x21446a);
    b.face(nameboard(b, 0), at(-17.), x(52.63), 8.21, 13.7, 2.16, dir * HALF, WHITE, 0.);
    let [from, to, near, far] = PLAZA;
    box_(Mat::CEMENT, (from + to) / 2., (near + far) / 2., -0.64, far - near, 0.19, to - from, 0xb5afa7);
    for [t, end] in [[-140., -1.], [70., 1.]] {
        // Glazed bays behind the station sign, framed by the existing piers.
        box_(Mat::BASE, t + end * 0.13, -17., 13.32, 56., 3.84, 0.31, 0x344e59);
        box_(Mat::STEEL, t + end * 0.32, -17., 14.62, 56., 0.12, 0.12, 0x95a5a5);
        box_(Mat::CEMENT, t + end * 0.44, -17., 11.34, 57., 0.22, 1.04, 0xc5c3b9);
        for y in [9.5, 16.8] {
            box_(Mat::BASE, t + end * 0.13, -17., y, 64., 1.28, 0.31, 0x4d636b);
            for k in (-10..=10).map(f64::from) {
                box_(Mat::STEEL, t + end * 0.31, -17. + k * 3., y, 0.12, 1.32, 0.1, 0x9fa3a1);
            }
        }
        for k in (-4..=4).map(f64::from) {
            box_(Mat::CEMENT, t + end * 0.35, -17. + k * 7., 13.49, 0.53, 11., 0.74, 0xb8b4ae);
        }
        for k in (-4..4).map(f64::from) {
            box_(Mat::STEEL, t + end * 0.32, -17. + (k + 0.5) * 7., 13.32, 0.14, 3.84, 0.12, 0x95a5a5);
        }
        box_(Mat::BASE, t + end * 0.42, -16., 18.49, 68., 0.36, 0.96, 0x48575b);
        box_(Mat::PAINT, t + end * 0.62, -16., 18.96, 68., 0.58, 1.32, 0xe1ded4);
        box_(Mat::PAINT, t + end * 0.72, -5., 14.71, 18., 0.19, 1.52, 0xd7d6ca);
        box_(Mat::BASE, t + end * 0.85, -5., 13.32, 17., 2.32, 0.44, 0x244565);
        b.face(nameboard(b, 0), at(t + end * 1.1), x(-5.), 13.32, 13.7, 2.15, if end * dir > 0. { PI } else { 0. }, WHITE, 0.);
    }
    for [t, q, w, l] in [[-95., -13., 49., 62.], [-11., -12., 56., 82.], [-40., -73., 43., 94.]] {
        box_(Mat::BASE, t, q, 19.22, w, 0.31, l, 0x879182);
        for side in [-1., 1.] {
            box_(Mat::CEMENT, t, q + side * w / 2., 19.52, 0.38, 0.94, l, 0xc8c7bd);
        }
        for i in (-1..=1).map(f64::from) {
            box_(Mat::CEMENT, t + i * l * 0.26, q, 20.64, w * 0.68, 2.62, 8.2, 0xd6d4ca);
            box_(Mat::STEEL, t + i * l * 0.26, q, 22., w * 0.69, 0.26, 8.6, 0xabb2ac);
        }
    }
}
