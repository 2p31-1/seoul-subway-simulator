//! How far the rain and the snow reach along the line: up to the mouths of its tunnels and
//! round the two stations between which the eye is. Seen from inside a tunnel it falls
//! before the mouth, and nothing gets in.
use super::props::placing::mouth_shelter;
use super::stations::roof_sky::roofs;
use super::world::lighting::{Backdrop, Lighting, portals};
use crate::course::{Course, Frame, Platform};
use crate::geom::Color;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Material, WEB_LOOK};

/// Turns the view out of a tunnel off: dry until the eye has left it.
const THROUGH: bool = true;
/// The flakes fade out at 35 m from the eye (field.vert).
const FLAKES: f64 = 40.;
/// The fog of the tunnels hides what lies farther off.
const SIGHT: f64 = 150.;
/// From the front of a mouth to the nearest flakes. A streak behind a fast train is
/// up to 0.8 m long.
const CLEAR: f64 = 1.;
/// Half the width of the tracks at a mouth. The flakes end across the track at the eye,
/// which a curve turns against the mouth.
const ASIDE: f64 = 6.;
/// Height over the rails up to which the ground behind a mouth is the floor of the tunnel.
const CROWN: f64 = 7.;

#[derive(Clone, Copy, Debug)]
struct Mouth {
    at: f64,
    /// 1 where the open line lies ahead, else -1.
    out: f64,
    /// How far a front with a roof stands before it.
    lip: f64,
}
#[derive(Default)]
struct Mouths(Vec<Mouth>);
fn mouths(c: &Course) -> &[Mouth] {
    let find = || Mouths(portals(c).iter().map(|p| Mouth { at: p.at, out: p.out, lip: mouth_shelter(c, p.at) }).collect());
    &c.memo.peek(find).0
}
/// The mouths next to `d`, behind and ahead.
fn beside(c: &Course, d: f64) -> [Option<&Mouth>; 2] {
    let list = mouths(c);
    let i = list.partition_point(|m| m.at <= d);
    [i.checked_sub(1).map(|i| &list[i]), list.get(i)]
}

/// Whether the track is in a tunnel, to the exact place of the mouth.
pub fn within(c: &Course, d: f64) -> bool {
    if WEB_LOOK {
        return c.tunnel(d);
    }
    match beside(c, d) {
        [Some(m), _] => m.out < 0.,
        [None, Some(m)] => m.out > 0.,
        [None, None] => c.tunnel(d),
    }
}

/// Between where the flakes fall, metres along the track at the eye. None too deep in a
/// tunnel to see any.
pub fn flakes(c: &Course, d: f64) -> Option<[f64; 2]> {
    if WEB_LOOK {
        return Some(super::weather::weather_opening(c, d));
    }
    let p = c.frame(d);
    let near = beside(c, d).map(|m| {
        let m = m.filter(|m| js::abs(m.at - d) < FLAKES)?;
        let q = c.frame(m.at);
        let turn = js::abs(p.dx * q.dz - p.dz * q.dx);
        let along = (q.x - p.x) * p.dx + (q.z - p.z) * p.dz;
        Some((along + m.out * (m.lip + CLEAR + ASIDE * turn), js::abs(along)))
    });
    if !within(c, d) {
        let [a, z] = near.map(|m| m.map(|m| m.0));
        return Some([a.unwrap_or(-FLAKES), z.unwrap_or(FLAKES)]);
    }
    if !THROUGH {
        return None;
    }
    // Of a tunnel that is shorter than the flakes reach, the nearer end.
    match near {
        [Some((a, p)), Some((_, q))] if p <= q => Some([-2. * FLAKES, a]),
        [_, Some((z, _))] => Some([z, 2. * FLAKES]),
        [Some((a, _)), None] => Some([-2. * FLAKES, a]),
        [None, None] => None,
    }
}

/// How much of the fall there is, where `outside` is the share of the light. Before a
/// mouth it falls as hard as elsewhere, for an eye on either side of it.
pub fn air(c: &Course, d: f64, outside: f64) -> f64 {
    let near = || within(c, d) || beside(c, d).into_iter().flatten().any(|m| js::abs(m.at - d) < 28.);
    if !WEB_LOOK && THROUGH && near() { 1. } else { outside }
}

/// How far before the nearest mouth, less than 0 for an eye inside. Infinite where the
/// sky of the open line is all there is.
pub fn before(c: &Course, d: f64) -> f64 {
    if WEB_LOOK || !THROUGH {
        return f64::INFINITY;
    }
    let rays = beside(c, d).into_iter().flatten().map(|m| (d - m.at) * m.out);
    if within(c, d) { rays.fold(f64::NEG_INFINITY, js::max) } else { rays.fold(f64::INFINITY, js::min) }
}
/// Here the light is that of the open line, and the clouds hide what is behind them.
const CLOSED: f64 = 17.;
/// The clouds as they stand low over the line, against the colour of the horizon. From
/// clouds.frag, 9 degrees up.
const LOW: [f64; 3] = [0.9, 0.93, 0.95];

/// The clouds seen from inside a tunnel. In place of the clear sky the background takes
/// their colour, and keeps it until they are closed. Nothing more is drawn.
/// `ray` is from `before`.
pub fn cloud(light: &mut Lighting, ray: f64, horizon: Color) {
    // The sky gets lighter over the same way as in `lights`.
    let share = if ray < CLOSED { smoothstep(-210., -42., ray) } else { 0. };
    if share > 0. {
        let mut low = horizon;
        (low.r, low.g, low.b) = (low.r * LOW[0], low.g * LOW[1], low.b * LOW[2]);
        light.backdrop = Backdrop::None;
        light.backdrop_color.lerp(low, share);
    }
}
/// The cover of clouds that let `thin` of them through: whole where the clear sky takes
/// the place of the colour behind them.
pub fn closed(ray: f64, thin: f64) -> f64 {
    if ray < 60. { mix(1., thin, smoothstep(CLOSED, 60., ray)) } else { thin }
}

/// The roofs of a station for the ground: the track where the eye is, or at the nearer end
/// of the roofs, then `Roofs` counted from there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shed {
    pub track: [f64; 4],
    pub shelter: [f64; 3],
    pub sky: [[f64; 4]; 3],
}
const NONE: Shed = Shed { track: [0., 0., 0., 1.], shelter: [1e6, -1e6, 0.], sky: [[0.; 4]; 3] };
impl Default for Shed {
    fn default() -> Self {
        NONE
    }
}
fn line(p: &Frame) -> [f64; 4] {
    [p.x, p.z, p.dx, p.dz]
}
fn shed(c: &Course, st: &Platform, d: f64) -> Shed {
    if WEB_LOOK {
        let r = roofs(c, st, d);
        return Shed { track: line(&c.frame(d)), shelter: r.shelter, sky: r.sky };
    }
    // Below the ground the walls of the tunnel do it.
    if !(st.outside || &*st.stop.code == "P144-1") {
        return NONE;
    }
    let [from, to, _] = roofs(c, st, 0.).shelter;
    let at = js::max(from, js::min(to, d));
    let r = roofs(c, st, at);
    Shed { track: line(&c.frame(at)), shelter: r.shelter, sky: r.sky }
}

/// What keeps the ground dry besides roads above it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reach {
    /// The track at the eye, as `Field::track`.
    pub rails: [f64; 4],
    /// The nearest station and the other one. The second changes when the eye passes the
    /// middle of a station, a whole section away from it.
    pub sheds: [Shed; 2],
    /// The mouths behind and ahead: x, z and the direction out. That is 0, 0 for none.
    pub mouths: [[f64; 4]; 2],
    /// Height of the crowns, and 1 for an eye inside the tunnel.
    pub crowns: [f64; 3],
    /// How far the tunnels reach behind the mouths.
    pub bores: [f64; 2],
}
/// How far the floor of the tunnel behind `m` goes, straight on from its front at `p`. The
/// ground beyond the other end is in the open again, and a bend leaves this line.
fn bore(c: &Course, m: &Mouth, p: &Frame) -> f64 {
    let list = mouths(c);
    let other = if m.out > 0. { list.iter().rfind(|n| n.at < m.at) } else { list.iter().find(|n| n.at > m.at) };
    other.map_or(SIGHT, |n| {
        let q = c.frame(n.at + n.out * n.lip);
        js::max(0., js::min(SIGHT, ((p.x - q.x) * p.dx + (p.z - q.z) * p.dz) * m.out))
    })
}
/// `under`: the eye is in the tunnel itself, not over it.
pub fn reach(c: &Course, d: f64, under: bool) -> Reach {
    let near = c.nearest(d);
    let mut out = Reach { rails: line(&c.frame(d)), sheds: [shed(c, near, d), NONE], ..Reach::default() };
    if WEB_LOOK {
        return out;
    }
    let first = c.before(d);
    let other = if first.index == near.index { c.stations.get(first.index + 1) } else { Some(first) };
    if let Some(st) = other {
        out.sheds[1] = shed(c, st, d);
    }
    for (i, m) in beside(c, d).into_iter().enumerate() {
        let Some(m) = m.filter(|m| !under || js::abs(m.at - d) < SIGHT) else { continue };
        let q = c.frame(m.at + m.out * m.lip);
        out.mouths[i] = [q.x, q.z, q.dx * m.out, q.dz * m.out];
        out.crowns[i] = q.y + CROWN;
        out.bores[i] = bore(c, m, &q);
    }
    out.crowns[2] = f64::from(under);
    out
}
impl Reach {
    pub fn give(&self, m: &mut Material) {
        const NAMES: [[&str; 5]; 2] =
            [["roofTrack", "coverRoof", "skyNear", "skyFar", "skyHalls"], ["nextTrack", "nextRoof", "nextNear", "nextFar", "nextHalls"]];
        for ([track, roof, sky @ ..], shed) in NAMES.into_iter().zip(self.sheds) {
            m.set_param(track, shed.track.to_vec());
            m.set_param(roof, shed.shelter.to_vec());
            for (name, strip) in sky.into_iter().zip(shed.sky) {
                m.set_param(name, strip.to_vec());
            }
        }
        for (name, mouth) in ["mouthBehind", "mouthAhead"].into_iter().zip(self.mouths) {
            m.set_param(name, mouth.to_vec());
        }
        m.set_param("crowns", self.crowns.to_vec());
        m.set_param("bores", self.bores.to_vec());
    }
    /// The same for the roofs themselves, which only the buildings over them keep dry.
    pub fn above(mut self) -> Self {
        for shed in &mut self.sheds {
            (shed.sky[0], shed.sky[1]) = ([-1e3, 1e3, 0., 0.], [0.; 4]);
        }
        self
    }
    /// Whether anything of the open line can be seen from the eye.
    pub fn open(&self) -> bool {
        self.crowns[2] == 0. || THROUGH && self.mouths.iter().any(|m| m[2] != 0. || m[3] != 0.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{Quaternion, Vector3};
    use crate::material::{Mat, Param, Surfaces};
    use crate::scene::open_concrete::{DECK, OPEN, ROOF};
    use crate::scene::platform_finish::{ROOF_DECK, finish_materials};
    use crate::scene::seoul_facades::load_seoul_trees;
    use crate::scene::derailment::Pose;
    use crate::scene::materials::LightMode;
    use crate::scene::weather::{WeatherEffects, WeatherFrame};
    use crate::scene::world::lighting::{Lamps, Portal, lights};
    use crate::scene::world::view::{Body, Mode, Motion, View};
    use crate::seoul::environment::Weather;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    fn courses(db: &Arc<Database>, line: &str) -> [Arc<Course>; 2] {
        [1_f64, -1_f64].map(|dir| {
            let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(db, line, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        })
    }
    fn data() -> Arc<Database> {
        Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap()
    }

    /// From 60 m before every mouth to 60 m behind it, no flake may be where the track is in
    /// a tunnel, and from inside some are before the mouth. The reach does not jump there.
    #[test]
    fn flakes_stop_at_the_mouths() {
        if WEB_LOOK {
            return;
        }
        let db = data();
        let mut seen = 0_usize;
        for c in ["K1", "K4", "Kc", "Kf"].iter().flat_map(|line| courses(&db, line)) {
            for m in mouths(&c) {
                for i in -120_i32..=120_i32 {
                    let d = m.at + f64::from(i) * 0.5_f64;
                    if d < 0. || d > c.length {
                        continue;
                    }
                    let name = format!("{} {:+} {:.0} from {:.0}", c.line.code, c.dir, d, m.at);
                    let Some([a, z]) = flakes(&c, d) else {
                        assert!(within(&c, d) && js::abs(d - m.at) >= FLAKES, "{name}");
                        continue;
                    };
                    let p = c.frame(d);
                    for q in beside(&c, d).into_iter().flatten() {
                        // Three metres behind the mouth, at both walls.
                        let e = c.frame(q.at - q.out * 3_f64);
                        seen += 1;
                        for x in [-ASIDE, ASIDE] {
                            let along = (e.x - e.dz * e.onto(x) - p.x) * p.dx + (e.z + e.dx * e.onto(x) - p.z) * p.dz;
                            assert!(along <= a || along >= z || js::abs(along) > 36_f64, "{name}: {along:.1} in {a:.1} {z:.1}");
                        }
                    }
                }
                // The same flakes on both sides of the mouth.
                let e = 0.01_f64;
                let [inner, outer] = [-e, e].map(|t| flakes(&c, m.at + t * m.out).unwrap());
                let i = if m.out > 0. { 0 } else { 1 };
                assert!(js::abs(inner[i] - outer[i]) < 0.1_f64, "{} {:.0}: {inner:?} {outer:?}", c.line.code, m.at);
            }
        }
        assert!(seen > 0, "no mouth");
    }

    /// On the way out of a tunnel the clouds are there before the mouth, and neither the sky
    /// nor the haze nor the sun jumps at it or where the picture of the sky takes over.
    #[test]
    fn the_sky_is_cloudy_through_the_mouth() {
        if WEB_LOOK || !THROUGH {
            return;
        }
        let db = data();
        let body = Body {
            cars: 10,
            length: 20_f64,
            width: 3.12_f64,
            height: 3.8_f64,
            floor: 1.1_f64,
            cab: Vector3::default(),
            passenger: Vector3::default(),
            last_doors: [0_f64; 2],
            reach: [0_f64; 2],
        };
        let near = |a: f64, b: f64| js::abs(a - b) < 0.01_f64;
        let same = |a: Color, b: Color| near(a.r, b.r) && near(a.g, b.g) && near(a.b, b.b);
        let powers = |l: &Lighting| [l.sun.intensity, l.ambient.intensity, l.reflection_intensity];
        // The light of a clear day before the weather changes it.
        let bare = std::cell::Cell::new([0_f64; 3]);
        let mut seen = 0_usize;
        for c in ["K1", "Kf"].iter().flat_map(|line| courses(&db, line)) {
            let all = portals(&c);
            let mut view = View::new(&c, Mode::Cab, 1.6_f64);
            let pose = Pose { position: Vector3::default(), rotation: Quaternion::default() };
            view.coaches = vec![pose; 10];
            for (i, m) in all.iter().enumerate() {
                // Mouths with others close by see the sky of those too.
                let alone = |o: &Portal| js::abs(o.at - m.at) > 600_f64;
                if m.at < 400_f64 || m.at > c.length - 400_f64 || !all.iter().enumerate().all(|(j, o)| i == j || alone(o)) {
                    continue;
                }
                seen += 1;
                for weather in [Weather::Cloudy, Weather::Rain, Weather::Snow, Weather::Fog] {
                    let mut at = |ray: f64, weather: Weather| {
                        view.eye_distance = m.at + ray * m.out;
                        let motion = Motion { position: view.eye_distance - c.half_train, ..Motion::default() };
                        let mut light = lights(&c, &all, &view, &motion, Lamps::default(), body.floor, LightMode::Day, 0_f64);
                        bare.set(powers(&light));
                        let mut effects = WeatherEffects::default();
                        let frame =
                            WeatherFrame { course: &c, view: &view, body: &body, speed: 0_f64, doors: 0_f64, weather, fall: 40_f64, day: LightMode::Day };
                        effects.update(&frame, &mut light);
                        (light, effects.clouds.map_or(0_f64, |c| c.cover))
                    };
                    let name = format!("{} {:+} {:.0} {weather:?}", c.line.code, c.dir, m.at);
                    let (inner, _) = at(-0.01_f64, weather);
                    let clear_in = bare.get();
                    let (outer, _) = at(0.01_f64, weather);
                    let clear_out = bare.get();
                    for i in 0..3 {
                        let (p, q) = (powers(&inner)[i] / clear_in[i], powers(&outer)[i] / clear_out[i]);
                        assert!(js::abs(p - q) < 0.02_f64, "{name}: light {i} jumps from {p:.2} to {q:.2}");
                    }
                    assert!(inner.backdrop == Backdrop::None && outer.backdrop == Backdrop::None, "{name}");
                    assert!(same(inner.backdrop_color, outer.backdrop_color), "{name}: the sky jumps");
                    assert!(same(inner.fog.color, outer.fog.color), "{name}: the haze jumps");
                    assert!(js::abs(inner.fog.density - outer.fog.density) < 1e-4_f64, "{name}: the haze gets thicker at once");
                    // It is there from far inside, and dark at first.
                    let (far, _) = at(-60_f64, weather);
                    let (deep, _) = at(-200_f64, weather);
                    assert!(far.backdrop == Backdrop::None && far.backdrop_color.g > 0.5_f64 * inner.backdrop_color.g, "{name}");
                    assert!(deep.backdrop_color.g < 0.1_f64 * inner.backdrop_color.g, "{name}");
                    // The clear sky comes back behind closed clouds only.
                    let (open, cover) = at(17.01_f64, weather);
                    assert!(open.backdrop == Backdrop::Day && cover > 0.99_f64, "{name}: {cover}");
                    assert!(at(-60_f64, Weather::Clear).0.backdrop == Backdrop::Day, "{name}");
                    // On a clear day nothing changes inside.
                    let (clear, _) = at(-0.01_f64, Weather::Clear);
                    assert!(powers(&clear) == bare.get(), "{name}");
                }
            }
        }
        assert!(seen > 0);
    }

    /// Snow lies on the canopies, and not on the platforms under them.
    #[test]
    fn snow_lies_on_the_canopies() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        finish_materials(&kit);
        let shed = Shed { shelter: [-100_f64, 100_f64, 9_f64], sky: [[0_f64; 4], [0_f64; 4], [-5_f64, 5_f64, 0_f64, 0_f64]], ..NONE };
        let snow = WeatherEffects { ground: [0_f64, 1_f64], reach: Reach { sheds: [shed, NONE], ..Reach::default() }, ..WeatherEffects::default() };
        snow.cover_ground(&kit, std::iter::empty(), None);
        let given = |key: Mat, name: &str| {
            let m = kit.vertex_material(key);
            assert!(m.weather.is_some(), "{name}");
            m.params.iter().find(|p| p.0 == name).map(|p| p.1.clone()).unwrap()
        };
        let list = |v: [f64; 4]| Param::from(v.to_vec());
        assert!(given(ROOF, "skyNear") == list([-1e3_f64, 1e3_f64, 0_f64, 0_f64]));
        assert!(given(ROOF, "skyHalls") == list(shed.sky[2]) && given(OPEN, "skyNear") == list([0_f64; 4]));
        assert!(given(DECK, "skyNear") == given(ROOF, "skyNear") && given(DECK, "skyHalls") == given(ROOF, "skyHalls"));
        // The ceilings stay as they are.
        assert!([Mat::BASE, ROOF_DECK].iter().all(|key| kit.vertex_material(*key).weather.is_none()));
    }

    /// From before a short tunnel its floor is dry, and the open line beyond it is not.
    #[test]
    fn the_ground_beyond_a_short_tunnel_is_open() {
        if WEB_LOOK {
            return;
        }
        let db = data();
        // Not Kh: its short tunnels are 48 m long, and the network leaves out those below 68 m.
        for line in ["K3", "Kc", "Ke"] {
            let mut short = 0_usize;
            for c in courses(&db, line) {
                for w in mouths(&c).windows(2).filter(|w| w[0].out < 0. && w[1].at - w[0].at < 130_f64) {
                    short += 1;
                    for (near, far) in [(&w[0], &w[1]), (&w[1], &w[0])] {
                        let r = reach(&c, near.at + near.out * (near.lip + 5_f64), false);
                        let i = if near.out > 0. { 0 } else { 1 };
                        let [x, z, dx, dz] = r.mouths[i];
                        let along = |d: f64| {
                            let p = c.frame(d);
                            (p.x - x) * dx + (p.z - z) * dz
                        };
                        let dry = |d: f64| along(d) < 0. && along(d) > -r.bores[i];
                        let name = format!("{line} {:+} {:.0}: {:.1?}", c.dir, near.at, r.bores);
                        assert!(dry((near.at + far.at) / 2_f64), "{name}");
                        for by in [1_f64, 10_f64, 40_f64] {
                            assert!(!dry(far.at + far.out * (far.lip + by)), "{name}, {by} m beyond");
                        }
                    }
                }
            }
            assert!(short > 0, "{line}");
        }
    }

    /// Both stations are known half way between them, and the farther one is far off
    /// when it changes.
    #[test]
    fn no_roof_appears_in_sight() {
        if WEB_LOOK {
            return;
        }
        let db = data();
        let mut seen = 0_usize;
        for c in ["Kp", "Kk", "Kj"].iter().flat_map(|line| courses(&db, line)) {
            for w in c.stations.windows(2) {
                let name = format!("{} {:+} {} {}", c.line.code, c.dir, w[0].stop.name, w[1].stop.name);
                let mid = (w[0].d + w[1].d) / 2_f64;
                let [p, q] = [-0.01_f64, 0.01_f64].map(|t| reach(&c, mid + t, false).sheds);
                for (a, b) in [(p[0], q[1]), (p[1], q[0])] {
                    let gone = |a: f64, b: f64| js::abs(a - b) < 0.1_f64;
                    assert!(a.track.iter().zip(&b.track).all(|(a, b)| gone(*a, *b)), "{name}");
                    assert!(a.shelter.iter().zip(&b.shelter).all(|(a, b)| gone(*a, *b)), "{name}");
                }
                if w[0].outside && w[1].outside {
                    seen += 1;
                    assert!(w[1].d - w[1].half - w[0].d > 300_f64, "{name}");
                }
            }
        }
        assert!(seen > 0, "no two stations in the open");
    }
}
