//! Where the sky shows between the roofs of a station, for the rain and the snow. Canopies
//! cover the platforms and leave the tracks open, sheds cover both, and the buildings over
//! the tracks close what the canopies leave.
use super::ansan_line::station_key;
use super::bridge_hall::deck_reach;
use super::canopies::canopy_edges;
use super::crossings::has_crossing;
use super::gyeonggang_canopy::gull_roof;
use super::gyeongin::roof_ends;
use super::gyeongin_halls::{gyeongin_form, oryu_deck};
use super::sindun::sindun;
use super::suin_hall::{suin_hall, suin_slab};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::WEB_LOOK;
use crate::scene::guro_yard::guro_station;
use crate::scene::gwangmyeong::gwangmyeong_layout;
use crate::scene::gyeonggang::vault_length;
use crate::scene::open_station::Apron;
use crate::scene::other_lines::partners;
use crate::scene::platform_access::{below_concourse, level_gates};
use crate::scene::turnout::{platform_access, platform_end};
use crate::scene::way::gap_at;
use crate::seoul::trunk::Home;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

type Span = [f64; 2];
/// Beyond the outermost canopies, as far as anything of a station lies.
const FAR: f64 = 60.;
/// Stations with other roofs, part of them over the tracks, which `sheets` does not know.
const OTHERS: [&str; 9] = ["135", "142", "161", "728", "K110", "P313", "K336", "K337", "K338"];

/// The roofs as a train sees them, along its track and to its right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roofs {
    /// Both ends, and how far they reach to either side.
    pub shelter: [f64; 3],
    /// Up to four strips of sky from side to side, then from end to end up to two
    /// buildings which cover them. Pairs of equal numbers are none.
    pub sky: [[f64; 4]; 3],
}
impl Roofs {
    /// Whether it rains on the track of the train itself.
    pub fn wet_track(&self) -> bool {
        self.sky[..2].iter().flat_map(|s| [[s[0], s[1]], [s[2], s[3]]]).any(|[l, r]| l < 0. && r > 0.)
    }
}
/// By the index of the station on the course of the train.
#[derive(Default)]
struct Kept(RwLock<HashMap<usize, Roofs>>);

/// The roofs from `d`. Asked in every frame, so `keep` has worked them out before.
pub fn roofs(c: &Course, st: &Platform, d: f64) -> Roofs {
    let kept = if WEB_LOOK { None } else { c.memo.peek(Kept::default).0.read().unwrap().get(&st.index).copied() };
    let Roofs { shelter: [from, to, wide], mut sky } = kept.unwrap_or_else(|| {
        let [from, to] = roof_ends(c, st);
        Roofs { shelter: [from, to, js::max(8., st.width.unwrap_or(7.) + 3.)], sky: [[0.; 4]; 3] }
    });
    for i in [0, 2] {
        if sky[2][i] < sky[2][i + 1] {
            sky[2][i] -= d;
            sky[2][i + 1] -= d;
        }
    }
    Roofs { shelter: [from - d, to - d, wide], sky }
}

/// Once, when the model of a station has been built. `st` and the platforms are those of
/// the model, which may be on the course `home` of another train. `sign` is the side of
/// its track where the distances of the platforms count up.
pub fn keep(train: &Arc<Course>, stop: &Platform, home: Option<&Home>, st: &Platform, aprons: &[Apron], sign: f64) {
    if WEB_LOOK || !train.line.code.starts_with('K') || !(st.outside || &*st.stop.code == "P144-1") {
        return;
    }
    let own = Home::own(train);
    let home = home.unwrap_or(&own);
    let c = &*home.course;
    let along = |[a, z]: Span| home.back(a, z);
    let across = |[l, r]: Span| {
        let [l, r] = [l, r].map(|x| home.beside(train, stop.d, x * sign));
        [js::min(l, r), js::max(l, r)]
    };
    let [from, to] = along(ends(c, st));
    // The platform across the tracks lies under these roofs as well.
    let mut wide = js::max(8., stop.width.unwrap_or(7.) + 3.);
    for p in aprons.iter().filter(|_| !OTHERS.contains(&&*st.stop.code)) {
        let [l, r] = across([p.left, p.right]);
        wide = js::max(wide, js::max(-l, r) + 0.8);
    }
    let mut sky = [[0.; 4]; 3];
    let sheets: Option<Vec<Span>> = aprons.iter().map(|p| sheets(c, st, p)).collect();
    if let Some(mut sheets) = sheets.filter(|sheets| !sheets.is_empty()) {
        js::sort_by(&mut sheets, |p, q| p[0] - q[0]);
        let mut strips: Vec<Span> = sheets.windows(2).map(|w| [w[0][1], w[1][0]]).collect();
        // Platforms of another line may lie beside these.
        if partners(c, &st.stop.name).is_empty() {
            strips.push([-FAR, sheets[0][0]]);
            strips.push([sheets[sheets.len() - 1][1], FAR]);
        }
        strips.retain(|[l, r]| r - l > 0.5);
        for (i, strip) in strips.into_iter().take(4).enumerate() {
            sky[i / 2][i % 2 * 2..][..2].copy_from_slice(&across(strip));
        }
        for (i, hall) in halls(c, st).into_iter().take(2).enumerate() {
            sky[2][i * 2..][..2].copy_from_slice(&along(hall));
        }
    }
    let roofs = Roofs { shelter: [from, to, wide], sky };
    train.memo.peek(Kept::default).0.write().unwrap().insert(stop.index, roofs);
}

/// Between two places counted from the station towards the end of the line.
fn span(c: &Course, st: &Platform, p: f64, q: f64) -> Span {
    let [p, q] = [p, q].map(|t| st.d + c.dir * t);
    [js::min(p, q), js::max(p, q)]
}
/// Roofs that are longer or shorter than their platforms.
fn ends(c: &Course, st: &Platform) -> Span {
    let line = &*c.line.code;
    let code = &*st.stop.code;
    let at = |p: f64, q: f64| span(c, st, p, q);
    match code {
        "140" if line.starts_with("K1") => at(-105., 105.),
        "141" if line.starts_with("K1") => {
            let mid = guro_station(c).unwrap_or(st.d) - st.d;
            at(mid * c.dir - 101.5, mid * c.dir + 107.5)
        }
        _ if &*st.stop.name == "금정" => at(-105., 105.),
        // The glass front of the hall. Beyond it only the platforms have roofs.
        "P144-1" => {
            let mid = gwangmyeong_layout(st.d, c.dir).center;
            [mid - 153.5, mid + 153.5]
        }
        "K115" => at(-141., 92.),
        // The deck of the shopping centre.
        "K116" => at(-131., 153.),
        "I111" => {
            let [a, z] = [-1., 1.].map(|side| platform_end(c, st, side));
            [js::max(a + 0.5, st.d - 57.), js::min(z - 0.5, st.d + 57.)]
        }
        _ => roof_ends(c, st),
    }
}
/// Both edges of the roof over one platform, where the tracks beside it have none.
fn sheets(c: &Course, st: &Platform, &Apron { left, right, .. }: &Apron) -> Option<Span> {
    let past = |by: f64| Some([left - by, right + by]);
    let mid = (left + right) / 2.;
    let line = &*c.line.code;
    if &*st.stop.name == "금정" {
        return Some([mid - 3.87, mid + 3.87]);
    }
    if line.starts_with("K1") {
        match &*st.stop.code {
            "136" => return past(0.34),
            "140" => return past(0.21),
            "141" => return past(0.32),
            _ => {}
        }
    }
    if let Some(form) = gyeongin_form(c, st) {
        return if form.covers() { None } else { past(0.42) };
    }
    if let Some(edges) = canopy_edges(c, st, left, right) {
        return Some(edges);
    }
    if gull_roof(c, st).is_some() {
        return past(0.12);
    }
    // Two slopes from the outer walls that stop short of each other.
    let slopes = |slit: f64| {
        let axis = gap_at(c, st.d) / 2.;
        Some(if mid < axis { [left - 0.1, axis - slit] } else { [axis + slit, right + 0.1] })
    };
    match station_key(line, &st.stop.code) {
        ("Kc", "K113") => slopes(1.9),
        ("K4", "445") => slopes(1.6),
        ("K9", "901") => Some([mid - 4.84, mid + 4.84]),
        ("Ka", "I111") => past(0.1),
        ("Ki", "S11" | "S12") => past(0.35),
        // Open over the outer roads only (30131).
        ("Kd", "K262") => {
            let axis = gap_at(c, st.d) / 2.;
            Some(if mid < axis { [left - 0.4, axis] } else { [axis, right + 0.4] })
        }
        ("Kd", "K264") => past(0.86),
        ("Kc", "K111" | "K112") | ("Kh", "K412" | "K413") => past(0.61),
        ("K2" | "K2S", "211-1" | "211-2")
        | ("K3", "319")
        | ("K4", "446" | "447" | "449" | "453" | "454" | "456")
        | ("Kd", "K259")
        | ("Kf" | "KfG", "P129") => past(0.34),
        _ => None,
    }
}
/// What stands over the tracks between the ends of the platforms.
fn halls(c: &Course, st: &Platform) -> Vec<Span> {
    let at = |p: f64, q: f64| span(c, st, p, q);
    let access = platform_access(c, st);
    // The plain building over the stairs, 14.2 m long (`overpass`).
    let bridge = |d: f64| vec![[d - 2.1, d + 12.1]];
    if let Some(form) = gyeongin_form(c, st) {
        let mut out: Vec<Span> = [&form.hall, &form.second].into_iter().flatten().map(|hall| at(hall.from, hall.to)).collect();
        if &*st.stop.code == "144" {
            out.push(at(oryu_deck::FROM, oryu_deck::TO));
        }
        return if form.hall.is_none() && !below_concourse(st) { bridge(st.d) } else { out };
    }
    let vault = vault_length(&st.stop.name);
    if vault > 0. {
        return vec![[st.d - vault, st.d + vault]];
    }
    if sindun(c, st) {
        return vec![at(4., 34.)];
    }
    if let Some([from, to]) = deck_reach(c, st) {
        return vec![[access + from, access + to]];
    }
    if has_crossing(&c.line.code, &st.stop.code) {
        return vec![[access - 9.85, access + 9.85]];
    }
    if suin_hall(c, st) {
        let under: Vec<f64> = js::through(st.d - 75., st.d + 75., 0.5).into_iter().filter(|&d| suin_slab(c, st, d) > 0.).collect();
        return under.first().zip(under.last()).map(|(&a, &z)| vec![[a, z]]).unwrap_or_default();
    }
    if &*st.stop.code == "I111" {
        return vec![[st.d - 17.6, st.d + 17.6]];
    }
    // Buildings of their own, as their files draw them.
    match &*st.stop.code {
        _ if &*st.stop.name == "금정" => return vec![at(-63.6, -58.4), at(58., 82.)],
        "901" => return vec![at(-129., -33.)],
        "K112" => return vec![at(109., 127.)],
        // Sindap has a footbridge 3.6 m wide.
        "211-2" => return vec![[st.d + 6.6, st.d + 10.2]],
        "140" => return vec![at(-35., 16.)],
        // The bridge between the platforms. The hall is beyond the roofs.
        "141" => {
            let mid = (guro_station(c).unwrap_or(st.d) - st.d) * c.dir;
            return vec![at(mid - 24.7, mid - 18.5)];
        }
        // The hall of Noryangjin is beyond the platforms.
        "136" => return vec![],
        _ => {}
    }
    if below_concourse(st) || level_gates(c, st) { vec![] } else { bridge(access) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure};

    /// Rain or snow at a place beside the track, as the shaders tell it.
    fn open(r: &Roofs, along: f64, lateral: f64) -> bool {
        let within = |x: f64, s: &[f64]| x > s[0] && x < s[1];
        let [from, to, wide] = r.shelter;
        let strip = r.sky[..2].iter().flat_map(|s| s.chunks(2)).any(|s| within(lateral, s));
        let hall = r.sky[2].chunks(2).any(|s| within(along, s));
        along < from || along > to || lateral.abs() > wide || strip && !hall
    }

    /// The deck over Wangsimni is longer than the platforms, the clear roof of Gaehwa
    /// shorter than its own.
    #[test]
    fn roofs_end_where_the_stations_draw_them() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (line, code, back, on) in [("Kc", "K116", Some(-131_f64), 153_f64), ("K9", "901", None, 65_f64)] {
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                let apron = Apron { left: 2_f64, right: 12_f64, fence: 0_f64 };
                keep(&c, st, None, st, &[apron], c.layout_sign(st.d));
                let [from, to, _] = roofs(&c, st, st.d).shelter;
                let [behind, ahead] = if dir > 0. { [from, to] } else { [-to, -from] };
                let (back, on) = if WEB_LOOK { (Some(-st.half), st.half) } else { (back, on) };
                assert!((ahead - on).abs() < 1e-6_f64, "{line} {dir:+} {code}: {ahead}");
                assert!(back.is_none_or(|back| (behind - back).abs() < 1e-6_f64), "{line} {dir:+} {code}: {behind}");
            }
        }
    }

    /// Asin (#4530) and Seokgye have canopies with the sky over the tracks, Hannam
    /// (#4750) and Surisan (#556) a slit between two slopes, Yangju one shed.
    /// The web shelters everything along the train.
    #[test]
    fn rain_falls_on_the_tracks_between_the_canopies() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        // Whether it rains on the own track, and between both tracks.
        for (line, code, own, between) in [
            ("Kc", "K133", Some(true), true),
            ("K1", "120", Some(true), true),
            ("Kc", "K113", None, true),
            ("K4", "445", Some(false), true),
            ("K1", "107", Some(false), false),
        ] {
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                // One platform on either side of the pair of tracks.
                let (gap, e) = (gap_at(&c, st.d), st.edge);
                let aprons = [
                    Apron { left: -e - 5_f64, right: -e, fence: -1_f64 },
                    Apron { left: gap + e, right: gap + e + 5_f64, fence: 1_f64 },
                ];
                let sign = c.layout_sign(st.d);
                keep(&c, st, None, st, &aprons, sign);
                let d = st.d - 90_f64;
                let r = roofs(&c, st, d);
                let name = format!("{line} {dir:+} {code}: {r:?}");
                if WEB_LOOK {
                    assert_eq!(r.sky, [[0_f64; 4]; 3], "{name}");
                    assert_eq!(r.shelter[..2], [st.d - st.half - d, st.d + st.half - d], "{name}");
                    continue;
                }
                // Outside every building over the tracks and under the sheets.
                let [from, to, _] = r.shelter;
                let halls: Vec<_> = r.sky[2].chunks(2).filter(|s| s[1] > s[0]).collect();
                let clear = |t: &f64| halls.iter().all(|s| *t < s[0] - 1_f64 || *t > s[1] + 1_f64);
                let t = js::upto(from + 3_f64, to - 3_f64, 2_f64).into_iter().find(clear).unwrap();
                assert!(own.is_none_or(|own| r.wet_track() == own && open(&r, t, 0_f64) == own), "{name}");
                assert_eq!(open(&r, t, sign * gap / 2_f64), between, "{name}");
                for p in &aprons {
                    assert!(!open(&r, t, sign * (p.left + p.right) / 2_f64), "{name}");
                }
                assert!(open(&r, to + 1_f64, 0_f64), "{name}");
                for s in halls {
                    assert!(!open(&r, js::max(from, js::min(to, (s[0] + s[1]) / 2_f64)), sign * gap / 2_f64), "{name}");
                }
            }
        }
    }
}
