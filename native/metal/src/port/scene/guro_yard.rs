//! src/scene/guro-yard.ts
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use crate::scene::ballast::{ballast, track_bed};
use crate::scene::catenary::{aerial, support, supports};
use crate::scene::geometry::{Batch, Sweep, P, P3};
use crate::seoul::map::l1::{Pair, along_table, reference, seen, six, trunk_of};
use crate::seoul::track_spacing::spacing;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::LazyLock;

// Looking south from Sindorim. Guro platforms 1–9, followed by the two
// long-distance roads. The Gwangmyeong shuttle marker is 63 m farther south.
pub const GURO_OFFSETS: [f64; 11] = [15.2, 11., 0.3, -4.1, -15.3, -19.6, -30.3, -34.1, -45.7, -50.4, -55.2];
pub fn guro_player(c: &Course) -> f64 {
    let up = c.dir < 0.;
    if &*c.line.code == "K1G" {
        return if up { 4. } else { 8. };
    }
    let road = c.track.han.as_ref().map(|h| &*h.road);
    if road == Some("main") {
        return if up { 9. } else { 10. };
    }
    if road == Some("express") {
        return if up { 5. } else { 7. };
    }
    if &*c.line.code == "K1" {
        if up {
            1.
        } else {
            3.
        }
    } else {
        if up {
            0.
        } else {
            2.
        }
    }
}

/// Whether the trains of a road run towards Seoul.
pub fn guro_up(road: usize) -> bool {
    matches!(road, 0 | 1 | 4 | 5 | 6 | 9)
}

struct Origin(Option<f64>);
pub fn guro_station(c: &Course) -> Option<f64> {
    if !matches!(&*c.line.code, "K1" | "K1S" | "K1D" | "K1G") {
        return None;
    }
    let origin = c.memo.peek(|| {
        let st = c.stations.iter().find(|s| &*s.stop.code == "141");
        Origin(st.map(|st| st.d - if &*c.line.code == "K1G" { 63. * c.dir } else { 0. }))
    });
    origin.0
}

// Envelope of the running routes projected onto Guro's station axes.
// The offline yard tiles also contain these tracks, offset vertically
// from the game profile. Keep their generic rails and poles off the fan.
const FOOTPRINT: [[f64; 3]; 15] = [
    [-1671., -477., -449.],
    [-1494., -408., -379.],
    [-1278., -332., -292.],
    [-1213., -309., -266.],
    [-997., -229., -187.],
    [-864., -185., -149.],
    [-785., -166., -134.],
    [-638., -137., -111.],
    [-491., -109., -82.],
    [-412., -94., -66.],
    [-276., -68., -30.],
    [-199., -57., -8.],
    [-120., -54., 9.],
    [-50., -54., 15.],
    [145., -55., 16.],
];
pub fn guro_mapped_yard(c: &Course, x: f64, z: f64) -> bool {
    let t = -0.663 * (x + 8460.7) + 0.748 * (z - 6938.5);
    if t < FOOTPRINT[0][0] || t > 145. || guro_station(c).is_none() {
        return false;
    }
    let q = -0.748 * (x + 8460.7) - 0.663 * (z - 6938.5);
    let mut i = 1.;
    while t > FOOTPRINT[i as usize][0] {
        i += 1.;
    }
    let a = FOOTPRINT[(i - 1.) as usize];
    let b = FOOTPRINT[i as usize];
    let f = (t - a[0]) / (b[0] - a[0]);
    q >= a[1] + f * (b[1] - a[1]) - 8. && q <= a[2] + f * (b[2] - a[2]) + 8.
}

// Cross-SECTIONS normal to the Gyeongin down road. OSM 335346392,
// 772081513, 773670501, 772081517 and 772081521 at Sindorim, 634612733–6,
// 625354986, 1175012745, 773670502 and 634602538 on the Guro approach.
// Columns are running road 1 through 9 and up/down through roads. Coincident
// entries are one physical road. Hold the platform centres parallel through
// both stations. The north edge tapers into the simulator's two-track scene.
type Row = [f64; 11];
static STATION: LazyLock<Row> = LazyLock::new(|| GURO_OFFSETS.map(|q| q - GURO_OFFSETS[3]));
static SECTIONS: LazyLock<Vec<[f64; 12]>> = LazyLock::new(|| {
    let mut last = [-105.; 12];
    last[1..].copy_from_slice(&*STATION);
    vec![
        [-1480., 7.3, 7.3, 0., 0., -4.7, -4.7, -4.7, -11.8, -11.8, -16., -20.2],
        [-1350., 11.7, 11.7, 0., 0., -4.3, -4.3, -4.3, -15.3, -15.3, -19.1, -22.9],
        [-1250., 14., 14., 0., 0., -4.1, -4.1, -4.1, -18.1, -18.1, -21.9, -25.7],
        [-870., 14., 14., 0., 0., -4.1, -4.1, -4.1, -18.1, -18.1, -21.9, -25.7],
        [-800., 8.8, 8.8, 0., 0., -4.9, -4.9, -4.9, -11.4, -11.4, -16.3, -20.8],
        [-750., 7.9, 7.9, 0., 0., -4.8, -4.8, -4.8, -9.6, -9.6, -14.4, -19.3],
        [-650., 5.1, 5.1, 0., 0., -5., -5., -5., -9.8, -9.8, -14.8, -19.8],
        [-550., 5.5, 5.5, 0., 0., -5.8, -5.8, -5.8, -9.8, -9.8, -14.7, -19.6],
        [-480., 5.9, 5.9, 0., 0., -5.2, -5.2, -5.2, -9.8, -9.8, -14.7, -19.6],
        [-400., 7.9, 7.9, 0., 0., -7.2, -7.2, -7.2, -11.3, -11.3, -15.7, -19.9],
        [-374., 8.2, 8.2, 0., 0., -7.7, -7.7, -7.7, -12.6, -12.6, -17.3, -21.3],
        [-350., 8.5, 8.5, 0., 0., -8.2, -8.2, -9.8, -14.2, -14.2, -18.9, -22.6],
        [-327., 8.7, 8.7, 0., 0., -8.1, -8.1, -10.7, -15.6, -15.6, -20.4, -24.],
        [-300., 9., 9., 0., 0., -6.7, -8., -11.6, -17.2, -17.2, -22.1, -25.7],
        [-274., 9.2, 9.2, 0., 0., -6.2, -8.6, -12.7, -18.4, -18.4, -24., -27.6],
        [-250., 10.2, 9.3, 1.3, 0., -5.7, -9.3, -13.6, -19.5, -19.5, -26.1, -29.7],
        [-200., 12.5, 9.1, 3.4, 0., -6.3, -10.3, -16.2, -21.3, -26.1, -32.2, -36.],
        [-150., 16.2, 12.2, 4.3, 0., -8., -12.2, -19.9, -24., -34., -39.1, -43.8],
        last,
    ]
});
const NORTH: f64 = -1740.;
// Divergence chainage, straight road, diverging road. The compact point
// machines and check rails are schematic, not a signalling survey.
const POINTS: [[f64; 3]; 5] = [[-374., 4., 6.], [-327., 4., 5.], [-274., 1., 0.], [-274., 3., 2.], [-250., 7., 8.]];
/// 한 지도의 신도림~구로. 정차점에서 하행으로 잰 거리와 경인 하행 완행까지의 거리이고, OSM에서 30~60 m마다
/// 쟀다. 신도림(-1105~-895 m)과 구로(-105 m부터)의 승강장 옆은 곧은 모형에 맞췄다. 실제 섬은 두 역의
/// 서로 마주 보는 끝에서 좁아지므로, 그 끝에서 60~100 m 안은 지도와 최대 5 m 다르다.
const UP: [Pair; 26] = [
    [-1740., 4.6], [-1620., 4.6], [-1560., 5.4], [-1500., 6.6], [-1440., 8.6], [-1380., 10.7], [-1320., 12.7], [-1260., 13.9], [-1200., 14.],
    [-895., 14.], [-800., 8.8], [-720., 6.9], [-660., 5.4], [-600., 5.3], [-550., 5.5], [-490., 5.8], [-460., 6.4], [-430., 7.2], [-400., 7.9],
    [-340., 8.6], [-280., 9.2], [-220., 9.3], [-190., 10.1], [-160., 12.2], [-130., 14.3], [-105., 15.1],
];
/// 급행 상행. 4번(광명셔틀)으로 이어진다.
const INNER_UP: [Pair; 23] = [
    [-1560., -4.6], [-1500., -4.7], [-1440., -4.6], [-1320., -4.1], [-1200., -4.1], [-895., -4.1], [-840., -4.8], [-660., -5.], [-600., -5.4],
    [-550., -5.6], [-490., -5.2], [-460., -5.3], [-430., -6.], [-400., -7.2], [-370., -8.1], [-340., -7.9], [-310., -7.], [-250., -5.7],
    [-220., -5.8], [-190., -6.9], [-160., -8.7], [-130., -10.5], [-105., -11.2],
];
/// 급행 하행. 8번으로 이어진다.
const INNER_DOWN: [Pair; 22] = [
    [-1560., -10.1], [-1500., -11.3], [-1440., -12.9], [-1380., -14.5], [-1320., -16.2], [-1260., -17.8], [-1200., -18.1], [-895., -18.1],
    [-790., -10.3], [-720., -9.8], [-460., -9.8], [-430., -10.2], [-400., -11.2], [-340., -14.8], [-310., -16.6], [-280., -18.2], [-250., -19.5],
    [-220., -20.7], [-190., -22.7], [-160., -25.9], [-130., -29.], [-105., -30.],
];
const MAIN_UP: [Pair; 22] = [
    [-1560., -14.5], [-1500., -15.6], [-1440., -16.9], [-1380., -18.3], [-1320., -19.9], [-1260., -21.4], [-1200., -21.7], [-895., -21.7],
    [-790., -15.2], [-720., -14.7], [-460., -14.7], [-430., -14.8], [-400., -15.7], [-370., -17.5], [-310., -21.4], [-280., -23.3], [-250., -25.9],
    [-220., -29.7], [-190., -34.9], [-160., -40.4], [-130., -44.8], [-105., -46.3],
];
const MAIN_DOWN: [Pair; 22] = [
    [-1560., -18.9], [-1500., -19.8], [-1440., -21.], [-1380., -22.3], [-1320., -23.6], [-1260., -24.9], [-1200., -25.2], [-895., -25.2],
    [-790., -20.1], [-720., -19.6], [-460., -19.4], [-430., -19.4], [-400., -20.], [-370., -21.5], [-310., -24.9], [-280., -26.8], [-250., -29.4],
    [-220., -33.4], [-190., -39.], [-160., -44.9], [-130., -49.5], [-105., -51.1],
];
/// 갈라져 나가는 선로: 갈라지는 선로에서 잰 거리. 첫 점이 분기기의 끝이다.
const TO_1: [Pair; 7] = [
    [-280., 0.], [-250., 0.9], [-220., 2.4], [-190., 3.7], [-160., 4.1], [-130., 4.3], [-105., 4.2],
];
const TO_3: [Pair; 7] = [
    [-280., 0.], [-250., 1.3], [-220., 3.], [-190., 3.7], [-160., 4.1], [-130., 4.4], [-105., 4.4],
];
const TO_6: [Pair; 7] = [
    [-335., 0.], [-310., -0.6], [-280., -2.6], [-250., -3.6], [-220., -3.8], [-160., -4.5], [-105., -4.3],
];
const TO_7: [Pair; 11] = [
    [-395., 0.], [-370., -0.7], [-340., -2.3], [-310., -4.2], [-280., -6.1], [-250., -7.9], [-220., -9.3], [-190., -10.5], [-160., -12.6],
    [-130., -14.4], [-105., -15.],
];
const TO_9: [Pair; 7] = [
    [-258., 0.], [-240., -0.4], [-220., -1.9], [-190., -5.7], [-160., -9.2], [-130., -11.2], [-105., -11.6],
];
const MAPPED_POINTS: [[f64; 3]; 5] = [[-395., 4., 6.], [-335., 4., 5.], [-280., 1., 0.], [-280., 3., 2.], [-258., 7., 8.]];
fn points(c: &Course) -> &'static [[f64; 3]; 5] {
    if trunk_of(c).is_some() { &MAPPED_POINTS } else { &POINTS }
}
/// 그 표로 본 열한 선로. 갈라지기 전의 선로는 값이 똑같아서 한 번만 그린다.
fn mapped_section(c: &Course, d: f64, t: f64) -> Row {
    if t >= -105. {
        return *STATION;
    }
    let off = |table: &[Pair]| if t <= table[0][0] { 0. } else { along_table(table, t) };
    let mut up = along_table(&UP, t);
    // 표는 영등포 쪽의 배치에서 시작한다.
    if t < -1640. {
        up = mix(spacing(c, d), up, smoothstep(NORTH, -1640., t));
    }
    let mut inner: [f64; 4] = [&INNER_UP[..], &INNER_DOWN, &MAIN_UP, &MAIN_DOWN].map(|table| along_table(table, t));
    if let Some([down, back, main, back_main, _]) = six(c, d).filter(|_| t < -1480.) {
        let f = smoothstep(-1560., -1480., t);
        inner = std::array::from_fn(|i| mix([back, down, back_main, main][i], inner[i], f));
    }
    let [b, a, e, f] = inner;
    [up + off(&TO_1), up, off(&TO_3), 0., b, b + off(&TO_6), b + off(&TO_7), a, a + off(&TO_9), e, f]
}
pub fn guro_limits(c: &Course) -> Vec<f64> {
    let Some(centre) = guro_station(c) else { return vec![] };
    let mut toes: Vec<f64> = points(c).iter().map(|p| p[0]).collect();
    toes.dedup();
    [NORTH, -1480.].into_iter().chain(toes).chain([-105., 105., 145.]).map(|t| centre + t * c.dir).collect()
}

fn cross_section(c: &Course, d: f64, t: f64, player: f64) -> Row {
    if t >= -105. {
        return *STATION;
    }
    let first = SECTIONS[0];
    if t < first[0] {
        let ratio = js::max(0., (t - NORTH) / (first[0] - NORTH));
        let pair = if player < 4. {
            2.
        } else {
            if player < 9. {
                7.
            } else {
                10.
            }
        };
        let width = spacing(c, d);
        return std::array::from_fn(|i| (if (i as f64) < pair { width } else { 0. }) * (1. - ratio) + first[i + 1] * ratio);
    }
    let mut j = 1.;
    while j < SECTIONS.len() as f64 - 1. && t > SECTIONS[j as usize][0] {
        j += 1.;
    }
    let a = SECTIONS[(j - 1.) as usize];
    let b = SECTIONS[j as usize];
    let f = (t - a[0]) / (b[0] - a[0]);
    std::array::from_fn(|i| a[i + 1] + f * (b[i + 1] - a[i + 1]))
}

#[derive(Clone, Copy, Debug)]
pub struct GuroLayout {
    pub positions: [f64; 11],
    pub player: f64,
    pub t: f64,
    pub gap: f64,
}
pub fn guro_layout(c: &Course, d: f64) -> Option<GuroLayout> {
    let centre = guro_station(c)?;
    let t = (d - centre) * c.dir;
    if t < NORTH - 0.0001 || t > 145.0001 {
        return None;
    }
    let player = guro_player(c);
    // Every train of the shared map sees the roads of the trunk.
    let positions = seen(c, d, &|trunk, at| guro_layout(trunk, at).map(|l| l.positions)).unwrap_or_else(|| {
        let raw = if reference(c) && player == 3. { mapped_section(c, d, t) } else { cross_section(c, d, t, player) };
        raw.map(|x| if x == raw[player as usize] { 0. } else { (x - raw[player as usize]) * c.dir })
    });
    let mate = [2., 3., 0., 1., 8., 7., 7., 5., 4., 10., 9.][player as usize];
    Some(GuroLayout { positions, player, t, gap: positions[mate as usize] })
}

fn fittings(b: &Batch, a: f64, z: f64, origin: f64, roads: &dyn Fn(f64) -> Row) {
    let dir = b.course.dir;
    let at = |t: f64| origin + t * dir;
    let first = js::min(a * dir, z * dir) - origin * dir;
    let last = js::max(a * dir, z * dir) - origin * dir;
    let points = points(&b.course);
    if first > -175. || last < points[0][0] {
        return;
    }
    for &[toe, main, branch] in points {
        if first > toe + 60. || last < toe {
            continue;
        }
        let s = js::sign(main - branch) * dir;
        let d = at(toe + 3.);
        if a <= d && d < z {
            let x = roads(d)[main as usize];
            let q = x - 1.57 * s;
            b.box_(Mat::BASE, d, q, -0.114, 0.57, 0.255, 1.05, 0x393e3c);
            b.box_(Mat::STEEL, d, q, 0.036, 0.61, 0.055, 1.09, 0x8d938f);
            for side in [-1., 1.] {
                b.box_(Mat::STEEL, d + side * 0.23, x - 0.51 * s, -0.119, 2.01, 0.054, 0.07, 0x4d5150);
            }
        }
        // Check rails flank the crossing where the two inner rails intersect.
        let spread = |t: f64| {
            let r = roads(at(t));
            js::abs(r[main as usize] - r[branch as usize])
        };
        let mut t = toe;
        while t < -105. && spread(t + 0.5) < 1.502 {
            t += 0.5;
        }
        let (p, q) = (spread(t), spread(t + 0.5));
        let centre = at(t + 0.5 * (1.502 - p) / (q - p));
        let start = js::max(a, centre - 2.46);
        let end = js::min(z, centre + 2.46);
        if start >= end {
            continue;
        }
        for i in [main, branch] {
            let side = if i == main { -s } else { s };
            let axis = |j: f64| roads(j)[i as usize] + side * (0.632 - 0.1 * js::max(0., js::abs(j - centre) - 1.62));
            b.sweep_with(
                Mat::RAIL_WEB,
                start,
                end,
                &[P(-0.04, -0.14), P(-0.032, -0.023), P(0.032, -0.023), P(0.04, -0.14)],
                0x704733,
                1.,
                0.4,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
        }
    }
}

// Schematic yard office overlooking the first turnout. Keep the projecting
// eaves behind the outer portal legs on the road 1 side in both directions.
fn yard_office(b: &Batch, d: f64, outer: f64) {
    let s = b.course.dir;
    let x = outer + s * 6.3;
    b.box_(Mat::CEMENT, d, x, -1.9, 4.8, 4.4, 8.6, 0x97968d);
    b.box_(Mat::BASE, d, x, 1.92, 4.5, 3.24, 8.2, 0xd8d3bf);
    b.box_(Mat::STEEL, d - 2.8 * s, x - s * 2.25, 1.4, 0.1, 2.2, 1.1, 0x526c73);
    for off in [-0.8, 1., 2.8] {
        b.box_(Mat::BASE, d + off * s, x - s * 2.25, 2.12, 0.1, 1.06, 1.36, 0x415964);
    }
    b.box_(Mat::STEEL, d, x, 3.61, 4.9, 0.14, 8.6, 0x455c64);
    b.box_(Mat::BASE, d, x, 4.39, 4.5, 1.42, 8.2, 0x334e59);
    for end in [-1., 1.] {
        for off in [-1.32, 0., 1.32] {
            b.box_(Mat::BASE, d + end * 4.1, x + off, 4.39, 0.1, 1.42, 0.14, 0xcbd0c7);
        }
    }
    for i in (-3..=3).map(f64::from) {
        b.box_(Mat::BASE, d + i * 1.34, x - s * 2.25, 4.39, 0.14, 1.42, 0.1, 0xcbd0c7);
    }
    b.box_(Mat::STEEL, d, x, 5.22, 5.5, 0.24, 9.2, 0x336581);
    b.box_(Mat::BASE, d, x, 5.39, 5.56, 0.1, 9.26, 0xcbd0c7);
}

pub fn guro_yard(b: &Batch, a: f64, z: f64, _station: bool) -> bool {
    let c = &b.course;
    let mid = (a + z) * 0.5;
    let Some(layout) = guro_layout(c, mid) else { return false };
    let origin = guro_station(c).unwrap();
    let memo = RefCell::new(HashMap::new());
    let roads = |d: f64| {
        *memo.borrow_mut().entry(d.to_bits()).or_insert_with(|| guro_layout(c, d).map_or(layout.positions, |l| l.positions))
    };
    let lo = |d: f64| js::min_of(roads(d));
    let hi = |d: f64| js::max_of(roads(d));
    let stone = ballast(&b.kit);
    for s in [-1., 1.] {
        let edge = |d: f64| if s < 0. { lo(d) } else { hi(d) };
        b.sweep_with(
            stone,
            a,
            z,
            &[P(0., -0.42), P(s * 2.35, -0.46), P3(s * 3.6, -0.75, 0.74), P3(s * 8., -11., 0.4)],
            0x989083,
            2.,
            2.,
            Sweep { shift: Some(&edge), ..Default::default() },
        );
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P(-0.24, -0.51), P(-0.24, -0.22), P(0.24, -0.22), P(0.24, -0.51)],
            0x97948a,
            1.,
            2.,
            Sweep { shift: Some(&|d| edge(d) + s * 2.14), ..Default::default() },
        );
    }
    // Shared ballast apron: use short constant-width strips to avoid stretching
    // the stone grain as the fan expands from 25 to 70 metres.
    let parts = js::ceil((z - a) / 4.);
    for k in js::range(0., parts) {
        let p = a + (z - a) * k / parts;
        let q = a + (z - a) * (k + 1.) / parts;
        let left = js::min(lo(p), lo(q)) - 0.35;
        let right = js::max(hi(p), hi(q)) + 0.35;
        b.sweep(stone, p, q, &[P(left, -0.47), P(right, -0.47)], 0xaba296, 1.54, 4.);
    }
    // way.ts already built the player's road. Even when it shares a parent
    // track with another service, only one set of sleepers and wires is needed.
    let mut drawn = vec![layout.player];
    for i in js::range(0., layout.positions.len() as f64) {
        if drawn.iter().any(|j| layout.positions[i as usize] == layout.positions[*j as usize]) {
            continue;
        }
        let axis = |d: f64| roads(d)[i as usize];
        // Only the immediate neighbours need the stone fragment layer.
        if js::abs(axis(mid)) < 6.5 {
            track_bed(b, a, z, &axis, false, 0.95);
        } else {
            b.sweep_with(
                stone,
                a,
                z,
                &[
                    P3(-1.87, -0.45, 0.6),
                    P(-1.3, -0.23),
                    P3(-0.73, -0.254, 0.76),
                    P(0., -0.235),
                    P3(0.73, -0.254, 0.76),
                    P(1.3, -0.23),
                    P3(1.87, -0.45, 0.6),
                ],
                0xc5bbae,
                1.47,
                2.,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
        }
        for sign in [-1., 1.] {
            let x = sign * 0.751;
            b.sweep_with(
                Mat::RAIL_WEB,
                a,
                z,
                &[
                    P(x - 0.069, -0.152),
                    P(x - 0.015, -0.108),
                    P(x - 0.032, -0.019),
                    P(x + 0.032, -0.019),
                    P(x + 0.015, -0.108),
                    P(x + 0.069, -0.152),
                ],
                0x724e3d,
                0.91,
                2.,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
            b.sweep_with(
                Mat::CHROME,
                a,
                z,
                &[P(x - 0.0335, -0.023), P(x - 0.031, 0.), P(x + 0.031, 0.), P(x + 0.0335, -0.023)],
                0xd2c8bb,
                1.,
                2.,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
        }
        for k in js::upto(js::ceil(a / 0.625), f64::INFINITY, 1.).take_while(|&k| k * 0.625 < z) {
            let d = k * 0.625;
            let x = axis(d);
            let mut nearest = f64::INFINITY;
            for j in drawn.iter() {
                let delta = roads(d)[*j as usize] - x;
                if js::abs(nearest) > js::abs(delta) {
                    nearest = delta;
                }
            }
            // Extend ties only on the exposed side of a diverging road.
            let overlap = js::max(0., 2.45 - js::abs(nearest));
            if overlap > 2.41 {
                continue;
            }
            b.box_(Mat::SLEEPER, d, x - js::sign(nearest) * overlap * 0.5, -0.213, 2.45 - overlap, 0.122, 0.238, 0x93887c);
        }
        aerial(b, a, z, &axis);
        drawn.push(i);
    }
    fittings(b, a, z, origin, &roads);
    super::guro_links::guro_links(b, a, z);
    let office = origin - 425. * c.dir;
    if a <= office && office < z {
        yard_office(b, office, roads(office)[0]);
    }
    supports(a, z, |d, _| {
        // No portal crosses the glazed stairs of the station (guro_station.rs).
        // The fixings under its two buildings carry the wires there.
        let t = (d - origin) * c.dir;
        if t > -38.5 && t < -4.8 && js::abs(t + 21.6) > 3.8 || t > 106.5 && t < 123.4 {
            return;
        }
        let p = roads(d);
        support(b, d, &p, js::min_of(p) - 2.63, js::max_of(p) + 2.63);
    });
    for t in [-21.6, 135.] {
        let d = origin + t * c.dir;
        if a <= d && d < z {
            support(b, d, &roads(d), 0., 0.);
        }
    }
    true
}

/// Inputs shared by the comparisons of the western stations
/// (scripts/port/cases/scene/west.mjs).
#[cfg(test)]
pub(crate) mod fixture {
    use crate::course::{Course, Platform};
    use crate::material::{Mat, Material, Surfaces};
    use crate::oracle::{self, model, Value};
    use crate::scene::geometry::Batch;
    use crate::scene::open_station::Apron;
    use crate::scene::signs::Signs;
    use crate::seoul::service::Service;
    use std::collections::HashMap;
    use std::sync::{Arc, LazyLock};

    pub static KIT: LazyLock<Arc<Surfaces>> = LazyLock::new(|| {
        let kit = Surfaces::open();
        labels(&kit);
        crate::scene::platform_finish::finish_materials(&kit);
        // From the start: the tests share this kit and run in any order.
        for name in ["Seoul foliage", "Seoul road vehicles"] {
            kit.set(name, Material::basic());
        }
        kit
    });
    /// Signs whose pictures are left out: only their names matter here.
    pub fn labels(kit: &Arc<Surfaces>) -> Signs {
        Signs::stand_in(kit, true)
    }
    /// Marks the place of a bench with a box.
    pub fn bench(b: &Batch) -> impl Fn(f64, f64, f64) {
        |d, x, s| b.box_(Mat::BASE, d, x, s, 1., 2., 3., 0x123456)
    }
    pub fn platforms(aprons: &[Apron]) -> Value {
        aprons.iter().map(|a| [a.left, a.right, a.fence]).collect::<Vec<_>>().into()
    }

    /// The course of a case, with the timetable of the trip if it has one.
    pub fn course(v: &Value) -> Arc<Course> {
        let line = Arc::new(oracle::line(&v["line"]));
        let mut track = oracle::track(&v["track"]);
        track.service = v["track"]["service"].some().map(|s| {
            let call = |v: &Value| serde_json::from_value(v.json()).unwrap();
            let times = s["times"].entries().iter().map(|(k, v)| (k.parse().unwrap(), call(v))).collect();
            Arc::new(Service { start: s["start"].num(), times, ..Service::default() })
        });
        let pair = [Arc::new(track.clone()), Arc::new(track)];
        let tracks = HashMap::from([(line.code.clone(), pair)]);
        Arc::new(Course::new(&line, v["dir"].num(), &tracks))
    }
    pub fn station<'a>(c: &'a Course, code: &str) -> &'a Platform {
        c.stations.iter().find(|s| s.stop.code == code).unwrap()
    }
    /// The chunks of a case, drawn one by one.
    pub fn chunks(input: &Value, mut draw: impl FnMut(f64, f64) -> Value) -> Value {
        Value::List(input["spans"].list().iter().map(|s| draw(s[0].num(), s[1].num())).collect())
    }
    pub fn points(input: &Value, test: impl Fn(f64, f64) -> bool) -> Value {
        input["points"].list().iter().map(|p| test(p[0].num(), p[1].num())).collect::<Vec<_>>().into()
    }
    /// The draws of one batch.
    pub fn drawn(c: &Arc<Course>, draw: impl FnOnce(&Batch)) -> Value {
        let b = Batch::new(c, &KIT, "");
        draw(&b);
        model(&b.finish(), &KIT)
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::{chunks, course, drawn, points};
    use super::*;
    use crate::material::Surfaces;
    use crate::oracle::Value;

    #[test]
    fn same_as_web() {
        crate::oracle::check("scene/guro-yard", |_, input| {
            let c = course(input);
            let layouts = input["ds"].nums().into_iter().map(|d| {
                let l = guro_layout(&c, d)?;
                let mut row = l.positions.to_vec();
                row.extend([l.t, l.gap]);
                Some(row)
            });
            vec![
                guro_player(&c).into(),
                guro_station(&c).into(),
                guro_limits(&c).into(),
                layouts.collect::<Vec<_>>().into(),
                points(input, |x, z| guro_mapped_yard(&c, x, z)),
                chunks(input, |a, z| {
                    let mut on = false;
                    let model = drawn(&c, |b| on = guro_yard(b, a, z, false));
                    Value::List(vec![on.into(), model])
                }),
            ]
            .into()
        });
    }

    /// `cargo test -p seoul-port --release -- --ignored --nocapture cost_of_the_west`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_the_west() {
        use super::fixture::KIT;
        // Processor time of this thread, which other work on the machine
        // disturbs far less than the clock on the wall.
        unsafe extern "C" {
            fn clock_gettime_nsec_np(clock: u32) -> u64;
        }
        const THREAD: u32 = 16;
        let now = || unsafe { clock_gettime_nsec_np(THREAD) } as f64 / 1e6;
        use crate::scene::{guil, guro_junction, noryangjin_market, oryu_yard, yongsan_north_yard};
        let cost = |name: &str, case: &str, draw: &dyn Fn(&Batch, f64, f64)| {
            let web = crate::oracle::web(name);
            let input = &web[case]["input"];
            let c = course(input);
            let mut times = vec![];
            for _ in 0..5 {
                for s in input["spans"].list() {
                    // Chunks of 60 m, as the world builds them.
                    let (a, z) = (s[0].num(), js::min(s[0].num() + 60., s[1].num()));
                    let start = now();
                    let b = Batch::new(&c, &KIT, "");
                    draw(&b, a, z);
                    std::hint::black_box(b.finish());
                    times.push(now() - start);
                }
            }
            times.sort_by(f64::total_cmp);
            println!("{name}: {} chunks, median {:.2} ms, worst {:.2} ms", times.len(), times[times.len() / 2], times[times.len() - 1]);
        };
        cost("scene/guro-yard", "K1일반1", &|b, a, z| {
            guro_yard(b, a, z, false);
        });
        cost("scene/guro-junction", "K1일반1", &|b, a, z| {
            let j = guro_junction::guro_bounds(&b.course).unwrap();
            guro_junction::guro_junction(b, a, z, &j)
        });
        cost("scene/guil", "일반1", &|b, a, z| guil::guil_track(b, a, z, &guil::guil_limits(&b.course).unwrap()));
        cost("scene/oryu-yard", "일반1", &|b, a, z| oryu_yard::oryu_yard(b, a, z));
        cost("scene/yongsan-north-yard", "K1일반1", &|b, a, z| yongsan_north_yard::yongsan_north_yard(b, a, z));
        cost("scene/noryangjin-market", "일반1", &|b, a, z| noryangjin_market::noryangjin_market(b, a, z));

        // Whole stations. Signs also paint on other threads.
        let railway = crate::session::Railway::open().unwrap();
        for (key, names) in [
            ("K1", &["용산", "노량진", "영등포", "신도림", "구로", "구일", "오류동"][..]),
            ("K9", &["개화", "가양"]),
            ("K1G", &["광명"]),
        ] {
            for name in names {
                let line = railway.line(key).unwrap();
                let index = line.stops.iter().position(|s| s.name == *name).unwrap();
                // From the far end of the line: no trip starts at its last stop.
                let dir = if index == line.stops.len() - 1 { -1. } else { 1. };
                let pick = crate::session::Pick { key: key.into(), index, dir, booking: None, vehicle: "312025".into() };
                let prefs = crate::seoul::environment::Preferences::default();
                let game = railway.depart(&pick, crate::simulation::Mode::Drive, prefs, 1_797_562_800_000., None);
                let game = game.unwrap_or_else(|_| panic!("{name}"));
                let c = &game.sim.course;
                let st = c.stations.iter().find(|s| s.stop.name == *name).unwrap();
                let kit = Surfaces::open();
                crate::scene::seoul_facades::load_seoul_trees(&kit);
                let build = || {
                    let start = now();
                    drop(crate::scene::station::Station::new(c, &kit, st, &railway.network));
                    now() - start
                };
                let first = build();
                let again = (0..6).map(|_| build()).fold(f64::INFINITY, f64::min);
                println!("{key} {name}: first {first:.1} ms, again {again:.1} ms");
            }
        }
    }
}
