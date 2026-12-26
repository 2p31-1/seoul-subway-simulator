//! What stands still at the level crossing north of Baengma, after photographs
//! of it: a warning post on the right of each approach and the keeper's hut
//! beside the western one. Every size is an estimate by eye. The barriers
//! and the lit lamps are in `crossing_motion`.
use super::super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made};
use super::*;
use crate::material::Mat;
use crate::scene::road_network::Road;
use crate::scene::road_rail::RailCrossing;
use std::sync::{Arc, LazyLock};

/// Node of the map where the road meets the track, as in `LEVEL` of road_rail.rs.
pub(super) const NODE: [f64; 2] = [-16353., -10526.];
/// From the line where the cars wait to the post, toward the track.
const AHEAD: f64 = 1.5;
/// From the back of the walk to the axis of the post and to the hut.
const POST: f64 = 0.45;
const HUT: f64 = 0.55;
/// Length along the road, depth and height of the hut.
const SIZE: [f64; 3] = [2.6, 2.2, 2.45];
/// From the post to the middle of the hut, away from the track.
const BESIDE: f64 = 1.8;

/// Distance along the road, across it to the right, and the turn.
pub(super) type Stand = [f64; 3];
/// The post, and the hut where there is one, on the segment `r` that ends or
/// begins at the crossing. `side` is the width of its walk.
pub(super) fn stands(r: &Road, rail: &RailCrossing, side: f64) -> Option<(Stand, Option<Stand>)> {
    let at = |x: f64, z: f64| js::hypot(&[x - NODE[0], z - NODE[1]]) < 1.;
    // Whether drivers come to the track along the segment or against it.
    let way = if at(r.u, r.v) {
        1.
    } else if at(r.x, r.z) {
        -1.
    } else {
        return None;
    };
    let length = r.length();
    let (dx, dz) = ((r.u - r.x) / length * way, (r.v - r.z) / length * way);
    let t = rail.at - way * (rail.stop - AHEAD);
    if t < 0.3 || t > length - 0.3 {
        return None;
    }
    let edge = r.width / 2. + side;
    let post = [t, way * (edge + POST), js::atan2(-dx, -dz)];
    // Only eastbound drivers pass the hut. Its window looks at the road.
    let hut = [t - way * BESIDE, way * (edge + HUT + SIZE[1] / 2.), js::atan2(dz, -dx)];
    let fits = dx > 0. && hut[0] > SIZE[0] / 2. && hut[0] < length - SIZE[0] / 2.;
    Some((post, fits.then_some(hut)))
}

/// Called for each segment that crosses the main line at grade. `at` gives a
/// point along, across and above the road; `free` tells whether a circle is
/// clear of streets and tracks.
pub(crate) fn level_crossing(
    b: &Batch,
    r: &Road,
    rail: &RailCrossing,
    side: f64,
    at: &dyn Fn(f64, f64, f64) -> Vector3,
    free: &dyn Fn(Vector3, f64) -> bool,
) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    let Some((post, hut)) = stands(r, rail, side) else { return };
    let put = |made: &Made, [t, q, yaw]: Stand, room: f64| {
        let p = at(t, q, 0.);
        if free(p, room) {
            made.put(b, p, yaw);
        }
    };
    put(&POST_MESH, post, 0.35);
    super::crossing_motion::barrier(b, r.width, post, at, free);
    if let Some(hut) = hut {
        put(&HUT_MESH, hut, 1.5);
    }
}

static POST_MESH: LazyLock<Arc<Made>> = LazyLock::new(|| {
    let mut f = Form::default();
    warning_post(&mut f);
    Arc::new(f.done())
});
static HUT_MESH: LazyLock<Arc<Made>> = LazyLock::new(|| {
    let mut f = Form::default();
    keeper_hut(&mut f);
    Arc::new(f.done())
});

const YELLOW: u32 = 0xe9ae1f;
const BLACK: u32 = 0x26272a;
/// Middle of the cross, of the lamps, of the two lettered boxes and of the notice.
const CROSS: f64 = 3.05;
pub(super) const LAMPS: f64 = 2.36;
const LETTERS: f64 = 1.98;
const ARROWS: f64 = 1.77;
const NOTICE: f64 = 1.36;

/// +Z looks at the drivers and y 0 is the road.
fn warning_post(f: &mut Form) {
    f.block(MATTE, 0xa39f96, [0., -0.25, 0.], [0.60, 0.70, 0.60], 0.);
    f.rod(METAL, 0x55585a, [0., 0.08, 0.], [0., 0.60, 0.], 0.085, 8);
    f.rod(MATTE, BLACK, [0., 0.60, 0.], [0., 3.78, 0.], 0.055, 8);
    for i in 0..5 {
        let y = 0.62 + 0.64 * i as f64;
        f.rod(MATTE, YELLOW, [0., y, 0.], [0., y + 0.32, 0.], 0.058, 8);
    }
    // Two yellow arms, each with a grey field on either side of the middle.
    for s in [-1., 1.] {
        let (sn, cs) = (s * js::sin(0.72), js::cos(0.72));
        f.moved(
            |[x, y, z]| [x * cs - y * sn, CROSS + x * sn + y * cs, z],
            |f| {
                let z = 0.075 + 0.008 * s;
                f.block(MATTE, YELLOW, [0., 0., z], [1.30, 0.17, 0.010], 0.);
                for x in [-0.30, 0.30] {
                    f.block(MATTE, 0x6b6e71, [x, 0., z + 0.006], [0.27, 0.168, 0.004], 0.);
                }
            },
        );
    }
    // Round things that look at the drivers from the height `y`.
    let facing = |f: &mut Form, [x, y, z]: [f64; 3], finish: Mat, tint: u32, profile: &[(f64, f64)]| {
        f.moved(|[a, b, c]| [x + a, y - c, z + b], |f| f.turned(finish, tint, [0., 0., 0.], profile, 12));
    };
    facing(f, [0., CROSS, 0.09], MATTE, 0x8b8f92, &[(0.035, 0.), (0.035, 0.06), (0.095, 0.17), (0., 0.10)]);
    f.rod(METAL, 0x4a4442, [-0.33, LAMPS + 0.24, 0.02], [0.33, LAMPS + 0.24, 0.02], 0.026, 6);
    for x in [-0.33, 0.33] {
        f.rod(METAL, 0x4a4442, [x, LAMPS + 0.10, 0.02], [x, LAMPS + 0.24, 0.02], 0.026, 6);
        facing(f, [x, LAMPS, 0.0], MATTE, BLACK, &[(0.17, 0.), (0.17, 0.07)]);
        facing(f, [x, LAMPS, 0.07], LENS, 0xb7b4a2, &[(0.115, 0.), (0.09, 0.02), (0., 0.03)]);
        // Hood over the lens.
        f.block(MATTE, BLACK, [x, LAMPS + 0.15, 0.16], [0.20, 0.014, 0.20], 0.);
    }
    f.block(MATTE, BLACK, [0., LETTERS, 0.11], [0.46, 0.20, 0.12], 0.);
    f.block(MATTE, BLACK, [0., ARROWS, 0.10], [0.44, 0.14, 0.10], 0.);
    for x in [-0.11, 0.11] {
        f.block(MATTE, 0x5a1a1a, [x, LETTERS, 0.172], [0.17, 0.14, 0.004], 0.);
        f.block(MATTE, 0x5a1a1a, [x, ARROWS, 0.152], [0.17, 0.09, 0.004], 0.);
    }
    f.block(MATTE, 0xc8352c, [0., NOTICE, 0.070], [0.36, 0.58, 0.010], 0.);
    f.block(MATTE, YELLOW, [0., NOTICE, 0.077], [0.335, 0.555, 0.004], 0.);
    f.block(MATTE, 0x2545b8, [0., NOTICE, 0.081], [0.335, 0.31, 0.004], 0.);
    // Red beacon over a pale foot.
    f.turned(METAL, 0xd9dbd8, [0., 3.78, 0.], &[(0.075, 0.), (0.075, 0.09)], 10);
    f.turned(LENS, 0xa02420, [0., 3.87, 0.], &[(0.070, 0.), (0.070, 0.16), (0.045, 0.20), (0., 0.21)], 10);
}

/// Grey steel hut. +Z looks at the road, +X away from the track.
fn keeper_hut(f: &mut Form) {
    let [w, d, h] = SIZE;
    f.block(MATTE, 0xa39f96, [0., -0.24, 0.], [w + 0.1, 0.72, d + 0.1], 0.);
    f.block(GLOSSY, 0x8d97a5, [0., 0.12 + (h - 0.12) / 2., 0.], [w, h - 0.12, d], 0.);
    f.block(GLOSSY, 0x717b87, [0., h + 0.05, 0.], [w + 0.36, 0.10, d + 0.36], 0.);
    // Window with a white frame behind bars.
    let z = d / 2.;
    f.block(MATTE, 0xd9dcdb, [0., 1.52, z + 0.010], [1.62, 0.84, 0.020], 0.);
    f.block(LENS, 0x2b343b, [0., 1.52, z + 0.022], [1.50, 0.72, 0.006], 0.);
    for i in 0..9 {
        f.block(METAL, 0xb9bdbd, [-0.72 + 0.18 * i as f64, 1.52, z + 0.075], [0.018, 0.80, 0.018], 0.);
    }
    for y in [1.14, 1.90] {
        f.block(METAL, 0xb9bdbd, [0., y, z + 0.055], [1.50, 0.022, 0.060], 0.);
    }
    // Door on the side away from the track.
    f.block(MATTE, 0x6a7480, [w / 2. + 0.010, 1.12, 0.35], [0.020, 1.96, 0.80], 0.);
    f.block(METAL, 0xc3c6c3, [w / 2. + 0.030, 1.10, 0.04], [0.030, 0.12, 0.030], 0.);
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::super::form;
    use super::*;

    pub(in super::super) const WALK: f64 = 1.64;
    /// The two segments of the map that meet at the node, and the crossing as
    /// `rail_crossing` finds it, 2.3 m west of the node.
    pub(in super::super) fn segments() -> [(Road, RailCrossing); 2] {
        let road = |x, z, u, v| Road { x, z, u, v, width: 7., chained: true, forward: 1., back: 1., ..Road::default() };
        let rail = |at| RailCrossing { site: 0, at, stop: 9.3, level: [0.; 2] };
        [
            (road(-16341., -10533., -16353., -10526.), rail(16.2)),
            (road(-16353., -10526., -16367., -10515.), rail(2.3)),
        ]
    }
    /// Unit vector along a segment, and the point `t` along and `q` to its right.
    pub(in super::super) fn place(r: &Road, t: f64, q: f64) -> [f64; 2] {
        let l = r.length();
        let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
        [r.x + dx * t - dz * q, r.z + dz * t + dx * q]
    }
    /// Distance to the nearer of the two running lines, from the map.
    pub(in super::super) fn to_track([x, z]: [f64; 2]) -> f64 {
        let lines = [
            [[-16371.7, -10566.8], [-16354.5, -10529.4]],
            [[-16354.5, -10529.4], [-16341.1, -10500.7]],
            [[-16396.9, -10610.5], [-16358.1, -10527.2]],
            [[-16358.1, -10527.2], [-16344.6, -10498.2]],
        ];
        let distance = |[[a, b], [u, v]]: [[f64; 2]; 2]| {
            let (dx, dz) = (u - a, v - b);
            let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
            js::hypot(&[a + dx * t - x, b + dz * t - z])
        };
        lines.into_iter().map(distance).fold(f64::INFINITY, js::min)
    }

    #[test]
    fn a_post_on_each_side_and_one_hut() {
        let found = segments().map(|(r, rail)| stands(&r, &rail, WALK).unwrap());
        assert!(found[0].1.is_none() && found[1].1.is_some());
        let mut other = segments()[0].clone();
        (other.0.u, other.0.v) = (-16360., -10520.);
        assert!(stands(&other.0, &other.1, WALK).is_none());
    }
    #[test]
    fn everything_is_clear_of_the_trains_and_of_the_road() {
        for (r, rail) in segments() {
            let (post, hut) = stands(&r, &rail, WALK).unwrap();
            let edge = r.width / 2. + WALK;
            assert!(post[1].abs() - 0.30 > edge);
            assert!(to_track(place(&r, post[0], post[1])) > 2.35 + 0.55);
            let Some([t, q, _]) = hut else { continue };
            let (w, d) = (SIZE[0] / 2. + 0.18, SIZE[1] / 2. + 0.18);
            assert!(q.abs() - d > edge);
            for (a, b) in [(-w, -d), (-w, d), (w, -d), (w, d)] {
                assert!(to_track(place(&r, t + a, q + b)) > 2.35 + 0.5);
            }
            // The post stands clear of the wall of the hut.
            assert!((t - post[0]).abs() - w > 0.30);
        }
    }
    #[test]
    fn the_post_looks_at_the_drivers_and_the_window_at_the_road() {
        for (r, rail) in segments() {
            let (post, hut) = stands(&r, &rail, WALK).unwrap();
            let from = place(&r, post[0], post[1]);
            let ahead = [from[0] + js::sin(post[2]), from[1] + js::cos(post[2])];
            assert!(to_track(ahead) > to_track(from) + 0.8);
            let Some([t, q, yaw]) = hut else { continue };
            let (from, road) = (place(&r, t, q), place(&r, t, 0.));
            let toward = js::sin(yaw) * (road[0] - from[0]) + js::cos(yaw) * (road[1] - from[1]);
            assert!((toward - q.abs()).abs() < 1e-6);
        }
    }
    #[test]
    fn costs_and_volumes() {
        for (made, most, height) in [(&*POST_MESH, 1100, 4.08), (&*HUT_MESH, 260, 2.55)] {
            println!("{:.3?} {}", made.bounds(), made.triangles());
            assert!(made.triangles() <= most, "{}", made.triangles());
            assert!(form::volume(made) > 0.);
            crate::scene::props::shine::dull_model("level crossing", made);
            assert!((made.bounds()[1][1] - height).abs() < 0.01);
        }
    }
}
