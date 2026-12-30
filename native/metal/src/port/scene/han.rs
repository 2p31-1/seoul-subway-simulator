//! src/scene/han.ts
use crate::course::{Course, HanCrossing, Platform};
use crate::lines::{clamp, mix, smoothstep};
use crate::scene::other_lines::{YONGSAN_FAN, apart, mate_pair};
use crate::seoul::map::l1::{along_table, reference, seen, six};

// Sections across the fitted K1 fast, K1 and K1S limited roads, projected
// normal to the outbound D track. Metres from its north abutment, then
// offsets east to west: B, A, D (down/up), C (down/up). OSM ways
// 298992058,311747034,311747058,37928390,315423454,299211069.
// The six roads bunch up before crossing the north bank. On the south
// bank A first diverges from D and then converges sharply towards it.
// At 100 m the map brings B within 3.1 m of A. Keep them 3.9 m apart.
const SECTIONS: [[f64; 7]; 25] = [
    [-500., -10.3, -5.1, 0., 5.9, 15.5, 21.9],
    [-450., -10.8, -5.5, 0., 6.5, 11.3, 16.5],
    [-400., -10.3, -5.3, 0., 5.9, 9.6, 14.2],
    [-350., -9.1, -4.5, 0., 4.7, 9.4, 13.5],
    [-300., -8.1, -3.8, 0., 3.9, 8.6, 13.0],
    [-200., -8.9, -4.4, 0., 4.3, 8.8, 13.4],
    [-100., -12.6, -8.4, 0., 4.2, 13.5, 17.5],
    [-50., -14.1, -9.7, 0., 4.2, 15.8, 19.7],
    [0., -14.8, -10.3, 0., 4.4, 17.2, 21.1],
    [50., -15.0, -11.0, 0., 4.4, 18.0, 21.9],
    [100., -15.8, -11.9, 0., 4.4, 18.6, 22.6],
    [150., -16.7, -12.7, 0., 4.4, 19.2, 23.3],
    [240., -24.3, -14.1, 0., 4.4, 20.5, 24.7],
    [340., -33.8, -15.6, 0., 4.4, 22.0, 26.2],
    [475., -44.2, -17.8, 0., 4.4, 23.8, 28.2],
    [750., -53.7, -22.1, 0., 4.4, 27.6, 32.3],
    [1111., -57.9, -28.4, 0., 4.4, 32.2, 37.3],
    [1161., -59.5, -31.6, 0., 4.2, 30.6, 36.2],
    [1211., -58.4, -33.5, 0., 4.8, 28.9, 34.4],
    [1261., -53.0, -32.9, 0., 5.0, 25.5, 30.5],
    [1311., -45.4, -31.0, 0., 4.1, 19.5, 24.4],
    [1361., -36.2, -27.4, 0., 3.9, 16.4, 21.1],
    [1411., -29.1, -21.8, 0., 4.8, 16.7, 21.4],
    [1461., -25.5, -16.9, 0., 4.9, 17.1, 21.7],
    [1511., -24.4, -14.9, 0., 4.3, 16.9, 21.6],
];
// On the curve the same cross section 300 m past D's south abutment
// lies farther along the outside roads than the inside ones.
const SOUTH_RUN: [f64; 6] = [332., 319., 300., 296., 287., 284.];
pub fn han_position(h: &HanCrossing, d: f64) -> f64 {
    (d - h.north) / (h.south - h.north)
}
pub fn on_han(c: &Course, d: f64) -> bool {
    c.track.han.as_ref().is_some_and(|h| {
        let t = han_position(h, d);
        t >= 0. && t <= 1.
    })
}
// Station section in metres from the midpoint between local tracks.
// OSM rails 380135998, 380135997, 380136000, 380135999, 45121376,
// 299211068 and sidings 380136024 and 298992063.
const NORYANGJIN: [f64; 6] = [-28., -18., -2.6, 2.6, 14.8, 18.6];
// East to west under the mall. Platforms 2/3 and 4/5 occupy the
// wider intervals, followed by the single northbound face of 6.
// Read from the OSM tracks across the middle of the station. The through
// road between the two of the Gyeongui-Jungang Line is not among them.
const YONGSAN: [f64; 14] = [-41.4, -34.5, -22.3, -17.4, -6., -1.6, 13.3, 17.3, 32.1, 35.6, 48.1, 52.4, 56.9, 73.1];
/// 용산의 승강장과 한강철교 사이. 역에서 잰 거리, 완행 하행에서 서쪽으로 잰 급행 하행·상행, 완행 상행,
/// 본선 하행·상행, 그 서쪽 구내의 여섯 선로다. OSM을 20 m마다 읽었다(405672584, 405672578, 380135992,
/// 1025048368, 1025048367과 823086880, 1025048366, 823086878, 1025048364, 1025048363과 298992061,
/// 1025048362와 428889978, 1030014288). 구내 선로는 다른 선로와 만난 뒤에는 그 선로의 값이다. 본선 상행은
/// 11번(1025048363, 298992061)이고, 본선 하행 옆의 7번(1025048367, 823086880)은 구내의 넷째다. 그 선로는
/// 510 m쯤에서 본선 하행에 닿는다. 구내 선로 하나(428889980)는 없다.
#[rustfmt::skip]
const YONGSAN_SOUTH: [[f64; 12]; 19] = [
    [115., -16.3, -11.4, 4.4, 19.3, 58.4, 38.1, 41.6, 54.1, 23.3, 62.9, 79.1],
    [140., -16.2, -11.4, 4.2, 19.6, 58.6, 38.4, 41.9, 54.2, 23.6, 63.1, 79.5],
    [160., -16., -11.6, 3.9, 19.9, 58.5, 38.4, 41.9, 54.1, 23.9, 63.1, 79.3],
    [180., -15.3, -11.4, 3.8, 20.1, 58.4, 38.5, 41.9, 53.7, 24.1, 62.9, 78.4],
    [200., -13.9, -10.4, 3.8, 20.3, 58., 38.6, 42.2, 52., 24.5, 62.6, 77.1],
    [220., -12.6, -9.1, 3.9, 20.7, 57.4, 38.7, 42.2, 48.8, 24.9, 62.1, 75.5],
    [240., -11.6, -7.8, 4., 21., 56.1, 38., 41.5, 45., 25.3, 60.9, 73.2],
    [260., -10.9, -6.6, 4.1, 21., 53.9, 36.3, 39.6, 41., 25.4, 58.8, 70.],
    [280., -10.3, -5.6, 4.6, 20.7, 51.3, 34., 36.5, 36.8, 25.1, 56.3, 65.7],
    [300., -10., -5., 4.9, 20.1, 48.3, 31.3, 32.4, 32.4, 24.6, 53.4, 60.4],
    [320., -10., -5., 5., 19.4, 45., 28.2, 28.2, 28.2, 24.1, 50.7, 55.1],
    [340., -10., -5., 4.8, 18.8, 41.8, 24.6, 24.6, 24.6, 23.6, 48.2, 50.4],
    [360., -9.9, -5., 4.7, 18.3, 39.1, 23.2, 23.2, 23.2, 23.2, 45.2, 45.6],
    [380., -9.7, -4.9, 4.6, 17.9, 37.1, 22.9, 22.9, 22.9, 22.9, 40.8, 40.8],
    [400., -9.5, -4.8, 4.6, 17.5, 35., 22.5, 22.5, 22.5, 22.5, 36.2, 36.2],
    [420., -9.5, -4.8, 4.8, 17., 32.7, 22.2, 22.2, 22.2, 22.2, 32.7, 32.7],
    [460., -9.8, -4.8, 5.3, 16.3, 27.4, 20.2, 20.2, 20.2, 20.2, 27.4, 27.4],
    [500., -10.3, -5.1, 5.9, 15.5, 22.6, 16., 16., 16., 16., 22.6, 22.6],
    [530., -10.4, -5.2, 6.2, 14., 20., 14., 14., 14., 14., 20., 20.],
];
/// 그 표의 값과 철교의 표로 넘어간 정도. 줄기의 선형에서 한 지도의 선로만 이 자리에 있다.
fn yongsan_south(c: &Course, pair: usize, y: f64) -> Option<([f64; 11], f64)> {
    let last = YONGSAN_SOUTH.len() - 1;
    if c.line.code != "K1" || pair != 2 || !reference(c) || !(YONGSAN_SOUTH[0][0]..YONGSAN_SOUTH[last][0]).contains(&y) {
        return None;
    }
    let i = YONGSAN_SOUTH.iter().position(|r| r[0] > y)?;
    let (a, b) = (YONGSAN_SOUTH[i - 1], YONGSAN_SOUTH[i]);
    let (h, t) = (b[0] - a[0], (y - a[0]) / (b[0] - a[0]));
    let slope = |k: usize, j: usize| {
        let (p, q) = (YONGSAN_SOUTH[k.saturating_sub(1)], YONGSAN_SOUTH[(k + 1).min(last)]);
        // 승강장 옆에서는 곧다.
        if k == 0 { 0. } else { (q[j] - p[j]) / (q[0] - p[0]) * h }
    };
    let (t2, t3) = (t * t, t * t * t);
    let at = |n: usize| {
        let j = n + 1;
        a[j] * (2. * t3 - 3. * t2 + 1.) + slope(i - 1, j) * (t3 - 2. * t2 + t) + b[j] * (3. * t2 - 2. * t3) + slope(i, j) * (t3 - t2)
    };
    Some((std::array::from_fn(at), smoothstep(470., 530., y)))
}
/// 용산 북쪽에서 완행 두 선로의 간격(OSM 308993740, 317153983, 423890006). 역에서 하행으로 잰 거리다. OSM의 상행은
/// 승강장 앞에서 5.8 m까지 떨어지고 승강장 옆에서 5.6 m에서 4 m로 비스듬히 모인다. 승강장이 곧은 모형은 4.4 m로
/// 나란하므로, -200 m까지 OSM을 따르고 거기서 승강장까지 옮긴다.
const NORTH_GAP: [[f64; 2]; 21] = [
    [-650., 4.7], [-610., 4.8], [-570., 4.72], [-530., 4.77], [-500., 4.7], [-470., 4.16], [-440., 3.95], [-400., 4.], [-370., 4.38],
    [-340., 4.65], [-310., 4.35], [-285., 4.42], [-260., 4.76], [-240., 5.04], [-220., 5.31], [-200., 5.48], [-185., 5.48], [-165., 5.24],
    [-145., 4.83], [-130., 4.54], [-115., 4.4],
];
/// 북쪽 구내의 모형이 끝나는 곳부터 승강장까지. 역에서 잰 거리와, 완행 하행에서 서쪽으로 잰 본선 하행·상행,
/// 구내의 여섯 선로다. OSM을 20 m마다 읽고 승강장 쪽 60 m에서 역의 자리로 옮긴다(698048379와 423500956,
/// 698048375와 428889981, 698048378과 380153979, 380153980과 698048377, 698048376, 본선 하행 옆의 380059565와
/// 380153976, 698048374, 428889979).
#[rustfmt::skip]
const YONGSAN_NORTH: [[f64; 9]; 9] = [
    [-275., 17.2, 58.3, 28.8, 35.8, 49.8, 22.4, 63.3, 70.3],
    [-253., 17.2, 58.6, 31.8, 38.4, 52.7, 22.4, 63.1, 72.8],
    [-233., 17.5, 58.8, 34.8, 40.3, 54.1, 22.3, 63., 74.7],
    [-213., 17.7, 59., 36.8, 41.5, 54.9, 22.3, 62.8, 76.4],
    [-193., 17.9, 58.9, 37.6, 41.2, 55.1, 22.2, 62.8, 77.3],
    [-173., 18.1, 58.9, 37.7, 41.1, 55., 22.2, 62.8, 77.8],
    [-153., 18.4, 58.8, 37.8, 41.2, 54.8, 22.4, 62.8, 78.2],
    [-133., 18.8, 58.6, 37.9, 41.4, 54.4, 22.8, 62.8, 78.7],
    [-115., 19.3, 58.4, 38.1, 41.6, 54.1, 23.3, 62.9, 79.1],
];
/// 줄기의 선형에서 한 지도의 선로만 이 자리에 있다.
fn yongsan_north(c: &Course, pair: usize, y: f64) -> Option<[f64; 8]> {
    let out = YONGSAN_NORTH[0][0]..YONGSAN_NORTH[YONGSAN_NORTH.len() - 1][0];
    if c.line.code != "K1" || pair != 2 || !reference(c) || !out.contains(&y) {
        return None;
    }
    Some(std::array::from_fn(|j| along_table(&YONGSAN_NORTH.map(|r| [r[0], r[j + 1]]), y)))
}
/// 한 지도에서 노량진 남쪽 구내의 끝에 닿는 완행 두 선로의 간격. 그 남쪽의 열린 구간과 같다. OSM은 거기서
/// 460 m에 4.9 m, 600 m부터 4.6 m다. 그 앞 330 m까지는 승강장의 간격(5.2 m)이고, OSM은 5.4 m 안팎이다.
const SOUTH_GAP: f64 = 4.7;
fn yongsan_centre(pair: usize) -> f64 {
    (YONGSAN[pair + 2] + YONGSAN[pair + 3]) / 2.
}
// The express roads of Line 1 north of the hall, OSM 405672579 and 507937912,
// from their buffer stops to the platforms: metres past the station, then
// each road from the down local one.
// -140 m의 상행은 제 중심선(data/centrelines.txt의 main3-up)에서 쟀다. 그 사이에 점이 없던 때에는 승강장의 자리까지 곧게 이어져, 지도보다
// 0.4 m 바깥을 달렸다. 하행은 이 점이 없을 때의 자리에서 3 cm 안이다.
const BAYS: [[f64; 3]; 10] = [
    [-469., -13.6, -8.9],
    [-458., -15.6, -10.8],
    [-449., -17., -12.4],
    [-438., -18., -13.9],
    [-422., -18.9, -14.6],
    [-264., -18., -12.8],
    [-214., -16.8, -12.2],
    [-177., -15.7, -11.9],
    [-140., -16.02, -11.1],
    [-120., -16.3, -11.4],
];
/// Where the two buffer stops stand.
pub const BAY_END: f64 = BAYS[0][0];
/// How far a road lies from its place at the platforms.
pub fn bay_shift(road: usize, y: f64) -> f64 {
    let last = BAYS.len() - 1;
    let y = clamp(y, BAY_END, BAYS[last][0]);
    let i = BAYS.iter().position(|r| r[0] >= y).unwrap_or(last).max(1);
    let (a, b, k) = (BAYS[i - 1], BAYS[i], road + 1);
    let slope = |p: [f64; 3], q: [f64; 3]| (q[k] - p[k]) / (q[0] - p[0]);
    let span = b[0] - a[0];
    let t = (y - a[0]) / span;
    let (u, v) = (slope(BAYS[i.saturating_sub(2)], b), slope(a, BAYS[(i + 1).min(last)]));
    let bend = span * t * (1. - t) * ((1. - t) * (u - slope(a, b)) - t * (v - slope(a, b)));
    a[k] + (b[k] - a[k]) * t + bend - BAYS[last][k]
}
/// 한 지도에서 경부 본선의 상행은 11번이다(OSM 770798673, 428889981, 1025048363). 표의 앞자리에 있는 본선 하행 옆의
/// 선로(380059565, 317153976)는 7번이라, 두 선로의 자리만 서로 바꾼다.
const MAIN_UP: usize = 11;
const RELIEF: usize = 7;
fn yongsan_slot(c: &Course, pair: usize, slot: usize) -> usize {
    match slot {
        RELIEF if pair == 2 && reference(c) => MAIN_UP,
        MAIN_UP if pair == 2 && reference(c) => RELIEF,
        _ => slot,
    }
}
fn yongsan_blend(pair: usize, y: f64) -> f64 {
    if pair == 4 { 0. } else { 1. - smoothstep(115., 260., y.abs()) }
}

#[derive(Clone, Copy, Debug)]
pub struct Apron {
    pub left: f64,
    pub right: f64,
    pub fence: f64,
}
/// Road `i` of the table across the track of the player. The pair of the player
/// may be closer together than on the map, and its platforms follow it.
fn yongsan_road(c: &Course, layout: &HanLayout, i: usize) -> f64 {
    let x = layout.gap / 2. + c.dir * (YONGSAN[i] - yongsan_centre(layout.pair));
    if i != layout.pair + 2 && i != layout.pair + 3 {
        x
    } else if x < layout.gap / 2. {
        0.
    } else {
        layout.gap
    }
}
/// The edge of platform 2 of the Gyeongui–Jungang Line, at the back of platform 3.
pub fn yongsan_transfer_edge(c: &Course, st: &Platform) -> Option<f64> {
    Some(yongsan_road(c, &han_layout(c, st.d)?, 1) + c.dir * st.edge)
}
/// 6 has screen doors on the left-hand side (not confirmed by a photograph).
/// The opposite platform serves 4 and 5.
pub fn yongsan_aprons(c: &Course, st: &Platform) -> [Apron; 3] {
    let layout = han_layout(c, st.d).expect("Yongsan lies on the Han layout");
    let road = |i: usize| yongsan_road(c, &layout, i);
    [1, 3, 5].map(|i| {
        let a = road(i) + c.dir * st.edge;
        // Leave the back fence of 6 inside the platform, clear of intercity stock.
        let z = road(i + 1) - c.dir * (st.edge + (if i == 5 { 0.18 } else { 0. }));
        Apron { left: crate::js::min(a, z), right: crate::js::max(a, z), fence: if i == 5 { c.dir } else { 0. } }
    })
}

#[derive(Clone, Copy, Debug)]
pub struct HanLayout {
    pub positions: [f64; 6],
    pub pair: usize,
    pub gap: f64,
    pub y: f64,
}
pub fn han_layout(c: &Course, d: f64) -> Option<HanLayout> {
    let h = c.track.han.as_ref()?;
    let (y, n) = ((d - h.yongsan) * c.dir, (d - h.noryangjin) * c.dir);
    if y < -650. || n > 460. {
        return None;
    }
    let t = han_position(h, d);
    let pair = match &*h.road {
        "main" => 4,
        "local" => 2,
        _ => 0,
    };
    // Every train of the shared map sees the six roads of the trunk.
    if let Some(positions) = seen(c, d, &|trunk, at| han_layout(trunk, at).map(|l| l.positions)) {
        let mate = pair + if c.dir == 1. { 1 } else { 0 };
        return Some(HanLayout { positions, pair, gap: positions[mate], y });
    }
    let road = pair + if c.dir == 1. { 0 } else { 1 };
    let m = if t < 0. {
        (d - h.north) * c.dir
    } else if t > 1. {
        1111. + (d - h.south) * c.dir * 300. / SOUTH_RUN[road]
    } else {
        1111. * t
    };
    let mut i = 1;
    while i < SECTIONS.len() - 1 && SECTIONS[i][0] < m {
        i += 1;
    }
    let (a, b) = (SECTIONS[i - 1], SECTIONS[i]);
    let f = clamp((m - a[0]) / (b[0] - a[0]), 0., 1.);
    let pos = |j: usize| mix(a[j + 1], b[j + 1], f);
    let is_north = t <= 0.;
    let yard = if is_north { y } else { n };
    // The unmapped ladder among the platform faces is illustrative.
    let blend = smoothstep(116., if is_north { 495. } else { 260. }, if is_north { yard } else { -yard });
    let fade = 1. - smoothstep(146., if is_north { 624. } else { 441. }, crate::js::max(0., if is_north { -yard } else { yard }));
    let gauge = NORYANGJIN[pair + 1] - NORYANGJIN[pair];
    // 한 지도에서는 승강장을 잰 OSM의 간격(4.4 m)을 완행 두 선로도 쓴다.
    let local = pair == 2 && c.line.shared;
    let spread = if pair == 4 { 8.08 } else if local { YONGSAN[5] - YONGSAN[4] - 3.86 } else { 0.14 };
    let approach = if is_north { 3.86 + spread * (1. - smoothstep(105., 216., yard.abs())) } else if local && yard > 0. {
        mix(gauge, SOUTH_GAP, smoothstep(330., 460., yard))
    } else {
        mix(3.86, gauge, fade)
    };
    let gap = mix(approach, pos(pair + 1) - pos(pair), blend);
    let south = yongsan_south(c, pair, y);
    let gap = south.map_or(gap, |(at, out)| mix(at[2], gap, out));
    let hall = c.dir * gap / 2.;
    // 북쪽에서는 간격이 바뀌어도 다른 선로의 자리를 승강장의 간격으로 잰다.
    let open = local && c.line.code == "K1" && reference(c) && (NORTH_GAP[0][0]..NORTH_GAP[NORTH_GAP.len() - 1][0]).contains(&y);
    let (gap, centre) = if open { (along_table(&NORTH_GAP, y), c.dir * (YONGSAN[5] - YONGSAN[4]) / 2.) } else { (gap, hall) };
    let shift = (pos(pair) + pos(pair + 1)) / 2.;
    let hub = yongsan_blend(pair, y);
    let positions = [0, 1, 2, 3, 4, 5].map(|j| {
        if j == pair || j == pair + 1 {
            return if j == road { 0. } else { gap };
        }
        let side = if j < pair { -1. } else { 1. };
        let step = if j < pair { pair - j } else { j - pair - 1 };
        let far = if is_north { [10., 22., 26., 38.][step - 1] } else { (NORYANGJIN[j] - NORYANGJIN[pair] - gauge / 2.).abs() };
        let station = side * mix(gap / 2., far, fade);
        // The express roads end at their buffer stops north of the hall.
        let bay = j < pair && pair == 2 && y < 0. && reference(c);
        if bay && y < BAY_END {
            return if j == 0 { 0. } else { gap };
        }
        let hub = if bay { 1. } else { hub };
        let relative = mix(mix(station, pos(j) - shift, blend), YONGSAN[yongsan_slot(c, pair, j + 2)] - yongsan_centre(pair), hub);
        (centre + relative) * c.dir + if bay { bay_shift(j, y) } else { 0. }
    });
    // On the shared map the other pairs leave Noryangjin for their places in
    // OSM, instead of closing up on the player's own.
    let away = six(c, d).filter(|_| pair == 2 && !is_north && n > 0. && reference(c));
    let positions = away.map_or(positions, |[a, b, e, f, _]| {
        let out = [a, b, 0., gap, e, f];
        std::array::from_fn(|j| if fade == 1. || j / 2 == 1 { positions[j] } else { mix(out[j], NORYANGJIN[j] - NORYANGJIN[pair], fade) })
    });
    let positions = south.map_or(positions, |([a, b, _, e, f, ..], out)| {
        let there = [a, b, 0., gap, e, f];
        std::array::from_fn(|j| mix(there[j], positions[j], out))
    });
    let positions = yongsan_north(c, pair, y).map_or(positions, |[e, f, ..]| [positions[0], positions[1], 0., gap, e, f]);
    Some(HanLayout { positions, pair, gap, y })
}

/// Positions of the extra Yongsan platform faces, shared by the yard
/// formation, clearance envelope and overhead portals. Each additional
/// siding tapers onto a running line outside the platform area.
pub fn han_siding(c: &Course, d: f64) -> Vec<f64> {
    han_layout(c, d).map_or_else(Vec::new, |layout| sidings(c, d, &layout).to_vec())
}
/// `han_siding` where the layout at `d` is already known. Trains of the shared map see
/// those of the trunk, whose first two are the roads of the Gyeongui–Jungang Line.
pub fn sidings(c: &Course, d: f64, layout: &HanLayout) -> [f64; 10] {
    let trunk = |c: &Course, d: f64| han_layout(c, d).map(|layout| sidings(c, d, &layout));
    if let Some(out) = seen(c, d, &trunk) {
        return out;
    }
    let HanLayout { pair, positions: p, y, gap } = *layout;
    let (mut out, mut count) = ([0.; 10], 0);
    let mut push = |x: f64| {
        out[count] = x;
        count += 1;
    };
    let spacing = [10., 22., 26., 38., 42., 54., 58., 70.];
    let hub = yongsan_blend(pair, y);
    for s in [-1., 1.] {
        let last = if s < 0. { pair } else { 4 - pair };
        for i in last..if s < 0. { 4 } else { 8 } {
            let n = (i - last) as f64;
            // 용산 남쪽에서 구내의 넷은 본선 하행에, 나머지는 상행에 닿는다.
            let anchor = if s < 0. { p[0] } else if pair == 2 && y > 0. && i < last + 4 && reference(c) { p[4] } else { p[5] };
            let cut = 1. - smoothstep(125. + 13. * n, 370. + 28. * n, y.abs());
            // The express approach has two extra yard roads east of the
            // active pair and two fewer at the west edge (14 total).
            let mut x = s * spacing[i];
            if hub != 0. {
                let slot = if s < 0. { pair as i32 + 1 - i as i32 } else { (4 + pair + i) as i32 };
                let yard = if slot < 0 { YONGSAN[0] + 4. * slot as f64 } else { YONGSAN.get(yongsan_slot(c, pair, slot as usize)).copied().unwrap_or(f64::NAN) };
                x = mix(x, yard - yongsan_centre(pair), hub);
            }
            push(mix(anchor, gap * 0.5 + c.dir * x, cut));
        }
    }
    let noryangjin = c.track.han.as_ref().unwrap().noryangjin;
    let cut = 1. - smoothstep(135., 326., (noryangjin - d).abs());
    push(p[1] + c.dir * 4.6 * cut);
    push(p[5] + c.dir * 3.8 * cut);
    if let Some((at, end)) = yongsan_south(c, pair, y) {
        for k in 0..6 {
            // 다른 선로와 만난 선로는 그 자리에 겹쳐 둔다.
            out[2 + k] = if at[5 + k] == at[4] { p[5] } else { mix(at[5 + k], p[if k < 4 { 4 } else { 5 }], end) };
        }
    }
    if let Some([_, _, yard @ ..]) = yongsan_north(c, pair, y) {
        out[2..8].copy_from_slice(&yard);
    }
    if let Some(pair) = jungang_slots(c, d, y) {
        out[..2].copy_from_slice(&pair);
    }
    out
}
/// The roads of the Gyeongui–Jungang Line beside the yard, up and down, where that line
/// is on the shared map too. Its own way draws them. Past the yard both lie on road 0.
pub fn jungang_slots(c: &Course, d: f64, y: f64) -> Option<[f64; 2]> {
    if !reference(c) || c.line.code != "K1" || !apart(c, "K1", "Kc", "용산") {
        return None;
    }
    let beside = mate_pair(c, d).filter(|_| (YONGSAN_FAN - 1.0..=JUNGANG_END + 1.).contains(&y));
    let [down, up] = beside.unwrap_or_else(|| [han_layout(c, d).map_or(0., |l| l.positions[0]); 2]);
    Some([up, down])
}
/// Past the platforms those two roads run down below the yard, whose level bed ends here.
pub const JUNGANG_LEVEL: f64 = 105.;
/// Where the bed of the yard no longer slopes down to those two roads.
pub const JUNGANG_END: f64 = 300.;
/// Whether the Gyeongui–Jungang Line lays its own roads in the yard of Line 1.
pub fn jungang_apart(c: &Course) -> bool {
    c.line.code.starts_with("K1") && apart(c, "K1", "Kc", "용산")
}
pub const YARD_ROADS: usize = 10;
/// A road of the yard besides the local pair, for the scene of the line beside it: the
/// express and main roads, then those at the intercity platforms where they lie apart.
pub fn yard_road(c: &Course, d: f64, k: usize) -> Option<f64> {
    if c.line.code != "K1" || !reference(c) {
        return None;
    }
    let layout = han_layout(c, d).filter(|l| l.y >= YONGSAN_FAN)?;
    if k < 4 {
        return Some(layout.positions[[0, 1, 4, 5][k]]);
    }
    let all = sidings(c, d, &layout);
    let x = all[k - 2];
    // 앞의 구내 선로와 만난 뒤에는 그 선로 하나만 있다.
    let earlier = (4..k).map(|i| all[i - 2]).chain([layout.positions[4], layout.positions[5]]);
    earlier.into_iter().all(|other| (x - other).abs() > 0.026).then_some(x)
}
