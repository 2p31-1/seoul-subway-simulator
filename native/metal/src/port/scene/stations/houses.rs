//! src/scene/stations/houses.ts
use super::forecourts::forecourt;
use super::ground_houses::{ground_site, ground_station};
use super::house_parts::*;
use super::houses_east::{cheonmasan, chuncheon, jipyeong, sinnae, yongmun};
use super::houses_gates::{deokso, gangmae};
use super::houses_ilsan::{baengma, goksan, ilsan, munsan, neunggok, pungsan};
use super::houses_jungang::{asin, guksu, maseok, obin, paju, sinwon, wollong};
use super::houses_mangu::mangu;
use super::houses_north::{dorasan, imjingang, sangcheon, susaek, uncheon};
use super::houses_plaza::{aerospace, byeollae, cheongpyeong, media_city, pyeongnae, toegyewon, wondeok, yangjeong};
use super::houses_unjeong::{geumchon, geumneung, haengsin, tanhyeon, unjeong, yadang};
use super::pole_sign::pole_sign;
use super::roof_tops::house_tops;
use super::sangbong_house::sangbong_house;
use super::viaduct_house::viaduct_house;
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::exit_numbers;
use crate::scene::geometry::Batch;
use crate::scene::split_side::idle_face;
use crate::scene::signs::Signs;
use crate::scene::turnout::bridge_house;
use crate::scene::verge::{VergeLand, verge_land};
use crate::scene::way::{gap_at, siding_at};
use crate::scene::wayside::cross_section;
use std::cell::{Cell, RefCell};

const PAVING_OPEN: Mat = mat("paving-open");

// Station buildings that stand beside the tracks. Centres and sizes follow the
// OpenStreetMap footprints in seoul-buildings.bin, which these models replace.
// Storeys, roofs and colours follow the photographs in
// docs/seoul-station-survey.md. Heights are read off doors. Where the map has
// no footprint, or one that spans the tracks, the house stands by estimate on
// the side of the town.
struct House {
    code: &'static str,
    x: f64,
    z: f64,
    /// Depth of the forecourt, or 0.
    court: f64,
    /// Depth behind the centre, or 0 where the rear wall is clear of the rails.
    back: f64,
    /// Where the paving starts, for squares with furniture on them, or 0.
    front: f64,
    /// Colour of the square, and of the bands laid across it.
    tone: u32,
    weave: Option<u32>,
    /// Colour of the square on both sides of a middle walk, 11 m from its axis.
    flank: Option<u32>,
    /// Whether a name pole stands on the square. Wide photographs show none at
    /// Goksan (42272, 42273), Pungsan (27758) and Mangu (19111, 26727).
    pole: bool,
    /// Direction of the footprint towards the far terminus. Without it the house turns with
    /// the rails of the player's own line, which differs by 2 degrees between the lines at Sangbong.
    axis: Option<[f64; 2]>,
    draw: fn(&Site, &Signs),
}
const fn house(code: &'static str, x: f64, z: f64, court: f64, draw: fn(&Site, &Signs)) -> House {
    House { code, x, z, court, back: 0., front: 0., tone: 0xc4beb2, weave: None, flank: None, pole: true, axis: None, draw }
}
/// Beside Mangu-ro, south of both lines, which share it.
/// The angle is that of the footprint, 2831 mrad.
const SANGBONG: House = House { back: 8.4, pole: false, axis: Some([0.9522, -0.3055]), ..house("K120", 9525., -3409., 0., sangbong_house) };
static GYEONGCHUN: [House; 16] = [
    SANGBONG,
    House { back: 11.4, front: 17., pole: false, ..house("K121", 10205., -3722., 30., mangu) },
    // 지도 윤곽(11077, -5175)의 서쪽 끝. 6호선 대합실이 동쪽에 붙는다.
    House { tone: 0xa5705f, ..house("P122", 11056., -5183., 15., sinnae) },
    House { back: 8.4, ..house("P124", 13217., -8489., 21., byeollae) },
    House { back: 9., front: 12., tone: 0x98928b, ..house("P125", 14640., -9110., 33., toegyewon) },
    House { back: 8.4, front: 7.8, tone: 0xc2ab95, weave: Some(0xa3685a), ..house("P128", 23557., -9700., 34., pyeongnae) },
    house("P129", 27187., -10335., 12., cheonmasan),
    House { tone: 0xa3968c, weave: Some(0x9c5f57), ..house("P130", 29510., -9583., 15., maseok) },
    house("P131", 35468., -13099., 15., daeseongri),
    House { front: 12., ..house("P132", 39645., -18838., 21., cheongpyeong) },
    house("P133", 42097., -22682., 15., sangcheon),
    House { back: 14.3, ..house("P134", 47123., -27553., 24., gapyeong) },
    house("P136", 54031., -29402., 0., baegyangri),
    House { tone: 0x8f8f89, weave: Some(0x96544b), ..house("P137", 57999., -26641., 18., gangchon) },
    House { back: 8.2, ..house("P138", 65104., -27983., 15., gimyujeong) },
    // The round front stands east of the sidings, clear of the footprint's centre.
    house("P140", 65351., -35366., 12., chuncheon),
];
static JUNGANG: [House; 31] = [
    SANGBONG,
    House { back: 12., front: 17., pole: false, ..house("K121", 10205., -3722., 30., mangu) },
    House { back: 8., front: 8.5, tone: 0x9d9a93, ..house("K125", 19123., -4220., 27., yangjeong) },
    House { front: 7., tone: 0xa9685e, ..house("K126", 20392., -2283., 12., deokso) },
    House { flank: Some(0x9c5a4c), ..house("K128", 23553., 2176., 18., paldang) },
    House { tone: 0xa88670, ..house("K130", 31020., 2253., 6., yangsu) },
    house("K131", 34851., 4430., 12., sinwon),
    House { tone: 0xb3a097, ..house("K132", 37268., 5562., 12., guksu) },
    House { back: 8.4, ..house("K133", 41115., 5801., 12., asin) },
    house("K134", 43830., 6671., 12., obin),
    House { back: 10., tone: 0xb0a08d, ..house("K136", 50258., 10806., 18., wondeok) },
    // Its doors are in the north wall of the footprint, towards the town. The middle of that
    // footprint lies over the rails, and the house stands clear of the mapped side track.
    house("K137", 54488.8, 9264.3, 0., yongmun),
    house("K138", 57605., 9892., 12., jipyeong),
    House { tone: 0xd1b795, weave: Some(0xb3806a), ..house("K316", -6846., -1302., 30., media_city) },
    House { back: 7., ..house("K317", -7268., -1672., 33., susaek) },
    House { tone: 0xb39d8c, ..house("K318", -9685., -4136., 21., aerospace) },
    House { tone: 0x4c4642, weave: Some(0xc9b48c), ..house("K319", -11722., -5211., 21., gangmae) },
    House { back: 8., ..house("K320", -12729., -5153., 12., haengsin) },
    House { back: 8., tone: 0xb0796a, ..house("K321", -13863., -5906., 18., neunggok) },
    House { back: 7., pole: false, ..house("K323", -15599., -8838., 15., goksan) },
    House { back: 7., tone: 0xa9685e, weave: Some(0x8f9a8c), ..house("K324", -16244., -10237., 27., baengma) },
    House { back: 9., tone: 0xb98468, pole: false, ..house("K325", -16967., -11783., 24., pungsan) },
    House { back: 7.6, ..house("K326", -18450., -12861., 18., ilsan) },
    House { back: 6., ..house("K327", -19156., -14210., 9., tanhyeon) },
    House { back: 8.4, front: 12., ..house("K328", -19157., -16308., 18., yadang) },
    House { back: 7., front: 27., tone: 0xa8705f, weave: Some(0x8a8c8d), ..house("K329", -18669., -17702., 12., unjeong) },
    House { back: 6., front: 10., tone: 0x9b9c99, ..house("K330", -18773., -20586., 24., geumneung) },
    House { back: 4., front: 8., tone: 0xa39f98, weave: Some(0xa5736a), ..house("K331", -17973., -22199., 27., geumchon) },
    house("K333", -16436., -25563., 15., wollong),
    House { tone: 0xc3b299, weave: Some(0xb07a6a), ..house("K334", -16371., -27661., 18., paju) },
    House { back: 9., ..house("K335", -16848., -32041., 12., munsan) },
];
static NORTH: [House; 4] = [
    House { back: 9., ..house("K335", -16848., -32041., 12., munsan) },
    // The footprint itself: its rear wall is the back of the platform.
    house("K336", -18392.8, -34849.2, 12., uncheon),
    House { pole: false, tone: 0xb9b8a6, weave: Some(0x8f9384), ..house("K337", -20194., -35787., 21., imjingang) },
    House { front: 12., pole: false, tone: 0xa05f52, weave: Some(0xc9b68e), ..house("K338", -23702., -36920., 27., dorasan) },
];
fn rows(line: &str) -> &'static [House] {
    match line {
        "Kf" | "KfG" => &GYEONGCHUN,
        "Kc" | "KcS" => &JUNGANG,
        "KcN" | "KcD" => &NORTH,
        _ => &[],
    }
}
fn row(line: &str, code: &str) -> Option<&'static House> {
    rows(line).iter().find(|h| h.code == code)
}
pub fn station_house(line: &str, code: &str) -> bool {
    row(line, code).is_some() || ground_station(line, code) || viaduct_house(line, code)
}
/// Footprints whose model has its origin elsewhere.
const REPLACED: [[f64; 2]; 17] = [
    [-13891., -5878.],
    [-15576., -8849.],
    [-16225., -10245.],
    [-16941., -11796.],
    [-18433., -12893.],
    [-16815., -32040.],
    [47125., -27549.],
    [54029., -29391.],
    [31033., 2230.],
    [54509., 9303.],
    [65303., -35388.],
    [27181., -10327.],
    [11077., -5175.],
    [-7285., -1652.],
    [-20212., -35788.],
    [-20176., -35786.],
    [-18393., -34849.],
];
/// Footprints drawn here instead of with the generic town.
pub fn house_site(line: &str, x: f64, z: f64) -> bool {
    if ground_site(line, x, z) {
        return true;
    }
    let rows = rows(line);
    ground_site(line, x, z) || !rows.is_empty() && (REPLACED.contains(&[x, z]) || rows.iter().any(|h| h.x == x && h.z == z))
}

/// How much farther out Munsan has to stand to clear the mapped side track behind it, which
/// the trains to Imjingang see beside its rear wall. That wall is 57 m long.
fn off_the_yard(row: &House, land: Option<&VergeLand>, [x, z]: [f64; 2], along: [f64; 2], out: [f64; 2]) -> f64 {
    let Some(yard) = land.and_then(|l| l.yard.as_ref()).filter(|_| !WEB_LOOK && row.code == "K335") else { return 0. };
    let blocked = |push: f64| {
        js::through(-30., 28., 2.).any(|u| {
            // The bed counts up to 2.6 m from the middle of the track. Leave a walkway.
            let v = push - row.back - 0.9;
            yard(x + along[0] * u + out[0] * v, z + along[1] * u + out[1] * v)
        })
    };
    js::through(0., 9., 0.25).find(|&push| !blocked(push)).unwrap_or(0.)
}

pub fn station_houses(b: &Batch, st: &Platform, labels: &Signs) {
    let c = &b.course;
    super::street_poles::street_poles(b, st);
    let Some(row) = row(&c.line.code, &st.stop.code) else { return };
    let [x, z] = bridge_house(c, st).unwrap_or([row.x, row.z]);
    let (d, mapped) = cross_section(c, x, z, st.d);
    let p = c.frame(d);
    let s = js::or(js::sign(mapped), 1.);
    let gap = gap_at(c, d);
    // A house whose place falls between the roads would stand across the rails.
    if mapped > -10. && mapped < gap + 10. {
        return;
    }
    // The roads are spread wider here than on the map. Keep the rear walls
    // clear of the outer one, and of the refuge track where one runs outside
    // the island platform.
    let refuge = st.siding.as_deref() == Some("inner") && row.back > 0.;
    // At Mangu the platform for Seoul lies there, against its own wall.
    let wall = idle_face(c, st).map_or(0., |_| st.edge + 5.8 - 2.2);
    let track = if refuge { -js::min(0., siding_at(c, d)) } else { wall };
    let push = js::max(0., row.back + track + 2.6 - if s > 0. { mapped - gap } else { -mapped });
    let turn = c.layout_sign(d) * s;
    let along = row.axis.unwrap_or([p.dx * c.dir, p.dz * c.dir]);
    let land = verge_land(c);
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    let out = match row.axis {
        Some([x, z]) => [-z * turn * c.dir, x * turn * c.dir],
        None => [-p.dz * turn, p.dx * turn],
    };
    let push = push + off_the_yard(row, land.as_deref(), [x + out[0] * push, z + out[1] * push], along, out);
    let q = mapped + s * push;
    let exits = exit_numbers(c, st);
    let site = Site {
        b,
        stop: &st.stop,
        exits: &exits,
        x: x + out[0] * push,
        z: z + out[1] * push,
        base: ground.map_or(p.y - 1., |g| {
            let at = |v: f64| g(x + out[0] * (push + v), z + out[1] * (push + v));
            super::kcw_goyang::footing(&c.line.code, &st.stop.code, g(x, z), &at)
        }),
        along,
        out,
        yaw: js::atan2(along[0], along[1]),
        d,
        q,
        s,
        turned: row.axis.is_some(),
        rail: p.y,
        half: Cell::new(0.),
        front: Cell::new(0.),
        blocks: RefCell::default(),
        slopes: RefCell::default(),
    };
    (row.draw)(&site, labels);
    house_tops(&site);
    // Paved forecourt draped over the ground. Its outline is an estimate.
    let deep = row.court;
    let Some(ground) = ground.filter(|_| deep != 0.) else { return };
    let front = if row.front != 0. { row.front } else { site.front.get() };
    let step = 3.;
    let n = 2. * js::ceil(js::min(site.half.get(), 24.) / step);
    let rows = js::ceil(deep / step);
    let on = |i: f64, j: f64| {
        let mut o = site.at([(i - n / 2.) * step, front - 1.5 + j * step, 0.]);
        o.y = ground(o.x, o.z) + 0.09;
        o
    };
    let lay = |i: f64, j: f64, p: f64, q: f64, color: u32| b.quad(PAVING_OPEN, on(i, j), on(p, j), on(p, q), on(i, q), color, step);
    for i in js::range(0., n) {
        for j in js::range(0., rows) {
            // Bands of another brick run both ways, six metres apart.
            let (mut u, mut v) = (0., 0.);
            if let Some(weave) = row.weave {
                if i % 2. == 0. {
                    u = 0.36;
                    lay(i, j, i + u, j + 1., weave);
                }
                if j % 2. == 0. {
                    v = 0.36;
                    lay(i + u, j, i + 1., j + v, weave);
                }
            }
            let side = js::abs(i + 0.5 - n / 2.) * step > 11.;
            lay(i + u, j + v, i + 1., j + 1., row.flank.filter(|_| side).unwrap_or(row.tone));
        }
    }
    let land = |u: f64, v: f64| {
        let p = site.at([u, v, 0.]);
        ground(p.x, p.z) + 0.09 - site.base
    };
    forecourt(&site, n / 2. * step, front - 1.5, deep, &land);
    super::kcw_survey::square(&site, st, front, &land);
    super::kcw_goyang::square(&site, front, &land);
    if !row.pole {
        return;
    }
    let u = -0.62 * js::min(site.half.get(), 20.);
    let v = front + deep - 4.;
    let foot = site.at([u, v, 0.]);
    pole_sign(b, st, &site, u, v, ground(foot.x, foot.z) - site.base);
}

/// White walls between ochre posts, over a band of grey brick.
fn framed(s: &Site, cu: f64, cv: f64, a: f64, b: f64, top: f64, open: &dyn Fn(f64, f64) -> bool) {
    s.box_(Mat::BASE, cu, cv, -0.7, 2. * a + 1.6, 2. * b + 1.6, 2.4, 0xb5b2aa);
    s.box_(Mat::BASE, cu, cv, (top + 0.5) / 2., 2. * a, 2. * b, top - 0.5, 0xf0ebdf);
    s.box_(Mat::BASE, cu, cv, 0.95, 2. * a + 0.1, 2. * b + 0.1, 0.9, 0xaaa79e);
    for y in [1.45, top - 0.35] {
        s.box_(Mat::PAINT, cu, cv, y, 2. * a + 0.16, 2. * b + 0.16, 0.2, 0xd8962e);
    }
    let side = |length: f64, place: &dyn Fn(f64) -> [f64; 2], along: bool| {
        let n = js::max(1., js::round(length / 3.3));
        for i in js::range_to(0., n) {
            let [u, v] = place(i / n * 2. - 1.);
            s.box_(Mat::PAINT, u, v, (top + 0.5) / 2., 0.34, 0.34, top - 0.5, 0xdb9a30);
            if i == n {
                continue;
            }
            let [x, z] = place((2. * i + 1.) / n - 1.);
            let door = open(x, z);
            let y = if door { 1.75 } else { 2.35 };
            let h = if door { 2.5 } else { 1.25 };
            let w = if door { 1.9 } else { 1.35 };
            s.box_(
                Mat::PAINT,
                x,
                z,
                y,
                if along { w } else { 0.12 },
                if along { 0.12 } else { w },
                h,
                if door { 0x2f3334 } else { 0xb4602a },
            );
            s.box_(Mat::PAINT, x, z, y, if along { w + 0.2 } else { 0.09 }, if along { 0.09 } else { w + 0.2 }, h + 0.2, 0x9a4f22);
            for o in [-1., 0., 1.] {
                s.box_(
                    Mat::PAINT,
                    x + (if along { o * w * 0.3 } else { 0. }),
                    z + (if along { 0. } else { o * w * 0.3 }),
                    y,
                    if along { 0.05 } else { 0.16 },
                    if along { 0.16 } else { 0.05 },
                    h,
                    0xcf7f35,
                );
            }
        }
    };
    for o in [-1., 1.] {
        side(2. * a, &|k| [cu + k * a, cv + o * (b + 0.04)], true);
        side(2. * b, &|k| [cu + o * (a + 0.04), cv + k * b], false);
    }
}
/// Gimyujeong: a tiled timber hall with a projecting entrance.
fn gimyujeong(s: &Site, labels: &Signs) {
    framed(s, 0., -1., 16.2, 4.4, 4.5, &|_, _| false);
    framed(s, 0., 5., 5.4, 3.6, 4.7, &|_u, v| v > 5.);
    tiled(s, 0., -1., 18.3, 6.5, 4.75, 9., Axis::U, GABLE, RAFTER);
    tiled(s, 0., 4., 8., 7.3, 4.95, 9.2, Axis::V, GABLE, RAFTER);
    for i in js::range(0., 3.) {
        s.box_(Mat::BASE, 0., 9.6 + 0.4 * i, 0.42 - 0.16 * i, 12., 0.42, 0.16, 0xc6c4bd);
    }
    s.sign(labels.exterior, 0., 8.42, 7.05, 4.8, 0.96);
}
/// Daeseong-ri: a white shell over a glass front, up a flight of steps.
fn daeseongri(s: &Site, labels: &Signs) {
    let half = 27.;
    let rise = 11.4;
    let floor = 2.6;
    let front = 6.6;
    let back = -8.;
    let edge = 8.7;
    let shell = |u: f64| floor + rise * (1. - js::pow(u / half, 2.));
    s.box_(Mat::BASE, 0., 0., floor / 2. - 0.8, 62., 17., floor + 1.6, 0xbdbab2);
    let n = 26.;
    for i in js::range(0., n) {
        let u = half * (2. * i / n - 1.);
        let w = half * (2. * (i + 1.) / n - 1.);
        let mid = (u + w) / 2.;
        let y = shell(u);
        let h = shell(w);
        let t = 0.55;
        s.quad(0xe9eae8, &[[u, back, y], [w, back, h], [w, edge, h], [u, edge, y]]);
        s.quad(0xd5d7d6, &[[u, back, y - t], [w, back, h - t], [w, edge, h - t], [u, edge, y - t]]);
        for v in [back, edge] {
            s.quad(0xf4f4f2, &[[u, v, y - t], [w, v, h - t], [w, v, h], [u, v, y]]);
        }
        s.rod([u, edge - 0.4, y + 0.75], [w, edge - 0.4, h + 0.75], 0.07, 0xdfe2e3);
        if i % 2. == 0. {
            s.rod([u, edge - 0.4, y], [u, edge - 0.4, y + 0.75], 0.05, 0xdfe2e3);
        }
        // Glass between the first and last quarters, white panels outside it.
        let pane = js::abs(mid) < 17.7;
        for v in [back + 0.4, front] {
            s.quad(if pane { 0x93a7a8 } else { 0xdededb }, &[[u, v, floor], [w, v, floor], [w, v, h - t], [u, v, y - t]]);
        }
        if !pane {
            continue;
        }
        for v in [back + 0.3, front + 0.1] {
            s.box_(Mat::STEEL, u, v, (floor + y - t) / 2., 0.12, 0.16, y - t - floor, 0xe6eaea);
        }
    }
    for y in js::upto(floor + 2.3, floor + rise - 1., 2.3) {
        let w = half * js::sqrt(1. - (y + 0.55 - floor) / rise);
        for v in [back + 0.3, front + 0.1] {
            s.box_(Mat::STEEL, 0., v, y, 2. * js::min(w, 17.6), 0.14, 0.1, 0xe6eaea);
        }
    }
    s.box_(Mat::BASE, 0., front + 1.2, floor + 3.1, 9.5, 2.6, 0.3, 0xd7dadb);
    s.band(0., front + 2.52, floor + 3.1, 6.4, 0.06, 0.5, 0x2357a5);
    s.box_(Mat::RUBBER, 0., front + 0.12, floor + 1.4, 5.4, 0.1, 2.7, 0x232b2e);
    for i in js::range(0., 13.) {
        s.box_(
            Mat::BASE,
            0.,
            edge + 0.35 + 0.34 * i,
            (floor - 0.2 * i) / 2. - 0.6,
            19.,
            0.36,
            floor - 0.2 * i + 1.2,
            if i % 2. != 0. { 0xc9c6bd } else { 0xd6d3ca },
        );
    }
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 9.8, edge + 2.4, 0.9, 0.5, 4.8, 3.4, 0xe6e5e1);
    }
    // Lift in a yellow frame at the foot of the steps.
    s.box_(Mat::BASE, 13.5, edge + 1.6, 3.2, 2.3, 2.3, 7., 0x9db7b6);
    for x in [-1.2, 1.2] {
        for v in [-1.2, 1.2] {
            s.box_(Mat::PAINT, 13.5 + x, edge + 1.6 + v, 3.4, 0.16, 0.16, 7.6, 0xd8b53a);
        }
    }
    for y in [2.6, 5., 7.1] {
        for o in [-1.2, 1.2] {
            s.box_(Mat::PAINT, 13.5 + o, edge + 1.6, y, 0.14, 2.5, 0.14, 0xd8b53a);
            s.box_(Mat::PAINT, 13.5, edge + 1.6 + o, y, 2.5, 0.14, 0.14, 0xd8b53a);
        }
    }
    s.sign(labels.exterior, 0., front + 0.3, floor + 8.2, 10., 2.);
}
/// Gapyeong: turquoise blocks under two white wings with orange edges.
fn gapyeong(s: &Site, labels: &Signs) {
    let front = 11.;
    let teal = 0x86b8b4;
    let deep = 0x67909d;
    let block = |u: f64, along: f64, v: f64, high: f64| {
        s.box_(Mat::BASE, u, (v - 14.) / 2., high / 2. - 0.6, along, v + 14., high + 1.2, teal);
        for face in [-14.03, v + 0.03] {
            for y in js::upto(2.1, high - 1., 3.3) {
                s.box_(Mat::PAINT, u, face, y, along - 1.6, 0.1, 1.5, deep);
            }
            let n = js::round(along / 1.9);
            for i in js::range_to(0., n) {
                s.box_(Mat::STEEL, u - along / 2. + 0.8 + (along - 1.6) * i / n, face, high / 2., 0.07, 0.18, high, 0xbfd3d4);
            }
        }
        s.box_(Mat::BASE, u, (v - 14.) / 2., high + 0.12, along + 0.5, v + 14.5, 0.35, 0xe5e8e8);
    };
    for o in [-1., 1.] {
        block(o * 24.5, 27., front - 3., 9.6);
        // Curved visor on short columns above each block.
        s.box_(Mat::BASE, o * 26., front - 3., 11.7, 22., 5., 0.5, 0xeef0f0);
        for u in [18., 24., 30., 35.] {
            s.box_(Mat::BASE, o * u, front - 3., 10.7, 0.5, 0.5, 1.7, 0xeef0f0);
        }
        s.box_(Mat::BASE, o * 31., front + 6., 3.4, 1.6, 1.6, 8., 0xeceeee);
    }
    block(0., 22., front, 13.);
    s.box_(Mat::PAINT, 0., front + 0.06, 8.8, 21.2, 0.1, 8.2, 0xb3c9cc);
    let n = 11.;
    for i in js::range_to(0., n) {
        s.box_(Mat::STEEL, -10.6 + 21.2 * i / n, front + 0.12, 8.8, 0.09, 0.16, 8.2, 0xdfe8ea);
    }
    for y in js::upto(5.4, 13., 1.25) {
        s.box_(Mat::STEEL, 0., front + 0.12, y, 21.2, 0.16, 0.08, 0xdfe8ea);
    }
    for o in [-1., 1.] {
        // Underside climbs from the wall to a thin tip.
        let lo = -7.;
        let hi = front + 7.5;
        let p = [[o * 5.6, 11.6], [o * 25., 17.2], [o * 25., 17.6], [o * 5.6, 15.4]];
        for i in js::range(0., 4.) {
            let [u, y] = p[i as usize];
            let [w, h] = p[((i + 1.) % 4.) as usize];
            s.quad(if i == 2. { 0xd9dddd } else { 0xf0f1ef }, &[[u, lo, y], [w, lo, h], [w, hi, h], [u, hi, y]]);
        }
        for v in [lo, hi] {
            s.quad(0xf0f1ef, &[[p[0][0], v, p[0][1]], [p[1][0], v, p[1][1]], [p[2][0], v, p[2][1]], [p[3][0], v, p[3][1]]]);
        }
        s.rod([p[3][0], hi, p[3][1] + 0.1], [p[2][0], hi, p[2][1] + 0.1], 0.2, 0xe79a2c);
        s.rod([p[2][0], hi, p[2][1] + 0.1], [p[2][0], lo, p[2][1] + 0.1], 0.2, 0xe79a2c);
        s.rod([p[3][0], hi, p[3][1] + 0.1], [p[3][0], hi, p[0][1]], 0.2, 0xe79a2c);
        s.box_(Mat::BASE, o * 8.6, front + 4.4, 2., 0.7, 0.7, 5.2, 0xeceeee);
    }
    s.box_(Mat::PAINT, 0., front + 3., 5., 23., 6.4, 0.95, 0xe79a2c);
    s.box_(Mat::BASE, 0., front + 3., 4.4, 22.6, 6., 0.35, 0xf0f1ef);
    s.band(0., front + 6.24, 4.15, 8., 0.08, 0.6, 0x2357a5);
    s.box_(Mat::RUBBER, 0., front + 0.1, 1.7, 13., 0.12, 3.6, 0x24333a);
    s.sign(labels.exterior, 0., front + 0.36, 9.6, 8.4, 1.68);
}
/// Paldang: a glass hall under a deep white visor, between low white wings.
fn paldang(s: &Site, labels: &Signs) {
    let front = 9.;
    for [u, along, high] in [[-19.5, 17., 6.2], [19.5, 17., 7.4]] {
        s.box_(Mat::BASE, u, -3., high / 2. - 0.6, along, 20., high + 1.2, WHITE);
        joints(s, u, 7.02, along, 0.4, high, 1.2);
        s.box_(Mat::PAINT, u, 7.03, 2.2, along - 6., 0.06, 1.3, 0x4b5a60);
    }
    s.box_(Mat::BASE, 0., -3., 4.2, 22., 22., 9.6, PALE);
    glazed(s, 0., front, 21.6, 0.2, 9., 1.8, SLATE);
    // The visor is a frame with five openings over the glass.
    s.box_(Mat::BASE, 0., -1., 10.1, 27., 20., 1.2, WHITE);
    s.box_(Mat::BASE, 0., 15.2, 10.1, 27., 1.1, 1.2, WHITE);
    for i in js::range(0., 6.) {
        s.box_(Mat::BASE, -12.9 + 5.16 * i, 12., 10.1, 1.1, 6.4, 1.2, WHITE);
    }
    s.box_(Mat::BASE, -4., 12.5, 4.6, 13., 8., 0.9, WHITE);
    s.band(-4., 16.54, 4.6, 12.2, 0.06, 0.7, 0x2357a5);
    for u in [-9.6, 1.6] {
        for o in [-0.5, 0.5] {
            s.rod([u + o, 15., 0.], [u + o * 2.6, 15., 4.2], 0.28, WHITE);
        }
    }
    s.box_(Mat::RUBBER, -4., front + 0.16, 1.7, 8.6, 0.1, 3.2, 0x27333a);
    s.sign(labels.exterior, 5.4, front + 0.4, 7., 8., 1.6);
}
/// Yangsu: stepped white blocks beside the viaduct, louvred on one side.
fn yangsu(s: &Site, labels: &Signs) {
    let front = 3.6;
    // Exit 1 takes the left end.
    let end = -12.;
    super::house_stairs::yangsu(s, front, end);
    s.box_(Mat::BASE, (end + 29.) / 2., -0.4, 3.5, 29. - end, 8., 9., WHITE);
    joints(s, (end + 29.) / 2., front + 0.02, 29. - end, 0.6, 8., 1.2);
    s.box_(Mat::BASE, (end + 12.) / 2., -0.6, 10.6, 12. - end, 7., 5.4, WHITE);
    s.box_(Mat::BASE, (end + 12.) / 2., -0.6, 13.4, 13.4 - end, 8.2, 0.35, WHITE);
    s.box_(Mat::BASE, 7., -1., 12., 10., 6., 8., WHITE);
    s.box_(Mat::BASE, 7., -1., 16.1, 11.4, 7.2, 0.35, WHITE);
    for i in js::range(0., 7.) {
        s.box_(Mat::BASE, 14.4, front + 0.35, 5.4 + 0.55 * i, 29., 0.34, 0.2, if i % 2. != 0. { 0xd3d7d8 } else { WHITE });
    }
    for (u, along) in [(-14.5, 11.), (18., 17.)] {
        s.box_(Mat::PAINT, u, front + 0.04, 2., along, 0.08, 1.1, 0x54646b);
    }
    s.box_(Mat::RUBBER, -1.5, front + 0.05, 1.9, 8.4, 0.1, 3.8, 0x2a343a);
    s.box_(Mat::BASE, -1.5, front + 1.4, 4.1, 10.4, 3.2, 0.4, WHITE);
    for u in [-6., 3.] {
        s.box_(Mat::BASE, u, front + 2.6, 1.7, 0.4, 0.4, 4.6, WHITE);
    }
    s.band(-1.5, front + 3.04, 4.15, 9.6, 0.06, 0.62, 0x2357a5);
    for i in js::range(0., 4.) {
        s.box_(Mat::BASE, -1.5, front + 0.2, 5. + 0.5 * i, 8.6, 0.3, 0.16, 0xc6cbcc);
    }
    s.sign(labels.exterior, -5.5, 3., 11.5, 8.6, 1.72);
}
/// Gangchon: a glazed drum between two white wings.
fn gangchon(s: &Site, labels: &Signs) {
    let cream = 0xd6c08a;
    let cv = 1.5;
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 21., -1., 2., 27., 8.4, 5.2, PALE);
        s.box_(Mat::BASE, o * 21., -0.4, 6.6, 27., 10., 4.4, WHITE);
        joints(s, o * 21., 4.62, 27., 4.4, 8.8, 1.1);
        for i in js::range(0., 4.) {
            s.box_(Mat::PAINT, o * (12. + 6. * i), 4.63, 6.8, 2.4, 0.06, 1.5, 0x6d93a8);
        }
        s.box_(Mat::PAINT, o * 21., 3.24, 2.3, 25., 0.06, 1.6, 0x55666d);
        for i in js::range(0., 5.) {
            s.box_(Mat::BASE, o * (9.5 + 6. * i), 4., 1.8, 0.55, 0.55, 5., WHITE);
        }
    }
    let n = 20.;
    let ring = |r: f64, k: f64, y: f64| [r * js::sin(2. * PI * k / n), cv + r * js::cos(2. * PI * k / n), y];
    let wall = |r: f64, y: f64, w: f64, h: f64, color: &dyn Fn(f64) -> u32| {
        for k in js::range(0., n) {
            s.quad(color(k), &[ring(r, k, y), ring(r, k + 1., y), ring(w, k + 1., h), ring(w, k, h)]);
        }
    };
    wall(6.4, -0.6, 6.4, 3.5, &|k| if k % 2. != 0. { 0x26323a } else { 0x32414a });
    wall(8.1, 3.4, 8.1, 4.5, &|_| cream);
    wall(8.1, 3.4, 6.4, 3.4, &|_| 0xb8ad93);
    wall(7.7, 4.5, 8.3, 9.4, &|k| if k % 3. != 0. { 0x62757d } else { 0x6d828a });
    wall(8.3, 9.4, 8.5, 11.4, &|_| 0x4f9fc4);
    wall(8.75, 11.4, 8.75, 12.3, &|_| cream);
    wall(8.75, 12.3, 0., 12.5, &|_| 0xb9bab4);
    for k in js::range(0., n) {
        s.rod(ring(7.75, k, 4.5), ring(8.55, k, 11.4), 0.05, 0xdfe4e4);
    }
    for [r, y] in [[7.85, 6.2], [8.1, 7.9], [8.35, 9.4]] {
        for k in js::range(0., n) {
            s.rod(ring(r, k, y), ring(r, k + 1., y), 0.045, 0xdfe4e4);
        }
    }
    for k in js::through(-4., 4., 2.) {
        s.box_(Mat::BASE, 7.5 * js::sin(2. * PI * k / n), cv + 7.5 * js::cos(2. * PI * k / n), 1.5, 0.8, 0.8, 4.2, cream);
    }
    // Glass awning on dark steel around the entrance.
    for k in js::range(-5., 5.) {
        s.quad(0x7fa29b, &[ring(8.2, k, 4.5), ring(8.2, k + 1., 4.5), ring(11., k + 1., 4.3), ring(11., k, 4.3)]);
    }
    for k in js::range_to(-5., 5.) {
        s.rod(ring(8.2, k, 4.4), ring(11., k, 4.2), 0.08, 0x3b4443);
    }
    for k in [-4., -1., 1., 4.] {
        s.rod(ring(10.6, k, -0.6), ring(10.6, k, 4.2), 0.13, WHITE);
    }
    s.band(0., cv + 8.3, 3., 6., 0.12, 0.6, 0x2357a5);
    for u in [-3.4, 0., 3.4] {
        s.box_(Mat::STEEL, u, cv + 6.6, 13.2, 0.08, 0.08, 2., 0x7e8486);
    }
    s.sign(labels.exterior, 0., cv + 6.75, 14., 9., 1.8);
}
const GOLD: u32 = 0xc79a3c;
/// Baegyang-ri: golden hoops over the viaduct and a white rigging cone,
/// on the side of the Bukhan River.
fn baegyangri(s: &Site, labels: &Signs) {
    let frame = 0xe0ddd2;
    let deck = 9.8;
    // Ground floor arcade, a glazed storey and the long white parapet.
    for u in js::through(-60., 60., 7.5) {
        s.box_(Mat::BASE, u, -0.6, 1.2, 1.1, 3.4, 4.4, 0xb9b7ae);
    }
    s.box_(Mat::BASE, 0., -0.6, 3.7, 128., 5., 0.7, 0xc7c5bc);
    s.box_(Mat::PAINT, 0., 1.96, 3.5, 126., 0.1, 0.45, GOLD);
    s.box_(Mat::PAINT, 0., -0.8, 5.1, 124., 4.4, 2.2, 0x46545a);
    for u in js::through(-62., 62., 6.2) {
        s.box_(Mat::BASE, u, 1.44, 5.1, 0.22, 0.12, 2.2, WHITE);
    }
    s.box_(Mat::BASE, 0., -0.4, (6.2 + deck) / 2., 136., 4.8, deck - 6.2, WHITE);
    joints(s, 0., 2.02, 136., 6.4, deck, 1.1);
    for o in [-1., 1.] {
        for v in [2., -2.8] {
            s.quad(WHITE, &[[o * 68., v, 6.2], [o * 78., v, 8.6], [o * 78., v, deck], [o * 68., v, deck]]);
        }
        s.quad(0xc7c5bc, &[[o * 68., -2.8, 6.2], [o * 78., -2.8, 8.6], [o * 78., 2., 8.6], [o * 68., 2., 6.2]]);
    }
    s.box_(Mat::GLASS, 0., 1.7, deck + 0.85, 136., 0.04, 1.5, 0x8fc0b4);
    for u in js::through(-66., 66., 6.) {
        s.box_(Mat::STEEL, u, 1.7, deck + 0.8, 0.08, 0.08, 1.6, 0xcfd4d2);
    }
    // Trussed arches in the long direction.
    let n = 8.;
    for o in [-1., 1.] {
        for from in [13., 43.] {
            let arc = |k: f64, low: f64| [o * (from + 29. * k / n), 0.9, deck + 2.4 + (5.4 - low) * js::sin(PI * k / n)];
            for k in js::range(0., n) {
                s.rod(arc(k, 0.), arc(k + 1., 0.), 0.13, frame);
                s.rod(arc(k, 1.1), arc(k + 1., 1.1), 0.1, frame);
                s.rod(arc(k, if k % 2. != 0. { 0. } else { 1.1 }), arc(k + 1., if k % 2. != 0. { 1.1 } else { 0. }), 0.06, frame);
            }
            for u in [from, from + 29.] {
                s.box_(Mat::BASE, o * u, 0.9, deck + 1.2, 0.4, 0.4, 2.6, frame);
            }
            // Mast with stays above each springing.
            if from == 13. {
                continue;
            }
            for u in [from, from + 17.] {
                s.rod([o * u, 0.9, deck + 2.], [o * u, 0.9, deck + 14.], 0.16, frame);
                for w in [-10., 10.] {
                    s.rod([o * u, 0.9, deck + 14.], [o * (u + w), 0.9, deck + 5.4], 0.045, frame);
                }
            }
        }
    }
    // Two hoops spring from the river bank and pass high over both tracks.
    let hoop = |t: f64, r: f64| [-14.4 + (18.4 - r) * js::cos(t), 0.4 + (22.6 - r) * js::sin(t)];
    let m = 18.;
    for o in [-1., 1.] {
        for i in js::range(0., m) {
            let t = PI * i / m;
            let w = PI * (i + 1.) / m;
            let [v, y] = hoop(t, 0.);
            let [x, h] = hoop(w, 0.);
            let [vv, yy] = hoop(t, 0.7);
            let [xx, hh] = hoop(w, 0.7);
            let wide = |y: f64| 9.3 + 2.6 * js::pow(js::max(0., 1. - y / 12.), 2.);
            let a = 3.1;
            let p = wide(y);
            let q = wide(h);
            let shade = if i % 2. != 0. { GOLD } else { 0xcfa44a };
            s.quad(shade, &[[o * a, v, y], [o * p, v, y], [o * q, x, h], [o * a, x, h]]);
            s.quad(0xa88234, &[[o * a, vv, yy], [o * p, vv, yy], [o * q, xx, hh], [o * a, xx, hh]]);
            s.quad(0xa88234, &[[o * a, v, y], [o * a, vv, yy], [o * a, xx, hh], [o * a, x, h]]);
            s.quad(0xa88234, &[[o * p, v, y], [o * p, vv, yy], [o * q, xx, hh], [o * q, x, h]]);
            // Glazing with green steel in the inner half of the river leg.
            if y > 13.5 || i > m / 2. || i == 0. {
                continue;
            }
            s.quad(0x71958c, &[[o * 3.5, v + 0.08, y], [o * 6.3, v + 0.08, y], [o * 6.3, x + 0.08, h], [o * 3.5, x + 0.08, h]]);
            for u in [3.5, 4.9, 6.3] {
                s.rod([o * u, v + 0.12, y], [o * u, x + 0.12, h], 0.07, 0x3f6a5c);
            }
            s.rod([o * 3.5, v + 0.12, y], [o * 6.3, v + 0.12, y], 0.06, 0x3f6a5c);
        }
    }
    for i in js::range_to(5., 13.) {
        let [v, y] = hoop(PI * i / m, 0.3);
        s.rod([-3.1, v, y], [3.1, v, y], 0.12, frame);
    }
    // Rigging cone: ridges from the apex with level slats between them.
    let apex = [0., -6., deck + 22.];
    let ends = [-27., -13., 0., 13., 27.].map(|u| [u, 1.2, deck + 11. - js::abs(u) * 0.16]);
    for &e in &ends {
        s.rod(apex, e, 0.12, frame);
    }
    for j in js::range_to(3., 8.) {
        for i in js::range(1., ends.len() as f64) {
            let k = j / 8.;
            let p = |e: [f64; 3]| [apex[0] + (e[0] - apex[0]) * k, apex[1] + (e[1] - apex[1]) * k, apex[2] + (e[2] - apex[2]) * k];
            s.rod(p(ends[(i - 1.) as usize]), p(ends[i as usize]), 0.06, frame);
        }
    }
    for &[u, _, y] in &ends {
        if u != 0. {
            s.rod([u, 1.2, deck], [u, 1.2, y], 0.13, frame);
        }
    }
    s.sign(labels.exterior, 0., 2.6, 13.4, 8., 1.6);
}
