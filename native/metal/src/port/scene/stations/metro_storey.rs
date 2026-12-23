//! src/scene/stations/metro-storey.ts
//!
//! Lines 3 and 4 run high above the street at these stations. The ticket hall
//! takes the storey under the platforms. At Buramsan and Sanggye the street
//! level is walled in as well; elsewhere it stays open between the columns.
//! Colours, the window band and the arched doors are read off the photographs
//! in docs/seoul-concourse.md. Lengths, spacing and thicknesses are estimates.
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P};
use crate::scene::platform_finish::Wall;
use crate::scene::rail_ground::{rail_crosshead, rail_foot};
use crate::scene::verge::verge_land;

#[derive(Clone, Copy, PartialEq)]
enum Posts {
    Round,
    Square,
    Single,
}
#[derive(Clone, Copy, PartialEq)]
enum Door {
    Arch,
    Glass,
}
/// Wall at street level, set back from the edge by `back`.
struct Street {
    back: f64,
    wall: u32,
    door: Door,
}
pub struct Storey {
    /// Ends of the closed storey from the middle of the platforms. The hall lies
    /// towards the end of the line in both directions. Without a storey only the
    /// piers are drawn.
    pub span: Option<[f64; 2]>,
    /// Top of the panels outside the platform wall.
    upper: Option<f64>,
    skin: Wall,
    color: u32,
    glass: u32,
    frame: u32,
    /// Stripe along the foot of the upper wall.
    stripe: Option<u32>,
    posts: Posts,
    post: u32,
    pitch: f64,
    hazard: bool,
    street: Option<Street>,
}
/// Buramsan (#28447, #28470, #36032, #21056): white panels over a blue
/// stripe, a slatted soffit and glazed doors between clad round columns.
static BURAMSAN: Storey = Storey {
    span: Some([-84., 84.]),
    upper: Some(2.02),
    skin: Wall::Wide,
    color: 0xe6e8e8,
    glass: 0x6d8f8d,
    frame: 0xd5d8d8,
    stripe: Some(0x4f97cf),
    posts: Posts::Round,
    post: 0xc9c3b4,
    pitch: 12.,
    hazard: false,
    street: Some(Street { back: 3.2, wall: 0xd9d8d2, door: Door::Glass }),
};
/// Sanggye (#21393, #28448, #1384, #1431): white tiles down to the street,
/// teal glazing and low arches. The outer bays stand on single piers.
static SANGGYE: Storey = Storey {
    span: Some([-78., 78.]),
    upper: Some(1.96),
    skin: Wall::Upright,
    color: 0xe2e1dc,
    glass: 0x4e8f96,
    frame: 0x4c4f50,
    stripe: None,
    posts: Posts::Single,
    post: 0xaaa79f,
    pitch: 18.,
    hazard: false,
    street: Some(Street { back: 0., wall: 0xe0dfd9, door: Door::Arch }),
};
/// Nowon (#1383, #24607): grey panels on pairs of square columns.
static NOWON: Storey = Storey {
    span: Some([-14., 42.]),
    upper: Some(2.14),
    skin: Wall::Wide,
    color: 0xaaa49a,
    glass: 0x5f8a88,
    frame: 0x3f7f78,
    stripe: Some(0x3f6fa3),
    posts: Posts::Square,
    post: 0xb3ada1,
    pitch: 13.5,
    hazard: false,
    street: None,
};
/// Dongjak (#1413): white panels and teal glazing on rows of round concrete
/// columns with striped feet, open to the river path.
static DONGJAK: Storey = Storey {
    span: Some([-60., 60.]),
    upper: Some(1.98),
    skin: Wall::Wide,
    color: 0xe3e5e4,
    glass: 0x4f9aa2,
    frame: 0xc9cdcd,
    stripe: None,
    posts: Posts::Round,
    post: 0xa9a59b,
    pitch: 9.5,
    hazard: true,
    street: None,
};
/// Changdong (#25562, #19145): pale walls and broad single piers under the deck.
static CHANGDONG: Storey = Storey {
    span: None,
    upper: Some(2.02),
    skin: Wall::Wide,
    color: 0xd9d9d4,
    glass: 0,
    frame: 0,
    stripe: None,
    posts: Posts::Single,
    post: 0xaaa69d,
    pitch: 19.,
    hazard: false,
    street: None,
};
/// Jichuk (#34451, #39451): a low deck on posts with striped feet. No
/// photograph shows the outside of the hall, so it is plain concrete.
static JICHUK: Storey = Storey {
    span: Some([-14., 40.]),
    upper: None,
    skin: Wall::Wide,
    color: 0xc3c0b8,
    glass: 0x6f8a8c,
    frame: 0x8d9292,
    stripe: None,
    posts: Posts::Square,
    post: 0xb5b1a8,
    pitch: 13.5,
    hazard: true,
    street: None,
};
pub fn metro_storey(line: &str, code: &str) -> Option<&'static Storey> {
    Some(match (line.strip_suffix('S').unwrap_or(line), code) {
        ("K4", "409") => &BURAMSAN,
        ("K4", "410") => &SANGGYE,
        ("K4", "411") => &NOWON,
        ("K4", "431") => &DONGJAK,
        ("K4", "412") => &CHANGDONG,
        ("K3", "319") => &JICHUK,
        _ => return None,
    })
}
/// Height of the floor plate, and of its lower side.
const PLATE: f64 = -4.9;
const SOFFIT: f64 = -5.62;
const DECK: f64 = -1.36;
/// The window band, level with the one in the hall.
const SILL: f64 = -3.94;
const HEAD: f64 = -2.38;

#[allow(clippy::too_many_arguments)]
pub fn build_metro_storey(b: &Batch, st: &Platform, row: &Storey, lo: f64, hi: f64, a: f64, z: f64) {
    let c = &*b.course;
    let land = verge_land(c);
    let [from, to] = row.span.map_or([f64::INFINITY; 2], |span| span.map(|d| st.d + d));
    let (l, r) = (lo - 0.045, hi + 0.045);
    let mid = (lo + hi) / 2.;
    let clear = |d: f64, x: f64, reach: f64| {
        let Some(test) = land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()) else { return true };
        let p = c.place(d, x * c.layout_sign(d), 0.);
        test(p.x, p.z, reach)
    };
    let sides = [(l, -1.), (r, 1.)];
    if row.span.is_some() {
        let (skin, pitch) = (row.skin.material(), row.skin.pitch());
        let plate = [P(lo, SOFFIT), P(lo, PLATE), P(hi, PLATE), P(hi, SOFFIT), P(lo, SOFFIT)];
        b.sweep(Mat::CEMENT, from, to, &plate, 0x9b9992, 2.2, 3.2);
        for (x, s) in sides {
            b.sweep(skin, from, to, &[P(x, SOFFIT - 0.06), P(x, SILL)], row.color, pitch, 3.2);
            b.sweep(skin, from, to, &[P(x, HEAD), P(x, DECK)], row.color, pitch, 3.2);
            b.sweep(Mat::GLASS, from, to, &[P(x - s * 0.05, SILL), P(x - s * 0.05, HEAD)], row.glass, 1., 3.2);
            b.sweep(Mat::BASE, from, to, &[P(x, SOFFIT - 0.06), P(x - s * 0.3, SOFFIT - 0.06)], 0xcfcfca, 1., 3.2);
            for h in [SILL, HEAD] {
                let rail = [P(x - s * 0.06, h + 0.05), P(x + s * 0.03, h + 0.05), P(x + s * 0.03, h - 0.05), P(x - s * 0.06, h - 0.05)];
                b.sweep(Mat::PAINT, from, to, &rail, row.frame, 1., 3.2);
            }
            let n = js::round((to - from) / 2.4);
            for i in js::range_to(0., n) {
                let (wide, color) = if i % 4. != 0. { (0.07, row.frame) } else { (0.7, row.color) };
                b.box_(Mat::PAINT, from + (to - from) * i / n, x - s * 0.02, (SILL + HEAD) / 2., 0.08, HEAD - SILL, wide, color);
            }
            if let Some(stripe) = row.stripe {
                b.sweep(Mat::PAINT, from, to, &[P(x + s * 0.035, -1.5), P(x + s * 0.035, -1.16)], stripe, 1., 3.2);
            }
        }
        for d in [from, to] {
            b.box_(Mat::BASE, d, mid, (SOFFIT + DECK) / 2., r - l, DECK - SOFFIT, 0.18, row.color);
        }
    }
    // Large panels cover the foot of the platform wall, which has the tiles of
    // the platform on its inner side only.
    if let Some(upper) = row.upper {
        for (x, s) in sides {
            b.sweep(Wall::Wide.material(), a, z, &[P(x + s * 0.02, -1.44), P(x + s * 0.02, upper)], row.color, 2.4, 3.2);
        }
    }
    // Piers carry the floor plate, or the deck itself beyond the closed storey.
    let n = js::round((z - a) / row.pitch);
    let step = (z - a) / n;
    let wide = hi - lo;
    let edge = wide / 2. - 0.95;
    let single = row.posts == Posts::Single;
    let square = row.posts == Posts::Square;
    let offsets = if single { vec![0.] } else { vec![-edge, edge] };
    for i in js::range(0., n) {
        let at = a + (i + 0.5) * step;
        let within = |d: f64| d > from + 0.6 && d < to - 0.6;
        let inside = within(at);
        let top = if inside { SOFFIT } else { DECK };
        // A post that would stand in a carriageway moves along the line. At Nowon a
        // street runs below, and the beam reaches out to the pavement beyond it.
        // Beside the river road of Dongjak the posts stand further in.
        let place = [0., -2.5, 2.5, -5., 5.].into_iter().find_map(|t| {
            let d = at + t;
            if within(d) != inside {
                return None;
            }
            let foot = |&o: &f64| {
                let reach = [0., 0.8, 1.6, 2.4, 3.2, -1.2, -2.4, -3.6];
                reach.into_iter().map(|q| o + js::sign(o) * q).find(|q| clear(d, mid + q, 0.9))
            };
            Some((d, offsets.iter().map(foot).collect::<Option<Vec<f64>>>()?))
        });
        let Some((d, feet)) = place else { continue };
        let [u, v] = if single {
            [-wide * 0.31, wide * 0.31]
        } else {
            [js::min(0.2 - wide / 2., feet[0] - 0.75), js::max(wide / 2. - 0.2, feet[1] + 0.75)]
        };
        let under = rail_crosshead(b, d, mid + (u + v) / 2., top, v - u, 0.9, 1.7, 0xa8a59c);
        for o in feet {
            let x = mid + o;
            let foot = js::min(under - 0.6, rail_foot(c, d, x, -16., 1.6, 1.6));
            let h = under - foot;
            if square {
                b.box_(Mat::COLUMN, d, x, foot + h / 2., 1.3, h, 1.3, row.post);
            } else if row.posts == Posts::Round {
                b.pole(Mat::BASE, d, x, foot + h / 2., 0.82, h, row.post);
            } else {
                b.pole(Mat::COLUMN, d, x, foot + h / 2., 1.05, h, row.post);
            }
            // Yellow bands on black around the foot.
            if row.hazard {
                let g = rail_foot(c, d, x, -16.8, 0., 0.) + 0.8;
                let w = if square { 1.33 } else { 1.67 };
                for (y, h, o, color) in [(0.8, 1.6, 0., 0x2c2b29), (0.6, 0.4, 0.02, 0xd9b13a), (1.4, 0.4, 0.02, 0xd9b13a)] {
                    if square {
                        b.box_(Mat::PAINT, d, x, g + y, w + o, h, w + o, color);
                    } else {
                        b.pole(Mat::PAINT, d, x, g + y, (w + o) / 2., h, color);
                    }
                }
            }
        }
        // The flared head of a single pier.
        if single {
            b.box_(Mat::CEMENT, d, mid, under - 0.35, wide * 0.34, 0.7, 1.7, 0xa8a59c);
        }
    }
    let Some(street) = &row.street else { return };
    let drop = st.platform_depth.unwrap_or(f64::NAN) - 0.8;
    // Cross walls close the street level at both ends.
    for d in [from + 0.12, to - 0.12] {
        let (u, v) = (lo + street.back, hi - street.back);
        let w = (v - u) / 4.;
        for i in js::range(0., 4.) {
            let x = u + (i + 0.5) * w;
            if ![-0.5, 0., 0.5].iter().all(|t| clear(d, x + t * w, 0.35)) {
                continue;
            }
            let low = rail_foot(c, d, x, drop, w, 0.3);
            if SOFFIT - low > 3. {
                b.box_(Mat::BASE, d, x, (low + SOFFIT) / 2., w, SOFFIT - low, 0.24, street.wall);
            }
        }
    }
    // Bays of the street wall leave out whatever runs across below.
    let bays = js::round((to - from) / 6.);
    let bay = (to - from) / bays;
    let top = SOFFIT;
    let arch = street.door == Door::Arch;
    for s in [-1., 1.] {
        for i in js::range(0., bays) {
            let d = from + (i + 0.5) * bay;
            let x = if s < 0. { lo + street.back } else { hi - street.back };
            if ![-0.5, 0., 0.5].iter().all(|t| clear(d + t * bay, x, 0.35)) {
                continue;
            }
            let base = rail_foot(c, d, x, drop, 0.3, bay) + 0.8;
            let low = base - 0.8;
            if top - base < 2.6 {
                continue;
            }
            // Two doors on each side near the middle of the station.
            let middle = js::floor(bays / 2.);
            let door = i == middle - 3. || i == middle + 3.;
            let high = js::min(base + if arch { 2.75 } else { 3.3 }, top - 0.3);
            let solid = |u: f64, v: f64, p: f64, q: f64| {
                b.box_(Mat::BASE, d + (u + v) / 2., x, (p + q) / 2., 0.24, q - p, v - u, street.wall);
            };
            if !door {
                if arch {
                    solid(-bay / 2., bay / 2., low, top);
                    continue;
                }
                // Shop windows under a plain band.
                solid(-bay / 2., bay / 2., low, base + 0.5);
                solid(-bay / 2., bay / 2., high, top);
                b.box_(Mat::GLASS, d, x, (base + 0.5 + high) / 2., 0.05, high - base - 0.5, bay, 0x7f9496);
                for t in [-0.5, 0., 0.5] {
                    b.box_(Mat::PAINT, d + t * bay, x, (base + high) / 2., 0.12, high - base, 0.1, 0xb9b9b4);
                }
                continue;
            }
            let half = 2.35;
            for t in [-1., 1.] {
                b.box_(Mat::BASE, d + t * (half + bay / 2.) / 2., x, (low + high) / 2., 0.24, high - low, bay / 2. - half, street.wall);
            }
            solid(-bay / 2., bay / 2., high, top);
            if arch {
                for t in [-1., 1.] {
                    // Haunches make the flat head read as the low arch of the photograph.
                    b.box_(Mat::BASE, d + t * (half - 0.3), x, high - 0.13, 0.24, 0.26, 0.6, street.wall);
                    b.box_(Mat::BASE, d + t * (half - 0.85), x, high - 0.06, 0.24, 0.12, 0.5, street.wall);
                }
            } else {
                for t in [-half, -0.8, 0.8, half] {
                    b.box_(Mat::PAINT, d + t, x, (base + high) / 2., 0.1, high - base, 0.09, 0xb9b9b4);
                }
            }
            // Dark name band over the doors, without lettering.
            b.box_(Mat::BASE, d, x + s * 0.16, high + 0.32, 0.1, 0.3, 5.2, 0x4a4543);
        }
    }
}
