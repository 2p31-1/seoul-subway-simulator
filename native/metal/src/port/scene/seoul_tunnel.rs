//! src/scene/seoul-tunnel.ts
use super::stations::gayang_shaft::{beside, end_shafts, pierced, stretches};
use super::stations::ui_tunnel::ui_tunnel;
use super::byeollae_bore;
use super::bores::{BoreForm, bore_form, low_fittings, northern_kg, wall_fittings};
use super::incheon2_track::slab_line;
use super::lamp_pools::{far_lamp, lamp_pools, reach};
use super::nine_loop::{draw_loop_leads, loop_width};
use super::tunnel_links::{TIMBER, TunnelLink, draw_link, line_nine_links, open_links};
use super::twin_bore::{LOW, in_twin_bore, vault_rise};
use super::geometry::{BESIDE, Batch, P, P3, PI, ProfilePoint, Sweep};
use super::turnout::{Axis, lone_road};
use super::way::{Proportions, far_siding_at, gap_at, is_tube, proportions, siding_at};
use crate::course::Course;
use crate::material::{Mat, WEB_LOOK};
use crate::js;
use crate::lines::smoothstep;
use crate::seoul::track_spacing::shared_route;
use std::sync::{Arc, LazyLock};
use crate::geom::{Geometry, Extrude, ExtrudeGeometry, Shape};

/// `Number(stop.code)`: NaN for codes with letters.
fn number(code: &str) -> f64 {
    code.parse().unwrap_or(f64::NAN)
}
// The same physical pair is numbered in opposite orders on the return run.
fn line_nine_pair(c: &Course, d: f64) -> f64 {
    let previous = c.before(d);
    let next = c.stations.get(previous.index + 1).map_or(f64::NAN, |s| number(&s.stop.code));
    js::min(number(&previous.stop.code), next)
}

// Published distances give lengths, not portal coordinates. Centre each
// drive between the station markers, preserving the reversing alignment.
// https://www.apub.kr/ebook/jkta/tunnel_3-4/tunnel_3-4.pdf pp. 7–8
// https://www.newswire.co.kr/newsRead.php?no=108728
#[derive(Clone, Copy, Debug)]
pub struct Bore {
    pub a: f64,
    pub z: f64,
    pub from: f64,
    pub to: f64,
    pub partition: bool,
}
pub struct EarlyBores(Vec<Bore>);
pub fn early_bores(c: &Course) -> Arc<EarlyBores> {
    c.memo.get(|| {
        let mut segments = vec![];
        if c.line.code.starts_with("K9") {
            for (code, length) in [("903", 533.), ("913", 2390. / 2.), ("914", 1224. / 2.)] {
                let Some(i) = c.stations.iter().position(|st| st.stop.code == code) else { continue };
                let left = &c.stations[i];
                let Some(right) = c.stations.get((i as f64 + c.dir) as isize as usize) else { continue };
                let (start, end) = if left.d < right.d { (left, right) } else { (right, left) };
                let mid = (start.d + end.d) * 0.5;
                segments.push(Bore {
                    a: mid - length / 2.,
                    z: mid + length / 2.,
                    from: start.d + start.half,
                    to: end.d - end.half,
                    partition: code == "903",
                });
            }
        }
        EarlyBores(segments)
    })
}
impl std::ops::Deref for EarlyBores {
    type Target = [Bore];
    fn deref(&self) -> &[Bore] {
        &self.0
    }
}
pub fn bore_at(c: &Course, d: f64) -> Option<Bore> {
    early_bores(c).iter().find(|p| d >= p.a && d < p.z).copied()
}
pub fn bore_spacing(c: &Course, d: f64, base: f64) -> f64 {
    let bores = early_bores(c);
    let Some(p) = bores.iter().find(|v| v.from < d && d < v.to) else { return base };
    let k = smoothstep(p.from, p.a, d) * (1. - smoothstep(p.z, p.to, d));
    // 4.4–4.91 m between centres in the shared vault. Use a wider
    // separation for two independent segment linings under Yeouido.
    base + ((if p.partition { 4.65 } else { 8.64 }) - base) * k
}

fn mouth() -> Geometry {
    let mut outline = Shape::new();
    let q = js::asin(3.04 / 3.42);
    outline.move_to(-4.32, -0.45);
    outline.absarc(0., 2.59, 3.42, PI + q, -q, true);
    outline.line_to(4.32, -0.45);
    outline.line_to(4.32, 6.91);
    outline.line_to(-4.32, 6.91);
    outline.close_path();
    ExtrudeGeometry(&outline, Extrude { depth: 0.46, curve_segments: 24, bevel_enabled: false, ..Default::default() })
        .translate(0., 0., -0.23)
}
static SURROUND: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(mouth().bound()));
static COLLAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(collar(4.05, 6.68).bound()));
/// The same before a vault that begins under a ticket hall.
static LOW_COLLAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(collar(4.05 * LOW, 5.96).bound()));
pub fn bore_portal(b: &Batch, d: f64) {
    for x in [0., 8.64] {
        b.place(&SURROUND, Mat::CEMENT, d, x, 0., 1., 1., 1., 0x89897f);
        let profile = tunnel_profile(TunnelShape::Shield, 3.42, 5.86, 2.59, &COMMON);
        for i in 1..profile.len() {
            let ([a, y, _], [z, h, _]) = (profile[i - 1], profile[i]);
            b.rod(Mat::STEEL, b.coord(d, x + a, y), b.coord(d, x + z, h), 0.09, 0x777873, 0.);
        }
    }
}

/// Seokchon and Olympic Park shield construction, Seoul Metropolitan Government.
/// https://news.seoul.go.kr/citybuild/archives/215233
/// https://news.seoul.go.kr/citybuild/archives/216475
/// The interstation limits and finished bore diameter are model estimates.
pub fn line_nine_shield(c: &Course, d: f64) -> bool {
    let pair = line_nine_pair(c, d);
    pair >= 931. && pair <= 935. || bore_at(c, d).is_some_and(|p| !p.partition)
}

// Section 910, Fig. 18 gives the lengths of the two drives and of the
// cut-and-cover ventilation shaft. Its station chainage is rounded (17.7 km),
// and cab footage in both directions meets the vault nearer Saetgang, so the
// whole group is set 115 m closer than the chainage alone would put it.
// https://www.apub.kr/ebook/jkta/tunnel_3-4/tunnel_3-4.pdf#page=17
struct RiverCuts(Option<[f64; 4]>);
pub fn saetgang_cuts(c: &Course) -> Option<[f64; 4]> {
    c.memo
        .get(|| {
            let stop = if c.line.code.starts_with("K9") { c.stations.iter().find(|s| s.stop.code == "916") } else { None };
            RiverCuts(stop.map(|stop| {
                let mut cuts = [299., 614.42, 645.72, 807.096].map(|m| stop.d + c.dir * m);
                js::sort_by(&mut cuts, |a, b| a - b);
                cuts
            }))
        })
        .0
}

// Open twin-track vaults between Gimpo Airport and Sports Complex. Metres run
// from the first station towards VHS Medical Center; a negative number is
// taken back from the next station. The runs were timed against both platforms
// in cab footage read every three seconds, so each end may be some 40 m out.
// The flag marks a vault with a continuous wall between the roads.
// Express footage only shows that Express Bus Terminal to Sinnonhyeon is
// vaulted throughout; the ends of those two are estimates. Next to stations
// with passing roads the box runs on until the last turnout, 250 m out. East of
// Sinnonhyeon the vault itself is wide enough for the third road, see nine_loop.rs.
// https://www.youtube.com/watch?v=E-UYelvslIA
// https://www.youtube.com/watch?v=0FrT1wnaKPY
// https://www.youtube.com/watch?v=WzyIQzoJ_NM
// https://www.youtube.com/watch?v=DvhYSfwWIuI
const VAULTS: [(&str, f64, f64, bool); 17] = [
    ("902", -330., -100., false),
    ("903", 90., 133., false),
    ("908", 90., -150., false),
    ("909", 112., 300., false),
    ("917", 603., -84., false),
    ("918", 140., -95., false),
    ("919", 223., -250., false),
    ("920", 250., -93., true),
    ("921", 110., 333., false),
    ("922", 278., -84., false),
    ("923", 110., -250., false),
    ("924", 250., -110., false),
    ("925", 86., -115., false),
    ("926", 84., -133., false),
    ("927", 84., -250., false),
    ("928", 250., -130., false),
    ("929", 316., -90., false),
];
#[derive(Clone, Copy, Debug)]
pub struct NineVault {
    pub a: f64,
    pub z: f64,
    pub wall: bool,
}
struct NineVaults(Vec<NineVault>);
pub fn line_nine_vaults(c: &Course) -> &[NineVault] {
    let find = || {
        if !c.line.code.starts_with("K9") {
            return NineVaults(vec![]);
        }
        let span = |&(code, from, to, wall): &(&str, f64, f64, bool)| {
            let stop = c.stations.iter().find(|s| s.stop.code == code)?;
            let next = c.stations.get((stop.index as f64 + c.dir) as isize as usize)?;
            let [e, f] = [from, to].map(|m| if m < 0. { next.d + c.dir * m } else { stop.d + c.dir * m });
            Some(NineVault { a: js::min(e, f), z: js::max(e, f), wall })
        };
        NineVaults(VAULTS.iter().filter_map(span).collect())
    };
    &c.memo.peek(find).0
}

// The outer corners above the haunches are closed, with a smooth
// intrados and a level central soffit. Scale only the horizontal axis.
fn collar(rise: f64, top: f64) -> Geometry {
    let mut face = Shape::new();
    face.move_to(-1., 2.54);
    for i in 1..=48 {
        let t = PI * i as f64 / 48.;
        face.line_to(-js::cos(t), js::min(5.66, 2.54 + rise * js::sin(t)));
    }
    face.line_to(1., top);
    face.line_to(-1., top);
    face.close_path();
    ExtrudeGeometry(&face, Extrude { depth: 0.58, bevel_enabled: false, ..Default::default() }).translate(0., 0., -0.29)
}
/// `tall` stretches the opening upwards.
pub fn saetgang_portal(b: &Batch, d: f64, tall: f64) {
    let extra = loop_width(&b.course, d) / 2.;
    let middle = gap_at(&b.course, d) / 2.;
    let centre = middle + extra;
    let span = middle + js::abs(extra) + proportions(&b.course).side;
    let low = [-0.01, 0.01].into_iter().any(|by| vault_rise(&b.course, d + by) < 0.9);
    b.place(if low { &LOW_COLLAR } else { &COLLAR }, Mat::CEMENT, d, centre, 0., span, tall, 1., 0x85847e);
}

/// Cab footage at 00:55 and 02:45 distinguishes the Yeouido box from the
/// twin-track arch beyond Saetgang. Stage 2 beyond Sports Complex uses
/// representative section profiles. Pier lengths and spacing are estimates.
/// https://www.youtube.com/watch?v=rgWF_vBONXU&t=165s
/// https://news.seoul.go.kr/citybuild/archives/204495
pub fn line_nine_arch(c: &Course, d: f64) -> bool {
    saetgang_cuts(c).is_some_and(|[a, b, u, v]| d >= a && d < b || d >= u && d < v)
        || line_nine_vaults(c).iter().any(|p| d >= p.a && d < p.z)
        || bore_at(c, d).is_some_and(|p| p.partition)
}
/// The roads of one vault kept apart by a wall up to the crown.
pub fn line_nine_wall(c: &Course, d: f64) -> bool {
    bore_at(c, d).is_some_and(|p| p.partition) || line_nine_vaults(c).iter().any(|p| p.wall && d >= p.a && d < p.z)
}

// Cab footage of Lines 3 and 4 shows the row of piers give way to one wide
// vault on two drives. Metres run from the first station's marker toward the
// second. They are read off the running time, not surveyed.
const DRIVES: [(&str, &str, &str, f64, f64); 2] = [("K3", "348", "349", 420., 1130.), ("K4", "417", "418", 118., 1165.)];
struct CityVaults(Vec<[f64; 2]>);
pub fn city_vaults(c: &Course) -> &[[f64; 2]] {
    let find = || {
        let stop = |code: &str| c.stations.iter().find(|s| s.stop.code == code);
        let span = |&(line, from, to, near, far): &(&str, &str, &str, f64, f64)| {
            let (s, e) = (stop(from).filter(|_| c.line.code == line)?, stop(to)?);
            let way = js::sign(e.d - s.d);
            let (p, q) = (s.d + way * near, s.d + way * far);
            Some([js::min(p, q), js::max(p, q)])
        };
        CityVaults(DRIVES.iter().filter_map(span).collect())
    };
    &c.memo.peek(find).0
}

/// Both roads under one vault, on any Korean line.
pub fn shared_arch(c: &Course, d: f64) -> bool {
    if c.line.code.starts_with("K9") {
        return line_nine_arch(c, d);
    }
    bore_form(c, d) == Some(BoreForm::Arch) || in_twin_bore(c, d) || byeollae_bore::vaulted(c, d) || city_vaults(c).iter().any(|&[a, z]| d >= a && d < z)
}

// Sillim Line cab footage shows one horseshoe vault for both roads, with a
// railed walkway between them. Boxes with a row of piers remain at the
// stations and, briefly, partway along three of the runs. Their positions
// come from 5 s frames, so each end may be some 40 m out.
struct SillimCuts(Vec<f64>);
const SILLIM_BOXES: [(&str, &str, f64, f64); 3] = [("S405", "S406", 0.67, 80.), ("S404", "S405", 0.58, 60.), ("S408", "S409", 0.38, 60.)];
pub fn sillim_cuts(c: &Course) -> &[f64] {
    let find = || {
        if c.line.code != "Kn" {
            return SillimCuts(vec![]);
        }
        let mut boxes: Vec<[f64; 2]> = c
            .stations
            .iter()
            .map(|st| {
                let island = st.layout.as_deref() == Some("island");
                let reach = st.half + if st.stop.code == "S405" { 110. } else if island { 100. } else { 30. };
                [st.d - reach, st.d + reach]
            })
            .collect();
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
        for (from, to, part, length) in SILLIM_BOXES {
            if let (Some(a), Some(b)) = (at(from), at(to)) {
                let d = a + (b - a) * part;
                boxes.push([d - length / 2., d + length / 2.]);
            }
        }
        js::sort_by(&mut boxes, |a, b| a[0] - b[0]);
        SillimCuts(boxes.concat())
    };
    &c.memo.peek(find).0
}
/// Pairs of cuts bound the boxes, so an even count before `d` is a vault.
pub fn sillim_arch(c: &Course, d: f64) -> bool {
    let cuts = sillim_cuts(c);
    !cuts.is_empty() && d > cuts[0] && d < cuts[cuts.len() - 1] && cuts.iter().filter(|v| **v <= d).count() % 2 == 0
}
pub struct Vault {
    base: f64,
    rise: f64,
    facets: usize,
}
pub(super) const COMMON: Vault = Vault { base: 2.54, rise: 4.05, facets: 24 };
fn vault(c: &Course) -> Vault {
    if c.line.code == "Kn" { Vault { base: 2., rise: 3.5, facets: 12 } } else { COMMON }
}
static SILLIM_FACE: std::sync::OnceLock<Arc<Geometry>> = std::sync::OnceLock::new();
pub fn sillim_portal(b: &Batch, d: f64) {
    let c = &*b.course;
    let centre = gap_at(c, d) / 2.;
    let dim = proportions(c);
    let Vault { base, rise, .. } = vault(c);
    let shape = SILLIM_FACE.get_or_init(|| {
        let mut face = Shape::new();
        face.move_to(-1., base);
        for i in 1..=48 {
            let t = PI * i as f64 / 48.;
            face.line_to(-js::cos(t), js::min(dim.roof - 0.12, base + rise * js::sin(t)));
        }
        face.line_to(1., 5.72);
        face.line_to(-1., 5.72);
        face.close_path();
        Arc::new(ExtrudeGeometry(&face, Extrude { depth: 0.5, bevel_enabled: false, ..Default::default() }).translate(0., 0., -0.25))
    });
    b.place(shape, Mat::CEMENT, d, centre, 0., centre + dim.side, 1., 1., 0x9a978e);
}
// The walkway lies clear of both guide rails. Heights and the 2.5 m post
// spacing are estimated against the car floor in the footage.
fn sillim_walk(b: &Batch, a: f64, z: f64, centre: &dyn Fn(f64) -> f64) {
    let along = || Sweep { shift: Some(centre), ..Default::default() };
    b.sweep_with(Mat::CEMENT, a, z, &[P3(-0.4, -0.38, 0.6), P(-0.4, 0.36), P(0.4, 0.36), P3(0.4, -0.38, 0.6)], 0xa3a097, 2., 2., along());
    for x in [-0.34, 0.34] {
        for y in [0.88, 1.38] {
            let rail = [P(x - 0.022, y - 0.02), P(x, y + 0.02), P(x + 0.022, y - 0.02)];
            b.sweep_with(Mat::STEEL, a, z, &rail, 0x9c9d99, 1., 4., along());
        }
        repeat(a, z, 2.5, 0., |d, _| b.box_(Mat::STEEL, d, centre(d) + x, 0.87, 0.045, 1.02, 0.045, 0x9c9d99));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TunnelShape {
    Box,
    Arch,
    Shield,
}
/// The single road from Sinjeongnegeori to Kkachisan. A photo from the platform of Kkachisan shows
/// joints only every few metres on a round wall and no segments, so it is taken for one cast in
/// place. The pitch of the joints is estimated, as is that the rest of the bore looks the same.
/// From the window the single road out of Sindorim has the same plain wall (cIHAxcepC0s 24 to 63 s
/// and 528 to 591 s).
fn cast_single(c: &Course, d: f64) -> bool {
    let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).map(|s| s.d);
    let ends = (&*c.line.code == "K2D").then(|| at("신정네거리").zip(at("까치산"))).flatten();
    ends.is_some_and(|(p, q)| d > js::min(p, q) && d < js::max(p, q) || shared_route(c, d, 0.))
}
/// The pitch that puts as many whole bays into one lap of Line 2 as come closest, so that the train
/// sees the same columns before and after the seam of the circle. Twelve at a time, for what
/// alternates from one bay to the next.
fn round_the_circle(c: &Course, pitch: f64) -> f64 {
    let circle = c.line.code == "K2" && matches!(&c.line.stops[..], [a, .., z] if a.code == z.code);
    if WEB_LOOK || !circle || c.length < pitch * 24. {
        return pitch;
    }
    c.length / (js::round(c.length / (pitch * 12.)) * 12.)
}
fn repeat(a: f64, z: f64, pitch: f64, offset: f64, mut draw: impl FnMut(f64, i64)) {
    let mut i = ((a - offset) / pitch).ceil();
    while i * pitch + offset < z - 1e-5 {
        draw(i * pitch + offset, i as i64);
        i += 1.;
    }
}

/// `cy` is 2.59 unless given.
pub fn tunnel_profile(shape: TunnelShape, wall: f64, roof: f64, cy: f64, vault: &Vault) -> Vec<ProfilePoint> {
    let &Vault { base, rise, facets } = vault;
    match shape {
        TunnelShape::Box => vec![
            P3(-wall, -0.4, 0.49), P(-wall, 1.), P(-wall, roof - 0.55), P3(-wall + 0.41, roof, 0.76),
            P3(wall - 0.41, roof, 0.76), P(wall, roof - 0.55), P(wall, 1.), P3(wall, -0.4, 0.49),
        ],
        TunnelShape::Arch => {
            let mut profile = vec![P3(-wall, -0.4, 0.49)];
            for i in 0..=facets {
                let t = PI * i as f64 / facets as f64;
                profile.push(P3(-wall * js::cos(t), base + rise * js::sin(t), 0.92 + 0.08 * js::cos(t * 4.)));
            }
            profile.push(P3(wall, -0.4, 0.49));
            profile
        }
        TunnelShape::Shield => (0..=24)
            .map(|i| {
                let t = PI * (1.33 - 1.66 * i as f64 / 24.);
                P(wall * js::cos(t), cy + wall * js::sin(t))
            })
            .collect(),
    }
}

/// Which lining the cables and lamps of `dress_wall` hang on.
pub struct Dress {
    pub nine: bool,
    pub boxed: bool,
    pub tube: bool,
    pub cy: f64,
    /// Metres between the lamps.
    pub pitch: f64,
    /// Height of the lamps, and how far the lining leans in there.
    pub lamp: f64,
    pub lean: f64,
}
/// Lamps on the upright walls and vaults. Cab footage shows them well above the
/// eye, where the row spreads out from the vanishing point: some 4 m over the
/// rails on Line 2 (gPu-4oOsXZc 2235, 2520 s), 3.5 m on Line 5 (eQgkIcObkxY 57,
/// 234 s) and 3.9 m in the wide vaults of Line 9 (WzyIQzoJ_NM 252 s). Estimated
/// from the slope of the row. The other heavy lines are taken to be like Line 5.
fn lamp_height(c: &Course, roof: f64, vault: bool) -> f64 {
    let code = &*c.line.code;
    let nine = code.starts_with("K9");
    if WEB_LOOK || !code.starts_with('K') || code == "Kn" || slab_line(c) || nine && !vault {
        return if nine { 3.04 } else { 2.84 };
    }
    let want = if nine { 3.9 } else if code.starts_with("K2") { 4.1 } else { 3.55 };
    js::min(want, roof - 0.4)
}
/// Cable racks, cabinets and lamps along the wall at `edge`, whose face looks
/// away from `sign`.
pub fn dress_wall(b: &Batch, a: f64, z: f64, sign: f64, edge: Axis, dress: &Dress) {
    let &Dress { nine, boxed, tube, pitch, lamp, lean, .. } = dress;
    // The power and signalling cable racks stay below the inspection lamps.
    for i in 0..if nine { 5 } else { 7 } {
        let thick = i < 4;
        let y = 0.48 + i as f64 * 0.132 + if i >= 4 { 0.25 } else { 0. };
        let x = -sign * if thick { 0.17 } else { 0.12 };
        let r = if thick { 0.044 } else { 0.034 };
        let ring = [
            P(x - r, y), P(x - r * 0.64, y + r), P(x + r * 0.64, y + r), P(x + r, y),
            P(x + r * 0.62, y - r), P(x - r * 0.62, y - r), P(x - r, y),
        ];
        let (key, color) = if thick { (Mat::RUBBER, 0x2d2d2e) } else { (Mat::STEEL, 0x565656) };
        b.sweep_with(key, a, z, &ring, color, 1., 3., Sweep { shift: Some(edge), ..Default::default() });
    }
    repeat(a, z, round_the_circle(&b.course, 3.), 0., |d, i| {
        let x = edge(d);
        b.box_(Mat::STEEL, d, x - sign * 0.05, 0.95, 0.061, 1.41, 0.053, 0x61615f);
        for y in [0.405, 1.18] {
            b.box_(Mat::STEEL, d, x - sign * 0.15, y, 0.31, 0.044, 0.058, 0x727370);
        }
        if i % 16 == 4 && sign < 0. {
            b.box_(Mat::STEEL, d, x - sign * 0.23, 1.04, 0.34, 1.58, 0.77, 0x858784);
            b.box_(Mat::BASE, d, x - sign * 0.41, 1.17, 0.023, 0.13, 0.28, 0x433c38);
        }
    });
    if nine && boxed && sign > 0. {
        return;
    }
    repeat(a, z, round_the_circle(&b.course, pitch), 1.25, |d, _| {
        let x = edge(d) - sign * (lean + if boxed { 0.28 } else if tube { 0.12 } else { 0.19 });
        let y = lamp;
        b.box_(Mat::STEEL, d, x, y, 0.124, 0.19, 1.48, 0x555659);
        b.box_(far_lamp(b), d, x - sign * 0.078, y, 0.055, 0.092, 1.36, if nine { 0xf5f4e2 } else { 0xc8e2f5 });
        b.box_(Mat::BASE, d, x - sign * 0.09, y, 0.07, 0.12, 0.026, 0x717474);
    });
}

/// Whether the two roads run at different levels here, so that one box cannot
/// hold both.
pub fn two_levels(c: &Course, d: f64) -> bool {
    level_ends(c).iter().any(|&[a, z]| d >= a && d < z)
}
struct LevelEnds(Vec<[f64; 2]>);
/// The underground stretches where the roads differ in level, to the metre.
pub fn level_ends(c: &Course) -> &[[f64; 2]] {
    let find = || {
        let mut out: Vec<[f64; 2]> = vec![];
        if !c.uneven() {
            return LevelEnds(out);
        }
        let mut from = None;
        for d in js::range(0., c.length + 1.) {
            let apart = d < c.length && c.tunnel(d) && js::abs(c.beside(d)) > 0.02 && gap_at(c, d) > 3.6;
            match (from, apart) {
                (None, true) => from = Some(d),
                (Some(a), false) => {
                    out.push([a, d]);
                    from = None;
                }
                _ => {}
            }
        }
        LevelEnds(out)
    };
    &c.memo.peek(find).0
}
/// Half of the wall between two roads at different levels.
const DIVIDER: f64 = 0.15;
/// A closed cell for each road, with its own floor and roof. No drawing of
/// these ramps is published. The wall between the cells is an estimate.
fn split_level(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let nine = c.line.code.starts_with("K9");
    let Proportions { roof, side, .. } = proportions(c);
    let pitch = if nine { 12. } else { 15. };
    let light = |d: f64, _x: f64, y: f64| {
        let pool = 0.5 + 0.5 * js::cos(2. * PI * (d - 1.25) / pitch);
        (0.53 + 0.63 * pool * pool) * (0.65 + 0.35 * js::min(1., js::max(0., y) / 1.5))
    };
    let cell = |out: f64| {
        let ends = |d: f64| {
            let gap = gap_at(c, d);
            if out < 0. { [-side, gap / 2. - DIVIDER] } else { [gap / 2. + DIVIDER, gap + side] }
        };
        let centre = |d: f64| ends(d).iter().sum::<f64>() / 2.;
        let half = |d: f64| (ends(d)[1] - ends(d)[0]) / 2.;
        let w = half(a);
        let stretch = |d: f64| half(d) / w;
        let along = || Sweep { shift: Some(&centre), stretch: Some(&stretch), lum: Some(&light), ..Default::default() };
        let color = if nine { 0xc1beb4 } else { 0xaaa7a0 };
        b.sweep_with(Mat::CEMENT, a, z, &tunnel_profile(TunnelShape::Box, w, roof, 0., &COMMON), color, 4.8, 1.5, along());
        b.sweep_with(Mat::BED, a, z, &[P(-w, -0.38), P(w, -0.38)], 0x454648, 3., 1.5, along());
        repeat(a, z, round_the_circle(c, if nine { 8. } else { 9. }), 0., |d, _| {
            b.box_(Mat::CEMENT, d, centre(d), roof - 0.23, half(d) * 2. - 0.1, 0.48, 0.55, 0x96948e);
            b.box_(Mat::CEMENT, d, centre(d) + out * (half(d) - 0.11), roof * 0.5, 0.24, roof, 0.52, 0xa3a096);
        });
        // Cables, lamps and the walkway keep to the outer wall.
        let edge = |d: f64| ends(d)[if out < 0. { 0 } else { 1 }];
        let depth = out * 0.71;
        b.sweep_with(
            Mat::CEMENT, a, z, &[P(0., 0.21), P(-depth, 0.21), P(-depth, -0.4)], 0x83827d, 3., 2.,
            Sweep { shift: Some(&edge), lum: Some(&light), ..Default::default() },
        );
        dress_wall(b, a, z, out, &edge, &Dress { nine, boxed: true, tube: false, cy: 0., pitch, lamp: lamp_height(c, roof, false), lean: 0. });
    };
    cell(-1.);
    b.raised((BESIDE, |c, _, d| c.beside(d)), || cell(1.));
    // The bare end of the wall, or the step to the wider box of a storey.
    for d in [a, z] {
        let inside = if d == a { d - 0.05 } else { d + 0.05 };
        let to = if is_tube(c, inside) {
            side
        } else if !two_levels(c, inside) {
            gap_at(c, d) / 2. + DIVIDER
        } else {
            continue;
        };
        let from = gap_at(c, d) / 2. - DIVIDER;
        b.box_(Mat::CEMENT, d, (from + to) / 2., roof / 2. - 0.2, js::max(0.02, to - from), roof + 0.4, 0.02, 0x9b978e);
    }
}

pub fn seoul_tunnel(b: &Batch, a: f64, z: f64, tube: bool) -> bool {
    let c = &b.course;
    let code = &*c.line.code;
    if code == "Kl" {
        ui_tunnel(b, a, z, tube);
        return false;
    }
    let mid = (a + z) / 2.;
    if !tube && two_levels(c, mid) && !shared_arch(c, mid) {
        split_level(b, a, z);
        return true;
    }
    let nine = code.starts_with("K9");
    let single_box = tube && c.nearest((a + z) / 2.).layout.as_deref() == Some("stacked");
    let shape = if single_box {
        TunnelShape::Box
    } else if tube {
        TunnelShape::Shield
    } else if shared_arch(c, (a + z) / 2.) || sillim_arch(c, (a + z) / 2.) {
        TunnelShape::Arch
    } else {
        TunnelShape::Box
    };
    let shield = shape == TunnelShape::Shield;
    let boxed = shape == TunnelShape::Box;
    let dim = proportions(c);
    let roof = dim.roof;
    let wall = if shield { if nine { 3.42 } else { dim.tube_r } } else { dim.side };
    let cy = if nine { 2.59 } else { dim.cy };
    // The third road at Sinnonhyeon widens the bore on its own side only.
    let middle = |d: f64| if tube { 0. } else { gap_at(c, d) * 0.5 };
    let wider = |d: f64| if tube { 0. } else { loop_width(c, d) / 2. };
    // How far the loops lie outside the running roads. They need not mirror one another.
    let loops = |d: f64| {
        if tube {
            return [0., 0.];
        }
        // Past Gangdong the box widens with the road for Macheon.
        let leaving = crate::seoul::map::widened(c, mid, d);
        if leaving > 0. {
            return [leaving, 0.];
        }
        // The third road there ends at a wall, where the next span starts without it.
        if crate::seoul::map::third_end(c, c.nearest(mid)).is_some_and(|end| (mid - end) * c.dir > 0.) {
            return [0., 0.];
        }
        // One wall between the loop and the branch, close to either road.
        if let Some((side, share)) = crate::seoul::map::party(c, d) {
            let less = (crate::seoul::map::PARTY_WALL - wall) * share;
            return if side < 0. { [less, 0.] } else { [0., less] };
        }
        let near = js::max(0., -siding_at(c, d));
        // A third road widens the box on its own side only.
        match lone_road(c.nearest(d)) {
            Some(1) => return [near, 0.],
            Some(_) => return [0., near],
            None => {}
        }
        [near, if crate::seoul::map::has_far(&c.line) { js::max(0., far_siding_at(c, d) - gap_at(c, d)) } else { near }]
    };
    let centre = |d: f64| middle(d) + wider(d) + (loops(d)[1] - loops(d)[0]) / 2.;
    let half = |d: f64| wall + middle(d) + js::abs(wider(d)) + (loops(d)[0] + loops(d)[1]) / 2.;
    let width = |d: f64| half(d) / wall;
    let low = low_fittings(c, (a + z) / 2.);
    let divided = bore_form(c, (a + z) / 2.) == Some(BoreForm::Divided);
    // In the wide vaults between Sinnonhyeon and Bongeunsa the lamps stand some 20
    // to 28 m apart (WzyIQzoJ_NM 243 to 258 s), estimated from the sleepers.
    let sparse = !WEB_LOOK && nine && shape == TunnelShape::Arch && (925. ..929.).contains(&line_nine_pair(c, mid));
    let pitch = if sparse { 24. } else if nine { 12. } else { low.map_or(15., |fit| fit.pitch) };
    let illumination = |d: f64, _x: f64, y: f64| {
        let pool = 0.5 + 0.5 * js::cos(2. * PI * (d - 1.25) / pitch);
        (0.53 + 0.63 * pool * pool) * (0.65 + 0.35 * js::min(1., js::max(0., y) / 1.5))
    };
    let vault = vault(c);
    let profile = tunnel_profile(shape, wall, roof, cy, &vault);
    // The crown stays low under a ticket hall. `settled` is the lining halfway along.
    let sunk = shape == TunnelShape::Arch && [a, mid, z].into_iter().any(|d| vault_rise(c, d) < 1.);
    let height = |d: f64, _x: f64, y: f64| if y > vault.base { vault.base + (y - vault.base) * vault_rise(c, d.clamp(a + 1e-3, z - 1e-3)) } else { y };
    let settled: Vec<ProfilePoint> = if sunk { profile.iter().map(|&[x, y, k]| P3(x, height(mid, x, y), k)).collect() } else { profile.clone() };
    let shafts = if boxed { end_shafts(c, a, z) } else { vec![] };
    let lining = if nine {
        0xc1beb4
    } else if slab_line(c) {
        0xc8c4ba
    } else if northern_kg(c, (a + z) / 2.) {
        0xcac7c6
    } else {
        0xaaa7a0
    };
    let line = |u: f64, v: f64, points: &[ProfilePoint]| {
        let lit = Sweep { shift: Some(&centre), lum: Some(&illumination), stretch: Some(&width), height: if sunk { Some(&height) } else { None }, ..Default::default() };
        b.sweep_with(if shield { Mat::LINER } else { Mat::CEMENT }, u, v, points, lining, 4.8, if low.is_some() { 2. } else { 1.5 }, lit);
    };
    if shafts.is_empty() {
        line(a, z, &profile);
    } else {
        stretches(&shafts, a, z, |u, v, across| {
            let d = (u + v) / 2.;
            for part in pierced(&profile, across, |x| (x - centre(d)) / width(d)) {
                line(u, v, &part);
            }
        });
    }
    let floor = [P(-wall, -0.38), P(wall, -0.38)];
    b.sweep_with(Mat::BED, a, z, &floor, 0x454648, 3., 1.5, Sweep { shift: Some(&centre), stretch: Some(&width), ..Default::default() });
    if nine {
        for link in line_nine_links(c).iter().filter(|l| l.high > a && l.low < z) {
            draw_link(b, a, z, link, false, TIMBER);
        }
        draw_loop_leads(b, a, z);
    }
    let walled = byeollae_bore::walled(c, mid);
    if walled {
        byeollae_bore::wall_ledges(b, a, z);
    }
    if walled || nine && line_nine_wall(c, mid) {
        // A single NATM vault, divided all the way up to the crown.
        let along = || Sweep { shift: Some(&centre), ..Default::default() };
        let wall = [P(-0.105, -0.39), P(-0.105, 6.59), P(0.105, 6.59), P(0.105, -0.39)];
        b.sweep_with(Mat::CEMENT, a, z, &wall, 0x948e82, 3.2, 1.5, Sweep { lum: Some(&illumination), ..along() });
        let foot = [P(-0.19, -0.38), P(-0.19, 0.19), P(0.19, 0.19), P(0.19, -0.38)];
        b.sweep_with(Mat::CEMENT, a, z, &foot, 0x6b6860, 2., 1.5, along());
        repeat(a, z, round_the_circle(c, 6.), 0., |d, _| b.box_(Mat::BASE, d, centre(d), 3.09, 0.219, 6.92, 0.018, 0x484541));
    } else if nine && bore_at(c, (a + z) / 2.).is_some() {
        // The second road remains visible through the neighbouring mouth.
        let beside = |_: f64| 8.64;
        let lit = Sweep { shift: Some(&beside), lum: Some(&illumination), ..Default::default() };
        b.sweep_with(Mat::LINER, a, z, &profile, 0x888782, 4.8, 1.5, lit);
        b.sweep_with(Mat::BED, a, z, &floor, 0x454648, 3., 1.5, Sweep { shift: Some(&beside), ..Default::default() });
    }
    if divided {
        b.sweep_with(
            Mat::CEMENT, a, z, &[P(-0.2, -0.39), P(-0.2, roof), P(0.2, roof), P(0.2, -0.39)], 0x9b978e, 3.2, 1.5,
            Sweep { shift: Some(&centre), lum: Some(&illumination), ..Default::default() },
        );
        repeat(a, z, round_the_circle(c, 12.), 0., |d, _| b.box_(Mat::BASE, d, centre(d), roof / 2. - 0.2, 0.412, roof + 0.38, 0.018, 0x5c5851));
    } else if boxed {
        // Separate the shuttle approaches where they straddle Gwangmyeong's
        // high-speed platforms. Follow the moving outer road on the far side.
        let along = (a + z) / 2.;
        if nine
            && let Some([_, start, end, _]) = saetgang_cuts(c)
            && along >= start
            && along < end
        {
            // Recessed ventilation louvres along both sides of the shaft.
            for side in [-1., 1.] {
                for delta in [-5., 0., 5.] {
                    let d = (start + end) / 2. + delta;
                    if d < a || d >= z {
                        continue;
                    }
                    let x = centre(d) + side * (half(d) - 0.085);
                    b.box_(Mat::RUBBER, d, x, 4.13, 0.1, 1.58, 4.72, 0x242625);
                    for i in 0..10 {
                        b.box_(Mat::STEEL, d, x - side * 0.09, 3.45 + 0.15 * i as f64, 0.13, 0.054, 4.63, 0x72756e);
                    }
                    for q in [-2.33, 0., 2.33] {
                        b.box_(Mat::STEEL, d + q, x - side * 0.12, 4.13, 0.15, 1.62, 0.075, 0x868880);
                    }
                }
            }
        }
        let shuttle = code == "K1G" && &*c.nearest(along).stop.code == "P144-1" && gap_at(c, along) > 6.;
        if shuttle {
            b.sweep_with(
                Mat::CEMENT, a, z, &[P(2.55, roof), P(2.26, roof - 0.49), P(2.26, -0.39)], 0x928a85, 3., 1.5,
                Sweep { lum: Some(&illumination), ..Default::default() },
            );
            let far = |d: f64| gap_at(c, d);
            b.sweep_with(
                Mat::CEMENT, a, z, &[P(-2.26, -0.39), P(-2.26, roof - 0.49), P(-2.55, roof)], 0x948884, 3., 1.5,
                Sweep { shift: Some(&far), lum: Some(&illumination), ..Default::default() },
            );
        }
        // Long plain reinforced-concrete piers. No hazard bands on the shaft.
        repeat(a, z, round_the_circle(c, if nine { 8. } else { 9. }), 0., |d, i| {
            let (x, span) = (centre(d), half(d));
            let length = if nine { 2.32 } else { 1.84 };
            // Between the running roads, and beside the third one where there is room.
            let main = middle(d);
            let mut piers = vec![];
            if !shuttle && main > 1.83 && !js::truthy(siding_at(c, d)) && !byeollae_bore::open_box(c, d) {
                let linked = |l: &TunnelLink| d > l.low - 3. && d < l.high + 3.;
                if !if nine { line_nine_links(c).iter().any(linked) } else { open_links(c).iter().any(linked) } {
                    piers.push(main);
                }
                let wide = loop_width(c, d);
                if js::abs(wide) > 5. {
                    piers.push(main + js::sign(wide) * main + wide / 2.);
                }
            }
            for x in piers {
                b.box_(Mat::COLUMN, d, x, roof * 0.5 - 0.21, 0.36, roof + 0.31, length, if i % 3 != 0 { 0x94938c } else { 0x898984 });
                b.box_(Mat::CEMENT, d, x, roof - 0.54, 0.58, 0.87, length + 0.24, 0x86847e);
                b.box_(Mat::CEMENT, d, x, 0.04, 0.43, 0.61, length + 0.09, 0x646460);
            }
            if nine {
                let over: Vec<_> = shafts.iter().copied().filter(|s| d > s.a - 0.3 && d < s.z + 0.3).collect();
                if over.is_empty() {
                    b.box_(Mat::CEMENT, d, x, roof - 0.23, span * 2. - 0.18, 0.48, 0.55, 0x96948e);
                } else {
                    for [l, r] in beside(&over, x - span + 0.09, x + span - 0.09) {
                        b.box_(Mat::CEMENT, d, (l + r) / 2., roof - 0.23, r - l, 0.48, 0.55, 0x96948e);
                    }
                }
                for sign in [-1., 1.] {
                    b.box_(Mat::CEMENT, d, x + sign * (span - 0.11), roof * 0.5, 0.24, roof, 0.52, 0xa3a096);
                    b.box_r(Mat::CEMENT, d, x + sign * (span - 0.47), roof - 0.67, 0.94, 0.32, 0.54, 0x96948e, 0., 0., -sign * 0.75);
                }
            }
        });
    } else {
        // Shallow lining joints and alternating segment seams in the shield.
        // The surveyed bores are cast in long plain bays, without segments.
        let stride = if low.is_some() { 2 } else { 1 };
        let cast = low.is_some() || cast_single(c, mid);
        let bay = if low.is_some() {
            12.
        } else if tube && !cast {
            1.5
        } else {
            10.
        };
        repeat(a, z, round_the_circle(c, bay), 0., |d, i| {
            let (span, mid) = (width(d), centre(d));
            if tube && !cast {
                // Flat seams a centimetre off the lining. There are so many that
                // round ones would weigh more than the rest of the station.
                let near = |[x, y, _]: ProfilePoint| {
                    let (dx, dy) = (mid + x * span - mid, y - cy);
                    let k = 1. - 0.01 / js::hypot(&[dx, dy]);
                    P(mid + dx * k, cy + dy * k)
                };
                let seam: Vec<_> = profile.iter().copied().map(near).collect();
                b.sweep(Mat::RUBBER, d - 0.013, d + 0.013, &seam, 0x504f4b, 1., 3.2);
                let end = d + 1.5;
                // The two bores swap sides at Namtaeryeong. A seam ends there.
                if end <= z && b.course.layout_sign(d) == b.course.layout_sign(end) {
                    for j in (1..seam.len()).filter(|&j| (j as i64 + i % 2 * 2) % 4 == 0) {
                        let ([x, y, _], [u, v, _]) = (seam[j - 1], seam[j]);
                        let t = 0.024 / js::hypot(&[u - x, v - y]);
                        b.sweep(Mat::RUBBER, d, end, &[P(x, y), P(x + (u - x) * t, y + (v - y) * t)], 0x565650, 1., 3.2);
                    }
                }
                return;
            }
            for j in (stride..profile.len()).step_by(stride) {
                let ([x, y, _], [u, v, _]) = (profile[j - stride], profile[j]);
                let [y, v] = if sunk { [height(d, x, y), height(d, u, v)] } else { [y, v] };
                b.rod(Mat::RUBBER, b.coord(d, mid + x * span, y), b.coord(d, mid + u * span, v), if tube { 0.013 } else { 0.017 }, 0x504f4b, 0.);
            }
        });
        // The existing trolley-wire hangers end at the standard box roof.
        let hanger = |d: f64, _| {
            let (span, x) = (half(d), centre(d));
            for rail in if tube { vec![0.] } else { vec![0., 2. * middle(d)] } {
                let crown = if tube { cy + wall } else { vault.base + vault.rise * vault_rise(c, d) * (1. - js::pow((x - rail) / span, 2.)).sqrt() };
                if crown > roof - 0.2 {
                    b.box_(Mat::STEEL, d, rail, (roof - 0.18 + crown) / 2., 0.072, crown - roof + 0.2, 0.07, 0x646464);
                }
            }
        };
        // Rubber-tyred Sillim trains collect current beside the track instead.
        if !slab_line(c) && code != "Kn" {
            repeat(a, z, round_the_circle(c, 7.5), 0.23, hanger);
        }
    }
    if shape == TunnelShape::Arch && code == "Kn" {
        sillim_walk(b, a, z, &centre);
        // A radiating cable clipped to each haunch, well above the lamps.
        for sign in [-1., 1.] {
            let haunch = |d: f64| centre(d) + sign * (half(d) * 0.917 - 0.06);
            let cable = [P(-0.04, 3.42), P(0., 3.36), P(0.04, 3.42)];
            b.sweep_with(Mat::RUBBER, a, z, &cable, 0x2b2b2b, 1., 4., Sweep { shift: Some(&haunch), ..Default::default() });
        }
    }
    let lamp = if nine && tube { 3.04 } else if tube { cy + 0.67 } else { lamp_height(c, roof, shape == TunnelShape::Arch) };
    let lean = if WEB_LOOK || tube { 0. } else { js::max(0., wall - reach(&settled, 1., lamp)) };
    if shafts.is_empty() {
        // The heights and sides of `wall_fittings` and `dress_wall`.
        let lamp = low.map_or(lamp, |fit| fit.lamp);
        let sides: &[f64] = if low.is_none() && nine && boxed { &[-1.] } else { &[-1., 1.] };
        lamp_pools(b, a, z, &settled, lamp, pitch, sides, &centre, &width);
    }
    for sign in [-1., 1.] {
        let edge = |d: f64| centre(d) + sign * (half(d) - if shield { 0.48 } else { 0. });
        let depth = sign * if tube { 0.59 } else { 0.71 };
        b.sweep_with(
            Mat::CEMENT, a, z, &[P(0., 0.21), P(-depth, 0.21), P(-depth, -0.4)], 0x83827d, 3., 2.,
            Sweep { shift: Some(&edge), lum: Some(&illumination), ..Default::default() },
        );
        if let Some(low) = low {
            // A ring closes in above the walkway; the box and the vault stand upright.
            wall_fittings(b, a, z, sign, &edge, if shield { -0.36 } else { 0. }, low);
            continue;
        }
        // No room for a walkway or cables on the wall between two bores.
        let shared = |d: f64| crate::seoul::map::party(c, d).is_some_and(|(side, _)| side == sign);
        let dress = Dress { nine, boxed, tube, cy, pitch, lamp, lean };
        if WEB_LOOK {
            if !shared(mid) {
                dress_wall(b, a, z, sign, &edge, &dress);
            }
            continue;
        }
        // Just before both ends, so that each end of that wall belongs to one piece alone.
        let [before, last] = [a, z].map(|d| shared(d - 0.02));
        if before == last {
            if !last {
                dress_wall(b, a, z, sign, &edge, &dress);
            }
            continue;
        }
        let (mut p, mut q) = (a - 0.02, z - 0.02);
        while q - p > 0.01 {
            let m = (p + q) / 2.;
            if shared(m) == before { p = m } else { q = m }
        }
        let end = js::max(a, js::min(z, q));
        let run = if before { [end, z] } else { [a, end] };
        if run[1] - run[0] > 0.1 {
            dress_wall(b, run[0], run[1], sign, &edge, &dress);
        }
        // The cables leave the wall through a box over their ends. Its form is an estimate.
        // Beside the wall between the two bores it is no deeper than leaves the train its room.
        let deep = js::min(0.5, js::abs(edge(end)) - 1.72);
        if deep > 0.05 {
            b.box_(Mat::STEEL, end, edge(end) + sign * (0.02 - deep / 2.), 0.95, deep, 1.5, 0.9, 0x858784);
        }
    }
    true
}
