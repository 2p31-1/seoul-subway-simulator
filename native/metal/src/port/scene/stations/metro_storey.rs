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
use crate::scene::geometry::{Batch, P, PI};
use crate::scene::platform_finish::Wall;
use crate::scene::rail_ground::{rail_crosshead, rail_foot};
use super::forecourt::{SLAB, pave, street};
use super::station_yard::{Paving, Yard, beam_name, exit_strip};
use crate::scene::subway_entrances::at_entrance;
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
    paving: Paving,
    /// Doors by the exits on the map: side of the cross-section and place along the
    /// track for rising station codes, number.
    ways: &'static [(f64, f64, &'static str)],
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
    street: Some(Street { back: 3.2, wall: 0xd9d8d2, door: Door::Glass, paving: Paving::Slabs, ways: &[(1., -35., "1"), (1., 47., "2"), (-1., 50., "3"), (-1., -35., "4")] }),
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
    street: Some(Street { back: 0., wall: 0xe0dfd9, door: Door::Arch, paving: Paving::Blocks, ways: &[(1., 17.5, "1"), (-1., 15., "2"), (-1., -28., "3")] }),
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
        let p = c.place(d, x * c.layout_sign(d), 0.);
        // Not in front of an exit either.
        if at_entrance(p.x, p.z, reach) {
            return false;
        }
        let Some(test) = land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()) else { return true };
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
    // At Changdong the white portals stand under both ends of the deck. The posts
    // there keep to the sides of the opening (#3728).
    let portals = std::ptr::eq(row, &CHANGDONG);
    let square = row.posts == Posts::Square;
    let mut stood = vec![];
    for i in js::range(0., n) {
        let at = a + (i + 0.5) * step;
        let single = row.posts == Posts::Single && !(portals && js::abs(at - st.d) > 58.);
        let aside = if portals { js::min(6.5, edge) } else { edge };
        let offsets = if single { vec![0.] } else { vec![-aside, aside] };
        let within = |d: f64| d > from + 0.6 && d < to - 0.6;
        let inside = within(at);
        let top = if inside { SOFFIT } else { DECK };
        let beam = |feet: &[f64]| match feet {
            [near, far] => [js::min(0.2 - wide / 2., near - 0.75), js::max(wide / 2. - 0.2, far + 0.75)],
            _ => [-wide * 0.31, wide * 0.31],
        };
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
            let feet = offsets.iter().map(foot).collect::<Option<Vec<f64>>>()?;
            // The beam hangs at head height over the raised floor of exit 2 at Jichuk, and shut it.
            let [u, v] = beam(&feet);
            let over = |x: f64| {
                let p = c.place(d, (mid + x) * c.layout_sign(d), 0.);
                at_entrance(p.x, p.z, 0.9)
            };
            let free = !inside || !js::upto(u, v + 1., 1.).any(|x| over(js::min(x, v)));
            free.then_some((d, feet))
        });
        let Some((d, feet)) = place else { continue };
        let [u, v] = beam(&feet);
        let under = rail_crosshead(b, d, mid + (u + v) / 2., top, v - u, 0.9, 1.7, 0xa8a59c);
        stood.push((d, under, feet.clone()));
        for o in feet {
            let x = mid + o;
            let foot = js::min(under - 0.6, rail_foot(c, d, x, -16., 1.6, 1.6));
            let h = under - foot;
            if square {
                b.box_(Mat::COLUMN, d, x, foot + h / 2., 1.3, h, 1.3, row.post);
            } else if row.posts == Posts::Round {
                b.pole(Mat::BASE, d, x, foot + h / 2., 0.82, h, row.post);
            } else {
                b.pole(Mat::COLUMN, d, x, foot + h / 2., if single { 1.05 } else { 0.65 }, h, row.post);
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
    crate::scene::props::placing::storey_feet(b, &st.stop.code, mid, &stood);
    if metro_storey(&c.line.code, &st.stop.code).is_some_and(|own| std::ptr::eq(own, &CHANGDONG)) {
        for (end, exit) in [(-1., "1"), (1., "2")] {
            under_gate(b, st, mid, end * c.dir, exit);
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
    let arch = street.door == Door::Arch;
    let bays = js::round((to - from) / if arch { 9.6 } else { 6. });
    let bay = (to - from) / bays;
    let top = SOFFIT;
    for s in [-1., 1.] {
        if street.back > 0. {
            overhang(b, st, row, street, s, if s < 0. { lo } else { hi }, [from, to], drop);
        }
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
            let way = street.ways.iter().find(|(side, at, _)| {
                side * c.dir == s && js::abs(st.d + at * c.dir - d) <= bay / 2.
            });
            let high = js::min(base + if arch { 3. } else { 3.3 }, top - 0.3);
            let solid = |u: f64, v: f64, p: f64, q: f64| {
                b.box_(Mat::BASE, d + (u + v) / 2., x, (p + q) / 2., 0.24, q - p, v - u, street.wall);
                if arch {
                    // The tiles of the upper wall run down to the pavement.
                    b.sweep(row.skin.material(), d + u, d + v, &[P(x + s * 0.125, p), P(x + s * 0.125, q)], street.wall, row.skin.pitch(), 3.2);
                }
            };
            let Some(&(.., exit)) = way else {
                if arch {
                    solid(-bay / 2., bay / 2., low, top);
                    wall_fittings(b, d, x, s, bay, base - 0.68, i);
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
            };
            let half = if arch { 4.3 } else { 2.35 };
            solid(-bay / 2., -half, low, high);
            solid(half, bay / 2., low, high);
            solid(-bay / 2., bay / 2., high, top);
            if arch {
                // A low arch over the whole width, with folded steel gates left and
                // right of the passage (#28448, #21393).
                for i in js::range(0., 16.) {
                    let u = (i + 0.5) / 8. - 1.;
                    let h = 0.04 + 0.72 * u * u;
                    b.box_(Mat::BASE, d + u * half, x, high - h / 2., 0.24, h, half / 8. + 0.01, street.wall);
                    b.box_(Mat::BASE, d + u * half, x + s * 0.13, high - h + 0.06, 0.06, 0.14, half / 8. + 0.02, 0xc9c7c0);
                }
                for t in [-1., 1.] {
                    for i in js::range_to(0., 9.) {
                        let u = t * (half - 0.1 - i * 0.16);
                        b.box_(Mat::STEEL, d + u, x - s * 0.2, (base - 0.68 + high - 0.5) / 2., 0.03, high - base + 0.18, 0.03, 0x4a4f50);
                    }
                    for h in [0.2, 1.2, 2.2] {
                        b.box_(Mat::STEEL, d + t * (half - 0.82), x - s * 0.2, base - 0.68 + h, 0.04, 0.05, 1.5, 0x4a4f50);
                    }
                }
            }
            let yard = Yard { b, d, dir: 1., x, s };
            let floor = base - 0.68;
            yard.hall(0., half * 2., 0., floor, high - floor, 6.5, !arch);
            yard.guide((0., 4.2), (0., 0.9));
            if arch {
                // Plan of the neighbourhood on a dark stand beside the door (#28448).
                let u = d + s * (half + 0.75);
                if half + 1.3 < bay / 2. + 0.8 {
                    b.box_(Mat::PAINT, u, x + s * 0.2, floor + 1.35, 0.12, 2.1, 1., 0x3a4246);
                    b.box_(Mat::PAINT, u, x + s * 0.265, floor + 1.55, 0.02, 1.3, 0.84, 0xdfe6df);
                    b.box_(Mat::PAINT, u, x + s * 0.27, floor + 2.28, 0.02, 0.12, 0.84, 0x3f8a5c);
                }
            }
            // Dark name band over the doors and the yellow number above it.
            exit_strip(b, &c.line.code, &st.stop, exit, d, x + s * 0.13, high + 0.2, s * PI / 2., if arch { 7.4 } else { 5.2 });
        }
        let x = if s < 0. { lo + street.back } else { hi - street.back };
        Yard { b, d: (from + to) / 2., dir: 1., x, s }.pave((from - to) / 2., (to - from) / 2., 0., street.back + 5., street.paving);
    }
}
/// What hangs on the tiled street wall of Sanggye: a downpipe at every bay, barred
/// windows, cooling units and ledges (#21393, #1431). Their places are estimates.
fn wall_fittings(b: &Batch, d: f64, x: f64, s: f64, bay: f64, ground: f64, i: f64) {
    const PIPE: u32 = 0x8f9290;
    let out = |o: f64| x + s * (0.125 + o);
    let pipe = d - bay / 2. + 0.3;
    b.pole(Mat::PAINT, pipe, out(0.09), (ground + SOFFIT) / 2., 0.055, SOFFIT - ground, PIPE);
    for h in js::upto(ground + 0.8, SOFFIT, 2.2) {
        b.box_(Mat::STEEL, pipe, out(0.06), h, 0.12, 0.05, 0.16, PIPE);
    }
    // Ledge under the wall of the storey above, and a dark foot.
    b.box_(Mat::BASE, d, out(0.05), SOFFIT - 0.12, 0.12, 0.2, bay, 0xbdbbb4);
    b.box_(Mat::BASE, d, out(0.01), ground + 0.16, 0.04, 0.32, bay, 0x8c8a84);
    match i as i64 % 3 {
        0 => {
            // Wide window behind bars, on a pale sill.
            let (w, low, high) = (3.4, ground + 1., ground + 2.5);
            b.box_(Mat::GLASS, d, out(0.01), (low + high) / 2., 0.03, high - low, w, 0x54686a);
            for h in [low, high] {
                b.box_(Mat::PAINT, d, out(0.06), h, 0.14, 0.09, w + 0.16, 0xc7c8c4);
            }
            for k in js::range_to(0., 17.) {
                b.box_(Mat::STEEL, d + (k / 17. - 0.5) * w, out(0.09), (low + high) / 2., 0.025, high - low, 0.025, 0x6b7070);
            }
        }
        1 => {
            // Cooling unit on brackets, with its hose.
            let h = ground + 3.;
            b.box_(Mat::PAINT, d + 1.2, out(0.26), h, 0.36, 0.62, 0.86, 0xd6d5cd);
            b.pole(Mat::RUBBER, d + 0.6, out(0.05), h - 1.3, 0.03, 2.6, 0xb9b8b0);
            b.box_(Mat::STEEL, d + 1.2, out(0.445), h, 0.01, 0.5, 0.5, 0x5d6263);
            b.box_(Mat::STEEL, d + 1.2, out(0.24), h - 0.34, 0.42, 0.05, 0.8, 0x7f8483);
            // Plain light box for a poster.
            b.box_(Mat::PAINT, d - 1.6, out(0.05), ground + 1.7, 0.1, 1.5, 2.2, 0x59615f);
            b.box_(Mat::PAINT, d - 1.6, out(0.105), ground + 1.7, 0.01, 1.36, 2.06, 0xc9dbe0);
        }
        _ => {
            // Steel service door.
            b.box_(Mat::PAINT, d + 0.9, out(0.02), ground + 1.05, 0.05, 2.1, 1.1, 0x8b9793);
            b.box_(Mat::STEEL, d + 0.5, out(0.06), ground + 1.05, 0.05, 0.12, 0.05, 0xc3c6c4);
            b.box_(Mat::PAINT, d - 1.8, out(0.07), ground + 1.3, 0.16, 0.9, 0.7, 0xa8aca9);
        }
    }
}
/// The white wall comes down over the pavement at the edge of the deck. A slatted
/// ceiling with square lamps closes the space behind it (#28447, #28470).
fn overhang(b: &Batch, st: &Platform, row: &Storey, street: &Street, s: f64, edge: f64, [from, to]: [f64; 2], drop: f64) {
    let c = &*b.course;
    let bays = js::round((to - from) / 6.);
    // The street climbs along the station. The eaves keep one height above the
    // doors and meet the pavement where it is higher.
    let bay = |i: f64| from + (i + 0.5) * (to - from) / bays;
    let near = |d: f64| street.ways.iter().any(|(side, at, _)| side * c.dir == s && js::abs(st.d + at * c.dir - d) <= (to - from) / bays / 2.);
    let grounds = js::range(0., bays).map(bay).filter(|&d| near(d)).map(|d| rail_foot(c, d, edge, drop, 0.3, 0.3) + 0.8);
    let h = js::max_of(grounds) + 4.3;
    if h > SOFFIT - 0.8 {
        return;
    }
    let (x, inner) = (edge + s * 0.045, edge - s * street.back);
    b.sweep(row.skin.material(), from, to, &[P(x, h), P(x, SOFFIT)], row.color, row.skin.pitch(), 3.2);
    if let Some(stripe) = row.stripe {
        b.sweep(Mat::PAINT, from, to, &[P(x + s * 0.03, h + 0.06), P(x + s * 0.03, h + 0.5)], stripe, 1., 3.2);
    }
    b.sweep(Mat::BASE, from, to, &[P(x, h), P(inner, h)], 0xc9c5bc, 1., 3.2);
    let slats = js::floor(street.back / 0.2);
    for i in js::range(0., slats) {
        let q = edge - s * (i + 0.5) * street.back / slats;
        b.sweep(Mat::BASE, from, to, &[P(q - 0.012, h - 0.006), P(q + 0.012, h - 0.006)], 0x77736b, 1., 3.2);
    }
    for d in js::upto(from + 3., to, 6.) {
        b.box_(Mat::LIGHT, d, (edge + inner) / 2., h - 0.03, 0.5, 0.05, 1.1, 0xf6f3e6);
    }
    for d in [from, to] {
        b.box_(row.skin.material(), d, (edge + inner) / 2., (h + SOFFIT) / 2., street.back, SOFFIT - h, 0.16, row.color);
    }
}
/// White portal under the end of the deck at Changdong, with two flights of stairs
/// up to the hall behind it (#3716, #3728). `out` points away from the platforms.
fn under_gate(b: &Batch, st: &Platform, mid: f64, out: f64, exit: &'static str) {
    const WHITE_WALL: u32 = 0xe6e5e0;
    let c = &*b.course;
    let land = verge_land(c);
    // Roads cross at the end of the platforms. The portal moves in until it is clear.
    let place = |back: f64| st.d + out * (101. - back);
    let free = |d: f64, x: f64| {
        let p = b.coord(d, x, 0.);
        land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|clear| clear(p.x, p.z, 0.3))
    };
    let open = |back: f64| [0., 4., 9., 13., 17.].iter().all(|&q| free(place(back) - out * q, mid - 5.2) && free(place(back) - out * q, mid + 5.2));
    let Some(back) = js::range(0., 16.).map(|i| i * 2.).find(|&back| open(back)) else { return };
    let d = place(back);
    let at = |q: f64| d - out * q;
    let g = street(b, d, mid) + 0.1;
    let head = 3.7;
    // Too little room below the deck.
    if g + head + 1.5 > DECK {
        return;
    }
    for k in [-1., 1.] {
        b.box_(Mat::BASE, d, mid + k * 6.5, g + head / 2. - 0.4, 1.3, head + 0.8, 1.3, WHITE_WALL);
        // Chamfered corners of the opening.
        b.rod(Mat::BASE, b.coord(d, mid + k * 5.9, g + head - 0.9), b.coord(d, mid + k * 4.9, g + head + 0.1), 0.42, WHITE_WALL, 0.84);
    }
    b.box_(Mat::BASE, d, mid, g + head + 0.7, 14.3, 1.4, 0.9, WHITE_WALL);
    let yaw = if out < 0. { 0. } else { PI };
    if exit == "2" {
        // Only the name in black letters on the white beam (#3728).
        beam_name(b, &st.stop, d + out * 0.47, mid, g + head + 0.72, yaw, 3.6);
    } else {
        exit_strip(b, &c.line.code, &st.stop, exit, d + out * 0.47, mid, g + head + 0.4, yaw, 4.6);
    }
    b.box_(Mat::BASE, at(5.2), mid, g + head + 0.12, 14.3, 0.24, 9.6, 0xdedcd5);
    for (q, k) in [(2.9, -1.), (2.9, 1.), (7.1, -1.), (7.1, 1.)] {
        let x = mid + k * 3.;
        for t in [-1., 1.] {
            b.box_(Mat::LIGHT, at(q), x + t * 1.9, g + head - 0.03, 0.09, 0.04, 2.4, 0xf6f5ec);
            b.box_(Mat::LIGHT, at(q + t * 1.2), x, g + head - 0.03, 3.8, 0.04, 0.09, 0xf6f5ec);
        }
    }
    // Two flights on both sides of the pier.
    let (steps, rise, tread) = (30., 0.17, 0.3);
    for k in [-1., 1.] {
        for i in js::range(0., steps) {
            let q = 8.6 + (i + 0.5) * tread;
            b.box_(Mat::CEMENT, at(q), mid + k * 3.2, g + (i + 0.5) * rise - 0.2, 3.6, rise + 0.4, tread + 0.02, 0x9d9a93);
        }
        b.box_(Mat::BASE, at(8.6 + steps * tread / 2.), mid + k * 5.1, g + 2.2, 0.2, 5.6, steps * tread, WHITE_WALL);
        b.box_(Mat::BASE, at(8.6 + steps * tread / 2.), mid + k * 1.3, g + 1.6, 0.16, 4.4, steps * tread, WHITE_WALL);
        let rail = |q: f64, h: f64| b.coord(at(q), mid + k * 4.9, g + h);
        b.rod(Mat::STEEL, rail(8.4, 0.9), rail(8.6 + steps * tread, steps * rise + 0.9), 0.03, 0xb9bcbb, 0.);
    }
    let lid = |q: f64, x: f64, h: f64| b.coord(at(q), mid + x, g + h);
    let far = 8.6 + steps * tread;
    b.quad(Mat::CEMENT, lid(9.9, -5.2, head), lid(9.9, 5.2, head), lid(far, 5.2, head + 4.2), lid(far, -5.2, head + 4.2), 0xc9c7c0, 2.);
    let (p, q) = (at(-3.), at(9.));
    pave(b, js::min(p, q), js::max(p, q), mid - 7., mid + 7., &SLAB);
}
