//! `src/scene/stations/line-floors.ts`.
use crate::js;
use crate::scene::geometry::*;
use crate::scene::platform_finish::PAVING;
use crate::scene::stations::ansan_line::station_key;
use crate::scene::stations::platform_form::Floor;

// Stone set into the platform floors of lines 3 and 4, read from the photographs
// listed in docs/seoul-line34-platforms.md. `u` runs from the platform edge
// inwards and is mirrored at the other edge. Widths come from the count of
// floor stones beside them, and the pitch along the track is an estimate.
struct Piece {
    u: [f64; 2],
    a: f64,
    z: f64,
    color: u32,
}
#[derive(Default)]
pub struct Pattern {
    /// Zero for strips that never end.
    period: f64,
    pieces: Vec<Piece>,
    /// Small octagon tiles in one colour over the whole walkway.
    tiles: Option<u32>,
    /// Plain slabs left along the edges beside the tiles.
    inset: Option<f64>,
    /// Limits of the tiles along the track.
    reach: Option<[f64; 2]>,
}
impl Pattern {
    /// The patterned floor whose map the tiles share.
    pub fn floor(&self) -> Option<Floor> {
        self.tiles.map(|_| Floor::Octagon)
    }
}
const BLACK: u32 = 0x3b3c3f;
fn strip(l: f64, r: f64, a: f64, z: f64, color: u32) -> Piece {
    Piece { u: [l, r], a, z, color }
}
/// One bay of the fret at Dongguk University, laid as bars of a square spiral.
fn fret(color: u32) -> Vec<Piece> {
    let (w, at) = (0.2, 1.75);
    // Across from, across to, along from, along to.
    [[0., 1.2, 0., w], [0., w, w, 2.4], [w, 1., 2.2, 2.4], [0.8, 1., 0.8, 2.2], [0.4, 0.8, 0.8, 1.], [0.4, 0.6, 1., 1.8]]
        .map(|[l, r, a, z]| strip(at + l, at + r, a, z, color))
        .into()
}
/// Darker stones in twos and threes, one stone out of step in every row.
fn chequer(dark: u32) -> Vec<Piece> {
    let mut pieces = vec![];
    for row in js::range(0., 6.) {
        for k in [0., 1.] {
            let u = 1.6 + (row * 0.8 + k * 1.6) % 3.2;
            if u < 4. {
                let color = if row % 2. == 1. { dark } else { dark + 0x0a0a0a };
                pieces.push(strip(u, js::min(4., u + 0.8), row * 0.8, row * 0.8 + 0.8, color));
            }
        }
    }
    pieces
}
fn loose(dark: u32) -> Vec<Piece> {
    [(1.6, 0.), (2.8, 0.8), (2., 1.6), (3.6, 2.), (1.6, 3.2), (3.2, 3.6), (2.4, 4.4)]
        .into_iter()
        .zip([dark + 0x080808, dark].into_iter().cycle())
        .map(|((u, d), color)| strip(u, u + 0.4, d, d + 0.4, color))
        .collect()
}
pub fn floor_pattern(route: &str, id: &str) -> Option<Pattern> {
    let (period, pieces) = match station_key(route, id) {
        // Hongje: broken black strips beside both rows of columns.
        ("K3", "324") => (6.4, vec![strip(1.6, 1.95, 0., 2.6, BLACK),strip(1.6, 1.95, 3.2, 5.8, BLACK),strip(1.95, 2.35, 2.2, 2.6, 0x8d8c89)]),
        // Dongnimmun: a black meander of single stones between the columns.
        ("K3", "326") => (12.4, vec![strip(2.2, 3.4, 2.2, 2.6, BLACK),strip(2.2, 2.6, 2.6, 3.8, BLACK),strip(2.6, 3.4, 3.4, 3.8, BLACK),strip(3.8, 4.6, 3., 3.4, BLACK)]),
        // Daehwa and Suyu: single darker stones scattered along the walkway.
        ("K3", "309") => (4.8, loose(0x8f8a7f)),
        ("K4", "414") => (4.8, loose(0x8b8b87)),
        // Maebong: pale lines along the platform with small black insets.
        ("K3", "343") => (1.6, vec![strip(1.95, 2.03, 0., 1.6, 0xc9c9c4),strip(3.55, 3.63, 0., 1.6, 0xc9c9c4),strip(1.6, 1.76, 0., 0.16, 0x37393b),strip(2.8, 2.96, 0.8, 0.96, 0x37393b),strip(4., 4.16, 0., 0.16, 0x37393b)]),
        ("K3", "332") => (2.6, fret(0x9a8670)),
        ("K3", "333") => (4.8, chequer(0x77766f)),
        // Geumho: dark bars across the walkway.
        ("K3", "334") => (1.6, vec![strip(1.6, 3.4, 0., 0.8, 0x8b8a84)]),
        ("K3", "323") => (4.8, chequer(0x9b9b99)),
        // Jongno 3-ga: a dark strip outside each row of columns.
        ("K3", "329") => (0., vec![strip(1.4, 1.75, 0., 0., 0x6a6a6c)]),
        ("K3", "330") => (4.8, chequer(0x8f8e8b)),
        // Suseo: brown bars across the walkway.
        ("K3", "349") => (9.4, vec![strip(1.1, 5., 0., 0.3, 0x9a6f58)]),
        // Seoul Racecourse Park: orange granite among beige slabs.
        ("K4", "436") => (4.8, chequer(0xb8936f)),
        // Baengma: dark slabs behind the yellow studs, some three and a half metres
        // long (353). Their spacing along the track is an estimate.
        ("Kc" | "KcS", "K324") => (9., vec![strip(1.45, 2.05, 0., 3.6, 0x55565a)]),
        // Yadang: short dark bars across the middle of the walkway (18935).
        ("Kc" | "KcS", "K328") => (1.8, vec![strip(2.4, 4.7, 0., 0.2, 0x4c4e55)]),
        // Daeseong-ri: dark bars across the middle of the walkway, every other one
        // set back (26757, 27834).
        ("Kf" | "KfG", "P131") => (3.6, vec![strip(2.1, 3.7, 0., 0.6, 0x6b6c70), strip(2.7, 3.7, 1.8, 2.4, 0x6b6c70)]),
        ("K4", "417") => (4.8, chequer(0xa59b95)),
        // Hansung University: a grey grid.
        ("K4", "419") => (6.4, vec![strip(1.2, 1.6, 0., 6.4, 0x84858a),strip(1.6, 4.4, 0., 0.4, 0x84858a)]),
        ("K4", "421") => (0., vec![strip(1.1, 1.7, 0., 0., 0xc9c7c2)]),
        ("K4", "433") => (0., vec![strip(4.05, 4.45, 0., 0., 0xd8cfc6)]),
        // Side platforms. Pieces past the wall are cut.
        ("K3", "318") => (4.8, chequer(0x968b86)),
        // Ilsan line: pink granite among the grey stones.
        ("K3", "310") => (4.8, chequer(0xb49a8f)),
        ("K3", "311") => (4.8, chequer(0xb0978c)),
        ("K3", "312") => (4.8, chequer(0xb39e94)),
        ("K3", "313") => (4.8, chequer(0xb2947f)),
        ("K4", "410") => (4.8, chequer(0x8a7365)),
        // Bulgwang: bars of darker stone in two staggered rows.
        ("K3", "322") => (2.4, vec![strip(1.2, 3., 0., 1.2, 0x8f8e8a),strip(3., 5.7, 1.2, 2.4, 0x8f8e8a)]),
        // Express Bus Terminal: loose dark stones along the walkway.
        ("K3", "339") => (3.2, vec![strip(1.6, 2., 0., 0.4, 0x5d5d61),strip(2.4, 2.8, 0.8, 1.2, 0x5d5d61),strip(2., 2.4, 1.6, 2., 0x5d5d61),strip(3.2, 3.6, 2.4, 2.8, 0x5d5d61)]),
        ("K3", "335") => (4.8, chequer(0x86857f)),
        // Yangjae: stepped patches between the edge and the walkway.
        ("K3", "342") => (4.8, vec![strip(1.2, 1.8, 0., 1.6, 0x8f867b),strip(1.8, 2.4, 0.8, 2.4, 0x8f867b),strip(2.4, 3., 1.6, 3.2, 0x8f867b)]),
        // Irwon: white tiles in grey frames.
        ("K3", "348") => (5.6, vec![strip(1.2, 1.7, 0., 5.6, 0x838281),strip(1.7, 5.7, 0., 0.6, 0x838281)]),
        // Garak Market: black bars out of step.
        ("K3", "350") => (4.8, vec![strip(1.2, 3.4, 0., 0.3, 0x45464a),strip(2.6, 5., 2.4, 2.7, 0x45464a)]),
        ("K3", "351") => (9.4, vec![strip(1.1, 5.7, 0., 0.6, 0x434449)]),
        ("K4", "431") => (4.8, chequer(0x9d9684)),
        // Miasageori: small dark stones out of step.
        ("K4", "416") => (1.6, vec![strip(1.4, 1.6, 0., 0.2, 0x6b6a68),strip(2.2, 2.4, 0., 0.2, 0x6b6a68),strip(3., 3.2, 0., 0.2, 0x6b6a68),strip(1.8, 2., 0.8, 1., 0x6b6a68),strip(2.6, 2.8, 0.8, 1., 0x6b6a68),strip(3.4, 3.6, 0.8, 1., 0x6b6a68)]),
        // Chongshin University: pale green stones among the grey ones.
        ("K4", "432") => (6.4, vec![strip(1.2, 2., 0., 0.4, 0xa3bba8),strip(2.4, 2.8, 0., 1.2, 0xa3bba8),strip(1.6, 2.4, 2.4, 2.8, 0xa3bba8),strip(3.2, 3.6, 2., 3.2, 0xa3bba8),strip(2.4, 3.2, 4., 4.4, 0xa3bba8),strip(1.2, 1.6, 4.4, 5.6, 0xa3bba8)]),
        // Mia: a dark band beside the yellow studs that steps inwards and breaks off.
        ("K4", "415") => (6.4, vec![strip(1.15, 1.5, 0., 2.4, 0x55565a),strip(1.35, 1.7, 2.4, 2.8, 0x55565a),strip(1.55, 1.9, 2.8, 5.2, 0x55565a)]),
        ("K4", "434") => (3.2, vec![strip(1.6, 2.4, 0., 1.2, 0x8b8a88),strip(2.8, 3.6, 1.6, 2.8, 0x8b8a88)]),
        ("K4", "435") => (4.8, chequer(0x8f8e84)),
        ("K4", "442") => (4.8, vec![strip(2.8, 3., 0., 4.8, 0x7d7e80),strip(1.1, 2.8, 0., 0.2, 0x7d7e80),strip(3., 5.7, 0., 0.2, 0x7d7e80)]),
        ("K4", "425") => (0., vec![strip(2.3, 2.7, 0., 0., 0x7d7d7c)]),
        // Seoul Station: slanted grey bars inside a dark line, laid as steps.
        ("K4", "426") => {
            // Four bars across, each out of step by .3, twice in a bay.
            let mut pieces = vec![strip(2., 2.2, 0., 2.4, 0x434547)];
            for a in [0., 1.2] {
                for k in [0., 1., 2., 3.] {
                    let from = (a + k * 0.3) % 2.4;
                    pieces.push(strip(2.3 + k * 0.5, 2.8 + k * 0.5, from, from + 0.6, 0x737578));
                }
            }
            (2.4, pieces)
        },
        // Sangnoksu and Gojan: green tiles with nested octagons.
        ("K4", "448") => return Some(Pattern { tiles: Some(0x9faa97), ..Pattern::default() }),
        ("K4", "451") => return Some(Pattern { tiles: Some(0xa9ada0), ..Pattern::default() }),
        // Ansan: the same tiles down the middle of one half, plain slabs elsewhere.
        // Which half they lie in is an estimate.
        ("K4", "453") => return Some(Pattern { tiles: Some(0xaab09f), inset: Some(2.1), reach: Some([-96., 8.]), ..Pattern::default() }),
        _ => return None,
    };
    Some(Pattern { period, pieces, ..Pattern::default() })
}

/// Lay the pattern between `a` and `z`. `origin` and `light` are those of the
/// paving below. `wall` is the closed side of a side platform, which has only
/// one edge to measure from.
#[allow(clippy::too_many_arguments)]
pub fn lay_floor(
    b: &Batch,
    pattern: &Pattern,
    a: f64,
    z: f64,
    [left, right]: [f64; 2],
    f: f64,
    origin: f64,
    light: &dyn Fn(f64, f64, f64) -> f64,
    wall: f64,
) {
    let h = f + 0.004;
    let lay = |l: f64, r: f64, from: f64, to: f64, color: u32| {
        let finish = Sweep { lum: Some(light), uv_origin: origin, ..Default::default() };
        b.sweep_with(PAVING, from, to, &[P3(l, h, 1.16), P3(r, h, 1.16)], color, 1.6, 1.55, finish);
    };
    let place = |&Piece { u: [l, far], color, .. }: &Piece, from: f64, to: f64| {
        // Leave the middle clear where the platform tapers, and stop at a wall.
        let closed = wall != 0.;
        let r = if closed { js::min(far, right - left - 0.12) } else { far };
        if r - l < 0.1 || r > (right - left) / 2. && !closed {
            return;
        }
        if wall >= 0. {
            lay(left + l, left + r, from, to, color);
        }
        if wall <= 0. {
            lay(right - r, right - l, from, to, color);
        }
    };
    if let Some(color) = pattern.tiles {
        let inset = pattern.inset.unwrap_or(1.08);
        let l = left + if wall >= 0. { inset } else { 0.12 };
        let r = right - if wall <= 0. { inset } else { 0.12 };
        let [a, z] = pattern.reach.map_or([a, z], |[from, to]| [js::max(a, origin + from), js::min(z, origin + to)]);
        if z - a < 0.1 || r - l < 0.4 {
            return;
        }
        let pitch = Floor::Octagon.pitch();
        let finish = Sweep { lum: Some(light), uv_origin: js::round(origin / pitch) * pitch, ..Default::default() };
        let row = [P3(l, h, 1.1), P3((l + r) / 2., h, 1.1), P3(r, h, 1.1)];
        b.sweep_with(Floor::Octagon.material(), a, z, &row, color, pitch, 1.55, finish);
        return;
    }
    let period = pattern.period;
    if period == 0. {
        return pattern.pieces.iter().for_each(|s| place(s, a, z));
    }
    let first = js::floor((a - origin) / period);
    for base in js::range(first, f64::INFINITY).map(|k| origin + k * period).take_while(|base| *base < z) {
        // Pieces are cut at the ends of a section, so neighbours never overlap.
        for s in &pattern.pieces {
            let from = js::max(a, base + s.a);
            let to = js::min(z, base + s.z);
            if to - from > 0.05 {
                place(s, from, to);
            }
        }
    }
}
