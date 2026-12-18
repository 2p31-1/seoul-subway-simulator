//! `src/scene/road-models.ts`.
use super::bus_routes::bus_terminals;
use super::materials::{Surfaces, canvas_map};
use super::road_commercial::commercial_body;
use crate::js;
use crate::three::*;
use std::cell::RefCell;

/// A painted surface, tinted per instance. The other colours are hex.
pub(super) const PAINT: i32 = -1;
pub(super) const TRIM: i32 = 0x19212b;
pub(super) const RUBBER: i32 = 0x191b20;
pub(super) const CHROME: i32 = 0xbbc4ca;
pub(super) const WINDOW: i32 = 0x253948;
// One draw per body type. Paint is the only part tinted per instance.
// UV tiles for the sign, plate, head and tail lamps share the paint shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoadVehicle {
    Sedan,
    Suv,
    Taxi,
    Blue,
    Green,
    Kia,
    Truck,
    Van,
}
impl RoadVehicle {
    /// In the order of the web's `fleet`.
    pub const ALL: [Self; 8] = [Self::Sedan, Self::Suv, Self::Taxi, Self::Blue, Self::Green, Self::Kia, Self::Truck, Self::Van];
    pub fn name(self) -> &'static str {
        match self {
            Self::Sedan => "sedan",
            Self::Suv => "suv",
            Self::Taxi => "taxi",
            Self::Blue => "blue",
            Self::Green => "green",
            Self::Kia => "kia",
            Self::Truck => "truck",
            Self::Van => "van",
        }
    }
}
// Three 170×20 cells per row. Route subpanels reuse the same map and
// emissive shader as the running lights, including when cars are batched.
fn terminals() -> &'static [&'static (String, Vec<String>)] {
    static LIST: std::sync::LazyLock<Vec<&(String, Vec<String>)>> = std::sync::LazyLock::new(|| {
        let named = |stops: &[String], i: usize| stops.get(i).is_some_and(|s| !s.is_empty());
        bus_terminals().iter().filter(|(_, stops)| named(stops, 0) && named(stops, 1)).collect()
    });
    &LIST
}
fn endpoint(number: &str) -> Option<f64> {
    terminals().iter().position(|t| t.0 == number).map(|i| i as f64)
}
fn atlas_height() -> f64 {
    2048. + 20. * js::ceil(terminals().len() as f64 / 3.)
}
/// `stop.replace(/(광역|버스)?환승센터$|공영차고지$/,'')`, then its last part.
fn destination(stop: &str) -> &str {
    let name = match stop.strip_suffix("환승센터") {
        Some(s) => s.strip_suffix("광역").or(s.strip_suffix("버스")).unwrap_or(s),
        None => stop.strip_suffix("공영차고지").unwrap_or(stop),
    };
    name.split('.').rfind(|s| !s.is_empty()).unwrap_or(stop)
}
/// `for (let i = from; i < to; i += step)`.
pub(super) fn steps(from: f64, to: f64, step: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(from), move |i| Some(i + step)).take_while(move |i| *i < to)
}
/// `for (let i = from; i <= to; i += step)`.
pub(super) fn steps_to(from: f64, to: f64, step: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(from), move |i| Some(i + step)).take_while(move |i| *i <= to)
}

pub fn fleet_material(kit: &Surfaces) -> Material {
    let key = "Seoul road vehicles";
    if kit.has(key) {
        return kit.material(key);
    }
    let atlas_height = atlas_height();
    let atlas = kit.keep(&canvas_map(512., atlas_height, |c, _, _| {
        c.set_fill_style("#101817");
        c.fill_rect(0., 2048., 512., atlas_height - 2048.);
        c.set_fill_style("#ffed8c");
        c.set_font("bold 15px Seoul,sans-serif");
        c.set_text_align("center");
        for (i, (_, stops)) in terminals().iter().enumerate() {
            let i = i as f64;
            let (from, to) = (destination(&stops[0]), destination(&stops[1]));
            c.fill_text_max(&format!("{from} ↔ {to}"), 85. + i % 3. * 170., 2048. + js::floor(i / 3.) * 20. + 15., 162.);
        }
        c.set_fill_style("white");
        c.fill_rect(0., 0., 512., 2048.);
        let sign_at = |i: f64, text: &str, ink: &str, paper: &str, font: u32| {
            c.set_fill_style(paper);
            c.fill_rect(0., i * 64., 512., 64.);
            c.set_fill_style(ink);
            c.set_text_align("center");
            c.set_font(&format!("bold {font}px Seoul,sans-serif"));
            c.fill_text_max(text, 256., i * 64. + 49., 490.);
        };
        macro_rules! sign {
            ($i:expr, $t:expr, $k:expr, $p:expr) => {
                sign_at($i, $t, $k, $p, 49)
            };
            ($i:expr, $t:expr, $k:expr, $p:expr, $f:expr) => {
                sign_at($i, $t, $k, $p, $f as u32)
            };
        }
        // A strip of individual LED glyphs keeps hundreds of local route
        // numbers on the same atlas without baking a texture for every bus.
        sign!(1., "", "#e6fe90", "#101817", 56.);
        for n in steps(0., 10., 1.) {
            c.fill_text_max(&js::string(n), 51.2 * (n + 0.5), 64. + 52., 42.);
        }
        sign!(2., "친환경 전기버스", "#dcff8a", "#101817");
        sign!(3., "저상 전기버스    ♿", "#f6faf9", "#2161bf");
        sign!(4., "친환경 전기버스    ♿", "#ffffff", "#58aa2a");
        sign!(5., "서 울   TAXI", "#1c2f51", "#eeecca");
        sign!(6., "하차", "#f2f3ef", "#101b2a", 48.);
        sign!(7., "빈 차", "#ff6948", "#0c1216", 56.);
        // Reflections and interior fittings share the atlas with the signs.
        // Draw only original shapes so the glass remains readable at mid range.
        for tile in steps_to(8., 10., 1.) {
            c.save();
            c.translate(0., 64. * tile);
            c.begin_path();
            c.rect(0., 0., 512., 64.);
            c.clip();
            let light = c.create_linear_gradient(0., 0., 0., 64.);
            light.add_color_stop(0., "#0a1920");
            light.add_color_stop(0.28, "#2e4853");
            light.add_color_stop(0.71, "#667f89");
            light.add_color_stop(0.74, "#354d5a");
            light.add_color_stop(1., "#0f1b26");
            c.set_fill_style(&light);
            c.fill_rect(0., 0., 512., 64.);
            for j in steps(0., 6., 1.) {
                let x = j * 95. - 32.;
                c.set_fill_style("#0a1f3168");
                c.fill_rect(x, 10. + j % 3. * 6., 90., 43.);
                c.set_fill_style("#09182787");
                c.fill_rect(x, 8., 7., 43.);
                c.set_fill_style("#bcd6de45");
                c.fill_rect(x + 11., 13. + j % 3. * 6., 73., 18.);
            }
            if tile == 8. {
                c.set_fill_style("#15212a");
                c.fill_rect(0., 50., 512., 14.);
                for x in [38., 456.] {
                    c.fill_rect(x, 0., 7., 52.);
                }
                c.set_fill_style("#637480");
                c.fill_rect(323., 32., 68., 18.);
                c.set_fill_style("#1b2835");
                c.begin_path();
                c.ellipse(363., 34., 18., 6., 0., 0., 7.);
                c.fill();
                c.fill_rect(331., 39., 64., 12.);
            } else {
                c.set_fill_style("#111d26b8");
                c.fill_rect(0., 45., 512., 19.);
                c.fill_rect(120., 37., 86., 14.);
                c.fill_rect(305., 37., 86., 14.);
                if tile == 9. {
                    c.set_fill_style("#c9d6d2");
                    c.fill_rect(0., 8., 512., 2.);
                    c.set_fill_style("#93aaa6");
                    c.fill_rect(0., 14., 512., 1.);
                    c.set_fill_style("#e7c75d90");
                    c.fill_rect(360., 17., 7., 40.);
                    c.set_stroke_style("#b3c3c0");
                    c.set_line_width(2.);
                    for x in [64., 162., 260., 358., 456.] {
                        c.begin_path();
                        c.move_to(x, 14.);
                        c.line_to(x, 18.);
                        c.move_to(x - 14., 22.);
                        c.line_to(x, 18.);
                        c.line_to(x + 14., 22.);
                        c.close_path();
                        c.stroke();
                    }
                    c.set_fill_style("#12212aba");
                    for x in [148., 343.] {
                        c.begin_path();
                        c.ellipse(x, 36., 22., 5., 0., 0., js::PI * 2.);
                        c.fill();
                        c.begin_path();
                        c.ellipse(x, 44., 32., 6., 0., 0., js::PI * 2.);
                        c.fill();
                    }
                }
            }
            c.set_fill_style("#bfcfd921");
            c.begin_path();
            c.move_to(-80., 0.);
            c.line_to(342., 0.);
            c.line_to(512., 58.);
            c.line_to(385., 58.);
            c.fill();
            c.restore();
        }
        sign!(11., "123가 5678", "#27323a", "#eeeee6", 56.);
        sign!(12., "서울 70 바 1321", "#22282a", "#f3b740", 56.);
        sign!(13., "서울 31 사 4237", "#252828", "#f2b43a", 56.);
        sign!(14., "저상 전기버스", "#f4f5ed", "#185ac3", 44.);
        sign!(15., "저상 전기버스", "#f4f5ed", "#5eb430", 44.);
        // Original side panels, route blinds and a dark perforated grille.
        for n in [16., 17.] {
            let blue = n == 16.;
            sign!(
                n,
                if blue { "지구를 위한 작은 실천" } else { "가까운 거리는 대중교통으로" },
                "#faf8ea",
                if blue { "#106777" } else { "#473887" },
                32.
            );
            c.set_fill_style(if blue { "#ff8062" } else { "#97db52" });
            for x in [27., 485.] {
                c.begin_path();
                c.arc(x, n * 64. + 31., 21., 0., 7.);
                c.fill();
            }
        }
        c.set_fill_style("#13151a");
        c.fill_rect(0., 18. * 64., 512., 64.);
        c.set_stroke_style("#44494c");
        c.set_line_width(2.);
        for y in steps(0., 60., 12.) {
            for x in steps(0., 512., 29.) {
                c.begin_path();
                c.move_to(x, 18. * 64. + y + 1.);
                c.line_to(x + 14., 18. * 64. + y + 8.);
                c.line_to(x + 28., 18. * 64. + y + 1.);
                c.stroke();
            }
        }
        sign!(19., "E L E C T R I C", "#cbcac7", "#131b24", 39.);
        sign!(20., "S E O U L", "#f1f5f4", "#155aba", 42.);
        sign!(21., "S E O U L", "#f9faf4", "#67ac39", 42.);
        sign!(22., "서울   개인", "#26334a", "#efe6d8", 45.);
        sign!(23., "승차", "#f2f3ef", "#101b2a", 48.);
        for i in steps(0., 8., 1.) {
            let n = 24. + i;
            let plate = [
                "154가 8019",
                "39마 1248",
                "207서 4196",
                "30무 8437",
                "서울 70 사 5631",
                "서울 74 사 1294",
                "서울 31 아 3286",
                "서울 33 사 7192",
            ][i as usize];
            sign!(n, plate, "#1a222a", if i < 4. { "#eeeee6" } else { "#edbc40" }, 55.);
        }
        for n in [1., 2.] {
            // The dark gutters between cells remain legible on the bus blinds.
            c.set_fill_style("#090d123a");
            for x in steps(0., 512., 3.) {
                c.fill_rect(x, n * 64., 1., 64.);
            }
            for y in steps(0., 64., 3.) {
                c.fill_rect(0., n * 64. + y, 512., 1.);
            }
        }
    }));
    let material = MeshStandardMaterial(|m| {
        m.map = Some(atlas);
        m.vertex_colors = true;
        m.roughness = 0.4;
        m.metalness = 0.19;
    });
    let height = js::string(atlas_height);
    material.on_before_compile(move |shader| {
        shader.vertex_shader = "attribute vec2 finish; varying float lamp; varying float enamel;\n".to_owned()
            + &shader.vertex_shader.replace(
                "#include <color_vertex>",
                &r"
      vColor=vec4(1.);
      #ifdef USE_COLOR
        vColor.rgb=color;
      #endif
      #ifdef USE_INSTANCING_COLOR
        vColor.rgb*=mix(vec3(1.),instanceColor.rgb,finish.x);
      #endif
      #ifdef USE_INSTANCING_COLOR
        // Stable plate variety without a per-car texture or render call.
        if(finish.y<=-10.){
          float id=fract(dot(instanceColor.rgb,vec3(193.3,71.9,103.)));
          float source=-finish.y;
          float slot=source==11.?24.+floor(id*4.):source==12.?28.+floor(id*2.):30.+floor(id*2.);
          vMapUv.y+=(source-slot)*64./${atlasHeight}.;
        }
      #endif
      lamp=finish.y<=-10.?0.:finish.y;
      enamel=finish.x;
    "
                .replace("${atlasHeight}", &height),
            );
        shader.fragment_shader = "varying float lamp; varying float enamel;\n".to_owned()
            + &shader
                .fragment_shader
                .replace(
                    "#include <roughnessmap_fragment>",
                    r"#include <roughnessmap_fragment>
        if(lamp<0.)roughnessFactor=.18;
        if(enamel>0.)roughnessFactor=.29;
      ",
                )
                .replace(
                    "#include <emissivemap_fragment>",
                    r"
        totalEmissiveRadiance+=diffuseColor.rgb*max(lamp,0.);
        if(lamp < -1.5)totalEmissiveRadiance+=diffuseColor.rgb*vec3(.43,.39,.32);
        if(lamp<0.||enamel>0.){
          vec3 sight=normalize(vViewPosition);
          float edge=pow(1.-abs(dot(normal,sight)),3.);
          float sky=smoothstep(-.17,.42,inverseTransformDirection(reflect(-sight,normal),viewMatrix).y);
          // Modulate the reflected band by illumination through the
          // diffuse term, so a dark road never self-lights the clear coat.
          vec3 tint=lamp<0.?vec3(.24,.36,.47):vec3(.54,.62,.71);
          float gain=lamp<0.?.15+.39*edge:.035+.183*edge;
          diffuseColor.rgb=mix(diffuseColor.rgb,tint,gain*sky);
        }
      ",
                );
    });
    material.set_program_key(key);
    kit.set(key, &material);
    material
}

/// +Z is the front bumper. Vehicles travel on the right; the boarding
/// doors are therefore on local -X and the driver sits on local +X.
pub type Point = [f64; 3];
#[derive(Default)]
struct Buffers {
    positions: Vec<f64>,
    colors: Vec<f64>,
    index: Vec<usize>,
    uv: Vec<f64>,
    finish: Vec<f64>,
}
pub struct RoadKit {
    distant: bool,
    bus: bool,
    atlas_height: f64,
    out: RefCell<Buffers>,
}
pub fn road_kit(distant: bool, bus: bool) -> RoadKit {
    RoadKit { distant, bus, atlas_height: atlas_height(), out: RefCell::default() }
}
/// The kit's functions under the web's names, with the same optional
/// arguments: `panel!`, `belt!`, `end!`, `side!`, `wheel!` and `oval!`.
macro_rules! kit_macros {
    ($kit:expr) => {
        kit_macros!($kit, $);
    };
    ($kit:expr, $d:tt) => {
        #[allow(unused_macros)]
        macro_rules! panel {
            ($d a:expr, $d b:expr, $d c:expr, $d e:expr, $d col:expr) => { $kit.panel($d a, $d b, $d c, $d e, $d col, 0., 0., 0.97, 0.03) };
            ($d a:expr, $d b:expr, $d c:expr, $d e:expr, $d col:expr, $d l:expr) => { $kit.panel($d a, $d b, $d c, $d e, $d col, $d l, 0., 0.97, 0.03) };
            ($d a:expr, $d b:expr, $d c:expr, $d e:expr, $d col:expr, $d l:expr, $d t:expr) => { $kit.panel($d a, $d b, $d c, $d e, $d col, $d l, $d t, 0.97, 0.03) };
            ($d a:expr, $d b:expr, $d c:expr, $d e:expr, $d col:expr, $d l:expr, $d t:expr, $d lo:expr, $d hi:expr) => { $kit.panel($d a, $d b, $d c, $d e, $d col, $d l, $d t, $d lo, $d hi) };
        }
        #[allow(unused_macros)]
        macro_rules! belt {
            ($d col:expr, $d lo:expr, $d w:expr, $d b:expr, $d f:expr, $d hi:expr) => { $kit.belt($d col, $d lo, $d w, $d b, $d f, $d hi, $d w, $d b, $d f, true) };
            ($d col:expr, $d lo:expr, $d w:expr, $d b:expr, $d f:expr, $d hi:expr, $d x:expr, $d y:expr, $d z:expr) => { $kit.belt($d col, $d lo, $d w, $d b, $d f, $d hi, $d x, $d y, $d z, true) };
            ($d col:expr, $d lo:expr, $d w:expr, $d b:expr, $d f:expr, $d hi:expr, $d x:expr, $d y:expr, $d z:expr, $d cap:expr) => { $kit.belt($d col, $d lo, $d w, $d b, $d f, $d hi, $d x, $d y, $d z, $d cap) };
        }
        #[allow(unused_macros)]
        macro_rules! end {
            ($d z:expr, $d x:expr, $d y:expr, $d w:expr, $d h:expr, $d col:expr) => { $kit.end($d z, $d x, $d y, $d w, $d h, $d col, 0., 0.) };
            ($d z:expr, $d x:expr, $d y:expr, $d w:expr, $d h:expr, $d col:expr, $d l:expr) => { $kit.end($d z, $d x, $d y, $d w, $d h, $d col, $d l, 0.) };
            ($d z:expr, $d x:expr, $d y:expr, $d w:expr, $d h:expr, $d col:expr, $d l:expr, $d t:expr) => { $kit.end($d z, $d x, $d y, $d w, $d h, $d col, $d l, $d t) };
        }
        #[allow(unused_macros)]
        macro_rules! side {
            ($d x:expr, $d z:expr, $d y:expr, $d w:expr, $d h:expr, $d col:expr) => { $kit.side($d x, $d z, $d y, $d w, $d h, $d col, 0., 0.) };
            ($d x:expr, $d z:expr, $d y:expr, $d w:expr, $d h:expr, $d col:expr, $d l:expr) => { $kit.side($d x, $d z, $d y, $d w, $d h, $d col, $d l, 0.) };
            ($d x:expr, $d z:expr, $d y:expr, $d w:expr, $d h:expr, $d col:expr, $d l:expr, $d t:expr) => { $kit.side($d x, $d z, $d y, $d w, $d h, $d col, $d l, $d t) };
        }
        #[allow(unused_macros)]
        macro_rules! wheel {
            ($d x:expr, $d z:expr, $d r:expr) => { $kit.wheel($d x, $d z, $d r, false) };
            ($d x:expr, $d z:expr, $d r:expr, $d alloy:expr) => { $kit.wheel($d x, $d z, $d r, $d alloy) };
        }
        #[allow(unused_macros)]
        macro_rules! oval {
            ($d x:expr, $d y:expr, $d z:expr, $d rx:expr, $d ry:expr, $d col:expr) => { $kit.oval($d x, $d y, $d z, $d rx, $d ry, $d col, 0.) };
            ($d x:expr, $d y:expr, $d z:expr, $d rx:expr, $d ry:expr, $d col:expr, $d l:expr) => { $kit.oval($d x, $d y, $d z, $d rx, $d ry, $d col, $d l) };
        }
    };
}
pub(super) use kit_macros;
impl RoadKit {
    pub fn panel(&self, a: Point, b: Point, c: Point, d: Point, col: i32, lamp: f64, tile: f64, bottom: f64, top: f64) {
        let (mut col, mut lamp, mut tile) = (col, lamp, tile);
        let o = &mut *self.out.borrow_mut();
        let i = o.positions.len() / 3;
        if col == WINDOW && !self.distant && tile == 0. {
            tile = if self.bus { 9. } else { 10. };
            col = 0xb9c9d3;
        }
        if (8. ..=10.).contains(&tile) {
            lamp = if tile == 9. { -2. } else { -1. };
        }
        if (11. ..=13.).contains(&tile) {
            lamp = -tile;
        }
        let endpoint = if tile >= 42. { tile - 42. } else { -1. };
        let digit = if (32. ..42.).contains(&tile) { tile - 32. } else { -1. };
        if digit >= 0. {
            tile = 1.;
        }
        let tint = color(if col == PAINT { 0xffffff } else { col });
        for p in [a, b, c, d] {
            o.positions.extend(p);
        }
        for j in 0..4 {
            let light = if j < 2 && a[1] < d[1] && (col == PAINT || col == 0x185ec1 || col == 0x5eb430) { 0.83 } else { 1. };
            o.colors.extend([tint.r * light, tint.g * light, tint.b * light]);
            o.finish.extend([if col == PAINT { 1. } else { 0. }, lamp]);
            let u = if j == 0 || j == 3 { 0.01 } else { 0.99 };
            if endpoint >= 0. {
                o.uv.extend([
                    (endpoint % 3. + u) * 170. / 512.,
                    1. - (2048. + js::floor(endpoint / 3.) * 20. + if j < 2 { 19. } else { 1. }) / self.atlas_height,
                ]);
            } else {
                o.uv.extend([
                    if digit < 0. { u } else { (digit + u) / 10. },
                    1. - (tile + if j < 2 { bottom } else { top }) * 64. / self.atlas_height,
                ]);
            }
        }
        o.index.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    /// A tapered belt between rectangular cross sections. Roof and glass
    /// follow the sloped A and C pillars, including the longer SUV hatch.
    pub fn belt(&self, col: i32, lo: f64, w: f64, b: f64, f: f64, hi: f64, w1: f64, b1: f64, f1: f64, cap: bool) {
        kit_macros!(self);
        // Rounded changes in plan between the front, flanks and tail.
        // Preserve a full-width centre pane on glass and bevel the pillars.
        let radius = if self.distant {
            0.
        } else {
            js::min(js::min(js::min(w, w1) * 0.24, js::min(f - b, f1 - b1) * 0.28), if col == WINDOW { 0.105 } else { 0.154 })
        };
        let round = js::truthy(radius);
        let corners = |y: f64, a: f64, front: f64, back: f64| {
            let mut ring: Vec<Point> = vec![];
            for j in 0..4 {
                let x = if j == 0 || j == 3 { a - radius } else { radius - a };
                let z = if j < 2 { front - radius } else { back + radius };
                for k in 0..=if round { 3 } else { 0 } {
                    let theta = (j as f64 + k as f64 / 3.) * js::PI * 0.5;
                    ring.push([x + js::cos(theta) * radius, y, z + js::sin(theta) * radius]);
                }
            }
            ring
        };
        let (low, high) = (corners(lo, w, f, b), corners(hi, w1, f1, b1));
        let n = low.len();
        for i in 0..n {
            let k = (i + 1) % n;
            let pillar = col == WINDOW && round && !k.is_multiple_of(4);
            panel!(low[k], low[i], high[i], high[k], if pillar { TRIM } else { col });
            if !cap {
                continue;
            }
            // Triangle fan at the top, with no repeated diagonal.
            if !round {
                if i == 0 {
                    panel!(high[3], high[2], high[1], high[0], col);
                }
            } else if i % 2 == 0 {
                panel!(high[(i + 2) % n], high[i + 1], high[i], [0., hi, (f1 + b1) * 0.5], col);
            }
        }
    }
    pub fn end(&self, z: f64, x: f64, y: f64, w: f64, h: f64, col: i32, light: f64, tile: f64) {
        let dx = js::sign(z) * w * 0.5;
        self.panel([x - dx, y, z], [x + dx, y, z], [x + dx, y + h, z], [x - dx, y + h, z], col, light, tile, 0.97, 0.03);
    }
    pub fn side(&self, x: f64, z: f64, y: f64, l: f64, h: f64, col: i32, light: f64, tile: f64) {
        let dz = js::sign(x) * l * 0.5;
        self.panel([x, y, z + dz], [x, y, z - dz], [x, y + h, z - dz], [x, y + h, z + dz], col, light, tile, 0.97, 0.03);
    }
    pub fn wheel(&self, x: f64, z: f64, r: f64, alloy: bool) {
        kit_macros!(self);
        let (sign, n) = (js::sign(x), 16.);
        let point = |a: f64, size: f64, offset: f64| -> Point { [x + sign * offset, r + js::cos(a) * size, z + js::sin(a) * size] };
        if self.distant {
            if !alloy {
                side!(x, z, 0.02, 1.81 * r, r * 1.64, RUBBER);
                return;
            }
            let rim = |i: f64| point(sign * i * js::PI / 4., r, 0.);
            for i in [1., 3., 5.] {
                panel!(rim(0.), rim(i), rim(i + 1.), rim(i + 2.), RUBBER);
            }
            return;
        }
        for step in 0..16 {
            let j = step as f64;
            let odd = step % 2 == 1;
            let (a, b) = (sign * j * js::PI * 2. / n, sign * (j + 1.) * js::PI * 2. / n);
            panel!(point(b, r, 0.), point(a, r, 0.), point(a, r, -0.22), point(b, r, -0.22), RUBBER);
            panel!(point(a, r, 0.), point(b, r, 0.), point(b, 0.62 * r, 0.015), point(a, 0.62 * r, 0.015), RUBBER);
            if alloy {
                panel!(point(a, 0.62 * r, 0.015), point(b, 0.62 * r, 0.015), point(b, 0.56 * r, 0.018), point(a, 0.56 * r, 0.018), CHROME);
                let spoke = |t: f64| point(t + sign * js::PI / 8., 0.26 * r, 0.03);
                let tone = if odd { 0xc7ced3 } else { 0x272e36 };
                panel!(point(a, 0.56 * r, 0.018), point(b, 0.56 * r, 0.018), spoke(b), spoke(a), tone);
            } else {
                let tone = if odd { 0xaaaead } else { 0x495057 };
                panel!(point(a, 0.62 * r, 0.015), point(b, 0.62 * r, 0.015), point(b, 0.26 * r, 0.03), point(a, 0.26 * r, 0.03), tone);
            }
            if !odd {
                panel!(point(a, 0.26 * r, 0.03), point(b, 0.26 * r, 0.03), point(2. * b - a, 0.26 * r, 0.03), point(a, 0., 0.04), CHROME);
            }
        }
    }
    pub fn oval(&self, x: f64, y: f64, z: f64, rx: f64, ry: f64, col: i32, light: f64) {
        kit_macros!(self);
        let pos = |j: f64| -> Point { [x + rx * js::cos(j * js::PI / 5.), y + js::sign(z) * ry * js::sin(j * js::PI / 5.), z] };
        for i in steps(0., 10., 2.) {
            panel!(pos(i), pos(i + 1.), pos(i + 2.), [x, y, z], col, light);
        }
    }
    pub fn complete(&self) -> BufferGeometry {
        let o = self.out.borrow();
        let geometry = BufferGeometry::new();
        geometry.set_attribute("position", Float32BufferAttribute(&o.positions, 3));
        geometry.set_attribute("color", Float32BufferAttribute(&o.colors, 3));
        geometry.set_attribute("finish", Float32BufferAttribute(&o.finish, 2));
        geometry.set_attribute("uv", Float32BufferAttribute(&o.uv, 2));
        geometry.set_index(&o.index).compute_vertex_normals()
    }
}

pub fn road_body(kind: RoadVehicle, distant: bool, route: Option<&str>) -> BufferGeometry {
    if matches!(kind, RoadVehicle::Kia | RoadVehicle::Truck | RoadVehicle::Van) {
        return commercial_body(kind, distant);
    }
    let kit = road_kit(distant, matches!(kind, RoadVehicle::Blue | RoadVehicle::Green));
    kit_macros!(kit);
    // Reflect +X trim with the triangle winding reversed on the passenger side.
    let flip = |[x, y, z]: Point| -> Point { [-x, y, z] };
    let pair_at = |a: Point, b: Point, c: Point, d: Point, color: i32, lamp: f64| {
        panel!(a, b, c, d, color, lamp);
        panel!(flip(b), flip(a), flip(d), flip(c), color, lamp);
    };
    macro_rules! pair {
        ($a:expr, $b:expr, $c:expr, $d:expr, $col:expr) => {
            pair_at($a, $b, $c, $d, $col, 0.)
        };
        ($a:expr, $b:expr, $c:expr, $d:expr, $col:expr, $l:expr) => {
            pair_at($a, $b, $c, $d, $col, $l)
        };
    }
    let arch = |x: f64, z: f64, r: f64, width: f64, color: i32, n: f64| {
        let rim = |i: f64, e: f64| [x, r + js::sin(i * js::PI / n) * e, z + js::cos(i * js::PI / n) * e];
        for i in steps(0., n, 1.) {
            pair!(rim(i, r), rim(i + 1., r), rim(i + 1., r + width), rim(i, r + width), color);
        }
    };
    if kind == RoadVehicle::Blue || kind == RoadVehicle::Green {
        // Roof battery fairing, paired curbside doors and black window band,
        // based on https://www.etnews.com/20220418000180
        let blue = kind == RoadVehicle::Blue;
        let body = if blue { 0x185ec1 } else { 0x5eb430 };
        let number = route.filter(|r| matches!(r.len(), 3 | 4) && r.bytes().all(|b| b.is_ascii_digit())).unwrap_or("");
        let blind = |face: f64, y: f64, width: f64, height: f64, z: f64| {
            let front = face > 5.;
            let edge = js::abs(face) < 2.;
            let label = |x: f64, w: f64, tile: f64, light: f64| {
                if edge {
                    side!(face, z - js::sign(face) * x, y, w, height, 0xffffff, light, tile);
                } else {
                    end!(face, js::sign(face) * x, y, w, height, 0xffffff, light, tile);
                }
            };
            if distant {
                return;
            }
            if number.is_empty() {
                label(0., width, 2., 0.61);
                return;
            }
            let endpoints = if front { endpoint(number) } else { None };
            let digits = number.len() as f64;
            let step = js::min(height * 0.73, width / digits);
            let left = if endpoints.is_some() { -width / 2. } else { -step * digits / 2. };
            for (j, digit) in number.bytes().enumerate() {
                label(left + (j as f64 + 0.5) * step, step, 32. + (digit - b'0') as f64, 1.34);
            }
            if let Some(endpoint) = endpoints {
                label(step * digits / 2., width - digits * step, 42. + endpoint, 0.93);
            }
        };
        belt!(body, 0.29, 1.15, -5.36, 5.35, 0.46, 1.22, -5.42, 5.42);
        belt!(body, 0.46, 1.22, -5.42, 5.42, 1.29);
        // Bow the windscreen surround and carry the roof cap up to the
        // electric fairing. The glass sits just proud of the black gasket.
        belt!(TRIM, 1.29, 1.23, -5.42, 5.42, 2.92, 1.2, -5.37, 5.35);
        belt!(0xe4eceb, 2.913, 1.205, -5.38, 5.35, 2.96, 1.209, -5.355, 5.297);
        belt!(body, 2.96, 1.209, -5.355, 5.297, 3.099, 1.181, -5.249, 5.103);
        belt!(0xedeee9, 3.024, 1.18, -5.221, 5.03, 3.316, 1.053, -5.052, 4.88);
        belt!(0xb4bbc0, 3.316, 0.8, -2.86, 1.85, 3.42);
        if !distant {
            // Fascia above the destination blind and narrow roof intake.
            end!(5.368, 0., 2.784, 1.97, 0.181, TRIM);
            end!(5.378, 0., 2.847, 1.193, 0.058, 0x0a1016);
            end!(5.43, 0., 0.967, 2.299, 0.157, TRIM);
            end!(5.443, 0., 1.16, 1.108, 0.069, 0xffffff, 0.06, 19.);
            end!(5.437, 0., 0.353, 1.247, 0.024, RUBBER);
            for axle in [-3.28, 2.47] {
                arch(1.254, axle, 0.53, 0.072, 0x202228, 12.);
            }
            // The lower windscreen corners taper into the blue/green cheek
            // panels. The black insert above each fog lamp wraps round the side.
            pair!([0.777, 0.424, 5.43], [1.137, 0.424, 5.43], [1.167, 0.932, 5.418], [0.684, 0.821, 5.43], TRIM);
            pair!([1.137, 0.424, 5.43], [1.22, 0.5, 5.258], [1.22, 1.005, 5.258], [1.167, 0.932, 5.418], TRIM);
            pair!([0.677, 1.123, 5.445], [1.127, 1.123, 5.445], [1.127, 1.696, 5.41], [1.045, 1.366, 5.434], body);
            pair!([0.677, 1.123, 5.446], [0.767, 1.312, 5.441], [1.04, 1.458, 5.426], [1.073, 1.399, 5.43], TRIM);
            pair!([0.854, 0.439, 5.441], [0.879, 0.439, 5.441], [0.635, 0.964, 5.441], [0.621, 0.964, 5.441], 0x233043);
            // Mirror housings have depth so the return face remains visible.
            pair!([1.058, 2.742, 5.31], [1.392, 2.742, 5.465], [1.392, 2.852, 5.465], [1.058, 2.852, 5.31], TRIM);
            pair!([1.29, 2.173, 5.494], [1.466, 2.209, 5.494], [1.466, 2.735, 5.494], [1.29, 2.818, 5.494], TRIM);
            pair!([1.466, 2.209, 5.494], [1.466, 2.236, 5.32], [1.466, 2.735, 5.32], [1.466, 2.735, 5.494], TRIM);
            pair!([1.466, 2.236, 5.32], [1.29, 2.173, 5.32], [1.29, 2.818, 5.32], [1.466, 2.735, 5.32], WINDOW);
            // Three-dimensional counter-rotating wiper arms over the glass.
            pair!([0.657, 1.242, 5.455], [0.688, 1.27, 5.455], [0.102, 2.008, 5.417], [0.081, 1.971, 5.417], RUBBER);
            pair!([0.35, 1.659, 5.449], [0.368, 1.682, 5.449], [0.063, 2.276, 5.404], [0.042, 2.253, 5.404], TRIM);
        }
        for s in [-1., 1.] {
            let n = if distant { 1. } else { 8. };
            for j in steps(0., n, 1.) {
                side!(1.235 * s, -5.17 + (j + 0.5) * 10.24 / n, 1.42, 10.24 / n - 0.08, 1.28, WINDOW);
            }
            if !distant {
                side!(1.236 * s, 0., 2.21, 10.34, 0.034, TRIM);
                side!(1.205 * s, 3.59, 2.972, 1.67, 0.119, 0xffffff, 0.04, if blue { 20. } else { 21. });
                side!(1.245 * s, -1.386, 0.53, 2.26, 0.71, 0xffffff, 0., if blue { 16. } else { 17. });
                side!(1.246 * s, 1.617, 0.748, 1.119, 0.474, 0xffffff, 0., if blue { 3. } else { 4. });
                side!(1.246 * s, 2.621, 1.161, 0.85, 0.143, 0xf5f2e7);
                if s > 0. {
                    side!(1.247, 3.982, 0.573, 1.424, 0.576, 0xffffff, 0., if blue { 16. } else { 17. });
                }
                end!(5.367, 0.885 * s, 2.857, 0.267, 0.057, 0xecf2ef, 0.68);
                for z in [-4.98, -2.55, 1.37, 4.89] {
                    side!(1.247 * s, z, 0.57, 0.13, 0.067, 0xfba436, 0.63);
                }
                for z in [-2.45, -1.28, 1.34, 3.35] {
                    side!(1.246 * s, z, 0.56, 0.022, 0.73, 0x0d3669);
                }
                for j in steps(0., 5., 1.) {
                    side!(s * 1.246, -4.61, 0.64 + j * 0.058, 1.03, 0.031, TRIM);
                }
                end!(5.498, s * 1.39, 2.24, 0.14, 0.07, 0xf7a532, 0.5);
                for j in steps(0., 7., 1.) {
                    end!(5.453, s * (0.674 + 0.068 * j), 1.035, 0.029, 0.025, 0xf4f6f7, 1.63);
                }
                for y in [0.59, 0.81] {
                    let cx = (if y < 0.7 { 0.991 } else { 0.924 }) * s;
                    oval!(cx, y, 5.45, 0.092, 0.092, 0x737e88);
                    oval!(cx, y, 5.46, 0.064, 0.064, 0xf8f7e5, if y < 0.7 { 1.52 } else { 0.47 });
                }
            } else {
                end!(5.44, 0.91 * s, 0.56, 0.44, 0.13, 0xf8f7e5, 1.4);
            }
            side!(1.242 * s, -3.64, 1.02, 3.04, 0.32, 0xffffff, 0., if blue { 3. } else { 4. });
            if !distant {
                side!(1.242 * s, 2.72, 2.27, 1.2, 0.45, 0x101817);
            }
            blind(1.246 * s, 2.3, 1.12, 0.4, 2.72);
            side!(1.24 * s, 0., 0.46, 10.61, 0.085, 0x262a2b);
            for z in [-3.28, 2.47] {
                wheel!(s * 1.27, z, 0.53);
            }
            if distant {
                end!(5.44, 0.95 * s, 1.05, 0.46, 0.04, 0xffe6b8, 0.8);
            }
            end!(-5.44, 1.08 * s, 0.57, 0.11, 0.63, 0xec2221, 0.87);
            if distant {
                side!(s * 1.39, 5.37, 2.22, 0.23, 0.47, TRIM);
            }
        }
        for z in [0.14, 4.48] {
            side!(-1.25, z, 0.36, 1.42, 2.45, TRIM);
            for s in [-1., 1.] {
                side!(-1.261, z + s * 0.32, 0.59, 0.56, 2.04, WINDOW);
            }
            side!(-1.27, z, 0.38, 1.28, 0.07, CHROME);
            if !distant {
                for sign in [-1., 1.] {
                    side!(-1.266, z + sign * 0.41, 0.51, 0.026, 1.092, 0xf7b524);
                    side!(-1.267, z + sign * 0.34, 1.641, 0.56, 0.046, RUBBER);
                }
                side!(-1.27, z, 0.382, 1.27, 0.051, 0xf3bd32);
            }
        }
        if !distant {
            side!(-1.279, 4.48, 2.648, 0.56, 0.141, 0xffffff, 0.11, 23.);
            side!(-1.279, 0.14, 2.648, 0.56, 0.141, 0xffffff, 0.11, 6.);
        }
        panel!([-1.071, 1.265, 5.439], [1.071, 1.265, 5.439], [1.039, 2.449, 5.396], [-1.039, 2.449, 5.396], 0xffffff, 0., 8.);
        end!(5.45, 0., 0.81, 0.79, 0.17, 0xffffff, 0., if blue { 14. } else { 15. });
        if !distant {
            oval!(0., 1.003, 5.46, 0.119, 0.058, CHROME);
            oval!(0., 1.003, 5.47, 0.092, 0.04, TRIM);
        }
        end!(5.44, 0., 1.123, 2., 0.15, 0x111a23);
        end!(5.443, 0., 2.418, 2.05, 0.359, 0x101817);
        blind(5.448, 2.441, 1.987, 0.302, 0.);
        // Rear engine hatch, roof ventilation and reflective corner strips.
        if !distant {
            end!(-5.44, 0., 1.27, 2.28, 0.21, body);
            end!(-5.443, 0., 0.39, 2.26, 0.076, RUBBER);
            for s in [-1., 1.] {
                end!(-5.454, s * 1.08, 0.49, 0.128, 0.12, CHROME);
                end!(-5.453, s * 0.74, 0.58, 0.33, 0.1, 0xfcd94e, 0.51);
                end!(-5.449, s * 1.08, 1.12, 0.127, 0.081, 0xffa92e, 0.54);
                for i in steps(0., 6., 1.) {
                    side!(1.038 * s, -3.66 + i * 0.34, 3.114, 0.244, 0.121, TRIM);
                }
            }
        }
        end!(-5.43, 0., 1.52, 2.1, 1.03, WINDOW);
        end!(-5.44, 0., 2.29, 1.42, 0.37, 0x101817);
        blind(-5.445, 2.32, 1.4, 0.31, 0.);
        for s in [-1., 1.] {
            end!(s * 5.45, 0., 0.51, 0.54, 0.199, 0xffffff, 0., 12.);
        }
        for i in steps(0., 4., 1.) {
            end!(-5.44, 0., 0.86 + i * 0.1, 1.6, 0.047, TRIM);
        }
    } else {
        // Lamp and body studies (not factory meshes)
        // https://www.hyundai.com/kr/ko/e/vehicles/sonata-taxi/intro
        // https://www.hyundai.com/kr/ko/e/vehicles/santafe/intro
        // https://commons.wikimedia.org/wiki/File:2014_Hyundai_Sonata_(YF)_LPi_Taxi_by_seoul.JPG
        let suv = kind == RoadVehicle::Suv;
        let taxi = kind == RoadVehicle::Taxi;
        let h = if suv { 1.69 } else { 1.386 };
        let waist = if suv { 1.033 } else { 0.866 };
        if !distant {
            belt!(TRIM, 0.118, 0.817, -2.13, 2.14, 0.198, 0.867, -2.241, 2.267, false);
            belt!(PAINT, 0.198, 0.867, -2.241, 2.267, 0.35, 0.928, -2.335, 2.36, false);
            belt!(PAINT, 0.35, 0.928, -2.335, 2.36, 0.59, 0.941, -2.345, 2.36, false);
        } else {
            belt!(PAINT, 0.149, 0.851, -2.23, 2.19, 0.59, 0.941, -2.345, 2.36);
        }
        let shoulder = if suv { 0.91 } else { 0.715 };
        let crease = if suv { 0.993 } else { 0.812 };
        belt!(PAINT, 0.59, 0.941, -2.345, 2.36, shoulder, 0.928, -2.314, 2.323, false);
        if distant {
            belt!(PAINT, shoulder, 0.928, -2.314, 2.323, waist, 0.881, -2.18, 1.36);
        } else {
            belt!(PAINT, shoulder, 0.928, -2.314, 2.323, crease, 0.918, -2.29, 1.91, false);
            belt!(PAINT, crease, 0.918, -2.29, 1.91, waist, 0.881, -2.18, 1.36);
        }
        // Horizontal stations from the cowl to the roof crown. The side lights
        // end before the back glass: the sedan's C pillar widens into the deck.
        // y, half width, screen, hatch/deck, front and rear edges of side glass
        let cabin = if suv {
            [
                [waist, 0.868, 1.11, -2.163, 0.94, -1.94],
                [1.39, 0.818, 0.79, -2.13, 0.61, -1.93],
                [1.59, 0.763, 0.55, -2.09, 0.37, -1.88],
                [h, 0.71, 0.36, -2.03, 0.14, -1.76],
                [h + 0.064, 0.578, 0.17, -1.89, -0.03, -1.62],
            ]
        } else {
            [
                [waist, 0.868, 1.086, -1.986, 0.92, -1.41],
                [1.092, 0.827, 0.802, -1.683, 0.625, -1.515],
                [1.266, 0.765, 0.535, -1.335, 0.334, -1.19],
                [h, 0.666, 0.237, -0.961, 0.041, -0.818],
                [h + 0.067, 0.509, -0.067, -0.626, -0.222, -0.457],
            ]
        };
        let sections = if distant { vec![cabin[0], cabin[3], cabin[4]] } else { cabin.to_vec() };
        let outline = |[y, w, front, back, a, c]: [f64; 6]| {
            let pillar = -0.21 - 0.17 * (y - waist);
            return [
                [w - 0.114, y, front],
                [w, y, front - 0.094],
                [w, y, a],
                [w, y, pillar + 0.05],
                [w, y, pillar - 0.05],
                [w, y, c],
                [w, y, back + 0.094],
                [w - 0.114, y, back],
            ];
        };
        for j in 1..sections.len() {
            let lo = outline(sections[j - 1]);
            let hi = outline(sections[j]);
            let roof = j == sections.len() - 1;
            let v = |y: f64| 0.97 - 0.94 * (y - waist) / (h - waist);
            let bottom = v(lo[0][1]);
            let top = if roof { 0.03 } else { v(hi[0][1]) };
            for i in [0, 7] {
                let a = lo[i];
                let b = hi[i];
                let col = if roof { PAINT } else { WINDOW };
                if i == 0 {
                    panel!(flip(a), a, b, flip(b), col, 0., 0., bottom, top);
                } else {
                    panel!(a, flip(a), flip(b), b, col, 0., 0., bottom, top);
                }
            }
            for &i in if roof { &[0, 1, 6][..] } else { &[0, 1, 2, 3, 4, 5, 6] } {
                let next = if roof && i == 1 { 6 } else { i + 1 };
                let col = if roof { PAINT } else { if i == 2 || i == 4 { WINDOW } else { if i == 3 { TRIM } else { PAINT } } };
                let a = lo[i];
                let b = lo[next];
                let c = hi[next];
                let d = hi[i];
                panel!(a, b, c, d, col, 0., 0., bottom, top);
                panel!(flip(b), flip(a), flip(d), flip(c), col, 0., 0., bottom, top);
            }
            if roof {
                for i in [0, 1, 6] {
                    let a = hi[i];
                    let b = hi[if i == 1 { 6 } else { i + 1 }];
                    panel!(flip(a), a, b, flip(b), PAINT);
                }
            }
        }
        if !distant {
            if suv {
                for j in 1..cabin.len() - 1 {
                    let ([y, x, ..], [y1, x1, ..]) = (cabin[j - 1], cabin[j]);
                    pair!([x + 0.004, y, -1.13], [x + 0.004, y, -1.222], [x1 + 0.004, y1, -1.222], [x1 + 0.004, y1, -1.13], TRIM);
                }
                pair!([0.614, h + 0.009, 0.219], [0.614, h + 0.009, -1.926], [0.614, h + 0.102, -1.884], [0.614, h + 0.102, 0.08], CHROME);
                pair!([0.568, h + 0.102, 0.08], [0.614, h + 0.102, 0.08], [0.614, h + 0.102, -1.884], [0.568, h + 0.102, -1.884], TRIM);
                end!(-2.133, 0., h - 0.042, 1.48, 0.089, TRIM);
                end!(-2.138, 0., h - 0.026, 0.569, 0.034, 0xc71c27, 0.57);
            } else {
                // Lip spoiler and lower recess on the boot.
                belt!(PAINT, 0.824, 0.742, -2.263, -2.016, 0.884, 0.71, -2.302, -2.022);
                end!(-2.348, 0., 0.457, 0.792, 0.039, 0x4d5152);
            }
            // Return each wheel lip into the shoulder instead of a flat arch decal.
            for z in [-1.46, 1.44] {
                let r = if suv { 0.38 } else { 0.334 };
                let flare = |i: f64, outer: bool| {
                    let t = i * js::PI / 12.;
                    let size = if outer { r + (if suv { 0.075 } else { 0.045 }) } else { r + 0.01 };
                    return [if outer { 0.926 } else { 0.962 }, r + js::sin(t) * size, z + js::cos(t) * size];
                };
                for i in steps(0., 12., 1.) {
                    pair!(flare(i, false), flare(i + 1., false), flare(i + 1., true), flare(i, true), if suv { RUBBER } else { PAINT });
                }
            }
            // Recessed door shut lines follow the side pressings.
            for z in [-0.21, 0.93] {
                pair!([0.945, 0.354, z + 0.007], [0.945, 0.354, z - 0.007], [0.947, 0.59, z - 0.007], [0.947, 0.59, z + 0.007], 0x46494d);
                pair!(
                    [0.947, 0.59, z + 0.007],
                    [0.947, 0.59, z - 0.007],
                    [0.932, shoulder, z - 0.007],
                    [0.932, shoulder, z + 0.007],
                    0x46494d
                );
                pair!(
                    [0.932, shoulder, z + 0.007],
                    [0.932, shoulder, z - 0.007],
                    [0.922, crease, z - 0.007],
                    [0.922, crease, z + 0.007],
                    0x46494d
                );
                pair!(
                    [0.922, crease, z + 0.007],
                    [0.922, crease, z - 0.007],
                    [0.887, waist, z - 0.007],
                    [0.887, waist, z + 0.007],
                    0x46494d
                );
            }
            pair!(
                [0.886, waist - 0.009, 1.046],
                [0.886, waist - 0.009, if suv { -2. } else { -1.884 }],
                [0.881, waist + 0.014, if suv { -2. } else { -1.884 }],
                [0.881, waist + 0.014, 1.046],
                CHROME
            );
            pair!(
                [0.84, waist + 0.011, 0.695],
                [1.044, waist + 0.048, 0.696],
                [1.064, waist + 0.156, 0.692],
                [0.871, waist + 0.126, 0.696],
                PAINT
            );
            pair!(
                [1.044, waist + 0.048, 0.696],
                [1.044, waist + 0.048, 0.561],
                [1.064, waist + 0.156, 0.561],
                [1.064, waist + 0.156, 0.692],
                TRIM
            );
            pair!(
                [1.044, waist + 0.048, 0.561],
                [0.866, waist + 0.048, 0.561],
                [0.866, waist + 0.156, 0.561],
                [1.064, waist + 0.156, 0.561],
                WINDOW
            );
            pair!(
                [0.871, waist + 0.126, 0.696],
                [1.064, waist + 0.156, 0.692],
                [1.064, waist + 0.156, 0.561],
                [0.866, waist + 0.156, 0.561],
                PAINT
            );
            for s in [-1., 1.] {
                side!(s * 0.944, 0., 0.363, 2.11, 0.021, if suv { RUBBER } else { CHROME });
                for z in [-1.09, -0.018] {
                    side!(s * 0.928, z, waist - 0.139, 0.196, 0.045, TRIM);
                    side!(s * 0.934, z, waist - 0.125, 0.182, 0.031, CHROME);
                }
                end!(0.723, s * 0.986, waist + 0.086, 0.147, 0.018, 0xf6f4ea);
                if suv {
                    side!(s * 0.949, 0.01, 0.188, 2.22, 0.133, RUBBER);
                }
            }
            let grille = if suv { 0.72 } else { 0.804 };
            panel!([-grille, 0.214, 2.356], [grille, 0.214, 2.356], [0.553, 0.538, 2.373], [-0.553, 0.538, 2.373], 0xffffff, 0., 18.);
            // Hood press lines converge towards the lamps.
            let ridge = |y: f64, z: f64, x: f64| [[x - 0.028, y, z], [x, y + 0.009, z], [x + 0.031, y, z]];
            let nose = ridge(shoulder, 2.323, 0.645);
            let mid = ridge(crease, 1.91, 0.71);
            let cowl = ridge(waist, 1.36, 0.771);
            for [a, b] in [[nose, mid], [mid, cowl]] {
                for i in 0..2 {
                    pair!(a[i], a[i + 1], b[i + 1], b[i], PAINT);
                }
            }
            end!(-2.353, 0., 0.303, 1.41, 0.037, TRIM);
            oval!(0., if suv { 0.839 } else { 0.751 }, -2.337, 0.076, 0.037, CHROME);
            oval!(0., if suv { 0.839 } else { 0.751 }, -2.341, 0.057, 0.022, TRIM);
            end!(-2.348, 0., 0.557, 1.69, 0.137, 0x261d22);
            end!(-2.374, 0., 0.591, 0.883, 0.016, 0x21232a);
            // Continue each lamp around the bumper bevel and onto the wing.
            let lens_at = |a: Point, b: Point, height: f64, color: i32, light: f64, tip: f64| {
                pair!(a, b, [b[0], b[1] + tip, b[2]], [a[0], a[1] + height, a[2]], color, light);
            };
            macro_rules! lens {
                ($a:expr, $b:expr, $h:expr, $c:expr) => {
                    lens_at($a, $b, $h, $c, 0., $h)
                };
                ($a:expr, $b:expr, $h:expr, $c:expr, $l:expr) => {
                    lens_at($a, $b, $h, $c, $l, $h)
                };
                ($a:expr, $b:expr, $h:expr, $c:expr, $l:expr, $t:expr) => {
                    lens_at($a, $b, $h, $c, $l, $t)
                };
            }
            lens!([0.94, 0.674, -1.883], [0.956, 0.58, -2.198], 0.082, 0x371724, 0., 0.124);
            lens!([0.956, 0.58, -2.198], [0.836, 0.55, -2.359], 0.124, 0x371724);
            lens!([0.946, 0.711, -1.883], [0.962, 0.622, -2.198], 0.024, 0xe51c27, 0.72, 0.043);
            lens!([0.962, 0.622, -2.198], [0.846, 0.6, -2.366], 0.043, 0xe51c27, 0.72);
            if !suv {
                lens!([0.845, 0.631, 2.351], [0.942, 0.665, 2.189], 0.072, TRIM);
                lens!([0.942, 0.665, 2.189], [0.932, 0.736, 1.825], 0.072, TRIM, 0., 0.043);
                lens!([0.849, 0.657, 2.357], [0.948, 0.695, 2.189], 0.028, 0xf9f6ec, 1.58);
                lens!([0.948, 0.695, 2.189], [0.936, 0.755, 1.825], 0.028, 0xf9f6ec, 1.58, 0.016);
                pair!([0.472, 0.362, 2.377], [0.848, 0.44, 2.365], [0.858, 0.591, 2.365], [0.59, 0.578, 2.374], TRIM);
                pair!([0.672, 0.264, 2.357], [0.836, 0.313, 2.358], [0.858, 0.591, 2.365], [0.826, 0.439, 2.366], 0x1e252e);
                pair!([0.572, 0.381, 2.378], [0.829, 0.453, 2.369], [0.831, 0.473, 2.369], [0.57, 0.403, 2.378], CHROME);
            } else {
                lens!([0.879, 0.612, 2.351], [0.944, 0.658, 2.189], 0.27, TRIM, 0., 0.219);
                lens!([0.944, 0.658, 2.189], [0.939, 0.82, 2.039], 0.219, TRIM, 0., 0.052);
                pair!([0.752, 0.245, 2.362], [0.835, 0.245, 2.362], [0.835, 0.538, 2.364], [0.752, 0.538, 2.364], TRIM);
                end!(2.359, 0., 0.223, 1.51, 0.038, CHROME);
                end!(-2.333, 0., 0.753, 0.897, 0.041, CHROME);
            }
        }
        for s in [-1., 1.] {
            for z in [-1.46, 1.44] {
                wheel!(s * 0.951, z, if suv { 0.38 } else { 0.334 }, true);
            }
            if !distant {
                end!(-2.346, s * 0.679, 0.297, 0.218, 0.044, 0xa51d25, 0.41);
            }
            if suv {
                end!(2.351, s * 0.714, 0.612, 0.331, 0.27, TRIM);
                for d in [-1., 1.] {
                    end!(2.358, s * 0.714 + d * 0.139, 0.656, 0.034, 0.166, 0xf4f9ff, 1.48);
                }
                end!(2.361, s * 0.714, 0.717, 0.31, 0.042, 0xe6f3fc, 1.46);
                end!(-2.356, 0.65 * s, 0.541, 0.462, 0.165, TRIM);
                for d in [-1., 1.] {
                    end!(-2.372, s * 0.65 + d * 0.195, 0.552, 0.055, 0.139, 0xd61924, 0.78);
                }
            } else {
                if !distant {
                    for j in steps(0., 3., 1.) {
                        let z = 2.381 - 0.003 * j;
                        let x = s * (0.609 + j * 0.079);
                        end!(z, x, 0.471, 0.074, 0.077, 0x617484);
                        end!(z + 0.005, x, 0.484, 0.057, 0.047, 0xfff6dd, 1.02);
                    }
                    end!(-2.37, 0.784 * s, 0.518, 0.136, 0.038, 0xd51629, 0.61);
                }
                end!(-2.347, s * 0.823, 0.532, 0.059, 0.167, 0xef1d29, 0.68);
            }
            end!(-2.369, 0.644 * s, 0.598, 0.455, 0.046, 0xd51629, 0.69);
        }
        let lamp = if suv { 0.717 } else { 0.65 };
        let width = if suv { 1.097 } else { 1.735 };
        end!(
            2.352,
            0.,
            lamp - (if suv { 0.085 } else { 0.016 }),
            width,
            if suv { 0.231 } else { 0.074 },
            if suv { 0xffffff } else { TRIM },
            0.,
            if suv { 18. } else { 0. }
        );
        end!(2.356, 0., lamp + (if suv { 0.012 } else { 0.007 }), width, 0.028, 0xf9f6ec, 1.58);
        end!(-2.357, 0., 0.611, 0.91, 0.028, if suv { TRIM } else { 0xe51c27 }, if suv { 0. } else { 0.74 });
        for s in [-1., 1.] {
            end!(s * 2.384, 0., 0.365, 0.501, 0.126, 0xffffff, 0., if taxi { 13. } else { 11. });
        }
        if taxi {
            for s in [-1., 1.] {
                side!(s * 0.95, 0.33, 0.419, 0.597, 0.145, 0xffffff, 0., 22.);
            }
            belt!(TRIM, h + 0.065, 0.314, -0.41, -0.137, h + 0.096, 0.302, -0.399, -0.14);
            belt!(0xebeee3, h + 0.096, 0.302, -0.399, -0.14, h + 0.237, 0.247, -0.37, -0.178);
            end!(-0.406, 0., h + 0.101, 0.511, 0.125, 0xffffff, 0.62, 5.);
            panel!(
                [-0.252, h + 0.101, -0.128],
                [0.252, h + 0.101, -0.128],
                [0.226, h + 0.227, -0.16],
                [-0.226, h + 0.227, -0.16],
                0xffffff,
                0.68,
                5.
            );
            if !distant {
                end!(1.094, 0.451, waist + 0.007, 0.31, 0.098, 0xffffff, 1.01, 7.);
            }
        }
    }
    kit.complete()
}
