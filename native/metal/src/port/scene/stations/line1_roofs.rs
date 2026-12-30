//! Ceilings of single halls on Line 1 that are no flat panels.
//!
//! Mangwolsa has a black grid with unbroken tubes (photograph 31358), Namyeong
//! steel columns that spread out under steel beams (29399, 31235). Anyang lies
//! under a white space frame with glass along the eaves (29738), Seonghwan
//! under a glazed barrel on maroon ribs (29643, 31563) and Hwaseo leads to the
//! trains through a passage with a dark ribbed barrel (46461). All sizes are
//! estimates, held under the roofs of the buildings in gyeongin_halls.rs.
use crate::geom::color;
use crate::js;
use crate::material::{Mat, Material};
use crate::scene::airport_stations::DAYLIGHT;
use crate::scene::geometry::{Batch, HALF, P, P3, ProfilePoint};
use crate::scene::stations::nine_ceiling::Room;
use crate::scene::stations::own_halls::Post;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Roof {
    Grid,
    Spread,
    Frame,
    Barrel,
    Passage,
}
pub fn roof_of(line: &str, id: &str) -> Option<Roof> {
    if !line.starts_with("K1") {
        return None;
    }
    Some(match id {
        "112" => Roof::Grid,
        "134" => Roof::Spread,
        "P147" => Roof::Frame,
        "P154" => Roof::Passage,
        "P166" => Roof::Barrel,
        _ => return None,
    })
}
/// Clear height where the room goes up to the roof of the building.
pub fn clear_height(line: &str, id: &str) -> Option<f64> {
    (roof_of(line, id) == Some(Roof::Frame)).then_some(7.4)
}
/// Share of the width between a wall and the columns.
pub fn aisle_share(roof: Option<Roof>) -> Option<f64> {
    matches!(roof, Some(Roof::Barrel | Roof::Passage)).then_some(0.2)
}
fn daylight(b: &Batch) {
    if !b.kit.has(DAYLIGHT) {
        b.kit.set("arex-skylight", Material { color: color(0xc5e7ff), ..Material::basic() });
    }
}

/// Opening of a barrel in the flat ceiling.
#[derive(Clone, Copy, Debug)]
pub struct Vault {
    pub u: f64,
    pub v: f64,
    pub l: f64,
    pub r: f64,
    /// Heights of the springing and of the crown.
    foot: f64,
    crown: f64,
    glazed: bool,
}
/// `keep` is the distance of the inner faces of the columns from the walls.
pub fn vault_of(roof: Option<Roof>, room: &Room, keep: f64) -> Option<Vault> {
    let &Room { left, right, a, z, gate, top, .. } = room;
    let (l, r) = (left + keep + 0.3, right - keep - 0.3);
    let vault = match roof? {
        // The slab of the roof lies 5.18 m above the floor.
        Roof::Barrel => Vault { u: a + 1.2, v: z - 1.6, l, r, foot: top + 0.02, crown: top + 2.05, glazed: true },
        // Hardly any room above the ceiling, so it springs from lower beams. It is
        // no wider than the row of gates before it, as in the photograph.
        Roof::Passage => {
            const HALF_WIDE: f64 = 3.5;
            let mid = js::max(l + HALF_WIDE, js::min((left + right) / 2. - 1.55, r - HALF_WIDE));
            let (l, r) = (js::max(l, mid - HALF_WIDE), js::min(r, mid + HALF_WIDE));
            Vault { u: a + 0.9, v: gate - 1.9, l, r, foot: top - 0.5, crown: top + 0.2, glazed: false }
        }
        _ => return None,
    };
    (r - l > 3. && vault.v - vault.u > 3.).then_some(vault)
}
impl Vault {
    /// Height of the barrel over a place, where it is open.
    pub fn over(&self, d: f64, x: f64) -> Option<f64> {
        (d > self.u && d < self.v && x > self.l && x < self.r).then(|| self.height(x))
    }
    pub fn covers(&self, d: f64, x: f64, margin: f64) -> bool {
        d > self.u - margin && d < self.v + margin && x > self.l - margin && x < self.r + margin
    }
    fn height(&self, x: f64) -> f64 {
        let half = (self.r - self.l) / 2.;
        let rise = self.crown - self.foot;
        let round = (half * half + rise * rise) / 2. / rise;
        let t = x - (self.l + self.r) / 2.;
        self.crown - round + js::sqrt(js::max(0., round * round - t * t))
    }
}
const SIDES: usize = 12;
const MAROON: u32 = 0x8f3646;
pub fn barrel(b: &Batch, vault: &Vault, top: f64) {
    let &Vault { u, v, l, r, foot, glazed, .. } = vault;
    let xs: [f64; SIDES + 1] = std::array::from_fn(|i| l + (r - l) * i as f64 / SIDES as f64);
    let at = |i: usize| vault.height(xs[i]);
    if glazed {
        daylight(b);
    }
    for i in 0..SIDES {
        // Glass over the middle, pale sheets towards the eaves.
        let pane = glazed && (3..SIDES - 3).contains(&i);
        let (key, tone) = if pane {
            (DAYLIGHT, 0xf4f7f6)
        } else if glazed {
            (Mat::BASE, 0xd8cfc8)
        } else {
            (Mat::BASE, 0x565b5e)
        };
        b.sweep(key, u, v, &[P3(xs[i], at(i), 1.3), P3(xs[i + 1], at(i + 1), 1.3)], tone, 1., 3.2);
    }
    let (paint, wide, deep) = if glazed { (MAROON, 0.11, 0.26) } else { (0x33383b, 0.05, 0.1) };
    let bays = js::max(2., js::round((v - u) / if glazed { 2.4 } else { 1.25 }));
    for n in js::range_to(0., bays) {
        let d = u + 0.12 + (v - u - 0.24) * n / bays;
        let (p, q) = (d - wide, d + wide);
        let low: [ProfilePoint; SIDES + 1] = std::array::from_fn(|i| P3(xs[i], at(i) - deep, 1.15));
        b.sweep(Mat::PAINT, p, q, &low, paint, 1., 3.2);
        for i in 0..SIDES {
            let (x, y, h, k) = (xs[i], xs[i + 1], at(i), at(i + 1));
            for e in [p, q] {
                b.quad(Mat::PAINT, b.coord(e, x, h - deep), b.coord(e, x, h), b.coord(e, y, k), b.coord(e, y, k - deep), paint, 1.);
            }
        }
        // The feet reach below the ceiling and lean back to the wall.
        if glazed {
            for (x, s) in [(l, 1.), (r, -1.)] {
                let knee = b.coord(d, x + s * 0.1, top - 0.42);
                b.rod(Mat::PAINT, b.coord(d, x + s * 0.1, foot + 0.1), knee, 0.08, paint, 0.2);
                b.rod(Mat::PAINT, knee, b.coord(d, x - s * 0.32, top - 0.06), 0.08, paint, 0.2);
            }
        }
    }
    // Purlins, among them the edges of the glass.
    let lines: &[usize] = if glazed { &[1, 3, 6, 9, 11] } else { &[2, 4, 6, 8, 10] };
    for &i in lines {
        let (x, h, w) = (xs[i], at(i), if glazed { 0.05 } else { 0.03 });
        b.sweep(Mat::PAINT, u, v, &[P(x - w, h), P(x - w, h - 0.12), P(x + w, h - 0.12), P(x + w, h)], paint, 1., 3.2);
    }
    // Steel boards close the sides, plaster the ends.
    let low = js::min(foot, top) - if glazed { 0.16 } else { 0.02 };
    let high = js::max(foot, top) + 0.04;
    for (x, s) in [(l, 1.), (r, -1.)] {
        b.sweep(Mat::STEEL, u, v, &[P(x - s * 0.05, top), P(x - s * 0.05, low), P(x, low), P(x, high)], 0xb6babb, 1., 3.2);
    }
    if glazed {
        for d in [u, v] {
            for i in 0..SIDES {
                let (x, y) = (xs[i], xs[i + 1]);
                b.quad(Mat::BASE, b.coord(d, x, low), b.coord(d, x, at(i)), b.coord(d, y, at(i + 1)), b.coord(d, y, low), 0xd3aca2, 1.);
            }
        }
    } else {
        // The barrel is open at both ends: pale boards from the arch up to the
        // ceiling face the room, and where the arch rises above it a dark one
        // closes the gap from within.
        let down = b.layout_sign(u) > 0.;
        // `s` is the way the board looks along the hall.
        let board = |d: f64, s: f64, [x, y]: [f64; 2], [p, q]: [f64; 2], [h, k]: [f64; 2], tone: u32| {
            let mut c = [b.coord(d, x, p), b.coord(d, y, q), b.coord(d, y, k), b.coord(d, x, h)];
            if (s > 0.) == down {
                c.reverse();
            }
            b.quad(Mat::BASE, c[0], c[1], c[2], c[3], tone, 1.);
        };
        for i in 0..SIDES {
            let (side, arc) = ([xs[i], xs[i + 1]], [at(i), at(i + 1)]);
            let under = arc.map(|h| js::min(h, top));
            let over = arc.map(|h| js::max(h, top));
            for (d, s) in [(u, -1.), (v, 1.)] {
                if under != [top; 2] {
                    board(d, s, side, under, [top; 2], 0xd8d6cc);
                }
                if over != [top; 2] {
                    board(d, -s, side, [top; 2], over, 0x74797b);
                }
            }
        }
    }
    if !glazed {
        // The boards hide tubes that light the ribs from both sides.
        for (x, s) in [(l, 1.), (r, -1.)] {
            b.sweep(Mat::LAMP, u + 0.3, v - 0.3, &[P(x + s * 0.03, low + 0.03), P(x + s * 0.11, low + 0.03)], 0xe8f0ff, 1., 3.2);
        }
    }
}
/// A steel box beam under the barrel, over the gates.
pub fn gate_beam(b: &Batch, vault: &Vault, room: &Room) {
    let d = room.gate + 0.55;
    if vault.glazed && d > vault.u && d < vault.v {
        let (x, w) = ((vault.l + vault.r) / 2., vault.r - vault.l);
        b.box_(Mat::STEEL, d, x, room.top + 0.12, w, 0.42, 0.3, 0xaeb3b5);
        for i in js::range(1., js::round(w / 1.6)) {
            b.box_(Mat::BASE, d, vault.l + i * w / js::round(w / 1.6), room.top + 0.12, 0.012, 0.424, 0.306, 0x6f7476);
        }
    }
}

/// Black cells below a black ceiling.
pub fn grid_ceiling(b: &Batch, &Room { left, right, a, z, top, .. }: &Room) {
    const CELL: f64 = 0.3;
    b.sweep(Mat::BASE, a, z, &[P(left, top + 0.04), P(right, top + 0.04)], 0x191b1e, 1., 3.2);
    let (n, m) = (js::round((right - left) / CELL), js::round((z - a) / CELL));
    for i in js::range(1., n) {
        let x = left + (right - left) * i / n;
        b.sweep(Mat::PAINT, a, z, &[P(x - 0.01, top + 0.04), P(x - 0.01, top - 0.03), P(x + 0.01, top - 0.03), P(x + 0.01, top + 0.04)], 0x3b3f45, 1., 3.2);
    }
    for i in js::range(1., m) {
        let d = a + (z - a) * i / m;
        b.sweep(Mat::PAINT, d - 0.01, d + 0.01, &[P(left, top - 0.028), P(right, top - 0.028)], 0x3b3f45, 1., 3.2);
        for e in [d - 0.01, d + 0.01] {
            b.quad(Mat::PAINT, b.coord(e, left, top - 0.028), b.coord(e, left, top + 0.04), b.coord(e, right, top + 0.04), b.coord(e, right, top - 0.028), 0x33373c, 1.);
        }
    }
}

/// Depth and half width of the steel beams.
const BEAM: [f64; 2] = [0.34, 0.45];
/// Heads that spread along and across, and the beams between them. The lamps
/// keep `clear_of_beams`.
pub fn spread_heads(b: &Batch, &Room { left, right, a, z, y, top, .. }: &Room, posts: &[Post]) {
    // Bright brushed plates in 29399 and 31235. Metal would mirror the dark floor.
    const TONE: u32 = 0xb9bdbe;
    let [deep, half] = BEAM;
    let low = top - deep;
    let mut rows: Vec<f64> = vec![];
    let mut lines: Vec<f64> = vec![];
    for &[d, x, ..] in posts {
        if !rows.iter().any(|r| js::abs(r - x) < 0.1) {
            rows.push(x);
        }
        if !lines.iter().any(|l| js::abs(l - d) < 0.1) {
            lines.push(d);
        }
    }
    for x in rows {
        b.sweep(Mat::PAINT, a, z, &[P(x - half, top), P(x - half, low), P(x + half, low), P(x + half, top)], TONE, 1., 3.2);
    }
    for d in lines {
        // A hair higher, so that the soffits do not fight where they cross.
        b.sweep(Mat::PAINT, d - half, d + half, &[P(left, low + 0.004), P(right, low + 0.004)], TONE, 1., 3.2);
        for e in [d - half, d + half] {
            b.quad(Mat::PAINT, b.coord(e, left, low), b.coord(e, left, top), b.coord(e, right, top), b.coord(e, right, low), TONE, 1.);
        }
    }
    for &[d, x, r, _] in posts {
        let (foot, q, out) = (y + 2.02, r * 0.8 + 0.01, 1.12);
        // Two crossed wedges, as wide as the shaft.
        for along in [false, true] {
            let at = |s: f64, side: f64, h: f64| if along { b.coord(d + s, x + side, h) } else { b.coord(d + side, x + s, h) };
            for s in [-1., 1.] {
                b.quad(Mat::PAINT, at(s * q, -q, foot), at(s * q, q, foot), at(s * out, q, low), at(s * out, -q, low), 0xafb3b4, 1.);
            }
            for side in [-q, q] {
                b.quad(Mat::PAINT, at(-q, side, foot), at(q, side, foot), at(out, side, low), at(-out, side, low), 0xc0c4c5, 1.);
            }
        }
        // Joints of the plates on the shaft.
        for o in [-0.33, 0.33] {
            b.box_(Mat::BASE, d, x + o * q * 2., y + 1.08, 0.012, 1.86, q * 2. + 0.004, 0x74797b);
            b.box_(Mat::BASE, d + o * q * 2., x, y + 1.08, q * 2. + 0.004, 1.86, 0.012, 0x74797b);
        }
    }
}
/// `pitch` between the columns, the first of which stand 3.9 m from the gates.
pub fn clear_of_beams(gate: f64, rows: [f64; 2], pitch: f64, d: f64, x: f64) -> bool {
    let u = js::abs(d - gate) - 3.9;
    let near = js::abs(u - js::max(0., js::round(u / pitch)) * pitch);
    near > BEAM[1] + 0.4 && rows.iter().all(|r| js::abs(x - r) > BEAM[1] + 0.4)
}

/// White tubes in two layers under a pale deck, glass along the eaves.
/// `end`는 지붕이 끝나는 벽이다. 반대쪽 개찰구까지 이어지는 대합실에서는 어귀의 벽 `z`보다 멀다.
pub fn space_frame(b: &Batch, room: &Room, end: f64) {
    const WHITE: u32 = 0xe2e3df;
    let &Room { left, right, a, z: mouths, y, top, lane, .. } = room;
    let z = end;
    daylight(b);
    b.sweep(Mat::BASE, a, z, &[P(left, top), P(right, top)], 0xaeb1af, 1., 3.2);
    for d in js::upto(a + 0.6, z, 0.6) {
        b.sweep(Mat::BASE, d - 0.02, d + 0.02, &[P(left, top - 0.012), P(right, top - 0.012)], 0x858987, 1., 3.2);
    }
    let (high, low) = (top - 0.22, top - 1.5);
    let (n, m) = (js::round((right - left) / 2.6), js::round((z - a) / 2.6));
    let x_at = |i: f64| left + (right - left) * i / n;
    let d_at = |j: f64| a + (z - a) * j / m;
    for i in js::range(1., n) {
        b.pipe(Mat::PAINT, a, z, x_at(i), high, 0.045, WHITE);
    }
    for j in js::range(1., m) {
        b.rod(Mat::PAINT, b.coord(d_at(j), left, high), b.coord(d_at(j), right, high), 0.045, WHITE, 0.);
    }
    for i in js::range(0., n) {
        b.pipe(Mat::PAINT, d_at(0.5), d_at(m - 0.5), x_at(i + 0.5), low, 0.05, WHITE);
    }
    for j in js::range(0., m) {
        b.rod(Mat::PAINT, b.coord(d_at(j + 0.5), x_at(0.5), low), b.coord(d_at(j + 0.5), x_at(n - 0.5), low), 0.05, WHITE, 0.);
        for i in js::range(0., n) {
            let node = b.coord(d_at(j + 0.5), x_at(i + 0.5), low);
            // 길게 이은 쪽의 가는 살은 네모로 깎아 점을 줄인다. 굵기 6 cm이고 바닥에서 6 m 위다.
            let square = if d_at(j) > room.gate + 17.5 { 0.056 } else { 0. };
            for (p, q) in [(0., 0.), (1., 0.), (0., 1.), (1., 1.)] {
                b.rod(Mat::PAINT, node, b.coord(d_at(j + p), x_at(i + q), high), 0.032, WHITE, square);
            }
            // Few lamps hang from the lower layer.
            if i % 2. == 1. && j % 2. == 1. {
                b.box_(Mat::LAMP, d_at(j + 0.5), x_at(i + 0.5), low - 0.12, 0.34, 0.05, 0.34, 0xf4f6ff);
            }
        }
    }
    // Stout cream pipes run through the frame.
    for t in [0.24, 0.76] {
        b.pipe(Mat::PAINT, a, z, left + (right - left) * t, top - 0.85, 0.17, 0xcfc8b2);
    }
    // A band of glass below the eaves on all four sides.
    let (sill, head) = (top - 1.45, top - 0.3);
    let bar = 0xd9dcda;
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(DAYLIGHT, a, z, &[P(x + s * 0.015, sill), P(x + s * 0.015, head)], 0xffffff, 1., 3.2);
        for h in [sill, head] {
            b.sweep(Mat::PAINT, a, z, &[P(x, h - 0.04), P(x + s * 0.09, h - 0.04), P(x + s * 0.09, h + 0.04), P(x, h + 0.04)], bar, 1., 3.2);
        }
        for d in js::upto(a + 1.3, z - 0.4, 1.3) {
            b.box_(Mat::PAINT, d, x + s * 0.04, (sill + head) / 2., 0.07, head - sill, 0.05, bar);
        }
        // Lines of the metal boards between the glass and the shops.
        for h in js::upto(y + 3., sill - 0.2, 0.42) {
            b.sweep(Mat::BASE, a, z, &[P(x + s * 0.008, h), P(x + s * 0.008, h + 0.02)], 0xa7aaa8, 1., 3.2);
        }
    }
    let mid = (left + right) / 2.;
    for (d, s) in [(a, 1.), (z, -1.)] {
        let e = d + s * 0.015;
        b.quad(DAYLIGHT, b.coord(e, left, sill), b.coord(e, left, head), b.coord(e, right, head), b.coord(e, right, sill), 0xffffff, 1.);
        for h in [sill, head] {
            b.box_(Mat::PAINT, d + s * 0.045, mid, h, right - left, 0.08, 0.09, bar);
        }
        for x in js::upto(left + 1.3, right - 0.4, 1.3) {
            b.box_(Mat::PAINT, d + s * 0.04, x, (sill + head) / 2., 0.05, head - sill, 0.07, bar);
        }
    }
    // Steel posts with pairs of round lamps, clear of the way through.
    let x = right - 2.1;
    if x - lane > 1.2 {
        for d in js::upto(room.gate + 4.6, mouths - 4.4, 7.) {
            b.pole(Mat::STEEL, d, x, y + 0.06, 0.16, 0.12, 0xa4a8a9);
            b.pole(Mat::STEEL, d, x, y + 2.6, 0.06, 5.2, 0xb4b8b9);
            for s in [-1., 1.] {
                b.rod(Mat::STEEL, b.coord(d, x, y + 5.), b.coord(d + s * 0.62, x, y + 5.12), 0.025, 0xb4b8b9, 0.);
                b.pole(Mat::STEEL, d + s * 0.62, x, y + 5.08, 0.2, 0.1, 0xb4b8b9);
                b.face(Mat::LAMP, d + s * 0.62, x, y + 5.025, 0.24, 0.24, 0., 0xf4f6ff, HALF);
            }
            b.face(Mat::SHADOW, d, x, y + 0.016, 0.9, 0.9, 0., 0xffffff, -HALF);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> Room {
        Room { left: -8., right: 8., a: 0., z: 27., gate: 8.6, y: 7.62, top: 10.57, lane: 1. }
    }
    #[test]
    fn vaults_stay_under_their_roofs() {
        for (roof, limit) in [(Roof::Barrel, 12.8), (Roof::Passage, 10.9)] {
            let vault = vault_of(Some(roof), &room(), 4.).unwrap();
            let crown = vault.over((vault.u + vault.v) / 2., 0.).unwrap();
            assert!(crown < limit - 0.02, "{roof:?}: {crown}");
            // Heads stay well clear of the lowest edge.
            assert!(js::min(vault.foot, room().top) - 0.5 > room().y + 1.9, "{roof:?}");
            assert!(vault.over(vault.v + 0.1, 0.).is_none());
        }
        assert!(room().y + clear_height("K1S", "P147").unwrap() < 15.6);
    }
    #[test]
    fn lamps_keep_off_the_beams() {
        for k in 0..4 {
            let d = 8.6 + 3.9 + f64::from(k) * 5.2;
            assert!(!clear_of_beams(8.6, [-3., 3.], 5.2, d, 0.));
            assert!(clear_of_beams(8.6, [-3., 3.], 5.2, d + 2.6, 0.));
        }
        assert!(!clear_of_beams(8.6, [-3., 3.], 5.2, 8.6, 3.1));
    }
}
