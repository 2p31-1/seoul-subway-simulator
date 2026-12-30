//! src/scene/stations/fit-out.ts
//!
//! Common construction of the underground side platforms whose fit-out is
//! described by a plan: lined wall, hood over the screen doors, ceiling with
//! its fixtures, posts, floor inlays and two banks of stairs and escalators.
use super::globe_lamp::globe;
use super::incheon1_guide::{incheon1_exit, incheon1_guide, seoul};
use super::incheon2::{band, seat, stone};
use super::incheon2_underground::{Access, Along, Flank, Lateral, above_landing, access, hall_sill, hang, hang_deep, hood, lid, span, tubes};
use super::incheon_platforms::incheon_platform;
use super::mosaic_tile::{MOSAIC_PITCH, mosaic};
use super::seohae_guide::{Way, seohae_exit, seohae_guide};
use super::seohae_maps::wall_maps;
use super::slat_tile::slats;
use crate::canvas::{Align, Baseline, Cap, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::Color;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::nine_signs::SignKey;
use crate::scene::open_station::Apron;
use crate::scene::platform_details::platform_details;
use crate::scene::platform_finish::{GLOSS_PAVING, OWN_GLOW, floor_finish};
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;
use std::sync::Arc;

/// Height of the foot, height and colour.
pub type Stripe = (f64, f64, u32);
#[derive(Clone, Copy, PartialEq)]
pub enum Wall {
    Tile,
    Panel,
    Granite,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Motif {
    Drip,
    /// Red tiles climb the wall in crossing flights (#23122 at Gyesan).
    Crosses,
    /// Stepped wedges under a broken line (#25582 at Bupyeong-gu Office).
    Tees,
    Steps,
    Plaid,
    Arcs,
    Bows,
    Deltas,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Tile,
    Enamel,
    Mosaic,
    Panel,
    Chamfer,
}
#[derive(Clone, Copy)]
pub struct Post {
    pub kind: Kind,
    pub color: u32,
    pub stripes: &'static [Stripe],
    pub rings: bool,
    /// Tiles half as wide as those of the wall.
    pub fine: bool,
    /// Narrow upright tiles in a running bond.
    pub bond: bool,
    /// Shade of the skirting.
    pub base: Option<u32>,
    /// Shade of the ornamental panel at the middle of the post.
    pub sash: Option<u32>,
    /// Blue tiles climb and fall around the shaft (Dongmak).
    pub zigzag: Option<u32>,
    /// Shade of a stone ring in the floor around the foot.
    pub halo: Option<u32>,
    /// A round plate where the shaft meets the ceiling.
    pub crown: bool,
    /// Only the first one past each end of the stairs.
    pub few: bool,
    /// Share of the light, on a platform out of use.
    pub dim: f64,
}
impl Post {
    pub const fn new(kind: Kind, color: u32) -> Self {
        Self {
            kind,
            color,
            stripes: &[],
            rings: false,
            fine: false,
            bond: false,
            base: None,
            sash: None,
            zigzag: None,
            halo: None,
            crown: false,
            few: false,
            dim: 1.,
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Lamp {
    Cross,
    Long,
    Short,
    Disc,
    Square,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Ceiling {
    Panel,
    Slats,
    Domes,
    Coffers,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Floor {
    Studs,
    Bars,
    Diamonds,
    Bands,
    Gems,
    Chips,
    /// Single slabs in every other row (#18811, #25423).
    Patches,
    /// Two lanes of pink stone with the guide line between them (#27925, #18810).
    Lanes,
    /// Scattered triangles of pink and dark stone (#5570, #5572).
    Shards,
}
#[derive(Clone, Copy)]
pub struct Plan {
    pub wall: Wall,
    pub color: Option<u32>,
    pub stripes: &'static [Stripe],
    /// Polished stone below the lining, by height and shade.
    pub dado: Option<(f64, u32)>,
    pub motif: Option<Motif>,
    /// Panels of `Arcs` after one in the wall colour.
    pub tones: &'static [u32],
    /// Air comes through round cowls, not square grilles.
    pub cowls: bool,
    /// Narrow upright tiles in place of the plain grid.
    pub slats: bool,
    /// Advert boxes lean out over the doors.
    pub ads: bool,
    /// Shade of the stone strips that break the wall every 8.4 m.
    pub pier: Option<u32>,
    /// Lit panels of three maps.
    pub atlas: bool,
    /// Shade of the upright strips on the wall by the stairs.
    pub strip: Option<u32>,
    /// Round steel air outlets hang from the ceiling, this far from the edge.
    pub drums: Option<f64>,
    /// Coloured panels between pale slats: from the edge, from the wall, shade.
    pub middle: Option<(f64, f64, u32)>,
    /// Granite bench along the foot of the wall.
    pub ledge: bool,
    /// Shade of the lining beside the stairs, where it differs from the wall.
    pub flank: Option<u32>,
    /// The upper wall bends inwards over the platform.
    pub curved: bool,
    pub posts: Option<Post>,
    /// Fixture, distance from the edge and pitch along the platform.
    pub lamps: &'static [(Lamp, f64, f64)],
    pub ceiling: Ceiling,
    pub trim: Option<u32>,
    /// Alternate field colour of the ceiling.
    pub field: Option<u32>,
    pub floor: Option<Floor>,
    /// Ribbed guide line beside the stairs, by its distance from the doors.
    pub lane: Option<f64>,
    /// Shade of the inlays of `floor`.
    pub inlay: u32,
}
pub const PLAN: Plan = Plan {
    wall: Wall::Panel,
    color: None,
    stripes: &[],
    dado: None,
    motif: None,
    tones: &[],
    cowls: false,
    slats: false,
    ads: false,
    pier: None,
    atlas: false,
    strip: None,
    drums: None,
    middle: None,
    ledge: false,
    flank: None,
    curved: false,
    posts: None,
    lamps: &[],
    ceiling: Ceiling::Panel,
    trim: None,
    field: None,
    floor: None,
    lane: None,
    inlay: 0x55504e,
};
/// How the hood meets the ceiling.
#[derive(Clone, Copy, PartialEq)]
pub enum Hood {
    Tubes,
    Flat,
    Cove,
}
pub struct Plaque {
    pub at: &'static [f64],
    pub w: f64,
    pub h: f64,
    pub y: f64,
    pub back: Option<u32>,
    pub tall: bool,
}
pub struct Boards {
    pub platform: &'static [f64],
    pub exit: &'static [f64],
    pub led: &'static [f64],
    pub dark: u32,
    pub width: f64,
    /// Height and depth of the direction boards.
    pub tall: f64,
    pub deep: f64,
}
/// Where the fittings stand, counted from the middle of the platform.
pub struct Style {
    pub hood: Hood,
    pub bank: f64,
    /// Free width beside the stairs.
    pub lane: f64,
    /// One escalator climbs beside each flight of stairs.
    pub mixed: bool,
    /// A wall with windows instead of piers between the tracks.
    pub partition: bool,
    pub plaque: Plaque,
    pub maps: &'static [f64],
    pub seats: &'static [f64],
    pub ads: &'static [f64],
    pub fire: &'static [f64],
    pub vend: &'static [f64],
    pub doors: &'static [f64],
    pub signs: Boards,
}

const SQUARE_TILE: Mat = mat("square-tile");
const NAVY: u32 = 0x3b5a80;
const JOINT: u32 = 0x646665;
const CHARCOAL: u32 = 0x2a2c2f;
/// Yellow ceiling panels of Dongchun stand closer than the blue ones.
const YELLOW_FIELD: u32 = 0xc9b23c;
/// Half length of the opening over a bank, and of the rail around it.
pub const MOUTH: f64 = 10.5;
const RAIL: f64 = 12.9;
/// Bluish silver of the older hoods on Incheon Line 1 (589, 590, 5570, 4288),
/// lit 1.9 times.
pub const SILVER: u32 = 0xb9c6d2;

/// One platform side while it is built.
pub struct Side<'a> {
    pub b: &'a Batch,
    pub plan: &'a Plan,
    pub line: Along,
    pub x: Lateral<'a>,
    pub s: f64,
    pub width: f64,
    pub f: f64,
    pub roof: f64,
    pub end: f64,
    pub bank: f64,
    /// The stretches between and beyond the banks.
    pub bays: [(f64, f64); 3],
    /// Free width beside the stairs.
    pub inner: f64,
}

/// Height of the ceiling above the platform.
pub const ROOF: f64 = 3.55;
/// The stretches between and beyond the banks.
pub fn bays(end: f64, bank: f64) -> [(f64, f64); 3] {
    [(-end, -bank - MOUTH), (-bank + MOUTH, bank - MOUTH), (bank + MOUTH, end)]
}

#[allow(clippy::too_many_arguments)]
pub fn fit_out(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, a: f64, z: f64, f: f64, y: f64, plan: &Plan, style: &Style) {
    let dir = b.course.dir;
    let Style { bank, lane, mixed, .. } = *style;
    let (route, id) = (&*b.course.line.code, &*st.stop.code);
    // Stairs with an escalator by the wall: Singeomdan Jungang (6602), Gyeongin National Univ. of
    // Education (34848), Dongsu (6095), Bupyeong-samgeori and Songdo Moonlight Festival Park.
    let mixed = mixed || !crate::material::WEB_LOOK && route == "Ka" && matches!(id, "I108" | "I115" | "I121" | "I122" | "I139");
    let survey = station_survey(route, id);
    let line = Along::new(st.d, dir);
    let at = |t: f64| line.at(t);
    let end = js::min(st.d - a, z - st.d);
    let bays = bays(end, bank);
    let roof = f + ROOF;
    let upper = above_landing(f, y);

    let shafts = [[aprons[0].left, aprons[0].right - lane], [aprons[1].left + lane, aprons[1].right]];
    lid(b, [a, z], [aprons[0].left, aprons[1].right], y + 0.16, &[at(-bank), at(bank)], &shafts, 0x454749);
    // Piers and a beam carry the box between the tracks.
    let axis = (aprons[0].right + aprons[1].left) / 2.;
    let beam = [P(axis - 0.14, y + 0.16), P(axis - 0.14, y - 0.62), P(axis + 0.14, y - 0.62), P(axis + 0.14, y + 0.16)];
    b.sweep(Mat::CEMENT, a, z, &beam, tint(0x8b918b, 1.2), 2., 3.2);
    if style.partition {
        // A wall with windows, seen beside the trains in the front view of the
        // Seohae Line (Ym81vVETkzY). The windows are placed by estimate.
        let wall = tint(0xb3b0a8, 1.25);
        let (pitch, window) = (8.4, 1.5);
        let (lo, hi) = line.run(-end, end);
        for (low, high) in [(-0.41, 1.), (3.1, y - 0.62)] {
            let course = [P3(axis - 0.14, low, 0.8), P(axis - 0.14, high), P(axis + 0.14, high), P3(axis + 0.14, low, 0.8)];
            b.sweep(Mat::CEMENT, lo, hi, &course, wall, 2.4, 2.4);
        }
        for t in js::upto(-end, end - 1e-6, pitch) {
            let l = js::min(pitch - window, end - t);
            b.box_(Mat::CEMENT, at(t + l / 2.), axis, 2.05, 0.28, 2.1, l, wall);
        }
    } else {
        piers(b, &line, axis, y, end);
    }

    for (index, p) in aprons.iter().enumerate() {
        let near = index == 0;
        let s = if near { 1. } else { -1. };
        let edge = if near { p.right } else { p.left };
        let width = p.right - p.left;
        let x = |u: f64| edge - s * u;
        let yaw = s * HALF;
        let detail = platform_details(route, id, if near { dir } else { -dir });
        let color = plan.color.or(detail.tile).or(survey.tile).unwrap_or(0xddd8d1);
        let pale = tint(detail.ceiling.or(survey.ceiling).unwrap_or(0xd0cecb), 0.86 * OWN_GLOW);
        let white = tint(0xe9e8e4, 3.1);
        let side = Side { b, plan, line, x: &x, s, width, f, roof, end, bank, bays, inner: lane };

        side.lining(color);
        if style.hood == Hood::Flat {
            side.flat(a, z, y);
        } else {
            let shade = if style.hood == Hood::Tubes { tint(SILVER, 1.9) } else { white };
            hood(b, a, z, &x, f, roof, y, false, shade, false);
        }
        side.ceiling(style.hood, pale);
        if plan.ads {
            side.adverts();
        }
        let (key, gain, _) = side.skin();
        let granite = plan.wall == Wall::Granite;
        // The block under the stairs is faced like the wall.
        let flank = Flank {
            color: tint(plan.flank.unwrap_or(color), if granite { 1.9 } else { gain * 0.9 }),
            tiles: (plan.wall == Wall::Tile && !plan.slats).then_some(key),
            line: if granite { plan.stripes.first().map(|s| s.2) } else { None },
        };
        for k in [-1., 1.] {
            let cut = if dir * k > 0. && station_hall(&b.course, st).is_some() { hall_sill(f) } else { upper };
            let kind = Access { lane, mixed, flank: (!mixed).then_some(flank), ..Access::new(cut) };
            access(b, &x, width, f, roof, upper, &line.bank(k, bank), white, &kind);
        }
        side.pavement();
        if let Some(post) = &plan.posts {
            side.posts(post, 3.95);
        }

        if route == "Ka" {
            super::ki1_survey::platform(&side, id);
            incheon_platform(&side, id);
        }
        super::ki_survey::platform(&side, id);
        super::ki_south::platform(&side, id);

        let Style { plaque, signs: boards, .. } = style;
        let face = x(width);
        for &t in plaque.at {
            if let Some(back) = plaque.back {
                let key = if plaque.tall { Mat::STEEL } else { Mat::PAINT };
                b.box_(key, at(t), face + s * 0.03, f + plaque.y, 0.06, plaque.h + 0.06, plaque.w + 0.06, back);
            }
            b.face(labels.name_for(!near), at(t), face + s * (0.066 + b.print_gap(at(t))), f + plaque.y, plaque.w, plaque.h, yaw, WHITE, 0.);
        }
        for &t in style.maps {
            b.box_(Mat::RUBBER, at(t), face + s * 0.05, f + 1.62, 0.1, 1.32, 2.7, CHARCOAL);
            b.face(labels.map, at(t), face + s * (0.103 + b.print_gap(at(t))), f + 1.52, 2.6, 0.65, yaw, WHITE, 0.);
            b.box_(Mat::STRIP, at(t), face + s * 0.1, f + 2.18, 0.012, 0.12, 2.6, 0xd9e6e8);
        }
        if plan.atlas {
            for t in [-3.75, 3.75] {
                wall_maps(b, at(t), face, s, f);
            }
        }
        if let Some(c) = plan.strip {
            for t in [-10.94, 10.94] {
                b.box_(Mat::PAINT, at(t), face + s * 0.012, f + 1.72, 0.02, 3.24, 0.36, c);
            }
        }
        if !plan.ledge {
            for &t in style.seats {
                if !super::ki1_survey::bench(b, id, at(t), x(width - 0.36), f) && !super::ki1_north::bench(b, id, at(t), x(width - 0.36), f) && !super::ki1_centre::bench(b, id, at(t), x(width - 0.36), f) && !super::ki1_songdo::bench(b, id, at(t), x(width - 0.36), f) {
                    seat(b, at(t), x(width - 0.36), f);
                }
            }
        }
        // Lit posters, without a trade name.
        for (i, &t) in style.ads.iter().enumerate() {
            b.box_(Mat::STEEL, at(t), face + s * 0.05, f + 1.55, 0.1, 1.5, 1.5, 0x60656a);
            b.face(labels.ads[(i + index * 2) % 4], at(t), face + s * (0.104 + b.print_gap(at(t))), f + 1.55, 1.4, 1.4, yaw, tint(0xffffff, 0.8), 0.);
        }
        for &t in style.fire {
            let d = at(t);
            b.box_(Mat::STEEL, d, face + s * 0.03, f + 1.05, 0.06, 1.6, 0.86, 0xb9bbb9);
            b.box_(Mat::RED, d, face + s * 0.066, f + 1.5, 0.014, 0.2, 0.2, tint(0xb02020, 0.8));
            b.box_(Mat::RUBBER, d + 0.36, face + s * 0.066, f + 1.05, 0.014, 0.12, 0.04, 0x3a3c3d);
            phone_flag(b, d - 0.2, face, s, f + 2.36, true);
        }
        let seohae = route == "Ki";
        if seohae {
            for t in [style.seats[0], style.seats[style.seats.len() - 1]] {
                wire_bin(b, at(t + if t > 0. { 1.7 } else { -1.7 }), x(width - 0.36), f);
            }
        }
        crate::scene::props::placing::platform::under::seohae_wall(b, st, face, s, f);
        for &t in style.vend {
            if super::ki1_north::machine(b, id, [at(t), at(t - 0.94)], x(width - 0.42), s, f)
                || super::ki1_centre::machine(b, id, [at(t), at(t - 0.94)], x(width - 0.42), s, f)
                || super::ki1_songdo::machine(b, id, [at(t), at(t - 0.94)], x(width - 0.42), s, f)
            {
                continue;
            }
            if super::ki1_survey::machine(b, id, [at(t), at(t - 0.94)], x(width - 0.42), s, f) {
                continue;
            }
            b.box_(Mat::PAINT, at(t), x(width - 0.42), f + 0.92, 0.72, 1.84, 0.8, if plaque.tall { 0x3b6da8 } else { 0xeef0ee });
            b.box_(Mat::LIGHT, at(t), x(width - 0.79), f + 1.3, 0.02, 0.84, 0.62, 0xb9cbd6);
        }
        for &t in style.doors {
            if js::abs(t) < end - 0.6 {
                b.box_(Mat::STEEL, at(t), face + s * 0.03, f + 1.05, 0.06, 2.1, 0.98, if plaque.tall { 0xb6b8b6 } else { 0x9b9c9a });
                b.box_(Mat::RUBBER, at(t + 0.36), face + s * 0.07, f + 1.02, 0.03, 0.13, 0.05, 0x2f3133);
            }
        }

        let row = |places: &[f64], u: f64, [w, h, k]: [f64; 3], key: SignKey, dark: u32| {
            for &t in places {
                hang(b, at(t), &x, roof, [u, w, h, k], key, dark);
            }
        };
        // The arrow points to the doors on either face.
        let toward = |v: f64| v * s * b.course.layout_sign(st.d) < 0.;
        let guide = if seohae { seohae_guide } else { incheon1_guide };
        let guides = [-1., 1.].map(|v| guide(b, st, near, toward(v)));
        for &t in boards.platform {
            hang_deep(b, at(t), &x, roof, [2.1, boards.width, f + 2.68, boards.tall], guides, boards.dark, boards.deep);
        }
        // On the Seohae Line the arrow leaves the doors for the stairs.
        let leave = [-1., 1.].map(|v| seohae_exit(b, st, if toward(v) { Way::Left } else { Way::Right }));
        if let (true, [Some(p), Some(q)]) = (seohae, leave) {
            for &t in boards.exit {
                hang_deep(b, at(t), &x, roof, [2.1, super::ki_survey::exit_width(id), f + 2.68, 0.44], [p, q], 0x2b2a26, 0.15);
            }
            if let Some(ahead) = seohae_exit(b, st, Way::Ahead) {
                for t in [-44.2, 44.2].into_iter().filter(|t| js::abs(*t) < end - 1.) {
                    hang(b, at(t), &x, roof, [2.2, 2.6, f + 2.7, 0.44], ahead, 0x2b2a26);
                }
            }
        } else if let (false, Some(key)) = (seohae, incheon1_exit(b, st)) {
            row(boards.exit, 2.2, [1.3, f + 2.68, 0.42], key, 0x2b2a26);
        } else {
            row(boards.exit, 2.3, [2.08, f + 2.68, 0.44], labels.exit, 0xe9c51d);
        }
        row(boards.led, 2., [2.1, f + 2.7, 0.6], labels.led, 0x15171a);
    }
}

/// Emergency telephone flag beside the hydrant, square to the wall: red on
/// Incheon Line 1 (#23123, #1097) and the Seohae Line (#389, #6166), green with
/// a cross on Incheon Line 2 (#23128, #23132). `x` is the face of the wall.
pub fn phone_flag(b: &Batch, d: f64, x: f64, s: f64, h: f64, red: bool) {
    let name = if red { "Emergency phone red" } else { "Emergency phone green" };
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(256., 208., |p, w, k| {
            let white = css("#f4f4f1");
            p.set_fill_style(css(if red { "#b3202c" } else { "#1f8a43" }));
            p.fill_rect(0., 0., w, k);
            p.set_stroke_style(white);
            p.set_line_width(5.);
            if red {
                p.stroke_rect(8., 8., w - 16., k - 16.);
            }
            // Handset.
            let m = if red { 70. } else { 104. };
            p.set_line_width(25.);
            p.set_line_cap(Cap::Round);
            p.begin_path();
            p.arc(154., m, 64., PI * 0.72, PI * 1.28);
            p.stroke();
            p.set_line_width(31.);
            p.begin_path();
            for k in [-1., 1.] {
                p.move_to(112., m + k * 50.);
                p.line_to(128., m + k * 44.);
            }
            p.stroke();
            p.set_fill_style(white);
            if red {
                p.set_text_align(Align::Center);
                p.set_text_baseline(Baseline::Middle);
                p.set_font(seoul(700, 44.));
                p.fill_text("비상전화", w / 2., 170., None);
            } else {
                p.fill_rect(186., 30., 16., 48.);
                p.fill_rect(170., 46., 48., 16.);
            }
        });
        b.kit.sign(name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    b.box_(Mat::PAINT, d, x + s * 0.25, h, 0.44, 0.36, 0.05, 0xe9e9e4);
    for k in [-1., 1.] {
        b.face(key, d + k * (0.027 + b.print_gap(d)), x + s * 0.25, h, 0.42, 0.34, if k > 0. { PI } else { 0. }, WHITE, 0.);
    }
}

/// Clear bag in a ring of steel bars (#389, #516).
pub(crate) fn wire_bin(b: &Batch, d: f64, x: f64, f: f64) {
    let (h, r) = (0.72, 0.25);
    b.pole(Mat::GLASS, d, x, f + h / 2. + 0.03, r - 0.02, h - 0.08, 0xdfe6e6);
    for o in [0.03, h] {
        b.pole(Mat::STEEL, d, x, f + o, r, 0.035, 0xaeb2b2);
    }
    b.pole(Mat::RUBBER, d, x, f + h + 0.012, r - 0.04, 0.012, 0x2c2f31);
    for i in js::range(0., 8.) {
        let t = i * PI / 4.;
        b.box_(Mat::STEEL, d + js::cos(t) * r, x + js::sin(t) * r, f + h / 2., 0.018, h, 0.018, 0xaeb2b2);
    }
}

/// Whether the lamps show in the floor of the station around `d`.
pub fn mirrors(b: &Batch, d: f64) -> bool {
    floor_finish(&b.course.line.code, &b.course.nearest(d).stop.code, false) == GLOSS_PAVING
}

/// Piers between the tracks, under the beam.
pub fn piers(b: &Batch, line: &Along, axis: f64, y: f64, end: f64) {
    for (t, _) in span(-end + 1., end - 1., 4.2) {
        b.box_(Mat::CEMENT, line.at(t), axis, (y - 0.62 - 0.41) / 2., 0.28, y - 0.21, 0.7, tint(0x8b918b, 1.3));
    }
}

/// The wall between the stairs may bend over the platform; beside them it
/// rises straight to the hall above. Distance from the wall, height and light.
const BEND: [[f64; 3]; 7] =
    [[0., 0., 0.7], [0., 2.5, 1.], [0.05, 2.72, 1.02], [0.2, 3., 1.], [0.5, 3.28, 0.96], [1., 3.48, 0.9], [1.36, 3.55, 0.86]];

impl Side<'_> {
    /// Where the top of a curved wall leans in: clear of heads on the first
    /// treads, so not up to the openings.
    fn bends(&self) -> [(f64, f64); 3] {
        let Self { end, bank, .. } = *self;
        [(-end, -bank - RAIL), (-bank + RAIL, bank - RAIL), (bank + RAIL, end)]
    }
    fn at(&self, t: f64) -> f64 {
        self.line.at(t)
    }
    fn beside(&self, t: f64, reach: f64) -> bool {
        js::abs(js::abs(t) - self.bank) < reach
    }

    /// Material of the wall, its light and the size of its picture.
    fn skin(&self) -> (Mat, f64, f64) {
        match self.plan.wall {
            Wall::Tile if self.plan.slats => (slats(self.b), 3.1, 0.36),
            Wall::Tile => (SQUARE_TILE, 3.1, 0.69),
            Wall::Panel => (Mat::PAINT, 2.5, 1.8),
            Wall::Granite => (Mat::GRANITE, 17., 1.8),
        }
    }

    /// Light boxes hang aslant from the row of tubes over the doors (#980,
    /// #29104, #29107). The prints are plain; their size and pitch are estimates.
    fn adverts(&self) {
        const PRINTS: [(&str, &str, &str); 3] = [
            ("Hood advert 1", "#c8323c", "이 자리에 광고를 싣습니다"),
            ("Hood advert 2", "#5a3f8c", "광고 자리 안내"),
            ("Hood advert 3", "#2f6fb0", "승강장 광고 모집"),
        ];
        let &Self { b, x, s, f, end, .. } = self;
        let (tilt, h, u) = (0.32, f + 3.02, 0.86);
        for (t, i) in span(-end + 5., end - 5., 15.2) {
            let (name, ground, text) = PRINTS[(i as i64).rem_euclid(3) as usize];
            let key = mat(name);
            if !b.kit.has(key) {
                let map = canvas_map(1024., 328., |p, w, k| {
                    p.set_fill_style(css(ground));
                    p.fill_rect(0., 0., w, k);
                    p.set_fill_style(css("#ffffff"));
                    p.set_text_align(Align::Center);
                    p.set_text_baseline(Baseline::Middle);
                    p.set_font(seoul(700, 82.));
                    p.fill_text(text, w / 2., k / 2., w - 90.);
                });
                b.kit.sign(name, &Arc::new(map), 0.92);
            }
            b.own_sign(key);
            b.box_r(Mat::STEEL, self.at(t), x(u), h, 0.12, 0.9, 2.62, 0xb9bcbe, 0., 0., s * tilt);
            let (o, k) = (0.064 * js::cos(tilt), 0.064 * js::sin(tilt));
            b.face(key, self.at(t), x(u + o), h - k, 2.5, 0.8, -s * HALF, WHITE, tilt);
        }
    }

    fn lining(&self, color: u32) {
        let &Self { b, plan, line, x, s, width, f, roof, end, bank, .. } = self;
        let (key, gain, repeat) = self.skin();
        let granite = plan.wall == Wall::Granite;
        let shade = if granite { stone(color, gain) } else { tint(color, gain) };
        let back = x(width);
        let straight = |(lo, hi): (f64, f64)| {
            let points = [P3(back, f, 0.62), P3(back, f + 0.9, 0.86), P3(back, f + 2.2, 1.02), P3(back, roof, 0.84)];
            b.sweep(key, lo, hi, &points, shade, repeat, 2.4);
        };
        let whole = line.run(-end, end);
        if plan.curved {
            for (from, to) in self.bends() {
                let (lo, hi) = line.run(from, to);
                b.sweep(key, lo, hi, &BEND.map(|[u, h, light]| P3(x(width - u), f + h, light)), shade, repeat, 2.4);
            }
            for k in [-1., 1.] {
                straight(line.run(k * (bank - RAIL), k * (bank + RAIL)));
                // The gable where the bend ends.
                for t in [bank - RAIL, bank + RAIL] {
                    b.box_(Mat::PAINT, self.at(k * t), x(width - 0.68), f + 3.27, 1.36, 0.56, 0.04, shade);
                }
            }
        } else {
            straight(whole);
        }
        let (lo, hi) = whole;
        b.sweep(Mat::GRANITE, lo, hi, &[P(back + s * 0.03, f), P(back + s * 0.03, f + 0.13), P(back, f + 0.13)], 0x343536, 1., 3.2);
        for &(h, k, c) in plan.stripes {
            let (key, gain) = if granite { (Mat::PAINT, 2.6) } else { (key, gain) };
            b.sweep(key, lo, hi, &[P(back + s * 0.01, f + h), P(back + s * 0.01, f + h + k)], tint(c, gain), repeat, 2.4);
        }
        if let Some((h, c)) = plan.dado {
            let points = [P(back + s * 0.02, f + 0.13), P(back + s * 0.02, f + h), P(back, f + h)];
            b.sweep(Mat::GRANITE, lo, hi, &points, stone(c, 10.), 1.8, 2.4);
        }
        if plan.wall != Wall::Tile {
            let skin = back + s * 0.012;
            let (row, column) = if granite {
                (0.6, 1.2)
            } else if !plan.stripes.is_empty() {
                (1.1, 2.4)
            } else {
                (0.9, 1.8)
            };
            for h in js::upto(row, if plan.curved { 2.5 } else { 3.4 }, row) {
                b.sweep(Mat::BASE, lo, hi, &[P(skin, f + h), P(skin, f + h + 0.01)], JOINT, 1., 3.2);
            }
            let top = if plan.curved { 2.5 } else { 3.55 };
            if plan.motif != Some(Motif::Arcs) {
                for (t, _) in span(-end + 0.2, end - 0.2, column) {
                    b.box_(Mat::BASE, self.at(t), skin, f + top / 2., 0.01, top, 0.009, JOINT);
                }
            }
        }
        if let Some(c) = plan.pier {
            for (t, _) in span(-end + 4.2, end - 1., 8.4) {
                b.box_(Mat::GRANITE, self.at(t), x(width) + s * 0.02, (f + roof) / 2., 0.04, roof - f, 0.8, stone(c, 14.));
            }
        }
        if plan.ledge {
            let free = |t: f64| js::abs(js::abs(t) - bank) > MOUTH + 1.;
            for (t, _) in span(-end + 1.05, end - 1.05, 2.1) {
                // It stops at doors and hydrants.
                if !free(t - 1.) || !free(t + 1.) || [-20.3, 21.6, -70.4, 70.4, 5.6].iter().any(|v| js::abs(v - t) < 1.6) {
                    continue;
                }
                b.box_(Mat::GRANITE, self.at(t), x(width - 0.2), f + 0.21, 0.4, 0.42, 2.08, stone(0xb7b5b6, 6.));
                b.box_(Mat::GRANITE, self.at(t), x(width - 0.21), f + 0.44, 0.43, 0.05, 2.1, stone(0xc3c1c2, 6.));
            }
        }
        if let Some(motif) = plan.motif {
            self.motif(motif, key, gain, repeat);
        }
    }

    fn motif(&self, motif: Motif, key: Mat, gain: f64, repeat: f64) {
        let &Self { b, plan, line, x, s, width, f, end, .. } = self;
        let at = |t: f64| self.at(t);
        let back = x(width);
        let free = |t: f64| js::abs(js::abs(t) - self.bank) > if plan.curved { RAIL } else { MOUTH } + 1.;
        let face = |t: f64, h: f64, l: f64, k: f64, c: u32| {
            b.box_(Mat::PAINT, at(t), back + s * 0.008, f + h, 0.008, k, l, tint(c, gain));
        };
        match motif {
            Motif::Drip => {
                for (t, i) in span(-end + 2., end - 3., 11.5) {
                    if !free(t) || !free(t + 1.6) {
                        continue;
                    }
                    // Blue tiles hang from the ceiling in columns of uneven length.
                    for j in js::range(0., 10.) {
                        let l = 0.46 + (j * j * 5. + i * i * 3. + j * 7.) % 8. * 0.23;
                        face(t + j * 0.1725, 3.45 - l / 2., 0.155, l, 0x7fa9cf);
                    }
                }
            }
            Motif::Crosses => {
                for (t, _) in span(-end + 2., end - 3., 8.28) {
                    if !free(t - 1.3) || !free(t + 1.3) {
                        continue;
                    }
                    for j in js::range(0., 14.) {
                        for k in [-1., 1.] {
                            if j != 6. || k > 0. {
                                face(t + k * (j - 6.) * 0.17, 3.2 - j * 0.21, 0.17, 0.21, 0x9c4a3c);
                            }
                        }
                    }
                }
            }
            Motif::Tees => {
                let blue = 0x5d80cf;
                for (t, _) in span(-end + 2., end - 3., 8.28) {
                    if !free(t - 2.7) || !free(t + 2.7) {
                        continue;
                    }
                    for (j, l) in js::range(0., 4.).zip([1.72, 1.38, 1.04, 0.69]) {
                        face(t, 2.93 - j * 0.21, l, 0.2, blue);
                    }
                    for j in js::range(0., 4.) {
                        face(t, 2. - j * 0.27, 0.35, 0.17, blue);
                    }
                    // Two short ladders at the sides.
                    for k in [-1., 1.] {
                        for u in [1.12, 1.42, 1.72] {
                            face(t + k * u, 2.93, 0.17, 0.2, blue);
                        }
                        for j in js::range(0., 4.) {
                            face(t + k * 2.6, 2.93 - j * 0.31, 0.17, 0.2, blue);
                        }
                    }
                }
            }
            Motif::Steps => {
                for (t, _) in span(-end + 1., end - 3., 5.52) {
                    if !free(t) || !free(t + 2.6) {
                        continue;
                    }
                    for j in js::range(0., 12.) {
                        face(t + j * 0.23, 2.9 - j * 0.23, 0.23, 0.23, 0x6ba3cc);
                    }
                }
            }
            Motif::Plaid => {
                // Slate-coloured courses cross the white field.
                let slate = tint(0x767c80, gain);
                let (lo, hi) = line.run(-end, end);
                for h in js::upto(0.46, 3.4, 0.92) {
                    b.sweep(key, lo, hi, &[P(back + s * 0.008, f + h), P(back + s * 0.008, f + h + 0.115)], slate, repeat, 2.4);
                }
                for (t, _) in span(-end + 0.3, end - 0.3, 0.92) {
                    if free(t) {
                        b.box_(Mat::PAINT, at(t), back + s * 0.009, f + 1.77, 0.006, 3.5, 0.1, slate);
                    }
                }
            }
            Motif::Deltas => {
                // Navy triangles rest on the band; a slim dark post carrying a bowl
                // lamp stands at the foot of each (Bupyeong).
                let p = |t: f64, h: f64| b.coord(at(t), back + s * 0.012, f + h);
                for (t, _) in span(-end + 2., end - 2., 4.5) {
                    if !free(t) || !free(t + 1.3) || !free(t - 1.3) {
                        continue;
                    }
                    b.quad(Mat::PAINT, p(t - 0.3, 2.06), p(t + 0.3, 2.06), p(t + 1.25, 3.2), p(t - 1.25, 3.2), tint(NAVY, 1.3), 1.);
                    b.pole(Mat::GRANITE, at(t), x(width - 0.14), f + 1.35, 0.14, 2.7, 0x4a4648);
                    b.pole(Mat::LAMP, at(t), x(width - 0.14), f + 2.79, 0.2, 0.13, 0xffe9c4);
                }
            }
            Motif::Arcs | Motif::Bows => {
                // Upright panels along the bent wall, in turn.
                let panels = |from: f64, tones: &mut dyn Iterator<Item = (f64, u32)>| {
                    let mut t = from;
                    for (l, c) in tones {
                        let (lo, hi) = line.run(t, t + l);
                        let points = BEND.map(|[u, h, _]| P(x(width - u - 0.012), f + js::max(0.14, h - 0.012)));
                        b.sweep(Mat::PAINT, lo, hi, &points, tint(c, gain), 1., 2.4);
                        t += l;
                    }
                };
                if motif == Motif::Arcs {
                    let pitch = (plan.tones.len() as f64 + 1.) * 1.15;
                    for (t, _) in span(-end + 1., end - 3., pitch) {
                        if free(t) && free(t + pitch - 1.15) {
                            panels(t, &mut plan.tones.iter().map(|&c| (1.15, c)));
                        }
                    }
                    return;
                }
                // Ganseogogeori: grey strips frame a pink one, split by a dark
                // slot under a brass bowl (#6099, #18937).
                for (t, _) in span(-end + 1., end - 3., 6.9) {
                    if !free(t) || !free(t + 1.9) {
                        continue;
                    }
                    panels(t, &mut [(0.55, 0xaeb0b0), (0.8, 0xdba38d), (0.55, 0xaeb0b0)].into_iter());
                    let m = at(t + 0.95);
                    b.box_(Mat::RUBBER, m, x(width - 0.02), f + 1.36, 0.02, 2.4, 0.06, 0x33291d);
                    b.pole(Mat::STEEL, m, x(width - 0.07), f + 2.5, 0.075, 0.16, 0x7b6335);
                }
            }
        }
    }

    /// Flat hood of the later stations: plain panels up to the ceiling.
    pub fn flat(&self, a: f64, z: f64, y: f64) {
        let &Self { b, x, f, roof, end, .. } = self;
        let sill = f + 3.21;
        b.sweep(Mat::BASE, a, z, &[P3(x(0.05), sill, 0.4), P3(x(0.05), y + 0.16, 0.3)], 0x9b9d9e, 1., 3.2);
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P3(x(0.312), f + 2.905, 0.8), P3(x(0.314), sill, 0.86), P3(x(0.322), roof, 1.)],
            tint(0xd2d2d0, 3.),
            1.,
            3.2,
        );
        for (t, _) in span(-end + 0.5, end - 0.5, 2.1) {
            let p = |t: f64, u: f64, h: f64| b.coord(self.at(t), x(u), h);
            let (lo, hi) = (t - 0.007, t + 0.007);
            b.quad(Mat::BASE, p(lo, 0.306, sill), p(hi, 0.306, sill), p(hi, 0.326, roof), p(lo, 0.326, roof), JOINT, 1.);
        }
    }

    pub fn ceiling(&self, style: Hood, pale: Color) {
        let &Self { b, plan, line, x, width, roof, end, bays, inner, .. } = self;
        let at = |t: f64| self.at(t);
        let from = match style {
            Hood::Flat => 0.32,
            Hood::Cove => 0.98,
            Hood::Tubes => 0.62,
        };
        let deep = if plan.curved { width - 1.36 } else { width };
        let lit = |(lo, hi): (f64, f64), u: f64, v: f64| {
            b.sweep(Mat::LIGHT, lo, hi, &[P3(x(u), roof, 0.8), P3(x((u + v) / 2.), roof, 1.), P3(x(v), roof, 0.82)], pale, 1., 2.1);
        };
        let whole = line.run(-end, end);
        lit(whole, from, inner);
        for (p, q) in bays {
            lit(line.run(p, q), inner, deep);
        }
        if plan.curved {
            for t in [-1., 1.].into_iter().flat_map(|k| [-1., 1.].map(|o| (k * self.bank + o * MOUTH, k * self.bank + o * RAIL))) {
                lit(line.run(t.0, t.1), deep, width);
            }
        }
        let across = |t: f64| if self.beside(t, MOUTH) { inner } else { deep };
        if let Some((u, edge, color)) = plan.middle {
            let shade = tint(color, 0.8 * OWN_GLOW);
            let v = deep - edge;
            let sheet = |(lo, hi): (f64, f64), l: f64, r: f64| {
                b.sweep(Mat::LIGHT, lo, hi, &[P(x(l), roof - 0.004), P(x(r), roof - 0.004)], shade, 1., 2.1);
            };
            // Narrow slats run along the platform on both sides.
            let slat = |(lo, hi): (f64, f64), q: f64| {
                b.sweep(Mat::PAINT, lo, hi, &[P(x(q), roof - 0.006), P(x(q + 0.014), roof - 0.006)], 0x8b8f8b, 1., 3.2);
            };
            sheet(whole, u, js::min(inner, v));
            if v > inner {
                for (p, q) in bays {
                    sheet(line.run(p, q), inner, v);
                }
            }
            for q in js::upto(from + 0.17, u, 0.17) {
                slat(whole, q);
            }
            for u in js::upto(v + 0.17, deep, 0.17) {
                for (p, q) in bays {
                    slat(line.run(p, q), u);
                }
            }
        }
        let seam = plan.trim.unwrap_or(0x77797a);
        let thick = if plan.trim.is_some() { 0.05 } else { 0.012 };
        match plan.ceiling {
            Ceiling::Panel => {
                // The coloured field has its own joints.
                let (start, stop) = plan.middle.map_or((from, deep), |(u, edge, _)| (u, deep - edge));
                for u in js::upto(1.2, deep, 1.2) {
                    if plan.middle.is_some() && (u < start || u > stop) {
                        continue;
                    }
                    let line_ = |(lo, hi): (f64, f64)| {
                        b.sweep(Mat::PAINT, lo, hi, &[P(x(u), roof - 0.006), P(x(u + thick), roof - 0.006)], seam, 1., 3.2);
                    };
                    if u < inner {
                        line_(whole);
                    } else {
                        for (p, q) in bays {
                            line_(line.run(p, q));
                        }
                    }
                }
                for (t, _) in span(-end + 0.3, end - 0.3, 1.2) {
                    let (from, v) = (start, js::min(across(t), stop));
                    let e = thick / 2.;
                    let p = |t: f64, u: f64| b.coord(at(t), x(u), roof - 0.007);
                    b.quad(Mat::PAINT, p(t - e, from), p(t + e, from), p(t + e, v), p(t - e, v), seam, 1.);
                }
            }
            Ceiling::Slats => {
                // Narrow metal strips lie across the platform with open joints.
                for (t, _) in span(-end + 0.1, end - 0.1, 0.46) {
                    let v = across(t);
                    b.box_(Mat::RUBBER, at(t), x((from + v) / 2.), roof - 0.004, v - from, 0.006, 0.035, 0x55534e);
                }
            }
            Ceiling::Domes | Ceiling::Coffers => {
                for (t, i) in span(-end + 0.6, end - 0.6, 1.2) {
                    let v = across(t);
                    b.box_(Mat::PAINT, at(t + 0.6), x((from + v) / 2.), roof - 0.005, v - from, 0.008, 0.014, seam);
                    for u in js::upto(1.55, v - 0.4, 1.2) {
                        if plan.ceiling == Ceiling::Domes {
                            // Raised rings of two sizes alternate.
                            let r = if (i + js::round(u)) % 2. != 0. { 0.44 } else { 0.27 };
                            for (k, h, c) in [(1., 0.012, tint(0xb3a78e, 0.86 * OWN_GLOW)), (0.72, 0.018, pale)] {
                                plate(b, Mat::LIGHT, at(t), x(u), r * k, roof - h, c);
                            }
                            continue;
                        }
                        let p = |o: f64, q: f64, h: f64| b.coord(at(t) + o, x(u) + q, roof - h);
                        for (e, h, c) in [(0.46, 0.012, tint(0xb3a482, 0.86 * OWN_GLOW)), (0.38, 0.018, pale)] {
                            b.quad(Mat::LIGHT, p(-e, -e, h), p(e, -e, h), p(e, e, h), p(-e, e, h), c, 1.);
                        }
                    }
                }
            }
        }
        if let Some(field) = plan.field {
            let yellow = field == YELLOW_FIELD;
            for (t, i) in span(-end + 2., end - 3., if yellow { 2.4 } else { 4.8 }) {
                let odd = i % 2. != 0.;
                let (wide, u) = if yellow {
                    (1.2, 4.75)
                } else if odd {
                    (0.6 + 0.6, 2.95)
                } else {
                    (0.6, 4.1)
                };
                if self.beside(t, MOUTH) && u + 0.6 > inner {
                    continue;
                }
                b.box_(Mat::LIGHT, at(t), x(u), roof - 0.009, 1.18, 0.01, wide, tint(field, 0.8 * OWN_GLOW));
            }
        }
        // Drums of polished steel, one between every three lights (#2038, #6117).
        if let Some(u) = plan.drums {
            for (t, _) in span(-end + 5., end - 5., 8.4) {
                if u > inner - 0.4 && self.beside(t, MOUTH + 0.8) {
                    continue;
                }
                b.pole(Mat::STEEL, at(t), x(u), roof - 0.15, 0.42, 0.3, 0xb9bab6);
                b.pole(Mat::RUBBER, at(t), x(u), roof - 0.306, 0.33, 0.012, 0x55564f);
            }
        }
        let (lo, hi) = whole;
        if style == Hood::Cove {
            // One unbroken diffuser fills the gap between hood and ceiling.
            b.sweep(Mat::STRIP, lo, hi, &[P(x(0.62), roof + 0.02), P(x(0.94), roof + 0.02)], 0xffffff, 1., 3.2);
            let lip = [P(x(0.94), roof + 0.02), P(x(0.94), roof - 0.012), P(x(0.98), roof - 0.012), P(x(0.98), roof)];
            b.sweep(Mat::PAINT, lo, hi, &lip, 0xd9dad9, 1., 3.2);
        }
        if style == Hood::Tubes {
            // Twin tubes run along the head of the rounded hood.
            let tray = [P(x(0.6), roof - 0.05), P(x(0.6), roof - 0.1), P(x(0.86), roof - 0.1), P(x(0.86), roof)];
            b.sweep(Mat::STEEL, lo, hi, &tray, 0x8d8f90, 1., 3.2);
            for u in [0.65, 0.75] {
                b.sweep(Mat::STRIP, lo, hi, &[P(x(u), roof - 0.106), P(x(u + 0.055), roof - 0.106)], 0xffffff, 1., 3.2);
            }
            for (t, _) in span(-end + 0.7, end - 0.7, 1.4) {
                b.box_(Mat::STEEL, at(t), x(0.73), roof - 0.1, 0.26, 0.03, 0.07, 0x7b7d7e);
            }
        }
        for &(kind, u, pitch) in plan.lamps {
            if u > deep - 0.4 {
                continue;
            }
            for (t, _) in span(-end + 0.8, end - 0.8, pitch) {
                if u > inner - 0.3 && self.beside(t, MOUTH + 0.8) {
                    continue;
                }
                let (d, q) = (at(t), x(u));
                match kind {
                    Lamp::Disc => b.pole(Mat::LAMP, d, q, roof - 0.008, 0.11, 0.02, 0xf4f6ff),
                    Lamp::Square => {
                        b.box_(Mat::STEEL, d, q, roof - 0.01, 0.64, 0.02, 0.64, 0xc6c8c8);
                        b.box_(Mat::LAMP, d, q, roof - 0.024, 0.57, 0.012, 0.57, 0xeef3ff);
                    }
                    Lamp::Short => tubes(b, d, q, roof, 0.62, false),
                    Lamp::Cross | Lamp::Long => tubes(b, d, q, roof, 1.24, kind == Lamp::Cross),
                }
            }
        }
        if style == Hood::Cove {
            for (t, _) in span(-end + 2., end - 2., 5.6) {
                for u in [1.75, 4.35] {
                    if u < inner || !self.beside(t, MOUTH + 0.6) {
                        for (r, h, c) in [(0.3, 0.014, 0x8e9092), (0.24, 0.02, 0xd8d9d8), (0.13, 0.026, 0x9b9d9e)] {
                            plate(b, Mat::PAINT, at(t), x(u), r, roof - h, Color::of(c));
                        }
                    }
                }
            }
            return;
        }
        // A square grille hangs between each two of the short lights (#23126).
        let short = plan.lamps.iter().find(|l| l.0 == Lamp::Short);
        for (t, _) in span(-end + 3., end - 3., short.map_or(8.4, |l| l.2)) {
            if plan.cowls {
                cowl(b, at(t + 1.9), x(1.9), roof);
                continue;
            }
            if let Some(&(_, u, pitch)) = short {
                let d = at(t + pitch / 2.);
                b.box_(Mat::STEEL, d, x(u), roof - 0.012, 0.42, 0.02, 0.42, 0xb5b7b6);
                for i in js::range(0., 4.) {
                    b.box_(Mat::RUBBER, d, x(u - 0.15 + i * 0.1), roof - 0.024, 0.035, 0.008, 0.36, 0x3b3d3e);
                }
                continue;
            }
            b.box_(Mat::STEEL, at(t + 1.9), x(1.7), roof - 0.012, 0.62, 0.02, 0.62, 0xb5b7b6);
            for i in js::range(0., 4.) {
                b.box_(Mat::RUBBER, at(t + 1.9), x(1.48 + i * 0.147), roof - 0.024, 0.05, 0.008, 0.54, 0x3b3d3e);
            }
        }
    }

    /// Gives the distance, the lateral place and the radius of each, with its foot.
    pub fn posts(&self, post: &Post, u: f64) -> Vec<[f64; 3]> {
        let foot = match post.kind {
            Kind::Tile | Kind::Chamfer => 0.63,
            Kind::Enamel => 0.57,
            Kind::Panel => 0.48,
            Kind::Mosaic => 0.52,
        };
        let mut stands = vec![];
        let &Self { b, x, f, roof, end, .. } = self;
        let q = x(u);
        let h = roof - f;
        let skirt = |key: Mat, r: f64, c: u32| move |d: f64| b.pole(key, d, q, f + 0.07, r, 0.14, c);
        // Tiles need facets as wide as two of them; the joints then stay true.
        let drum = |d: f64, r: f64, lo: f64, hi: f64, color: u32| {
            let n = if post.bond {
                18.
            } else if post.zigzag.is_some() {
                12.
            } else {
                11.
            };
            let p = |i: f64, k: f64| {
                let turn = 2. * PI * i / n;
                b.coord(d + js::cos(turn) * r, q + js::sin(turn) * r, f + k)
            };
            for i in js::range(0., n) {
                b.quad(
                    if post.bond { mat("wall-brick") } else { SQUARE_TILE },
                    p(i, lo),
                    p(i + 1., lo),
                    p(i + 1., hi),
                    p(i, hi),
                    tint(color, 3. * post.dim),
                    if post.bond {
                        0.426
                    } else if post.fine {
                        0.345
                    } else {
                        0.69
                    },
                );
            }
        };
        for i in js::range_to(-8., 8.) {
            let t = i * 8.4;
            let d = self.at(t);
            if js::abs(t) > end - 3. || self.beside(t, RAIL + 1.3) || post.few && !self.beside(t, RAIL + 1.3 + 8.4) {
                continue;
            }
            stands.push([d, q, foot]);
            if let Some(halo) = post.halo {
                round_plate(b, Mat::GRANITE, d, q, 1.3, f + 0.005, stone(halo, 4.6));
                round_plate(b, Mat::GRANITE, d, q, 0.96, f + 0.008, stone(0xaca7a1, 4.6));
            }
            if post.crown {
                round_plate(b, Mat::PAINT, d, q, 1.12, roof - 0.034, tint(0xb9bab8, 1.7));
            }
            match post.kind {
                Kind::Tile => {
                    drum(d, 0.61, 0., h, post.color);
                    for &(o, k, c) in post.stripes {
                        drum(d, 0.617, o, o + k, c);
                    }
                    if let Some(blue) = post.zigzag {
                        // The band rises over two facets and falls over the next two.
                        for i in 0..12 {
                            let p = |j: usize, k: f64| {
                                let turn = PI * j as f64 / 6.;
                                b.coord(d + js::cos(turn) * 0.618, q + js::sin(turn) * 0.618, f + k)
                            };
                            let lo = [0.4, 0.85, 1.3, 0.85][i % 4];
                            let hi = [0.85, 1.3, 0.85, 0.4][i % 4];
                            let band = tint(blue, 3. * post.dim);
                            b.quad(SQUARE_TILE, p(i, lo), p(i + 1, hi), p(i + 1, hi + 0.26), p(i, lo + 0.26), band, 0.345);
                        }
                    }
                    let key = if post.base.is_some() { Mat::STEEL } else { Mat::GRANITE };
                    skirt(key, 0.63, post.base.unwrap_or(0x2f3031))(d);
                }
                Kind::Enamel => {
                    b.pole(Mat::PAINT, d, q, f + h / 2., 0.55, h, tint(post.color, 2.5));
                    let key = if post.base.is_some() { Mat::STEEL } else { Mat::GRANITE };
                    skirt(key, 0.57, post.base.unwrap_or(0x2f3031))(d);
                    if post.rings {
                        let rings: &[f64] = if post.sash.is_some() { &[1.1, 2.2, 2.86] } else { &[0.95, 2.55] };
                        for o in rings {
                            band(b, Mat::STEEL, d, q, f + o - 0.035, f + o + 0.035, 0.575, 0xc3c5c5);
                        }
                    } else {
                        for o in [0.9, 1.8, 2.7] {
                            band(b, Mat::BASE, d, q, f + o - 0.006, f + o + 0.006, 0.575, JOINT);
                        }
                    }
                    if let Some(sash) = post.sash {
                        b.pole(Mat::PAINT, d, q, f + 2.53, 0.556, 0.62, tint(sash, 2.6));
                    }
                }
                Kind::Chamfer => {
                    // Stone posts of the City Hall platform: cut corners, a violet drum
                    // above the shaft and globes on brackets.
                    let (e, g, top) = (0.52, 0.3, 2.95);
                    let ring = [[-e, -g], [-g, -e], [g, -e], [e, -g], [e, g], [g, e], [-g, e], [-e, g]];
                    let p = |i: usize, k: f64, o: f64| b.coord(d + ring[i % 8][0] * o, q + ring[i % 8][1] * o, f + k);
                    for i in 0..8 {
                        b.quad(Mat::GRANITE, p(i, 0., 1.), p(i + 1, 0., 1.), p(i + 1, top, 1.), p(i, top, 1.), stone(post.color, 14.), 1.);
                        for k in [0.7, 1.45, 2.2] {
                            let o = 1.004;
                            b.quad(Mat::BASE, p(i, k, o), p(i + 1, k, o), p(i + 1, k + 0.016, o), p(i, k + 0.016, o), JOINT, 1.);
                        }
                    }
                    skirt(Mat::GRANITE, 0.63, 0x2f3031)(d);
                    b.pole(Mat::PAINT, d, q, f + (top + h) / 2., 0.47, h - top, tint(0x6a5f70, 1.6));
                    for k in [-1., 1.] {
                        b.box_(Mat::RUBBER, d + k * 0.64, q, f + 2.42, 0.05, 0.05, 0.26, 0x2c2e30);
                        globe(b, d + k * 0.72, q, f + 2.6, 0.16);
                    }
                }
                Kind::Panel => {
                    b.box_(Mat::PAINT, d, q, f + h / 2., 0.92, h, 0.92, tint(post.color, 2.5));
                    b.box_(Mat::GRANITE, d, q, f + 0.065, 0.96, 0.13, 0.96, post.base.unwrap_or(0x343536));
                    if let Some(sash) = post.sash {
                        b.box_(Mat::PAINT, d, q, f + 2.8, 0.93, 0.42, 0.93, tint(sash, 2.6));
                    }
                    if post.rings {
                        for o in [1.3, 2.57, 3.03] {
                            b.box_(Mat::STEEL, d, q, f + o, 0.945, 0.05, 0.945, 0xc3c5c5);
                        }
                    } else {
                        for o in [0.9, 1.8, 2.7] {
                            b.box_(Mat::BASE, d, q, f + o, 0.928, 0.01, 0.928, JOINT);
                        }
                    }
                }
                Kind::Mosaic => {
                    let p = |o: f64, u: f64, g: f64| b.coord(d + o, q + u, f + g);
                    let glass = tint(post.color, post.dim);
                    let key = mosaic(b);
                    for k in [-1., 1.] {
                        let k = k * 0.5;
                        b.quad(key, p(-0.5, k, 0.), p(0.5, k, 0.), p(0.5, k, h), p(-0.5, k, h), glass, MOSAIC_PITCH);
                        b.quad(key, p(k, -0.5, 0.), p(k, 0.5, 0.), p(k, 0.5, h), p(k, -0.5, h), glass, MOSAIC_PITCH);
                    }
                    b.box_(Mat::GRANITE, d, q, f + 0.07, 1.04, 0.14, 1.04, 0x2f3031);
                }
            }
        }
        stands
    }

    pub fn pavement(&self) {
        let &Self { b, plan, x, width, f, end, bank, inner, .. } = self;
        let at = |t: f64| self.at(t);
        let wide = |t: f64| if self.beside(t, RAIL) { inner } else { width };
        let gloss = mirrors(b, at(0.));
        let key = if gloss { GLOSS_PAVING } else { Mat::GRANITE };
        let shade = |c: u32, gain: f64| if gloss { crate::geom::color(c) } else { stone(c, gain) };
        let tile = |t: f64, u: f64, w: f64, l: f64, c: u32| {
            b.box_(key, at(t), x(u), f + 0.004, w, 0.007, l, shade(c, 4.));
        };
        // Diamonds of pinkish stone, about four slabs each.
        let gem = |t: f64, u: f64, e: f64, c: u32| {
            let p = |o: f64, q: f64| b.coord(at(t) + o, x(u) + q, f + 0.006);
            b.quad(key, p(-e, 0.), p(0., e), p(e, 0.), p(0., -e), shade(c, 4.8), 1.);
        };
        let dark = plan.inlay;
        match plan.floor {
            None => {}
            Some(Floor::Bars) => {
                for (t, _) in span(-end + 1., end - 1., 4.8) {
                    let w = wide(t);
                    tile(t, (w + 0.95) / 2., w - 0.95, 0.3, dark);
                }
            }
            Some(Floor::Bands) => {
                for (t, _) in span(-end + 4., end - 2., 9.) {
                    // Next to a doorway the band stops at the warning tiles.
                    // Elsewhere it meets the screens (Commons, Siheung Neunggok 02).
                    let w = wide(t);
                    let from = if beside_door(&b.course, t, 1.05) { 0.8 } else { 0.16 };
                    tile(t, (w + from) / 2., w - from, 0.3, 0x3a393b);
                }
            }
            Some(Floor::Studs) => {
                for (t, i) in span(-end + 1., end - 1., 1.2) {
                    let odd = if i % 2. != 0. { 1. } else { 0. };
                    for u in js::upto(1.5 + odd * 0.6, wide(t) - 0.2, 1.2) {
                        tile(t, u, 0.1, 0.1, dark);
                    }
                }
            }
            Some(Floor::Diamonds) => {
                for (t, _) in span(-end + 1.5, end - 1.5, 1.8) {
                    for u in std::iter::successors(Some(1.9), |u| Some(u + 1.8)).take_while(|u| u + 0.88 < wide(t)) {
                        gem(t, u, 0.88, 0xb79c8f);
                    }
                }
            }
            Some(Floor::Gems) => {
                for (t, i) in span(-end + 2., end - 2., 3.6) {
                    let u = if i % 2. != 0. { 2.2 } else { 4.3 };
                    if u + 0.7 < wide(t) {
                        gem(t, u, 0.7, 0x7d4f47);
                    }
                }
            }
            Some(Floor::Chips) => {
                // Single grey slabs, scattered.
                for (t, i) in span(-end + 1., end - 1., 1.8) {
                    let u = 1.5 + js::abs(i * 7.) % 8. * 0.6;
                    if u + 0.3 < wide(t) {
                        tile(t, u, 0.3, 0.6, if js::abs(i) % 3. != 0. { 0xb5b2ad } else { 0x6f6c6a });
                    }
                }
            }
            Some(Floor::Shards) => {
                for (t, i) in span(-end + 1., end - 1., 1.2) {
                    let u = 1.6 + js::abs(i * 5.) % 7. * 0.6;
                    let (e, o) = (0.3, if i % 2. != 0. { 1. } else { -1. });
                    if u + e > wide(t) - 0.1 {
                        continue;
                    }
                    let p = |d: f64, q: f64| b.coord(at(t) + d, x(u) + q, f + 0.006);
                    let c = if js::abs(i) % 3. != 0. { 0xb58f80 } else { 0x625c58 };
                    b.quad(key, p(-e, -e * o), p(e, -e * o), p(0., e * o), p(0., e * o), shade(c, 4.8), 1.);
                }
            }
            Some(Floor::Patches) => {
                for (t, i) in span(-end + 1., end - 1., 1.8) {
                    let odd = if i % 2. != 0. { 1.2 } else { 0. };
                    for u in js::upto(1.7 + odd, wide(t) - 0.3, 2.4) {
                        tile(t, u, 0.6, 0.6, dark);
                    }
                }
            }
            Some(Floor::Lanes) => {
                let (lo, hi) = self.line.run(-end, end);
                for u in [1.75, 2.85] {
                    b.sweep(key, lo, hi, &[P(x(u), f + 0.004), P(x(u + 0.6), f + 0.004)], shade(dark, 4.), 0.6, 3.2);
                }
                let (lo, hi) = self.line.run(-bank + 15., bank - 15.);
                b.sweep(Mat::RIBS, lo, hi, &[P(x(2.45), f + 0.009), P(x(2.75), f + 0.009)], 0xf6ecdc, 0.3, 3.2);
            }
        }
        // A ribbed line passes the stairs on the side of the doors (Choji: Commons,
        // 20260905 서해선 초지역 승강장 원시 방면). The middle of the platform has none.
        if let Some(lane) = plan.lane {
            for k in [-1., 1.] {
                let (lo, hi) = self.line.run(k * (bank - 13.7), k * (bank + 14.4));
                b.sweep(Mat::RIBS, lo, hi, &[P(x(lane - 0.15), f + 0.009), P(x(lane + 0.15), f + 0.009)], 0xf6ecdc, 0.3, 3.2);
            }
        }
        // Tactile lines before the first treads.
        for k in [-1., 1.] {
            for j in [-1., 1.] {
                let t = k * (bank + j * 13.4 + if j > 0. { 0.7 } else { 0. });
                b.box_(Mat::BUMPS, at(t), x((inner + width) / 2.), f + 0.0105, width - inner - 0.2, 0.025, 0.3, WHITE);
            }
        }
    }
}

/// A flat round plate of sixteen sides, on the floor or below the ceiling.
fn round_plate(b: &Batch, key: Mat, d: f64, x: f64, r: f64, h: f64, c: Color) {
    let p = |i: usize| {
        let turn = PI * i as f64 / 8.;
        b.coord(d + js::cos(turn) * r, x + js::sin(turn) * r, h)
    };
    for i in 0..7 {
        b.quad(key, p(i), p(i + 1), p(14 - i), p(15 - i), c, 1.);
    }
}

/// A flat eight-sided plate below the ceiling.
pub fn plate(b: &Batch, key: Mat, d: f64, x: f64, e: f64, h: f64, c: Color) {
    let g = e * 0.414;
    let p = |o: f64, q: f64| b.coord(d + o, x + q, h);
    b.quad(key, p(-e, -g), p(-g, -e), p(g, -e), p(e, -g), c, 1.);
    b.quad(key, p(-e, -g), p(e, -g), p(e, g), p(-e, g), c, 1.);
    b.quad(key, p(-e, g), p(e, g), p(g, e), p(-g, e), c, 1.);
}

/// A round air outlet: rings round a dark gap (#1058, #4287).
pub fn cowl(b: &Batch, d: f64, x: f64, roof: f64) {
    for (r, h, c) in [(0.32, 0.012, 0xb9bbbb), (0.27, 0.018, 0x4a4c4d), (0.24, 0.024, 0xd5d6d5)] {
        round_plate(b, Mat::PAINT, d, x, r, roof - h, Color::of(c));
    }
}

/// Whether a doorway of the stopped train lies within reach of t metres.
fn beside_door(c: &Course, t: f64, reach: f64) -> bool {
    c.line.train.all_doors().any(|ahead| js::abs(t - ahead) < reach)
}
