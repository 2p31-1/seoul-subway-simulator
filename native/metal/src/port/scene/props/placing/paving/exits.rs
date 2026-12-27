//! Pavements of single exits: lines 2, 3, 6 and 7 and the far end of line 1. An
//! exit is here only if two photographs of its station agree on a colour that is
//! not the grey of the road builder, and none of a later year shows it laid
//! anew. Hues are measured beside the granite of the steps where the photograph
//! shows both in the same light, how dark they are is an estimate.
//!
//! What lies before the steps and what lies along the kerb are kept apart. At
//! some exits only the first is red.
use super::*;

/// Ochre and yellowish bricks: #25817, #29259, #4394.
const TAN: Paving = Paving { blocks: 0xf2e6c8, ..PLAIN };
/// Pale red and beige bricks with bands of a darker red: #34412, #34416, #34322.
pub(super) const CLAY: Paving = Paving { blocks: 0xf0dcd2, ..PLAIN };
/// Dull red-brown: #2565, #3723.
const BROWN: Paving = Paving { blocks: 0xd8c9c6, ..PLAIN };

/// Before the steps. Years are those of the photographs, or of the page they
/// come from.
static FRONTS: [(&str, &[&str], Paving); 18] = [
    // #34322, #37390, of 2022. No number is to be seen, the exits share one square.
    ("봉명", &["1", "2"], CLAY),
    // #20691, #20692, #20693, of 2018. Exit 3 has red asphalt (#30354).
    ("용두", &["1", "2", "5"], GREEN),
    // #40931, #24176, #26677, #2398, of 2025 and 2026. Grey ones lie along the kerb.
    ("당산", &["7", "9", "13"], RED),
    // Bands of red and ochre #40928, #41170, of 2025 and 2026.
    ("당산", &["10"], BRICKS),
    // #20821, #1177, of 2018. Dark grey ones lie between them.
    ("경찰병원", &["1", "2"], RED),
    // #4394 of 2024, #42390 of 2014. Pink fields lie between them.
    ("정발산", &["1"], TAN),
    // #18996, #20797, of 2019. The other exits are grey (#24641, #24651, #24652).
    ("구산", &["1"], TAN),
    // #20735, #1128, of 2019. Grey ones lie between them.
    ("역촌", &["1", "2"], TAN),
    // #26341, #434. Grey ones lie along the kerb.
    ("디지털미디어시티", &["2"], RED),
    // #3722, #3723, of 2019, #2565, #2567. No street is near.
    ("월드컵경기장", &["2", "3"], BROWN),
    // #19002, #1163, #25701, of 2014 and 2018.
    ("봉화산", &["1", "5"], GREEN),
    // #28383, #28384, of 2019. Beside exit 1 runs a red strip (#20254, #27139).
    ("상수", &["2", "3"], GREEN),
    // #3721 of 2018, #19001 of 2026.
    ("화랑대", &["6"], GREEN),
    // #44868, #44869, #42537, #44875, #4417, #44863, #44867, #42531, of 2013 to 2024. Green
    // ones lie along the kerb.
    ("삼산체육관", &["1", "2", "3", "4", "5"], RED),
    // #29013 of 2013, #29072 of 2026.
    ("부평구청", &["5", "8"], GREEN),
    // #25817, #25920, and #44384, #6642, #29259, of 2023 and 2024.
    ("부천종합운동장", &["1", "2"], TAN),
    // #20763, #20764, of 2018.
    ("중곡", &["2", "3"], GREEN),
    // #20787, #1154, of 2018.
    ("청담", &["10", "11"], RED),
];

/// Along the kerb: the middle of the street beside these exits, from corner to
/// corner. A street has one colour from end to end of each of its roads, so it
/// changes where another street breaks the pavement.
static STREETS: [(Paving, &[[f64; 2]]); 24] = [
    // 용두 1.
    (GREEN, &[[5312., -903.], [5246., -902.]]),
    // 용두 2.
    (GREEN, &[[5315., -971.], [5313., -914.]]),
    // 용두 5.
    (GREEN, &[[5244., -891.], [5290., -892.], [5310.9, -887.3]]),
    // 경찰병원 1, 2.
    (RED, &[[12989., 7689.], [12979., 7712.], [12970., 7735.], [12944., 7778.], [12890., 7844.], [12869., 7862.], [12864., 7867.], [12842., 7885.]]),
    // 봉명 1.
    (CLAY, &[[14001., 84897.], [13946., 84932.]]),
    // 구산 1.
    (TAN, &[[-5369., -5028.], [-5365., -5059.], [-5364., -5063.]]),
    // 봉화산 1.
    (GREEN, &[[10205., -5599.], [10139., -5633.], [9991., -5712.], [9953., -5733.]]),
    // 봉화산 5.
    (GREEN, &[[9953., -5733.], [9915., -5754.], [9839., -5798.], [9800., -5819.], [9724., -5863.], [9709., -5871.]]),
    // 상수 2.
    (GREEN, &[[-4865., 2024.], [-4843., 2024.], [-4791., 2026.]]),
    // 상수 3.
    (GREEN, &[[-4866., 2115.], [-4865., 2081.], [-4865., 2024.]]),
    // 화랑대 6.
    (GREEN, &[[9485., -5975.], [9501., -5978.], [9517., -5976.]]),
    // 삼산체육관 1.
    (GREEN, &[[-20774., 6924.], [-20837., 6605.]]),
    // 삼산체육관 2, 3.
    (GREEN, &[[-21347., 6580.], [-21154., 6590.], [-21065., 6595.], [-21023., 6598.], [-20977., 6600.], [-20930., 6601.], [-20837., 6605.]]),
    // 삼산체육관 4.
    (GREEN, &[[-20837., 6605.], [-20901., 6332.]]),
    // 부평구청 5.
    (GREEN, &[[-22759., 6493.], [-22736., 6495.], [-22702., 6499.], [-22655., 6501.], [-22561., 6507.]]),
    // 부평구청 8.
    (GREEN, &[[-22780., 6312.], [-22786., 6444.], [-22796., 6459.], [-22814., 6458.]]),
    // 부천종합운동장 1.
    (TAN, &[[-15952., 6724.], [-15921., 6718.], [-15842., 6698.], [-15802., 6689.], [-15732., 6671.], [-15700., 6664.], [-15669., 6656.], [-15643., 6639.]]),
    // 부천종합운동장 2.
    (TAN, &[[-15986., 7177.], [-15980.3, 7047.], [-15973.1, 6930.1], [-15970.3, 6895.1], [-15963., 6753.], [-15960., 6726.]]),
    // 중곡 2.
    (GREEN, &[[9415., -32.], [9372., 68.], [9356., 103.], [9336., 150.], [9250., 345.], [9222., 411.]]),
    // 중곡 3.
    (GREEN, &[[9521., -274.], [9464., -144.], [9432., -69.], [9415., -32.]]),
    // 청담 10, 11.
    (RED, &[[6595., 5179.], [6544., 5190.], [6511., 5198.], [6461., 5209.]]),
    // 정발산 1.
    (TAN, &[[-18126., -10443.], [-18105., -10400.], [-18059., -10300.], [-18042., -10255.], [-18004., -10177.]]),
    // 역촌 1.
    (TAN, &[[-4868., -4478.], [-4878., -4451.], [-4895., -4411.]]),
    // 역촌 2.
    (TAN, &[[-4936., -4569.], [-4910., -4535.], [-4868., -4478.]]),
];

/// Of the pavement at `p`, if it is one of these. An entrance asks at its own
/// place and gets what lies before its steps.
pub(super) fn look(p: Vector3) -> Option<Paving> {
    let off = |[x, z]: [f64; 2]| js::hypot(&[p.x - x, p.z - z]);
    let beside = |[a, b]: [[f64; 2]; 2]| {
        let (u, v) = (b[0] - a[0], b[1] - a[1]);
        let t = js::max(0., js::min(1., ((p.x - a[0]) * u + (p.z - a[1]) * v) / (u * u + v * v)));
        off([a[0] + u * t, a[1] + v * t]) < 1.5
    };
    let street = |line: &[[f64; 2]]| line.windows(2).any(|w| beside([w[0], w[1]])) && line.first().into_iter().chain(line.last()).all(|end| off(*end) > 1.);
    let front = || {
        let e = entrances_near(p.x, p.z).find(|e| off([e.x, e.z]) < 0.5)?;
        FRONTS.iter().find(|(station, exits, _)| *station == e.station && exits.contains(&e.exit)).map(|l| l.2)
    };
    front().or_else(|| STREETS.iter().find(|(_, line)| street(line)).map(|l| l.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_exit_has_its_own_pavement() {
        let rows = || FRONTS.iter().flat_map(|(station, exits, look)| exits.iter().map(move |exit| (*station, *exit, *look)));
        for (station, exit, look) in rows() {
            let at: Vec<_> = entrances().filter(|e| e.station == station && e.exit == exit).collect();
            assert_eq!(at.len(), 1, "{station} {exit}");
            assert_eq!(paving(v3(at[0].x, 0., at[0].z)), look, "{station} {exit}");
            assert_ne!(look, PLAIN);
            assert!(EXITS.iter().all(|l| l.0 != station) && LOOKS.iter().all(|l| l.0 != station), "{station}");
        }
        let all: std::collections::BTreeSet<_> = rows().map(|l| (l.0, l.1)).collect();
        assert_eq!(all.len(), rows().count());
        // The grey ones between them stay as they are.
        let grey = [("당산", "5"), ("구산", "2"), ("역촌", "4"), ("디지털미디어시티", "1"), ("춘의", "3")];
        for (station, exit) in grey {
            let e = entrances().find(|e| e.station == station && e.exit == exit).unwrap();
            assert_eq!(paving(v3(e.x, 0., e.z)), PLAIN, "{station} {exit}");
        }
    }

    #[test]
    fn a_street_changes_its_pavement_at_a_corner() {
        for (look, line) in STREETS {
            for w in line.windows(2) {
                assert_eq!(paving(v3((w[0][0] + w[1][0]) / 2., 0., (w[0][1] + w[1][1]) / 2.)), look, "{w:?}");
            }
            // The corner itself belongs to neither.
            for end in [line[0], line[line.len() - 1]] {
                assert_eq!(super::look(v3(end[0], 0., end[1])), None, "{end:?}");
            }
        }
    }
}
