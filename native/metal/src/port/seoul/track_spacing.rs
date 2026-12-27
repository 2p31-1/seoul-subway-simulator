//! src/seoul/track-spacing.ts
use crate::course::{Course, Track};
use crate::js;
use crate::lines::{clamp, mix, smoothstep};

type Point = [f64; 2];
// First junction of the Mangwoo crossover (OSM 404546101), measured
// eastwards along both tracks from Jungnang's projected station centre.
pub const JUNGNANG_FORK: f64 = 465.;
/// From the stop at Sindorim to where the Sinjeong branch becomes double. Trains of both
/// directions use the road from platform 3 (OSM 1212976943) up to the crossovers 910 to
/// 945 m out, just before Dorimcheon; the road beside it, 1212976942, is that of the depot.
/// Seen from the window (cIHAxcepC0s 18 to 72 s), the wall is right beside the train for as
/// long. The map turns too sharply there for a train, so the roads part a little earlier
/// and are at their full width where the platforms begin. That length is an estimate.
const SINJEONG_FORK: f64 = 856.;
const SINJEONG_THROAT: f64 = 84.;
/// Over what length the two roads part beyond either end of a single road.
const THROAT: f64 = 122.;
pub fn throat(c: &Course, [a, z]: [f64; 2]) -> f64 {
    let sindorim = |s: &crate::course::Platform| s.stop.name == "신도림" && (a..=z).contains(&s.d);
    if c.line.code == "K2D" && c.stations.iter().any(sindorim) { SINJEONG_THROAT } else { THROAT }
}
/// Yeokchon to Gusan on Line 6, one track served in one direction.
pub fn loop_station(code: &str) -> bool {
    matches!(code, "611" | "612" | "613" | "614" | "615")
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunningSection {
    pub metres: f64,
    /// Distances along this direction's track where the loop rails meet.
    pub single: Option<[f64; 2]>,
}

// Median distance to the return alignment away from station throats. Ignore
// long bridges, passing loops and fan-outs when inferring a typical track pair.
// Both route directions get the same median even if node density differs.
fn sample(path: &[Point], opposite: &[Point]) -> Vec<f64> {
    let mut length = 0.;
    let ds: Vec<f64> = path
        .iter()
        .enumerate()
        .map(|(i, [x, z])| {
            if i > 0 {
                length += js::hypot(&[x - path[i - 1][0], z - path[i - 1][1]]);
            }
            length
        })
        .collect();
    let mut separations = vec![];
    let mut index = 1;
    for j in 0..15 {
        let d = length * (0.22 + 0.04 * j as f64);
        while index < ds.len() - 1 && ds[index] < d {
            index += 1;
        }
        let t = (d - ds[index - 1]) / js::or(ds[index] - ds[index - 1], 1.);
        let x = mix(path[index - 1][0], path[index][0], t);
        let z = mix(path[index - 1][1], path[index][1], t);
        let mut best = f64::INFINITY;
        for n in 1..opposite.len() {
            let [a, b] = opposite[n - 1];
            let (dx, dz) = (opposite[n][0] - a, opposite[n][1] - b);
            let u = clamp(((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.), 0., 1.);
            best = js::min(best, js::pow(x - a - u * dx, 2.) + js::pow(z - b - u * dz, 2.));
        }
        separations.push(best.sqrt());
    }
    separations
}

// Lengths of the approach including the platforms. OSM alignment merges and
// the northbound KORAIL cab ride constrain these approximate turnout locations.
fn loop_length(name: &str) -> f64 {
    match name {
        "연천" => 375.,
        "전곡" => 339.,
        "청산" => 360.,
        "소요산" => 326.,
        "동두천" => 555.,
        "문산" => 445.,
        "임진강" => 290.,
        "도라산" => 304.,
        _ => 0.,
    }
}
// Uncheon has no loop: photographs show one road at one platform (#29543,
// #31404), so the single road runs on from Munsan to Imjingang.
const THROUGH: &str = "운천";
const PAIRS: [(&str, &str); 7] = [
    ("연천", "전곡"),
    ("전곡", "청산"),
    ("청산", "소요산"),
    ("소요산", "동두천"),
    ("문산", "운천"),
    ("운천", "임진강"),
    ("임진강", "도라산"),
];

// On the four-track Gyeongin line the two mapped local roads straddle
// the express pair. gapAt adds the two 4.15 m offsets in sidingAt, so
// only the residual centre gap belongs here. Reject station fan-outs
// unless at least half the samples support a normal adjacent pair.
fn outer_road(s: &crate::course::TrackStop) -> bool {
    s.parallel && matches!(s.siding.as_deref(), Some("outer" | "through"))
}
fn adjacent(x: f64) -> bool {
    (3.7..=5.4).contains(&x)
}

pub fn fit_sections(line: &crate::lines::Line, f: &[Vec<Point>], r: &[Vec<Point>], tracks: &mut [Track; 2]) {
    let (shared, stops, line) = (line.shared, &line.stops, line.code.as_str());
    let jangam = line == "K7" && stops.first().is_some_and(|s| s.name == "장암");
    let sinnae = line == "K6" && stops.last().is_some_and(|s| s.name == "신내");
    let on = shared;
    let kkachisan = on && line == "K2D" && stops.last().is_some_and(|s| s.name == "까치산");
    if jangam || sinnae || kkachisan {
        // Both directions use one road at Jangam, OSM way 321131946 and the
        // piece laid in 2026 (map/jangam.rs). The common vertices end at the turnout into 455642404 / 554737600. Sinnae is
        // the other end of Line 6, with one road at its platform. Extend
        // the single road past the drawable terminal margin to avoid a
        // second switch behind the stop. Other sections stay paired.
        // The Sinjeong branch runs over one road from Sinjeongnegeori to its
        // one platform at Kkachisan (OSM 640451721).
        let reversed = |path: &[Point]| path.iter().rev().copied().collect::<Vec<_>>();
        let (out, back) =
            if jangam { (f[0].clone(), r.last().unwrap().clone()) } else { (reversed(f.last().unwrap()), reversed(&r[0])) };
        let mut shared = 0.;
        for i in 1..out.len().min(back.len()) {
            let [x, z] = out[i];
            let [u, v] = back[back.len() - 1 - i];
            if js::hypot(&[x - u, z - v]) > 0.1 {
                break;
            }
            shared += js::hypot(&[x - out[i - 1][0], z - out[i - 1][1]]);
        }
        if shared > 0. {
            for (i, t) in tracks.iter_mut().enumerate() {
                let last = (i > 0) == jangam;
                let d = if last { t.stops.last().unwrap().d } else { 0. };
                let mut sections = vec![RunningSection { metres: 3.86, single: None }; t.stops.len() - 1];
                let at = if last { sections.len() - 1 } else { 0 };
                sections[at].single = Some(if last { [d - shared, d + 700.] } else { [-700., shared] });
                if kkachisan {
                    // Platform 3 at Sindorim has one road almost as far as Dorimcheon.
                    let d = if last { 0. } else { t.stops.last().unwrap().d };
                    let at = sections.len() - 1 - at;
                    sections[at].single = Some(if last { [-700., SINJEONG_FORK] } else { [d - SINJEONG_FORK, d + 700.] });
                }
                t.sections = Some(sections);
            }
        }
        return;
    }
    if on && line == "Kj" {
        // One road at Balgok until the crossover to the road for Tapseok.
        for (i, t) in tracks.iter_mut().enumerate() {
            let mut sections = vec![RunningSection { metres: 3.86, single: None }; t.stops.len() - 1];
            let d = t.stops.last().unwrap().d;
            let at = if i > 0 { sections.len() - 1 } else { 0 };
            let end = super::map::BALGOK_FORK;
            sections[at].single = Some(if i > 0 { [d - end, d + 700.] } else { [-700., end] });
            t.sections = Some(sections);
        }
        return;
    }
    if !matches!(line.as_bytes(), [b'K', b'1' | b'c'..=b'f' | b'h' | b'i', ..]) {
        return;
    }
    let mut layout = [vec![RunningSection::default(); f.len()], vec![RunningSection::default(); f.len()]];
    for i in 0..f.len() {
        let j = f.len() - i - 1;
        let mut measured = sample(&f[i], &r[j]);
        measured.extend(sample(&r[j], &f[i]));
        js::sort_by(&mut measured, |a, b| a - b);
        let median = (measured[14] + measured[15]) / 2.;
        let (p, q) = (stops[i].name.as_str(), stops[i + 1].name.as_str());
        // Never infer single track from coincident paths alone. Some route
        // relations use the same OSM way for both directions of a double track.
        let shared = PAIRS.contains(&(p, q)) && median < 0.75;
        let local = line == "K1" && outer_road(&tracks[0].stops[i]) && outer_road(&tracks[0].stops[i + 1]);
        let offset = if local { 2. * 4.15 } else { 0. };
        let gap = median - offset;
        let supported =
            offset == 0. || measured.iter().filter(|x| adjacent(**x - offset)).count() as f64 >= measured.len() as f64 / 2.;
        let metres = if supported && adjacent(gap) { js::max(4., js::round(gap * 20.) / 20.) } else { 4.3 };
        for k in [0, 1] {
            let idx = if k > 0 { j } else { i };
            let st = &tracks[k].stops;
            let (a, b) = if k > 0 { (q, p) } else { (p, q) };
            // 한 지도에서는 두 끝을 OSM의 분기기에 맞춘다.
            let end = |name: &str, down: bool| super::map::l1::loop_end(name, down).filter(|_| on).unwrap_or_else(|| loop_length(name));
            let single = shared.then(|| [st[idx].d + end(a, k == 0), st[idx + 1].d - end(b, k > 0)]);
            layout[k][idx] = RunningSection { metres, single };
        }
    }
    if let Some(lone) = stops.iter().position(|s| s.name == THROUGH).filter(|i| (1..f.len()).contains(i)) {
        for (k, sections) in layout.iter_mut().enumerate() {
            // Both sections carry the whole road, from one loop to the next.
            let i = if k > 0 { f.len() - lone } else { lone };
            if let (Some([start, _]), Some([_, end])) = (sections[i - 1].single, sections[i].single) {
                sections[i - 1].single = Some([start, end]);
                sections[i].single = Some([start, end]);
            }
        }
    }
    if on && line == "Kc" && stops.last().is_some_and(|s| s.name == "지평") {
        // Both directions use platform road 4 up to the crossover short of it
        // (OSM 934654132).
        const CROSSOVER: f64 = 430.;
        let d = tracks[0].stops.last().unwrap().d;
        layout[0].last_mut().unwrap().single = Some([d - CROSSOVER, d + 700.]);
        layout[1][0].single = Some([-700., CROSSOVER]);
    }
    // Both directions share the road at the platform of Cheongnyangni as far as
    // the first turnout (OSM 1010188326 and 1568955443).
    let turnback = match line {
        _ if !on => None,
        "Kf" => Some(273.),
        "Kd" => Some(645.),
        _ => None,
    };
    if let Some(parting) = turnback.filter(|_| stops.first().is_some_and(|s| s.name == "청량리")) {
        let d = tracks[1].stops.last().unwrap().d;
        layout[0][0].single = Some([-700., parting]);
        layout[1].last_mut().unwrap().single = Some([d - parting, d + 700.]);
    }
    // The Seoul express has one road from the surface station of Seoul to the scissors (map/l1.rs).
    let bay = tracks[0].stops.iter().position(|s| on && line == "K1S" && stops[s.i].code == "133" && s.layout.as_deref() == Some("stacked"));
    if let Some(i) = bay.filter(|i| *i < f.len()) {
        let j = f.len() - i - 1;
        let parting = super::map::l1::seoul_parting(&f[i]);
        let (from, to) = (tracks[0].stops[i].d, tracks[1].stops[j + 1].d);
        layout[0][i].single = Some([from - 700., from + parting]);
        layout[1][j].single = Some([to - parting, to + 700.]);
    }
    if on && line == "K1G" && stops.first().is_some_and(|s| s.name == "영등포") {
        // The shuttle has one road at its one platform. The two part 690 m
        // south of it, where the mapped paths of both directions do.
        const PARTING: f64 = 690.;
        let d = tracks[1].stops.last().unwrap().d;
        layout[0][0].single = Some([-700., PARTING]);
        layout[1].last_mut().unwrap().single = Some([d - PARTING, d + 700.]);
    }
    if on && line == "KfG" && stops.first().is_some_and(|s| s.name == "광운대") {
        // 망우선은 단선이다. 상봉 앞의 분기기까지 두 방향이 한 선로를 쓴다.
        let road = |t: &Track, i: usize| (t.stops[i + 1].d - t.stops[i].d).abs() - super::map::east::MANGU_FORK;
        let last = f.len() - 1;
        let d = tracks[1].stops.last().unwrap().d;
        layout[0][0].single = Some([-700., road(&tracks[0], 0)]);
        layout[1][last].single = Some([d - road(&tracks[1], last), d + 700.]);
    }
    if on && line == "K1D" && stops.last().is_some_and(|s| s.code == "P157-1") {
        // Between the crossover and the island of Seodongtan there is one road (OSM 625380184).
        let [far, near] = super::map::l1::SEODONGTAN_LONE;
        let d = tracks[0].stops.last().unwrap().d;
        layout[0].last_mut().unwrap().single = Some([d - far, d - near]);
        layout[1][0].single = Some([near, far]);
    }
    let [a, b] = layout;
    tracks[0].sections = Some(a);
    tracks[1].sections = Some(b);
}

pub fn spacing(c: &Course, d: f64) -> f64 {
    let Some(sections) = &c.track.sections else { return 3.86 };
    let s = c.before(d);
    let Some(section) = sections.get(s.index) else { return 3.86 };
    let pair = section.single;
    if matches!(&*c.line.code, "K6" | "K7" | "Kj") || &*c.line.code == "K2D" && c.line.shared {
        return pair.map_or(section.metres, |p| section.metres * smoothstep(0., throat(c, p), js::max(p[0] - d, d - p[1])));
    }
    if let Some(p) = pair {
        return 4.3 * smoothstep(0., THROAT, js::max(p[0] - d, d - p[1]));
    }
    // Bring the tracks back to a common width on either side of a platform
    // instead of changing lateral position at a station-centre boundary.
    let next = &c.stations[s.index + 1];
    let distance = js::min(d - s.d - s.half, next.d - next.half - d);
    let typical = mix(4.3, section.metres, smoothstep(28., 198., distance));
    let Some(jungnang) = [s, next].into_iter().find(|p| p.stop.code == "K119") else { return typical };
    // OSM 405047359/361 are the two through roads. The return paths
    // sampled above include the platform loops and the Gyeongchun fork.
    let u = (d - jungnang.d) * c.dir;
    let main = mix(4.6, 4.3, smoothstep(105., 165., u.abs()));
    mix(main, typical, smoothstep(JUNGNANG_FORK, 620., u.abs()))
}
/// `margin` is 0 when the web leaves it out.
pub fn shared_route(c: &Course, d: f64, margin: f64) -> bool {
    // The reference course decides where the two roads are one.
    if let Some(lane) = &c.track.lane {
        return shared_route(&lane.course, lane.reference(d), margin);
    }
    let Some(sections) = &c.track.sections else { return false };
    let Some(section) = sections.get(c.before(d).index).and_then(|s| s.single) else { return false };
    d >= section[0] - margin && d <= section[1] + margin
}

/// The road from Sindorim is one for both directions up to the crossovers before Dorimcheon,
/// and there are two at their full width along the platforms.
#[test]
fn the_sinjeong_branch_is_double_from_dorimcheon_on() {
    use crate::scene::way::gap_at;
    use crate::seoul::network::{Database, departure, seoul_network};
    if !crate::seoul::map::on("K2D") {
        return println!("신정지선은 아직 한 지도로 옮기지 않음");
    }
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let line = seoul_network(&db).iter().find(|line| &*line.code == "K2D").expect("no such line").clone();
    let places = [1., -1.].map(|dir| {
        let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
        let (plan, tracks) = departure(&db, "K2D", start, dir, None, None);
        let c = Course::new(&plan.line, dir, &tracks);
        let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).expect("no such stop").clone();
        let (from, to) = (at("신도림"), at("도림천"));
        for out in [0., 200., 400., 600., 850.] {
            let gap: f64 = gap_at(&c, from.d + dir * out);
            assert!(gap.abs() < 0.01, "{dir:+} {out}: {gap}");
        }
        for along in [-1., 0., 1.] {
            let gap: f64 = gap_at(&c, to.d + along * to.half);
            assert!((gap.abs() - 3.86).abs() < 0.02, "{dir:+} 도림천 {along}: {gap}");
        }
        [100., 300., 500., 700., 850.].map(|out| {
            let p = c.frame(from.d + dir * out);
            [p.x, p.y, p.z]
        })
    });
    for (p, q) in places[0].iter().zip(&places[1]) {
        let off = js::hypot(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]]);
        assert!(off < 0.5, "{p:?} {q:?}");
    }
}
