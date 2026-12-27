//! src/scene/bores.ts
//!
//! Tunnel sections, read off cab video at five-second steps unless noted. The
//! fractions run between station centres and carry about 2% of error, since they
//! are timed rather than measured. Stretches not listed keep the box with centre
//! piers. See docs/seoul-shinbundang-platforms.md, docs/seoul-gtx-platforms.md and
//! docs/seoul-line7-tunnels.md.
use super::geometry::{Batch, P, PI, Sweep};
use super::turnout::Axis;
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock, Mutex};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoreForm {
    /// Both roads under one vault.
    Arch,
    /// A continuous wall between the roads.
    Divided,
    /// Each road in a round bore of its own.
    Ring,
}
use BoreForm::*;
type Row = (&'static str, &'static str, &'static str, f64, f64, BoreForm);
const ROWS: [Row; 36] = [
    // te6Zs1Dt26g
    ("Kg", "신사", "논현", 0., 0.42, Arch),
    ("Kg", "신사", "논현", 0.42, 1., Divided),
    ("Kg", "논현", "신논현", 0., 0.83, Divided),
    ("Kg", "신논현", "강남", 0.01, 0.8, Arch),
    ("Kg", "강남", "양재", 0.015, 0.88, Arch),
    ("Kg", "양재", "양재시민의숲", 0.03, 0.89, Arch),
    ("Kg", "양재시민의숲", "청계산입구", 0.01, 0.95, Arch),
    ("Kg", "청계산입구", "판교", 0.003, 0.89, Arch),
    ("Kg", "청계산입구", "판교", 0.955, 0.978, Arch),
    // Frames 58485 and 58486: an open vault over the crossover, then piers.
    ("Kg", "판교", "정자", 0., 0.065, Arch),
    ("Kg", "판교", "정자", 0.3, 0.91, Arch),
    ("Kg", "정자", "미금", 0.035, 0.23, Arch),
    ("Kg", "정자", "미금", 0.23, 0.28, Divided),
    ("Kg", "정자", "미금", 0.28, 0.94, Arch),
    ("Kg", "미금", "동천", 0., 0.94, Arch),
    ("Kg", "동천", "수지구청", 0., 0.92, Arch),
    ("Kg", "수지구청", "성복", 0., 0.94, Arch),
    ("Kg", "성복", "상현", 0., 0.95, Arch),
    ("Kg", "상현", "광교중앙", 0.003, 0.63, Arch),
    // Frames 58664 to 58673: close wall piers, then an open crossover hall.
    ("Kg", "광교중앙", "광교", 0., 0.13, Divided),
    ("Kg", "광교중앙", "광교", 0.19, 0.49, Arch),
    // Close buttresses up to the mouth (2460 to 2490 s) read as a wall.
    ("Kg", "광교중앙", "광교", 0.5, 0.657, Divided),
    // cDKVLZ-aFDw, seen through a side window facing the opposite road. No pier
    // ever crosses the view; close walls and passing trains set the limits.
    ("Ko", "운정중앙", "킨텍스", 0.004, 0.93, Arch),
    ("Ko", "킨텍스", "대곡", 0.008, 0.915, Arch),
    ("Ko", "킨텍스", "대곡", 0.915, 0.97, Divided),
    ("Ko", "대곡", "연신내", 0.006, 0.55, Arch),
    ("Ko", "대곡", "연신내", 0.55, 0.585, Divided),
    ("Ko", "대곡", "연신내", 0.585, 0.93, Arch),
    ("Ko", "연신내", "서울역", 0.008, 0.935, Arch),
    ("KoS", "수서", "성남", 0.015, 0.185, Arch),
    ("KoS", "수서", "성남", 0.185, 0.345, Divided),
    // Around Seongnam and Guseong the GTX leaves the vault for a round bore of its own,
    // where the map has it (`walls_of_gtx`).
    ("KoS", "수서", "성남", 0.345, 1., Arch),
    ("KoS", "성남", "구성", 0., 0.96, Arch),
    ("KoS", "구성", "동탄", 0.03, 0.87, Arch),
    // Not from film: a shield of 7.4 m drove both roads apart here. The plan in
    // https://koreascience.kr/article/JAKO200625459313930.pdf (Fig. 1) gives the
    // chainage of Sinjung-dong (its 754), both ends of the contract and drives of
    // 673 to 685 m and 899 to 921 m. Read to scale they lie 800 to 115 m short of
    // that station and 128 to 1037 m past it, some 20 m either way.
    ("K7", "춘의", "신중동", 0.191, 0.884, Ring),
    ("K7", "신중동", "부천시청", 0.11, 0.888, Ring),
];
#[derive(Clone, Copy, Debug)]
pub struct Bore {
    pub a: f64,
    pub z: f64,
    pub form: BoreForm,
}
struct Bores(Vec<Bore>);
pub fn surveyed_bores(c: &Course) -> &[Bore] {
    &c.memo
        .peek(|| {
            let mut out = vec![];
            for (route, from, to, start, end, form) in ROWS {
                if route != c.line.code {
                    continue;
                }
                let find = |name: &str| c.stations.iter().find(|s| s.stop.name == name);
                let (Some(p), Some(q)) = (find(from), find(to)) else { continue };
                let u = p.d + (q.d - p.d) * start;
                let v = p.d + (q.d - p.d) * end;
                let (near, far) = if p.d < q.d { (p, q) } else { (q, p) };
                // The platforms keep their own boxes, with a short concourse end wall.
                let [low, high] = [(near, 1), (far, 0)].map(|(s, i)| {
                    let out = if i == 1 { 1. } else { -1. };
                    crate::seoul::map::walls_of_gtx(c, s).map_or(s.d + out * (s.half + 14.), |ends| ends[i])
                });
                let a = js::max(js::min(u, v), low);
                let z = js::min(js::max(u, v), high);
                if z > a {
                    out.push(Bore { a, z, form });
                }
            }
            js::sort_by(&mut out, |x, y| x.a - y.a);
            Bores(out)
        })
        .0
}
pub fn bore_form(c: &Course, d: f64) -> Option<BoreForm> {
    surveyed_bores(c).iter().find(|p| d >= p.a && d < p.z).map(|p| p.form)
}
pub fn bore_ends(c: &Course) -> impl Iterator<Item = f64> {
    surveyed_bores(c).iter().flat_map(|p| [p.a, p.z])
}
/// Block track cast into a level slab, as on both lines' cab footage.
///
/// 경강선의 굴(y1SC3C0GhiI 600, 660, 990, 1560초)과 8호선 별내~암사(NNj2ehp9ba8 54, 102, 168, 210, 300초)도 같다.
/// 장자호수공원(273초)만 침목이 보인다. 그 범위는 추정이다.
pub fn slab_track(c: &Course, d: f64) -> bool {
    let at = |name: &str| c.stations.iter().find(|s| &*s.stop.name == name);
    match &*c.line.code {
        "Kh" => !WEB_LOOK,
        "K8" if !WEB_LOOK => at("암사").zip(at("별내")).is_some_and(|(p, q)| {
            let sleepers = at("장자호수공원").is_some_and(|s| js::abs(d - s.d) < s.half + 100.);
            (d - p.d) * (q.d - p.d) > 0. && js::abs(d - p.d) > p.half && !sleepers
        }),
        "Kd" if !WEB_LOOK => SUIN.iter().any(|(p, q)| {
            at(p).zip(at(q)).is_some_and(|(p, q)| {
                let (p, q) = if p.d < q.d { (p, q) } else { (q, p) };
                d > p.d - p.half && d < q.d + q.half
            })
        }),
        code => code == "Kg" || code.starts_with("Ko"),
    }
}
/// The tunnels of the Suin Line that opened in 2020 have fastenings on concrete and no sleepers:
/// Suwon (photo 5814), Gosaek (24113 and 24114), and 9Ea7jFvnkZQ 9 to 15 and 87 to 105 s. That film
/// is cut together, so that all of the tunnels between these stations are alike is an estimate.
const SUIN: [(&str, &str); 2] = [("수원", "어천"), ("야목", "한대앞")];
/// Sinsa to Gangnam opened in 2022: paler walls, and lamps at half the spacing
/// (cab frames 58319 to 58345 against 58493 to 58505).
pub fn northern_kg(c: &Course, d: f64) -> bool {
    let place = |name: &str| c.stations.iter().find(|s| &*s.stop.name == name).map(|s| s.d);
    c.line.code == "Kg" && place("신사").zip(place("강남")).is_some_and(|(p, q)| (d - q) * (p - q) > 0.)
}
/// Low wall lamps, with cable shelves above them where the footage has any.
#[derive(Clone, Copy, Debug)]
pub struct Fittings {
    pub lamp: f64,
    pub pitch: f64,
    pub shelves: bool,
}
pub fn low_fittings(c: &Course, d: f64) -> Option<Fittings> {
    // Shinbundang heights are scaled from the rail gauge. The GTX pitches come
    // from how often a lamp falls inside the side window.
    Some(match &*c.line.code {
        "Kg" => Fittings { lamp: 1.65, pitch: if northern_kg(c, d) { 4. } else { 8. }, shelves: true },
        "Ko" => Fittings { lamp: 1.65, pitch: 20., shelves: true },
        "KoS" => Fittings { lamp: 1.9, pitch: if bore_form(c, d) == Some(Arch) { 48. } else { 16. }, shelves: false },
        _ => return None,
    })
}
pub fn wall_fittings(b: &Batch, a: f64, z: f64, sign: f64, edge: Axis, lean: f64, fit: Fittings) {
    let each = |pitch: f64, offset: f64, draw: &dyn Fn(f64)| {
        let mut i = js::ceil((a - offset) / pitch);
        while i * pitch + offset < z - 1e-5 {
            draw(i * pitch + offset);
            i += 1.;
        }
    };
    let line = |x: f64, y: f64, r: f64, color: u32| {
        let ring = [P(-sign * x - r, y), P(-sign * x, y + r), P(-sign * x + r, y), P(-sign * x, y - r), P(-sign * x - r, y)];
        b.sweep_with(Mat::RUBBER, a, z, &ring, color, 1., 3., Sweep { shift: Some(edge), ..Default::default() });
    };
    if fit.shelves {
        line(lean + 0.12, 2.14, 0.045, 0x2d2d2e);
        line(lean + 0.22, 2.14, 0.036, 0x3a3a3a);
    }
    line(lean + 0.12, 2.72, 0.045, 0x2d2d2e);
    if fit.shelves {
        each(3., 0., &|d| {
            let x = edge(d);
            for y in [2.08, 2.66] {
                b.box_(Mat::STEEL, d, x - sign * (lean + 0.15), y, 0.3, 0.044, 0.058, 0x8c8a72);
            }
        });
    }
    each(fit.pitch, 1.25, &|d| {
        let x = edge(d) - sign * (lean + 0.07);
        b.box_(Mat::STEEL, d, x, fit.lamp, 0.1, 0.15, 1.3, 0x555659);
        b.box_(super::lamp_pools::far_lamp(b), d, x - sign * 0.066, fit.lamp, 0.05, 0.092, 1.2, 0xe9eef5);
    });
}

#[derive(Clone)]
struct Plates {
    wall: Arc<Geometry>,
    dark: Arc<Geometry>,
}
static PLATES: LazyLock<Mutex<BTreeMap<String, Plates>>> = LazyLock::new(Mutex::default);
fn ring_plates(gap: f64, side: f64, r: f64, cy: f64) -> Plates {
    let key = [gap, side, r, cy].map(|v| js::to_fixed(v, 2)).join(",");
    PLATES.lock().unwrap().entry(key).or_insert_with(|| cut_plates(gap, side, r, cy)).clone()
}
fn cut_plates(gap: f64, side: f64, r: f64, cy: f64) -> Plates {
    let mut face = Shape::from_points(&[v2(-side - 0.3, -0.45), v2(gap + side + 0.3, -0.45), v2(gap + side + 0.3, 7.), v2(-side - 0.3, 7.)]);
    let low = js::asin((cy + 0.38) / r);
    let mut mouth = Path::new();
    mouth.absarc(0., cy, r, -low, PI + low, false);
    mouth.close_path();
    face.holes.push(mouth);
    // The neighbouring mouth is a dark crescent clear of the player's rim.
    let rim = r + 0.24;
    // The two rims cross at half the track spacing (equal radii within .24 m).
    let cut = js::acos(js::max(-1., js::min(1., (rim * rim - gap * gap - r * r) / (2. * gap * r))));
    let top = js::min(cut, PI + low);
    let at = |t: f64, x: f64, q: f64| v2(x + q * js::cos(t), cy + q * js::sin(t));
    let mut crescent: Vec<Vector2> = js::range_to(0., 28.).map(|i| at(-low + (top + low) * i / 28., gap, r)).collect();
    if cut < PI {
        let e = crescent[crescent.len() - 1];
        let turn = js::atan2(e.y - cy, e.x);
        let base = 2. * PI - cut;
        crescent.extend(js::range_to(1., 16.).map(|i| at(turn - 2. * turn * i / 16., 0., rim)));
        if base < PI + low {
            crescent.extend(js::range_to(1., 6.).map(|i| at(base + (PI + low - base) * i / 6., gap, r)));
        }
    }
    let wall = ExtrudeGeometry(&face, Extrude { depth: 0.4, curve_segments: 28, bevel_enabled: false, ..Default::default() }).translate(0., 0., -0.2);
    Plates { wall: Arc::new(wall.bound()), dark: Arc::new(ShapeGeometry(&Shape::from_points(&crescent), 12).bound()) }
}
/// The wall where the common box or vault divides into two round bores.
pub fn ring_wall(b: &Batch, d: f64, out: f64, gap: f64, side: f64, r: f64, cy: f64) {
    let Plates { wall, dark } = ring_plates(gap, side, r, cy);
    let p = b.frame(d);
    let q = b.coord(d, 0., 0.);
    let u = b.coord(d, 1., 0.);
    let hand = if (u.x - q.x) * js::cos(p.yaw) - (u.z - q.z) * js::sin(p.yaw) < 0. { -1. } else { 1. };
    b.place(&wall, Mat::CEMENT, d, 0., 0., hand, 1., 1., 0x8f8c84);
    b.place(&dark, Mat::RUBBER, d + out * 0.215, 0., 0., hand, 1., 1., 0x090b0d);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stations::platform_form::{apart_runs, platform_form};
    use crate::scene::way::{gap_at, is_tube, proportions};
    use crate::lines::Journey;
    use crate::seoul::network::{Database, departure};

    /// Both roads of Line 7 are bored apart on either side of Sinjung-dong, and
    /// the lengths agree with the published drives.
    #[test]
    fn line_seven_runs_in_two_bores_through_bucheon() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let (plan, tracks): (Journey, _) = departure(&db, "K7", 0, dir, None, None);
            let c = Course::new(&plan.line, plan.dir, &tracks);
            let mut drives: Vec<f64> = surveyed_bores(&c).iter().map(|b| b.z - b.a).collect();
            js::sort_by(&mut drives, |a, b| a - b);
            assert_eq!(drives.len(), 2);
            assert!((drives[0] - 679.).abs() < 15. && (drives[1] - 910.).abs() < 15., "{drives:?}");
            for b in surveyed_bores(&c) {
                assert!(is_tube(&c, (b.a + b.z) / 2.));
                // Two round bores never cut into each other.
                let least = 2. * proportions(&c).tube_r + 1.;
                for d in js::upto(b.a, b.z, 5.) {
                    assert!(gap_at(&c, d) > least, "{dir} {d:.0}: {:.2}", gap_at(&c, d));
                }
            }
            // The doors open on the left at both stations, onto a wide island.
            for s in c.stations.iter().filter(|s| matches!(&*s.stop.code, "754" | "755")) {
                assert_eq!((s.side, s.layout.as_deref()), (1., Some("island")), "{} {dir}", s.stop.code);
                let form = platform_form("K7", &s.stop.code).unwrap();
                let deck = [s.edge, gap_at(&c, s.d) - s.edge];
                let [near, _, far, _] = apart_runs(form.apart.unwrap(), deck, [s.d - s.half, s.d + s.half], s.d - 9.5);
                assert!(near.x - deck[0] > 3.9 && deck[1] - far.x > 3.9 && far.x - near.x > 2., "{} {near:?} {far:?}", s.stop.code);
            }
            // The platforms, the town hall box and the next run keep their piers.
            for s in c.stations.iter().filter(|s| ("752"..="756").contains(&&*s.stop.code)) {
                assert!([-1., 0., 1.].iter().all(|k| !is_tube(&c, s.d + k * (s.half + 10.))), "{}", s.stop.code);
            }
        }
    }
}

#[cfg(test)]
mod slab_tests {
    use super::*;
    use crate::seoul::network::{Database, departure};

    /// The concrete floor begins at Suwon for the trains of both directions.
    #[test]
    fn the_new_suin_tunnels_have_a_concrete_floor() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { db.route("Kd").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "Kd", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let at = |name: &str| c.stations.iter().find(|s| &*s.stop.name == name).unwrap().d;
            for (name, slab) in [("매교", false), ("수원", true), ("고색", true), ("오목천", true)] {
                assert_eq!(slab_track(&c, at(name)), slab, "{dir} {name}");
            }
            assert!(slab_track(&c, (at("수원") + at("고색")) / 2.0_f64), "{dir}");
            assert!(!slab_track(&c, (at("매교") + at("수원")) / 2.0_f64), "{dir}");
        }
    }
}
