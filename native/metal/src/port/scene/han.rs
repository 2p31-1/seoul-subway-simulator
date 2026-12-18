//! `src/scene/han.ts`.
use crate::course::{Course, HanCrossing, Platform};
use crate::js;
use crate::lines::{clamp, mix, smoothstep};

// Sections across K1 fast, K1 and K1S limited in seoul.json, projected
// normal to the outbound D track. Metres from its north abutment, then
// offsets east to west: B, A, D (down/up), C (down/up). OSM ways
// 298992058,311747034,311747058,37928390,315423454,299211069.
// The six roads bunch up before crossing the north bank. On the south
// bank A first diverges from D and then converges sharply towards it.
#[rustfmt::skip]
const SECTIONS: [[f64; 7]; 19] = [
    [-500., -10.3, -5.2, 0., 5.7, 15.2, 22.6],
    [-450., -10.8, -5.4, 0., 6.4, 11.3, 16.8],
    [-300., -8.3, -3.9, 0., 4.0, 8.6, 13.1],
    [-200., -9.0, -4.5, 0., 4.4, 9.0, 13.5],
    [-100., -12.5, -8.5, 0., 4.2, 13.5, 17.6],
    [0., -14.8, -10.3, 0., 4.4, 17.1, 21.1],
    [150., -16.7, -12.6, 0., 4.4, 19.3, 23.4],
    [340., -33.8, -15.7, 0., 4.4, 21.9, 26.2],
    [475., -44.2, -17.8, 0., 4.4, 23.8, 28.2],
    [750., -53.7, -22.2, 0., 4.4, 27.6, 32.3],
    [1111., -57.5, -28.2, 0., 4.4, 32.3, 37.4],
    [1161., -59.5, -31.8, 0., 4.5, 30.1, 35.6],
    [1211., -58.2, -33.6, 0., 4.6, 28.7, 34.2],
    [1261., -54.0, -34.0, 0., 4.8, 24.4, 29.4],
    [1311., -45.4, -30.9, 0., 4.1, 19.5, 24.4],
    [1361., -36.7, -27.8, 0., 4.1, 17.1, 21.8],
    [1411., -29.9, -22.5, 0., 4.6, 17.0, 21.7],
    [1461., -25.7, -16.9, 0., 4.9, 17.1, 21.8],
    [1511., -24.4, -14.9, 0., 4.5, 16.7, 21.2],
];
// On the curve the same cross section 300 m past D's south abutment
// lies farther along the outside roads than the inside ones.
const SOUTH_RUN: [f64; 6] = [332., 319., 300., 296., 287., 284.];
pub fn han_position(h: &HanCrossing, d: f64) -> f64 {
    (d - h.north) / (h.south - h.north)
}
pub fn on_han(c: &Course, d: f64) -> bool {
    let Some(han) = &c.track.han else { return false };
    let t = han_position(han, d);
    t >= 0. && t <= 1.
}
// Station section in metres from the midpoint between local tracks.
// OSM rails 380135998, 380135997, 380136000, 380135999, 45121376,
// 299211068 and sidings 380136024 and 298992063.
const NORYANGJIN: [f64; 6] = [-28., -18., -2.6, 2.6, 14.8, 18.6];
// East to west under the mall. Platforms 2/3 and 4/5 occupy the
// wider intervals, followed by the single northbound face of 6.
// The centre spacings are estimates. Retain both ends of the existing
// ladder, including the two elevated lines to Hyochang Park.
const YONGSAN: [f64; 14] = [-38., -34., -22., -18., -6., -2., 10., 22., 26., 38., 42., 54., 58., 70.];
fn yongsan_centre(pair: usize) -> f64 {
    (YONGSAN[pair + 2] + YONGSAN[pair + 3]) / 2.
}
fn yongsan_blend(pair: usize, y: f64) -> f64 {
    if pair == 4 { 0. } else { 1. - smoothstep(115., 260., y.abs()) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Apron {
    pub left: f64,
    pub right: f64,
    pub fence: f64,
}
// KORAIL cab ride vVKWyFbRGKY at 1:07:20 shows the left-hand
// screen doors on 6. The opposite platform serves 4 and 5.
pub fn yongsan_aprons(c: &Course, st: &Platform) -> Vec<Apron> {
    let layout = han_layout(c, st.d).expect("the Han layout reaches Yongsan");
    let origin = layout.gap / 2. - c.dir * yongsan_centre(layout.pair);
    [1, 3, 5]
        .map(|i| {
            let a = origin + c.dir * (YONGSAN[i] + st.edge);
            // Leave the back fence of 6 inside the platform, clear of intercity stock.
            let z = origin + c.dir * (YONGSAN[i + 1] - st.edge - if i == 5 { 0.18 } else { 0. });
            Apron { left: js::min(a, z), right: js::max(a, z), fence: if i == 5 { c.dir } else { 0. } }
        })
        .to_vec()
}

#[derive(Clone, Debug, PartialEq)]
pub struct HanLayout {
    pub positions: Vec<f64>,
    pub pair: usize,
    pub gap: f64,
    pub y: f64,
}
pub fn han_layout(c: &Course, d: f64) -> Option<HanLayout> {
    let h = c.track.han.as_ref()?;
    let (y, n) = ((d - h.yongsan) * c.dir, (d - h.noryangjin) * c.dir);
    if y < -650. || n > 460. {
        return None;
    }
    let t = han_position(h, d);
    let pair = match h.road.as_str() {
        "main" => 4,
        "local" => 2,
        _ => 0,
    };
    let road = pair + if c.dir == 1. { 0 } else { 1 };
    let m = if t < 0. {
        (d - h.north) * c.dir
    } else if t > 1. {
        1111. + (d - h.south) * c.dir * 300. / SOUTH_RUN[road]
    } else {
        1111. * t
    };
    let mut i = 1;
    while i < SECTIONS.len() - 1 && SECTIONS[i][0] < m {
        i += 1;
    }
    let (a, b) = (&SECTIONS[i - 1], &SECTIONS[i]);
    let f = clamp((m - a[0]) / (b[0] - a[0]), 0., 1.);
    let pos = |j: usize| mix(a[j + 1], b[j + 1], f);
    let is_north = t <= 0.;
    let yard = if is_north { y } else { n };
    // The unmapped ladder among the platform faces is illustrative.
    let blend = smoothstep(116., if is_north { 495. } else { 260. }, if is_north { yard } else { -yard });
    let fade = 1. - smoothstep(146., if is_north { 624. } else { 441. }, js::max(0., if is_north { -yard } else { yard }));
    let gauge = NORYANGJIN[pair + 1] - NORYANGJIN[pair];
    let spread = if pair == 4 { 8.08 } else { 0.14 };
    let approach = if is_north {
        3.86 + spread * (1. - smoothstep(105., 216., yard.abs()))
    } else {
        mix(3.86, gauge, fade)
    };
    let gap = mix(approach, pos(pair + 1) - pos(pair), blend);
    let centre = c.dir * gap / 2.;
    let shift = (pos(pair) + pos(pair + 1)) / 2.;
    let hub = yongsan_blend(pair, y);
    let positions = (0..NORYANGJIN.len())
        .map(|j| {
            if j == pair || j == pair + 1 {
                return if j == road { 0. } else { gap };
            }
            let side = if j < pair { -1. } else { 1. };
            let step = if j < pair { pair - j } else { j - pair - 1 };
            let far = if is_north {
                [10., 22., 26., 38.][step - 1]
            } else {
                (NORYANGJIN[j] - NORYANGJIN[pair] - gauge / 2.).abs()
            };
            let station = side * mix(gap / 2., far, fade);
            let relative = mix(mix(station, pos(j) - shift, blend), YONGSAN[j + 2] - yongsan_centre(pair), hub);
            (centre + relative) * c.dir
        })
        .collect();
    Some(HanLayout { positions, pair, gap, y })
}

// Positions of the extra Yongsan platform faces, shared by the yard
// formation, clearance envelope and overhead portals. Each additional
// siding tapers onto a running line outside the platform area.
pub fn han_siding(c: &Course, d: f64) -> Vec<f64> {
    let Some(HanLayout { pair, positions: p, y, gap }) = han_layout(c, d) else { return vec![] };
    let mut out = vec![];
    const SPACING: [f64; 8] = [10., 22., 26., 38., 42., 54., 58., 70.];
    let hub = yongsan_blend(pair, y);
    for s in [-1., 1.] {
        let last = if s < 0. { pair } else { 4 - pair };
        let anchor = if s < 0. { p[0] } else { p[5] };
        for i in last..if s < 0. { 4 } else { 8 } {
            let step = (i - last) as f64;
            let cut = 1. - smoothstep(125. + 13. * step, 370. + 28. * step, y.abs());
            // The express approach has two extra yard roads east of the
            // active pair and two fewer at the west edge (14 total).
            let mut x = s * SPACING[i];
            if js::truthy(hub) {
                let slot = if s < 0. { pair as i32 + 1 - i as i32 } else { (4 + pair + i) as i32 };
                let yard = if slot < 0 { YONGSAN[0] + 4. * slot as f64 } else { YONGSAN[slot as usize] };
                x = mix(x, yard - yongsan_centre(pair), hub);
            }
            out.push(mix(anchor, gap * 0.5 + c.dir * x, cut));
        }
    }
    let cut = 1. - smoothstep(135., 326., (c.track.han.as_ref().unwrap().noryangjin - d).abs());
    out.push(p[1] + c.dir * 4.6 * cut);
    out.push(p[5] + c.dir * 3.8 * cut);
    out
}
