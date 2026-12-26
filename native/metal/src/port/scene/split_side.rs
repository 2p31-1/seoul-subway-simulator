//! `src/scene/split-side.ts`.
use super::open_station::Apron;
use super::way::gap_at;
use crate::course::{Course, Platform};

// Hankuk University of Foreign Studies began as one island. Platform 1 was
// added outside the road for Sinimun, and that face of the island was closed
// with a railing (#26741, #18611, #790). Trains for Hoegi still use the other
// face (#4482). OSM draws the two roads 8.5 m apart along the platforms.
pub struct Split {
    /// Between the two roads along the platforms.
    pub pitch: f64,
    /// Width of the outer platform.
    outer: f64,
    /// The roads at the other faces of two islands: outside of the outer platform, and
    /// between the two roads. Metres from the road beside the outer platform.
    others: Option<[f64; 2]>,
    /// Both platforms lie on the left of the road for Yongmun and of the road back, as
    /// far apart as the map has them. Width.
    lefts: Option<f64>,
    /// Both platforms lie outside the two roads: the widths of that of the trains out and
    /// of that of the trains back.
    outsides: Option<[f64; 2]>,
    /// Both platforms lie between the two roads, each beside its own and with room behind
    /// it for roads in the middle. Width.
    inner: Option<f64>,
}
const HUFS: Split = Split { pitch: 8.5, outer: 5.8, others: None, lefts: None, outsides: None, inner: None };
/// Chuncheon has two islands and four roads. Trains arrive at platform 4 and leave from 2
/// (station guide and OSM 942194594, 942194597). The roads of 5 and 3 lie at -15.0 and
/// +4.4 m and that of 2 at +17.9 m beside the stop (OSM). They close up by up to 1.4 m
/// at the ends, where the platforms here stay straight. Widths follow from the roads.
const CHUNCHEON: Split = Split { pitch: 17.9, outer: 0., others: Some(CHUNCHEON_ROADS), lefts: None, outsides: None, inner: None };
pub const CHUNCHEON_ROADS: [f64; 2] = [-14.8, 4.4];
/// Yangpyeong: islands of 1 and 2, and of 7 and 8 (OSM 623678616 and 623678608). Trains stand at
/// 7: the doors there name Obin on the left (222829407923-33), and railings with blue glass close
/// the face of 8 (-38, -41). Before the doors were built the railings stood at 7
/// (K135_Yangpyeong_05). That the trains for Yongmun use 2, and that 1 is closed, is an estimate
/// from -24, which has a train beside platform 3. The width follows from the roads.
const YANGPYEONG: Split = Split { pitch: 23.7, outer: 0., others: None, lefts: None, outsides: Some([7.7, 7.7]), inner: None };
/// Yongmun: islands of 1 and 2, and of 5 and 6 with doors at both faces (OSM 623678719 and
/// 623678713, 221319492809-20). No photograph shows the first, which is modelled like the other.
const YONGMUN: Split = Split { pitch: 35.6, outer: 0., others: None, lefts: Some(6.4), outsides: None, inner: None };
/// Mangu: a platform with a wall behind it for the trains back, the through road next to theirs,
/// and an island for the trains out (19369, 223068889598-19). Its other face, on the road of the
/// yard (OSM 404546097), has railings and no doors (26728). The width of the island follows from
/// the roads, 11 to 13 m apart along the platform. That of the other is an estimate.
const MANGU: Split = Split { pitch: 8.26, outer: 0., others: None, lefts: None, outsides: Some([7.5, 5.8]), inner: None };
/// Dongtan: the raised part of each platform, up to the row of gates and columns. What lies
/// beyond it is in stations/dongtan.rs. The width is an estimate from the pictures there.
pub const DONGTAN_DECK: f64 = 4.3;
/// The pitch is the distance on the map: 3.86 m between the high-speed roads and 13.7 m beside each.
const DONGTAN: Split = Split { pitch: 31.26, outer: 0., others: None, lefts: None, outsides: None, inner: Some(DONGTAN_DECK) };
pub fn split_side(line: &str, code: &str) -> Option<&'static Split> {
    if code == "P140" && line.starts_with("Kf") {
        return Some(&CHUNCHEON);
    }
    match (line, code) {
        ("Kc", "K121") => return Some(&MANGU),
        ("Kc", "K135") => return Some(&YANGPYEONG),
        ("Kc", "K137") => return Some(&YONGMUN),
        ("KoS", "X111") => return Some(&DONGTAN),
        _ => (),
    }
    (code == "122" && line.starts_with("K1")).then_some(&HUFS)
}
pub fn split_aprons(c: &Course, st: &Platform) -> Option<Vec<Apron>> {
    let plan = split_side(&c.line.code, &st.stop.code).filter(|_| !st.absent)?;
    let (e, gap) = (st.edge, plan.pitch);
    if let Some(width) = plan.inner {
        // The same from either road.
        let gap = gap_at(c, st.d);
        return Some(vec![Apron { left: e, right: e + width, fence: 1. }, Apron { left: gap - e - width, right: gap - e, fence: -1. }]);
    }
    if let Some([mut own, mut far]) = plan.outsides {
        let gap = gap_at(c, st.d);
        if c.dir < 0. {
            (own, far) = (far, own);
        }
        let mut rows = vec![Apron { left: -e - own, right: -e, fence: -1. }, Apron { left: gap + e, right: gap + e + far, fence: 1. }];
        if let Some([x, _]) = idle_face(c, st) {
            rows[usize::from(x > 0.)].fence = 0.;
        }
        return Some(rows);
    }
    if let Some(width) = plan.lefts {
        let gap = gap_at(c, st.d);
        let [own, back] = [-e, gap - e].map(|right| [right - width, right]);
        // From the road back the same two islands lie the other way round.
        let rows = if st.side > 0. { [back, own].map(|[l, r]| [gap - r, gap - l]) } else { [own, back] };
        return Some(rows.map(|[left, right]| Apron { left, right, fence: 0. }).to_vec());
    }
    if let Some([beyond, between]) = plan.others {
        let [outer, inner] = [[beyond + e, -e], [between + e, gap - e]];
        // From the opposite road the same two islands lie the other way round.
        let [p, q] = if st.side > 0. { [inner, outer].map(|[l, r]| [gap - r, gap - l]) } else { [outer, inner] };
        return Some([p, q].map(|[left, right]| Apron { left, right, fence: 0. }).to_vec());
    }
    Some(if st.side > 0. {
        vec![Apron { left: e, right: gap - e, fence: 1. }, Apron { left: gap + e, right: gap + e + plan.outer, fence: 1. }]
    } else {
        vec![Apron { left: -e - plan.outer, right: -e, fence: -1. }, Apron { left: e, right: gap - e, fence: -1. }]
    })
}
/// The outer face of the island of Mangu, where no train of the line stands: its place and the
/// way to the platform from there.
pub fn idle_face(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    if (&*c.line.code, &*st.stop.code) != ("Kc", "K121") || st.absent {
        return None;
    }
    let out = st.edge + MANGU.outsides?[0];
    Some(if c.dir > 0. { [-out, 1.] } else { [gap_at(c, st.d) + out, -1.] })
}
/// Whether the trains of both ways have their platform on the same side of the map, so that
/// the island of the trains back lies before their road and not beyond it.
pub fn same_side(c: &Course, st: &Platform) -> bool {
    split_side(&c.line.code, &st.stop.code).is_some_and(|plan| !st.absent && plan.outsides.is_none() && plan.inner.is_none())
}
/// The closed face of the island, not the outer edge of the other platform.
pub fn closed_face(line: &str, code: &str, x: f64) -> bool {
    split_side(line, code).is_some_and(|plan| x > 0. && x < plan.pitch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::way::{far_siding_at, siding_at};
    use crate::seoul::network::{Database, departure_of};

    /// 망우의 하행은 섬의 본선 쪽 면에, 상행은 벽을 등진 승강장의 대피선에 선다. 상행 본선은 그 사이를 곧게 지난다.
    #[test]
    fn one_road_runs_through_mangu() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Kc");
        for dir in [1., -1.] {
            let c = Course::new(&plan.line, dir, &tracks);
            let s = c.stations.iter().find(|s| &*s.stop.code == "K121").unwrap();
            let gap = gap_at(&c, s.d);
            let through = if dir > 0. { gap - far_siding_at(&c, s.d) } else { siding_at(&c, s.d) };
            assert!((through - 4.15).abs() < 0.02 && (gap - 8.26).abs() < 0.05, "{dir}: {through} {gap}");
            assert!((if dir > 0. { siding_at(&c, s.d) } else { far_siding_at(&c, s.d) - gap }).abs() < 0.01, "{dir}");
            assert_eq!(s.side, -1.);
            let rows = split_aprons(&c, s).unwrap();
            let [own, far] = [&rows[0], &rows[1]].map(|p| (p.right - p.left, p.fence));
            assert_eq!(own.1 == 0., dir > 0.);
            assert_eq!(far.1 == 0., dir < 0.);
            assert!((own.0 - if dir > 0. { 7.5 } else { 5.8 }).abs() < 1e-9);
            let [x, _] = idle_face(&c, s).unwrap();
            assert!(rows.iter().any(|p| p.fence == 0. && (p.left == x || p.right == x)));
        }
    }
}
