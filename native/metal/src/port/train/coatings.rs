//! src/train/coatings.ts: the materials of one train and the numbers its
//! shaders read. The GLSL itself is translated when the app is built.
use super::fleet::TrainSpec;
use super::saloon_profile::{Trim, saloon_profile};
use super::util::rgb;
use crate::geom::color;
use crate::js;
use crate::material::{Mat, Material, Param, Program, Side, Surfaces};
use crate::texture::{Filter, Format, Texture};
use std::sync::{Arc, LazyLock};

/// Four independent, train-scale material signals with mipmapped sampling.
static GRAIN: LazyLock<Arc<Texture>> = LazyLock::new(|| {
    let size = 256;
    let mut bytes = Vec::with_capacity(size * size * 4);
    let mut seed = 10253i32;
    let mut noise = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as u32 as f64 / 4294967296.
    };
    for y in 0..size {
        let stripe = 120. * (noise() - 0.5);
        for x in 0..size {
            let speck = noise() * 255.;
            let brushed = 128. + stripe + noise() * 115. - 57.;
            let pit = if noise() > 0.975 { noise() * 255. } else { 118. + noise() * 20. };
            let weave = 75. + 105. * noise() + if (x + y) % 3 == 0 { 47. } else { -24. };
            bytes.extend([speck as u8, brushed as u8, pit as u8, weave as u8]);
        }
    }
    let map = Texture::pixels(bytes, size as u32, size as u32, Format::Rgba8).repeating();
    Arc::new(Texture { mag: Filter::Linear, min: Filter::LinearMipLinear, mipmaps: true, ..map })
});

/// What moves from frame to frame, shared by the four materials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// How far the left and the right doors are open.
    pub doors: [f64; 2],
    /// Headlight and fog light.
    pub headlamps: [f64; 2],
    /// Kilometre for the scrolling light in tunnels, wrapped at 240 m.
    pub travel: f64,
    /// Time, sway of the straps, vibration and the first advertisement.
    pub motion: [f64; 4],
    /// Share of the lights on the mains, and of the battery lamps.
    pub power: [f64; 2],
    /// How bright the walls of the cab are, and how far they show in the windscreen, 0 to 1.
    pub cab: [f64; 2],
}
/// Keys in the order of `geometry::KINDS`. The shadow pass uses the program
/// "rail-depth" with the uniforms of the body.
#[derive(Clone, Debug)]
pub struct Coatings {
    pub keys: [Mat; 4],
    /// For shadows: doors and straps move there too.
    pub depth: Mat,
    /// Of the route screen and the paper timetable on the desks of lines 2 to 8.
    pub route: Option<[Mat; 2]>,
    pub state: Motion,
    /// Where the cab ends, along the car. Far ahead without one.
    cab_back: f64,
    /// First door, door pitch and half a door width.
    bays: [f64; 3],
}

/// The canvases of one train.
#[derive(Clone, Debug)]
pub struct Canvases {
    pub atlas: Arc<Texture>,
    pub display: Arc<Texture>,
    /// `RouteMonitor`, where the desk has one (`has_route_monitor`).
    pub route: Option<Arc<Texture>>,
}
pub use super::metro_display::metro_desk as has_route_monitor;
/// `id` tells the trains of one scene apart.
pub fn make_coatings(kit: &Surfaces, id: &str, spec: &TrainSpec, canvases: &Canvases) -> Coatings {
    let Canvases { atlas, display, route } = canvases;
    let code = &*spec.code;
    // The last one turns the cards of a coach by so many places. Seoul sheets
    // keep the marks and numbers of the body among them, which stay put.
    let card = if code.starts_with('K') { 0. } else { 1. };
    let state = Motion { doors: [0.; 2], headlamps: [1., 0.], travel: 0., motion: [0., 0., 0., card], power: [1., 0.], cab: [1., 0.] };
    let plug = if code == "Ko" {
        spec.door_width + 0.039
    } else if super::doorway::plug(code) {
        spec.door_width / 2. - 0.008
    } else {
        0.
    };
    let size = vec![spec.width / 2., spec.floor, spec.length / 2., spec.height];
    let bays = [spec.doors[0], spec.doors[1] - spec.doors[0], spec.door_width / 2.];
    let plan = saloon_profile(spec);
    let trim = plan.map(|p| p.trim);
    let seat = color(match plan {
        Some(p) if p.trim == Trim::Bucket => rgb(0xe2e3df),
        Some(p) => p.seat,
        None => spec.back,
    });
    let gloss = match trim {
        Some(Trim::Stainless | Trim::Regional | Trim::Rotem) => 1.,
        Some(Trim::Nine) => 0.16,
        Some(Trim::Legacy) => 0.65,
        Some(Trim::Bucket) => 0.42,
        _ => 0.,
    };
    let lamps = match trim {
        Some(Trim::Stainless) => 12.,
        Some(Trim::Nine) => 13.,
        _ => 10.,
    };
    let floor = vec![if trim == Some(Trim::Gtx) { -1. } else { gloss }, (spec.length - 0.55) / lamps];
    let cloth = match code {
        "K1" => 4.,
        "G" => 0.,
        "M" | "Y" | "S" => 1.,
        "H" | "C" | "T" | "I" => 2.,
        _ => 3.,
    };
    let profile = match (code, &*spec.number) {
        ("K1", "312025") => 7.,
        ("K1", "312014") => 8.,
        ("K1", "311047") => 9.,
        ("K1", "5111") => 10.,
        ("G", _) => 1.,
        ("M", _) => 2.,
        ("H", _) => 3.,
        ("E", _) => 4.,
        ("Kj" | "Kn" | "Kk", _) => 5.,
        ("K2", _) => 6.,
        ("K5", _) => 11.,
        _ => 0.,
    };
    let bench = bays[1] - spec.door_width - 0.222;
    let pitch = plan.map_or_else(|| bench / js::max(1., js::round(bench / 0.457)), |p| p.pitch);
    let cab_back = super::partition::wall(spec).map_or(-1e3, |_| super::shell::car_space(spec, true).cab_back);
    let mut out = Coatings { keys: [Mat(0); 4], depth: Mat(0), route: None, state, cab_back, bays };
    let flag = |on: bool| Param::Number(f64::from(on));
    // `moving` relies on the first six staying in front.
    let params: Vec<(&'static str, Param)> = vec![
        ("railDoors", state.doors.to_vec().into()),
        ("railHeadlamps", state.headlamps.to_vec().into()),
        ("railBays", out.bays().to_vec().into()),
        ("railMotion", state.motion.to_vec().into()),
        ("railPower", state.power.to_vec().into()),
        ("railCab", vec![state.cab[0], cab_back, state.cab[1]].into()),
        ("railNoise", (&*GRAIN).into()),
        ("railSize", size.into()),
        ("railSeat", seat.into()),
        ("railPlug", plug.into()),
        ("railFloor", floor.into()),
        ("railCloth", cloth.into()),
        ("railProfile", profile.into()),
        ("railSeoul", flag(code.starts_with('K'))),
        ("railPitch", pitch.into()),
        ("railDarkText", flag(code == "G")),
    ];
    let shadow = params.iter().filter(|(name, _)| ["railDoors", "railMotion", "railSize", "railPlug"].contains(name)).cloned().collect();
    out.depth = kit.set(&format!("Rolling stock {id} / depth"), Material::depth().with_program(Program("rail-depth"), shadow));
    kit.edit(out.depth, false, |m| (m.side, m.force_single_pass) = (Side::Front, false));
    let base = || Material { vertex_colors: true, ..Material::standard() };
    let kinds = [
        ("body", "rail-v3-body", base()),
        ("glass", "rail-v3-glass", Material { transparent: true, depth_write: false, ..base() }),
        ("atlas", "rail-v3-atlas", Material { map: Some(atlas.clone()), ..base() }),
        ("screen", "rail-v3-screen", Material { map: Some(display.clone()), ..base() }),
    ];
    for (slot, (kind, program, material)) in out.keys.iter_mut().zip(kinds) {
        *slot = kit.set(&format!("Rolling stock {id} / {kind}"), material.with_program(Program(program), params.clone()));
    }
    out.route = route.as_ref().filter(|_| has_route_monitor(code)).map(|map| {
        let screen = Material { map: Some(map.clone()), tone_mapped: false, ..Material::basic() };
        // A paper timetable catches daylight from the side window. The small
        // reading lamp keeps the same printed ink legible in tunnels and at night.
        let card = Material {
            map: Some(map.clone()),
            color: paper_color(state.cab[0]),
            emissive_map: Some(map.clone()),
            emissive: color(0x827b71),
            tone_mapped: false,
            ..Material::lambert()
        };
        [("map", screen), ("sheet", card)].map(|(name, material)| {
            let key = kit.set(&format!("Rolling stock {id} / route {name}"), material);
            // `set` makes every surface double-sided; these two are not.
            kit.edit(key, false, |m| (m.side, m.force_single_pass) = (Side::Front, false));
            key
        })
    });
    out
}
fn rgb1(v: f64) -> crate::geom::Color {
    crate::geom::rgb(v, v, v)
}
/// Estimate the light reaching the paper from the cab. The reading lamp
/// has its own emissive map and follows the mains in `power_route`.
fn paper_color(light: f64) -> crate::geom::Color {
    *color(0xeae9e4).multiply_scalar(0.2 + 0.8 * light)
}
impl Coatings {
    fn bays(&self) -> [f64; 4] {
        [self.bays[0], self.bays[1], self.bays[2], self.state.travel]
    }
    /// Hand this frame's numbers to the renderer.
    pub fn apply(&self, kit: &Surfaces) {
        let bays = self.bays();
        let cab = [self.state.cab[0], self.cab_back, self.state.cab[1]];
        let moving: [&[f64]; 6] = [&self.state.doors, &self.state.headlamps, &bays, &self.state.motion, &self.state.power, &cab];
        for key in self.keys {
            kit.edit(key, false, |m| {
                for (slot, values) in m.params.iter_mut().zip(moving) {
                    if let Param::Numbers(v) = &mut slot.1 {
                        v.copy_from_slice(values)
                    }
                }
            })
        }
        kit.edit(self.depth, false, |m| {
            for (slot, values) in m.params.iter_mut().zip([&self.state.doors[..], &self.state.motion]) {
                if let Param::Numbers(v) = &mut slot.1 {
                    v.copy_from_slice(values)
                }
            }
        })
    }
    pub(super) fn light_cab(&mut self, kit: &Surfaces, level: [f64; 2]) {
        if self.state.cab == level {
            return;
        }
        if self.state.cab[0] != level[0] && let Some([_, card]) = self.route {
            kit.edit(card, false, |m| m.color = paper_color(level[0]));
        }
        self.state.cab = level;
        self.apply(kit);
    }
    /// `RouteMonitor.setPower`: the screen goes dark with the mains, and so
    /// does the reading lamp.
    pub fn power_route(&self, kit: &Surfaces) {
        let mains = self.state.power[0];
        if let Some([screen, card]) = self.route {
            kit.edit(screen, false, |m| m.color = rgb1(mains));
            kit.edit(card, false, |m| m.emissive = *color(0x827b71).multiply_scalar(mains));
        }
    }
    pub fn dispose(&self, kit: &Surfaces) {
        kit.remove(&self.keys);
        kit.remove(&[self.depth]);
        kit.remove(self.route.as_ref().map_or(&[], |r| &r[..]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A train on the other track is never entered, and showed an advert in
    /// the place of the name on its sides.
    #[test]
    fn marks_of_seoul_sheets_stay_put() {
        for (code, card) in [("K1", 0.), ("K3", 0.), ("G", 1.)] {
            let spec = super::super::fleet::get_train_spec(code, None);
            let (kit, blank) = (Surfaces::default(), Arc::new(Texture::pixels(vec![0; 4], 1, 1, Format::Rgba8)));
            let c = make_coatings(&kit, "x", &spec, &Canvases { atlas: blank.clone(), display: blank, route: None });
            assert_eq!(c.state.motion[3], card, "{code}");
        }
    }

    #[test]
    fn timetable_reflects_cab_light_and_keeps_its_reading_lamp() {
        for code in ["K2", "K3"] {
            let spec = super::super::fleet::get_train_spec(code, None);
            let kit = Surfaces::default();
            let t = Arc::new(Texture::pixels(vec![0; 4], 1, 1, Format::Rgba8));
            let maps = Canvases { atlas: t.clone(), display: t.clone(), route: Some(t) };
            let mut c = make_coatings(&kit, "desk", &spec, &maps);
            let [screen, card] = c.route.unwrap();
            let full = kit.material(card);
            let map = kit.material(screen);
            assert_eq!(full.color, color(0xeae9e4));
            c.light_cab(&kit, [0., 0.]);
            let dark = kit.material(card);
            assert_eq!(dark.color, *color(0xeae9e4).multiply_scalar(0.2));
            assert_eq!(dark.emissive, color(0x827b71));
            c.light_cab(&kit, [0.2, 0.]);
            let platform = kit.material(card).color;
            assert!(dark.color.r < platform.r && platform.r < full.color.r);
            c.light_cab(&kit, [1., 1.]);
            let lit = kit.material(card);
            assert_eq!(lit.color, full.color);
            c.light_cab(&kit, [1., 0.]);
            assert!(Arc::ptr_eq(&lit, &kit.material(card)));
            assert!(Arc::ptr_eq(&map, &kit.material(screen)));

            c.state.power[0] = 0.;
            c.power_route(&kit);
            c.light_cab(&kit, [0., 0.]);
            assert_eq!(kit.material(card).emissive, color(0));
            assert_eq!(kit.material(screen).color, color(0));
            c.state.power[0] = 1.;
            c.power_route(&kit);
            assert_eq!(kit.material(card).emissive, full.emissive);
            assert_eq!(kit.material(card).color, dark.color);
            assert_eq!(kit.material(screen).color, map.color);
        }
    }
}
