//! What stands along the ticket halls: shops let into the walls, lockers,
//! machines, light boxes and signs round the columns, and how many gates and
//! how much floor a hall has for them. hall_plans.json says what the
//! photographs show at each station. The order along the walls and all sizes
//! are estimates. Names and pictures are made up.
use super::hall_garden::planting;
use super::own_halls::Post;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::geom::color;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::platform_finish::{GLOSS_PAVING, PAVING_PITCH};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

/// Top of a shop with its board. The wall goes on above it.
pub const HEAD: f64 = 2.75;
/// Height of the way into a shop, and depth of the room.
const DOOR: f64 = 2.2;
const DEEP: f64 = 3.;
/// From the gates to the first thing on each wall, clear of the ticket
/// machines and the network map on the left, and from the last one to the end,
/// clear of the staff room on the right.
const FIRST: [f64; 2] = [12.4, 4.4];
const LAST: [f64; 2] = [1.2, 5.4];
const GAP: f64 = 0.5;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Stand {
    Mart,
    Cafe,
    Bakery,
    Clothes,
    Cosmetics,
    Flowers,
    Food,
    Phone,
    /// A shop behind its shutter.
    Shut,
    Lockers,
    Vend,
    /// Plan of the station on two posts.
    Info,
    Posters,
}
use Stand::*;
impl Stand {
    /// Let into the wall.
    pub fn shop(self) -> bool {
        !matches!(self, Lockers | Vend | Info | Posters)
    }
    fn width(self) -> f64 {
        match self {
            Lockers => 3.,
            Vend => 2.2,
            Info => 2.9,
            Posters => 2.5,
            Shut => 4.2,
            Mart | Clothes => 6.,
            _ => 4.8,
        }
    }
}
/// Beside the columns outside the gates.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Near {
    Atm,
    /// Masks and water for an emergency.
    Relief,
    /// Lit pictures on four sides, between two columns.
    Totem,
    /// A slim light box that leans on the column.
    Pane,
}
/// Print round the columns.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Around {
    Guide,
    Ads,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    route: String,
    ids: Vec<String>,
    /// Numbers of the photographs in the survey.
    #[allow(dead_code)]
    photos: Vec<u32>,
    /// Narrow gates.
    lanes: Option<f64>,
    #[serde(default)]
    left: Vec<Stand>,
    #[serde(default)]
    right: Vec<Stand>,
    #[serde(default)]
    near: Vec<Near>,
    around: Option<Around>,
}
static PLANS: LazyLock<HashMap<(String, String), Arc<Plan>>> = LazyLock::new(|| {
    let rows: Vec<Plan> = serde_json::from_str(include_str!("hall_plans.json")).unwrap();
    let mut plans = HashMap::new();
    for row in rows {
        let row = Arc::new(row);
        for id in &row.ids {
            plans.insert((row.route.clone(), id.clone()), row.clone());
        }
    }
    plans
});
/// Whether the halls are to look as on the web, which nothing asks for any
/// more. Its branches are to go.
pub fn plain_halls() -> bool {
    WEB_LOOK
}
/// Lines that share a prefix share a row.
pub fn hall_plan(route: &str, id: &str) -> Option<Arc<Plan>> {
    if plain_halls() {
        return None;
    }
    PLANS.get(&(route.get(..2).unwrap_or(route).into(), id.into())).cloned()
}
/// Narrow gates of a hall. The rows on photographs of about
/// two hundred stations have two to fourteen, half of them six or fewer.
pub fn hall_lanes(route: &str, id: &str, exits: usize) -> f64 {
    let usual = match exits {
        _ if plain_halls() => 9.,
        1..=3 => 4.,
        0 | 4..=7 => 6.,
        _ => 8.,
    };
    hall_plan(route, id).and_then(|p| p.lanes).unwrap_or(usual)
}
/// Whether the hall is one of a small station, with one to three exits. Those
/// without photographs of shops or a long row of gates are shorter and have two ticket machines.
pub fn small_hall(route: &str, id: &str, exits: usize) -> bool {
    !plain_halls() && (1..=3).contains(&exits) && hall_plan(route, id).is_none_or(|p| p.left.is_empty() && p.right.is_empty() && p.lanes.is_none_or(|n| n < 6.))
}
/// Length of the floor outside the gates, `usual` or as much as the shops need.
/// `exits` where the hall may be shorter than usual.
pub fn hall_free(route: &str, id: &str, exits: Option<usize>, usual: f64) -> f64 {
    let least = match exits {
        Some(n) if small_hall(route, id, n) => js::min(usual, if n < 3 { 14.2 } else { 15.8 }),
        _ => usual,
    };
    let Some(plan) = hall_plan(route, id) else { return least };
    let run = |side: usize, list: &[Stand]| {
        if list.is_empty() { 0. } else { FIRST[side] + list.iter().map(|k| k.width() + GAP).sum::<f64>() + LAST[side] }
    };
    js::max(least, js::max(run(0, &plan.left), run(1, &plan.right)))
}

/// One thing on a wall, from `u` to `v` along the hall.
#[derive(Clone, Copy, Debug)]
pub struct Bay {
    pub stand: Stand,
    pub u: f64,
    pub v: f64,
}
/// What there is room for on the left and the right wall. Walls with windows
/// and those of halls above the ground stay whole. Below the tracks of Line 3
/// things stand before the wall, but no shop goes through it to the street.
pub fn hall_bays(hall: &Hall, plan: Option<&Plan>) -> [Vec<Bay>; 2] {
    let below = hall.under && plan.is_some_and(|p| p.route == "K3");
    let Some(plan) = plan.filter(|_| hall.windows.is_none() && (below || !hall.doors && !hall.under) && hall.high.is_none()) else {
        return Default::default();
    };
    [&plan.left, &plan.right].into_iter().enumerate().map(|(i, list)| {
        let mut at = hall.gate + FIRST[i];
        let mut bays = vec![];
        for &stand in list.iter().filter(|stand| !below || !stand.shop()) {
            let bay = Bay { stand, u: at, v: at + stand.width() };
            if bay.v > hall.z - LAST[i] + 0.01 {
                break;
            }
            at = bay.v + GAP;
            bays.push(bay);
        }
        bays
    }).collect::<Vec<_>>().try_into().unwrap()
}
/// Stretches of a wall from `a` to `z` beside its shops.
pub fn whole_wall(bays: &[Bay], a: f64, z: f64) -> Vec<[f64; 2]> {
    let mut runs = vec![];
    let mut from = a;
    for bay in bays.iter().filter(|bay| bay.stand.shop()) {
        runs.push([from, bay.u]);
        from = bay.v;
    }
    runs.push([from, z]);
    runs
}

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
pub(super) fn write(p: &Pen, text: &str, x: f64, y: f64, size: f64, width: f64, color: &str) {
    p.set_fill_style(css(color));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 700, size));
    p.fill_text(text, x, y, Some(width));
}
fn arrow(p: &Pen, x: f64, y: f64, r: f64, turn: f64) {
    p.save();
    p.translate(x, y);
    p.rotate(turn);
    p.set_stroke_style(css("#fff"));
    p.set_line_width(r * 0.3);
    p.begin_path();
    p.move_to(0., r);
    p.line_to(0., -r * 0.8);
    p.move_to(-r * 0.72, -r * 0.12);
    p.line_to(0., -r * 0.86);
    p.line_to(r * 0.72, -r * 0.12);
    p.stroke();
    p.restore();
}
fn print(b: &Batch, name: &str, w: f64, h: f64, glow: f64, draw: impl FnOnce(&Pen)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        b.kit.sign(name, &Arc::new(canvas_map(w, h, |p, _, _| draw(p))), glow);
    }
    b.own_sign(key);
    key
}

/// Ground and print of the board, and what it says.
fn board_of(stand: Stand) -> (&'static str, &'static str, &'static str) {
    match stand {
        Mart => ("#1f6fb8", "#ffffff", "편의점   24시간"),
        Cafe => ("#2b2320", "#f3e3c4", "커피 · 음료"),
        Bakery => ("#6a4022", "#ffe7b0", "갓 구운 빵"),
        Clothes => ("#f4f2ee", "#2b2a30", "의류 · 잡화"),
        Cosmetics => ("#e58aa8", "#ffffff", "화장품"),
        Flowers => ("#3f7a48", "#fff6d8", "꽃 · 화분"),
        Food => ("#f0b21f", "#4a2412", "김밥 · 어묵"),
        Phone => ("#26282d", "#8fe0ff", "휴대폰 용품"),
        _ => ("#5c6166", "#c9ccce", "의류"),
    }
}
/// Shelves with goods, or lit menus over a counter.
fn paint_goods(p: &Pen, stand: Stand) {
    let rng = random(stand as u32 as f64 * 977. + 31.);
    let pick = |list: &[&'static str]| list[(rng.next() * list.len() as f64) as usize];
    match stand {
        Cafe | Bakery | Food => {
            let ground = if stand == Food { "#e9d9b4" } else { "#6d4a31" };
            rect(p, ground, 0., 0., 512., 256.);
            for i in 0..4 {
                let x = 24. + f64::from(i) * 120.;
                rect(p, if stand == Food { "#c23b22" } else { "#1d1a19" }, x, 20., 104., 78.);
                for j in 0..5 {
                    let y = 32. + f64::from(j) * 13.;
                    rect(p, "#f6ead2", x + 8., y, 38. + rng.next() * 18., 5.);
                    rect(p, "#ffc95a", x + 78., y, 18., 5.);
                }
            }
            rect(p, "#3a2c24", 0., 112., 512., 8.);
            rect(p, "#3a2c24", 0., 172., 512., 8.);
            let mut x = 8.;
            while x < 500. {
                let w = 10. + rng.next() * 14.;
                let h = 18. + rng.next() * 26.;
                rect(p, pick(&["#d8a45c", "#b8763a", "#f1e6d2", "#8c5a34", "#c9ced1", "#e8c98a"]), x, 172. - h, w, h);
                x += w + 5.;
            }
            rect(p, "#4b3528", 0., 180., 512., 76.);
        }
        _ => {
            rect(p, "#eceae4", 0., 0., 512., 256.);
            let (rows, wide, colors): (i32, f64, &[&'static str]) = match stand {
                Clothes => (2, 11., &["#2c2e36", "#8f3d3f", "#d9d2c2", "#54688a", "#a8a29a", "#c9a26b", "#3d5546", "#e4e2df", "#6b6862"]),
                Cosmetics => (5, 9., &["#f6d3dd", "#ffffff", "#e58aa8", "#d9c2a5", "#b9d8cf", "#c4486b"]),
                Phone => (4, 15., &["#20242a", "#3a8fd0", "#e2574c", "#f3f4f5", "#7cc7a0", "#d9b13c"]),
                Flowers => (3, 13., &["#4d8a49", "#d8517a", "#f2c53d", "#f7f3ee", "#7a4c9c", "#2f6d3c", "#e5743c"]),
                _ => (5, 12., &["#d8362f", "#f2b827", "#2d7fc4", "#3c9a4f", "#f5f2ea", "#7a4a2d", "#ec7d2c", "#5b3b8c"]),
            };
            let deep = 256. / f64::from(rows);
            for row in 0..rows {
                let base = f64::from(row + 1) * deep - 6.;
                let mut x = 4.;
                while x < 506. {
                    let w = wide * (0.7 + rng.next() * 0.6);
                    let h = (deep - 14.) * if stand == Clothes { 0.86 + rng.next() * 0.14 } else { 0.5 + rng.next() * 0.45 };
                    let shade = pick(colors);
                    // The same thing stands several times in a row.
                    for _ in 0..1 + (rng.next() * 4.) as i32 {
                        if x < 506. {
                            let top = if stand == Clothes { base - deep + 14. } else { base - h };
                            rect(p, shade, x, top, w, h);
                            if stand != Clothes {
                                rect(p, "#ffffff59", x, top + h * 0.3, w, h * 0.16);
                            }
                            x += w + 1.5;
                        }
                    }
                }
                rect(p, if stand == Clothes { "#8c8f92" } else { "#c3c5c4" }, 0., if stand == Clothes { base - deep + 11. } else { base }, 512., 5.);
            }
        }
    }
}
fn shop(b: &Batch, wall: f64, s: f64, y: f64, &Bay { stand, u, v }: &Bay) {
    let mid = (u + v) / 2.;
    let w = v - u;
    // `q` goes into the wall.
    let at = |q: f64| wall - s * q;
    let (ground, ink, text) = board_of(stand);
    let shut = stand == Shut;
    let frame = if matches!(stand, Clothes | Cosmetics | Flowers) { 0xd6d5d0 } else { 0x35373b };
    let sign = print(b, &format!("Hall shop {stand:?}"), 1024., 104., if shut { 0.6 } else { 1.05 }, |p| {
        rect(p, ground, 0., 0., 1024., 104.);
        rect(p, ink, 0., 98., 1024., 3.);
        write(p, text, 512., 52., 66., 900., ink);
    });
    b.box_(Mat::PAINT, mid, at(-0.02), y + (DOOR + HEAD) / 2., 0.2, HEAD - DOOR, w, frame);
    b.face(sign, mid, wall + s * 0.125, y + (DOOR + HEAD) / 2., w - 0.06, HEAD - DOOR - 0.06, s * HALF, WHITE, 0.);
    for d in [u + 0.05, v - 0.05] {
        b.box_(Mat::PAINT, d, at(0.02), y + DOOR / 2., 0.16, DOOR, 0.1, frame);
    }
    if shut {
        let slats = print(b, "Hall shop shutter", 128., 256., 0.62, |p| {
            rect(p, "#aeb2b3", 0., 0., 128., 256.);
            for i in 0..32 {
                rect(p, "#8b9092", 0., f64::from(i) * 8., 128., 2.);
                rect(p, "#c4c7c7", 0., f64::from(i) * 8. + 3., 128., 2.);
            }
            rect(p, "#6b7073", 0., 244., 128., 12.);
        });
        for i in 0..3 {
            let l = (w - 0.2) / 3.;
            b.face(slats, u + 0.1 + (f64::from(i) + 0.5) * l, at(0.08), y + DOOR / 2., l, DOOR, s * HALF, WHITE, 0.);
        }
        return;
    }
    let goods = print(b, &format!("Hall goods {stand:?}"), 512., 256., 0.95, |p| paint_goods(p, stand));
    b.face(goods, mid, at(DEEP - 0.01), y + 1.3, w, 2.6, s * HALF, WHITE, 0.);
    b.face(goods, u + 0.01, at(DEEP / 2.), y + 1.3, DEEP, 2.6, PI, WHITE, 0.);
    b.face(goods, v - 0.01, at(DEEP / 2.), y + 1.3, DEEP, 2.6, 0., WHITE, 0.);
    let floor = if matches!(stand, Cafe | Bakery) { 0xa98a68 } else { 0xd3d1ca };
    let (l, r) = (js::min(wall, at(DEEP)), js::max(wall, at(DEEP)));
    b.sweep(GLOSS_PAVING, u, v, &[P(l, y + 0.004), P(r, y + 0.004)], floor, PAVING_PITCH, 3.2);
    b.sweep(Mat::BASE, u, v, &[P(l, y + 2.6), P(r, y + 2.6)], tint(0xf6f3ec, 1.3), 1., 3.2);
    for q in [0.8, 2.1] {
        b.box_(Mat::LAMP, mid, at(q), y + 2.585, 0.16, 0.02, w - 0.8, 0xf4f3ff);
    }
    // Glass on both sides of the way in, or an open front.
    let open = matches!(stand, Clothes | Flowers | Food);
    if !open {
        for [p, q] in [[u + 0.1, mid - 0.95], [mid + 0.95, v - 0.1]] {
            b.sweep(Mat::GLASS, p, q, &[P(at(0.06), y + 0.12), P(at(0.06), y + DOOR)], 0xdfeaec, 1., 3.2);
            for h in [0.06, 1.02] {
                b.box_(Mat::PAINT, (p + q) / 2., at(0.06), y + h, 0.07, if h < 0.1 { 0.12 } else { 0.05 }, q - p, frame);
            }
            for d in [p, q] {
                b.box_(Mat::PAINT, d, at(0.06), y + DOOR / 2., 0.07, DOOR, 0.06, frame);
            }
        }
    }
    let rng = random(u * 53. + 7.);
    let pick = |list: &[u32]| list[(rng.next() * list.len() as f64) as usize];
    match stand {
        Clothes => {
            const CLOTH: &[u32] = &[0x2c2e36, 0x8f3d3f, 0xd9d2c2, 0x54688a, 0xa8a29a, 0xc9a26b, 0x3d5546, 0xe4e2df];
            for (from, to) in [(u + 0.4, mid - 0.7), (mid + 0.7, v - 0.4)] {
                b.box_(Mat::CHROME, (from + to) / 2., at(0.55), y + 1.5, 0.03, 0.03, to - from, 0xd0d3d4);
                for d in [from, to] {
                    b.box_(Mat::CHROME, d, at(0.55), y + 0.75, 0.03, 1.5, 0.03, 0xd0d3d4);
                    b.box_(Mat::CHROME, d, at(0.55), y + 0.03, 0.5, 0.03, 0.03, 0xd0d3d4);
                }
                let n = js::floor((to - from) / 0.13);
                for i in js::range(0., n) {
                    let tall = 0.72 + rng.next() * 0.3;
                    let d = from + (i + 0.5) * (to - from) / n;
                    b.box_(Mat::BASE, d, at(0.55), y + 1.46 - tall / 2., 0.42, tall, 0.07, pick(CLOTH));
                }
            }
        }
        Flowers => {
            for (i, h) in [0.18, 0.4, 0.62].into_iter().enumerate() {
                b.box_(Mat::BASE, mid, at(0.35 + i as f64 * 0.42), y + h / 2., 0.42, h, w - 1.9, 0x8a6a48);
            }
            for i in 0..3 {
                let q = 0.35 + f64::from(i) * 0.42;
                let h = 0.18 + f64::from(i) * 0.22;
                planting(b, u + f64::from(i), 11, 0.7, 0., |along, _| b.coord(u + 1.1 + along * (w - 2.2), at(q), y + h));
            }
        }
        Food | Bakery => {
            let q = if stand == Food { 0.42 } else { 1.05 };
            let (from, to) = (u + 0.3, if stand == Food { v - 1.1 } else { v - 0.3 });
            let (d, l) = ((from + to) / 2., to - from);
            b.box_(Mat::BASE, d, at(q), y + 0.45, 0.62, 0.9, l, if stand == Food { 0xc7452c } else { 0x7b5436 });
            b.box_(Mat::STEEL, d, at(q), y + 0.915, 0.66, 0.03, l + 0.04, 0xc6cacb);
            for i in js::range(0., js::floor(l / 0.42)) {
                b.box_(Mat::BASE, from + (i + 0.5) * 0.42, at(q), y + 0.97, 0.42, 0.08, 0.32, pick(&[0xd8a45c, 0xb8763a, 0xe8c98a, 0x7f4a26, 0xe9e2cf]));
            }
            b.box_(Mat::GLASS, d, at(q - 0.28), y + 1.12, 0.012, 0.38, l, 0xe6eff0);
        }
        Cafe => {
            b.box_(Mat::BASE, mid + 0.5, at(1.75), y + 0.52, 0.6, 1.04, w - 1.6, 0x5a3f2c);
            b.box_(Mat::BASE, mid + 0.5, at(1.75), y + 1.06, 0.7, 0.04, w - 1.5, 0xe5e0d6);
            b.box_(Mat::STEEL, mid + 1.1, at(1.85), y + 1.28, 0.45, 0.4, 0.7, 0xaeb3b5);
            b.box_(Mat::RUBBER, mid - 0.2, at(1.65), y + 1.24, 0.06, 0.26, 0.34, 0x1b1e21);
            for d in [u + 0.8, v - 0.8] {
                b.pole(Mat::STEEL, d, at(0.7), y + 0.36, 0.03, 0.72, 0x4a4d50);
                b.pole(Mat::BASE, d, at(0.7), y + 0.735, 0.29, 0.03, 0xb98c5e);
            }
        }
        _ => {
            // Two low racks across the shop, with goods on top.
            const PACK: &[u32] = &[0xd8362f, 0xf2b827, 0x2d7fc4, 0x3c9a4f, 0xf5f2ea, 0xec7d2c, 0xe58aa8, 0x20242a];
            for d in [mid - 1.5, mid + 1.5] {
                b.box_(Mat::BASE, d, at(1.35), y + 0.45, 1.5, 0.9, 0.55, 0xe6e4de);
                for i in 0..6 {
                    for k in [-0.13, 0.13] {
                        let h = 0.1 + rng.next() * 0.16;
                        b.box_(Mat::BASE, d + k, at(0.75 + f64::from(i) * 0.24), y + 0.9 + h / 2., 0.17, h, 0.17, pick(PACK));
                    }
                }
            }
            b.box_(Mat::BASE, v - 0.75, at(2.4), y + 0.5, 0.55, 1., 1.2, 0x8f9396);
            b.box_(Mat::RUBBER, v - 0.75, at(2.35), y + 1.13, 0.06, 0.24, 0.32, 0x1b1e21);
        }
    }
}
/// Sheets for the light boxes. Nobody advertises here.
fn poster(b: &Batch, i: usize) -> Mat {
    let (ground, band, ink, head, line) = [
        ("#f3c21c", "#23418f", "#1d2433", "겨울 음악회", "토요일 저녁 7시"),
        ("#1f6d7a", "#f2e7c9", "#ffffff", "책 읽는 지하철", "한 정거장 한 쪽"),
        ("#f5efe6", "#c94c3d", "#2a2a2e", "도시락 도시", "아침을 드세요"),
        ("#2d2f4e", "#f08a4b", "#ffffff", "밤 산책", "강을 따라 걷기"),
    ][i % 4];
    print(b, &format!("Hall light poster {}", i % 4), 256., 480., 1.12, |p| {
        rect(p, ground, 0., 0., 256., 480.);
        let rng = random(i as f64 * 71. + 5.);
        p.set_fill_style(css(band));
        for _ in 0..7 {
            p.begin_path();
            p.arc(20. + rng.next() * 216., 190. + rng.next() * 150., 14. + rng.next() * 44., 0., PI * 2.);
            p.fill();
        }
        write(p, head, 128., 70., 42., 232., ink);
        write(p, line, 128., 122., 23., 220., ink);
        rect(p, band, 0., 420., 256., 60.);
    })
}
fn stand(b: &Batch, wall: f64, s: f64, y: f64, bay: &Bay) {
    let &Bay { stand, u, v } = bay;
    let mid = (u + v) / 2.;
    let w = v - u;
    match stand {
        Lockers => {
            if super::kn_survey::bay_lockers(b, mid, [wall, s, y], w) {
                return;
            }
            let doors = print(b, "Hall lockers", 768., 512., 0.86, |p| {
                rect(p, "#8f969a", 0., 0., 768., 512.);
                rect(p, "#2f7d5b", 0., 0., 768., 52.);
                write(p, "물품보관함", 384., 27., 32., 300., "#fff");
                for i in 0..7 {
                    let x = 12. + f64::from(i) * 107.;
                    if i == 3 {
                        rect(p, "#2a2f33", x, 64., 101., 432.);
                        rect(p, "#58b6e8", x + 14., 130., 73., 96.);
                        rect(p, "#c8ccce", x + 22., 262., 57., 34.);
                        continue;
                    }
                    // Large boxes at the foot.
                    for (top, h) in [(64., 96.), (164., 96.), (264., 96.), (364., 132.)] {
                        rect(p, "#6f777b", x, top, 101., h);
                        rect(p, "#c9cdcf", x + 3., top + 3., 95., h - 6.);
                        rect(p, "#3b4246", x + 78., top + h / 2. - 12., 10., 24.);
                        rect(p, "#f3f4f2", x + 12., top + 12., 26., 16.);
                    }
                }
            });
            b.box_(Mat::STEEL, mid, wall + s * 0.31, y + 0.98, 0.6, 1.96, w, 0x8b9296);
            b.face(doors, mid, wall + s * 0.615, y + 0.98, w, 1.96, s * HALF, WHITE, 0.);
        }
        Vend => {
            for (i, d) in [mid - 0.55, mid + 0.55].into_iter().enumerate() {
                let shade = [0xb8292b, 0x2456a6][i];
                let front = print(b, &format!("Hall drinks {i}"), 256., 480., 0.98, |p| {
                    rect(p, &format!("#{shade:06x}"), 0., 0., 256., 480.);
                    rect(p, "#eef4f6", 14., 16., 228., 262.);
                    let rng = random(i as f64 * 37. + 3.);
                    let list = ["#d8362f", "#f2b827", "#2d7fc4", "#3c9a4f", "#7a4a2d", "#e9eef0"];
                    for row in 0..3 {
                        for k in 0..8 {
                            let x = 22. + f64::from(k) * 27.;
                            let top = 28. + f64::from(row) * 84.;
                            rect(p, list[(rng.next() * 6.) as usize], x, top, 20., 54.);
                            rect(p, "#22272b", x, top + 60., 20., 8.);
                        }
                    }
                    rect(p, "#22272b", 176., 296., 62., 84.);
                    rect(p, "#63d0ff", 184., 304., 46., 26.);
                    rect(p, "#15181a", 26., 402., 150., 46.);
                    write(p, "음료", 90., 338., 46., 130., "#fff");
                });
                b.box_(Mat::PAINT, d, wall + s * 0.41, y + 0.94, 0.78, 1.84, 1., shade);
                b.face(front, d, wall + s * 0.803, y + 0.94, 0.98, 1.82, s * HALF, WHITE, 0.);
            }
        }
        Info => {
            let plan = station_plan(b);
            let x = wall + s * 0.3;
            for d in [u + 0.04, v - 0.04] {
                b.pole(Mat::STEEL, d, x, y + 1.1, 0.035, 2.2, 0xc3c8c9);
            }
            b.box_(Mat::STEEL, mid, x, y + 1.38, 0.06, 1.6, w - 0.12, 0xaab0b2);
            b.face(plan, mid, x + s * 0.034, y + 1.38, w - 0.2, 1.52, s * HALF, WHITE, 0.);
        }
        _ => {
            for (i, d) in [mid - 0.62, mid + 0.62].into_iter().enumerate() {
                b.box_(Mat::RUBBER, d, wall + s * 0.06, y + 1.38, 0.12, 2.04, 1.12, 0x24272a);
                b.face(poster(b, i + js::floor(js::abs(u)) as usize), d, wall + s * 0.124, y + 1.38, 1.02, 1.9, s * HALF, WHITE, 0.);
            }
        }
    }
}
/// One lit sheet over a red strip and a white one in a black case, turned to
/// the way out (30105, 30108, 29672, 32199, 32669). Its size is an estimate.
fn pane(b: &Batch, i: usize, d: f64, x: f64, y: f64) {
    b.box_(Mat::RUBBER, d, x, y + 1.02, 0.86, 2.04, 0.26, 0x1b1d20);
    b.face(poster(b, i + 1), d + 0.142, x, y + 1.27, 0.72, 1.32, PI, WHITE, 0.);
    b.box_(Mat::PAINT, d + 0.134, x, y + 0.54, 0.72, 0.07, 0.014, 0xc3312c);
    b.box_(Mat::PAINT, d + 0.134, x, y + 0.4, 0.72, 0.18, 0.014, 0xe6e8e8);
}
fn machine(b: &Batch, near: Near, d: f64, x: f64, y: f64) {
    if near == Near::Atm {
        // Blue cabinets with a white foot (26825, 30406).
        let front = print(b, "Hall cash machine", 256., 640., 0.92, |p| {
            rect(p, "#1c3fae", 0., 0., 256., 640.);
            write(p, "현금지급기", 128., 44., 40., 226., "#fff");
            rect(p, "#122a70", 18., 84., 220., 250.);
            rect(p, "#b9c3cb", 40., 110., 176., 214.);
            rect(p, "#1d2b38", 62., 126., 132., 96.);
            rect(p, "#4fb0e0", 70., 134., 116., 80.);
            for i in 0..12 {
                rect(p, "#4a535a", 72. + f64::from(i % 3) * 26., 240. + f64::from(i / 3) * 18., 20., 12.);
            }
            rect(p, "#2b3238", 160., 244., 40., 10.);
            rect(p, "#2b3238", 160., 272., 40., 26.);
            rect(p, "#eef0f1", 28., 346., 200., 280.);
            rect(p, "#1c3fae", 88., 430., 80., 6.);
        });
        b.box_(Mat::PAINT, d, x, y + 1.03, 0.86, 2.06, 0.72, 0x1c3fae);
        b.face(front, d + 0.364, x, y + 1.03, 0.84, 2.04, PI, WHITE, 0.);
        b.box_(Mat::BASE, d + 0.42, x, y + 0.5, 0.62, 0.94, 0.12, 0xe9ebec);
    } else {
        // Masks behind glass in a blue cabinet under a lit sheet (25665, 26783).
        let front = print(b, "Hall relief cabinet", 256., 560., 0.94, |p| {
            rect(p, "#3f6fb5", 0., 0., 256., 560.);
            rect(p, "#f4f6f4", 16., 16., 224., 170.);
            rect(p, "#4d9e66", 28., 60., 200., 10.);
            rect(p, "#9aa3a8", 28., 86., 160., 8.);
            rect(p, "#9aa3a8", 28., 106., 184., 8.);
            write(p, "구호용품 보관함", 128., 214., 30., 226., "#fff");
            rect(p, "#1e2c3d", 20., 244., 216., 290.);
            for row in 0..3 {
                for i in 0..4 {
                    rect(p, "#8c7a5f", 28. + f64::from(i) * 52., 262. + f64::from(row) * 92., 44., 66.);
                }
                rect(p, "#7ba3d6", 20., 330. + f64::from(row) * 92., 216., 6.);
            }
        });
        b.box_(Mat::PAINT, d, x, y + 0.98, 0.9, 1.96, 0.46, 0x3f6fb5);
        b.face(front, d + 0.234, x, y + 0.98, 0.88, 1.92, PI, WHITE, 0.);
    }
}

/// Sheet of the information boards: the levels of the station and the streets
/// around it under a blue head.
pub(super) fn station_plan(b: &Batch) -> Mat {
    print(b, "Hall station plan", 768., 448., 0.98, |p| {
        rect(p, "#f5f5f1", 0., 0., 768., 448.);
        rect(p, "#23306e", 0., 0., 768., 62.);
        write(p, "i   종합안내도   Information", 384., 32., 36., 640., "#fff");
        // The levels of a station, drawn aslant one above the other.
        for (y, color) in [(120., "#e6b9b4"), (190., "#cfd3d6"), (260., "#b9d6bf")] {
            p.set_fill_style(css(color));
            p.begin_path();
            p.move_to(60., y + 56.);
            p.line_to(360., y - 30.);
            p.line_to(410., y - 8.);
            p.line_to(110., y + 80.);
            p.fill();
            for i in 0..5 {
                rect(p, "#7d8489", 120. + f64::from(i) * 52., y + 42. - f64::from(i) * 15., 16., 9.);
            }
        }
        rect(p, "#dfe8dc", 452., 84., 290., 250.);
        for i in 0..5 {
            rect(p, "#ffffff", 452., 104. + f64::from(i) * 52., 290., 9.);
            rect(p, "#ffffff", 480. + f64::from(i) * 56., 84., 9., 250.);
        }
        rect(p, "#e0463c", 584., 198., 22., 22.);
        for i in 0..6 {
            rect(p, "#f2c62d", 60. + f64::from(i) * 112., 368., 24., 24.);
            rect(p, "#8b9094", 92. + f64::from(i) * 112., 372., 66., 6.);
            rect(p, "#8b9094", 92. + f64::from(i) * 112., 384., 44., 6.);
        }
    })
}
/// Everything of a plan. `posts` are the columns, `exits` the numbers for the
/// signs round them.
pub fn hall_stands(b: &Batch, id: &str, hall: &Hall, plan: Option<&Plan>, bays: &[Vec<Bay>; 2], posts: &[Post], ads: &[Mat], line: u32, exits: &[&str]) {
    let y = hall.y;
    for (list, (wall, s)) in bays.iter().zip([(hall.left, 1.), (hall.right, -1.)]) {
        for bay in list {
            if bay.stand.shop() { shop(b, wall, s, y, bay) } else { stand(b, wall, s, y, bay) }
        }
    }
    let Some(plan) = plan else { return };
    // Columns outside the gates, the first pair keeps the way to them free.
    let mut out: Vec<Post> = posts.iter().copied().filter(|p| p[0] > hall.gate + 5. && p[0] < hall.z - 4.).collect();
    js::sort_by(&mut out, |p, q| p[0] - q[0]);
    for (i, &near) in plan.near.iter().enumerate() {
        if near == Near::Pane {
            if let Some(&[d, x, r, _]) = out.get(i * 3 % out.len().max(1)) {
                pane(b, i, d + r + 0.15, x, y);
            }
            continue;
        }
        // On both sides in turn.
        if near != Near::Totem {
            if let Some(&[d, x, r, _]) = out.get(i * 3 % out.len().max(1)) {
                machine(b, near, d + r + if near == Near::Atm { 0.42 } else { 0.28 }, x, y);
            }
            continue;
        }
        // They may stand nearer the gates than the machines do.
        let mut row: Vec<Post> = posts.iter().copied().filter(|p| p[0] > hall.gate + 3. && p[0] < hall.z - 2.).collect();
        js::sort_by(&mut row, |p, q| p[0] - q[0]);
        let after = |p: &Post| row.iter().find(|q| q[0] > p[0] + 1. && js::abs(q[1] - p[1]) < 0.1);
        let pairs: Vec<[f64; 2]> = row.iter().filter_map(|p| Some([(p[0] + after(p)?[0]) / 2. + 0.6, p[1]])).collect();
        let Some(&[at, x]) = pairs.get(i * 3 % pairs.len().max(1)) else { continue };
        b.box_(Mat::RUBBER, at, x, y + 1.08, 1.12, 2.16, 1.12, 0x1a1c1f);
        for k in 0..4 {
            let yaw = f64::from(k) * HALF;
            let (dd, dx) = [(-0.564, 0.), (0., 0.564), (0.564, 0.), (0., -0.564)][k as usize];
            // A face with yaw 0 looks back along the line, one with a quarter to the right of it.
            b.face(poster(b, k as usize + i), at + dd, x + dx, y + 1.16, 0.86, 1.61, yaw, WHITE, 0.);
        }
    }
    let Some(around) = plan.around else { return };
    let sheet = (around == Around::Guide).then(|| {
        print(b, &format!("Hall column guide {} {id}", &*b.course.line.code), 384., 512., 1., |p| {
            rect(p, "#2c2f3d", 0., 0., 384., 512.);
            rect(p, &format!("#{line:06x}"), 0., 0., 384., 18.);
            arrow(p, 60., 92., 30., PI);
            write(p, "타는 곳", 214., 82., 56., 220., "#fff");
            write(p, "Tracks", 214., 128., 28., 220., "#cfd3da");
            rect(p, "#6a7082", 24., 170., 336., 3.);
            arrow(p, 60., 236., 30., 0.);
            write(p, "나가는 곳", 214., 226., 56., 250., "#ffcf30");
            write(p, "Way out", 214., 272., 28., 220., "#cfd3da");
            for (i, e) in exits.iter().take(8).enumerate() {
                let (x, y) = (40. + (i % 4) as f64 * 80., 318. + (i / 4) as f64 * 84.);
                rect(p, "#ffcf30", x, y, 64., 64.);
                write(p, e, x + 32., y + 34., 40., 56., "#1c2024");
            }
        })
    });
    for (i, &[d, x, r, _]) in out.iter().enumerate() {
        if i % 2 != i / 2 % 2 {
            continue;
        }
        let Some(key) = sheet.or_else(|| ads.get(i % ads.len().max(1)).copied()) else { continue };
        let round = b.kit.has(key) && r > 0.;
        let wide = r * WRAP_ANGLE;
        if round {
            // One towards the exits, one towards the gates.
            for yaw in [0., PI] {
                b.wrap(key, d, x, y + 1.55, r + 0.012, wide * if sheet.is_some() { 512. / 384. } else { 1. }, yaw, color(0xffffff));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stripes, glass and brick of these halls run along the whole wall.
    const DRESSED: [&str; 10] = ["K3 325", "K4 408", "K4 422", "K4 424", "K4 425", "K4 426", "K4 427", "K4 429", "K4 435", "K4 438"];

    #[test]
    fn plans_are_sound() {
        let rows: Vec<Plan> = serde_json::from_str(include_str!("hall_plans.json")).unwrap();
        let mut seen = std::collections::HashSet::new();
        for row in &rows {
            assert!(!row.photos.is_empty(), "{row:?}");
            assert!(row.lanes.is_none_or(|n| (2. ..=14.).contains(&n)), "{row:?}");
            for id in &row.ids {
                let key = format!("{} {id}", row.route);
                let shops = row.left.iter().chain(&row.right).any(|k| k.shop());
                assert!(!shops || !DRESSED.contains(&&*key), "{key} has a dressed wall");
                assert!(seen.insert(key), "{} {id} twice", row.route);
            }
        }
        assert!(rows.len() > 40);
    }

    /// A sheet whose drawing stops halfway stays blank without a word.
    #[test]
    fn goods_can_be_painted() {
        for stand in [Mart, Cafe, Bakery, Clothes, Cosmetics, Flowers, Food, Phone] {
            paint_goods(&Pen::new(512., 256.), stand);
            let (ground, ink, _) = board_of(stand);
            css(ground);
            css(ink);
        }
    }

    #[test]
    fn a_hall_has_room_for_its_shops() {
        assert_eq!([1, 3, 5].map(|n| hall_free("K5", "none", Some(n), 17.5)), [14.2, 15.8, 17.5]);
        for (route, id) in PLANS.keys() {
            let plan = hall_plan(route, id).unwrap();
            let gate = 100.;
            let hall = Hall { gate, z: gate + hall_free(route, id, None, 17.5), ..Hall::default() };
            let bays = hall_bays(&hall, Some(&plan));
            assert_eq!([bays[0].len(), bays[1].len()], [plan.left.len(), plan.right.len()], "{route} {id}");
            assert!(hall.z - gate < 40., "{route} {id} is too long");
            for (side, list) in bays.iter().enumerate() {
                let runs = whole_wall(list, 80., hall.z);
                let shops: f64 = list.iter().filter(|b| b.stand.shop()).map(|b| b.v - b.u).sum();
                let wall: f64 = runs.iter().map(|[u, v]| v - u).sum();
                assert!((shops + wall - (hall.z - 80.)).abs() < 1e-9, "{route} {id} {side}");
                assert!(runs.iter().all(|[u, v]| v >= u));
            }
        }
    }
}
