//! The passenger doorway as the platform sees it: a hole with rounded corners, its
//! bright edge and dark seal, and one tall light in each leaf.
use super::{fleet::TrainSpec, geometry::*, util::*};
use crate::js;

/// Outer size of the bright frame of a leaf's light, its centre above the floor, its
/// corner radius and the width of the metal.
pub struct Light {
    pub w: f64,
    pub h: f64,
    pub y: f64,
    pub r: f64,
    pub frame: f64,
}

/// Read as shares of the 1.3 m opening from square views of 331903 and 371907. The
/// oblique 321916, 321010, 351947 and 361010 agree within 3 cm. Not a drawing.
pub fn light(code: &str) -> Option<Light> {
    Some(match code {
        "K1" | "Kc" | "Kd" | "Kf" | "Kh" | "Ki" => Light { w: 0.445, h: 0.845, y: 1.265, r: 0.12, frame: 0.026 },
        // D07, side view at Jeongja.
        "Kg" => Light { w: 0.4, h: 0.72, y: 1.24, r: 0.13, frame: 0.02 },
        // 106 at Gangnam University. Black rubber without a metal frame.
        "Kk" => Light { w: 0.62, h: 0.85, y: 1.27, r: 0.13, frame: 0. },
        // The lights of doors and sides are level: 61a-8ui03.jpg, 61a-8gp03.jpg.
        "Kl" => Light { w: 0.53, h: LOW_LIGHT, y: 1.277, r: 0.12, frame: 0. },
        "Km" => Light { w: 0.49, h: LOW_LIGHT, y: 1.277, r: 0.12, frame: 0. },
        // Square side view of a 2022 delivery, door 248 pixels wide and 318 high.
        "Ke" => Light { w: 0.37, h: 0.8, y: 1.225, r: 0.12, frame: 0.012 },
        // 61a-40203.jpg. The leaves hang outside and show no metal frame.
        "Kb" => Light { w: 0.375, h: 0.785, y: 1.355, r: 0.12, frame: 0. },
        // One light in a single leaf, a third of its width. `LIP` goes around it.
        "Ko" => Light { w: 0.43, h: 0.71, y: 1.12, r: 0.1, frame: 0. },
        _ => return None,
    })
}
/// Width of the black rubber around the light of a GTX-A door.
pub const LIP: f64 = 0.034;
/// Whether the side above the door is plain, without a guide rail.
pub fn plain_head(code: &str) -> bool {
    light(code).is_some() && code != "Kb"
}
/// Whether one plate runs along the sill, instead of a step below it.
pub fn single_plate(code: &str) -> bool {
    plain_head(code) && code != "Ko"
}
/// Centre and height of the lights in the side of Incheon Line 2, level with those in
/// its doors.
pub const HIGH_LIGHT: [f64; 2] = [1.35, 0.76];
/// Centre above the floor and height of the side windows that keep a line of their own.
pub fn side_light(code: &str) -> Option<[f64; 2]> {
    match code {
        "Kl" | "Km" => Some([1.277, LOW_LIGHT]),
        "Kb" => Some(HIGH_LIGHT),
        _ => None,
    }
}
/// Height of every light of the Ui-Sinseol and Gimpo cars, 0.65 to 0.74 m in photographs.
pub const LOW_LIGHT: f64 = 0.7;
pub fn low_lights(code: &str) -> bool {
    matches!(code, "Kl" | "Km")
}

/// Leaves that swing clear and open outside the body: flush ones on the Shinbundang
/// cars, the AREX express, the Ui-Sinseol and Gimpo cars, and ones that stand proud of the side even when closed
/// on the EverLine.
/// https://2427junction.com/koreaseoularex1000.html
pub fn plug(code: &str) -> bool {
    matches!(code, "Kg" | "Kk" | "Kl" | "Km" | "KeX")
}

/// Radius of the upper and lower corners of the hole in the side. Those of Incheon Line 2
/// are square. The AREX local cars and the other light rail cars do not show theirs.
fn corners(code: &str) -> Option<[f64; 2]> {
    Some(match code {
        "K1" | "Kc" | "Kd" | "Kf" | "Kh" | "Ki" => [0.085, 0.07],
        // The lower corners sit behind a wider step on these.
        "K2" | "K3" | "K4" | "K5" | "K6" | "K7" | "K8" | "K9" | "Ka" | "Kg" => [0.085, 0.],
        // Square doors. Only the seam is needed, the radius is a guess.
        "KeX" => [0.02, 0.],
        "Kl" | "Km" => [0.05, 0.],
        // All corners are round, also above the sill: 23 of 507 pixels.
        "Ko" => [0.085, 0.085],
        _ => return None,
    })
}
pub fn rounded_hole(code: &str) -> bool {
    corners(code).is_some()
}

/// Corners, edge and seal of the opening around `z`. `skin` colours the side above and
/// below the sill.
pub fn doorway(m: &CoachMesh, f: &TrainSpec, o: f64, z: f64, dh: f64, finish: Finish, skin: [f64; 2]) {
    let Some(radii) = corners(&f.code) else { return };
    let side = js::sign(o);
    let half = f.door_width / 2.;
    let [low, high] = [f.floor, f.floor + dh];
    let steps = if m.detailed { 8 } else if m.distant { 3 } else { 4 };
    // One upright of the hole drawn in by `e`, from the sill to the middle of the head.
    let upright = |d: f64, e: f64| {
        let mut path = vec![];
        for (r, y, turn) in [(radii[1], low, 1.), (radii[0], high, -1.)] {
            let n = if r > 0. { steps } else { 0 };
            for i in 0..=n {
                let k = if n == 0 { 0. } else { i as f64 / n as f64 };
                let a = js::PI / 2. * if turn > 0. { 1. - k } else { k };
                let radius = js::max(0., r - e);
                let center = half - e - radius;
                let level = y + turn * (if r > 0. { e } else { 0. } + radius);
                path.push([z + d * (center + radius * js::cos(a)), level - turn * radius * js::sin(a)]);
            }
        }
        path.push([z, high - e]);
        path
    };
    for d in SIDES {
        for (r, y, turn, color) in [(radii[0], high, -1., skin[0]), (radii[1], low, 1., skin[1])] {
            if r <= 0. {
                continue;
            }
            let mut points = vec![[z + d * half, y]];
            points.extend((0..=steps).map(|i| {
                let a = js::PI / 2. * i as f64 / steps as f64;
                [z + d * (half - r + r * js::cos(a)), y + turn * (r - r * js::sin(a))]
            }));
            m.fill(finish, color, &side_at(o), &points);
        }
        let ring = |finish: Finish, color: f64, [x0, e0]: UV, [x1, e1]: UV| {
            let line = |x: f64, e: f64| -> Vec<V> { upright(d, e).iter().map(|[u, v]| [o + side * x, *v, *u]).collect() };
            m.loft(finish, color, &line(x0, e0), &line(x1, e1), false);
        };
        if m.distant {
            ring(RUBBER, rgb(0x1b2023), [0., 0.], [-0.028, 0.014]);
            continue;
        }
        // Only a thin dark joint shows on the painted light rail cars.
        let (edge, tone) = if low_lights(&f.code) { (RUBBER, rgb(0x15181a)) } else { (CHROME, rgb(0xd3d8da)) };
        ring(edge, tone, [0., -0.011], [0.006, -0.008]);
        ring(edge, tone, [0.006, -0.008], [0.004, 0.]);
        if plug(&f.code) || f.code == "Ko" {
            ring(RUBBER, rgb(0x1b2023), [0.004, 0.], [-0.06, 0.]);
        } else {
            ring(TRIM, rgb(0x70777a), [0.004, 0.], [-0.01, 0.002]);
            ring(RUBBER, rgb(0x1b2023), [-0.01, 0.002], [-0.013, 0.014]);
            ring(RUBBER, rgb(0x1b2023), [-0.013, 0.014], [-0.028, 0.014]);
        }
    }
}

/// Paint of a rectangle `z`, `y` that leaves out the light centred on `hole`.
pub fn coat(m: &CoachMesh, color: f64, s: Surface, [z0, z1]: UV, [y0, y1]: UV, hole: f64, floor: f64, light: &Light) {
    let half = light.w / 2.;
    let straight = half - light.r;
    let n = if m.detailed { 7 } else if m.distant { 3 } else { 4 };
    let mut cuts = vec![z0, z1];
    for d in SIDES {
        cuts.extend((0..=n).map(|i| hole + d * (straight + light.r * js::sin(js::PI / 2. * i as f64 / n as f64))));
    }
    cuts.retain(|z| (z0..=z1).contains(z));
    cuts.sort_by(f64::total_cmp);
    let reach = |z: f64| {
        let past = js::max(0., js::abs(z - hole) - straight);
        light.h / 2. - light.r + js::sqrt(js::max(0., light.r * light.r - past * past))
    };
    for pair in cuts.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        if b - a < 1e-6 {
            continue;
        }
        if js::abs((a + b) / 2. - hole) >= half {
            m.sheet(PAINT, color, s, a, y0, b, y1, None);
            continue;
        }
        let middle = floor + light.y;
        let [top_a, top_b] = [a, b].map(|z| clamp(middle + reach(z), y0, y1));
        let [low_a, low_b] = [a, b].map(|z| clamp(middle - reach(z), y0, y1));
        if js::min(top_a, top_b) < y1 {
            m.quad(PAINT, color, s(a, top_a), s(b, top_b), s(b, y1), s(a, y1), None, None, None);
        }
        if js::max(low_a, low_b) > y0 {
            m.quad(PAINT, color, s(a, y0), s(b, y0), s(b, low_b), s(a, low_a), None, None, None);
        }
    }
}

/// Share of the opening under the painted strip. The rest of each leaf stays bare
/// metal: 117 of 178 pixels on 321010 and 84 of 126 on 371907. The aluminium 331000
/// has a wider strip.
const STRIP: f64 = 0.66;
/// Where the lower colour starts: 0.60 to 0.61 down the door on 321916 and 331903.
const SPLIT: f64 = 0.735;

/// The strip of KORAIL's doors on one leaf at `x`, between `z0` and `z1`.
pub fn strip_on_leaf(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, [upper, lower]: [f64; 2]) {
    let mid = (z0 + z1) / 2.;
    let Some(light) = light(&f.code) else { return };
    let Some(door) = f.doors.iter().copied().find(|z| js::abs(z - mid) < f.door_width / 2.) else { return };
    let d = js::sign(mid - door);
    let edge = door + d * f.door_width / 2. * STRIP;
    let span = if d > 0. { [z0, edge] } else { [edge, z1] };
    let s = side_at(x + js::sign(x) * 0.003);
    let hole = door + d * f.door_width / 4.;
    let b = f.floor;
    coat(m, upper, &s, span, [b + SPLIT, b + 1.861], hole, b, &light);
    coat(m, lower, &s, span, [b + 0.017, b + SPLIT], hole, b, &light);
}
/// The same strip above the doorway and under its sill.
pub fn strip_on_side(m: &CoachMesh, f: &TrainSpec, x: f64, door: f64, [upper, lower]: [f64; 2], eave: f64) {
    let s = side_at(x + js::sign(x) * 0.003);
    let half = f.door_width / 2. * STRIP;
    let b = f.floor;
    m.sheet(PAINT, upper, &s, door - half, b + 1.873, door + half, eave - 0.035, None);
    m.sheet(PAINT, lower, &s, door - half, b - 0.131, door + half, b - 0.02, None);
}

/// The recessed pulls low on both leaves, beside the joint.
pub fn pulls(m: &CoachMesh, f: &TrainSpec, x: f64, z: f64, d: f64) {
    let side = js::sign(x);
    let at = [x, f.floor + 0.36, z + d * 0.067];
    m.box_(CHROME, rgb(0xc3c8ca), [at[0] + side * 0.005, at[1], at[2]], [0.008, 0.086, 0.022]);
    m.box_(RUBBER, rgb(0x15181a), [at[0] + side * 0.0075, at[1] - 0.008, at[2]], [0.005, 0.05, 0.011]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;

    fn kc() -> TrainSpec {
        get_train_spec("Kc", None)
    }
    #[test]
    fn the_strip_keeps_off_the_glass() {
        let f = kc();
        let light = light("Kc").unwrap();
        let m = CoachMesh::new(true, false, false);
        let door = f.doors[1];
        let x = f.width / 2. - 0.029;
        strip_on_leaf(&m, &f, x, door + 0.008, door + 0.644, [1., 2.]);
        let body = m.take().body;
        assert!(!body.indices.is_empty());
        let [z, y] = [door + f.door_width / 4., f.floor + light.y];
        for t in body.indices.chunks_exact(3) {
            let p = [0, 1, 2].map(|i| body.vertices[t[i] as usize].position);
            let c = [2, 1].map(|k| p.iter().map(|p| f64::from(p[k])).sum::<f64>() / 3.);
            let inside = js::abs(c[0] - z) < light.w / 2. - light.r && js::abs(c[1] - y) < light.h / 2. - 0.001;
            assert!(!inside, "{c:?} lies on the glass");
            assert!(c[0] < door + f.door_width / 2. * STRIP + 1e-6);
        }
    }
    #[test]
    fn the_corners_stay_inside_the_opening_above_the_heads() {
        let f = kc();
        let m = CoachMesh::new(true, false, false);
        let door = f.doors[0];
        doorway(&m, &f, f.width / 2., door, 1.87, PAINT, [1., 2.]);
        let body = m.take().body;
        for v in &body.vertices {
            let [z, y] = [js::abs(f64::from(v.position[2]) - door), f64::from(v.position[1]) - f.floor];
            assert!(z < f.door_width / 2. + 0.012 && y < 1.882 && y > -0.012, "{z} {y}");
            // Nobody walks into a corner: the middle metre is clear to 1.85 m.
            assert!(z > 0.5 || y > 1.85 || y < 0.03, "{z} {y}");
        }
    }
    #[test]
    fn seats_end_before_the_doors() {
        use crate::train::saloon_profile::light_rail_profile;
        for code in ["Kj", "Kk", "Kl", "Km", "Kn", "Kp"] {
            let f = get_train_spec(code, None);
            let bench = light_rail_profile(code).unwrap();
            let gap = f.doors[1] - f.doors[0] - f.door_width;
            assert!(gap - bench.count * bench.pitch > 0.19, "{code}: {gap}");
        }
    }
    #[test]
    fn front_seats_end_before_the_cabinet() {
        use crate::train::{light_fronts::LAMPS, saloon_profile::light_rail_profile};
        for (code, count) in [("Kl", 3.), ("Km", 5.)] {
            let f = get_train_spec(code, None);
            let room = f.doors[0] - f.door_width / 2. + f.length / 2. - LAMPS - 0.05;
            assert!(room - count * light_rail_profile(code).unwrap().pitch > 0.05, "{code}: {room}");
        }
    }
}
