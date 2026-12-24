//! The ends of the cars that let one look or walk into the next car.
//!
//! The web reference closed the ends of these fleets with a small-windowed
//! door. In the photographs four driverless fleets and the new Line 5 trains
//! have a wide opening, and the Uijeongbu cars a locked door with a tall pane.
//! The sizes are estimated from the seats and doors next to them.
//!
//! - Line 5: https://mediahub.seoul.go.kr/archives/2004829
//! - Ui-Sinseol: https://2427junction.com/61a-8ui17.jpg, 61a-8ui18.jpg
//! - Sillim: https://2427junction.com/61a-8sl13.jpg
//! - Gimpo: https://2427junction.com/61a-8gp18.jpg
//! - Airport maglev: https://2427junction.com/61a-8i119.jpg
//! - Uijeongbu: https://2427junction.com/61a-8u104.jpg, 61a-8u108.jpg
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::shell::CarSpace;
use crate::train::util::*;

const WALL: f64 = rgb(0xe9eae8);
const STEEL: f64 = rgb(0xb4b7b8);
const DARK: f64 = rgb(0x24282c);

/// Fleets with an opening between the cars that the older code closed.
pub fn walk_through(code: &str) -> bool {
    matches!(code, "K5" | "Kl" | "Km" | "Kn" | "Kp")
}

/// The top of the opening. The light rail displays hang right above it.
fn head(f: &TrainSpec, g: &CarSpace) -> f64 {
    let sign = if f.code == "K5" { g.ceiling } else { g.ceiling - 0.355 };
    js::min(f.floor + 1.955, sign)
}

/// A wide opening that shows the next car, `side` pointing into the saloon.
/// The extinguisher stands in a niche on the right of whoever faces the end.
pub fn open_gangway(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, z: f64, side: f64) {
    let b = f.floor;
    let w = g.half - 0.112;
    let gap = 0.556;
    let head = head(f, g);
    let tall = head - b;
    let five = f.code == "K5";
    let at = |v: f64| flat_at(z + side * v);
    for k in SIDES {
        m.sheet(LINING, WALL, &at(0.), k * gap, b, k * w, g.ceiling, None);
        m.sheet(LINING, rgb(0x9da2a4), &at(0.004), k * gap, b, k * w, b + 0.062, None);
        if five {
            // The jamb, then the edge of the glass leaf slid into the wall.
            m.box_(RAIL, STEEL, [k * (gap + 0.018), b + tall / 2., z + side * 0.012], [0.05, tall, 0.036]);
            m.box_(RAIL, rgb(0xc7cacb), [k * (gap - 0.012), b + tall / 2., z - side * 0.02], [0.044, tall, 0.03]);
            m.box_(RUBBER, DARK, [k * (gap - 0.037), b + tall / 2., z - side * 0.02], [0.008, tall, 0.024]);
        } else {
            m.box_(RUBBER, rgb(0x596065), [k * (gap - 0.004), b + tall / 2., z + side * 0.012], [0.075, tall, 0.05]);
        }
        m.box_(RUBBER, rgb(0x3d4448), [k * (gap - 0.012), b + tall / 2., z - side * 0.09], [0.05, tall, 0.13]);
    }
    m.sheet(LINING, WALL, &at(0.), -gap, head, gap, g.ceiling, None);
    if !five {
        m.box_(RUBBER, rgb(0x596065), [0., head - 0.02, z + side * 0.012], [gap * 2., 0.06, 0.05]);
    }
    m.box_(RAIL, STEEL, [0., b + 0.009, z], [gap * 2., 0.018, 0.138]);
    if !m.detailed {
        return;
    }
    for n in js::range(0., 4.) {
        m.box_(RAIL, rgb(0xc4c8c8), [0., b + 0.019, z + n * 0.032 - 0.048], [gap * 1.8, 0.004, 0.012]);
        if !five {
            for k in SIDES {
                m.box_(RUBBER, rgb(0x787f83), [k * (gap - 0.04), b + tall / 2., z - side * (0.04 + n * 0.034)], [0.012, tall, 0.012]);
            }
        }
    }
    if matches!(&*f.code, "Kl" | "Km") {
        // The articulated trains turn on a round plate. Its far half lies
        // under the bellows.
        m.ring(RAIL, rgb(0xb9bdbd), &top_at(b + 0.0045), 0., z, 1.3, 1.3, 0.65, 0.028);
    }

    // Right of the opening: the service hatch, the notice and the niche.
    let x = side * js::min(0.79, (gap + w) / 2. + 0.01);
    m.ring(RAIL, rgb(0xaeb3b5), &at(0.003), x, b + 1.36, 0.3, 0.4, 0.012, 0.005);
    m.sticker(STICKER, PLACARD.call, &at(0.005), x, b + 1.38, side * 0.152, 0.218);
    m.round(LINING, rgb(0xbfc2c1), &at(0.002), x, b + 0.52, 0.28, 0.71, 0.06, 5.);
    m.ring(LINING, rgb(0xf0f1ef), &at(0.004), x, b + 0.52, 0.31, 0.74, 0.07, 0.028);
    let bottle = z + side * 0.075;
    m.rod(GEL, rgb(0xb62125), [x, b + 0.23, bottle], [x, b + 0.65, bottle], 0.068, 14., 0.068, true);
    m.box_(RUBBER, rgb(0x2b3131), [x, b + 0.69, bottle], [0.11, 0.045, 0.06]);
    m.box_(RAIL, rgb(0xc3c7c8), [x, b + 0.45, bottle], [0.15, 0.03, 0.13]);

    // Left of it: a latched cabinet door with the priority strip.
    let y = if five { 1.68 } else { 1.5 };
    m.sticker(STICKER, PLACARD.access_bar, &at(0.005), -side * js::min(0.98, (gap + w) / 2. + 0.03), b + y, side * 0.32, 0.071);
    m.housing(RAIL, rgb(0x74797c), [-side * (gap + 0.11), b + 1.22, z + side * 0.006], [0.036, 0.13, 0.014], 0.006, 'z', 3.);

    // The back rest over the space for wheelchairs and prams.
    let pad = match &*f.code {
        "Kl" => Some(rgb(0x5f7a3a)),
        "Km" => Some(rgb(0x9a846c)),
        _ => None,
    };
    if let Some(color) = pad.filter(|_| side < 0.) {
        let last = f.doors[f.doors.len() - 1] + f.door_width / 2.;
        let [mid, long] = [(last + z) / 2., js::min(0.72, z - last - 0.3)];
        let d = g.half - 0.115;
        if long > 0.3 {
            m.housing(UPHOLSTERY, color, [d - 0.07, b + 0.8, mid], [0.12, 0.17, long], 0.05, 'x', 4.);
            for q in SIDES {
                m.rod(RAIL, STEEL, [d - 0.005, b + 0.93, mid + q * long * 0.44], [d - 0.1, b + 0.93, mid + q * long * 0.44], 0.011, 8., 0.011, true);
            }
            let rail = [d - 0.1, b + 0.93];
            m.rod(RAIL, STEEL, [rail[0], rail[1], mid - long * 0.44], [rail[0], rail[1], mid + long * 0.44], 0.011, 8., 0.011, true);
        }
    }
}

const PANE_WIDTH: f64 = 0.36;
const PANE_FOOT: f64 = 0.16;
const PANE_HEAD: f64 = 1.78;
/// The window left of that door, seen from the saloon: its near and far edge,
/// foot and head. A cabinet stands on the other side.
const LIGHT_BESIDE: [f64; 4] = [0.4, 0.76, 0.98, 1.8];

/// The wall on both sides of the pane, with the hole for the window at `open`.
fn beside_the_door(m: &CoachMesh, skin: Finish, color: f64, face: Surface, open: f64, [b, foot, top]: [f64; 3], w: f64) {
    let [l, r, lo, hi] = LIGHT_BESIDE;
    let half = PANE_WIDTH / 2.;
    let part = |x0: f64, y0: f64, x1: f64, y1: f64| m.sheet(skin, color, face, open * x0, y0, open * x1, y1, None);
    part(-half, foot, -w, top);
    part(half, foot, l, top);
    part(l, foot, r, b + lo);
    part(l, b + hi, r, top);
    part(r, foot, w, top);
}

/// The locked door at the coupled end of a VAL 208, with its tall pane.
pub fn glazed_end(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, z: f64, side: f64) {
    let b = f.floor;
    let w = g.half - 0.112;
    let at = |v: f64| flat_at(z + side * v);
    let half = PANE_WIDTH / 2.;
    beside_the_door(m, LINING, WALL, &at(0.), -side, [b, b, g.ceiling], w);
    m.sheet(LINING, WALL, &at(0.), -half, b, half, b + PANE_FOOT, None);
    m.sheet(LINING, WALL, &at(0.), -half, b + PANE_HEAD, half, g.ceiling, None);
    let middle = b + (PANE_FOOT + PANE_HEAD) / 2.;
    m.sheet(PANE, rgb(0xc3d0d2), &at(-0.006), -half, b + PANE_FOOT, half, b + PANE_HEAD, None);
    m.ring(RAIL, rgb(0xc9cccb), &at(0.004), 0., middle, PANE_WIDTH + 0.05, PANE_HEAD - PANE_FOOT + 0.05, 0.03, 0.03);
    let [l, r, lo, hi] = LIGHT_BESIDE;
    m.sheet(PANE, rgb(0xc3d0d2), &at(-0.006), -side * l, b + lo, -side * r, b + hi, None);
    m.ring(RUBBER, DARK, &at(0.004), -side * (l + r) / 2., b + (lo + hi) / 2., r - l + 0.03, hi - lo + 0.03, 0.03, 0.02);
    m.ring(RAIL, rgb(0x8f9596), &at(0.003), 0., b + 0.965, 0.66, 1.9, 0.02, 0.012);
    if m.detailed {
        m.box_(RAIL, STEEL, [side * 0.27, b + 0.98, z + side * 0.022], [0.028, 0.16, 0.03]);
        m.sticker(MONITOR, SCREEN.car_label, &at(0.006), -side * 0.52, b + 1.98, side * 0.19, 0.086);
    }
}

/// The same end from outside. No bellows join the two cars.
pub fn bare_end(m: &CoachMesh, f: &TrainSpec, z: f64, sign: f64) {
    let b = f.floor;
    let w = f.width / 2. - 0.06;
    let top = f.height - 0.26;
    let half = PANE_WIDTH / 2.;
    let face = flat_at(z + sign * 0.012);
    let skin = rgb(0xdfe2e1);
    beside_the_door(m, PAINT, skin, &face, sign, [b, b - 0.2, top], w);
    m.sheet(PAINT, skin, &face, -half, b - 0.2, half, b + PANE_FOOT, None);
    m.sheet(PAINT, skin, &face, -half, b + PANE_HEAD, half, top, None);
    m.ring(TRIM, rgb(0x7f8687), &flat_at(z + sign * 0.016), 0., b + 0.965, 0.66, 1.9, 0.02, 0.012);
    m.box_(TRIM, rgb(0x3a3f42), [0., b - 0.39, z + sign * 0.18], [0.16, 0.16, 0.4]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;
    use crate::train::shell::car_space;

    #[test]
    fn the_opening_leaves_room_for_the_wall_beside_it_and_the_sign_above() {
        for code in ["K5", "Kl", "Km", "Kn", "Kp"] {
            assert!(walk_through(code));
            let f = &get_train_spec(code, None);
            let g = car_space(f, false);
            assert!(g.half - 0.112 - 0.556 > 0.42, "{code} has no room for the niche");
            let tall = head(f, &g) - f.floor;
            assert!((1.8..2.).contains(&tall), "{code} opens {tall} m high");
        }
    }
    #[test]
    fn the_driver_never_walks_through_a_closed_end() {
        for code in ["K1", "K2", "K9", "Ke", "Kj", "Kk"] {
            assert!(!walk_through(code));
        }
    }
    #[test]
    fn the_new_parts_are_a_small_share_of_a_saloon() {
        use crate::train::interior::passenger_space;
        use crate::train::light_rail_interior::wheel_seats;
        use crate::train::partition::{cab_wall, driverless, open_front};
        let count = |draw: &dyn Fn(&CoachMesh)| {
            let m = CoachMesh::new(true, false, false);
            draw(&m);
            let b = m.take();
            [b.body, b.glass, b.atlas, b.screen].iter().map(|p| p.indices.len() / 3).sum::<usize>()
        };
        for code in ["K2", "K5", "K9", "Ke", "Kg", "Kh", "Kj", "Kl", "Km", "Kn", "Kp"] {
            let f = &get_train_spec(code, None);
            let g = &car_space(f, true);
            let all = count(&|m| passenger_space(m, f, g, true));
            let new = count(&|m| {
                if !driverless(code) {
                    cab_wall(m, f, g);
                } else if code != "Kj" && code != "Kn" {
                    open_front(m, f, g);
                }
                if walk_through(code) {
                    open_gangway(m, f, g, g.back - 0.027, -1.);
                }
                if code == "Kj" {
                    glazed_end(m, f, g, g.back - 0.027, -1.);
                    for s in SIDES {
                        wheel_seats(m, f, g, s);
                    }
                }
            });
            println!("{code}: {new} of {all} triangles");
            assert!(new < 30_000 && new * 2 < all, "{code}: {new} of {all} triangles");
        }
    }
}
