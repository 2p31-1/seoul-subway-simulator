//! src/scene/stations/fit-out.ts
//!
//! Common construction of the underground side platforms whose fit-out is
//! described by a plan: lined wall, hood over the screen doors, ceiling with
//! its fixtures, posts, floor inlays and two banks of stairs and escalators.
use super::incheon2::{band, seat, stone};
use super::incheon2_underground::{Along, Lateral, access, hall_sill, hang, hood, lid, span, tubes};
use crate::course::Platform;
use crate::geom::Color;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::nine_signs::SignKey;
use crate::scene::open_station::Apron;
use crate::scene::platform_details::platform_details;
use crate::scene::platform_finish::{GLOSS_PAVING, floor_finish};
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;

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
            base: None,
            sash: None,
            zigzag: None,
            halo: None,
            crown: false,
            dim: 1.,
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Lamp {
    Cross,
    Long,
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
}
#[derive(Clone, Copy)]
pub struct Plan {
    pub wall: Wall,
    pub color: Option<u32>,
    pub stripes: &'static [Stripe],
    /// Polished stone below the lining, by height and shade.
    pub dado: Option<(f64, u32)>,
    pub motif: Option<Motif>,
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
}
/// Where the fittings stand, counted from the middle of the platform.
pub struct Style {
    pub hood: Hood,
    pub bank: f64,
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
const AISLE: f64 = 3.5;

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
    let bank = style.bank;
    let (route, id) = (&*b.course.line.code, &*st.stop.code);
    let survey = station_survey(route, id);
    let line = Along::new(st.d, dir);
    let at = |t: f64| line.at(t);
    let end = js::min(st.d - a, z - st.d);
    let bays = bays(end, bank);
    let roof = f + ROOF;
    let upper = y + 2.1;

    let shafts = [[aprons[0].left, aprons[0].right - AISLE], [aprons[1].left + AISLE, aprons[1].right]];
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
        let pale = tint(detail.ceiling.or(survey.ceiling).unwrap_or(0xd0cecb), 0.86);
        let white = tint(0xe9e8e4, 3.1);
        let side = Side { b, plan, line, x: &x, s, width, f, roof, end, bank, bays, inner: AISLE };

        side.lining(color);
        if style.hood == Hood::Flat {
            side.flat(a, z, y);
        } else {
            hood(b, a, z, &x, f, roof, y, false, white, false);
        }
        side.ceiling(style.hood, pale);
        for k in [-1., 1.] {
            let cut = if dir * k > 0. && station_hall(&b.course, st).is_some() { hall_sill(f) } else { upper };
            access(b, &x, width, f, roof, upper, &line.bank(k, bank), white, dir * k, false, false, cut);
        }
        side.pavement();
        if let Some(post) = &plan.posts {
            side.posts(post, 3.95);
        }

        let Style { plaque, signs: boards, .. } = style;
        let face = x(width);
        for &t in plaque.at {
            if let Some(back) = plaque.back {
                let key = if plaque.tall { Mat::STEEL } else { Mat::PAINT };
                b.box_(key, at(t), face + s * 0.03, f + plaque.y, 0.06, plaque.h + 0.06, plaque.w + 0.06, back);
            }
            b.face(labels.name_for(!near), at(t), face + s * 0.066, f + plaque.y, plaque.w, plaque.h, yaw, WHITE, 0.);
        }
        for &t in style.maps {
            b.box_(Mat::RUBBER, at(t), face + s * 0.05, f + 1.62, 0.1, 1.32, 2.7, CHARCOAL);
            b.face(labels.map, at(t), face + s * 0.103, f + 1.52, 2.6, 0.65, yaw, WHITE, 0.);
            b.box_(Mat::STRIP, at(t), face + s * 0.1, f + 2.18, 0.012, 0.12, 2.6, 0xd9e6e8);
        }
        for &t in style.seats {
            seat(b, at(t), x(width - 0.36), f);
        }
        // Lit posters, without a trade name.
        for (i, &t) in style.ads.iter().enumerate() {
            b.box_(Mat::STEEL, at(t), face + s * 0.05, f + 1.55, 0.1, 1.5, 1.5, 0x60656a);
            b.face(labels.ads[(i + index * 2) % 4], at(t), face + s * 0.104, f + 1.55, 1.4, 1.4, yaw, tint(0xffffff, 0.8), 0.);
        }
        for &t in style.fire {
            let d = at(t);
            b.box_(Mat::STEEL, d, face + s * 0.03, f + 1.05, 0.06, 1.6, 0.86, 0xb9bbb9);
            b.box_(Mat::RED, d, face + s * 0.066, f + 1.5, 0.014, 0.2, 0.2, tint(0xb02020, 0.8));
            b.box_(Mat::RUBBER, d + 0.36, face + s * 0.066, f + 1.05, 0.014, 0.12, 0.04, 0x3a3c3d);
        }
        for &t in style.vend {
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
        row(boards.platform, 2.1, [boards.width, f + 2.68, boards.width * 0.192], labels.platform, boards.dark);
        row(boards.exit, 2.3, [2.08, f + 2.68, 0.44], labels.exit, 0xe9c51d);
        row(boards.led, 2., [2.1, f + 2.7, 0.6], labels.led, 0x15171a);
    }
}

/// Whether the lamps show in the floor of the station around `d`.
pub fn mirrors(b: &Batch, d: f64) -> bool {
    floor_finish(&b.course.line.code, &b.course.nearest(d).stop.code, false) == GLOSS_PAVING
}
/// A ceiling light mirrored in the polished floor, fixed below its lamp.
pub fn glint(b: &Batch, d: f64, x: f64, f: f64, w: f64, l: f64) {
    b.face(Mat::REFLECTION, d, x, f + 0.021, w * 1.25, l * 0.8, 0., tint(0xffffff, 5.), -HALF);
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
    fn at(&self, t: f64) -> f64 {
        self.line.at(t)
    }
    fn beside(&self, t: f64, reach: f64) -> bool {
        js::abs(js::abs(t) - self.bank) < reach
    }

    fn lining(&self, color: u32) {
        let &Self { b, plan, line, x, s, width, f, roof, end, bank, bays, .. } = self;
        let (key, gain, repeat) = match plan.wall {
            Wall::Tile => (SQUARE_TILE, 3.1, 0.69),
            Wall::Panel => (Mat::PAINT, 2.5, 1.8),
            Wall::Granite => (Mat::GRANITE, 17., 1.8),
        };
        let granite = plan.wall == Wall::Granite;
        let shade = if granite { stone(color, gain) } else { tint(color, gain) };
        let back = x(width);
        let straight = |(lo, hi): (f64, f64)| {
            let points = [P3(back, f, 0.62), P3(back, f + 0.9, 0.86), P3(back, f + 2.2, 1.02), P3(back, roof, 0.84)];
            b.sweep(key, lo, hi, &points, shade, repeat, 2.4);
        };
        let whole = line.run(-end, end);
        if plan.curved {
            for (from, to) in bays {
                let (lo, hi) = line.run(from, to);
                b.sweep(key, lo, hi, &BEND.map(|[u, h, light]| P3(x(width - u), f + h, light)), shade, repeat, 2.4);
            }
            for k in [-1., 1.] {
                straight(line.run(k * (bank - MOUTH), k * (bank + MOUTH)));
                // The gable where the bend ends.
                for t in [bank - MOUTH, bank + MOUTH] {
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
        if let Some(motif) = plan.motif {
            self.motif(motif, key, gain, repeat);
        }
    }

    fn motif(&self, motif: Motif, key: Mat, gain: f64, repeat: f64) {
        let &Self { b, plan, line, x, s, width, f, end, .. } = self;
        let at = |t: f64| self.at(t);
        let back = x(width);
        let free = |t: f64| js::abs(js::abs(t) - self.bank) > MOUTH + 1.;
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
                let arcs = motif == Motif::Arcs;
                let (wide, pitch) = if arcs { (1.15, 3.45) } else { (0.34, 2.4) };
                let tones: [u32; 2] = if !arcs {
                    [0xc9764b, 0xc9764b]
                } else if plan.color == Some(0xd9c98b) {
                    [0xe9e3c8, 0xcbb666]
                } else {
                    [0x8fc4de, 0xb5d8e6]
                };
                for (t, _) in span(-end + 1., end - 3., pitch) {
                    if !free(t) || !free(t + wide * 2.) {
                        continue;
                    }
                    for (j, tone) in (0..if arcs { 2 } else { 1 }).map(f64::from).zip(tones) {
                        let (lo, hi) = line.run(t + j * wide, t + (j + 1.) * wide);
                        let points = BEND.map(|[u, h, _]| P(x(width - u - 0.012), f + js::max(0.14, h - 0.012)));
                        b.sweep(Mat::PAINT, lo, hi, &points, tint(tone, gain), 1., 2.4);
                    }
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
        let f = roof - 3.55;
        let gloss = mirrors(b, at(0.));
        if gloss && style != Hood::Flat {
            // The unbroken light over the doors lies as one pale streak on the stone.
            let (lo, hi) = line.run(-end + 0.3, end - 0.3);
            b.sweep(Mat::REFLECTION, lo, hi, &[P(x(1.06), f + 0.021), P(x(1.4), f + 0.021)], tint(0xffffff, 3.), 0.34, 3.2);
        }
        let whole = line.run(-end, end);
        lit(whole, from, inner);
        for (p, q) in bays {
            lit(line.run(p, q), inner, deep);
        }
        let across = |t: f64| if self.beside(t, MOUTH) { inner } else { deep };
        let seam = plan.trim.unwrap_or(0x77797a);
        let thick = if plan.trim.is_some() { 0.05 } else { 0.012 };
        match plan.ceiling {
            Ceiling::Panel => {
                for u in js::upto(1.2, deep, 1.2) {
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
                    let v = across(t);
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
                            for (k, h, c) in [(1., 0.012, tint(0xb3a78e, 0.86)), (0.72, 0.018, pale)] {
                                plate(b, Mat::LIGHT, at(t), x(u), r * k, roof - h, c);
                            }
                            continue;
                        }
                        let p = |o: f64, q: f64, h: f64| b.coord(at(t) + o, x(u) + q, roof - h);
                        for (e, h, c) in [(0.46, 0.012, tint(0xb3a482, 0.86)), (0.38, 0.018, pale)] {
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
                b.box_(Mat::LIGHT, at(t), x(u), roof - 0.009, 1.18, 0.01, wide, tint(field, 0.8));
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
                if gloss {
                    let (w, l) = match kind {
                        Lamp::Disc => (0.3, 0.34),
                        Lamp::Square => (0.57, 0.8),
                        Lamp::Cross => (1.24, 0.3),
                        Lamp::Long => (0.3, 1.5),
                    };
                    glint(b, d, q, f, w, l);
                }
                match kind {
                    Lamp::Disc => b.pole(Mat::LAMP, d, q, roof - 0.008, 0.11, 0.02, 0xf4f6ff),
                    Lamp::Square => {
                        b.box_(Mat::STEEL, d, q, roof - 0.01, 0.64, 0.02, 0.64, 0xc6c8c8);
                        b.box_(Mat::LAMP, d, q, roof - 0.024, 0.57, 0.012, 0.57, 0xeef3ff);
                    }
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
        for (t, _) in span(-end + 3., end - 3., 8.4) {
            b.box_(Mat::STEEL, at(t + 1.9), x(1.7), roof - 0.012, 0.62, 0.02, 0.62, 0xb5b7b6);
            for i in js::range(0., 4.) {
                b.box_(Mat::RUBBER, at(t + 1.9), x(1.48 + i * 0.147), roof - 0.024, 0.05, 0.008, 0.54, 0x3b3d3e);
            }
        }
    }

    pub fn posts(&self, post: &Post, u: f64) {
        let &Self { b, x, f, roof, end, .. } = self;
        let q = x(u);
        let h = roof - f;
        let skirt = |key: Mat, r: f64, c: u32| move |d: f64| b.pole(key, d, q, f + 0.07, r, 0.14, c);
        // Tiles need facets as wide as two of them; the joints then stay true.
        let drum = |d: f64, r: f64, lo: f64, hi: f64, color: u32| {
            let n = if post.zigzag.is_some() { 12. } else { 11. };
            let p = |i: f64, k: f64| {
                let turn = 2. * PI * i / n;
                b.coord(d + js::cos(turn) * r, q + js::sin(turn) * r, f + k)
            };
            for i in js::range(0., n) {
                b.quad(
                    SQUARE_TILE,
                    p(i, lo),
                    p(i + 1., lo),
                    p(i + 1., hi),
                    p(i, hi),
                    tint(color, 3. * post.dim),
                    if post.fine { 0.345 } else { 0.69 },
                );
            }
        };
        for i in js::range_to(-8., 8.) {
            let t = i * 8.4;
            let d = self.at(t);
            if js::abs(t) > end - 3. || self.beside(t, RAIL + 1.3) {
                continue;
            }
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
                    skirt(Mat::GRANITE, 0.57, post.base.unwrap_or(if post.rings { 0x8b8781 } else { 0x2f3031 }))(d);
                    if post.rings {
                        for o in [0.95, 2.55] {
                            band(b, Mat::STEEL, d, q, f + o - 0.035, f + o + 0.035, 0.575, 0xc3c5c5);
                        }
                    } else {
                        for o in [0.9, 1.8, 2.7] {
                            band(b, Mat::BASE, d, q, f + o - 0.006, f + o + 0.006, 0.575, JOINT);
                        }
                    }
                    if let Some(sash) = post.sash {
                        b.pole(Mat::PAINT, d, q, f + 2.8, 0.556, 0.42, tint(sash, 2.6));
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
                        b.pole(Mat::LAMP, d + k * 0.72, q, f + 2.6, 0.12, 0.3, 0xfff6e6);
                        b.pole(Mat::LAMP, d + k * 0.72, q, f + 2.6, 0.16, 0.17, 0xfff6e6);
                    }
                }
                Kind::Panel => {
                    b.box_(Mat::PAINT, d, q, f + h / 2., 0.92, h, 0.92, tint(post.color, 2.5));
                    b.box_(Mat::GRANITE, d, q, f + 0.065, 0.96, 0.13, 0.96, post.base.unwrap_or(0x343536));
                    for o in [0.9, 1.8, 2.7] {
                        b.box_(Mat::BASE, d, q, f + o, 0.928, 0.01, 0.928, JOINT);
                    }
                }
                Kind::Mosaic => {
                    // Small glass tiles, about 45 mm wide.
                    let p = |o: f64, u: f64, g: f64| b.coord(d + o, q + u, f + g);
                    let glass = tint(post.color, 2.6);
                    for k in [-1., 1.] {
                        let k = k * 0.5;
                        b.quad(SQUARE_TILE, p(-0.5, k, 0.), p(0.5, k, 0.), p(0.5, k, h), p(-0.5, k, h), glass, 0.2);
                        b.quad(SQUARE_TILE, p(k, -0.5, 0.), p(k, 0.5, 0.), p(k, 0.5, h), p(k, -0.5, h), glass, 0.2);
                    }
                    b.box_(Mat::GRANITE, d, q, f + 0.07, 1.04, 0.14, 1.04, 0x2f3031);
                }
            }
        }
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
                    let w = wide(t);
                    tile(t, (w + 0.8) / 2., w - 0.8, 0.3, 0x3a393b);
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
        }
        // A ribbed line passes the stairs on the side of the doors (Choji: Commons,
        // 20260905 서해선 초지역 승강장 원시 방면). The middle of the platform has none.
        if let Some(lane) = plan.lane {
            for k in [-1., 1.] {
                let (lo, hi) = self.line.run(k * (bank - 13.7), k * (bank + 14.4));
                b.sweep(Mat::RIBS, lo, hi, &[P(x(lane - 0.15), f + 0.009), P(x(lane + 0.15), f + 0.009)], 0xfbd484, 0.3, 3.2);
            }
        }
        // Tactile lines before the first treads.
        for k in [-1., 1.] {
            for j in [-1., 1.] {
                let t = k * (bank + j * 13.4 + if j > 0. { 0.7 } else { 0. });
                b.box_(Mat::BUMPS, at(t), x((inner + width) / 2.), f + 0.013, width - inner - 0.2, 0.025, 0.3, WHITE);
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
