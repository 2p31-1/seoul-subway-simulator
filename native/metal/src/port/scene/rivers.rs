//! `src/scene/rivers.ts`: the water of the Seoul lines, when it shows, and
//! the mirrored view its reflections are drawn from.
//!
//! The branches for lines outside Seoul (Warren trusses, levees) are not
//! ported. The bridges themselves come from `seoul_bridges` and `magok`.
use super::materials::{LightMode, Turn, into_night};
use super::cheonggye::cheonggye_water;
use crate::seoul::environment::Weather;
use super::guil::{guil_limits, guil_water};
use super::gyeongan::gyeongan_water;
use super::riverside::{HAN_LEVEL, SeoulWater, seoul_water, water_level};
use crate::course::Course;
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{Mat, Material, Param, Program, Side, Surfaces, WEB_LOOK, mat};
use crate::model::{Draw, Model};
use std::sync::Arc;

pub const WATER: Mat = mat("seoul-water");
/// 냇물. 좁고 얕아 하늘빛보다 바닥과 둑의 빛이 짙다(51944, 46008, 41812).
pub const STREAM: Mat = mat("seoul-stream");
/// `waterVertex` and `waterPixel` with SEOUL defined.
pub fn water_material(kit: &Surfaces) {
    let number = |v: f64| Param::from(v);
    let params = vec![
        ("phase", number(0.)),
        ("tint", Param::from(vec![1.; 3])),
        ("mirrorVP", Param::from(Matrix4::new().elements.to_vec())),
        ("reflection", number(0.)),
        ("mirrorLevel", number(0.)),
    ];
    for key in ["seoul-water", "seoul-stream"] {
        let program = Material::custom(Program("seoul-water"));
        kit.set(key, Material { fog: true, params: params.clone(), ..program });
    }
    // Not from `Surfaces.set` on the web: unseen from under the water.
    for key in [WATER, STREAM] {
        kit.edit(key, false, |m| m.side = Side::Front);
    }
}

/// The camera as far as the water needs it.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub position: Vector3,
    pub quaternion: Quaternion,
    /// Vertical, in degrees.
    pub fov: f64,
    pub aspect: f64,
    pub far: f64,
}
// A route may parallel the Han for kilometres without crossing it.
// Sample rays in the visible part of the water plane, so a train inland
// or facing away from the river doesn't trigger another render pass.
pub fn han_in_view(water: &SeoulWater, camera: &Eye) -> bool {
    let (eye, h) = (camera.position, camera.position.y - HAN_LEVEL);
    if h <= 0.05 || eye.z < -6500. || eye.z > 9500. || eye.x < -23000. || eye.x > 22000. {
        return false;
    }
    let half = js::tan(camera.fov * PI / 360.);
    [-0.5, 0., -0.93, 0.55].into_iter().flat_map(|y| [0., -0.78, 0.78].map(|x| (x, y))).any(|(x, y)| {
        let ray = *v3(x * camera.aspect * half, y * half, -1.).apply_quaternion(camera.quaternion);
        let distance = -h / ray.y;
        ray.y < 0. && distance < 2300. && water.han_water(eye.x + distance * ray.x, eye.z + distance * ray.z)
    })
}

/// One pass below the surface: what to render the city with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mirror {
    pub projection: Matrix4,
    pub view: Matrix4,
    /// `mirrorVP` of the water shader.
    pub combined: Matrix4,
}
/// Size of the reflected picture.
pub const MIRROR_SIZE: [u32; 2] = [480, 256];
fn mirror(camera: &Eye, y: f64) -> Mirror {
    let (near, fov) = (0.5, js::min(110., camera.fov + 12.));
    let top = near * js::tan(DEG2RAD * 0.5 * fov);
    let height = 2. * top;
    let width = camera.aspect * height;
    let left = -0.5 * width;
    let mut projection = *Matrix4::new().make_perspective(left, left + width, top, top - height, near, camera.far);
    let unproject = *projection.clone().invert();

    let one = v3(1., 1., 1.);
    let e = Matrix4::new().compose(camera.position, camera.quaternion, one).elements;
    let mut axis = *v3(e[8], e[9], e[10]).normalize().negate();
    axis.y = -axis.y;
    let mut up = *v3(0., 1., 0.).apply_quaternion(camera.quaternion);
    up.x *= -1.;
    up.z *= -1.;
    let position = v3(camera.position.x, 2. * y - camera.position.y, camera.position.z);
    let turn = *Matrix4::new().look_at(position, *axis.add(position), up);
    let quaternion = *Quaternion::default().set_from_rotation_matrix(turn);
    let world = *Matrix4::new().compose(position, quaternion, one);
    // Rounding can leave a scale beside one, which the view has to lose.
    let (p, q, scale) = world.decompose();
    let view = *(if scale == one { world } else { *Matrix4::new().compose(p, q, one) }).invert();

    // Oblique near plane at the surface. Submerged footings would otherwise
    // occlude the above-water pier when the virtual eye passes underneath.
    let plane = *Plane::new(v3(0., 1., 0.), -y).apply_matrix4(view);
    let mut clip = Vector4::new(plane.normal.x, plane.normal.y, plane.normal.z, plane.constant);
    let corner = *Vector4::new(js::sign(clip.x), js::sign(clip.y), 1., 1.).apply_matrix4(unproject);
    let scale = clip.dot(corner);
    if scale > 1e-5 {
        clip.multiply_scalar(2. / scale);
        let m = &mut projection.elements;
        (m[2], m[6], m[10], m[14]) = (clip.x, clip.y, clip.z + 1., clip.w);
    }
    Mirror { projection, view, combined: *Matrix4::new().multiply_matrices(projection, view) }
}

/// A river rectangle of the route.
struct Section {
    a: f64,
    b: f64,
    level: f64,
}
/// The last mirrored view, reused while little has changed.
#[derive(Clone, Copy)]
struct Taken {
    at: f64,
    eye: Eye,
    fov: f64,
    level: f64,
    haze: f64,
    mode: LightMode,
}
/// What the water shader reads for reflections this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reflection {
    pub strength: f64,
    pub level: f64,
    /// Set when the mirror has to be drawn again before the scene.
    pub mirror: Option<Mirror>,
}
pub struct Rivers {
    sections: Vec<Section>,
    water: Arc<SeoulWater>,
    taken: Option<Taken>,
}
impl Rivers {
    /// The model has one draw for each section of `track.water`, then the
    /// mapped Han and Jungnangcheon.
    pub fn new(c: &Course, water: &Arc<SeoulWater>) -> (Self, Model) {
        let mut model = Model::default();
        let mut sections = vec![];
        for &[a, b] in c.track.water.iter().flatten() {
            let p = c.frame((a + b) / 2.);
            let level = water_level(c, a, b);
            // The Magok approaches are viaducts over land. Extra padding would
            // carry the water surface back into the south portal cutting.
            let padding = if &*c.line.code == "Ke" && p.x > -25000. { 0. } else { 1100. };
            let turn = *Quaternion::default().set_from_euler(Euler::ordered(-PI / 2., p.yaw, 0., Order::YXZ));
            let place = *Matrix4::new().compose(v3(p.x, level, p.z), turn, v3(1., 1., 1.));
            let node = model.node(0, place);
            let plane = PlaneGeometry(&[3600., b - a + padding]).bound();
            // The water itself follows the mapped channel, even on lines parallel
            // to the Han. Keep separate planes for the upper pools and the sea.
            model.push(Draw { node, visible: level != HAN_LEVEL, ..Draw::new(plane, WATER) });
            sections.push(Section { a, b, level });
        }
        for stream in [false, true] {
            model.push(Draw::new(seoul_water(water, stream), WATER));
        }
        if !WEB_LOOK {
            model.push(Draw::new(cheonggye_water(), WATER));
        }
        if c.line.code == "Kk" {
            model.push(Draw::new(gyeongan_water(), WATER));
        }
        if !WEB_LOOK && guil_limits(c).is_some() {
            model.push(Draw::new(guil_water(), WATER));
        }
        (Self { sections, water: water.clone(), taken: None }, model)
    }
    /// Whether the plane of each section shows at a distance.
    pub fn visible<'a>(&'a self, c: &'a Course, d: f64) -> impl Iterator<Item = bool> + 'a {
        self.sections.iter().map(move |s| s.level != HAN_LEVEL && c.within([s.a, s.b], d, 2160.))
    }
    /// `phase` and `tint` of the shader. `left`는 저녁에 남은 낮의 몫이다.
    pub fn light(&self, kit: &Surfaces, time: f64, mode: LightMode, turn: Option<Turn>, left: f64, weather: Weather) {
        for (key, tint) in [WATER, STREAM].into_iter().zip(Self::shade(mode, turn, left, weather)) {
            kit.edit(key, false, |m| {
                m.set_param("phase", time % 2056.);
                m.set_param("tint", vec![tint.r, tint.g, tint.b]);
            });
        }
    }
    /// 이 순간의 강물과 냇물의 색.
    fn shade(mode: LightMode, turn: Option<Turn>, left: f64, weather: Weather) -> [Color; 2] {
        let tints = |mode| {
            let mut own = Self::tints(mode, weather);
            if mode == LightMode::Dusk && left > 0. {
                for (tint, day) in own.iter_mut().zip(Self::tints(LightMode::Day, weather)) {
                    tint.lerp(day, left);
                }
            }
            own
        };
        let [mut tint, mut murky] = tints(turn.map_or(mode, |t| t.from));
        if let Some(t) = turn {
            let to = tints(t.to);
            // 물도 하늘과 같은 몫으로 파래진다. 비친 것이 없는 화질 낮음에서는 이 색뿐이다.
            let part = if t.to == LightMode::Night { 1. } else { 0. };
            tint = into_night(tint, to[0], t.share, part);
            murky = into_night(murky, to[1], t.share, part);
        }
        [tint, murky]
    }
    fn tints(mode: LightMode, weather: Weather) -> [Color; 2] {
        let clear = |mode| {
            Color::of(match mode {
                LightMode::Day => 0xe0efff,
                LightMode::Dusk => 0xc5a18e,
                LightMode::Night => 0x223043,
            })
        };
        let mut tint = clear(mode);
        // The river has the colour of the sky: blue in the sun, but slate grey
        // under a closed one (2014 photo of Jayang, record 1020).
        if !WEB_LOOK && mode != LightMode::Night && weather != Weather::Clear {
            let dim = if weather == Weather::Rain { 0.78 } else { 0.92 };
            tint = rgb(1.17 * dim, 0.90 * dim, 0.76 * dim);
            if mode == LightMode::Dusk {
                // 흐린 저녁의 하늘에는 노을이 없다. 낮의 흐린 물색을, 맑은 날의 저녁이 낮보다 어두운 만큼 낮춘다(추정).
                let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
                tint.multiply_scalar(bright(clear(LightMode::Dusk)) / bright(clear(LightMode::Day)));
            }
        }
        let murky = match mode {
            LightMode::Day => rgb(1.02, 0.86, 0.66),
            _ => rgb(tint.r, tint.g * 0.95, tint.b * 0.82),
        };
        [tint, murky]
    }
    /// Render the skyline and bridge from below the waterline. Reuse the
    /// small view between updates, while the waves themselves move every
    /// frame. `now` is in milliseconds, `haze` the density of the fog.
    /// `sparing` keeps each view twice as long.
    pub fn reflect(&mut self, camera: &Eye, d: f64, mode: LightMode, haze: f64, now: f64, sparing: bool) -> Reflection {
        let section = self.sections.iter().find(|s| s.a - 300. < d && s.b + 300. > d);
        let level = section.map_or(HAN_LEVEL, |s| s.level);
        if camera.position.y <= level + 0.05 {
            return Reflection::default();
        }
        let strength =
            section.map_or(0., |s| js::min_of([1., (d - s.a + 300.) / 150., (s.b - d + 300.) / 150.]));
        let shore = level == HAN_LEVEL && strength < 1. && han_in_view(&self.water, camera);
        if !shore && strength == 0. {
            return Reflection::default();
        }
        let out = Reflection { strength: if shore { 1. } else { strength }, level, mirror: None };
        let fov = js::min(110., camera.fov + 12.);
        let more = if sparing { 2. } else { 1. };
        // Refresh even a stationary observer's view while boats move.
        if self.taken.is_some_and(|t| {
            now - t.at < 450. * more
                && (t.haze, t.mode, t.level, t.eye.aspect, t.fov) == (haze, mode, level, camera.aspect, fov)
                && camera.position.distance_to_squared(t.eye.position) < 9. * more * more
                && camera.quaternion.angle_to(t.eye.quaternion) < 0.075
        }) {
            return out;
        }
        self.taken = Some(Taken { at: now, eye: *camera, fov, level, haze, mode });
        Reflection { mirror: Some(mirror(camera, level)), ..out }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::materials::{daylight_left, lighting_mode, sky_turn, sun_height};

    /// 정오와 22시의 물색은 정한 그대로이고, 그 사이는 어느 날씨에나 5초에 100분의 1을 넘게 뛰지 않는다.
    #[test]
    fn the_water_follows_the_sky_without_a_jump() {
        if WEB_LOOK {
            return;
        }
        let list = |c: [Color; 2]| c.map(|c| c.to_array()).concat();
        // 2026년 3월 20일, 6월 15일, 12월 15일 0시(한국 표준시).
        for midnight in [1773932400000., 1781449200000., 1797260400000.] {
            for weather in Weather::ALL {
                let at = |second: f64| {
                    let time = midnight + second * 1000.;
                    list(Rivers::shade(lighting_mode(None, time), sky_turn(None, time), daylight_left(sun_height(time)), weather))
                };
                let noon = match weather {
                    Weather::Clear => Color::of(0xe0efff),
                    Weather::Rain => rgb(1.17 * 0.78, 0.90 * 0.78, 0.76 * 0.78),
                    _ => rgb(1.17 * 0.92, 0.90 * 0.92, 0.76 * 0.92),
                };
                let mut last = at(43200.);
                assert_eq!(last, list([noon, rgb(1.02, 0.86, 0.66)]), "{weather:?}");
                for i in 1..=7200 {
                    let now = at(43200. + 5. * f64::from(i));
                    assert!(now.iter().zip(&last).all(|(a, b)| js::abs(a - b) < 0.01), "{midnight} {weather:?} {i}: {last:?} {now:?}");
                    last = now;
                }
                let night = Color::of(0x223043);
                assert_eq!(last, list([night, rgb(night.r, night.g * 0.95, night.b * 0.82)]), "{weather:?}");
            }
        }
    }

    /// 맑은 저녁의 물은 노을빛이고, 흐린 저녁의 물은 그보다 붉지 않되 비가 아니면 밝기가 비슷하다.
    #[test]
    fn a_closed_sky_leaves_no_sunset_on_the_water() {
        if WEB_LOOK {
            return;
        }
        let of = |weather| Rivers::shade(LightMode::Dusk, None, 0., weather)[0];
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let clear = of(Weather::Clear);
        assert_eq!(clear, Color::of(0xc5a18e));
        for weather in [Weather::Cloudy, Weather::Rain, Weather::Snow, Weather::Fog] {
            let c = of(weather);
            assert!(c.r / c.b < 0.8 * clear.r / clear.b, "{weather:?}: {c:?}");
            assert!(weather == Weather::Rain || js::abs(bright(c) / bright(clear) - 1.) < 0.05, "{weather:?}: {c:?}");
        }
    }
}
