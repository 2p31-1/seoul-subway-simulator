//! src/scene/stations/line2-elevated.ts
use crate::scene::open_concrete;
use super::line2_finish::*;
use super::line2_houses::{roof_skin, street_side};
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::board_sizes::hang_board;
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_access::underpass_steps;
use crate::scene::props::placing::platform::{end_steps, ends_metro};
use crate::scene::signs::Signs;
use crate::scene::turnout::platform_access;

const RIDGE: f64 = 7.9;
const OVER: f64 = 0.62;
const STEEL: u32 = 0xb9bab4;
const DARK: u32 = 0x26282a;
/// Whether the bays are counted from the far end. The trains of either direction
/// are shown a model of their own. Both count from the end the first course comes
/// to first, so that a thing has one place on the ground.
fn turned(b: &Batch) -> bool {
    !WEB_LOOK && b.course.dir < 0.
}
/// The bay with the drinks machine. At Gangbyeon it is the one past the post from
/// a cupboard and a coffee machine (37901), clear of the foot of the stairs of
/// either direction. How far along is an estimate.
fn vendor(st: &Platform, look: &Elevated) -> Option<f64> {
    if !WEB_LOOK && st.stop.code == "214" { Some(26.) } else { look.vendor }
}
/// The middle of that machine, from the middle of the station towards the end of
/// the line.
pub(crate) fn vendor_at(b: &Batch, st: &Platform) -> Option<f64> {
    let bays = 2. * js::round(st.half / 6.);
    vendor(st, elevated(&b.course, st)?).map(|i| (i + 0.5 - bays / 2.) * 2. * st.half / bays)
}
/// Ttukseom, Guui, Gangbyeon, Jamsillaru, Sindaebang, Guro Digital Complex
/// and Daerim. x(u) runs inwards from the outer wall of either platform.
pub fn line_two_elevated(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64) {
    let Some(look) = elevated(&b.course, st) else { return };
    let a = st.d - st.half;
    let z = st.d + st.half;
    let axis = gap / 2.;
    let bays = 2. * js::round(st.half / 6.);
    let pitch = (z - a) / bays;
    let at = platform_access(&b.course, st);
    let turned = turned(b);
    let way = if turned { -1. } else { 1. };
    for &Apron { left, right, fence: s } in aprons {
        let wall = if s < 0. { left } else { right };
        let radius = js::abs(wall - axis);
        let x = |u: f64| wall - s * u;
        let eave = f + (if look.pane.is_some() { 3.86 } else { 4.2 });
        let y = |u: f64| eave + (RIDGE - eave) * u / radius;
        outer_wall(b, look, a, z, &x, f, eave, bays, pitch, s);
        roof(b, look, roof_skin(st), a, z, &x, &y, radius, bays, pitch);
        for i in js::range_to(0., bays) {
            let d = a + i * pitch;
            // Beside the stairwell the posts move to the passenger side of it.
            let u = if js::abs(d - at) < 8. { 2.86 } else { 1.02 };
            let h = y(u) - 0.16;
            if look.round {
                b.pole(Mat::BASE, d, x(u), (h + f) / 2., 0.33, h - f, look.post);
                b.pole(Mat::RUBBER, d, x(u), f + 0.06, 0.345, 0.12, DARK);
                for v in [1.05, 2.1, 3.15] {
                    b.pole(Mat::RUBBER, d, x(u), f + v, 0.333, 0.012, 0x856c63);
                }
            } else {
                b.box_(Mat::PAINT, d, x(u), (h + f) / 2., 0.25, h - f, 0.05, look.post);
                for k in [-1., 1.] {
                    b.box_(Mat::PAINT, d, x(u + k * 0.125), (h + f) / 2., 0.045, h - f, 0.25, look.post);
                }
                b.pole(Mat::CHROME, d, x(u), f + 0.15, 0.205, 0.3, 0xc3c5c1);
            }
            b.face(Mat::SHADOW, d, x(u), f + 0.03, 1.4, 1.4, 0., WHITE, -HALF);
            for far in [u + 1.7, u - 0.95] {
                b.rod(Mat::PAINT, b.coord(d, x(u), h - 0.86), b.coord(d, x(far), y(far) - 0.2), 0.055, look.beam, 0.12);
            }
        }
        stairs(b, look, labels, at, &x, f, left, right, s);
        ends(b, st, look, [left, right], s, &x, f, eave);
        for i in js::range(0., bays) {
            let d = a + (i + 0.5) * pitch;
            if js::abs(d - at) < 9.6 {
                continue;
            }
            let far = s != st.side;
            // The kind of bay goes by its place on the ground.
            let i = if turned { bays - 1. - i } else { i };
            if i % 3. == 0. {
                name_bay(b, look, labels, d, &x, s, f, far);
            } else if i % 6. == 1. {
                hang_board(b, st, labels.led, d, x(3.6), f, y(3.6) - 0.1, 0.);
            } else if i % 6. == 4. {
                guide(b, labels, d, &x, &y, f);
            } else if vendor(st, look) == Some(i) {
                // The coin panel is at the right of those before it.
                machine(b, d, &x, f, if WEB_LOOK { 1. } else { s });
            } else if i % 6. == 5. {
                tidy(b, d, &x, f, way);
            }
        }
        lower(b, st, &x, axis);
        street_side(b, st, &x, f, look.sill, look.head, radius, s);
    }
    // Longitudinal bearers for the registration hangers of both roads.
    for q in [0., gap] {
        b.sweep(Mat::STEEL, a, z, &[P(q - 0.09, 6.89), P(q - 0.09, 6.77), P(q + 0.09, 6.77), P(q + 0.09, 6.89)], look.beam, 1., 3.2);
        for i in js::range_to(0., bays) {
            let top = RIDGE - js::abs(q - axis) * 0.27 - 0.2;
            if top > 6.9 {
                b.box_(Mat::STEEL, a + i * pitch, q, (top + 6.88) / 2., 0.07, top - 6.88, 0.09, look.beam);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn outer_wall(b: &Batch, look: &Elevated, a: f64, z: f64, x: &dyn Fn(f64) -> f64, f: f64, eave: f64, bays: f64, pitch: f64, s: f64) {
    let &Elevated { sill, head, .. } = look;
    b.sweep(Mat::BASE, a, z, &[P(x(-0.12), f + sill), P(x(-0.12), -0.91)], 0xb9b8ae, 1., 3.2);
    b.sweep(Mat::BASE, a, z, &[P(x(-0.12), f + head), P(x(-0.12), eave)], if look.stone { look.cladding } else { 0xb4b4a9 }, 1., 3.2);
    if look.stone {
        b.sweep(Mat::BASE, a, z, &[P(x(0.14), f + 0.1), P(x(0.14), f + sill)], look.brick, 1., 3.2);
        for h in [0.42, 0.74] {
            b.sweep(Mat::RUBBER, a, z, &[P(x(0.144), f + h), P(x(0.144), f + h + 0.007)], 0x81675d, 1., 3.2);
        }
    } else {
        b.sweep(finish(&b.kit, look.tile), a, z, &[P(x(0.14), f + 0.1), P(x(0.14), f + sill)], look.brick, look.tile.repeat(), 3.2);
    }
    b.sweep(Mat::RUBBER, a, z, &[P(x(0.15), f), P(x(0.15), f + 0.1)], DARK, 1., 3.2);
    // The sill projects over the tile, with the glass near the outer face.
    b.sweep(
        Mat::PAINT,
        a,
        z,
        &[P(x(0.17), f + sill - 0.045), P(x(0.17), f + sill + 0.02), P(x(-0.14), f + sill + 0.02)],
        if look.stone { 0x9a9b96 } else { look.sash },
        1.,
        3.2,
    );
    b.sweep(Mat::GLASS, a, z, &[P(x(0.), f + sill), P(x(0.), f + head)], 0xc4d4d6, 1., 3.2);
    let rail = |h: f64, w: f64| {
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(x(0.075), f + h - w / 2.), P(x(0.075), f + h + w / 2.), P(x(-0.03), f + h + w / 2.)],
            look.sash,
            1.,
            3.2,
        )
    };
    rail(sill + 0.05, 0.07);
    rail(head - 0.02, 0.08);
    if let Some(pane) = look.pane {
        rail(sill + pane, 0.1);
    }
    // Cream cladding folds in towards the eaves. Louvres sit in the same reveal.
    let base = look.louvre.map_or(head, |l| l.from);
    if base > head + 0.2 || look.louvre.is_none() {
        let top = if look.louvre.is_some() { f + base } else { eave - 0.05 };
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(x(0.1), f + head + 0.02), P(x(0.1), f + head + 0.34), P(x(0.17), (f + head + 0.34 + top) / 2.), P(x(0.42), top)],
            look.cladding,
            1.,
            3.2,
        );
    }
    if let Some(Louvre { from, to, color }) = look.louvre {
        let n = js::round((to - from) / 0.12);
        b.sweep(Mat::BASE, a, z, &[P(x(0.02), f + from - 0.05), P(x(0.02), eave)], 0x45433e, 1., 3.2);
        for i in js::range(0., n) {
            let h = f + from + i * (to - from) / n;
            let u = 0.1 + 0.3 * i / n;
            b.sweep(Mat::BASE, a, z, &[P(x(u), h), P(x(u), h + 0.022), P(x(u - 0.075), h + 0.095)], color, 1., 3.2);
        }
    }
    let turned = turned(b);
    let panes = 5.;
    let step = pitch / panes;
    for i in js::range(0., bays * panes) {
        let d = a + (i + 0.5) * step;
        let main = i % panes == 0.;
        b.box_(
            Mat::PAINT,
            a + i * step,
            x(0.03),
            f + (sill + head) / 2.,
            if main { 0.19 } else { 0.12 },
            head - sill,
            if main { 0.11 } else { 0.062 },
            look.sash,
        );
        if let Some(Louvre { from, to, color }) = look.louvre
            && i % 2. == 0.
        {
            b.box_r(Mat::BASE, a + i * step, x(0.27), f + (from + to) / 2., 0.05, to - from + 0.06, 0.05, color, 0., 0., -s * 0.24);
        }
        // Every second bay slides behind its neighbour.
        if (i % 2. == 0.) != turned {
            let top = look.pane.map_or(head, |pane| sill + pane);
            b.box_(Mat::PAINT, d, x(0.055), f + (sill + top) / 2., 0.05, top - sill, 0.052, look.sash);
        }
        if look.stone && i % 2. == 0. {
            b.box_(Mat::RUBBER, a + i * step, x(0.143), f + 0.57, 0.008, 0.93, 0.009, 0x81675d);
        }
    }
    let Some(accent) = look.accent else { return };
    // Orange chevrons at Daerim, pale blue waves at Guro Digital Complex.
    let wave = look.tile == Tile::Upright;
    let u = 0.146;
    let way = if turned { -1. } else { 1. };
    for i in js::upto(1., bays * 2., if wave { 3. } else { 2. }) {
        let d = (if turned { z } else { a }) + way * i * pitch / 2.;
        for j in (0..8).map(f64::from) {
            let t = (j + 0.5) / 8.;
            let bend = way * if wave { 0.75 * js::sin(t * 2.6) } else { 0.62 * (1. - js::abs(2. * t - 1.)) };

            let half = if wave { 0.75 + 0.45 * t } else { 0.36 };
            let h = (sill - 0.15) / 8.;
            let low = f + 0.1 + j * h;
            b.quad(
                finish(&b.kit, look.tile),
                b.coord(d + bend - half, x(u), low),
                b.coord(d + bend - half, x(u), low + h),
                b.coord(d + bend + half, x(u), low + h),
                b.coord(d + bend + half, x(u), low),
                accent,
                look.tile.repeat(),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn roof(b: &Batch, look: &Elevated, skin: u32, a: f64, z: f64, x: &dyn Fn(f64) -> f64, y: &dyn Fn(f64) -> f64, radius: f64, bays: f64, pitch: f64) {
    let edge = radius - look.slit;
    let turned = turned(b);
    let slab = |from: f64, to: f64, p: f64, q: f64| {
        let top = [P(x(from), y(from) + 0.05), P(x(to), y(to) + 0.05)];
        b.sweep(open_concrete::sheet(b, &top), p, q, &top, skin, 1., 3.2);
        b.sweep(Mat::BASE, p, q, &[P(x(from), y(from)), P(x(to), y(to))], look.deck, 1., 3.2);
    };
    let light = |from: f64, to: f64, p: f64, q: f64| {
        b.sweep(
            finish(&b.kit, Tile::Sheeting),
            p,
            q,
            &[P(x(from), y(from) + 0.04), P(x(to), y(to) + 0.04)],
            0xffffff,
            Tile::Sheeting.repeat(),
            3.2,
        )
    };
    if look.light == Skylight::Aisle {
        slab(-OVER, 2.2, a, z);
        light(2.2, 3.9, a, z);
        slab(3.9, edge, a, z);
    } else if look.light == Skylight::Patch {
        // Skylights and closed sheeting alternate from truss to truss.
        slab(-OVER, 2.3, a, z);
        slab(4.6, 6.3, a, z);
        slab(8.2, edge, a, z);
        for i in js::range(0., bays * 2.) {
            let p = a + i * pitch / 2.;
            let q = p + pitch / 2.;
            if (i % 2. != 0.) != turned {
                light(2.3, 4.6, p, q);
                slab(6.3, 8.2, p, q);
            } else {
                slab(2.3, 4.6, p, q);
                light(6.3, 8.2, p, q);
            }
        }
    } else {
        slab(-OVER, edge, a, z);
    }
    b.sweep(Mat::GLASS, a, z, &[P(x(edge), y(edge) + 0.05), P(x(radius), RIDGE)], 0xd9e9ee, 1., 3.2);
    if look.light == Skylight::Ridge {
        b.sweep(Mat::LAMP, a, z, &[P(x(edge - 0.05), y(edge) - 0.13), P(x(edge + 0.12), y(edge) - 0.1)], 0xf1f4ee, 1., 3.2);
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(x(edge - 0.13), y(edge) - 0.02), P(x(edge - 0.13), y(edge) - 0.2), P(x(edge - 0.05), y(edge) - 0.2)],
            look.beam,
            1.,
            3.2,
        );
    }
    // Fold of the eaves and a gutter on its outer edge.
    b.sweep(
        Mat::PAINT,
        a,
        z,
        &[P(x(-OVER), y(-OVER) - 0.17), P(x(-OVER), y(-OVER) + 0.08), P(x(-OVER + 0.1), y(-OVER) + 0.08)],
        0x7d857f,
        1.,
        3.2,
    );
    b.sweep(Mat::BASE, a, z, &[P(x(-OVER), y(-OVER) - 0.17), P(x(-0.1), y(-OVER) - 0.12)], 0xc4c2b6, 1., 3.2);
    for u in [1.02, 2.25, 3.88, 5.35, 6.8, 8.2] {
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(x(u - 0.035), y(u)), P(x(u - 0.035), y(u) - 0.13), P(x(u + 0.035), y(u) - 0.13), P(x(u + 0.035), y(u))],
            look.beam,
            1.,
            3.2,
        );
    }
    for i in js::range_to(0., bays * 3.) {
        let d = a + i * pitch / 3.;
        let main = i % 3. == 0.;
        b.rod(
            Mat::PAINT,
            b.coord(d, x(0.), y(0.) - (if main { 0.17 } else { 0.09 })),
            b.coord(d, x(edge), y(edge) - (if main { 0.17 } else { 0.09 })),
            if main { 0.12 } else { 0.05 },
            look.beam,
            if main { 0.15 } else { 0.09 },
        );
        if main && look.light == Skylight::Patch {
            // Triangulated chords below the rafters of Sindaebang.
            b.rod(Mat::PAINT, b.coord(d, x(0.9), y(0.9) - 0.5), b.coord(d, x(radius), 6.98), 0.11, look.beam, 0.17);
            for j in (0..5).map(f64::from) {
                let u = 1.2 + j * 1.55;
                let low = |v: f64| y(0.9) - 0.5 + (6.98 - y(0.9) + 0.5) * (v - 0.9) / (radius - 0.9);
                b.rod(Mat::PAINT, b.coord(d, x(u), low(u)), b.coord(d, x(u + 0.78), y(u + 0.78) - 0.16), 0.07, look.beam, 0.1);
                b.rod(
                    Mat::PAINT,
                    b.coord(d, x(u + 0.78), y(u + 0.78) - 0.16),
                    b.coord(d, x(u + 1.55), low(u + 1.55)),
                    0.07,
                    look.beam,
                    0.1,
                );
            }
        } else if main && look.light == Skylight::Ridge {
            // Diagonal ties between alternate bays, as seen from the platform.
            if i < bays * 3. {
                let [p, q] = if turned { [d + pitch, d] } else { [d, d + pitch] };
                b.rod(Mat::PAINT, b.coord(p, x(1.1), y(1.1) - 0.2), b.coord(q, x(5.3), y(5.3) - 0.2), 0.03, look.beam, 0.055);
            }
        }
    }
    if look.light == Skylight::Ridge {
        return;
    }
    for u in [1.75, 4.35] {
        let h = y(u) - 0.42;
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(x(u - 0.09), h + 0.06), P(x(u - 0.09), h), P(x(u + 0.09), h), P(x(u + 0.09), h + 0.06)],
            0xa7aaa5,
            1.,
            3.2,
        );
        for d in js::upto(a + 1.2, z - 1., 2.2) {
            let d = if turned { a + z - d } else { d };
            b.box_(Mat::LAMP, d, x(u), h - 0.03, 0.1, 0.05, 1.5, 0xe9f0f4);
        }
        for i in js::range_to(0., bays) {
            b.box_(Mat::STEEL, a + i * pitch, x(u), h + 0.2, 0.035, 0.36, 0.035, look.beam);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn stairs(b: &Batch, look: &Elevated, labels: &Signs, d: f64, x: &dyn Fn(f64) -> f64, f: f64, left: f64, right: f64, s: f64) {
    let centre = stair_axis(left, right, s);
    let inner = STAIR_OFFSET + STAIR_HALF + 0.09;
    underpass_steps(b, d, centre, f);
    b.box_(Mat::BUMPS, d - 7.34, centre, f + 0.014, 2.16, 0.025, 0.4, WHITE);
    // Solid tiled parapets with a granite coping, open at the top step only.
    let wall = |p: f64, q: f64, from: f64, to: f64| {
        let u = (from + to) / 2.;
        let w = to - from;
        let l = q - p;
        let m = (p + q) / 2.;
        b.box_(Mat::GRANITE, m, x(u), f + 1.1, w + 0.05, 0.07, l + 0.05, 0xc5c0b5);
        if look.stone {
            b.box_(Mat::BASE, m, x(u), f + 0.53, w, 1.06, l, look.brick);
            return;
        }

        let key = finish(&b.kit, look.tile);
        let t = look.tile.repeat();
        if l > w {
            for v in [from, to] {
                b.sweep(key, p, q, &[P(x(v), f), P(x(v), f + 1.065)], look.brick, t, 3.2);
            }
        } else {
            for e in [p, q] {
                b.quad(
                    key,
                    b.coord(e, x(from), f),
                    b.coord(e, x(from), f + 1.065),
                    b.coord(e, x(to), f + 1.065),
                    b.coord(e, x(to), f),
                    look.brick,
                    t,
                );
            }
        }
    };
    wall(d - 7., d + 7.1, inner - 0.07, inner + 0.09);
    wall(d + 7., d + 7.16, 0.16, inner + 0.09);
    for u in [STAIR_OFFSET - 0.94, STAIR_OFFSET + 0.94] {
        b.pipe(Mat::CHROME, d - 6.9, d + 6.9, x(u), f + 0.86, 0.024, 0xd6d7d3);
        for i in (-3..=3).map(f64::from) {
            b.box_(Mat::STEEL, d + i * 2.2, x(u), f + 0.8, 0.05, 0.12, 0.03, STEEL);
        }
    }
    b.box_(Mat::RUBBER, d - 7.15, centre, f + 2.42, 2.35, 0.5, 0.16, DARK);
    b.face(labels.exit, d - 7.235, centre, f + 2.42, 2.28, 0.47, 0., WHITE, 0.);
    for u in [STAIR_OFFSET - 0.9, STAIR_OFFSET + 0.9] {
        b.box_(Mat::STEEL, d - 7.15, x(u), f + 3.35, 0.035, 1.4, 0.035, STEEL);
    }
}

#[allow(clippy::too_many_arguments)]
fn ends(b: &Batch, st: &Platform, look: &Elevated, span: [f64; 2], s: f64, x: &dyn Fn(f64) -> f64, f: f64, eave: f64) {
    let width = span[1] - span[0];
    for way in [-1., 1.] {
        let d = st.d + way * st.half;
        end_steps(b, &st.stop.code, d, way, span, f);
        let closed = ends_metro::close(b, &st.stop.code, d, way, span, s, f);
        b.box_(Mat::CEMENT, d, x(width / 2.), (f - 1.36) / 2., width, f + 1.36, 0.14, 0x8b8a86);
        let span = width - 0.62;
        let u = span / 2. + 0.1;
        let cladding = || {
            let (low, high) = (f + look.head, eave + 0.2);
            b.box_(Mat::BASE, d, x(u), (low + high) / 2., span, high - low, 0.1, look.cladding);
        };
        let rafter = || {
            b.rod(Mat::PAINT, b.coord(d, x(-OVER), eave - 0.32), b.coord(d, x(9.3), RIDGE - 0.12), 0.13, 0x8d9792, 0.22);
        };
        // Over the low room and the glazed door at Daerim the end is open to the sky (#8033, #8034).
        if closed {
            rafter();
            continue;
        }

        b.quad(
            if look.stone { Mat::BASE } else { finish(&b.kit, look.tile) },
            b.coord(d, x(0.1), f),
            b.coord(d, x(0.1), f + look.sill),
            b.coord(d, x(0.1 + span), f + look.sill),
            b.coord(d, x(0.1 + span), f),
            look.brick,
            look.tile.repeat(),
        );
        b.box_(Mat::GLASS, d, x(u), f + (look.sill + look.head) / 2., span, look.head - look.sill, 0.04, 0xc4d4d6);
        cladding();
        for i in (0..=4).map(f64::from) {
            b.box_(Mat::PAINT, d, x(0.1 + i * span / 4.), f + (look.sill + look.head) / 2., 0.07, look.head - look.sill, 0.12, look.sash);
        }
        for h in [look.sill, look.head] {
            b.box_(Mat::PAINT, d, x(u), f + h, span, 0.08, 0.15, look.sash);
        }
        rafter();
    }
}

#[allow(clippy::too_many_arguments)]
fn name_bay(b: &Batch, look: &Elevated, labels: &Signs, d: f64, x: &dyn Fn(f64) -> f64, s: f64, f: f64, far: bool) {
    let (width, height) = labels.plaque.as_ref().map_or((3.4, 0.68), |p| (p.width, p.height));
    let u = 0.31;
    b.box_(Mat::PAINT, d, x(u - 0.035), f + 1.76, 0.05, 0.2, width + 0.04, 0x1d6f46);
    b.face(labels.name_for(far), d, x(u), f + 1.76, width, height, -s * HALF, WHITE, 0.);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, d + k * width * 0.36, x(u - 0.075), f + 0.84, 0.055, 1.68, 0.055, STEEL);
    }
    if look.seat == Seat::Shells {
        // Green shells bolted to a low plinth faced in orange tile.
        b.box_(Mat::BASE, d, x(0.57), f + 0.15, 0.42, 0.3, 4.3, 0xb4552d);
        b.box_(Mat::GRANITE, d, x(0.57), f + 0.32, 0.5, 0.045, 4.4, 0x8f8a82);
        for i in (0..7).map(f64::from) {
            let at = d + (i - 3.) * 0.6;
            b.box_r(Mat::PAINT, at, x(0.63), f + 0.44, 0.4, 0.06, 0.44, 0x1f8a48, 0., 0., s * 0.09);
            b.box_r(Mat::PAINT, at, x(0.42), f + 0.66, 0.055, 0.42, 0.42, 0x1f8a48, 0., 0., s * 0.2);
        }
    } else if look.seat == Seat::Tiled {
        for (v, h, w) in [(0.52, 0.4, 0.44), (0.3, 0.78, 0.12)] {
            b.box_(Mat::BASE, d, x(v), f + h, w, 0.11, 2.1, 0xb4602f);
        }
        b.box_(Mat::BASE, d, x(0.44), f + 0.17, 0.34, 0.34, 1.5, 0x8f4a28);
    } else {
        let metal = look.seat == Seat::Metal;
        for i in (0..3).map(f64::from) {
            b.box_(
                if metal { Mat::STEEL } else { Mat::BASE },
                d,
                x(0.42 + i * 0.13),
                f + 0.44,
                0.115,
                0.045,
                2.1,
                if metal { 0xb6bab8 } else { 0x8c5f3a },
            );
        }
        if metal {
            b.box_(Mat::STEEL, d, x(0.33), f + 0.72, 0.04, 0.16, 2.1, 0xb6bab8);
        }
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d + k * 0.8, x(0.55), f + 0.21, 0.38, 0.42, 0.06, 0x777b7b);
        }
    }
    b.face(Mat::SHADOW, d, x(0.62), f + 0.026, 1.3, 4.4, 0., WHITE, -HALF);
}

pub fn guide(b: &Batch, labels: &Signs, d: f64, x: &dyn Fn(f64) -> f64, y: &dyn Fn(f64) -> f64, f: f64) {
    let u = 3.6;
    let h = f + 2.7;
    b.box_(Mat::BASE, d, x(u), h, 2.5, 0.5, 0.11, 0xd9d8cd);
    for o in [-1., 1.] {
        b.face(labels.platform, d + o * 0.06, x(u), h, 2.4, 0.45, if o > 0. { PI } else { 0. }, WHITE, 0.);
        b.box_(Mat::RUBBER, d, x(u + o * 0.95), (y(u + o * 0.95) + h) / 2. - 0.05, 0.03, y(u + o * 0.95) - h - 0.1, 0.03, 0x3a3c3e);
    }
}

/// `way` is 1 or -1, the way from the shelves to the coin panel.
pub fn machine(b: &Batch, d: f64, x: &dyn Fn(f64) -> f64, f: f64, way: f64) {
    b.box_(Mat::PAINT, d, x(0.62), f + 0.94, 0.78, 1.82, 1.06, 0x24806f);
    // Lit shelves behind glass, with the coin panel beside them.
    b.box_(Mat::LIGHT, d - way * 0.14, x(1.012), f + 1.28, 0.012, 0.92, 0.7, 0xb9c6c2);
    for i in (0..3).map(f64::from) {
        b.box_(Mat::RUBBER, d - way * 0.14, x(1.02), f + 0.9 + i * 0.3, 0.02, 0.03, 0.7, 0x3a4342);
        for j in (0..6).map(f64::from) {
            b.pole(
                Mat::PAINT,
                d - way * 0.43 + way * j * 0.116,
                x(1.022),
                f + 1.02 + i * 0.3,
                0.034,
                0.19,
                [0xa8443a, 0x3f6f9f, 0xc3a24a, 0xd5d6cf, 0x4d8a58][((i * 4. + j * 3.) % 5.) as usize],
            );
        }
    }
    b.box_(Mat::STEEL, d + way * 0.37, x(1.02), f + 1.25, 0.03, 0.62, 0.2, 0xa3a8a6);
    b.box_(Mat::RUBBER, d - way * 0.1, x(1.02), f + 0.42, 0.03, 0.2, 0.62, 0x222828);
    b.box_(Mat::RUBBER, d, x(0.62), f + 0.03, 0.8, 0.06, 1.08, DARK);
    b.face(Mat::SHADOW, d, x(0.7), f + 0.026, 1.7, 2., 0., WHITE, -HALF);
}

/// Hydrant cabinet, extinguisher and the emergency telephone box. `way` is 1 or
/// -1, the way from the extinguisher to the cabinet.
pub fn tidy(b: &Batch, d: f64, x: &dyn Fn(f64) -> f64, f: f64, way: f64) {
    b.box_(Mat::STEEL, d, x(0.21), f + 0.62, 0.14, 0.94, 1.16, 0xb2b4b0);
    b.box_(Mat::RUBBER, d, x(0.283), f + 0.62, 0.006, 0.9, 0.012, 0x5c605e);
    b.box_(Mat::LIGHT, d + way * 0.36, x(0.285), f + 0.98, 0.01, 0.07, 0.07, 0xc93a2e);
    b.pole(Mat::PAINT, d - way * 0.95, x(0.34), f + 0.3, 0.085, 0.46, 0xbe2f25);
    b.pole(Mat::RUBBER, d - way * 0.95, x(0.34), f + 0.58, 0.035, 0.12, DARK);
}

// The ticket hall below the platforms, clad in concrete with a glazed band.
fn lower(b: &Batch, st: &Platform, x: &dyn Fn(f64) -> f64, axis: f64) {
    let half = LINE_TWO_HALL;
    let a = st.d - half;
    let z = st.d + half;
    // The ledge narrows beside the steps to stay out of their opening.
    for (u, v, q) in [(st.d - st.half, st.d - 7., 0.75), (st.d - 7., st.d + 7., STAIR_OFFSET - STAIR_HALF - 0.03), (st.d + 7., st.d + st.half, 0.75)] {
        b.sweep(Mat::CEMENT, u, v, &[P(x(-0.12), -0.91), P(x(-0.12), -1.48), P(x(q), -1.48)], 0x94948d, 1.85, 3.2);
    }
    b.sweep(Mat::CEMENT, a, z, &[P(x(0.22), -1.48), P(x(0.22), -2.2)], 0xc0beb3, 2., 3.2);
    b.sweep(Mat::CEMENT, a, z, &[P(x(0.22), -3.7), P(x(0.22), -4.93), P(axis, -4.93)], 0xc0beb3, 2., 3.2);
    // Real glass where the ticket hall has windows behind it.
    let hall = station_hall(&b.course, st).filter(|hall| hall.windows.is_some());
    let [from, to] = hall.map_or([z, z], |hall| [hall.a, hall.z]);
    for (key, u, v, color) in [(Mat::STEEL, a, from, 0x4d646b), (Mat::GLASS, from, to, 0x6d868d), (Mat::STEEL, to, z, 0x4d646b)] {
        if v > u {
            b.sweep(key, u, v, &[P(x(0.19), -2.2), P(x(0.19), -3.7)], color, 1., 3.2);
        }
    }
    for j in (-28..=28).map(f64::from) {
        b.box_(Mat::BASE, st.d + j * 1.73, x(0.16), -2.95, 0.07, 1.6, 0.07, 0x5b5650);
    }
    for h in [-2.2, -3.7] {
        b.sweep(Mat::BASE, a, z, &[P(x(0.1), h - 0.05), P(x(0.1), h + 0.05), P(x(0.22), h + 0.05)], 0xb3b1a7, 1., 3.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::props::BARE;
    use crate::scene::props::placing::platform::clear::{Drawn, drawn};
    use crate::scene::station::Station;
    use crate::scene::way::gap_at;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// The sheeting above the windows closes every end but the one with the low room at Daerim.
    #[test]
    fn no_sheeting_hangs_over_the_room_at_daerim() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        for (code, want) in [("232", 4), ("233", 3)] {
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route("K2").stops.len() - 1 };
                let (plan, tracks) = departure(&db, "K2", start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap();
                drop(drawn());
                drop(Station::new(&c, &kit, st, &net));
                let Drawn { c, st, boxes, .. } = drawn().unwrap();
                let over = c.line.train.floor + 2.;
                let ends = boxes.iter().filter(|b| js::abs(js::abs(b.d - st.d) - st.half) < 0.01);
                let sheets = ends.filter(|b| b.key == Mat::BASE && b.l == 0.1 && b.w > 3. && b.y - b.h / 2. > over).count();
                assert_eq!(sheets, want, "{code} {dir:+}");
            }
        }
    }
    /// 출구의 계단은 `subway_entrances`가 비워 두므로 여기서 그리지 않으면 드나들 곳이 없다.
    #[test]
    fn sheds_have_their_stairs_to_the_street() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let (plan, tracks) = departure(&db, "K2", 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, 1., &tracks));
        let kit = Surfaces::open();
        let mut missing = vec![];
        for (code, numbers) in [("210", "12345678"), ("213", "1234"), ("232", "16")] {
            let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap();
            drop(Station::new(&c, &kit, st, &net));
            for number in numbers.chars() {
                if !kit.has(crate::material::mat(&format!("Seoul station front exit board {code} {number}"))) {
                    missing.push(format!("{code}-{number}"));
                }
            }
        }
        assert!(missing.is_empty(), "{missing:?}");
    }
    /// What a train of either direction sees in the sheds stands at one place on
    /// the ground: name boards, hydrants, machines and the sashes that slide.
    #[test]
    fn both_directions_see_one_shed() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for (code, machines) in [("210", 2), ("213", 2), ("214", 2), ("215", 2), ("231", 0), ("232", 0), ("233", 2)] {
            let mut seen: Vec<Vec<(&str, [f64; 2])>> = vec![];
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route("K2").stops.len() - 1 };
                let (plan, tracks) = departure(&db, "K2", start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap();
                // Without the props, whose places have tests of their own.
                BARE.set(true);
                drop(drawn());
                drop(Station::new(&c, &kit, st, &net));
                BARE.set(false);
                let Drawn { c, st, boxes, .. } = drawn().unwrap();
                let axis = gap_at(&c, st.d) / 2.;
                let list: Vec<(&str, [f64; 2])> = boxes
                    .iter()
                    .filter_map(|b| {
                        let size = |w: f64, h: f64, l: f64| js::abs(b.w - w) + js::abs(b.h - h) + js::abs(b.l - l) < 1e-6;
                        let name = if size(0.14, 0.94, 1.16) {
                            "hydrant"
                        } else if size(0.78, 1.82, 1.06) {
                            "machine"
                        } else if size(0.03, 0.62, 0.2) {
                            "coin panel"
                        } else if b.w == 0.05 && b.h == 0.2 && b.l > 2. {
                            "board"
                        } else if b.w == 0.05 && b.l == 0.052 {
                            "sash"
                        } else {
                            return None;
                        };
                        Some((name, [(b.d - st.d) * dir, (b.x - axis) * dir]))
                    })
                    .collect();
                for (name, least) in [("hydrant", 8), ("board", 16), ("sash", 100), ("machine", machines), ("coin panel", machines)] {
                    let count = list.iter().filter(|p| p.0 == name).count();
                    if count < least || least == machines && count != machines {
                        wrong.push(format!("{code} {dir:+}: {count} of {name}"));
                    }
                }
                seen.push(list);
            }
            for (here, there, from) in [(&seen[0], &seen[1], 1_i32), (&seen[1], &seen[0], -1_i32)] {
                for (name, p) in here {
                    if !there.iter().any(|(own, q)| own == name && js::abs(p[0] - q[0]) < 0.3 && js::abs(p[1] - q[1]) < 0.3) {
                        wrong.push(format!("{code} {name} at {:.1} is seen from {from:+} only", p[0]));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
